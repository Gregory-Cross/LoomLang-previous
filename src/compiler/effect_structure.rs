//! EA-2 occurrence-sensitive structural operational composition.
//!
//! This pass consumes EA-1 local facts and frozen W1-CM topology. It preserves
//! calls, traversals, branches, and iteration symbolically for EA-3; it does
//! not inspect callees, solve SCCs, join candidates, or publish the final
//! EffectAudited typestate.

use crate::compiler::effect_audit::{
    EffectAudit, LocalOperationalFactError, LocalOperationalFacts, OperationalComposition,
    ResourceObservation,
};
use crate::compiler::effect_preparation::SealedEa1LocalOperationalSemanticsAuthority;
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::pcg::callable_topology::{
    CallableCandidateKnowledge, CallableEdge, CallableTopology, CallableTraversalInvocation,
};
use crate::pcg::ids::{
    CallableCallSiteId, CallableEntrySignatureId, CallableIterationId, DefId, MonoCatId,
};
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::SecondaryMap;

const MAX_OPERATIONAL_OCCURRENCES: usize = 65_536;
const MAX_EA2_RECURSIVE_LIFECYCLE_DEPTH: usize = 64;

/// Deterministic EA-2 lifecycle limits. The recursively owned EA-2 tree is
/// deliberately retained for the current checkpoint, so depth is checked
/// before a child tree is constructed and bounds every recursive clone,
/// comparison, validation, and ordinary drop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StructuralOperationalLimits {
    pub maximum_occurrences: usize,
    pub maximum_depth: usize,
    pub maximum_path_ordinals: usize,
    pub maximum_construction_work: usize,
}

impl Default for StructuralOperationalLimits {
    fn default() -> Self {
        Self {
            maximum_occurrences: MAX_OPERATIONAL_OCCURRENCES,
            maximum_depth: MAX_EA2_RECURSIVE_LIFECYCLE_DEPTH,
            maximum_path_ordinals: 4 * MAX_OPERATIONAL_OCCURRENCES,
            maximum_construction_work: 4 * MAX_OPERATIONAL_OCCURRENCES,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalOccurrenceKey {
    pub owner_definition: DefId,
    pub structural_path: Box<[u16]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StructuralRegionKind {
    Case,
    Decision,
    OptionTraversal,
    VectorTraversal,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StructuralRegionIdentity {
    pub occurrence: OperationalOccurrenceKey,
    pub kind: StructuralRegionKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationalArmIdentity {
    CaseLeft,
    CaseRight,
    DecisionTrue,
    DecisionFalse,
    OptionNone,
    OptionSome,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationalArm {
    pub identity: OperationalArmIdentity,
    pub body: Box<OperationalOccurrenceExpr>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolicCallRef {
    pub occurrence: OperationalOccurrenceKey,
    pub call_site: CallableCallSiteId,
    pub edge: CallableEdge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolicTraversalCallRef {
    pub occurrence: OperationalOccurrenceKey,
    pub primitive: PrimitiveId,
    pub callable_protocol: CallableEntrySignatureId,
    pub closed_candidates: Option<Box<[DefId]>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TraversalOutcomeKind {
    AllocationFailure,
    AllocationSuccess,
    CallbackFailure,
    CallbackSuccess,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TraversalOutcomeIdentity {
    pub region: StructuralRegionIdentity,
    pub outcome: TraversalOutcomeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CallbackCardinality {
    AtMostOnce,
    RepeatZeroOrMore,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraversalStructure {
    OptionMap {
        region: StructuralRegionIdentity,
        none_arm: OperationalArmIdentity,
        some_arm: OperationalArmIdentity,
        callback: SymbolicTraversalCallRef,
        callback_cardinality: CallbackCardinality,
    },
    VectorMap {
        region: StructuralRegionIdentity,
        allocation_failure: TraversalOutcomeIdentity,
        allocation_success: TraversalOutcomeIdentity,
        callback_failure: TraversalOutcomeIdentity,
        callback_success: TraversalOutcomeIdentity,
        callback: SymbolicTraversalCallRef,
        callback_cardinality: CallbackCardinality,
        rollback_on_callback_failure: ResourceObservation,
        publication_on_success: ResourceObservation,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperationalStructureExpr {
    Leaf,
    Seq(Box<[OperationalOccurrenceExpr]>),
    Choice {
        region: StructuralRegionIdentity,
        arms: Box<[OperationalArm]>,
    },
    ConditionThenChoice {
        condition: Box<OperationalOccurrenceExpr>,
        region: StructuralRegionIdentity,
        arms: Box<[OperationalArm]>,
    },
    EvaluateThenCall {
        evaluated: Box<[OperationalOccurrenceExpr]>,
        call: SymbolicCallRef,
    },
    Traversal(TraversalStructure),
    Iterate {
        occurrence: OperationalOccurrenceKey,
        iteration: CallableIterationId,
        step: Box<OperationalOccurrenceExpr>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationalOccurrenceExpr {
    pub occurrence: OperationalOccurrenceKey,
    pub node: MonoCatId,
    pub local: LocalOperationalFacts,
    pub structure: OperationalStructureExpr,
}

#[derive(Clone, Debug)]
pub struct StructuralOperationalProgram {
    by_definition: SecondaryMap<DefId, Option<OperationalOccurrenceExpr>>,
    occurrence_count: usize,
    maximum_depth: usize,
    path_ordinal_count: usize,
    construction_work: usize,
}

impl StructuralOperationalProgram {
    pub fn definition(&self, definition: DefId) -> Option<&OperationalOccurrenceExpr> {
        self.by_definition.get(definition).and_then(Option::as_ref)
    }

    pub fn occurrence_count(&self) -> usize {
        self.occurrence_count
    }

    pub(crate) fn maximum_depth(&self) -> usize {
        self.maximum_depth
    }

    pub(crate) fn path_ordinal_count(&self) -> usize {
        self.path_ordinal_count
    }

    pub(crate) fn construction_work(&self) -> usize {
        self.construction_work
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum StructuralOperationalError {
    #[error("definition {0:?} is missing")]
    MissingDefinition(DefId),
    #[error("definition {definition:?} references missing node {node:?}")]
    MissingNode { definition: DefId, node: MonoCatId },
    #[error("node {node:?} in {definition:?} has no structural occurrence authority")]
    MissingStructuralOccurrence { definition: DefId, node: MonoCatId },
    #[error("node {node:?} in {definition:?} does not own structural path {path:?}")]
    StructuralOccurrenceMismatch {
        definition: DefId,
        node: MonoCatId,
        path: Box<[u16]>,
    },
    #[error("call node {node:?} in {definition:?} has no callable-topology authority")]
    MissingCallableInvocationAuthority { definition: DefId, node: MonoCatId },
    #[error("traversal node {node:?} in {definition:?} has no occurrence-specific authority")]
    MissingTraversalInvocationAuthority { definition: DefId, node: MonoCatId },
    #[error("callable topology disagrees with structural occurrence {path:?} at {node:?}")]
    CallableOccurrenceMismatch { node: MonoCatId, path: Box<[u16]> },
    #[error("traversal topology disagrees with structural occurrence {path:?} at {node:?}")]
    TraversalOccurrenceMismatch { node: MonoCatId, path: Box<[u16]> },
    #[error("branch node {node:?} has malformed structural occurrence authority")]
    MalformedBranchOccurrence { node: MonoCatId },
    #[error("Iterate node {node:?} has inconsistent W1-CM iteration authority")]
    IterationOccurrenceMismatch { node: MonoCatId },
    #[error("node {node:?} has composition {actual:?}, expected {expected:?}")]
    UnexpectedCompositionShape {
        node: MonoCatId,
        expected: OperationalComposition,
        actual: OperationalComposition,
    },
    #[error("operational occurrence expansion exceeded the configured budget of {budget}")]
    OperationalOccurrenceBudgetExceeded { budget: usize },
    #[error("operational structure depth {actual} exceeds the configured budget of {budget}")]
    OperationalDepthBudgetExceeded { actual: usize, budget: usize },
    #[error("operational structural paths exceed the configured ordinal budget of {budget}")]
    OperationalPathOrdinalBudgetExceeded { budget: usize },
    #[error("operational construction work exceeds the configured budget of {budget}")]
    OperationalConstructionWorkBudgetExceeded { budget: usize },
    #[error("the paired EA-1 authority does not match executable local semantics")]
    Ea1AuthorityMismatch,
    #[error(transparent)]
    LocalFacts(#[from] LocalOperationalFactError),
}

pub struct StructuralEffectAudit;

impl StructuralEffectAudit {
    pub fn build(
        program: &CallableMaterializedMonoCatProgram,
    ) -> Result<StructuralOperationalProgram, StructuralOperationalError> {
        build_structural_program_with(
            program.module(),
            program.callable_topology(),
            StructuralOperationalLimits::default(),
            EffectAudit::local_facts,
        )
    }

    pub(crate) fn build_with_authority(
        program: &CallableMaterializedMonoCatProgram,
        authority: &SealedEa1LocalOperationalSemanticsAuthority,
        limits: StructuralOperationalLimits,
    ) -> Result<StructuralOperationalProgram, StructuralOperationalError> {
        authority
            .validate_against_executable()
            .map_err(|_| StructuralOperationalError::Ea1AuthorityMismatch)?;
        build_structural_program_with(
            program.module(),
            program.callable_topology(),
            limits,
            |node| authority.derive_local_facts(node),
        )
    }
}

fn build_structural_program(
    module: &MonoCatModule,
    topology: &CallableTopology,
    budget: usize,
) -> Result<StructuralOperationalProgram, StructuralOperationalError> {
    build_structural_program_with(
        module,
        topology,
        StructuralOperationalLimits {
            maximum_occurrences: budget,
            ..StructuralOperationalLimits::default()
        },
        EffectAudit::local_facts,
    )
}

fn build_structural_program_with(
    module: &MonoCatModule,
    topology: &CallableTopology,
    limits: StructuralOperationalLimits,
    derive_local_facts: impl Fn(
        &MonoCatNode,
    ) -> Result<LocalOperationalFacts, LocalOperationalFactError>
    + Copy,
) -> Result<StructuralOperationalProgram, StructuralOperationalError> {
    let mut by_definition = SecondaryMap::new();
    let mut occurrence_count = 0usize;
    let mut maximum_depth = 0usize;
    let mut path_ordinal_count = 0usize;
    let mut construction_work = 0usize;
    for (definition, data) in module.definitions.iter() {
        let root = build_occurrence_iterative(
            module,
            topology,
            definition,
            data.root,
            Box::new([]),
            1,
            limits,
            &mut occurrence_count,
            &mut maximum_depth,
            &mut path_ordinal_count,
            &mut construction_work,
            derive_local_facts,
        )?;
        by_definition[definition] = Some(root);
    }
    Ok(StructuralOperationalProgram {
        by_definition,
        occurrence_count,
        maximum_depth,
        path_ordinal_count,
        construction_work,
    })
}

#[derive(Clone, Copy)]
struct OperationalChildSpec {
    node: MonoCatId,
    edge: u16,
}

enum PendingOperationalStructure {
    Leaf,
    Seq,
    Choice {
        region: StructuralRegionIdentity,
        arms: Box<[OperationalArmIdentity]>,
    },
    ConditionThenChoice {
        region: StructuralRegionIdentity,
        arms: Box<[OperationalArmIdentity]>,
    },
    EvaluateThenCall {
        call: SymbolicCallRef,
    },
    Traversal(TraversalStructure),
    Iterate {
        occurrence: OperationalOccurrenceKey,
        iteration: CallableIterationId,
    },
}

struct PendingOperationalOccurrence {
    occurrence: OperationalOccurrenceKey,
    node: MonoCatId,
    local: LocalOperationalFacts,
    structure: PendingOperationalStructure,
}

enum OperationalBuildTask {
    Enter {
        node: MonoCatId,
        path: Box<[u16]>,
        depth: usize,
    },
    Finish {
        pending: PendingOperationalOccurrence,
        child_count: usize,
    },
}

#[allow(clippy::too_many_arguments)]
fn build_occurrence_iterative(
    module: &MonoCatModule,
    topology: &CallableTopology,
    definition: DefId,
    node: MonoCatId,
    path: Box<[u16]>,
    depth: usize,
    limits: StructuralOperationalLimits,
    occurrence_count: &mut usize,
    maximum_depth: &mut usize,
    path_ordinal_count: &mut usize,
    construction_work: &mut usize,
    derive_local_facts: impl Fn(
        &MonoCatNode,
    ) -> Result<LocalOperationalFacts, LocalOperationalFactError>
    + Copy,
) -> Result<OperationalOccurrenceExpr, StructuralOperationalError> {
    let mut tasks = vec![OperationalBuildTask::Enter { node, path, depth }];
    let mut completed = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            OperationalBuildTask::Enter { node, path, depth } => {
                account_occurrence(
                    depth,
                    path.len(),
                    limits,
                    occurrence_count,
                    maximum_depth,
                    path_ordinal_count,
                    construction_work,
                )?;
                validate_occurrence(topology, definition, node, &path)?;
                let value = module
                    .graph
                    .nodes
                    .get(node)
                    .ok_or(StructuralOperationalError::MissingNode { definition, node })?;
                let local = derive_local_facts(value)?;
                let occurrence = OperationalOccurrenceKey {
                    owner_definition: definition,
                    structural_path: path.clone(),
                };
                let (structure, children) =
                    plan_occurrence(topology, definition, node, value, &local, &occurrence)?;
                let child_count = children.len();
                tasks.push(OperationalBuildTask::Finish {
                    pending: PendingOperationalOccurrence {
                        occurrence,
                        node,
                        local,
                        structure,
                    },
                    child_count,
                });
                let child_depth = depth.checked_add(1).ok_or(
                    StructuralOperationalError::OperationalDepthBudgetExceeded {
                        actual: usize::MAX,
                        budget: limits.maximum_depth,
                    },
                )?;
                if child_count > 0 && child_depth > limits.maximum_depth {
                    return Err(StructuralOperationalError::OperationalDepthBudgetExceeded {
                        actual: child_depth,
                        budget: limits.maximum_depth,
                    });
                }
                for child in children.iter().rev() {
                    tasks.push(OperationalBuildTask::Enter {
                        node: child.node,
                        path: extend_path(&path, child.edge),
                        depth: child_depth,
                    });
                }
            }
            OperationalBuildTask::Finish {
                pending,
                child_count,
            } => {
                if completed.len() < child_count {
                    return Err(StructuralOperationalError::MalformedBranchOccurrence {
                        node: pending.node,
                    });
                }
                let children = completed.split_off(completed.len() - child_count);
                let structure =
                    finish_occurrence_structure(pending.node, pending.structure, children)?;
                completed.push(OperationalOccurrenceExpr {
                    occurrence: pending.occurrence,
                    node: pending.node,
                    local: pending.local,
                    structure,
                });
            }
        }
    }
    if completed.len() != 1 {
        return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
    }
    completed
        .pop()
        .ok_or(StructuralOperationalError::MalformedBranchOccurrence { node })
}

#[allow(clippy::too_many_arguments)]
fn account_occurrence(
    depth: usize,
    path_len: usize,
    limits: StructuralOperationalLimits,
    occurrence_count: &mut usize,
    maximum_depth: &mut usize,
    path_ordinal_count: &mut usize,
    construction_work: &mut usize,
) -> Result<(), StructuralOperationalError> {
    if depth > limits.maximum_depth {
        return Err(StructuralOperationalError::OperationalDepthBudgetExceeded {
            actual: depth,
            budget: limits.maximum_depth,
        });
    }
    *occurrence_count = occurrence_count.checked_add(1).ok_or(
        StructuralOperationalError::OperationalOccurrenceBudgetExceeded {
            budget: limits.maximum_occurrences,
        },
    )?;
    if *occurrence_count > limits.maximum_occurrences {
        return Err(
            StructuralOperationalError::OperationalOccurrenceBudgetExceeded {
                budget: limits.maximum_occurrences,
            },
        );
    }
    *maximum_depth = (*maximum_depth).max(depth);
    *path_ordinal_count = path_ordinal_count.checked_add(path_len).ok_or(
        StructuralOperationalError::OperationalPathOrdinalBudgetExceeded {
            budget: limits.maximum_path_ordinals,
        },
    )?;
    if *path_ordinal_count > limits.maximum_path_ordinals {
        return Err(
            StructuralOperationalError::OperationalPathOrdinalBudgetExceeded {
                budget: limits.maximum_path_ordinals,
            },
        );
    }
    *construction_work = construction_work.checked_add(1).ok_or(
        StructuralOperationalError::OperationalConstructionWorkBudgetExceeded {
            budget: limits.maximum_construction_work,
        },
    )?;
    if *construction_work > limits.maximum_construction_work {
        return Err(
            StructuralOperationalError::OperationalConstructionWorkBudgetExceeded {
                budget: limits.maximum_construction_work,
            },
        );
    }
    Ok(())
}

fn plan_occurrence(
    topology: &CallableTopology,
    definition: DefId,
    node: MonoCatId,
    value: &MonoCatNode,
    local: &LocalOperationalFacts,
    occurrence: &OperationalOccurrenceKey,
) -> Result<(PendingOperationalStructure, Box<[OperationalChildSpec]>), StructuralOperationalError>
{
    let child = |node, edge| OperationalChildSpec { node, edge };
    let planned: (PendingOperationalStructure, Box<[OperationalChildSpec]>) = match value {
        MonoCatNode::CatIdentity
        | MonoCatNode::CatFst
        | MonoCatNode::CatSnd
        | MonoCatNode::CatUnit
        | MonoCatNode::CatInl
        | MonoCatNode::CatInr
        | MonoCatNode::CatConstant(_)
        | MonoCatNode::CatCurrentClosure => {
            require_composition(node, local.composition, OperationalComposition::Leaf)?;
            (PendingOperationalStructure::Leaf, Box::new([]))
        }
        MonoCatNode::CatPrimitive { primitive, .. }
            if matches!(primitive, PrimitiveId::OptionMap | PrimitiveId::VectorMap) =>
        {
            let OperationalStructureExpr::Traversal(structure) =
                traversal_structure(topology, definition, node, occurrence, *primitive, local)?
            else {
                unreachable!("traversal helper returns traversal structure")
            };
            (
                PendingOperationalStructure::Traversal(structure),
                Box::new([]),
            )
        }
        MonoCatNode::CatPrimitive { .. } => {
            require_composition(node, local.composition, OperationalComposition::Leaf)?;
            (PendingOperationalStructure::Leaf, Box::new([]))
        }
        MonoCatNode::CatCompose { outer, inner } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::InnerThenOuter,
            )?;
            (
                PendingOperationalStructure::Seq,
                Box::new([child(*inner, 1), child(*outer, 0)]),
            )
        }
        MonoCatNode::CatFanout { left, right } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::LeftThenRight,
            )?;
            (
                PendingOperationalStructure::Seq,
                Box::new([child(*left, 0), child(*right, 1)]),
            )
        }
        MonoCatNode::CatCase { left, right } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::SelectedBranch,
            )?;
            (
                PendingOperationalStructure::Choice {
                    region: region(occurrence, StructuralRegionKind::Case),
                    arms: Box::new([
                        OperationalArmIdentity::CaseLeft,
                        OperationalArmIdentity::CaseRight,
                    ]),
                },
                Box::new([child(*left, 0), child(*right, 1)]),
            )
        }
        MonoCatNode::CatSelect {
            cond,
            then_branch,
            else_branch,
        }
        | MonoCatNode::CatIf {
            cond,
            then_branch,
            else_branch,
        } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::ConditionThenSelectedBranch,
            )?;
            (
                PendingOperationalStructure::ConditionThenChoice {
                    region: region(occurrence, StructuralRegionKind::Decision),
                    arms: Box::new([
                        OperationalArmIdentity::DecisionTrue,
                        OperationalArmIdentity::DecisionFalse,
                    ]),
                },
                Box::new([
                    child(*cond, 0),
                    child(*then_branch, 1),
                    child(*else_branch, 2),
                ]),
            )
        }
        MonoCatNode::CatEvidenceOperation { .. } => unreachable!("EA-1 rejects static evidence"),
        MonoCatNode::CatCurry { .. } | MonoCatNode::CatUncurry { .. } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::CallableConstruction,
            )?;
            (PendingOperationalStructure::Leaf, Box::new([]))
        }
        MonoCatNode::CatFix { .. } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::RecursiveCallableConstruction,
            )?;
            (PendingOperationalStructure::Leaf, Box::new([]))
        }
        MonoCatNode::CatEval { closure, arguments } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall,
            )?;
            let mut children = vec![child(*closure, 0)];
            for (index, argument) in arguments.iter().enumerate() {
                let edge = u16::try_from(index + 1)
                    .map_err(|_| StructuralOperationalError::MalformedBranchOccurrence { node })?;
                children.push(child(*argument, edge));
            }
            (
                PendingOperationalStructure::EvaluateThenCall {
                    call: symbolic_call(topology, definition, node, occurrence)?,
                },
                children.into_boxed_slice(),
            )
        }
        MonoCatNode::CatApplyStatic { args, .. } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::EvaluateArgumentsThenDirectCall,
            )?;
            (
                PendingOperationalStructure::EvaluateThenCall {
                    call: symbolic_call(topology, definition, node, occurrence)?,
                },
                Box::new([child(*args, 0)]),
            )
        }
        MonoCatNode::CatTailRec { .. } => {
            require_composition(node, local.composition, OperationalComposition::TailCall)?;
            (
                PendingOperationalStructure::EvaluateThenCall {
                    call: symbolic_call(topology, definition, node, occurrence)?,
                },
                Box::new([]),
            )
        }
        MonoCatNode::CatIterate {
            step,
            capture_components,
        } => {
            require_composition(node, local.composition, OperationalComposition::RepeatStep)?;
            let iteration = topology
                .iteration_at(definition, node)
                .ok_or(StructuralOperationalError::IterationOccurrenceMismatch { node })?;
            let authority = &topology.iterations()[iteration];
            if authority.owner_definition != definition
                || authority.node != node
                || authority.step != *step
                || authority.capture_components != *capture_components
            {
                return Err(StructuralOperationalError::IterationOccurrenceMismatch { node });
            }
            (
                PendingOperationalStructure::Iterate {
                    occurrence: occurrence.clone(),
                    iteration,
                },
                Box::new([child(*step, 0)]),
            )
        }
        MonoCatNode::CatCaptureAccess { env, .. } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::TransparentChild,
            )?;
            (PendingOperationalStructure::Seq, Box::new([child(*env, 0)]))
        }
        MonoCatNode::Metadata { target, .. } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::TransparentChild,
            )?;
            (
                PendingOperationalStructure::Seq,
                Box::new([child(*target, 0)]),
            )
        }
        MonoCatNode::Drop { value, cascade } | MonoCatNode::RcInc { value, cascade } => {
            require_composition(
                node,
                local.composition,
                OperationalComposition::OwnershipBookkeeping,
            )?;
            let mut children = vec![child(*value, 0)];
            if let Some(cascade) = cascade {
                children.push(child(*cascade, 1));
            }
            (
                PendingOperationalStructure::Seq,
                children.into_boxed_slice(),
            )
        }
    };
    Ok(planned)
}

fn finish_occurrence_structure(
    node: MonoCatId,
    pending: PendingOperationalStructure,
    children: Vec<OperationalOccurrenceExpr>,
) -> Result<OperationalStructureExpr, StructuralOperationalError> {
    Ok(match pending {
        PendingOperationalStructure::Leaf => {
            if !children.is_empty() {
                return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
            }
            OperationalStructureExpr::Leaf
        }
        PendingOperationalStructure::Seq => {
            OperationalStructureExpr::Seq(children.into_boxed_slice())
        }
        PendingOperationalStructure::Choice { region, arms } => {
            if arms.len() != children.len() {
                return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
            }
            OperationalStructureExpr::Choice {
                region,
                arms: arms
                    .into_vec()
                    .into_iter()
                    .zip(children)
                    .map(|(identity, body)| OperationalArm {
                        identity,
                        body: Box::new(body),
                    })
                    .collect(),
            }
        }
        PendingOperationalStructure::ConditionThenChoice { region, arms } => {
            let mut children = children.into_iter();
            let condition = children
                .next()
                .ok_or(StructuralOperationalError::MalformedBranchOccurrence { node })?;
            let bodies = children.collect::<Vec<_>>();
            if arms.len() != bodies.len() {
                return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
            }
            OperationalStructureExpr::ConditionThenChoice {
                condition: Box::new(condition),
                region,
                arms: arms
                    .into_vec()
                    .into_iter()
                    .zip(bodies)
                    .map(|(identity, body)| OperationalArm {
                        identity,
                        body: Box::new(body),
                    })
                    .collect(),
            }
        }
        PendingOperationalStructure::EvaluateThenCall { call } => {
            OperationalStructureExpr::EvaluateThenCall {
                evaluated: children.into_boxed_slice(),
                call,
            }
        }
        PendingOperationalStructure::Traversal(structure) => {
            if !children.is_empty() {
                return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
            }
            OperationalStructureExpr::Traversal(structure)
        }
        PendingOperationalStructure::Iterate {
            occurrence,
            iteration,
        } => {
            let mut children = children.into_iter();
            let Some(step) = children.next() else {
                return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
            };
            if children.next().is_some() {
                return Err(StructuralOperationalError::MalformedBranchOccurrence { node });
            }
            OperationalStructureExpr::Iterate {
                occurrence,
                iteration,
                step: Box::new(step),
            }
        }
    })
}

#[cfg(test)]
pub(crate) fn build_structural_program_for_test(
    module: &MonoCatModule,
    topology: &CallableTopology,
) -> Result<StructuralOperationalProgram, StructuralOperationalError> {
    build_structural_program(module, topology, MAX_OPERATIONAL_OCCURRENCES)
}

fn validate_occurrence(
    topology: &CallableTopology,
    definition: DefId,
    node: MonoCatId,
    path: &[u16],
) -> Result<(), StructuralOperationalError> {
    let occurrences = topology
        .structural_occurrences()
        .at(definition, node)
        .ok_or(StructuralOperationalError::MissingStructuralOccurrence { definition, node })?;
    if occurrences
        .binary_search_by(|candidate| candidate.as_ref().cmp(path))
        .is_err()
    {
        return Err(StructuralOperationalError::StructuralOccurrenceMismatch {
            definition,
            node,
            path: path.into(),
        });
    }
    Ok(())
}

fn symbolic_call(
    topology: &CallableTopology,
    definition: DefId,
    node: MonoCatId,
    occurrence: &OperationalOccurrenceKey,
) -> Result<SymbolicCallRef, StructuralOperationalError> {
    let call_site = topology.call_at(definition, node).ok_or(
        StructuralOperationalError::MissingCallableInvocationAuthority { definition, node },
    )?;
    let authority = &topology.call_sites()[call_site];
    if authority.owner_definition != definition
        || authority.node != node
        || topology
            .structural_occurrences()
            .at(definition, node)
            .is_none_or(|paths| paths.binary_search(&occurrence.structural_path).is_err())
    {
        return Err(StructuralOperationalError::CallableOccurrenceMismatch {
            node,
            path: occurrence.structural_path.clone(),
        });
    }
    Ok(SymbolicCallRef {
        occurrence: occurrence.clone(),
        call_site,
        edge: authority.edge.clone(),
    })
}

fn traversal_structure(
    topology: &CallableTopology,
    definition: DefId,
    node: MonoCatId,
    occurrence: &OperationalOccurrenceKey,
    primitive: PrimitiveId,
    local: &LocalOperationalFacts,
) -> Result<OperationalStructureExpr, StructuralOperationalError> {
    let expected = match primitive {
        PrimitiveId::OptionMap => OperationalComposition::OptionTraversal,
        PrimitiveId::VectorMap => OperationalComposition::VectorTraversal,
        _ => {
            return Err(StructuralOperationalError::TraversalOccurrenceMismatch {
                node,
                path: occurrence.structural_path.clone(),
            });
        }
    };
    require_composition(node, local.composition, expected)?;
    let mut matches = topology.traversal_invocations().iter().filter(|authority| {
        authority.owner_definition == definition
            && authority.primitive_node == node
            && authority.structural_occurrence == occurrence.structural_path
    });
    let authority = matches.next().ok_or(
        StructuralOperationalError::MissingTraversalInvocationAuthority { definition, node },
    )?;
    if matches.next().is_some() || authority.primitive != primitive {
        return Err(StructuralOperationalError::TraversalOccurrenceMismatch {
            node,
            path: occurrence.structural_path.clone(),
        });
    }
    let callback = traversal_call(occurrence, authority);
    let structure = match primitive {
        PrimitiveId::OptionMap => {
            let region = region(occurrence, StructuralRegionKind::OptionTraversal);
            TraversalStructure::OptionMap {
                region,
                none_arm: OperationalArmIdentity::OptionNone,
                some_arm: OperationalArmIdentity::OptionSome,
                callback,
                callback_cardinality: CallbackCardinality::AtMostOnce,
            }
        }
        PrimitiveId::VectorMap => {
            let region = region(occurrence, StructuralRegionKind::VectorTraversal);
            TraversalStructure::VectorMap {
                allocation_failure: outcome(&region, TraversalOutcomeKind::AllocationFailure),
                allocation_success: outcome(&region, TraversalOutcomeKind::AllocationSuccess),
                callback_failure: outcome(&region, TraversalOutcomeKind::CallbackFailure),
                callback_success: outcome(&region, TraversalOutcomeKind::CallbackSuccess),
                region,
                callback,
                callback_cardinality: CallbackCardinality::RepeatZeroOrMore,
                rollback_on_callback_failure: ResourceObservation::InitializedPrefixRollback,
                publication_on_success: ResourceObservation::ResultPublication,
            }
        }
        _ => unreachable!("traversal primitive checked above"),
    };
    Ok(OperationalStructureExpr::Traversal(structure))
}

fn traversal_call(
    occurrence: &OperationalOccurrenceKey,
    authority: &CallableTraversalInvocation,
) -> SymbolicTraversalCallRef {
    SymbolicTraversalCallRef {
        occurrence: occurrence.clone(),
        primitive: authority.primitive,
        callable_protocol: authority.callable_protocol,
        closed_candidates: match &authority.candidates {
            CallableCandidateKnowledge::Closed { candidates } => Some(
                candidates
                    .iter()
                    .map(|candidate| candidate.definition)
                    .collect(),
            ),
            CallableCandidateKnowledge::Open => None,
        },
    }
}

fn region(
    occurrence: &OperationalOccurrenceKey,
    kind: StructuralRegionKind,
) -> StructuralRegionIdentity {
    StructuralRegionIdentity {
        occurrence: occurrence.clone(),
        kind,
    }
}

fn outcome(
    region: &StructuralRegionIdentity,
    outcome: TraversalOutcomeKind,
) -> TraversalOutcomeIdentity {
    TraversalOutcomeIdentity {
        region: region.clone(),
        outcome,
    }
}

fn extend_path(path: &[u16], edge: u16) -> Box<[u16]> {
    let mut extended = Vec::with_capacity(path.len() + 1);
    extended.extend_from_slice(path);
    extended.push(edge);
    extended.into_boxed_slice()
}

fn require_composition(
    node: MonoCatId,
    actual: OperationalComposition,
    expected: OperationalComposition,
) -> Result<(), StructuralOperationalError> {
    if actual == expected {
        Ok(())
    } else {
        Err(StructuralOperationalError::UnexpectedCompositionShape {
            node,
            expected,
            actual,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::build_topology_for_test;
    use crate::compiler::effect_audit::{OrderedFailureExpr, RecoverableFailureIdentity, Totality};
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    fn add_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.into(),
            kind,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        })
    }

    fn declare_i64_protocol(
        module: &mut MonoCatModule,
        definitions: &[DefId],
    ) -> (CallableEntrySignatureId, crate::pcg::ids::SemanticObjectId) {
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in definitions {
            module.callable_signatures.by_definition[*definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[*definition] = Some(i64_object);
        }
        (protocol, i64_object)
    }

    fn build(
        module: &MonoCatModule,
    ) -> Result<StructuralOperationalProgram, StructuralOperationalError> {
        let topology = build_topology_for_test(module).unwrap();
        build_structural_program(module, &topology, MAX_OPERATIONAL_OCCURRENCES)
    }

    fn leaf(graph: &mut MonoCatGraph, primitive: PrimitiveId) -> MonoCatId {
        graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            },
            SourceAnchor::Synthetic,
        )
    }

    #[test]
    fn compose_is_inner_then_outer_even_when_child_indices_are_opposite() {
        let mut graph = MonoCatGraph::new();
        let outer = leaf(&mut graph, PrimitiveId::BoolNot);
        let inner = leaf(&mut graph, PrimitiveId::I64AddChecked);
        let root = graph.add_node(
            MonoCatNode::CatCompose { outer, inner },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "compose", DefinitionKind::Function, root);
        let program = build(&module).unwrap();
        let OperationalStructureExpr::Seq(children) =
            &program.definition(definition).unwrap().structure
        else {
            panic!("Compose must be a structural sequence");
        };
        assert_eq!(children[0].node, inner);
        assert_eq!(children[0].occurrence.structural_path.as_ref(), [1]);
        assert_eq!(children[1].node, outer);
        assert_eq!(children[1].occurrence.structural_path.as_ref(), [0]);
        assert_eq!(
            children[0].local.intrinsic.failure.totality,
            Totality::StatusPartial
        );
    }

    #[test]
    fn fanout_reifies_both_occurrences_of_one_shared_node() {
        let mut graph = MonoCatGraph::new();
        let shared = leaf(&mut graph, PrimitiveId::I64AddChecked);
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: shared,
                right: shared,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "fanout", DefinitionKind::Function, root);
        let program = build(&module).unwrap();
        let OperationalStructureExpr::Seq(children) =
            &program.definition(definition).unwrap().structure
        else {
            panic!("Fanout must sequence both sides");
        };
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].node, shared);
        assert_eq!(children[1].node, shared);
        assert_eq!(children[0].occurrence.structural_path.as_ref(), [0]);
        assert_eq!(children[1].occurrence.structural_path.as_ref(), [1]);
    }

    #[test]
    fn case_preserves_exactly_one_selected_arm_region() {
        let mut graph = MonoCatGraph::new();
        let left = leaf(&mut graph, PrimitiveId::I64AddChecked);
        let right = leaf(&mut graph, PrimitiveId::I64SubChecked);
        let root = graph.add_node(
            MonoCatNode::CatCase { left, right },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "case", DefinitionKind::Function, root);
        let program = build(&module).unwrap();
        let OperationalStructureExpr::Choice { region, arms } =
            &program.definition(definition).unwrap().structure
        else {
            panic!("Case must remain an exclusive structural choice");
        };
        assert_eq!(region.kind, StructuralRegionKind::Case);
        assert_eq!(arms.len(), 2);
        assert_eq!(arms[0].identity, OperationalArmIdentity::CaseLeft);
        assert_eq!(arms[0].body.node, left);
        assert_eq!(arms[1].identity, OperationalArmIdentity::CaseRight);
        assert_eq!(arms[1].body.node, right);
    }

    #[test]
    fn condition_precedes_choice_and_nested_regions_remain_distinct() {
        let mut graph = MonoCatGraph::new();
        let condition = leaf(&mut graph, PrimitiveId::BoolNot);
        let left = leaf(&mut graph, PrimitiveId::I64AddChecked);
        let right = leaf(&mut graph, PrimitiveId::I64SubChecked);
        let nested_case = graph.add_node(
            MonoCatNode::CatCase { left, right },
            SourceAnchor::Synthetic,
        );
        let otherwise = leaf(&mut graph, PrimitiveId::I64MulChecked);
        let root = graph.add_node(
            MonoCatNode::CatIf {
                cond: condition,
                then_branch: nested_case,
                else_branch: otherwise,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "nested", DefinitionKind::Function, root);
        let program = build(&module).unwrap();
        let OperationalStructureExpr::ConditionThenChoice {
            condition: actual_condition,
            region: decision_region,
            arms,
        } = &program.definition(definition).unwrap().structure
        else {
            panic!("If must preserve condition then choice");
        };
        assert_eq!(actual_condition.node, condition);
        assert_eq!(decision_region.kind, StructuralRegionKind::Decision);
        assert!(decision_region.occurrence.structural_path.is_empty());
        assert_eq!(arms[0].identity, OperationalArmIdentity::DecisionTrue);
        let OperationalStructureExpr::Choice {
            region: case_region,
            arms: case_arms,
        } = &arms[0].body.structure
        else {
            panic!("then arm must retain nested Case");
        };
        assert_eq!(case_region.kind, StructuralRegionKind::Case);
        assert_eq!(case_region.occurrence.structural_path.as_ref(), [1]);
        assert_ne!(decision_region, case_region);
        assert_eq!(case_arms[0].identity, OperationalArmIdentity::CaseLeft);
        assert_eq!(case_arms[1].identity, OperationalArmIdentity::CaseRight);
    }

    #[test]
    fn direct_call_keeps_argument_evaluation_and_exact_symbolic_edge() {
        let mut graph = MonoCatGraph::new();
        let callee_root = leaf(&mut graph, PrimitiveId::BoolNot);
        let argument = leaf(&mut graph, PrimitiveId::I64AddChecked);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "direct.callee",
            DefinitionKind::Function,
            callee_root,
        );
        let caller = add_definition(&mut module, "direct.caller", DefinitionKind::Function, call);
        assert_eq!(callee, DefId::new(0));
        let program = build(&module).unwrap();
        let OperationalStructureExpr::EvaluateThenCall { evaluated, call } =
            &program.definition(caller).unwrap().structure
        else {
            panic!("static call must remain symbolic");
        };
        assert_eq!(evaluated.len(), 1);
        assert_eq!(evaluated[0].node, argument);
        assert_eq!(call.edge, CallableEdge::Direct(callee));
        assert!(call.occurrence.structural_path.is_empty());
    }

    #[test]
    fn indirect_call_keeps_closure_arguments_and_closed_candidate_symbolic() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let closure = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let evaluation = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "indirect.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let caller = add_definition(
            &mut module,
            "indirect.caller",
            DefinitionKind::Function,
            evaluation,
        );
        assert_eq!(helper, DefId::new(0));
        let (protocol, i64_object) = declare_i64_protocol(&mut module, &[helper, caller]);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        module.node_semantic_signatures[closure] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        let program = build(&module).unwrap();
        let OperationalStructureExpr::EvaluateThenCall { evaluated, call } =
            &program.definition(caller).unwrap().structure
        else {
            panic!("indirect call must remain symbolic");
        };
        assert_eq!(
            evaluated.iter().map(|value| value.node).collect::<Vec<_>>(),
            [closure, argument]
        );
        assert_eq!(
            call.edge,
            CallableEdge::Indirect {
                protocol,
                closed_candidates: Some(Box::new([helper])),
            }
        );
    }

    #[test]
    fn shared_call_node_produces_two_exact_call_occurrences() {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call_node = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: call_node,
                right: call_node,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        add_definition(
            &mut module,
            "shared.callee",
            DefinitionKind::Function,
            callee_root,
        );
        let caller = add_definition(&mut module, "shared.caller", DefinitionKind::Function, root);
        let program = build(&module).unwrap();
        let OperationalStructureExpr::Seq(children) =
            &program.definition(caller).unwrap().structure
        else {
            panic!("fanout must sequence calls");
        };
        let paths = children
            .iter()
            .map(|child| match &child.structure {
                OperationalStructureExpr::EvaluateThenCall { call, .. } => {
                    call.occurrence.structural_path.clone()
                }
                _ => panic!("expected symbolic call"),
            })
            .collect::<Vec<_>>();
        assert_eq!(paths, [Box::<[u16]>::from([0]), Box::from([1])]);
    }

    fn traversal_fixture(
        primitive: PrimitiveId,
    ) -> (MonoCatModule, DefId, MonoCatId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let traversal = leaf(&mut graph, primitive);
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            primitive.source_name(),
            DefinitionKind::Function,
            traversal,
        );
        let (protocol, i64_object) = declare_i64_protocol(&mut module, &[owner]);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source,
            target: i64_object,
        });
        (module, owner, traversal, protocol)
    }

    #[test]
    fn option_map_has_none_without_callback_and_some_with_one_symbolic_callback() {
        let (module, owner, _, protocol) = traversal_fixture(PrimitiveId::OptionMap);
        let program = build(&module).unwrap();
        let OperationalStructureExpr::Traversal(TraversalStructure::OptionMap {
            region,
            none_arm,
            some_arm,
            callback,
            callback_cardinality,
        }) = &program.definition(owner).unwrap().structure
        else {
            panic!("OptionMap must retain traversal control");
        };
        assert_eq!(region.kind, StructuralRegionKind::OptionTraversal);
        assert_eq!(*none_arm, OperationalArmIdentity::OptionNone);
        assert_eq!(*some_arm, OperationalArmIdentity::OptionSome);
        assert_eq!(callback.callable_protocol, protocol);
        assert_eq!(*callback_cardinality, CallbackCardinality::AtMostOnce);
    }

    #[test]
    fn vector_map_correlates_allocation_callback_rollback_and_publication() {
        let (module, owner, _, protocol) = traversal_fixture(PrimitiveId::VectorMap);
        let program = build(&module).unwrap();
        let occurrence = program.definition(owner).unwrap();
        assert_eq!(
            occurrence.local.intrinsic.failure.ordered_failures,
            OrderedFailureExpr::PrioritizedCases(Box::new([
                RecoverableFailureIdentity::AllocationFailure,
            ]))
        );
        let OperationalStructureExpr::Traversal(TraversalStructure::VectorMap {
            region,
            allocation_failure,
            allocation_success,
            callback_failure,
            callback_success,
            callback,
            callback_cardinality,
            rollback_on_callback_failure,
            publication_on_success,
        }) = &occurrence.structure
        else {
            panic!("VectorMap must retain correlated traversal outcomes");
        };
        for outcome in [
            allocation_failure,
            allocation_success,
            callback_failure,
            callback_success,
        ] {
            assert_eq!(&outcome.region, region);
        }
        assert_eq!(callback.callable_protocol, protocol);
        assert_eq!(*callback_cardinality, CallbackCardinality::RepeatZeroOrMore);
        assert_eq!(
            *rollback_on_callback_failure,
            ResourceObservation::InitializedPrefixRollback
        );
        assert_eq!(
            *publication_on_success,
            ResourceObservation::ResultPublication
        );
    }

    #[test]
    fn iterate_retains_step_call_without_scc_resolution() {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let step = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        add_definition(
            &mut module,
            "iterate.callee",
            DefinitionKind::Function,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "iterate.caller",
            DefinitionKind::Function,
            iterate,
        );
        let program = build(&module).unwrap();
        let OperationalStructureExpr::Iterate { step, .. } =
            &program.definition(caller).unwrap().structure
        else {
            panic!("Iterate must remain an explicit structural loop");
        };
        let OperationalStructureExpr::EvaluateThenCall { call, .. } = &step.structure else {
            panic!("Iterate step call must stay symbolic");
        };
        assert_eq!(call.edge, CallableEdge::Direct(DefId::new(0)));
    }

    #[test]
    fn closure_and_recursive_callable_construction_do_not_execute_helper_bodies() {
        for recursive in [false, true] {
            let mut graph = MonoCatGraph::new();
            let helper_root = leaf(&mut graph, PrimitiveId::I64AddChecked);
            let construction = if recursive {
                graph.add_node(
                    MonoCatNode::CatFix {
                        func: DefId::new(0),
                    },
                    SourceAnchor::Synthetic,
                )
            } else {
                graph.add_node(
                    MonoCatNode::CatCurry {
                        func: DefId::new(0),
                        captures: smallvec![],
                    },
                    SourceAnchor::Synthetic,
                )
            };
            let mut module = MonoCatModule::new(graph);
            let helper = add_definition(
                &mut module,
                if recursive {
                    "fix.helper"
                } else {
                    "curry.helper"
                },
                DefinitionKind::Closure,
                helper_root,
            );
            let owner = add_definition(
                &mut module,
                if recursive {
                    "fix.owner"
                } else {
                    "curry.owner"
                },
                DefinitionKind::Function,
                construction,
            );
            declare_i64_protocol(&mut module, &[helper, owner]);
            let program = build(&module).unwrap();
            let owner_structure = program.definition(owner).unwrap();
            assert_eq!(owner_structure.structure, OperationalStructureExpr::Leaf);
            assert_eq!(owner_structure.node, construction);
            assert_ne!(owner_structure.node, helper_root);
        }
    }

    #[test]
    fn current_closure_construction_is_a_leaf_until_recursive_call_authority() {
        let mut graph = MonoCatGraph::new();
        let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let fix = graph.add_node(
            MonoCatNode::CatFix {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "current.helper",
            DefinitionKind::Closure,
            current,
        );
        let owner = add_definition(&mut module, "current.owner", DefinitionKind::Function, fix);
        declare_i64_protocol(&mut module, &[helper, owner]);
        let program = build(&module).unwrap();
        assert_eq!(
            program.definition(helper).unwrap().structure,
            OperationalStructureExpr::Leaf
        );
        assert_eq!(
            program.definition(owner).unwrap().structure,
            OperationalStructureExpr::Leaf
        );
    }

    #[test]
    fn rc_bookkeeping_preserves_child_evaluation_without_adding_local_behavior() {
        let mut graph = MonoCatGraph::new();
        let value = leaf(&mut graph, PrimitiveId::I64AddChecked);
        let root = graph.add_node(
            MonoCatNode::RcInc {
                value,
                cascade: None,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "rc", DefinitionKind::Function, root);
        let program = build(&module).unwrap();
        let root = program.definition(definition).unwrap();
        assert_eq!(
            root.local.intrinsic,
            crate::compiler::effect_audit::OperationalSummary::total_and_observation_free()
        );
        let OperationalStructureExpr::Seq(children) = &root.structure else {
            panic!("RC bookkeeping must preserve child evaluation");
        };
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].node, value);
        assert_eq!(
            children[0].local.intrinsic.failure.totality,
            Totality::StatusPartial
        );
    }

    #[test]
    fn arena_noise_does_not_change_owner_relative_occurrence_paths() {
        fn fixture(noise: usize) -> (MonoCatModule, DefId) {
            let mut graph = MonoCatGraph::new();
            for _ in 0..noise {
                graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
            }
            let shared = leaf(&mut graph, PrimitiveId::BoolNot);
            let root = graph.add_node(
                MonoCatNode::CatFanout {
                    left: shared,
                    right: shared,
                },
                SourceAnchor::Synthetic,
            );
            let mut module = MonoCatModule::new(graph);
            let definition = add_definition(
                &mut module,
                "noise-independent",
                DefinitionKind::Function,
                root,
            );
            (module, definition)
        }
        let (first_module, first_definition) = fixture(0);
        let (second_module, second_definition) = fixture(7);
        let first = build(&first_module).unwrap();
        let second = build(&second_module).unwrap();
        let paths = |program: &StructuralOperationalProgram, definition| {
            let OperationalStructureExpr::Seq(children) =
                &program.definition(definition).unwrap().structure
            else {
                panic!("expected fanout");
            };
            children
                .iter()
                .map(|child| child.occurrence.structural_path.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            paths(&first, first_definition),
            paths(&second, second_definition)
        );
        assert_ne!(
            first.definition(first_definition).unwrap().node,
            second.definition(second_definition).unwrap().node
        );
    }

    #[test]
    fn operational_occurrence_expansion_is_bounded() {
        let mut graph = MonoCatGraph::new();
        let shared = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: shared,
                right: shared,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        add_definition(&mut module, "budget", DefinitionKind::Function, root);
        let topology = build_topology_for_test(&module).unwrap();
        assert_eq!(
            build_structural_program(&module, &topology, 2).unwrap_err(),
            StructuralOperationalError::OperationalOccurrenceBudgetExceeded { budget: 2 }
        );
    }
}
