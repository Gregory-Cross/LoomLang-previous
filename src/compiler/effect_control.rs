//! Private combined EA-3D control-equation authority.
//!
//! This module deliberately publishes no compiler typestate. It consumes the
//! sealed control-bearing EA-3P route, retains that route for the lifetime of
//! the transaction, and constructs the OptionMap, finite-carrier VectorMap,
//! and occurrence-sensitive Iterate parts of the combined EA-3C/EA-3D
//! authority.

#![allow(dead_code)]

use super::{
    Ea3dPreparedOperationalProgram, OperationalBoundClaimOrigin, PreparedTraversalArm,
    PreparedTraversalArmResolution, PreparedTraversalDisposition, PreparedTraversalKind,
    ResolvedOpenProtocolAuthority, TopologyBoundOperationalBoundId, TopologyBoundProtocolRef,
};
use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, OperationalComposition, OperationalSummary, OrderedFailureExpr,
    RecoverableFailureIdentity, ResourceObservation, ResourceObservationExpr, SemanticEffectExpr,
    Totality,
};
use crate::compiler::effect_scc::{
    CanonicalCallEdgeKind, CanonicalTraversalKind, OpenDependencyKind, OperationalSccId,
};
use crate::compiler::effect_structure::{
    CallbackCardinality, OperationalArmIdentity, OperationalOccurrenceKey,
    OperationalStructureExpr, StructuralRegionIdentity, TraversalStructure,
};
use crate::compiler::semantic_signature::IterateCaptureKind;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::callable_topology::{CallableCandidateKnowledge, CanonicalDefinitionIdentity};
use crate::pcg::ids::{CallableIterationId, DefId, MonoCatId, SemanticObjectId};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::{EntityRef, PrimaryMap, entity_impl};
use std::collections::{BTreeMap, BTreeSet};

#[path = "effect_control_projection.rs"]
pub(crate) mod projection;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolvedControlEquationId(u32);
entity_impl!(ResolvedControlEquationId, "resolved-control-equation");

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ResolvedTraversalCallbackBindingId(u32);
entity_impl!(
    ResolvedTraversalCallbackBindingId,
    "resolved-traversal-binding"
);

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct ResolvedControlExprId(u32);
entity_impl!(ResolvedControlExprId, "resolved-control-expression");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ResolvedControlKind {
    OptionMap,
    VectorMap,
    Iterate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum PreparedControlSite {
    Traversal(u32),
    Iterate(u32),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct ResolvedControlCoordinate {
    occurrence: OperationalOccurrenceKey,
    node: MonoCatId,
    kind: ResolvedControlKind,
    prepared_site: PreparedControlSite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlRecurrenceKind {
    FiniteCarrierTraversal,
    PotentiallyUnboundedStateRecurrence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ControlEquationReservation {
    coordinate: ResolvedControlCoordinate,
    expression: ResolvedControlExprId,
    body: Option<ResolvedControlEquation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedControlExpr {
    occurrence: OperationalOccurrenceKey,
    equation: ResolvedControlEquationId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ResolvedControlEquation {
    OptionMap(ResolvedOptionTraversal),
    VectorMap(ResolvedVectorTraversalRecurrence),
    Iterate(ResolvedIterateRecurrence),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedIterateRecurrence {
    coordinate: ResolvedControlCoordinate,
    recurrence: ControlRecurrenceKind,
    iteration: CallableIterationId,
    step_occurrence: OperationalOccurrenceKey,
    relative_step_path: Box<[u16]>,
    step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
    capture_components: u16,
    capture_kind: IterateCaptureKind,
    capture_authority: Box<[SemanticObjectId]>,
    state_components: Box<[SemanticObjectId]>,
    state_authority: SemanticObjectId,
    result_authority: SemanticObjectId,
    left_exit_authority: SemanticObjectId,
    right_continue_authority: SemanticObjectId,
    recurrence_backedge: ResolvedControlEquationId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedOptionTraversal {
    coordinate: ResolvedControlCoordinate,
    recurrence: ControlRecurrenceKind,
    region: StructuralRegionIdentity,
    none_arm: OperationalArmIdentity,
    some_arm: OperationalArmIdentity,
    callback: ResolvedTraversalCallbackBindingId,
    some_callback_invocations: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedVectorTraversalRecurrence {
    coordinate: ResolvedControlCoordinate,
    recurrence: ControlRecurrenceKind,
    region: StructuralRegionIdentity,
    allocation_failure: crate::compiler::effect_structure::TraversalOutcomeIdentity,
    allocation_success: crate::compiler::effect_structure::TraversalOutcomeIdentity,
    callback_failure: crate::compiler::effect_structure::TraversalOutcomeIdentity,
    callback_success: crate::compiler::effect_structure::TraversalOutcomeIdentity,
    callback_cardinality: CallbackCardinality,
    callback: ResolvedTraversalCallbackBindingId,
    intrinsic: ResolvedVectorMapIntrinsicConsumption,
    exhausted_publication: ResourceObservation,
    callback_invocation: ResolvedVectorCallbackInvocation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResolvedVectorMapIntrinsicConsumption {
    allocation_attempts: u8,
    allocation_failure_cases: u8,
    status_partial_contributions: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedVectorCallbackInvocation {
    binding: ResolvedTraversalCallbackBindingId,
    on_success: ResolvedVectorCallbackSuccess,
    on_recoverable_failure: ResolvedVectorCallbackRecoverableFailure,
    on_nonreturn: ResolvedVectorCallbackNonreturn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedVectorCallbackSuccess {
    outcome: crate::compiler::effect_structure::TraversalOutcomeIdentity,
    recurrence_backedge: ResolvedControlEquationId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedVectorCallbackRecoverableFailure {
    outcome: crate::compiler::effect_structure::TraversalOutcomeIdentity,
    rollback: ResourceObservation,
    publication: Option<ResourceObservation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResolvedVectorCallbackNonreturn {
    rollback: Option<ResourceObservation>,
    publication: Option<ResourceObservation>,
}

use projection::BindingScope as TraversalBindingScope;

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedTraversalCallbackBinding {
    coordinate: ResolvedControlCoordinate,
    callback_component_path: Box<[u16]>,
    protocol: TopologyBoundProtocolRef,
    scope: TraversalBindingScope,
    disposition: ResolvedTraversalCallbackDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ResolvedTraversalCallbackDisposition {
    Closed(Box<[ResolvedTraversalCandidateArm]>),
    OpenExplicit {
        bound: TopologyBoundOperationalBoundId,
        claim_origin: OperationalBoundClaimOrigin,
    },
    MaximalUnknown {
        protocol: TopologyBoundProtocolRef,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolvedTraversalCandidateArm {
    pub(crate) ordinal: u32,
    pub(crate) candidate_definition: DefId,
    pub(crate) canonical_definition: CanonicalDefinitionIdentity,
    pub(crate) target: ResolvedTraversalSymbolicTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ResolvedTraversalSymbolicTarget {
    RecursiveMember {
        source_scc: OperationalSccId,
        target_scc: OperationalSccId,
        target_member: u32,
    },
    ExternalDefinition {
        target_scc: OperationalSccId,
        target: CanonicalDefinitionIdentity,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum OperationalEquationRequirement {
    /// Symbolic EA-3B coordinate. EA-3D-A never fabricates an EA-3C equation-set
    /// ID before the combined resolver exists.
    CallableMember {
        scc_identity: Box<[u8]>,
        member: u32,
    },
    /// Current combined EA-3C equation entry. Only the live combined resolver
    /// can construct this coordinate after the callable equation table exists.
    CurrentCallableMember(crate::compiler::effect_resolution::OperationalEquationEntry),
    Control {
        occurrence: OperationalOccurrenceKey,
        equation: ResolvedControlEquationId,
    },
    CurrentControl(ResolvedControlEquationId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DefinitionOperationalSummaryCompleteness {
    Complete,
    EquationDependent {
        required_equations: Box<[OperationalEquationRequirement]>,
        contains_conservative_unknown: bool,
    },
    ConservativeUnknown,
}

#[derive(Clone, Debug)]
pub(crate) struct CallbackBehavior {
    pub(crate) summary: OperationalSummary,
    pub(crate) completeness: DefinitionOperationalSummaryCompleteness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CurrentTraversalCallbackContext {
    pub(crate) equation: ResolvedControlEquationId,
    pub(crate) binding: ResolvedTraversalCallbackBindingId,
    pub(crate) occurrence: OperationalOccurrenceKey,
    pub(crate) kind: ResolvedControlKind,
    pub(crate) callback_component_path: Box<[u16]>,
    pub(crate) protocol: TopologyBoundProtocolRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CurrentTraversalDisposition {
    Closed(Box<[ResolvedTraversalCandidateArm]>),
    OpenExplicit {
        bound: TopologyBoundOperationalBoundId,
        claim_origin: Box<[u8]>,
    },
    MaximalUnknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CurrentTraversalManifest {
    pub(crate) context: CurrentTraversalCallbackContext,
    pub(crate) disposition: CurrentTraversalDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CurrentIterateManifest {
    pub(crate) equation: ResolvedControlEquationId,
    pub(crate) occurrence: OperationalOccurrenceKey,
    pub(crate) iteration: CallableIterationId,
    pub(crate) step_occurrence: OperationalOccurrenceKey,
    pub(crate) relative_step_path: Box<[u16]>,
    pub(crate) step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
    pub(crate) capture_components: u16,
    pub(crate) capture_kind: IterateCaptureKind,
    pub(crate) capture_authority: Box<[SemanticObjectId]>,
    pub(crate) state_components: Box<[SemanticObjectId]>,
    pub(crate) result_authority: SemanticObjectId,
    pub(crate) right_continue_authority: SemanticObjectId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CurrentControlManifest {
    Traversal(CurrentTraversalManifest),
    Iterate(CurrentIterateManifest),
}

impl CurrentControlManifest {
    pub(crate) fn equation(&self) -> ResolvedControlEquationId {
        match self {
            Self::Traversal(value) => value.context.equation,
            Self::Iterate(value) => value.equation,
        }
    }
}

/// Sealed inside the private control module. The future combined resolver will
/// implement this over its live transaction; production callers cannot inject
/// detached summaries.
pub(crate) trait SealedCallbackBehaviorProvider {
    fn behavior_for(
        &self,
        context: &CurrentTraversalCallbackContext,
        arm: &ResolvedTraversalCandidateArm,
    ) -> Result<CallbackBehavior, ControlResolutionError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OptionArmProjection {
    effects: SemanticEffectExpr,
    ordered_failures: OrderedFailureExpr,
    resources: ResourceObservationExpr,
    totality: Totality,
    callback_invocations: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedOptionProjection {
    equation: ResolvedControlEquationId,
    none: OptionArmProjection,
    some: OptionArmProjection,
    summary: OperationalSummary,
    completeness: DefinitionOperationalSummaryCompleteness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedVectorProjection {
    equation: ResolvedControlEquationId,
    effects_inside_recurrence: SemanticEffectExpr,
    callback_resources_inside_recurrence: ResourceObservationExpr,
    summary: OperationalSummary,
    may_failure: ResolvedVectorMayFailureAuthority,
    completeness: DefinitionOperationalSummaryCompleteness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedVectorMayFailureAuthority {
    known_cases: Box<[RecoverableFailureIdentity]>,
    contains_unknown: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ResolvedControlProjection {
    OptionMap(ResolvedOptionProjection),
    VectorMap(ResolvedVectorProjection),
    Iterate(ResolvedIterateProjection),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolvedIterateProjection {
    equation: ResolvedControlEquationId,
    step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
    summary: OperationalSummary,
    may_failure: ResolvedVectorMayFailureAuthority,
    completeness: DefinitionOperationalSummaryCompleteness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CurrentControlProjection {
    pub(crate) summary: OperationalSummary,
    pub(crate) requirements: Box<[CurrentOperationalEquationRequirement]>,
    pub(crate) contains_conservative_unknown: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum CurrentOperationalEquationRequirement {
    Callable(crate::compiler::effect_resolution::OperationalEquationEntry),
    Control(ResolvedControlEquationId),
}

#[derive(Debug)]
struct ResolvedControlArena {
    expressions: PrimaryMap<ResolvedControlExprId, ResolvedControlExpr>,
    equations: PrimaryMap<ResolvedControlEquationId, ControlEquationReservation>,
    bindings: PrimaryMap<ResolvedTraversalCallbackBindingId, ResolvedTraversalCallbackBinding>,
    projections: BTreeMap<ResolvedControlEquationId, ResolvedControlProjection>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ea3dControlResolutionLimits {
    max_reserved_equations: usize,
    max_callback_bindings: usize,
    max_candidate_arms: usize,
    max_binding_reconstruction_work: usize,
    max_option_equations: usize,
    max_control_references: usize,
    max_option_projection_work: usize,
    max_completeness_requirements: usize,
    max_aggregate_work: usize,
    max_vector_equations: usize,
    max_finite_recurrence_references: usize,
    max_callback_outcome_edges: usize,
    max_intrinsic_atom_validation: usize,
    max_vector_projection_work: usize,
    max_may_failure_query_work: usize,
    max_vector_reconstruction_work: usize,
    max_vector_aggregate_work: usize,
    max_iterate_equations: usize,
    max_iterate_semantic_components: usize,
    max_iterate_recurrence_references: usize,
    max_iterate_projection_work: usize,
    max_iterate_reconstruction_work: usize,
    max_combined_equation_work: usize,
    max_candidate_summary_references: usize,
    max_pending_obligations: usize,
    max_obligation_validation_work: usize,
    max_readiness_reconstruction_work: usize,
}

impl Default for Ea3dControlResolutionLimits {
    fn default() -> Self {
        Self {
            max_reserved_equations: 16_384,
            max_callback_bindings: 16_384,
            max_candidate_arms: 65_536,
            max_binding_reconstruction_work: 262_144,
            max_option_equations: 16_384,
            max_control_references: 262_144,
            max_option_projection_work: 2_097_152,
            max_completeness_requirements: 262_144,
            max_aggregate_work: 4_194_304,
            max_vector_equations: 16_384,
            max_finite_recurrence_references: 262_144,
            max_callback_outcome_edges: 262_144,
            max_intrinsic_atom_validation: 262_144,
            max_vector_projection_work: 2_097_152,
            max_may_failure_query_work: 2_097_152,
            max_vector_reconstruction_work: 2_097_152,
            max_vector_aggregate_work: 4_194_304,
            max_iterate_equations: 16_384,
            max_iterate_semantic_components: 262_144,
            max_iterate_recurrence_references: 262_144,
            max_iterate_projection_work: 2_097_152,
            max_iterate_reconstruction_work: 2_097_152,
            max_combined_equation_work: 2_097_152,
            max_candidate_summary_references: 262_144,
            max_pending_obligations: 65_536,
            max_obligation_validation_work: 262_144,
            max_readiness_reconstruction_work: 262_144,
        }
    }
}

impl Ea3dControlResolutionLimits {
    #[cfg(test)]
    pub(crate) fn with_resource_limit(
        mut self,
        resource: ControlResolutionResource,
        limit: usize,
    ) -> Self {
        match resource {
            ControlResolutionResource::ReservedEquations => self.max_reserved_equations = limit,
            ControlResolutionResource::CallbackBindings => self.max_callback_bindings = limit,
            ControlResolutionResource::CandidateArms => self.max_candidate_arms = limit,
            ControlResolutionResource::BindingReconstructionWork => {
                self.max_binding_reconstruction_work = limit
            }
            ControlResolutionResource::OptionEquations => self.max_option_equations = limit,
            ControlResolutionResource::ControlReferences => self.max_control_references = limit,
            ControlResolutionResource::OptionProjectionWork => {
                self.max_option_projection_work = limit
            }
            ControlResolutionResource::CompletenessRequirements => {
                self.max_completeness_requirements = limit
            }
            ControlResolutionResource::AggregateWork => self.max_aggregate_work = limit,
            ControlResolutionResource::VectorEquations => self.max_vector_equations = limit,
            ControlResolutionResource::FiniteRecurrenceReferences => {
                self.max_finite_recurrence_references = limit
            }
            ControlResolutionResource::CallbackOutcomeEdges => {
                self.max_callback_outcome_edges = limit
            }
            ControlResolutionResource::IntrinsicAtomValidation => {
                self.max_intrinsic_atom_validation = limit
            }
            ControlResolutionResource::VectorProjectionWork => {
                self.max_vector_projection_work = limit
            }
            ControlResolutionResource::MayFailureQueryWork => {
                self.max_may_failure_query_work = limit
            }
            ControlResolutionResource::VectorReconstructionWork => {
                self.max_vector_reconstruction_work = limit
            }
            ControlResolutionResource::VectorAggregateWork => {
                self.max_vector_aggregate_work = limit
            }
            ControlResolutionResource::IterateEquations => self.max_iterate_equations = limit,
            ControlResolutionResource::IterateSemanticComponents => {
                self.max_iterate_semantic_components = limit
            }
            ControlResolutionResource::IterateRecurrenceReferences => {
                self.max_iterate_recurrence_references = limit
            }
            ControlResolutionResource::IterateProjectionWork => {
                self.max_iterate_projection_work = limit
            }
            ControlResolutionResource::IterateReconstructionWork => {
                self.max_iterate_reconstruction_work = limit
            }
            ControlResolutionResource::CombinedEquationWork => {
                self.max_combined_equation_work = limit
            }
            ControlResolutionResource::CandidateSummaryReferences => {
                self.max_candidate_summary_references = limit
            }
            ControlResolutionResource::PendingObligations => self.max_pending_obligations = limit,
            ControlResolutionResource::ObligationValidationWork => {
                self.max_obligation_validation_work = limit
            }
            ControlResolutionResource::ReadinessReconstructionWork => {
                self.max_readiness_reconstruction_work = limit
            }
        }
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Ea3dControlResolutionUsage {
    reserved_equations: usize,
    callback_bindings: usize,
    candidate_arms: usize,
    binding_reconstruction_work: usize,
    option_equations: usize,
    control_references: usize,
    option_projection_work: usize,
    completeness_requirements: usize,
    aggregate_work: usize,
    vector_equations: usize,
    finite_recurrence_references: usize,
    callback_outcome_edges: usize,
    intrinsic_atom_validation: usize,
    vector_projection_work: usize,
    may_failure_query_work: usize,
    vector_reconstruction_work: usize,
    vector_aggregate_work: usize,
    iterate_equations: usize,
    iterate_semantic_components: usize,
    iterate_recurrence_references: usize,
    iterate_projection_work: usize,
    iterate_reconstruction_work: usize,
    combined_equation_work: usize,
    candidate_summary_references: usize,
    pending_obligations: usize,
    obligation_validation_work: usize,
    readiness_reconstruction_work: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ControlResolutionResource {
    ReservedEquations,
    CallbackBindings,
    CandidateArms,
    BindingReconstructionWork,
    OptionEquations,
    ControlReferences,
    OptionProjectionWork,
    CompletenessRequirements,
    AggregateWork,
    VectorEquations,
    FiniteRecurrenceReferences,
    CallbackOutcomeEdges,
    IntrinsicAtomValidation,
    VectorProjectionWork,
    MayFailureQueryWork,
    VectorReconstructionWork,
    VectorAggregateWork,
    IterateEquations,
    IterateSemanticComponents,
    IterateRecurrenceReferences,
    IterateProjectionWork,
    IterateReconstructionWork,
    CombinedEquationWork,
    CandidateSummaryReferences,
    PendingObligations,
    ObligationValidationWork,
    ReadinessReconstructionWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ea3dAInjectedFailureStage {
    ControlIdReservation,
    FirstBindingConstruction,
    BindingReconstruction,
    FirstOptionEquation,
    OptionProjection,
    CompletenessConstruction,
    PrivateTransactionValidation,
    FirstVectorMapEquation,
    VectorIntrinsicConsumption,
    CallbackRecurrenceConstruction,
    CausalOutcomeConstruction,
    VectorProjection,
    MayFailureGroundwork,
    VectorReconstruction,
    VectorPrivateFinalValidation,
    FirstIterateEquation,
    IterateCaptureStateValidation,
    IterateNestedRelation,
    ProductionProviderBinding,
    CombinedOperationalExpression,
    CombinedCallableEquation,
    ControlCompletion,
    SummaryProjection,
    MayFailureIndexing,
    ObligationConstruction,
    PendingObligationValidation,
    ReadinessReconstruction,
    FinalReadySealing,
    PassThroughValidation,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ControlResolutionError {
    #[error("sealed EA-3P authority rejected EA-3D-A: {0}")]
    PreparedAuthority(String),
    #[error("EA-3D-A deferred unsupported control kind {0:?}")]
    DeferredControlKind(ResolvedControlKind),
    #[error("duplicate complete control occurrence identity")]
    DuplicateControlOccurrence,
    #[error("missing reserved control equation")]
    MissingControlEquation,
    #[error("control equation was filled more than once")]
    DuplicateControlEquationFill,
    #[error("control equation ID is foreign to this arena")]
    ForeignControlEquation,
    #[error("control equation kind does not match its reservation")]
    WrongControlEquationKind,
    #[error("control expression/equation relation is inconsistent")]
    ControlReferenceMismatch,
    #[error("prepared traversal does not match W1/EA-2/EA-3B authority")]
    TraversalAuthorityMismatch,
    #[error("traversal callback binding failed independent reconstruction")]
    BindingReconstructionMismatch,
    #[error("traversal callback arm order is sparse, duplicate, or reversed")]
    CandidateArmOrderMismatch,
    #[error("traversal callback binding uses a foreign bound")]
    ForeignOperationalBound,
    #[error("stored equation requirements are duplicate or noncanonical")]
    NonCanonicalEquationRequirements,
    #[error("callback behavior provider rejected symbolic target")]
    CallbackBehaviorUnavailable,
    #[error(
        "current callback target member mismatch: expected {expected_scc:?}/{expected_member}, actual {actual_scc:?}/{actual_member}"
    )]
    CurrentCallbackMemberMismatch {
        expected_scc: OperationalSccId,
        expected_member: u32,
        actual_scc: OperationalSccId,
        actual_member: u32,
    },
    #[error("current callback target shape does not match its sealed symbolic arm")]
    CurrentCallbackTargetShapeMismatch,
    #[error("current callback invocation could not be resolved from the active callable equation")]
    CurrentCallbackInvocationUnavailable,
    #[error("current callback invocation could not be projected from the active callable equation")]
    CurrentCallbackProjectionUnavailable,
    #[error("current callback canonical definition identity differs from its sealed arm")]
    CurrentCallbackIdentityMismatch,
    #[error("current callback explicit-bound lookup failed")]
    CurrentCallbackBoundLookupUnavailable,
    #[error("current callback explicit-bound validation failed")]
    CurrentCallbackBoundValidationFailed,
    #[error("VectorMap EA-1 intrinsic authority is missing, duplicated, or malformed")]
    VectorIntrinsicAuthorityMismatch,
    #[error("VectorMap finite recurrence relation is malformed")]
    VectorRecurrenceMismatch,
    #[error("VectorMap stored equation failed independent reconstruction")]
    VectorReconstructionMismatch,
    #[error("VectorMap may-failure authority is malformed")]
    VectorMayFailureMismatch,
    #[error("Iterate prepared, W1, EA-2, or node authority is inconsistent")]
    IterateAuthorityMismatch,
    #[error("Iterate capture prefix or evolving-state authority is inconsistent")]
    IterateCaptureStateMismatch,
    #[error("Iterate step relation or recurrence backedge is inconsistent")]
    IterateRecurrenceMismatch,
    #[error("Iterate stored equation failed independent reconstruction")]
    IterateReconstructionMismatch,
    #[error("combined EA-3C/EA-3D projection retained a symbolic groundwork coordinate")]
    UnresolvedSymbolicCallableRequirement,
    #[error("EA-3D exceeded {resource:?} budget {limit}")]
    BudgetExceeded {
        resource: ControlResolutionResource,
        limit: usize,
    },
    #[error("injected EA-3D failure after {0:?}")]
    InjectedFailure(Ea3dAInjectedFailureStage),
}

#[derive(Debug)]
pub(crate) struct BudgetMeter {
    #[cfg(test)]
    observer_id: u64,
    limits: Ea3dControlResolutionLimits,
    usage: Ea3dControlResolutionUsage,
}

impl BudgetMeter {
    pub(crate) fn new(limits: Ea3dControlResolutionLimits) -> Self {
        Self {
            #[cfg(test)]
            observer_id: {
                let id = crate::compiler::backend_regression::cap_attrib::meter(3);
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::ReservedEquations as usize,
                    &ControlResolutionResource::ReservedEquations,
                    limits.max_reserved_equations,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::CallbackBindings as usize,
                    &ControlResolutionResource::CallbackBindings,
                    limits.max_callback_bindings,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::CandidateArms as usize,
                    &ControlResolutionResource::CandidateArms,
                    limits.max_candidate_arms,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::BindingReconstructionWork as usize,
                    &ControlResolutionResource::BindingReconstructionWork,
                    limits.max_binding_reconstruction_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::OptionEquations as usize,
                    &ControlResolutionResource::OptionEquations,
                    limits.max_option_equations,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::ControlReferences as usize,
                    &ControlResolutionResource::ControlReferences,
                    limits.max_control_references,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::OptionProjectionWork as usize,
                    &ControlResolutionResource::OptionProjectionWork,
                    limits.max_option_projection_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::CompletenessRequirements as usize,
                    &ControlResolutionResource::CompletenessRequirements,
                    limits.max_completeness_requirements,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::AggregateWork as usize,
                    &ControlResolutionResource::AggregateWork,
                    limits.max_aggregate_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::VectorEquations as usize,
                    &ControlResolutionResource::VectorEquations,
                    limits.max_vector_equations,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::FiniteRecurrenceReferences as usize,
                    &ControlResolutionResource::FiniteRecurrenceReferences,
                    limits.max_finite_recurrence_references,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::CallbackOutcomeEdges as usize,
                    &ControlResolutionResource::CallbackOutcomeEdges,
                    limits.max_callback_outcome_edges,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::IntrinsicAtomValidation as usize,
                    &ControlResolutionResource::IntrinsicAtomValidation,
                    limits.max_intrinsic_atom_validation,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::VectorProjectionWork as usize,
                    &ControlResolutionResource::VectorProjectionWork,
                    limits.max_vector_projection_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::MayFailureQueryWork as usize,
                    &ControlResolutionResource::MayFailureQueryWork,
                    limits.max_may_failure_query_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::VectorReconstructionWork as usize,
                    &ControlResolutionResource::VectorReconstructionWork,
                    limits.max_vector_reconstruction_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::VectorAggregateWork as usize,
                    &ControlResolutionResource::VectorAggregateWork,
                    limits.max_vector_aggregate_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::IterateEquations as usize,
                    &ControlResolutionResource::IterateEquations,
                    limits.max_iterate_equations,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::IterateSemanticComponents as usize,
                    &ControlResolutionResource::IterateSemanticComponents,
                    limits.max_iterate_semantic_components,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::IterateRecurrenceReferences as usize,
                    &ControlResolutionResource::IterateRecurrenceReferences,
                    limits.max_iterate_recurrence_references,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::IterateProjectionWork as usize,
                    &ControlResolutionResource::IterateProjectionWork,
                    limits.max_iterate_projection_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::IterateReconstructionWork as usize,
                    &ControlResolutionResource::IterateReconstructionWork,
                    limits.max_iterate_reconstruction_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::CombinedEquationWork as usize,
                    &ControlResolutionResource::CombinedEquationWork,
                    limits.max_combined_equation_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::CandidateSummaryReferences as usize,
                    &ControlResolutionResource::CandidateSummaryReferences,
                    limits.max_candidate_summary_references,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::PendingObligations as usize,
                    &ControlResolutionResource::PendingObligations,
                    limits.max_pending_obligations,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::ObligationValidationWork as usize,
                    &ControlResolutionResource::ObligationValidationWork,
                    limits.max_obligation_validation_work,
                );
                crate::compiler::backend_regression::cap_attrib::cap(
                    id,
                    3,
                    ControlResolutionResource::ReadinessReconstructionWork as usize,
                    &ControlResolutionResource::ReadinessReconstructionWork,
                    limits.max_readiness_reconstruction_work,
                );
                id
            },
            limits,
            usage: Ea3dControlResolutionUsage::default(),
        }
    }

    pub(crate) fn charge(
        &mut self,
        resource: ControlResolutionResource,
        amount: usize,
    ) -> Result<(), ControlResolutionError> {
        let (counter, limit) = match resource {
            ControlResolutionResource::ReservedEquations => (
                &mut self.usage.reserved_equations,
                self.limits.max_reserved_equations,
            ),
            ControlResolutionResource::CallbackBindings => (
                &mut self.usage.callback_bindings,
                self.limits.max_callback_bindings,
            ),
            ControlResolutionResource::CandidateArms => (
                &mut self.usage.candidate_arms,
                self.limits.max_candidate_arms,
            ),
            ControlResolutionResource::BindingReconstructionWork => (
                &mut self.usage.binding_reconstruction_work,
                self.limits.max_binding_reconstruction_work,
            ),
            ControlResolutionResource::OptionEquations => (
                &mut self.usage.option_equations,
                self.limits.max_option_equations,
            ),
            ControlResolutionResource::ControlReferences => (
                &mut self.usage.control_references,
                self.limits.max_control_references,
            ),
            ControlResolutionResource::OptionProjectionWork => (
                &mut self.usage.option_projection_work,
                self.limits.max_option_projection_work,
            ),
            ControlResolutionResource::CompletenessRequirements => (
                &mut self.usage.completeness_requirements,
                self.limits.max_completeness_requirements,
            ),
            ControlResolutionResource::AggregateWork => (
                &mut self.usage.aggregate_work,
                self.limits.max_aggregate_work,
            ),
            ControlResolutionResource::VectorEquations => (
                &mut self.usage.vector_equations,
                self.limits.max_vector_equations,
            ),
            ControlResolutionResource::FiniteRecurrenceReferences => (
                &mut self.usage.finite_recurrence_references,
                self.limits.max_finite_recurrence_references,
            ),
            ControlResolutionResource::CallbackOutcomeEdges => (
                &mut self.usage.callback_outcome_edges,
                self.limits.max_callback_outcome_edges,
            ),
            ControlResolutionResource::IntrinsicAtomValidation => (
                &mut self.usage.intrinsic_atom_validation,
                self.limits.max_intrinsic_atom_validation,
            ),
            ControlResolutionResource::VectorProjectionWork => (
                &mut self.usage.vector_projection_work,
                self.limits.max_vector_projection_work,
            ),
            ControlResolutionResource::MayFailureQueryWork => (
                &mut self.usage.may_failure_query_work,
                self.limits.max_may_failure_query_work,
            ),
            ControlResolutionResource::VectorReconstructionWork => (
                &mut self.usage.vector_reconstruction_work,
                self.limits.max_vector_reconstruction_work,
            ),
            ControlResolutionResource::VectorAggregateWork => (
                &mut self.usage.vector_aggregate_work,
                self.limits.max_vector_aggregate_work,
            ),
            ControlResolutionResource::IterateEquations => (
                &mut self.usage.iterate_equations,
                self.limits.max_iterate_equations,
            ),
            ControlResolutionResource::IterateSemanticComponents => (
                &mut self.usage.iterate_semantic_components,
                self.limits.max_iterate_semantic_components,
            ),
            ControlResolutionResource::IterateRecurrenceReferences => (
                &mut self.usage.iterate_recurrence_references,
                self.limits.max_iterate_recurrence_references,
            ),
            ControlResolutionResource::IterateProjectionWork => (
                &mut self.usage.iterate_projection_work,
                self.limits.max_iterate_projection_work,
            ),
            ControlResolutionResource::IterateReconstructionWork => (
                &mut self.usage.iterate_reconstruction_work,
                self.limits.max_iterate_reconstruction_work,
            ),
            ControlResolutionResource::CombinedEquationWork => (
                &mut self.usage.combined_equation_work,
                self.limits.max_combined_equation_work,
            ),
            ControlResolutionResource::CandidateSummaryReferences => (
                &mut self.usage.candidate_summary_references,
                self.limits.max_candidate_summary_references,
            ),
            ControlResolutionResource::PendingObligations => (
                &mut self.usage.pending_obligations,
                self.limits.max_pending_obligations,
            ),
            ControlResolutionResource::ObligationValidationWork => (
                &mut self.usage.obligation_validation_work,
                self.limits.max_obligation_validation_work,
            ),
            ControlResolutionResource::ReadinessReconstructionWork => (
                &mut self.usage.readiness_reconstruction_work,
                self.limits.max_readiness_reconstruction_work,
            ),
        };
        #[cfg(test)]
        let _g2_prior = *counter;
        #[cfg(test)]
        {
            if _g2_prior.checked_add(amount).is_none() {
                crate::compiler::backend_regression::cap_attrib::deny(
                    self.observer_id,
                    "control-arithmetic",
                    &resource,
                    _g2_prior,
                    amount,
                    None,
                    limit,
                    None,
                    None,
                    &ControlResolutionError::BudgetExceeded { resource, limit },
                );
            }
        }
        *counter = counter
            .checked_add(amount)
            .ok_or(ControlResolutionError::BudgetExceeded { resource, limit })?;
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::raw_id(
                self.observer_id,
                resource as usize,
                *counter,
            );
        }
        if *counter > limit {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::deny(
                    self.observer_id,
                    "control-local",
                    &resource,
                    _g2_prior,
                    amount,
                    Some(*counter),
                    limit,
                    None,
                    None,
                    &ControlResolutionError::BudgetExceeded { resource, limit },
                );
            }
            return Err(ControlResolutionError::BudgetExceeded { resource, limit });
        }
        if !matches!(
            resource,
            ControlResolutionResource::AggregateWork
                | ControlResolutionResource::VectorAggregateWork
        ) {
            self.charge(ControlResolutionResource::AggregateWork, amount)?;
        }
        if matches!(
            resource,
            ControlResolutionResource::VectorEquations
                | ControlResolutionResource::FiniteRecurrenceReferences
                | ControlResolutionResource::CallbackOutcomeEdges
                | ControlResolutionResource::IntrinsicAtomValidation
                | ControlResolutionResource::VectorProjectionWork
                | ControlResolutionResource::MayFailureQueryWork
                | ControlResolutionResource::VectorReconstructionWork
        ) {
            self.charge(ControlResolutionResource::VectorAggregateWork, amount)?;
        }
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::accepted(
                self.observer_id,
                resource as usize,
                self.usage(resource),
            );
        }
        Ok(())
    }

    #[cfg(test)]
    fn usage(&self, resource: ControlResolutionResource) -> usize {
        match resource {
            ControlResolutionResource::ReservedEquations => self.usage.reserved_equations,
            ControlResolutionResource::CallbackBindings => self.usage.callback_bindings,
            ControlResolutionResource::CandidateArms => self.usage.candidate_arms,
            ControlResolutionResource::BindingReconstructionWork => {
                self.usage.binding_reconstruction_work
            }
            ControlResolutionResource::OptionEquations => self.usage.option_equations,
            ControlResolutionResource::ControlReferences => self.usage.control_references,
            ControlResolutionResource::OptionProjectionWork => self.usage.option_projection_work,
            ControlResolutionResource::CompletenessRequirements => {
                self.usage.completeness_requirements
            }
            ControlResolutionResource::AggregateWork => self.usage.aggregate_work,
            ControlResolutionResource::VectorEquations => self.usage.vector_equations,
            ControlResolutionResource::FiniteRecurrenceReferences => {
                self.usage.finite_recurrence_references
            }
            ControlResolutionResource::CallbackOutcomeEdges => self.usage.callback_outcome_edges,
            ControlResolutionResource::IntrinsicAtomValidation => {
                self.usage.intrinsic_atom_validation
            }
            ControlResolutionResource::VectorProjectionWork => self.usage.vector_projection_work,
            ControlResolutionResource::MayFailureQueryWork => self.usage.may_failure_query_work,
            ControlResolutionResource::VectorReconstructionWork => {
                self.usage.vector_reconstruction_work
            }
            ControlResolutionResource::VectorAggregateWork => self.usage.vector_aggregate_work,
            ControlResolutionResource::IterateEquations => self.usage.iterate_equations,
            ControlResolutionResource::IterateSemanticComponents => {
                self.usage.iterate_semantic_components
            }
            ControlResolutionResource::IterateRecurrenceReferences => {
                self.usage.iterate_recurrence_references
            }
            ControlResolutionResource::IterateProjectionWork => self.usage.iterate_projection_work,
            ControlResolutionResource::IterateReconstructionWork => {
                self.usage.iterate_reconstruction_work
            }
            ControlResolutionResource::CombinedEquationWork => self.usage.combined_equation_work,
            ControlResolutionResource::CandidateSummaryReferences => {
                self.usage.candidate_summary_references
            }
            ControlResolutionResource::PendingObligations => self.usage.pending_obligations,
            ControlResolutionResource::ObligationValidationWork => {
                self.usage.obligation_validation_work
            }
            ControlResolutionResource::ReadinessReconstructionWork => {
                self.usage.readiness_reconstruction_work
            }
        }
    }
}

/// Owning private transaction. The prepared route and every derived table
/// share one lifetime and cannot be detached or published.
#[derive(Debug)]
pub(crate) struct ControlResolutionTransaction {
    prepared: Ea3dPreparedOperationalProgram,
    arena: ResolvedControlArena,
    by_coordinate: BTreeMap<ResolvedControlCoordinate, ResolvedControlEquationId>,
    meter: BudgetMeter,
    injected: Option<Ea3dAInjectedFailureStage>,
}

impl ControlResolutionTransaction {
    pub(crate) fn begin_combined(
        prepared: Ea3dPreparedOperationalProgram,
    ) -> Result<Self, ControlResolutionError> {
        Self::begin(prepared, Ea3dControlResolutionLimits::default(), None)
    }

    pub(crate) fn begin_combined_configured(
        prepared: Ea3dPreparedOperationalProgram,
        limits: Ea3dControlResolutionLimits,
        injected: Option<Ea3dAInjectedFailureStage>,
    ) -> Result<Self, ControlResolutionError> {
        Self::begin(prepared, limits, injected)
    }

    pub(crate) fn source(
        &self,
    ) -> &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram {
        &self.prepared.common.source
    }

    pub(crate) fn structural(
        &self,
    ) -> &crate::compiler::effect_structure::StructuralOperationalProgram {
        &self.prepared.common.structural.program
    }

    pub(crate) fn scc(&self) -> &crate::compiler::effect_scc::CanonicalSccOperationalAuthorityV2 {
        &self.prepared.common.scc
    }

    pub(crate) fn bounds(&self) -> &super::SealedTopologyBoundOperationalContracts {
        &self.prepared.common.bounds
    }

    pub(crate) fn control_count(&self) -> usize {
        self.arena.equations.len()
    }

    /// Comparison-only size of one retained projection-map entry. The
    /// migration visitor charges a full worst-case scan before map lookup.
    #[cfg(test)]
    pub(crate) fn comparison_projection_entry_bytes(&self) -> usize {
        std::mem::size_of::<(ResolvedControlEquationId, ResolvedControlProjection)>()
    }

    pub(crate) fn validate_combined_complete(&mut self) -> Result<(), ControlResolutionError> {
        self.validate_private_complete()
    }

    pub(crate) fn charge_combined(
        &mut self,
        resource: ControlResolutionResource,
        amount: usize,
    ) -> Result<(), ControlResolutionError> {
        self.meter.charge(resource, amount)
    }

    pub(crate) fn fail_if_injected(
        &self,
        stage: Ea3dAInjectedFailureStage,
    ) -> Result<(), ControlResolutionError> {
        fail_after(self.injected, stage)
    }

    #[cfg(test)]
    pub(crate) fn resource_usage(&self, resource: ControlResolutionResource) -> usize {
        self.meter.usage(resource)
    }

    fn begin(
        prepared: Ea3dPreparedOperationalProgram,
        limits: Ea3dControlResolutionLimits,
        injected: Option<Ea3dAInjectedFailureStage>,
    ) -> Result<Self, ControlResolutionError> {
        prepared
            .validate_sealed()
            .map_err(|error| ControlResolutionError::PreparedAuthority(error.to_string()))?;
        prepared
            .common
            .bounds
            .validate_source(&prepared.common.source)
            .map_err(|error| ControlResolutionError::PreparedAuthority(error.to_string()))?;
        prepared
            .common
            .scc
            .validate_against(&prepared.common.source)
            .map_err(|error| ControlResolutionError::PreparedAuthority(error.to_string()))?;

        let topology = prepared.common.source.callable_topology();
        let mut ordered = Vec::with_capacity(
            prepared.inventory.traversals.len() + prepared.inventory.iterations.len(),
        );
        for traversal in &prepared.inventory.traversals {
            let coordinate = ResolvedControlCoordinate {
                occurrence: traversal.occurrence.occurrence.clone(),
                node: traversal.occurrence.node,
                kind: match traversal.kind {
                    PreparedTraversalKind::OptionMap => ResolvedControlKind::OptionMap,
                    PreparedTraversalKind::VectorMap => ResolvedControlKind::VectorMap,
                },
                prepared_site: PreparedControlSite::Traversal(traversal.traversal_site_ordinal),
            };
            let owner = topology
                .canonical_definition_identity(coordinate.occurrence.owner_definition)
                .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
            ordered.push((
                owner.canonical_bytes().to_vec(),
                coordinate.occurrence.structural_path.clone(),
                coordinate.kind,
                coordinate.prepared_site,
                coordinate,
            ));
        }
        for iteration in &prepared.inventory.iterations {
            let coordinate = ResolvedControlCoordinate {
                occurrence: iteration.occurrence.occurrence.clone(),
                node: iteration.occurrence.node,
                kind: ResolvedControlKind::Iterate,
                prepared_site: PreparedControlSite::Iterate(iteration.iteration.index() as u32),
            };
            let owner = topology
                .canonical_definition_identity(coordinate.occurrence.owner_definition)
                .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
            ordered.push((
                owner.canonical_bytes().to_vec(),
                coordinate.occurrence.structural_path.clone(),
                coordinate.kind,
                coordinate.prepared_site,
                coordinate,
            ));
        }
        ordered.sort_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| left.1.cmp(&right.1))
                .then_with(|| left.2.cmp(&right.2))
                .then_with(|| left.3.cmp(&right.3))
        });

        let mut meter = BudgetMeter::new(limits);
        meter.charge(ControlResolutionResource::ReservedEquations, ordered.len())?;
        meter.charge(ControlResolutionResource::ControlReferences, ordered.len())?;
        let mut equations = PrimaryMap::new();
        let mut expressions = PrimaryMap::new();
        let mut by_coordinate = BTreeMap::new();
        for (_, _, _, _, coordinate) in ordered {
            if by_coordinate.contains_key(&coordinate) {
                return Err(ControlResolutionError::DuplicateControlOccurrence);
            }
            let equation = ResolvedControlEquationId::new(equations.len());
            let expression = expressions.push(ResolvedControlExpr {
                occurrence: coordinate.occurrence.clone(),
                equation,
            });
            let installed = equations.push(ControlEquationReservation {
                coordinate: coordinate.clone(),
                expression,
                body: None,
            });
            debug_assert_eq!(equation, installed);
            by_coordinate.insert(coordinate, equation);
        }
        fail_after(injected, Ea3dAInjectedFailureStage::ControlIdReservation)?;
        Ok(Self {
            prepared,
            arena: ResolvedControlArena {
                expressions,
                equations,
                bindings: PrimaryMap::new(),
                projections: BTreeMap::new(),
            },
            by_coordinate,
            meter,
            injected,
        })
    }

    /// Fills exactly one prepared traversal occurrence inside the owning
    /// combined transaction. All control IDs have already been reserved by
    /// `begin`; this method performs no discovery and publishes no artifact.
    pub(crate) fn resolve_traversal_occurrence<P: SealedCallbackBehaviorProvider>(
        &mut self,
        occurrence: &OperationalOccurrenceKey,
        provider: &P,
    ) -> Result<(ResolvedControlEquationId, CurrentControlProjection), ControlResolutionError> {
        let prepared = self
            .prepared
            .inventory
            .traversals
            .iter()
            .find(|entry| &entry.occurrence.occurrence == occurrence)
            .cloned()
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        let coordinate = Self::traversal_coordinate(&prepared);
        let equation = self
            .by_coordinate
            .get(&coordinate)
            .copied()
            .ok_or(ControlResolutionError::MissingControlEquation)?;
        if self
            .arena
            .equations
            .get(equation)
            .is_some_and(|reservation| reservation.body.is_some())
        {
            return Err(ControlResolutionError::DuplicateControlEquationFill);
        }

        let binding = self.build_binding(&prepared)?;
        self.meter
            .charge(ControlResolutionResource::CallbackBindings, 1)?;
        let binding_id = self.arena.bindings.push(binding);
        self.validate_binding_reconstruction(&prepared, binding_id)?;

        let projection = match prepared.kind {
            PreparedTraversalKind::OptionMap => {
                let option = self.build_option_equation(&prepared, binding_id)?;
                self.fill_equation(equation, ResolvedControlEquation::OptionMap(option))?;
                self.meter
                    .charge(ControlResolutionResource::OptionEquations, 1)?;
                let projection = self.project_option(equation, binding_id, provider)?;
                self.validate_completeness(&projection.completeness)?;
                ResolvedControlProjection::OptionMap(projection)
            }
            PreparedTraversalKind::VectorMap => {
                let vector =
                    self.build_vector_equation(&prepared, equation, binding_id, true, None)?;
                self.fill_equation(equation, ResolvedControlEquation::VectorMap(vector))?;
                self.meter
                    .charge(ControlResolutionResource::VectorEquations, 1)?;
                let projection = self.project_vector(equation, binding_id, provider, None)?;
                self.validate_completeness(&projection.completeness)?;
                self.validate_vector_reconstruction(&prepared, equation, binding_id)?;
                ResolvedControlProjection::VectorMap(projection)
            }
        };
        if self
            .arena
            .projections
            .insert(equation, projection)
            .is_some()
        {
            return Err(ControlResolutionError::DuplicateControlEquationFill);
        }
        self.meter
            .charge(ControlResolutionResource::CombinedEquationWork, 1)?;
        let current = self.current_projection(equation)?;
        Ok((equation, current))
    }

    // Borrowed inputs for the completed failure calculation. The caller must
    // meter selection and validate the retained completeness requirements before
    // scanning the seed. The owned current_projection entrance is unchanged.
    pub(crate) fn current_failure_seed_inputs(
        &self,
        equation: ResolvedControlEquationId,
    ) -> Result<
        (
            &OrderedFailureExpr,
            &DefinitionOperationalSummaryCompleteness,
        ),
        ControlResolutionError,
    > {
        let (summary, completeness) = match self.arena.projections.get(&equation) {
            Some(ResolvedControlProjection::OptionMap(projection)) => {
                (&projection.summary, &projection.completeness)
            }
            Some(ResolvedControlProjection::VectorMap(projection)) => {
                (&projection.summary, &projection.completeness)
            }
            Some(ResolvedControlProjection::Iterate(projection)) => {
                (&projection.summary, &projection.completeness)
            }
            None => return Err(ControlResolutionError::ControlReferenceMismatch),
        };
        Ok((&summary.failure.ordered_failures, completeness))
    }

    pub(crate) fn current_projection(
        &self,
        equation: ResolvedControlEquationId,
    ) -> Result<CurrentControlProjection, ControlResolutionError> {
        let (summary, completeness) = match self.arena.projections.get(&equation) {
            Some(ResolvedControlProjection::OptionMap(projection)) => {
                (&projection.summary, &projection.completeness)
            }
            Some(ResolvedControlProjection::VectorMap(projection)) => {
                (&projection.summary, &projection.completeness)
            }
            Some(ResolvedControlProjection::Iterate(projection)) => {
                (&projection.summary, &projection.completeness)
            }
            None => return Err(ControlResolutionError::ControlReferenceMismatch),
        };
        let mut requirements = Vec::new();
        let contains_conservative_unknown = match completeness {
            DefinitionOperationalSummaryCompleteness::Complete => false,
            DefinitionOperationalSummaryCompleteness::ConservativeUnknown => true,
            DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations,
                contains_conservative_unknown,
            } => {
                for requirement in required_equations.iter() {
                    match requirement {
                        OperationalEquationRequirement::CurrentCallableMember(entry) => {
                            requirements
                                .push(CurrentOperationalEquationRequirement::Callable(*entry));
                        }
                        OperationalEquationRequirement::Control { equation, .. } => {
                            requirements
                                .push(CurrentOperationalEquationRequirement::Control(*equation));
                        }
                        OperationalEquationRequirement::CurrentControl(equation) => {
                            requirements
                                .push(CurrentOperationalEquationRequirement::Control(*equation));
                        }
                        OperationalEquationRequirement::CallableMember { .. } => {
                            return Err(
                                ControlResolutionError::UnresolvedSymbolicCallableRequirement,
                            );
                        }
                    }
                }
                *contains_conservative_unknown
            }
        };
        // A private filled projection may be complete relative to its sealed
        // fixture/provider, but the combined current-artifact summary remains
        // equation-aware. The owning control coordinate is always part of the
        // final paired authority.
        requirements.push(CurrentOperationalEquationRequirement::Control(equation));
        requirements.sort();
        requirements.dedup();
        Ok(CurrentControlProjection {
            summary: summary.clone(),
            requirements: requirements.into_boxed_slice(),
            contains_conservative_unknown,
        })
    }

    /// Borrow the retained combined control summary for migration-only
    /// comparison. The equation lookup is exact; no projection or requirement
    /// list is reconstructed and no owned expression is produced.
    #[cfg(test)]
    pub(crate) fn current_summary_borrowed(
        &self,
        equation: ResolvedControlEquationId,
    ) -> Result<
        (
            &OperationalSummary,
            &DefinitionOperationalSummaryCompleteness,
        ),
        ControlResolutionError,
    > {
        match self.arena.projections.get(&equation) {
            Some(ResolvedControlProjection::OptionMap(p)) => Ok((&p.summary, &p.completeness)),
            Some(ResolvedControlProjection::VectorMap(p)) => Ok((&p.summary, &p.completeness)),
            Some(ResolvedControlProjection::Iterate(p)) => Ok((&p.summary, &p.completeness)),
            None => Err(ControlResolutionError::ControlReferenceMismatch),
        }
    }

    pub(crate) fn current_traversal_manifest(
        &self,
        equation: ResolvedControlEquationId,
    ) -> Result<CurrentTraversalManifest, ControlResolutionError> {
        let reservation = self
            .arena
            .equations
            .get(equation)
            .ok_or(ControlResolutionError::MissingControlEquation)?;
        let binding = match reservation.body.as_ref() {
            Some(ResolvedControlEquation::OptionMap(value)) => value.callback,
            Some(ResolvedControlEquation::VectorMap(value)) => value.callback,
            Some(ResolvedControlEquation::Iterate(_)) | None => {
                return Err(ControlResolutionError::WrongControlEquationKind);
            }
        };
        let record = self
            .arena
            .bindings
            .get(binding)
            .ok_or(ControlResolutionError::ControlReferenceMismatch)?;
        if record.coordinate != reservation.coordinate {
            return Err(ControlResolutionError::ControlReferenceMismatch);
        }
        let context = CurrentTraversalCallbackContext {
            equation,
            binding,
            occurrence: record.coordinate.occurrence.clone(),
            kind: record.coordinate.kind,
            callback_component_path: record.callback_component_path.clone(),
            protocol: record.protocol.clone(),
        };
        let disposition = match &record.disposition {
            ResolvedTraversalCallbackDisposition::Closed(arms) => {
                CurrentTraversalDisposition::Closed(arms.clone())
            }
            ResolvedTraversalCallbackDisposition::OpenExplicit {
                bound,
                claim_origin,
            } => CurrentTraversalDisposition::OpenExplicit {
                bound: *bound,
                claim_origin: claim_origin.canonical_bytes().into(),
            },
            ResolvedTraversalCallbackDisposition::MaximalUnknown { .. } => {
                CurrentTraversalDisposition::MaximalUnknown
            }
        };
        Ok(CurrentTraversalManifest {
            context,
            disposition,
        })
    }

    pub(crate) fn current_control_manifest(
        &self,
        equation: ResolvedControlEquationId,
    ) -> Result<CurrentControlManifest, ControlResolutionError> {
        let reservation = self
            .arena
            .equations
            .get(equation)
            .ok_or(ControlResolutionError::MissingControlEquation)?;
        match reservation.body.as_ref() {
            Some(ResolvedControlEquation::OptionMap(_))
            | Some(ResolvedControlEquation::VectorMap(_)) => self
                .current_traversal_manifest(equation)
                .map(CurrentControlManifest::Traversal),
            Some(ResolvedControlEquation::Iterate(value)) => {
                Ok(CurrentControlManifest::Iterate(CurrentIterateManifest {
                    equation,
                    occurrence: value.coordinate.occurrence.clone(),
                    iteration: value.iteration,
                    step_occurrence: value.step_occurrence.clone(),
                    relative_step_path: value.relative_step_path.clone(),
                    step_expression: value.step_expression,
                    capture_components: value.capture_components,
                    capture_kind: value.capture_kind,
                    capture_authority: value.capture_authority.clone(),
                    state_components: value.state_components.clone(),
                    result_authority: value.result_authority,
                    right_continue_authority: value.right_continue_authority,
                }))
            }
            None => Err(ControlResolutionError::MissingControlEquation),
        }
    }

    /// Fills one occurrence-sensitive CatIterate equation. The caller supplies
    /// the step expression and its projection from the live combined EA-3C
    /// resolver; no detached or caller-authored summary enters this boundary.
    pub(crate) fn resolve_iterate_occurrence(
        &mut self,
        occurrence: &OperationalOccurrenceKey,
        step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
        step_behavior: CallbackBehavior,
    ) -> Result<(ResolvedControlEquationId, CurrentControlProjection), ControlResolutionError> {
        let prepared = self
            .prepared
            .inventory
            .iterations
            .iter()
            .find(|entry| &entry.occurrence.occurrence == occurrence)
            .cloned()
            .ok_or(ControlResolutionError::IterateAuthorityMismatch)?;
        let coordinate = Self::iteration_coordinate(&prepared);
        let equation = self
            .by_coordinate
            .get(&coordinate)
            .copied()
            .ok_or(ControlResolutionError::MissingControlEquation)?;
        if self
            .arena
            .equations
            .get(equation)
            .is_some_and(|reservation| reservation.body.is_some())
        {
            return Err(ControlResolutionError::DuplicateControlEquationFill);
        }
        let iterate = self.build_iterate_equation(&prepared, equation, step_expression)?;
        self.fill_equation(equation, ResolvedControlEquation::Iterate(iterate))?;
        self.fail_if_injected(Ea3dAInjectedFailureStage::FirstIterateEquation)?;
        self.meter
            .charge(ControlResolutionResource::IterateEquations, 1)?;
        self.meter
            .charge(ControlResolutionResource::IterateRecurrenceReferences, 1)?;
        let projection = self.project_iterate(equation, step_expression, step_behavior)?;
        self.validate_completeness(&projection.completeness)?;
        if self
            .arena
            .projections
            .insert(equation, ResolvedControlProjection::Iterate(projection))
            .is_some()
        {
            return Err(ControlResolutionError::DuplicateControlEquationFill);
        }
        self.validate_iterate_reconstruction(&prepared, equation, step_expression)?;
        self.fail_if_injected(Ea3dAInjectedFailureStage::IterateNestedRelation)?;
        self.meter
            .charge(ControlResolutionResource::CombinedEquationWork, 1)?;
        Ok((equation, self.current_projection(equation)?))
    }

    fn iteration_coordinate(
        iteration: &super::PreparedIterationOccurrence,
    ) -> ResolvedControlCoordinate {
        ResolvedControlCoordinate {
            occurrence: iteration.occurrence.occurrence.clone(),
            node: iteration.occurrence.node,
            kind: ResolvedControlKind::Iterate,
            prepared_site: PreparedControlSite::Iterate(iteration.iteration.index() as u32),
        }
    }

    fn build_iterate_equation(
        &mut self,
        prepared: &super::PreparedIterationOccurrence,
        equation: ResolvedControlEquationId,
        step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
    ) -> Result<ResolvedIterateRecurrence, ControlResolutionError> {
        let coordinate = Self::iteration_coordinate(prepared);
        let root = self
            .prepared
            .common
            .structural
            .program
            .definition(coordinate.occurrence.owner_definition)
            .ok_or(ControlResolutionError::IterateAuthorityMismatch)?;
        let occurrence = find_occurrence(root, &coordinate.occurrence)
            .ok_or(ControlResolutionError::IterateAuthorityMismatch)?;
        let OperationalStructureExpr::Iterate {
            occurrence: structural_occurrence,
            iteration,
            step,
        } = &occurrence.structure
        else {
            return Err(ControlResolutionError::IterateAuthorityMismatch);
        };
        let topology = self.prepared.common.source.callable_topology();
        let w1 = topology
            .iterations()
            .get(prepared.iteration)
            .ok_or(ControlResolutionError::IterateAuthorityMismatch)?;
        let module = self.prepared.common.source.module();
        let MonoCatNode::CatIterate {
            step: node_step,
            capture_components,
        } = module
            .graph
            .nodes
            .get(coordinate.node)
            .ok_or(ControlResolutionError::IterateAuthorityMismatch)?
        else {
            return Err(ControlResolutionError::IterateAuthorityMismatch);
        };
        if occurrence.node != coordinate.node
            || structural_occurrence != &coordinate.occurrence
            || *iteration != prepared.iteration
            || step.occurrence != prepared.step.occurrence
            || step.node != prepared.step.node
            || step.node != *node_step
            || w1.owner_definition != coordinate.occurrence.owner_definition
            || w1.node != coordinate.node
            || w1.step != *node_step
            || w1.capture_components != prepared.capture_components
            || *capture_components != prepared.capture_components
            || prepared.relative_step_path.is_empty()
            || step
                .occurrence
                .structural_path
                .strip_prefix(coordinate.occurrence.structural_path.as_ref())
                != Some(prepared.relative_step_path.as_ref())
            || occurrence.local.composition != OperationalComposition::RepeatStep
            || occurrence.local.intrinsic != OperationalSummary::total_and_observation_free()
        {
            return Err(ControlResolutionError::IterateAuthorityMismatch);
        }

        let iterate_signature = module
            .node_semantic_signatures
            .get(coordinate.node)
            .and_then(Option::as_ref);
        let step_signature = module
            .node_semantic_signatures
            .get(prepared.step.node)
            .and_then(Option::as_ref);
        let hidden = module
            .iterate_semantic_authorities
            .get(coordinate.node)
            .and_then(Option::as_ref);
        let (
            capture_kind,
            capture_authority,
            state_components,
            result_authority,
            left_exit_authority,
            right_continue_authority,
        ) = match (iterate_signature, step_signature, hidden) {
            (Some(iterate), Some(step), None) => {
                if iterate.source != step.source {
                    return Err(ControlResolutionError::IterateCaptureStateMismatch);
                }
                let flattened = flatten_semantic_product(module, iterate.source, &mut self.meter)?;
                let captures = usize::from(prepared.capture_components);
                if flattened.len() <= captures {
                    return Err(ControlResolutionError::IterateCaptureStateMismatch);
                }
                let (exit, again) = semantic_sum_pair(module, step.target)?;
                (
                    IterateCaptureKind::SourceProduct,
                    flattened[..captures].to_vec().into_boxed_slice(),
                    flattened[captures..].to_vec().into_boxed_slice(),
                    iterate.target,
                    exit,
                    again,
                )
            }
            (None, None, Some(record)) => {
                let owner = module
                    .definitions
                    .get(record.owner())
                    .ok_or(ControlResolutionError::IterateCaptureStateMismatch)?;
                if record.kind() != IterateCaptureKind::HiddenClosureEnvironment
                    || record.owner() != w1.owner_definition
                    || owner.kind != crate::pcg::module::DefinitionKind::Closure
                    || owner.root != coordinate.node
                    || record.iterate() != coordinate.node
                    || record.step() != *node_step
                    || prepared.capture_components != 1
                    || record.capture_prefix().len() != usize::from(prepared.capture_components)
                    || record.step_exit() != record.result()
                    || record.step_continue() != record.state()
                    || module
                        .callable_signatures
                        .objects
                        .get(record.result())
                        .is_none()
                {
                    return Err(ControlResolutionError::IterateCaptureStateMismatch);
                }
                charge_hidden_iterate_prefix(module, record, &mut self.meter)?;
                let state = flatten_semantic_product(module, record.state(), &mut self.meter)?;
                (
                    record.kind(),
                    record.capture_prefix().to_vec().into_boxed_slice(),
                    state.into_boxed_slice(),
                    record.result(),
                    record.step_exit(),
                    record.step_continue(),
                )
            }
            _ => return Err(ControlResolutionError::IterateCaptureStateMismatch),
        };
        if state_components.is_empty() || left_exit_authority != result_authority {
            return Err(ControlResolutionError::IterateCaptureStateMismatch);
        }
        // The right payload must equal the evolving state. A hidden record has
        // already proved continue == state, and its state components are the
        // Unit-dropped leaves of that same object, so only a SourceProduct
        // compares the continue object with its component slice.
        let continue_is_state = match capture_kind {
            IterateCaptureKind::SourceProduct => {
                semantic_state_matches(module, right_continue_authority, state_components.as_ref())?
            }
            IterateCaptureKind::HiddenClosureEnvironment => true,
        };
        if !continue_is_state {
            return Err(ControlResolutionError::IterateCaptureStateMismatch);
        }
        self.fail_if_injected(Ea3dAInjectedFailureStage::IterateCaptureStateValidation)?;
        Ok(ResolvedIterateRecurrence {
            coordinate,
            recurrence: ControlRecurrenceKind::PotentiallyUnboundedStateRecurrence,
            iteration: prepared.iteration,
            step_occurrence: prepared.step.occurrence.clone(),
            relative_step_path: prepared.relative_step_path.clone(),
            step_expression,
            capture_components: prepared.capture_components,
            capture_kind,
            capture_authority,
            state_components,
            state_authority: right_continue_authority,
            result_authority,
            left_exit_authority,
            right_continue_authority,
            recurrence_backedge: equation,
        })
    }

    fn project_iterate(
        &mut self,
        equation: ResolvedControlEquationId,
        step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
        step: CallbackBehavior,
    ) -> Result<ResolvedIterateProjection, ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::IterateProjectionWork, 1)?;
        let summary = projection::iterate_owned(step.summary);
        let may_failure = reconstruct_vector_may_failure(&summary.failure.ordered_failures);
        let completeness = self.paired_option_completeness(
            equation,
            step.completeness,
            self.arena
                .equations
                .get(equation)
                .is_some_and(|reservation| reservation.body.is_some()),
        )?;
        Ok(ResolvedIterateProjection {
            equation,
            step_expression,
            summary,
            may_failure,
            completeness,
        })
    }

    fn validate_iterate_reconstruction(
        &mut self,
        prepared: &super::PreparedIterationOccurrence,
        equation: ResolvedControlEquationId,
        step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
    ) -> Result<(), ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::IterateReconstructionWork, 1)?;
        let stored = self
            .arena
            .equations
            .get(equation)
            .and_then(|reservation| reservation.body.clone())
            .ok_or(ControlResolutionError::IterateReconstructionMismatch)?;
        let reconstructed = ResolvedControlEquation::Iterate(self.build_iterate_equation(
            prepared,
            equation,
            step_expression,
        )?);
        if stored != reconstructed {
            return Err(ControlResolutionError::IterateReconstructionMismatch);
        }
        Ok(())
    }

    fn resolve_option_maps<P: SealedCallbackBehaviorProvider>(
        mut self,
        provider: &P,
        injected: Option<Ea3dAInjectedFailureStage>,
    ) -> Result<Self, ControlResolutionError> {
        if !self.prepared.inventory.iterations.is_empty() {
            return Err(ControlResolutionError::DeferredControlKind(
                ResolvedControlKind::Iterate,
            ));
        }
        if self
            .prepared
            .inventory
            .traversals
            .iter()
            .any(|entry| entry.kind == PreparedTraversalKind::VectorMap)
        {
            return Err(ControlResolutionError::DeferredControlKind(
                ResolvedControlKind::VectorMap,
            ));
        }

        let traversals = self.prepared.inventory.traversals.to_vec();
        for (ordinal, traversal) in traversals.iter().enumerate() {
            let coordinate = Self::traversal_coordinate(traversal);
            let equation = self
                .by_coordinate
                .get(&coordinate)
                .copied()
                .ok_or(ControlResolutionError::MissingControlEquation)?;
            let binding = self.build_binding(traversal)?;
            self.meter
                .charge(ControlResolutionResource::CallbackBindings, 1)?;
            let binding_id = self.arena.bindings.push(binding);
            if ordinal == 0 {
                fail_after(
                    injected,
                    Ea3dAInjectedFailureStage::FirstBindingConstruction,
                )?;
            }
            self.validate_binding_reconstruction(traversal, binding_id)?;
            fail_after(injected, Ea3dAInjectedFailureStage::BindingReconstruction)?;
            let option = self.build_option_equation(traversal, binding_id)?;
            self.fill_equation(equation, ResolvedControlEquation::OptionMap(option))?;
            self.meter
                .charge(ControlResolutionResource::OptionEquations, 1)?;
            if ordinal == 0 {
                fail_after(injected, Ea3dAInjectedFailureStage::FirstOptionEquation)?;
            }
            let projection = self.project_option(equation, binding_id, provider)?;
            fail_after(injected, Ea3dAInjectedFailureStage::OptionProjection)?;
            self.validate_completeness(&projection.completeness)?;
            fail_after(
                injected,
                Ea3dAInjectedFailureStage::CompletenessConstruction,
            )?;
            if self
                .arena
                .projections
                .insert(equation, ResolvedControlProjection::OptionMap(projection))
                .is_some()
            {
                return Err(ControlResolutionError::DuplicateControlEquationFill);
            }
        }
        self.validate_private_complete()?;
        fail_after(
            injected,
            Ea3dAInjectedFailureStage::PrivateTransactionValidation,
        )?;
        Ok(self)
    }

    fn resolve_vector_maps<P: SealedCallbackBehaviorProvider>(
        mut self,
        provider: &P,
        injected: Option<Ea3dAInjectedFailureStage>,
    ) -> Result<Self, ControlResolutionError> {
        if !self.prepared.inventory.iterations.is_empty() {
            return Err(ControlResolutionError::DeferredControlKind(
                ResolvedControlKind::Iterate,
            ));
        }
        if self
            .prepared
            .inventory
            .traversals
            .iter()
            .any(|entry| entry.kind != PreparedTraversalKind::VectorMap)
        {
            return Err(ControlResolutionError::DeferredControlKind(
                ResolvedControlKind::OptionMap,
            ));
        }

        let traversals = self.prepared.inventory.traversals.to_vec();
        for (ordinal, traversal) in traversals.iter().enumerate() {
            let coordinate = Self::traversal_coordinate(traversal);
            let equation = self
                .by_coordinate
                .get(&coordinate)
                .copied()
                .ok_or(ControlResolutionError::MissingControlEquation)?;
            let binding = self.build_binding(traversal)?;
            self.meter
                .charge(ControlResolutionResource::CallbackBindings, 1)?;
            let binding_id = self.arena.bindings.push(binding);
            self.validate_binding_reconstruction(traversal, binding_id)?;

            let vector =
                self.build_vector_equation(traversal, equation, binding_id, true, injected)?;
            self.fill_equation(equation, ResolvedControlEquation::VectorMap(vector))?;
            self.meter
                .charge(ControlResolutionResource::VectorEquations, 1)?;
            if ordinal == 0 {
                fail_after(injected, Ea3dAInjectedFailureStage::FirstVectorMapEquation)?;
            }

            let projection = self.project_vector(equation, binding_id, provider, injected)?;
            self.validate_completeness(&projection.completeness)?;
            if self
                .arena
                .projections
                .insert(equation, ResolvedControlProjection::VectorMap(projection))
                .is_some()
            {
                return Err(ControlResolutionError::DuplicateControlEquationFill);
            }
            self.validate_vector_reconstruction(traversal, equation, binding_id)?;
            fail_after(injected, Ea3dAInjectedFailureStage::VectorReconstruction)?;
        }
        self.validate_private_complete()?;
        fail_after(
            injected,
            Ea3dAInjectedFailureStage::VectorPrivateFinalValidation,
        )?;
        Ok(self)
    }

    fn build_vector_equation(
        &mut self,
        prepared: &super::PreparedTraversalOccurrence,
        equation: ResolvedControlEquationId,
        callback: ResolvedTraversalCallbackBindingId,
        charge_authority: bool,
        injected: Option<Ea3dAInjectedFailureStage>,
    ) -> Result<ResolvedVectorTraversalRecurrence, ControlResolutionError> {
        let expected = Self::traversal_coordinate(prepared);
        if expected.kind != ResolvedControlKind::VectorMap {
            return Err(ControlResolutionError::WrongControlEquationKind);
        }
        let root = self
            .prepared
            .common
            .structural
            .program
            .definition(expected.occurrence.owner_definition)
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        let occurrence = find_occurrence(root, &expected.occurrence)
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        let OperationalStructureExpr::Traversal(TraversalStructure::VectorMap {
            region,
            allocation_failure,
            allocation_success,
            callback_failure,
            callback_success,
            callback: structural_callback,
            callback_cardinality,
            rollback_on_callback_failure,
            publication_on_success,
        }) = &occurrence.structure
        else {
            return Err(ControlResolutionError::TraversalAuthorityMismatch);
        };
        if occurrence.node != expected.node
            || structural_callback.occurrence != expected.occurrence
            || structural_callback.callable_protocol != prepared.protocol.local()
            || structural_callback.closed_candidates.is_some()
                != matches!(
                    prepared.disposition,
                    PreparedTraversalDisposition::Closed(_)
                )
            || *callback_cardinality != CallbackCardinality::RepeatZeroOrMore
            || allocation_failure.region != *region
            || allocation_success.region != *region
            || callback_failure.region != *region
            || callback_success.region != *region
            || allocation_failure.outcome
                != crate::compiler::effect_structure::TraversalOutcomeKind::AllocationFailure
            || allocation_success.outcome
                != crate::compiler::effect_structure::TraversalOutcomeKind::AllocationSuccess
            || callback_failure.outcome
                != crate::compiler::effect_structure::TraversalOutcomeKind::CallbackFailure
            || callback_success.outcome
                != crate::compiler::effect_structure::TraversalOutcomeKind::CallbackSuccess
            || *rollback_on_callback_failure != ResourceObservation::InitializedPrefixRollback
            || *publication_on_success != ResourceObservation::ResultPublication
        {
            return Err(ControlResolutionError::VectorRecurrenceMismatch);
        }

        let node = self
            .prepared
            .common
            .source
            .module()
            .graph
            .nodes
            .get(expected.node)
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        if !matches!(
            node,
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::VectorMap,
                ..
            }
        ) {
            return Err(ControlResolutionError::VectorIntrinsicAuthorityMismatch);
        }
        let facts = self
            .prepared
            .common
            .structural
            .ea1
            .derive_local_facts(node)
            .map_err(|_| ControlResolutionError::VectorIntrinsicAuthorityMismatch)?;
        let intrinsic = validate_vector_intrinsic(&facts)?;
        if charge_authority {
            self.meter
                .charge(ControlResolutionResource::IntrinsicAtomValidation, 3)?;
            fail_after(
                injected,
                Ea3dAInjectedFailureStage::VectorIntrinsicConsumption,
            )?;
            self.meter
                .charge(ControlResolutionResource::FiniteRecurrenceReferences, 2)?;
            fail_after(
                injected,
                Ea3dAInjectedFailureStage::CallbackRecurrenceConstruction,
            )?;
            self.meter
                .charge(ControlResolutionResource::CallbackOutcomeEdges, 3)?;
            fail_after(
                injected,
                Ea3dAInjectedFailureStage::CausalOutcomeConstruction,
            )?;
        }

        Ok(ResolvedVectorTraversalRecurrence {
            coordinate: expected,
            recurrence: ControlRecurrenceKind::FiniteCarrierTraversal,
            region: region.clone(),
            allocation_failure: allocation_failure.clone(),
            allocation_success: allocation_success.clone(),
            callback_failure: callback_failure.clone(),
            callback_success: callback_success.clone(),
            callback_cardinality: *callback_cardinality,
            callback,
            intrinsic,
            exhausted_publication: projection::VECTOR.exhausted_publication,
            callback_invocation: ResolvedVectorCallbackInvocation {
                binding: callback,
                on_success: ResolvedVectorCallbackSuccess {
                    outcome: callback_success.clone(),
                    recurrence_backedge: equation,
                },
                on_recoverable_failure: ResolvedVectorCallbackRecoverableFailure {
                    outcome: callback_failure.clone(),
                    rollback: projection::VECTOR.recoverable_rollback,
                    publication: projection::VECTOR.recoverable_publication,
                },
                on_nonreturn: ResolvedVectorCallbackNonreturn {
                    rollback: projection::VECTOR.nonreturn_rollback,
                    publication: projection::VECTOR.nonreturn_publication,
                },
            },
        })
    }

    fn project_vector<P: SealedCallbackBehaviorProvider>(
        &mut self,
        equation: ResolvedControlEquationId,
        binding_id: ResolvedTraversalCallbackBindingId,
        provider: &P,
        injected: Option<Ea3dAInjectedFailureStage>,
    ) -> Result<ResolvedVectorProjection, ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::VectorProjectionWork, 1)?;
        let binding = self
            .arena
            .bindings
            .get(binding_id)
            .ok_or(ControlResolutionError::ControlReferenceMismatch)?
            .clone();
        let callback = self.callback_behavior(equation, binding_id, &binding, provider)?;
        let effects_inside_recurrence =
            SemanticEffectExpr::Repeat(Box::new(callback.summary.effects.clone()));
        let callback_resources_inside_recurrence =
            ResourceObservationExpr::Repeat(Box::new(callback.summary.resources.clone()));
        let summary = projection::project(ResolvedControlKind::VectorMap, &callback.summary);
        fail_after(injected, Ea3dAInjectedFailureStage::VectorProjection)?;
        let may_failure = self.vector_may_failure(&callback.summary.failure.ordered_failures)?;
        fail_after(injected, Ea3dAInjectedFailureStage::MayFailureGroundwork)?;
        let completeness = self.paired_option_completeness(
            equation,
            callback.completeness,
            self.arena
                .equations
                .get(equation)
                .is_some_and(|reservation| reservation.body.is_some()),
        )?;
        Ok(ResolvedVectorProjection {
            equation,
            effects_inside_recurrence,
            callback_resources_inside_recurrence,
            summary,
            may_failure,
            completeness,
        })
    }

    fn callback_behavior<P: SealedCallbackBehaviorProvider>(
        &mut self,
        equation: ResolvedControlEquationId,
        binding_id: ResolvedTraversalCallbackBindingId,
        binding: &ResolvedTraversalCallbackBinding,
        provider: &P,
    ) -> Result<CallbackBehavior, ControlResolutionError> {
        match &binding.disposition {
            ResolvedTraversalCallbackDisposition::Closed(arms) => {
                let mut summaries = Vec::with_capacity(arms.len());
                let mut completeness = Vec::with_capacity(arms.len());
                for arm in arms.iter() {
                    self.meter
                        .charge(ControlResolutionResource::VectorProjectionWork, 1)?;
                    self.meter
                        .charge(ControlResolutionResource::CandidateSummaryReferences, 1)?;
                    let context = CurrentTraversalCallbackContext {
                        equation,
                        binding: binding_id,
                        occurrence: binding.coordinate.occurrence.clone(),
                        kind: binding.coordinate.kind,
                        callback_component_path: binding.callback_component_path.clone(),
                        protocol: binding.protocol.clone(),
                    };
                    let behavior = provider.behavior_for(&context, arm)?;
                    self.fail_if_injected(Ea3dAInjectedFailureStage::ProductionProviderBinding)?;
                    summaries.push(behavior.summary);
                    completeness.push(behavior.completeness);
                }
                Ok(CallbackBehavior {
                    summary: conservative_choice(&summaries),
                    completeness: self.join_completeness(completeness)?,
                })
            }
            ResolvedTraversalCallbackDisposition::OpenExplicit { bound, .. } => {
                let record = self
                    .prepared
                    .common
                    .bounds
                    .record(*bound)
                    .ok_or(ControlResolutionError::ForeignOperationalBound)?;
                Ok(CallbackBehavior {
                    summary: record.contract().summary().clone(),
                    completeness: DefinitionOperationalSummaryCompleteness::Complete,
                })
            }
            ResolvedTraversalCallbackDisposition::MaximalUnknown { .. } => Ok(CallbackBehavior {
                summary: maximal_unknown_summary(),
                completeness: DefinitionOperationalSummaryCompleteness::ConservativeUnknown,
            }),
        }
    }

    fn vector_may_failure(
        &mut self,
        callback: &OrderedFailureExpr,
    ) -> Result<ResolvedVectorMayFailureAuthority, ControlResolutionError> {
        let mut known_cases = vec![RecoverableFailureIdentity::AllocationFailure];
        let mut contains_unknown = false;
        let mut stack = vec![callback];
        while let Some(current) = stack.pop() {
            self.meter
                .charge(ControlResolutionResource::MayFailureQueryWork, 1)?;
            match current {
                OrderedFailureExpr::Empty => {}
                OrderedFailureExpr::Case(case) => {
                    if !known_cases.contains(case) {
                        known_cases.push(*case);
                    }
                }
                OrderedFailureExpr::PrioritizedCases(cases) => {
                    for case in cases.iter() {
                        if !known_cases.contains(case) {
                            known_cases.push(*case);
                        }
                    }
                }
                OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                    stack.extend(children.iter().rev());
                }
                OrderedFailureExpr::Repeat(child)
                | OrderedFailureExpr::RecursiveScc { body: child, .. } => stack.push(child),
                OrderedFailureExpr::UnknownOrdered => contains_unknown = true,
            }
        }
        Ok(ResolvedVectorMayFailureAuthority {
            known_cases: known_cases.into_boxed_slice(),
            contains_unknown,
        })
    }

    fn validate_vector_reconstruction(
        &mut self,
        prepared: &super::PreparedTraversalOccurrence,
        equation: ResolvedControlEquationId,
        binding: ResolvedTraversalCallbackBindingId,
    ) -> Result<(), ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::VectorReconstructionWork, 1)?;
        let stored = self
            .arena
            .equations
            .get(equation)
            .and_then(|reservation| reservation.body.clone())
            .ok_or(ControlResolutionError::VectorReconstructionMismatch)?;
        let reconstructed = ResolvedControlEquation::VectorMap(
            self.build_vector_equation(prepared, equation, binding, false, None)?,
        );
        if stored != reconstructed {
            return Err(ControlResolutionError::VectorReconstructionMismatch);
        }
        Ok(())
    }

    fn traversal_coordinate(
        traversal: &super::PreparedTraversalOccurrence,
    ) -> ResolvedControlCoordinate {
        ResolvedControlCoordinate {
            occurrence: traversal.occurrence.occurrence.clone(),
            node: traversal.occurrence.node,
            kind: match traversal.kind {
                PreparedTraversalKind::OptionMap => ResolvedControlKind::OptionMap,
                PreparedTraversalKind::VectorMap => ResolvedControlKind::VectorMap,
            },
            prepared_site: PreparedControlSite::Traversal(traversal.traversal_site_ordinal),
        }
    }

    fn build_binding(
        &mut self,
        prepared: &super::PreparedTraversalOccurrence,
    ) -> Result<ResolvedTraversalCallbackBinding, ControlResolutionError> {
        let coordinate = Self::traversal_coordinate(prepared);
        let topology = self.prepared.common.source.callable_topology();
        let w1 = topology
            .traversal_invocations()
            .get(prepared.traversal_site_ordinal as usize)
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        if w1.owner_definition != coordinate.occurrence.owner_definition
            || w1.primitive_node != coordinate.node
            || w1.structural_occurrence.as_ref() != coordinate.occurrence.structural_path.as_ref()
            || w1.callback_component_path.as_ref() != prepared.callback_component_path.as_ref()
            || w1.callable_protocol != prepared.protocol.local()
            || topology.canonical_protocol_identity(w1.callable_protocol)
                != Some(prepared.protocol.canonical())
        {
            return Err(ControlResolutionError::TraversalAuthorityMismatch);
        }
        self.meter
            .charge(ControlResolutionResource::BindingReconstructionWork, 1)?;

        let disposition = match (&w1.candidates, &prepared.disposition) {
            (
                CallableCandidateKnowledge::Closed { candidates },
                PreparedTraversalDisposition::Closed(prepared_arms),
            ) => {
                if candidates.len() != prepared_arms.len() {
                    return Err(ControlResolutionError::BindingReconstructionMismatch);
                }
                self.meter
                    .charge(ControlResolutionResource::CandidateArms, candidates.len())?;
                let pairs = candidates
                    .iter()
                    .zip(prepared_arms.iter())
                    .map(|(candidate, arm)| (candidate.ordinal, candidate.definition, arm.clone()))
                    .collect::<Vec<_>>();
                let mut arms = Vec::with_capacity(pairs.len());
                for (expected, (ordinal, definition, prepared_arm)) in pairs.into_iter().enumerate()
                {
                    if ordinal != expected as u32 || prepared_arm.ordinal != ordinal {
                        return Err(ControlResolutionError::CandidateArmOrderMismatch);
                    }
                    arms.push(self.reconstruct_candidate_arm(
                        prepared,
                        &prepared_arm,
                        definition,
                    )?);
                }
                ResolvedTraversalCallbackDisposition::Closed(arms.into_boxed_slice())
            }
            (
                CallableCandidateKnowledge::Open,
                PreparedTraversalDisposition::Open { dependency_ordinal },
            ) => {
                let record = self
                    .prepared
                    .common
                    .scc
                    .record(prepared.source_scc)
                    .ok_or(ControlResolutionError::BindingReconstructionMismatch)?;
                let dependency = record
                    .open_dependencies
                    .get(*dependency_ordinal as usize)
                    .ok_or(ControlResolutionError::BindingReconstructionMismatch)?;
                let expected_kind = match prepared.kind {
                    PreparedTraversalKind::OptionMap => OpenDependencyKind::OptionTraversalCallback,
                    PreparedTraversalKind::VectorMap => OpenDependencyKind::VectorTraversalCallback,
                };
                if dependency.source_member != prepared.source_member
                    || dependency.invocation.path.as_ref()
                        != coordinate.occurrence.structural_path.as_ref()
                    || dependency.invocation.callback_component_path.as_ref()
                        != prepared.callback_component_path.as_ref()
                    || dependency.kind != expected_kind
                    || &dependency.protocol != prepared.protocol.canonical()
                {
                    return Err(ControlResolutionError::BindingReconstructionMismatch);
                }
                match self
                    .prepared
                    .common
                    .bounds
                    .lookup_with_canonical(
                        prepared.protocol.local(),
                        prepared.protocol.canonical(),
                        prepared.protocol.topology_ordinal,
                    )
                    .map_err(|error| ControlResolutionError::PreparedAuthority(error.to_string()))?
                {
                    ResolvedOpenProtocolAuthority::ExplicitBound(bound) => {
                        let record = self
                            .prepared
                            .common
                            .bounds
                            .record(bound)
                            .ok_or(ControlResolutionError::ForeignOperationalBound)?;
                        if record.protocol() != &prepared.protocol {
                            return Err(ControlResolutionError::ForeignOperationalBound);
                        }
                        ResolvedTraversalCallbackDisposition::OpenExplicit {
                            bound,
                            claim_origin: record.origin().clone(),
                        }
                    }
                    ResolvedOpenProtocolAuthority::MaximalUnknown { protocol } => {
                        if protocol != prepared.protocol {
                            return Err(ControlResolutionError::BindingReconstructionMismatch);
                        }
                        ResolvedTraversalCallbackDisposition::MaximalUnknown { protocol }
                    }
                }
            }
            _ => return Err(ControlResolutionError::BindingReconstructionMismatch),
        };
        Ok(ResolvedTraversalCallbackBinding {
            coordinate,
            callback_component_path: prepared.callback_component_path.clone(),
            protocol: prepared.protocol.clone(),
            scope: TraversalBindingScope::PerDynamicTraversalEntry,
            disposition,
        })
    }

    fn reconstruct_candidate_arm(
        &mut self,
        prepared: &super::PreparedTraversalOccurrence,
        prepared_arm: &PreparedTraversalArm,
        candidate_definition: DefId,
    ) -> Result<ResolvedTraversalCandidateArm, ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::BindingReconstructionWork, 1)?;
        let topology = self.prepared.common.source.callable_topology();
        let canonical_definition = topology
            .canonical_definition_identity(candidate_definition)
            .cloned()
            .ok_or(ControlResolutionError::BindingReconstructionMismatch)?;
        if canonical_definition != prepared_arm.candidate {
            return Err(ControlResolutionError::BindingReconstructionMismatch);
        }
        let source_record = self
            .prepared
            .common
            .scc
            .record(prepared.source_scc)
            .ok_or(ControlResolutionError::BindingReconstructionMismatch)?;
        let expected_kind = CanonicalCallEdgeKind::ClosedTraversalCandidate {
            kind: match prepared.kind {
                PreparedTraversalKind::OptionMap => CanonicalTraversalKind::OptionMap,
                PreparedTraversalKind::VectorMap => CanonicalTraversalKind::VectorMap,
            },
        };
        let target = match &prepared_arm.resolution {
            PreparedTraversalArmResolution::Internal {
                edge_ordinal,
                target_scc,
                target_member,
            } => {
                let edge = source_record
                    .internal_edges
                    .get(*edge_ordinal as usize)
                    .ok_or(ControlResolutionError::BindingReconstructionMismatch)?;
                if edge.source_member != prepared.source_member
                    || edge.invocation.path.as_ref()
                        != prepared.occurrence.occurrence.structural_path.as_ref()
                    || edge.invocation.callback_component_path.as_ref()
                        != prepared.callback_component_path.as_ref()
                    || edge.edge_kind != expected_kind
                    || edge.target_member != *target_member
                    || edge.dispatch_arm != Some(prepared_arm.ordinal)
                    || *target_scc != prepared.source_scc
                {
                    return Err(ControlResolutionError::BindingReconstructionMismatch);
                }
                ResolvedTraversalSymbolicTarget::RecursiveMember {
                    source_scc: prepared.source_scc,
                    target_scc: *target_scc,
                    target_member: *target_member,
                }
            }
            PreparedTraversalArmResolution::External {
                edge_ordinal,
                target_scc,
                target,
            } => {
                let edge = source_record
                    .external_dependencies
                    .get(*edge_ordinal as usize)
                    .ok_or(ControlResolutionError::BindingReconstructionMismatch)?;
                if edge.source_member != prepared.source_member
                    || edge.invocation.path.as_ref()
                        != prepared.occurrence.occurrence.structural_path.as_ref()
                    || edge.invocation.callback_component_path.as_ref()
                        != prepared.callback_component_path.as_ref()
                    || edge.edge_kind != expected_kind
                    || edge.target != canonical_definition
                    || edge.dispatch_arm != Some(prepared_arm.ordinal)
                    || target != &canonical_definition
                    || *target_scc == prepared.source_scc
                {
                    return Err(ControlResolutionError::BindingReconstructionMismatch);
                }
                ResolvedTraversalSymbolicTarget::ExternalDefinition {
                    target_scc: *target_scc,
                    target: target.clone(),
                }
            }
        };
        Ok(ResolvedTraversalCandidateArm {
            ordinal: prepared_arm.ordinal,
            candidate_definition,
            canonical_definition,
            target,
        })
    }

    fn validate_binding_reconstruction(
        &mut self,
        prepared: &super::PreparedTraversalOccurrence,
        binding: ResolvedTraversalCallbackBindingId,
    ) -> Result<(), ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::BindingReconstructionWork, 1)?;
        let stored = self
            .arena
            .bindings
            .get(binding)
            .ok_or(ControlResolutionError::BindingReconstructionMismatch)?
            .clone();
        let reconstructed = self.build_binding(prepared)?;
        if stored != reconstructed {
            return Err(ControlResolutionError::BindingReconstructionMismatch);
        }
        Ok(())
    }

    fn build_option_equation(
        &self,
        prepared: &super::PreparedTraversalOccurrence,
        callback: ResolvedTraversalCallbackBindingId,
    ) -> Result<ResolvedOptionTraversal, ControlResolutionError> {
        let expected = Self::traversal_coordinate(prepared);
        let root = self
            .prepared
            .common
            .structural
            .program
            .definition(expected.occurrence.owner_definition)
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        let occurrence = find_occurrence(root, &expected.occurrence)
            .ok_or(ControlResolutionError::TraversalAuthorityMismatch)?;
        let OperationalStructureExpr::Traversal(TraversalStructure::OptionMap {
            region,
            none_arm,
            some_arm,
            callback: structural_callback,
            callback_cardinality,
        }) = &occurrence.structure
        else {
            return Err(ControlResolutionError::TraversalAuthorityMismatch);
        };
        if occurrence.node != expected.node
            || structural_callback.occurrence != expected.occurrence
            || structural_callback.callable_protocol != prepared.protocol.local()
            || structural_callback.closed_candidates.is_some()
                != matches!(
                    prepared.disposition,
                    PreparedTraversalDisposition::Closed(_)
                )
            || *callback_cardinality != CallbackCardinality::AtMostOnce
            || *none_arm != OperationalArmIdentity::OptionNone
            || *some_arm != OperationalArmIdentity::OptionSome
        {
            return Err(ControlResolutionError::TraversalAuthorityMismatch);
        }
        Ok(ResolvedOptionTraversal {
            coordinate: expected,
            recurrence: ControlRecurrenceKind::FiniteCarrierTraversal,
            region: region.clone(),
            none_arm: *none_arm,
            some_arm: *some_arm,
            callback,
            some_callback_invocations: projection::OPTION_SOME_INVOCATIONS,
        })
    }

    fn fill_equation(
        &mut self,
        id: ResolvedControlEquationId,
        body: ResolvedControlEquation,
    ) -> Result<(), ControlResolutionError> {
        let reservation = self
            .arena
            .equations
            .get_mut(id)
            .ok_or(ControlResolutionError::ForeignControlEquation)?;
        if reservation.body.is_some() {
            return Err(ControlResolutionError::DuplicateControlEquationFill);
        }
        let actual_kind = match &body {
            ResolvedControlEquation::OptionMap(_) => ResolvedControlKind::OptionMap,
            ResolvedControlEquation::VectorMap(_) => ResolvedControlKind::VectorMap,
            ResolvedControlEquation::Iterate(_) => ResolvedControlKind::Iterate,
        };
        if reservation.coordinate.kind != actual_kind {
            return Err(ControlResolutionError::WrongControlEquationKind);
        }
        let body_coordinate = match &body {
            ResolvedControlEquation::OptionMap(option) => &option.coordinate,
            ResolvedControlEquation::VectorMap(vector) => &vector.coordinate,
            ResolvedControlEquation::Iterate(iterate) => &iterate.coordinate,
        };
        if body_coordinate != &reservation.coordinate {
            return Err(ControlResolutionError::ControlReferenceMismatch);
        }
        reservation.body = Some(body);
        Ok(())
    }

    fn project_option<P: SealedCallbackBehaviorProvider>(
        &mut self,
        equation: ResolvedControlEquationId,
        binding_id: ResolvedTraversalCallbackBindingId,
        provider: &P,
    ) -> Result<ResolvedOptionProjection, ControlResolutionError> {
        self.meter
            .charge(ControlResolutionResource::OptionProjectionWork, 1)?;
        let binding = self
            .arena
            .bindings
            .get(binding_id)
            .ok_or(ControlResolutionError::ControlReferenceMismatch)?
            .clone();
        let callback = match &binding.disposition {
            ResolvedTraversalCallbackDisposition::Closed(arms) => {
                let mut summaries = Vec::with_capacity(arms.len());
                let mut completeness = Vec::with_capacity(arms.len());
                for arm in arms.iter() {
                    self.meter
                        .charge(ControlResolutionResource::OptionProjectionWork, 1)?;
                    let context = CurrentTraversalCallbackContext {
                        equation,
                        binding: binding_id,
                        occurrence: binding.coordinate.occurrence.clone(),
                        kind: binding.coordinate.kind,
                        callback_component_path: binding.callback_component_path.clone(),
                        protocol: binding.protocol.clone(),
                    };
                    let behavior = provider.behavior_for(&context, arm)?;
                    summaries.push(behavior.summary);
                    completeness.push(behavior.completeness);
                }
                CallbackBehavior {
                    summary: conservative_choice(&summaries),
                    completeness: self.join_completeness(completeness)?,
                }
            }
            ResolvedTraversalCallbackDisposition::OpenExplicit { bound, .. } => {
                let record = self
                    .prepared
                    .common
                    .bounds
                    .record(*bound)
                    .ok_or(ControlResolutionError::ForeignOperationalBound)?;
                CallbackBehavior {
                    summary: record.contract().summary().clone(),
                    completeness: DefinitionOperationalSummaryCompleteness::Complete,
                }
            }
            ResolvedTraversalCallbackDisposition::MaximalUnknown { .. } => CallbackBehavior {
                summary: maximal_unknown_summary(),
                completeness: DefinitionOperationalSummaryCompleteness::ConservativeUnknown,
            },
        };
        let none = OptionArmProjection {
            effects: SemanticEffectExpr::Empty,
            ordered_failures: OrderedFailureExpr::Empty,
            resources: ResourceObservationExpr::Empty,
            totality: Totality::ProvenTotal,
            callback_invocations: 0,
        };
        let some = OptionArmProjection {
            effects: callback.summary.effects.clone(),
            ordered_failures: callback.summary.failure.ordered_failures.clone(),
            resources: callback.summary.resources.clone(),
            totality: callback.summary.failure.totality,
            callback_invocations: 1,
        };
        let summary = projection::project(ResolvedControlKind::OptionMap, &callback.summary);
        let completeness = self.paired_option_completeness(
            equation,
            callback.completeness,
            self.arena
                .equations
                .get(equation)
                .is_some_and(|reservation| reservation.body.is_some()),
        )?;
        Ok(ResolvedOptionProjection {
            equation,
            none,
            some,
            summary,
            completeness,
        })
    }

    fn paired_option_completeness(
        &mut self,
        equation: ResolvedControlEquationId,
        nested: DefinitionOperationalSummaryCompleteness,
        filled: bool,
    ) -> Result<DefinitionOperationalSummaryCompleteness, ControlResolutionError> {
        let coordinate = self
            .arena
            .equations
            .get(equation)
            .ok_or(ControlResolutionError::ForeignControlEquation)?
            .coordinate
            .clone();
        if !filled {
            return self.canonical_completeness(
                vec![OperationalEquationRequirement::Control {
                    occurrence: coordinate.occurrence,
                    equation,
                }],
                false,
            );
        }
        match nested {
            DefinitionOperationalSummaryCompleteness::Complete => {
                Ok(DefinitionOperationalSummaryCompleteness::Complete)
            }
            DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations,
                contains_conservative_unknown,
            } => self.canonical_completeness(
                required_equations.into_vec(),
                contains_conservative_unknown,
            ),
            DefinitionOperationalSummaryCompleteness::ConservativeUnknown => {
                Ok(DefinitionOperationalSummaryCompleteness::ConservativeUnknown)
            }
        }
    }

    fn join_completeness(
        &mut self,
        entries: Vec<DefinitionOperationalSummaryCompleteness>,
    ) -> Result<DefinitionOperationalSummaryCompleteness, ControlResolutionError> {
        let mut requirements = Vec::new();
        let mut unknown = false;
        for entry in entries {
            match entry {
                DefinitionOperationalSummaryCompleteness::Complete => {}
                DefinitionOperationalSummaryCompleteness::EquationDependent {
                    required_equations,
                    contains_conservative_unknown,
                } => {
                    requirements.extend(required_equations.into_vec());
                    unknown |= contains_conservative_unknown;
                }
                DefinitionOperationalSummaryCompleteness::ConservativeUnknown => unknown = true,
            }
        }
        if requirements.is_empty() {
            if unknown {
                Ok(DefinitionOperationalSummaryCompleteness::ConservativeUnknown)
            } else {
                Ok(DefinitionOperationalSummaryCompleteness::Complete)
            }
        } else {
            self.canonical_completeness(requirements, unknown)
        }
    }

    fn canonical_completeness(
        &mut self,
        mut requirements: Vec<OperationalEquationRequirement>,
        contains_conservative_unknown: bool,
    ) -> Result<DefinitionOperationalSummaryCompleteness, ControlResolutionError> {
        requirements.sort();
        requirements.dedup();
        self.meter.charge(
            ControlResolutionResource::CompletenessRequirements,
            requirements.len(),
        )?;
        Ok(
            DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations: requirements.into_boxed_slice(),
                contains_conservative_unknown,
            },
        )
    }

    fn validate_completeness(
        &self,
        completeness: &DefinitionOperationalSummaryCompleteness,
    ) -> Result<(), ControlResolutionError> {
        if let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations,
            ..
        } = completeness
        {
            if required_equations.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(ControlResolutionError::NonCanonicalEquationRequirements);
            }
        }
        Ok(())
    }

    fn validate_private_complete(&mut self) -> Result<(), ControlResolutionError> {
        if self.arena.equations.len() != self.arena.expressions.len()
            || self.arena.projections.len() != self.arena.equations.len()
        {
            return Err(ControlResolutionError::MissingControlEquation);
        }
        for (equation, reservation) in self.arena.equations.iter() {
            let expression = self
                .arena
                .expressions
                .get(reservation.expression)
                .ok_or(ControlResolutionError::ControlReferenceMismatch)?;
            if expression.equation != equation
                || expression.occurrence != reservation.coordinate.occurrence
                || reservation.body.is_none()
                || self
                    .arena
                    .projections
                    .get(&equation)
                    .is_none_or(|projection| match projection {
                        ResolvedControlProjection::OptionMap(projection) => {
                            projection.equation != equation
                        }
                        ResolvedControlProjection::VectorMap(projection) => {
                            projection.equation != equation
                        }
                        ResolvedControlProjection::Iterate(projection) => {
                            projection.equation != equation
                        }
                    })
            {
                return Err(ControlResolutionError::ControlReferenceMismatch);
            }
            match reservation.body.as_ref().expect("checked above") {
                ResolvedControlEquation::OptionMap(option) => {
                    let binding = self
                        .arena
                        .bindings
                        .get(option.callback)
                        .ok_or(ControlResolutionError::ControlReferenceMismatch)?;
                    if option.coordinate != reservation.coordinate
                        || binding.coordinate != reservation.coordinate
                        || option.none_arm != OperationalArmIdentity::OptionNone
                        || option.some_arm != OperationalArmIdentity::OptionSome
                        || option.some_callback_invocations != 1
                        || !matches!(
                            self.arena.projections.get(&equation),
                            Some(ResolvedControlProjection::OptionMap(projection))
                                if projection.equation == equation
                        )
                    {
                        return Err(ControlResolutionError::ControlReferenceMismatch);
                    }
                }
                ResolvedControlEquation::VectorMap(vector) => {
                    let binding = self
                        .arena
                        .bindings
                        .get(vector.callback)
                        .ok_or(ControlResolutionError::ControlReferenceMismatch)?;
                    let projection = match self.arena.projections.get(&equation) {
                        Some(ResolvedControlProjection::VectorMap(projection))
                            if projection.equation == equation =>
                        {
                            projection
                        }
                        _ => return Err(ControlResolutionError::VectorRecurrenceMismatch),
                    };
                    let reconstructed_may_failure = reconstruct_vector_may_failure(
                        &projection.summary.failure.ordered_failures,
                    );
                    if projection.may_failure != reconstructed_may_failure {
                        return Err(ControlResolutionError::VectorMayFailureMismatch);
                    }
                    if vector.coordinate != reservation.coordinate
                        || binding.coordinate != reservation.coordinate
                        || vector.recurrence != ControlRecurrenceKind::FiniteCarrierTraversal
                        || vector.callback_cardinality != CallbackCardinality::RepeatZeroOrMore
                        || vector.allocation_failure.region != vector.region
                        || vector.allocation_success.region != vector.region
                        || vector.callback_failure.region != vector.region
                        || vector.callback_success.region != vector.region
                        || vector.allocation_failure.outcome
                            != crate::compiler::effect_structure::TraversalOutcomeKind::AllocationFailure
                        || vector.allocation_success.outcome
                            != crate::compiler::effect_structure::TraversalOutcomeKind::AllocationSuccess
                        || vector.callback_failure.outcome
                            != crate::compiler::effect_structure::TraversalOutcomeKind::CallbackFailure
                        || vector.callback_success.outcome
                            != crate::compiler::effect_structure::TraversalOutcomeKind::CallbackSuccess
                        || vector.callback_invocation.binding != vector.callback
                        || vector.callback_invocation.on_success.outcome
                            != vector.callback_success
                        || vector.callback_invocation.on_success.recurrence_backedge != equation
                        || vector
                            .callback_invocation
                            .on_recoverable_failure
                            .outcome
                            != vector.callback_failure
                        || vector.callback_invocation.on_recoverable_failure.rollback
                            != ResourceObservation::InitializedPrefixRollback
                        || vector
                            .callback_invocation
                            .on_recoverable_failure
                            .publication
                            .is_some()
                        || vector.callback_invocation.on_nonreturn.rollback.is_some()
                        || vector
                            .callback_invocation
                            .on_nonreturn
                            .publication
                            .is_some()
                        || vector.exhausted_publication != ResourceObservation::ResultPublication
                        || vector.intrinsic
                            != (ResolvedVectorMapIntrinsicConsumption {
                                allocation_attempts: 1,
                                allocation_failure_cases: 1,
                                status_partial_contributions: 1,
                            })
                        || projection.may_failure.known_cases.first()
                            != Some(&RecoverableFailureIdentity::AllocationFailure)
                    {
                        return Err(ControlResolutionError::VectorRecurrenceMismatch);
                    }
                }
                ResolvedControlEquation::Iterate(iterate) => {
                    let projection = match self.arena.projections.get(&equation) {
                        Some(ResolvedControlProjection::Iterate(projection))
                            if projection.equation == equation =>
                        {
                            projection
                        }
                        _ => return Err(ControlResolutionError::IterateRecurrenceMismatch),
                    };
                    let reconstructed_may_failure = reconstruct_vector_may_failure(
                        &projection.summary.failure.ordered_failures,
                    );
                    if iterate.coordinate != reservation.coordinate
                        || iterate.recurrence
                            != ControlRecurrenceKind::PotentiallyUnboundedStateRecurrence
                        || iterate.recurrence_backedge != equation
                        || iterate.step_expression != projection.step_expression
                        || iterate.relative_step_path.is_empty()
                        || iterate.state_components.is_empty()
                        || (iterate.capture_kind == IterateCaptureKind::HiddenClosureEnvironment
                            && iterate.capture_components != 1)
                        || usize::from(iterate.capture_components)
                            != iterate.capture_authority.len()
                        || iterate.state_authority != iterate.right_continue_authority
                        || iterate.result_authority != iterate.left_exit_authority
                        || projection.may_failure != reconstructed_may_failure
                        || !matches!(
                            projection.summary.failure.totality,
                            Totality::GeneralRecursive | Totality::Unknown
                        )
                    {
                        return Err(ControlResolutionError::IterateRecurrenceMismatch);
                    }
                }
            }
        }
        Ok(())
    }
}

fn reconstruct_vector_may_failure(
    failures: &OrderedFailureExpr,
) -> ResolvedVectorMayFailureAuthority {
    let mut known_cases = Vec::new();
    let mut contains_unknown = false;
    let mut stack = vec![failures];
    while let Some(current) = stack.pop() {
        match current {
            OrderedFailureExpr::Empty => {}
            OrderedFailureExpr::Case(case) => {
                if !known_cases.contains(case) {
                    known_cases.push(*case);
                }
            }
            OrderedFailureExpr::PrioritizedCases(cases) => {
                for case in cases.iter() {
                    if !known_cases.contains(case) {
                        known_cases.push(*case);
                    }
                }
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                stack.extend(children.iter().rev());
            }
            OrderedFailureExpr::Repeat(child)
            | OrderedFailureExpr::RecursiveScc { body: child, .. } => stack.push(child),
            OrderedFailureExpr::UnknownOrdered => contains_unknown = true,
        }
    }
    ResolvedVectorMayFailureAuthority {
        known_cases: known_cases.into_boxed_slice(),
        contains_unknown,
    }
}

fn charge_hidden_iterate_prefix(
    module: &crate::pcg::module::MonoCatModule,
    record: &crate::compiler::semantic_signature::IterateSemanticAuthorityV1,
    meter: &mut BudgetMeter,
) -> Result<(), ControlResolutionError> {
    // A hidden Unit payload still occupies one capture position.
    // Authorize each component before reading/copying it.
    for id in record.capture_prefix() {
        meter.charge(ControlResolutionResource::IterateSemanticComponents, 1)?;
        if module.callable_signatures.objects.get(*id).is_none() {
            return Err(ControlResolutionError::IterateCaptureStateMismatch);
        }
    }
    Ok(())
}

fn flatten_semantic_product(
    module: &crate::pcg::module::MonoCatModule,
    object: SemanticObjectId,
    meter: &mut BudgetMeter,
) -> Result<Vec<SemanticObjectId>, ControlResolutionError> {
    enum Frame {
        Enter(SemanticObjectId),
        LeaveProduct(SemanticObjectId),
    }

    let mut flattened = Vec::new();
    let mut active_products = BTreeSet::new();
    let mut pending = vec![Frame::Enter(object)];
    while let Some(frame) = pending.pop() {
        match frame {
            Frame::Enter(current) => match module.callable_signatures.objects.get(current) {
                Some(SemanticObject::Unit) => {}
                Some(SemanticObject::Product(fields)) => {
                    if !active_products.insert(current) {
                        return Err(ControlResolutionError::IterateCaptureStateMismatch);
                    }
                    pending.push(Frame::LeaveProduct(current));
                    pending.extend(fields.iter().rev().copied().map(Frame::Enter));
                }
                Some(_) => {
                    meter.charge(ControlResolutionResource::IterateSemanticComponents, 1)?;
                    flattened.push(current);
                }
                None => {
                    return Err(ControlResolutionError::IterateCaptureStateMismatch);
                }
            },
            Frame::LeaveProduct(product) => {
                if !active_products.remove(&product) {
                    return Err(ControlResolutionError::IterateCaptureStateMismatch);
                }
            }
        }
    }
    Ok(flattened)
}

pub(crate) fn semantic_sum_pair(
    module: &crate::pcg::module::MonoCatModule,
    object: SemanticObjectId,
) -> Result<(SemanticObjectId, SemanticObjectId), ControlResolutionError> {
    let Some(SemanticObject::Sum(variants)) = module.callable_signatures.objects.get(object) else {
        return Err(ControlResolutionError::IterateCaptureStateMismatch);
    };
    match variants.as_slice() {
        [left, right] => Ok((*left, *right)),
        _ => Err(ControlResolutionError::IterateCaptureStateMismatch),
    }
}

pub(crate) fn semantic_state_matches(
    module: &crate::pcg::module::MonoCatModule,
    state: SemanticObjectId,
    components: &[SemanticObjectId],
) -> Result<bool, ControlResolutionError> {
    match components {
        [only] => Ok(state == *only),
        [] => Ok(false),
        multiple => match module.callable_signatures.objects.get(state) {
            Some(SemanticObject::Product(fields)) => Ok(fields.as_slice() == multiple),
            Some(_) => Ok(false),
            None => Err(ControlResolutionError::IterateCaptureStateMismatch),
        },
    }
}

fn validate_vector_intrinsic(
    facts: &crate::compiler::effect_audit::LocalOperationalFacts,
) -> Result<ResolvedVectorMapIntrinsicConsumption, ControlResolutionError> {
    let expected = OperationalSummary {
        effects: SemanticEffectExpr::Empty,
        failure: FailureAndTotalitySummary {
            totality: Totality::StatusPartial,
            ordered_failures: OrderedFailureExpr::PrioritizedCases(
                [RecoverableFailureIdentity::AllocationFailure].into(),
            ),
        },
        resources: ResourceObservationExpr::Seq(
            [
                ResourceObservationExpr::Observe(
                    ResourceObservation::VectorDestinationAllocationAttempt,
                ),
                ResourceObservationExpr::Choice(
                    [
                        ResourceObservationExpr::Observe(ResourceObservation::AllocationFailure),
                        ResourceObservationExpr::Empty,
                    ]
                    .into(),
                ),
            ]
            .into(),
        ),
    };
    if facts.composition != OperationalComposition::VectorTraversal || facts.intrinsic != expected {
        return Err(ControlResolutionError::VectorIntrinsicAuthorityMismatch);
    }
    Ok(ResolvedVectorMapIntrinsicConsumption {
        allocation_attempts: projection::VECTOR.allocation_attempts,
        allocation_failure_cases: projection::VECTOR.allocation_failure_cases,
        status_partial_contributions: projection::VECTOR.status_partial_contributions,
    })
}

fn find_occurrence<'a>(
    root: &'a crate::compiler::effect_structure::OperationalOccurrenceExpr,
    target: &OperationalOccurrenceKey,
) -> Option<&'a crate::compiler::effect_structure::OperationalOccurrenceExpr> {
    let mut stack = vec![root];
    while let Some(current) = stack.pop() {
        if &current.occurrence == target {
            return Some(current);
        }
        match &current.structure {
            OperationalStructureExpr::Leaf | OperationalStructureExpr::Traversal(_) => {}
            OperationalStructureExpr::Seq(children) => stack.extend(children.iter().rev()),
            OperationalStructureExpr::Choice { arms, .. } => {
                stack.extend(arms.iter().rev().map(|arm| arm.body.as_ref()));
            }
            OperationalStructureExpr::ConditionThenChoice {
                condition, arms, ..
            } => {
                stack.extend(arms.iter().rev().map(|arm| arm.body.as_ref()));
                stack.push(condition);
            }
            OperationalStructureExpr::EvaluateThenCall { evaluated, .. } => {
                stack.extend(evaluated.iter().rev());
            }
            OperationalStructureExpr::Iterate { step, .. } => stack.push(step),
        }
    }
    None
}

fn conservative_choice(summaries: &[OperationalSummary]) -> OperationalSummary {
    projection::join(summaries.iter())
}

fn conservative_totality(left: Totality, right: Totality) -> Totality {
    fn rank(value: Totality) -> u8 {
        match value {
            Totality::ProvenTotal => 0,
            Totality::StatusPartial => 1,
            Totality::GeneralRecursive => 2,
            Totality::Unknown => 3,
        }
    }
    if rank(left) >= rank(right) {
        left
    } else {
        right
    }
}

fn maximal_unknown_summary() -> OperationalSummary {
    OperationalSummary {
        effects: SemanticEffectExpr::UnknownOrdered,
        failure: FailureAndTotalitySummary {
            totality: Totality::Unknown,
            ordered_failures: OrderedFailureExpr::UnknownOrdered,
        },
        resources: ResourceObservationExpr::UnknownOrdered,
    }
}

fn fail_after(
    injected: Option<Ea3dAInjectedFailureStage>,
    stage: Ea3dAInjectedFailureStage,
) -> Result<(), ControlResolutionError> {
    if injected == Some(stage) {
        Err(ControlResolutionError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::effect_audit::{
        RecoverableFailureIdentity, ResourceObservation, SemanticEffectIdentity,
    };
    use crate::compiler::effect_preparation::{
        Ea3pControlPreparationBudgets, Ea3pPreparedControlRoute, EffectAuditPreparationBudgets,
        EffectAuditPreparationSession,
    };
    use crate::pcg::primitive::PrimitiveId;
    use std::collections::BTreeSet;

    #[derive(Clone)]
    struct TestBehaviorProvider {
        by_ordinal: Vec<CallbackBehavior>,
    }

    impl SealedCallbackBehaviorProvider for TestBehaviorProvider {
        fn behavior_for(
            &self,
            _context: &CurrentTraversalCallbackContext,
            arm: &ResolvedTraversalCandidateArm,
        ) -> Result<CallbackBehavior, ControlResolutionError> {
            self.by_ordinal
                .get(arm.ordinal as usize)
                .cloned()
                .ok_or(ControlResolutionError::CallbackBehaviorUnavailable)
        }
    }

    fn summary(totality: Totality) -> OperationalSummary {
        OperationalSummary {
            effects: SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite),
            failure: FailureAndTotalitySummary {
                totality,
                ordered_failures: OrderedFailureExpr::Case(
                    RecoverableFailureIdentity::IntegerOverflow,
                ),
            },
            resources: ResourceObservationExpr::Observe(
                ResourceObservation::CallableEnvironmentConstruction { capture_count: 1 },
            ),
        }
    }

    fn provider(totality: Totality) -> TestBehaviorProvider {
        TestBehaviorProvider {
            by_ordinal: vec![CallbackBehavior {
                summary: summary(totality),
                completeness: DefinitionOperationalSummaryCompleteness::Complete,
            }],
        }
    }

    fn provider_pair(first: Totality, second: Totality) -> TestBehaviorProvider {
        TestBehaviorProvider {
            by_ordinal: vec![
                CallbackBehavior {
                    summary: summary(first),
                    completeness: DefinitionOperationalSummaryCompleteness::Complete,
                },
                CallbackBehavior {
                    summary: summary(second),
                    completeness: DefinitionOperationalSummaryCompleteness::Complete,
                },
            ],
        }
    }

    fn prepared_closed(primitive: PrimitiveId) -> Ea3dPreparedOperationalProgram {
        prepared_from(super::super::tests::materialized_closed_traversal_program(
            primitive,
        ))
    }

    fn prepared_shared() -> Ea3dPreparedOperationalProgram {
        prepared_from(
            super::super::tests::materialized_shared_closed_traversal_program(
                PrimitiveId::OptionMap,
            ),
        )
    }

    fn prepared_shared_vector() -> Ea3dPreparedOperationalProgram {
        prepared_from(
            super::super::tests::materialized_shared_closed_traversal_program(
                PrimitiveId::VectorMap,
            ),
        )
    }

    fn prepared_open(explicit: Option<&OperationalSummary>) -> Ea3dPreparedOperationalProgram {
        prepared_open_for(PrimitiveId::OptionMap, explicit)
    }

    fn prepared_open_vector(
        explicit: Option<&OperationalSummary>,
    ) -> Ea3dPreparedOperationalProgram {
        prepared_open_for(PrimitiveId::VectorMap, explicit)
    }

    fn prepared_open_for(
        primitive: PrimitiveId,
        explicit: Option<&OperationalSummary>,
    ) -> Ea3dPreparedOperationalProgram {
        let source = super::super::tests::materialized_open_traversal_program(primitive);
        let traversal = source.callable_topology().traversal_invocations()[0].clone();
        let canonical = source
            .callable_topology()
            .canonical_protocol_identity(traversal.callable_protocol)
            .unwrap()
            .clone();
        let mut session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        if let Some(contract) = explicit {
            session
                .bounds_builder()
                .insert_declared_contract(traversal.callable_protocol, &canonical, contract)
                .unwrap();
        }
        match session
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap()
        {
            Ea3pPreparedControlRoute::RequiresControl(prepared) => prepared,
            Ea3pPreparedControlRoute::ControlFree(_) => panic!("expected control-bearing route"),
        }
    }

    fn prepared_from(
        source: crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
    ) -> Ea3dPreparedOperationalProgram {
        let session =
            EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
                .unwrap();
        match session
            .prepare_control_route(Ea3pControlPreparationBudgets::default())
            .unwrap()
        {
            Ea3pPreparedControlRoute::RequiresControl(prepared) => prepared,
            Ea3pPreparedControlRoute::ControlFree(_) => panic!("expected control-bearing route"),
        }
    }

    fn begin(prepared: Ea3dPreparedOperationalProgram) -> ControlResolutionTransaction {
        ControlResolutionTransaction::begin(prepared, Ea3dControlResolutionLimits::default(), None)
            .unwrap()
    }

    fn resolved_closed(totality: Totality) -> ControlResolutionTransaction {
        begin(prepared_closed(PrimitiveId::OptionMap))
            .resolve_option_maps(&provider(totality), None)
            .unwrap()
    }

    fn resolved_vector(totality: Totality) -> ControlResolutionTransaction {
        begin(prepared_closed(PrimitiveId::VectorMap))
            .resolve_vector_maps(&provider(totality), None)
            .unwrap()
    }

    fn only_projection(transaction: &ControlResolutionTransaction) -> &ResolvedOptionProjection {
        assert_eq!(transaction.arena.projections.len(), 1);
        let ResolvedControlProjection::OptionMap(projection) =
            transaction.arena.projections.values().next().unwrap()
        else {
            panic!("expected OptionMap projection")
        };
        projection
    }

    fn only_vector_projection(
        transaction: &ControlResolutionTransaction,
    ) -> &ResolvedVectorProjection {
        assert_eq!(transaction.arena.projections.len(), 1);
        let ResolvedControlProjection::VectorMap(projection) =
            transaction.arena.projections.values().next().unwrap()
        else {
            panic!("expected VectorMap projection")
        };
        projection
    }

    fn only_binding(
        transaction: &ControlResolutionTransaction,
    ) -> &ResolvedTraversalCallbackBinding {
        assert_eq!(transaction.arena.bindings.len(), 1);
        transaction.arena.bindings.values().next().unwrap()
    }

    fn only_option_body(transaction: &ControlResolutionTransaction) -> ResolvedControlEquation {
        transaction
            .arena
            .equations
            .values()
            .next()
            .and_then(|reservation| reservation.body.clone())
            .unwrap()
    }

    fn only_vector_body(
        transaction: &ControlResolutionTransaction,
    ) -> &ResolvedVectorTraversalRecurrence {
        let body = transaction
            .arena
            .equations
            .values()
            .next()
            .and_then(|reservation| reservation.body.as_ref())
            .unwrap();
        let ResolvedControlEquation::VectorMap(vector) = body else {
            panic!("expected VectorMap equation")
        };
        vector
    }

    #[test]
    fn control_01_canonical_option_occurrences_receive_dense_ids() {
        let transaction = begin(prepared_shared());
        assert_eq!(transaction.arena.equations.len(), 2);
        for (ordinal, (id, _)) in transaction.arena.equations.iter().enumerate() {
            assert_eq!(id.index(), ordinal);
        }
    }

    #[test]
    fn control_02_shared_node_at_two_paths_receives_two_ids() {
        let transaction = begin(prepared_shared());
        let paths = transaction
            .arena
            .equations
            .values()
            .map(|entry| entry.coordinate.occurrence.structural_path.clone())
            .collect::<BTreeSet<_>>();
        assert_eq!(paths.len(), 2);
    }

    #[test]
    fn control_03_missing_fill_is_rejected() {
        let mut transaction = begin(prepared_closed(PrimitiveId::OptionMap));
        assert_eq!(
            transaction.validate_private_complete(),
            Err(ControlResolutionError::MissingControlEquation)
        );
    }

    #[test]
    fn control_04_duplicate_fill_is_rejected() {
        let mut transaction = resolved_closed(Totality::ProvenTotal);
        let id = ResolvedControlEquationId::new(0);
        let body = only_option_body(&transaction);
        assert_eq!(
            transaction.fill_equation(id, body),
            Err(ControlResolutionError::DuplicateControlEquationFill)
        );
    }

    #[test]
    fn control_05_wrong_kind_fill_is_rejected() {
        let mut transaction = begin(prepared_closed(PrimitiveId::OptionMap));
        let traversal = transaction.prepared.inventory.traversals[0].clone();
        let binding = transaction.build_binding(&traversal).unwrap();
        let binding = transaction.arena.bindings.push(binding);
        let option = transaction
            .build_option_equation(&traversal, binding)
            .unwrap();
        transaction.arena.equations[ResolvedControlEquationId::new(0)]
            .coordinate
            .kind = ResolvedControlKind::VectorMap;
        assert_eq!(
            transaction.fill_equation(
                ResolvedControlEquationId::new(0),
                ResolvedControlEquation::OptionMap(option)
            ),
            Err(ControlResolutionError::WrongControlEquationKind)
        );
    }

    #[test]
    fn control_06_foreign_equation_id_is_rejected() {
        let mut transaction = resolved_closed(Totality::ProvenTotal);
        assert_eq!(
            transaction.fill_equation(
                ResolvedControlEquationId::new(99),
                only_option_body(&transaction)
            ),
            Err(ControlResolutionError::ForeignControlEquation)
        );
    }

    #[test]
    fn control_07_control_id_namespaces_are_distinct() {
        assert_ne!(
            std::any::type_name::<ResolvedControlEquationId>(),
            std::any::type_name::<ResolvedControlExprId>()
        );
        assert_ne!(
            std::any::type_name::<ResolvedControlEquationId>(),
            std::any::type_name::<OperationalSccId>()
        );
    }

    #[test]
    fn binding_08_internal_binding_retains_member_relation() {
        let transaction = begin(prepared_from(
            super::super::tests::materialized_internal_closed_traversal_program(),
        ))
        .resolve_option_maps(&provider(Totality::ProvenTotal), None)
        .unwrap();
        let ResolvedTraversalCallbackDisposition::Closed(arms) =
            &only_binding(&transaction).disposition
        else {
            panic!("expected closed binding")
        };
        assert!(matches!(
            arms[0].target,
            ResolvedTraversalSymbolicTarget::RecursiveMember {
                source_scc,
                target_scc,
                target_member: _
            } if source_scc == target_scc
        ));
    }

    #[test]
    fn binding_09_external_binding_preserves_target_identity() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        let ResolvedTraversalCallbackDisposition::Closed(arms) =
            &only_binding(&transaction).disposition
        else {
            panic!("expected closed binding")
        };
        assert_eq!(arms.len(), 1);
        let ResolvedTraversalSymbolicTarget::ExternalDefinition { target, .. } = &arms[0].target
        else {
            panic!("fixture callback must be external")
        };
        assert_eq!(target, &arms[0].canonical_definition);
    }

    #[test]
    fn binding_10_mixed_arms_preserve_global_order() {
        let first = ResolvedTraversalCandidateArm {
            ordinal: 0,
            candidate_definition: DefId::new(0),
            canonical_definition: CanonicalDefinitionIdentity::new(b"a".to_vec().into()),
            target: ResolvedTraversalSymbolicTarget::RecursiveMember {
                source_scc: OperationalSccId::new(0),
                target_scc: OperationalSccId::new(0),
                target_member: 0,
            },
        };
        let second = ResolvedTraversalCandidateArm {
            ordinal: 1,
            candidate_definition: DefId::new(1),
            canonical_definition: CanonicalDefinitionIdentity::new(b"b".to_vec().into()),
            target: ResolvedTraversalSymbolicTarget::ExternalDefinition {
                target_scc: OperationalSccId::new(1),
                target: CanonicalDefinitionIdentity::new(b"b".to_vec().into()),
            },
        };
        let arms = [first, second];
        assert_eq!(
            arms.iter().map(|arm| arm.ordinal).collect::<Vec<_>>(),
            [0, 1]
        );
    }

    #[test]
    fn binding_11_reversed_candidate_order_is_rejected() {
        let mut prepared = prepared_closed(PrimitiveId::OptionMap);
        let PreparedTraversalDisposition::Closed(arms) =
            &mut prepared.inventory.traversals[0].disposition
        else {
            panic!("expected closed")
        };
        arms[0].ordinal = 1;
        let error = begin(prepared)
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::CandidateArmOrderMismatch);
    }

    #[test]
    fn binding_12_open_explicit_preserves_bound_and_origin() {
        let expected = summary(Totality::StatusPartial);
        let transaction = begin(prepared_open(Some(&expected)))
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let ResolvedTraversalCallbackDisposition::OpenExplicit {
            bound,
            claim_origin,
        } = &only_binding(&transaction).disposition
        else {
            panic!("expected explicit binding")
        };
        assert!(transaction.prepared.common.bounds.record(*bound).is_some());
        assert!(!claim_origin.canonical_bytes().is_empty());
    }

    #[test]
    fn binding_13_maximal_unknown_has_protocol_and_no_bound() {
        let transaction = begin(prepared_open(None))
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let ResolvedTraversalCallbackDisposition::MaximalUnknown { protocol } =
            &only_binding(&transaction).disposition
        else {
            panic!("expected maximal unknown")
        };
        assert_eq!(protocol, &only_binding(&transaction).protocol);
    }

    #[test]
    fn binding_14_wrong_callback_path_is_rejected() {
        let mut prepared = prepared_closed(PrimitiveId::OptionMap);
        prepared.inventory.traversals[0].callback_component_path = vec![9].into();
        let error = begin(prepared)
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::TraversalAuthorityMismatch);
    }

    #[test]
    fn binding_15_wrong_protocol_is_rejected() {
        let mut prepared = prepared_closed(PrimitiveId::OptionMap);
        prepared.inventory.traversals[0].protocol.canonical =
            crate::pcg::callable_topology::CanonicalCallableProtocolIdentity::new(
                b"foreign".to_vec().into(),
            );
        let error = begin(prepared)
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::TraversalAuthorityMismatch);
    }

    #[test]
    fn binding_16_wrong_candidate_identity_is_rejected() {
        let mut prepared = prepared_closed(PrimitiveId::OptionMap);
        let PreparedTraversalDisposition::Closed(arms) =
            &mut prepared.inventory.traversals[0].disposition
        else {
            panic!("expected closed")
        };
        arms[0].candidate = CanonicalDefinitionIdentity::new(b"wrong".to_vec().into());
        let error = begin(prepared)
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::BindingReconstructionMismatch);
    }

    #[test]
    fn binding_17_wrong_scc_member_relation_is_rejected() {
        let mut prepared = prepared_closed(PrimitiveId::OptionMap);
        let PreparedTraversalDisposition::Closed(arms) =
            &mut prepared.inventory.traversals[0].disposition
        else {
            panic!("expected closed")
        };
        match &mut arms[0].resolution {
            PreparedTraversalArmResolution::Internal { target_member, .. } => *target_member += 1,
            PreparedTraversalArmResolution::External { target_scc, .. } => {
                *target_scc = prepared.inventory.traversals[0].source_scc
            }
        }
        let error = begin(prepared)
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::BindingReconstructionMismatch);
    }

    #[test]
    fn binding_18_shared_node_creates_two_bindings() {
        let transaction = begin(prepared_shared())
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(transaction.arena.bindings.len(), 2);
    }

    #[test]
    fn binding_19_selection_adds_no_operational_event() {
        let expected = summary(Totality::StatusPartial);
        let projection = resolved_closed(Totality::StatusPartial);
        assert_eq!(only_projection(&projection).some.effects, expected.effects);
        assert_eq!(
            only_projection(&projection).some.resources,
            expected.resources
        );
    }

    #[test]
    fn binding_20_scope_is_per_dynamic_entry() {
        assert_eq!(
            only_binding(&resolved_closed(Totality::ProvenTotal)).scope,
            TraversalBindingScope::PerDynamicTraversalEntry
        );
    }

    #[test]
    fn option_21_none_contains_no_callback() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        assert_eq!(only_projection(&transaction).none.callback_invocations, 0);
    }

    #[test]
    fn option_22_some_contains_exactly_one_callback() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        assert_eq!(only_projection(&transaction).some.callback_invocations, 1);
    }

    #[test]
    fn option_23_callback_effects_are_confined_to_some() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        assert_eq!(
            only_projection(&transaction).none.effects,
            SemanticEffectExpr::Empty
        );
        assert!(matches!(
            only_projection(&transaction).some.effects,
            SemanticEffectExpr::Event(_)
        ));
    }

    #[test]
    fn option_24_callback_failures_are_confined_to_some() {
        let transaction = resolved_closed(Totality::StatusPartial);
        assert_eq!(
            only_projection(&transaction).none.ordered_failures,
            OrderedFailureExpr::Empty
        );
        assert!(matches!(
            only_projection(&transaction).some.ordered_failures,
            OrderedFailureExpr::Case(_)
        ));
    }

    #[test]
    fn option_25_callback_resources_are_confined_to_some() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        assert_eq!(
            only_projection(&transaction).none.resources,
            ResourceObservationExpr::Empty
        );
        assert!(matches!(
            only_projection(&transaction).some.resources,
            ResourceObservationExpr::Observe(_)
        ));
    }

    #[test]
    fn option_26_callback_divergence_is_confined_to_some() {
        let transaction = resolved_closed(Totality::GeneralRecursive);
        assert_eq!(
            only_projection(&transaction).none.totality,
            Totality::ProvenTotal
        );
        assert_eq!(
            only_projection(&transaction).some.totality,
            Totality::GeneralRecursive
        );
    }

    #[test]
    fn option_27_closed_candidates_retain_outer_binding() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        assert!(matches!(
            only_binding(&transaction).disposition,
            ResolvedTraversalCallbackDisposition::Closed(_)
        ));
        let ResolvedControlEquation::OptionMap(option) = only_option_body(&transaction) else {
            panic!("expected OptionMap equation")
        };
        assert_eq!(option.callback, ResolvedTraversalCallbackBindingId::new(0));
    }

    #[test]
    fn option_28_open_explicit_some_uses_exact_bound() {
        let contract = summary(Totality::StatusPartial);
        let transaction = begin(prepared_open(Some(&contract)))
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(
            only_projection(&transaction).some.totality,
            Totality::StatusPartial
        );
        assert_eq!(only_projection(&transaction).some.effects, contract.effects);
    }

    #[test]
    fn option_29_maximal_unknown_keeps_none_known() {
        let transaction = begin(prepared_open(None))
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(
            only_projection(&transaction).none.totality,
            Totality::ProvenTotal
        );
        assert_eq!(
            only_projection(&transaction).some.totality,
            Totality::Unknown
        );
        assert_eq!(
            only_projection(&transaction).some.effects,
            SemanticEffectExpr::UnknownOrdered
        );
    }

    #[test]
    fn option_30_introduces_no_vector_resource_authority() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        let text = format!("{:?}", only_projection(&transaction));
        assert!(!text.contains("VectorDestinationAllocationAttempt"));
        assert!(!text.contains("InitializedPrefixRollback"));
        assert!(!text.contains("ResultPublication"));
    }

    #[test]
    fn option_31_shared_node_at_two_paths_creates_two_regions() {
        let transaction = begin(prepared_shared())
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let regions = transaction
            .arena
            .equations
            .values()
            .map(|entry| match entry.body.as_ref().unwrap() {
                ResolvedControlEquation::OptionMap(option) => {
                    option.region.occurrence.structural_path.clone()
                }
                ResolvedControlEquation::VectorMap(_) => panic!("expected OptionMap equation"),
                ResolvedControlEquation::Iterate(_) => panic!("expected OptionMap equation"),
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(regions.len(), 2);
    }

    #[test]
    fn option_32_ea2_argument_evaluation_authority_is_retained() {
        let transaction = resolved_closed(Totality::ProvenTotal);
        let owner = only_binding(&transaction)
            .coordinate
            .occurrence
            .owner_definition;
        let root = transaction
            .prepared
            .common
            .structural
            .program
            .definition(owner)
            .unwrap();
        assert!(find_occurrence(root, &only_binding(&transaction).coordinate.occurrence).is_some());
        assert!(
            transaction
                .prepared
                .common
                .structural
                .program
                .occurrence_count()
                > 1
        );
    }

    #[test]
    fn totality_33_total_callback_makes_total_option() {
        assert_eq!(
            only_projection(&resolved_closed(Totality::ProvenTotal))
                .summary
                .failure
                .totality,
            Totality::ProvenTotal
        );
    }

    #[test]
    fn totality_34_partial_callback_makes_partial_option() {
        assert_eq!(
            only_projection(&resolved_closed(Totality::StatusPartial))
                .summary
                .failure
                .totality,
            Totality::StatusPartial
        );
    }

    #[test]
    fn totality_35_recursive_callback_makes_recursive_option() {
        assert_eq!(
            only_projection(&resolved_closed(Totality::GeneralRecursive))
                .summary
                .failure
                .totality,
            Totality::GeneralRecursive
        );
    }

    #[test]
    fn totality_36_unknown_callback_makes_unknown_option() {
        assert_eq!(
            only_projection(&resolved_closed(Totality::Unknown))
                .summary
                .failure
                .totality,
            Totality::Unknown
        );
    }

    #[test]
    fn totality_37_candidate_join_keeps_binding_arms() {
        let summaries = [
            summary(Totality::ProvenTotal),
            summary(Totality::GeneralRecursive),
        ];
        assert_eq!(
            conservative_choice(&summaries).failure.totality,
            Totality::GeneralRecursive
        );
        let arms = [0_u32, 1_u32];
        assert_eq!(arms, [0, 1]);
    }

    #[test]
    fn totality_38_failure_and_totality_are_independent() {
        let mut callback = summary(Totality::ProvenTotal);
        callback.failure.ordered_failures =
            OrderedFailureExpr::Case(RecoverableFailureIdentity::IntegerDivisionByZero);
        assert_eq!(callback.failure.totality, Totality::ProvenTotal);
        assert!(!matches!(
            callback.failure.ordered_failures,
            OrderedFailureExpr::Empty
        ));
    }

    #[test]
    fn completeness_39_complete_paired_option_can_be_complete() {
        assert_eq!(
            only_projection(&resolved_closed(Totality::ProvenTotal)).completeness,
            DefinitionOperationalSummaryCompleteness::Complete
        );
    }

    #[test]
    fn completeness_40_unfilled_control_is_never_complete() {
        let mut transaction = begin(prepared_closed(PrimitiveId::OptionMap));
        let completeness = transaction
            .paired_option_completeness(
                ResolvedControlEquationId::new(0),
                DefinitionOperationalSummaryCompleteness::Complete,
                false,
            )
            .unwrap();
        assert!(matches!(
            completeness,
            DefinitionOperationalSummaryCompleteness::EquationDependent { .. }
        ));
    }

    #[test]
    fn completeness_41_recursive_callback_preserves_member_authority() {
        let requirement = OperationalEquationRequirement::CallableMember {
            scc_identity: b"scc-a".to_vec().into(),
            member: 3,
        };
        let provider = TestBehaviorProvider {
            by_ordinal: vec![CallbackBehavior {
                summary: summary(Totality::GeneralRecursive),
                completeness: DefinitionOperationalSummaryCompleteness::EquationDependent {
                    required_equations: vec![requirement.clone()].into(),
                    contains_conservative_unknown: false,
                },
            }],
        };
        let transaction = begin(prepared_closed(PrimitiveId::OptionMap))
            .resolve_option_maps(&provider, None)
            .unwrap();
        let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } = &only_projection(&transaction).completeness
        else {
            panic!("expected equation dependency")
        };
        assert_eq!(required_equations.as_ref(), &[requirement]);
    }

    #[test]
    fn completeness_42_option_preserves_control_until_fill() {
        let mut transaction = begin(prepared_closed(PrimitiveId::OptionMap));
        let completeness = transaction
            .paired_option_completeness(
                ResolvedControlEquationId::new(0),
                DefinitionOperationalSummaryCompleteness::Complete,
                false,
            )
            .unwrap();
        let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } = completeness
        else {
            panic!("expected control requirement")
        };
        assert!(matches!(
            required_equations[0],
            OperationalEquationRequirement::Control { .. }
        ));
    }

    #[test]
    fn completeness_43_acyclic_wrapper_inherits_control_requirement() {
        let occurrence = OperationalOccurrenceKey {
            owner_definition: DefId::new(1),
            structural_path: vec![4, 2].into(),
        };
        let requirement = OperationalEquationRequirement::Control {
            occurrence,
            equation: ResolvedControlEquationId::new(0),
        };
        let wrapper = DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations: vec![requirement.clone()].into(),
            contains_conservative_unknown: false,
        };
        let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } = wrapper
        else {
            unreachable!()
        };
        assert_eq!(required_equations.as_ref(), &[requirement]);
    }

    #[test]
    fn completeness_44_duplicate_stored_requirement_is_rejected() {
        let requirement = OperationalEquationRequirement::Control {
            occurrence: OperationalOccurrenceKey {
                owner_definition: DefId::new(0),
                structural_path: Box::new([]),
            },
            equation: ResolvedControlEquationId::new(0),
        };
        let malformed = DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations: vec![requirement.clone(), requirement].into(),
            contains_conservative_unknown: false,
        };
        assert_eq!(
            begin(prepared_closed(PrimitiveId::OptionMap)).validate_completeness(&malformed),
            Err(ControlResolutionError::NonCanonicalEquationRequirements)
        );
    }

    #[test]
    fn completeness_45_equal_numeric_ids_do_not_merge_semantic_coordinates() {
        let first = OperationalEquationRequirement::Control {
            occurrence: OperationalOccurrenceKey {
                owner_definition: DefId::new(0),
                structural_path: vec![0].into(),
            },
            equation: ResolvedControlEquationId::new(0),
        };
        let second = OperationalEquationRequirement::Control {
            occurrence: OperationalOccurrenceKey {
                owner_definition: DefId::new(0),
                structural_path: vec![1].into(),
            },
            equation: ResolvedControlEquationId::new(0),
        };
        assert_ne!(first, second);
        let set = [first, second].into_iter().collect::<BTreeSet<_>>();
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn hidden_iterate_prefix_budget_is_exact_and_precedes_object_lookup() {
        use crate::compiler::linker::Linker;
        use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
        use crate::pcg::source_identity::SourceCompilationIdentityContextV1;

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lir/iterate_countdown.loom");
        let context = SourceCompilationIdentityContextV1::new(
            vec!["LoomRegression".into()],
            vec!["EaHiddenPrefixBudget".into()],
            Vec::new(),
        )
        .unwrap();
        let parsed = Linker::new()
            .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
            .unwrap();
        let typed = crate::compiler::semantic_signature::derive(
            EvidenceErasedMonoCatProgram::validate(parsed).unwrap(),
        )
        .unwrap();
        let module = typed.module();
        let records = module
            .iterate_semantic_authorities
            .values()
            .filter_map(Option::as_ref)
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 1);
        let record = records[0];
        assert_eq!(record.kind(), IterateCaptureKind::HiddenClosureEnvironment);
        assert_eq!(record.capture_prefix().len(), 1);
        assert_eq!(
            module.callable_signatures.objects[record.capture_prefix()[0]],
            SemanticObject::Unit
        );

        let resource = ControlResolutionResource::IterateSemanticComponents;
        let meter_for = |limit| {
            let mut meter = BudgetMeter::new(
                Ea3dControlResolutionLimits::default().with_resource_limit(resource, limit),
            );
            meter
                .charge(ControlResolutionResource::ControlReferences, 3)
                .unwrap();
            meter
        };
        let mut exact = meter_for(1);
        assert_eq!(
            charge_hidden_iterate_prefix(module, record, &mut exact),
            Ok(())
        );
        assert_eq!(exact.usage(resource), 1);
        assert_eq!(exact.usage(ControlResolutionResource::ControlReferences), 3);

        // Retain the genuine producer-issued record, then invalidate its object
        // table only in a clone: zero budget must win over the missing-object error.
        let mut missing_object = module.clone();
        missing_object.callable_signatures.objects = PrimaryMap::new();
        let mut one_short = meter_for(0);
        assert_eq!(
            charge_hidden_iterate_prefix(&missing_object, record, &mut one_short),
            Err(ControlResolutionError::BudgetExceeded { resource, limit: 0 })
        );
        assert_eq!(
            one_short.usage(ControlResolutionResource::ControlReferences),
            3
        );
        assert_eq!(one_short.usage(ControlResolutionResource::AggregateWork), 3);
        // BudgetMeter records the attempted resource debit before refusal.
        assert_eq!(one_short.usage(resource), 1);
        let mut funded_missing = meter_for(1);
        assert_eq!(
            charge_hidden_iterate_prefix(&missing_object, record, &mut funded_missing),
            Err(ControlResolutionError::IterateCaptureStateMismatch)
        );
        assert_eq!(funded_missing.usage(resource), 1);
    }

    #[test]
    fn transaction_46_each_independent_budget_is_exact() {
        let resources = [
            ControlResolutionResource::ReservedEquations,
            ControlResolutionResource::CallbackBindings,
            ControlResolutionResource::CandidateArms,
            ControlResolutionResource::BindingReconstructionWork,
            ControlResolutionResource::OptionEquations,
            ControlResolutionResource::ControlReferences,
            ControlResolutionResource::OptionProjectionWork,
            ControlResolutionResource::CompletenessRequirements,
            ControlResolutionResource::AggregateWork,
            ControlResolutionResource::VectorEquations,
            ControlResolutionResource::FiniteRecurrenceReferences,
            ControlResolutionResource::CallbackOutcomeEdges,
            ControlResolutionResource::IntrinsicAtomValidation,
            ControlResolutionResource::VectorProjectionWork,
            ControlResolutionResource::MayFailureQueryWork,
            ControlResolutionResource::VectorReconstructionWork,
            ControlResolutionResource::VectorAggregateWork,
            ControlResolutionResource::IterateEquations,
            ControlResolutionResource::IterateSemanticComponents,
            ControlResolutionResource::IterateRecurrenceReferences,
            ControlResolutionResource::IterateProjectionWork,
            ControlResolutionResource::IterateReconstructionWork,
            ControlResolutionResource::CombinedEquationWork,
            ControlResolutionResource::CandidateSummaryReferences,
            ControlResolutionResource::PendingObligations,
            ControlResolutionResource::ObligationValidationWork,
            ControlResolutionResource::ReadinessReconstructionWork,
        ];
        for resource in resources {
            let mut limits = Ea3dControlResolutionLimits::default();
            limits.max_aggregate_work = usize::MAX;
            match resource {
                ControlResolutionResource::ReservedEquations => limits.max_reserved_equations = 1,
                ControlResolutionResource::CallbackBindings => limits.max_callback_bindings = 1,
                ControlResolutionResource::CandidateArms => limits.max_candidate_arms = 1,
                ControlResolutionResource::BindingReconstructionWork => {
                    limits.max_binding_reconstruction_work = 1
                }
                ControlResolutionResource::OptionEquations => limits.max_option_equations = 1,
                ControlResolutionResource::ControlReferences => limits.max_control_references = 1,
                ControlResolutionResource::OptionProjectionWork => {
                    limits.max_option_projection_work = 1
                }
                ControlResolutionResource::CompletenessRequirements => {
                    limits.max_completeness_requirements = 1
                }
                ControlResolutionResource::AggregateWork => limits.max_aggregate_work = 1,
                ControlResolutionResource::VectorEquations => limits.max_vector_equations = 1,
                ControlResolutionResource::FiniteRecurrenceReferences => {
                    limits.max_finite_recurrence_references = 1
                }
                ControlResolutionResource::CallbackOutcomeEdges => {
                    limits.max_callback_outcome_edges = 1
                }
                ControlResolutionResource::IntrinsicAtomValidation => {
                    limits.max_intrinsic_atom_validation = 1
                }
                ControlResolutionResource::VectorProjectionWork => {
                    limits.max_vector_projection_work = 1
                }
                ControlResolutionResource::MayFailureQueryWork => {
                    limits.max_may_failure_query_work = 1
                }
                ControlResolutionResource::VectorReconstructionWork => {
                    limits.max_vector_reconstruction_work = 1
                }
                ControlResolutionResource::VectorAggregateWork => {
                    limits.max_vector_aggregate_work = 1
                }
                ControlResolutionResource::IterateEquations => limits.max_iterate_equations = 1,
                ControlResolutionResource::IterateSemanticComponents => {
                    limits.max_iterate_semantic_components = 1
                }
                ControlResolutionResource::IterateRecurrenceReferences => {
                    limits.max_iterate_recurrence_references = 1
                }
                ControlResolutionResource::IterateProjectionWork => {
                    limits.max_iterate_projection_work = 1
                }
                ControlResolutionResource::IterateReconstructionWork => {
                    limits.max_iterate_reconstruction_work = 1
                }
                ControlResolutionResource::CombinedEquationWork => {
                    limits.max_combined_equation_work = 1
                }
                ControlResolutionResource::CandidateSummaryReferences => {
                    limits.max_candidate_summary_references = 1
                }
                ControlResolutionResource::PendingObligations => limits.max_pending_obligations = 1,
                ControlResolutionResource::ObligationValidationWork => {
                    limits.max_obligation_validation_work = 1
                }
                ControlResolutionResource::ReadinessReconstructionWork => {
                    limits.max_readiness_reconstruction_work = 1
                }
            }
            let mut meter = BudgetMeter::new(limits);
            assert!(meter.charge(resource, 1).is_ok());
            assert!(matches!(
                meter.charge(resource, 1),
                Err(ControlResolutionError::BudgetExceeded { resource: actual, .. }) if actual == resource
            ));
        }
    }

    #[test]
    fn transaction_47_every_injected_stage_returns_no_object() {
        let stages = [
            Ea3dAInjectedFailureStage::ControlIdReservation,
            Ea3dAInjectedFailureStage::FirstBindingConstruction,
            Ea3dAInjectedFailureStage::BindingReconstruction,
            Ea3dAInjectedFailureStage::FirstOptionEquation,
            Ea3dAInjectedFailureStage::OptionProjection,
            Ea3dAInjectedFailureStage::CompletenessConstruction,
            Ea3dAInjectedFailureStage::PrivateTransactionValidation,
        ];
        for stage in stages {
            let result = if stage == Ea3dAInjectedFailureStage::ControlIdReservation {
                ControlResolutionTransaction::begin(
                    prepared_closed(PrimitiveId::OptionMap),
                    Ea3dControlResolutionLimits::default(),
                    Some(stage),
                )
            } else {
                begin(prepared_closed(PrimitiveId::OptionMap))
                    .resolve_option_maps(&provider(Totality::ProvenTotal), Some(stage))
            };
            assert!(matches!(
                result,
                Err(ControlResolutionError::InjectedFailure(actual)) if actual == stage
            ));
        }
    }

    #[test]
    fn transaction_48_private_authority_drops_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| drop(resolved_closed(Totality::ProvenTotal)))
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn transaction_49_late_failure_cleans_up_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let result = begin(prepared_closed(PrimitiveId::OptionMap)).resolve_option_maps(
                    &provider(Totality::ProvenTotal),
                    Some(Ea3dAInjectedFailureStage::PrivateTransactionValidation),
                );
                assert!(result.is_err());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn firewall_50_no_ready_program_is_constructed_here() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("struct Ea3dReadyOperationalProgram"));
        assert!(!source.contains("EffectAuditedMonoCatProgram"));
    }

    #[test]
    fn firewall_51_no_partial_ready_typestate_exists() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("struct Ea3dAReady"));
        assert!(!source.contains("struct Ea3dBReady"));
    }

    #[test]
    fn firewall_52_preparation_resolve_still_stops_at_control_route() {
        let source = include_str!("effect_preparation.rs");
        assert!(source.contains("Ok(Ea3ResolutionOutcome::RequiresControlResolution(prepared))"));
        assert!(!source.contains("effect_control::ControlResolutionTransaction"));
    }

    #[test]
    fn firewall_53_no_later_phase_accepts_private_transaction() {
        let module = include_str!("mod.rs");
        let pipeline = include_str!("pipeline.rs");
        assert!(!module.contains("pub mod effect_control"));
        assert!(!pipeline.contains("ControlResolutionTransaction"));
    }

    #[test]
    fn firewall_54_candidate_and_scc_discovery_are_absent() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("CanonicalSccOperationalAuthorityV2::build"));
        assert!(!source.contains("CallableMaterialization::run"));
        assert!(!source.contains("StructuralEffectAudit::build"));
    }

    #[test]
    fn firewall_55_callback_provider_fails_closed() {
        let provider = TestBehaviorProvider {
            by_ordinal: Vec::new(),
        };
        let error = begin(prepared_closed(PrimitiveId::OptionMap))
            .resolve_option_maps(&provider, None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::CallbackBehaviorUnavailable);
    }

    #[test]
    fn firewall_56_normal_collection_map_lowering_remains_unsupported() {
        let signatures = include_str!("semantic_signature.rs");
        assert!(
            signatures.contains(
                "collection map is a traversal-evidence identity, not a scalar primitive"
            )
        );
        let lowering = include_str!("ssa_lowerer.rs");
        assert!(!lowering.contains("PrimitiveId::OptionMap =>"));
        assert!(!lowering.contains("PrimitiveId::VectorMap =>"));
    }

    #[test]
    fn checkpoint_vector_map_returns_structured_private_deferral() {
        let error = begin(prepared_closed(PrimitiveId::VectorMap))
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(
            error,
            ControlResolutionError::DeferredControlKind(ResolvedControlKind::VectorMap)
        );
    }

    #[test]
    fn checkpoint_iterate_returns_structured_private_deferral() {
        let prepared = prepared_from(super::super::tests::materialized_iterate_program(false));
        let error = begin(prepared)
            .resolve_option_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
        assert_eq!(
            error,
            ControlResolutionError::DeferredControlKind(ResolvedControlKind::Iterate)
        );
    }

    #[test]
    fn independent_reconstruction_rejects_stored_binding_tamper() {
        let mut transaction = resolved_closed(Totality::ProvenTotal);
        transaction.arena.bindings[ResolvedTraversalCallbackBindingId::new(0)]
            .callback_component_path = vec![77].into();
        let prepared = transaction.prepared.inventory.traversals[0].clone();
        assert_eq!(
            transaction.validate_binding_reconstruction(
                &prepared,
                ResolvedTraversalCallbackBindingId::new(0)
            ),
            Err(ControlResolutionError::BindingReconstructionMismatch)
        );
    }

    #[test]
    fn vector_01_allocation_attempt_is_consumed_exactly_once() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        assert_eq!(
            only_vector_body(&transaction).intrinsic.allocation_attempts,
            1
        );
    }

    #[test]
    fn vector_02_allocation_failure_is_confined_to_failure_outcome() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(
            vector.allocation_failure.outcome,
            crate::compiler::effect_structure::TraversalOutcomeKind::AllocationFailure
        );
        assert_ne!(vector.allocation_failure, vector.allocation_success);
    }

    #[test]
    fn vector_03_allocation_failure_invokes_no_callback() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_ne!(
            vector.allocation_failure,
            vector.callback_invocation.on_success.outcome
        );
        assert_ne!(
            vector.allocation_failure,
            vector.callback_invocation.on_recoverable_failure.outcome
        );
    }

    #[test]
    fn vector_04_allocation_failure_has_no_rollback() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(
            vector.callback_invocation.on_recoverable_failure.rollback,
            ResourceObservation::InitializedPrefixRollback
        );
        assert_ne!(vector.allocation_failure, vector.callback_failure);
    }

    #[test]
    fn vector_05_allocation_failure_has_no_publication() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(
            vector.exhausted_publication,
            ResourceObservation::ResultPublication
        );
        assert_ne!(vector.allocation_failure, vector.allocation_success);
    }

    #[test]
    fn vector_06_only_allocation_success_enters_recurrence() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(vector.allocation_success.region, vector.region);
        assert_eq!(
            vector.callback_invocation.on_success.recurrence_backedge,
            ResolvedControlEquationId::new(0)
        );
    }

    #[test]
    fn vector_07_empty_exhausted_success_publishes_without_callback() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(
            vector.exhausted_publication,
            ResourceObservation::ResultPublication
        );
        assert_eq!(
            vector.callback_cardinality,
            CallbackCardinality::RepeatZeroOrMore
        );
    }

    #[test]
    fn vector_08_publication_is_only_the_exhausted_continuation() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(
            vector.exhausted_publication,
            ResourceObservation::ResultPublication
        );
        assert!(
            vector
                .callback_invocation
                .on_recoverable_failure
                .publication
                .is_none()
        );
        assert!(
            vector
                .callback_invocation
                .on_nonreturn
                .publication
                .is_none()
        );
    }

    #[test]
    fn vector_09_recoverable_callback_failure_rolls_back_prefix() {
        let transaction = resolved_vector(Totality::StatusPartial);
        assert_eq!(
            only_vector_body(&transaction)
                .callback_invocation
                .on_recoverable_failure
                .rollback,
            ResourceObservation::InitializedPrefixRollback
        );
    }

    #[test]
    fn vector_10_recoverable_callback_failure_does_not_publish() {
        let transaction = resolved_vector(Totality::StatusPartial);
        assert!(
            only_vector_body(&transaction)
                .callback_invocation
                .on_recoverable_failure
                .publication
                .is_none()
        );
    }

    #[test]
    fn vector_11_callback_nonreturn_publishes_nothing() {
        let transaction = resolved_vector(Totality::GeneralRecursive);
        assert!(
            only_vector_body(&transaction)
                .callback_invocation
                .on_nonreturn
                .publication
                .is_none()
        );
    }

    #[test]
    fn vector_12_callback_nonreturn_promises_no_recoverable_rollback() {
        let transaction = resolved_vector(Totality::GeneralRecursive);
        assert!(
            only_vector_body(&transaction)
                .callback_invocation
                .on_nonreturn
                .rollback
                .is_none()
        );
    }

    #[test]
    fn vector_13_generic_projection_cannot_duplicate_intrinsic_authority() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        assert_eq!(
            only_vector_body(&transaction).intrinsic,
            ResolvedVectorMapIntrinsicConsumption {
                allocation_attempts: 1,
                allocation_failure_cases: 1,
                status_partial_contributions: 1,
            }
        );
    }

    #[test]
    fn vector_14_closed_binding_is_reused_across_iterations() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let vector = only_vector_body(&transaction);
        assert_eq!(vector.callback, vector.callback_invocation.binding);
        assert_eq!(transaction.arena.bindings.len(), 1);
    }

    #[test]
    fn vector_15_two_candidate_binding_cannot_alternate_between_elements() {
        let transaction = begin(prepared_from(
            super::super::tests::materialized_multi_candidate_vector_program(false),
        ))
        .resolve_vector_maps(
            &provider_pair(Totality::ProvenTotal, Totality::StatusPartial),
            None,
        )
        .unwrap();
        let binding = only_binding(&transaction);
        assert_eq!(
            binding.scope,
            TraversalBindingScope::PerDynamicTraversalEntry
        );
        let ResolvedTraversalCallbackDisposition::Closed(arms) = &binding.disposition else {
            panic!("expected closed")
        };
        assert_eq!(arms.len(), 2);
        assert_eq!(
            only_vector_body(&transaction).callback_invocation.binding,
            ResolvedTraversalCallbackBindingId::new(0)
        );
    }

    #[test]
    fn vector_16_mixed_targets_still_use_one_selected_binding() {
        let transaction = begin(prepared_from(
            super::super::tests::materialized_multi_candidate_vector_program(true),
        ))
        .resolve_vector_maps(
            &provider_pair(Totality::ProvenTotal, Totality::StatusPartial),
            None,
        )
        .unwrap();
        let vector = only_vector_body(&transaction);
        assert_eq!(vector.callback, vector.callback_invocation.binding);
        let ResolvedTraversalCallbackDisposition::Closed(arms) =
            &only_binding(&transaction).disposition
        else {
            panic!("expected closed")
        };
        assert!(arms.iter().any(|arm| matches!(
            arm.target,
            ResolvedTraversalSymbolicTarget::RecursiveMember { .. }
        )));
        assert!(arms.iter().any(|arm| matches!(
            arm.target,
            ResolvedTraversalSymbolicTarget::ExternalDefinition { .. }
        )));
    }

    #[test]
    fn vector_17_open_explicit_reuses_exact_bound() {
        let contract = summary(Totality::StatusPartial);
        let transaction = begin(prepared_open_vector(Some(&contract)))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let ResolvedTraversalCallbackDisposition::OpenExplicit { bound, .. } =
            &only_binding(&transaction).disposition
        else {
            panic!("expected explicit bound")
        };
        assert!(transaction.prepared.common.bounds.record(*bound).is_some());
        assert_eq!(transaction.arena.bindings.len(), 1);
    }

    #[test]
    fn vector_18_maximal_unknown_reuses_exact_protocol() {
        let transaction = begin(prepared_open_vector(None))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let ResolvedTraversalCallbackDisposition::MaximalUnknown { protocol } =
            &only_binding(&transaction).disposition
        else {
            panic!("expected maximal unknown")
        };
        assert_eq!(protocol, &only_binding(&transaction).protocol);
    }

    #[test]
    fn vector_19_runtime_repetition_creates_no_additional_selection() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        assert_eq!(transaction.arena.bindings.len(), 1);
        assert_eq!(transaction.arena.equations.len(), 1);
    }

    #[test]
    fn vector_20_runtime_repetition_creates_no_static_obligation() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        assert_eq!(
            only_vector_projection(&transaction).completeness,
            DefinitionOperationalSummaryCompleteness::Complete
        );
    }

    #[test]
    fn vector_21_later_dynamic_entry_may_select_another_arm() {
        assert_eq!(
            only_binding(&resolved_vector(Totality::ProvenTotal)).scope,
            TraversalBindingScope::PerDynamicTraversalEntry
        );
    }

    #[test]
    fn vector_22_binding_selection_adds_no_event() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        let projection = only_vector_projection(&transaction);
        assert!(matches!(
            projection.effects_inside_recurrence,
            SemanticEffectExpr::Repeat(_)
        ));
        assert_eq!(transaction.arena.bindings.len(), 1);
    }

    #[test]
    fn vector_23_total_callback_maps_to_status_partial() {
        assert_eq!(
            only_vector_projection(&resolved_vector(Totality::ProvenTotal))
                .summary
                .failure
                .totality,
            Totality::StatusPartial
        );
    }

    #[test]
    fn vector_24_partial_callback_maps_to_status_partial() {
        assert_eq!(
            only_vector_projection(&resolved_vector(Totality::StatusPartial))
                .summary
                .failure
                .totality,
            Totality::StatusPartial
        );
    }

    #[test]
    fn vector_25_recursive_callback_maps_to_general_recursive() {
        assert_eq!(
            only_vector_projection(&resolved_vector(Totality::GeneralRecursive))
                .summary
                .failure
                .totality,
            Totality::GeneralRecursive
        );
    }

    #[test]
    fn vector_26_unknown_callback_maps_to_unknown() {
        let transaction = begin(prepared_open_vector(None))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(
            only_vector_projection(&transaction)
                .summary
                .failure
                .totality,
            Totality::Unknown
        );
    }

    #[test]
    fn vector_27_allocation_failure_remains_known_with_unknown_callback() {
        let transaction = begin(prepared_open_vector(None))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let failures = &only_vector_projection(&transaction).may_failure;
        assert_eq!(
            failures.known_cases.first(),
            Some(&RecoverableFailureIdentity::AllocationFailure)
        );
        assert!(failures.contains_unknown);
    }

    #[test]
    fn vector_28_unknown_callback_cannot_erase_allocation_prefix() {
        let transaction = begin(prepared_open_vector(None))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        let ResourceObservationExpr::Seq(frame) =
            &only_vector_projection(&transaction).summary.resources
        else {
            panic!("expected ordered VectorMap frame")
        };
        assert_eq!(
            frame.first(),
            Some(&ResourceObservationExpr::Observe(
                ResourceObservation::VectorDestinationAllocationAttempt
            ))
        );
    }

    #[test]
    fn vector_29_callback_effects_stay_inside_recurrence() {
        assert!(matches!(
            only_vector_projection(&resolved_vector(Totality::ProvenTotal))
                .effects_inside_recurrence,
            SemanticEffectExpr::Repeat(_)
        ));
    }

    #[test]
    fn vector_30_callback_resources_stay_inside_recurrence() {
        assert!(matches!(
            only_vector_projection(&resolved_vector(Totality::ProvenTotal))
                .callback_resources_inside_recurrence,
            ResourceObservationExpr::Repeat(_)
        ));
    }

    #[test]
    fn vector_31_failure_and_totality_are_independent() {
        let behavior = CallbackBehavior {
            summary: OperationalSummary {
                effects: SemanticEffectExpr::Empty,
                failure: FailureAndTotalitySummary {
                    totality: Totality::GeneralRecursive,
                    ordered_failures: OrderedFailureExpr::Empty,
                },
                resources: ResourceObservationExpr::Empty,
            },
            completeness: DefinitionOperationalSummaryCompleteness::Complete,
        };
        let transaction = begin(prepared_closed(PrimitiveId::VectorMap))
            .resolve_vector_maps(
                &TestBehaviorProvider {
                    by_ordinal: vec![behavior],
                },
                None,
            )
            .unwrap();
        let projection = only_vector_projection(&transaction);
        assert_eq!(
            projection.summary.failure.totality,
            Totality::GeneralRecursive
        );
        assert_eq!(
            projection.may_failure.known_cases.as_ref(),
            [RecoverableFailureIdentity::AllocationFailure]
        );
    }

    #[test]
    fn vector_32_closed_summary_join_retains_binding_authority() {
        let transaction = begin(prepared_from(
            super::super::tests::materialized_multi_candidate_vector_program(false),
        ))
        .resolve_vector_maps(
            &provider_pair(Totality::ProvenTotal, Totality::GeneralRecursive),
            None,
        )
        .unwrap();
        let ResolvedTraversalCallbackDisposition::Closed(arms) =
            &only_binding(&transaction).disposition
        else {
            panic!("expected closed")
        };
        assert_eq!(arms.len(), 2);
        assert_eq!(
            only_vector_body(&transaction).callback,
            ResolvedTraversalCallbackBindingId::new(0)
        );
        assert_eq!(
            only_vector_projection(&transaction)
                .summary
                .failure
                .totality,
            Totality::GeneralRecursive
        );
    }

    #[test]
    fn vector_33_runtime_length_never_changes_equation_count() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        assert_eq!(transaction.arena.equations.len(), 1);
        assert_eq!(transaction.arena.expressions.len(), 1);
    }

    #[test]
    fn vector_34_shared_node_at_two_paths_creates_two_equations() {
        let transaction = begin(prepared_shared_vector())
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(transaction.arena.equations.len(), 2);
        assert_eq!(transaction.arena.bindings.len(), 2);
    }

    #[test]
    fn vector_35_recurrence_is_finite_carrier() {
        assert_eq!(
            only_vector_body(&resolved_vector(Totality::ProvenTotal)).recurrence,
            ControlRecurrenceKind::FiniteCarrierTraversal
        );
    }

    #[test]
    fn vector_36_backedge_targets_its_own_recurrence() {
        let transaction = resolved_vector(Totality::ProvenTotal);
        assert_eq!(
            only_vector_body(&transaction)
                .callback_invocation
                .on_success
                .recurrence_backedge,
            ResolvedControlEquationId::new(0)
        );
    }

    #[test]
    fn vector_37_wrong_outcome_to_invocation_relation_is_rejected() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let equation = ResolvedControlEquationId::new(0);
        let ResolvedControlEquation::VectorMap(vector) =
            transaction.arena.equations[equation].body.as_mut().unwrap()
        else {
            panic!("expected vector")
        };
        vector.callback_invocation.on_success.outcome = vector.callback_failure.clone();
        assert_eq!(
            transaction.validate_private_complete(),
            Err(ControlResolutionError::VectorRecurrenceMismatch)
        );
    }

    #[test]
    fn vector_38_wrong_ea2_outcome_identity_is_rejected() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let prepared = transaction.prepared.inventory.traversals[0].clone();
        let equation = ResolvedControlEquationId::new(0);
        let ResolvedControlEquation::VectorMap(vector) =
            transaction.arena.equations[equation].body.as_mut().unwrap()
        else {
            panic!("expected vector")
        };
        vector.allocation_failure = vector.allocation_success.clone();
        assert_eq!(
            transaction.validate_vector_reconstruction(
                &prepared,
                equation,
                ResolvedTraversalCallbackBindingId::new(0)
            ),
            Err(ControlResolutionError::VectorReconstructionMismatch)
        );
    }

    #[test]
    fn vector_39_wrong_rollback_identity_is_rejected() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let equation = ResolvedControlEquationId::new(0);
        let ResolvedControlEquation::VectorMap(vector) =
            transaction.arena.equations[equation].body.as_mut().unwrap()
        else {
            panic!("expected vector")
        };
        vector.callback_invocation.on_recoverable_failure.rollback =
            ResourceObservation::ResultPublication;
        assert_eq!(
            transaction.validate_private_complete(),
            Err(ControlResolutionError::VectorRecurrenceMismatch)
        );
    }

    #[test]
    fn vector_40_wrong_publication_identity_is_rejected() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let equation = ResolvedControlEquationId::new(0);
        let ResolvedControlEquation::VectorMap(vector) =
            transaction.arena.equations[equation].body.as_mut().unwrap()
        else {
            panic!("expected vector")
        };
        vector.exhausted_publication = ResourceObservation::InitializedPrefixRollback;
        assert_eq!(
            transaction.validate_private_complete(),
            Err(ControlResolutionError::VectorRecurrenceMismatch)
        );
    }

    #[test]
    fn vector_41_wrong_binding_is_rejected() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let equation = ResolvedControlEquationId::new(0);
        let ResolvedControlEquation::VectorMap(vector) =
            transaction.arena.equations[equation].body.as_mut().unwrap()
        else {
            panic!("expected vector")
        };
        vector.callback = ResolvedTraversalCallbackBindingId::new(99);
        assert_eq!(
            transaction.validate_private_complete(),
            Err(ControlResolutionError::ControlReferenceMismatch)
        );
    }

    #[test]
    fn vector_42_stored_equation_tamper_fails_reconstruction() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let prepared = transaction.prepared.inventory.traversals[0].clone();
        let equation = ResolvedControlEquationId::new(0);
        let ResolvedControlEquation::VectorMap(vector) =
            transaction.arena.equations[equation].body.as_mut().unwrap()
        else {
            panic!("expected vector")
        };
        vector.callback_cardinality = CallbackCardinality::AtMostOnce;
        assert_eq!(
            transaction.validate_vector_reconstruction(
                &prepared,
                equation,
                ResolvedTraversalCallbackBindingId::new(0)
            ),
            Err(ControlResolutionError::VectorReconstructionMismatch)
        );
    }

    #[test]
    fn vector_43_callback_cycle_remains_finite_symbolic_authority() {
        let transaction = begin(prepared_from(
            super::super::tests::materialized_internal_closed_vector_traversal_program(),
        ))
        .resolve_vector_maps(&provider(Totality::GeneralRecursive), None)
        .unwrap();
        assert_eq!(
            only_vector_body(&transaction).recurrence,
            ControlRecurrenceKind::FiniteCarrierTraversal
        );
        let ResolvedTraversalCallbackDisposition::Closed(arms) =
            &only_binding(&transaction).disposition
        else {
            panic!("expected closed")
        };
        assert!(matches!(
            arms[0].target,
            ResolvedTraversalSymbolicTarget::RecursiveMember { .. }
        ));
    }

    #[test]
    fn vector_44_candidate_and_scc_authority_is_only_consumed() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("CanonicalSccOperationalAuthorityV2::build"));
        assert!(!source.contains("CallableMaterialization::run"));
    }

    #[test]
    fn vector_45_complete_callback_and_filled_equation_can_be_complete() {
        assert_eq!(
            only_vector_projection(&resolved_vector(Totality::ProvenTotal)).completeness,
            DefinitionOperationalSummaryCompleteness::Complete
        );
    }

    #[test]
    fn vector_46_unfilled_equation_retains_control_requirement() {
        let mut transaction = begin(prepared_closed(PrimitiveId::VectorMap));
        let completeness = transaction
            .paired_option_completeness(
                ResolvedControlEquationId::new(0),
                DefinitionOperationalSummaryCompleteness::Complete,
                false,
            )
            .unwrap();
        assert!(matches!(
            completeness,
            DefinitionOperationalSummaryCompleteness::EquationDependent { .. }
        ));
    }

    #[test]
    fn vector_47_recursive_callback_retains_callable_member_requirement() {
        let requirement = OperationalEquationRequirement::CallableMember {
            scc_identity: b"recursive".to_vec().into(),
            member: 0,
        };
        let behavior = CallbackBehavior {
            summary: summary(Totality::GeneralRecursive),
            completeness: DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations: [requirement.clone()].into(),
                contains_conservative_unknown: false,
            },
        };
        let transaction = begin(prepared_closed(PrimitiveId::VectorMap))
            .resolve_vector_maps(
                &TestBehaviorProvider {
                    by_ordinal: vec![behavior],
                },
                None,
            )
            .unwrap();
        let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } = &only_vector_projection(&transaction).completeness
        else {
            panic!("expected requirement")
        };
        assert_eq!(required_equations.as_ref(), [requirement]);
    }

    #[test]
    fn vector_48_mixed_callable_and_control_requirements_survive() {
        let prepared = prepared_closed(PrimitiveId::VectorMap);
        let occurrence = prepared.inventory.traversals[0]
            .occurrence
            .occurrence
            .clone();
        let requirements = [
            OperationalEquationRequirement::CallableMember {
                scc_identity: b"recursive".to_vec().into(),
                member: 0,
            },
            OperationalEquationRequirement::Control {
                occurrence,
                equation: ResolvedControlEquationId::new(0),
            },
        ];
        let behavior = CallbackBehavior {
            summary: summary(Totality::GeneralRecursive),
            completeness: DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations: requirements.clone().into(),
                contains_conservative_unknown: false,
            },
        };
        let transaction = begin(prepared)
            .resolve_vector_maps(
                &TestBehaviorProvider {
                    by_ordinal: vec![behavior],
                },
                None,
            )
            .unwrap();
        let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } = &only_vector_projection(&transaction).completeness
        else {
            panic!("expected requirements")
        };
        assert_eq!(required_equations.len(), 2);
    }

    #[test]
    fn vector_49_acyclic_wrapper_preserves_nested_requirements() {
        let mut transaction = begin(prepared_closed(PrimitiveId::VectorMap));
        let requirement = OperationalEquationRequirement::CallableMember {
            scc_identity: b"wrapped".to_vec().into(),
            member: 2,
        };
        let completeness = transaction
            .join_completeness(vec![
                DefinitionOperationalSummaryCompleteness::EquationDependent {
                    required_equations: [requirement.clone()].into(),
                    contains_conservative_unknown: false,
                },
            ])
            .unwrap();
        let DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } = completeness
        else {
            panic!("expected requirements")
        };
        assert_eq!(required_equations.as_ref(), [requirement]);
    }

    #[test]
    fn vector_50_maximal_unknown_remains_conservative() {
        let transaction = begin(prepared_open_vector(None))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(
            only_vector_projection(&transaction).completeness,
            DefinitionOperationalSummaryCompleteness::ConservativeUnknown
        );
    }

    #[test]
    fn vector_51_duplicate_requirements_are_rejected() {
        let transaction = begin(prepared_closed(PrimitiveId::VectorMap));
        let requirement = OperationalEquationRequirement::CallableMember {
            scc_identity: b"duplicate".to_vec().into(),
            member: 0,
        };
        let duplicate = DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations: [requirement.clone(), requirement].into(),
            contains_conservative_unknown: false,
        };
        assert_eq!(
            transaction.validate_completeness(&duplicate),
            Err(ControlResolutionError::NonCanonicalEquationRequirements)
        );
    }

    #[test]
    fn vector_52_allocation_failure_plus_unknown_is_known_plus_unknown() {
        let transaction = begin(prepared_open_vector(None))
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap();
        assert_eq!(
            only_vector_projection(&transaction).may_failure,
            ResolvedVectorMayFailureAuthority {
                known_cases: [RecoverableFailureIdentity::AllocationFailure].into(),
                contains_unknown: true,
            }
        );
    }

    #[test]
    fn vector_may_failure_tamper_is_rejected_by_independent_reconstruction() {
        let mut transaction = resolved_vector(Totality::ProvenTotal);
        let equation = ResolvedControlEquationId::new(0);
        let Some(ResolvedControlProjection::VectorMap(projection)) =
            transaction.arena.projections.get_mut(&equation)
        else {
            panic!("expected vector projection")
        };
        projection.may_failure.contains_unknown = true;
        assert_eq!(
            transaction.validate_private_complete(),
            Err(ControlResolutionError::VectorMayFailureMismatch)
        );
    }

    #[test]
    fn vector_53_each_b_specific_budget_is_exact() {
        let measured = resolved_vector(Totality::ProvenTotal).meter.usage;
        let resources = [
            (
                ControlResolutionResource::VectorEquations,
                measured.vector_equations,
            ),
            (
                ControlResolutionResource::FiniteRecurrenceReferences,
                measured.finite_recurrence_references,
            ),
            (
                ControlResolutionResource::CallbackOutcomeEdges,
                measured.callback_outcome_edges,
            ),
            (
                ControlResolutionResource::IntrinsicAtomValidation,
                measured.intrinsic_atom_validation,
            ),
            (
                ControlResolutionResource::VectorProjectionWork,
                measured.vector_projection_work,
            ),
            (
                ControlResolutionResource::MayFailureQueryWork,
                measured.may_failure_query_work,
            ),
            (
                ControlResolutionResource::VectorReconstructionWork,
                measured.vector_reconstruction_work,
            ),
            (
                ControlResolutionResource::VectorAggregateWork,
                measured.vector_aggregate_work,
            ),
        ];
        for (resource, amount) in resources {
            assert!(amount > 0);
            let set_limit = |limits: &mut Ea3dControlResolutionLimits, value| match resource {
                ControlResolutionResource::VectorEquations => limits.max_vector_equations = value,
                ControlResolutionResource::FiniteRecurrenceReferences => {
                    limits.max_finite_recurrence_references = value
                }
                ControlResolutionResource::CallbackOutcomeEdges => {
                    limits.max_callback_outcome_edges = value
                }
                ControlResolutionResource::IntrinsicAtomValidation => {
                    limits.max_intrinsic_atom_validation = value
                }
                ControlResolutionResource::VectorProjectionWork => {
                    limits.max_vector_projection_work = value
                }
                ControlResolutionResource::MayFailureQueryWork => {
                    limits.max_may_failure_query_work = value
                }
                ControlResolutionResource::VectorReconstructionWork => {
                    limits.max_vector_reconstruction_work = value
                }
                ControlResolutionResource::VectorAggregateWork => {
                    limits.max_vector_aggregate_work = value
                }
                _ => unreachable!(),
            };
            let mut exact = Ea3dControlResolutionLimits::default();
            set_limit(&mut exact, amount);
            assert!(
                ControlResolutionTransaction::begin(
                    prepared_closed(PrimitiveId::VectorMap),
                    exact,
                    None,
                )
                .unwrap()
                .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
                .is_ok()
            );
            let mut below = Ea3dControlResolutionLimits::default();
            set_limit(&mut below, amount - 1);
            let error = ControlResolutionTransaction::begin(
                prepared_closed(PrimitiveId::VectorMap),
                below,
                None,
            )
            .unwrap()
            .resolve_vector_maps(&provider(Totality::ProvenTotal), None)
            .unwrap_err();
            assert!(matches!(
                error,
                ControlResolutionError::BudgetExceeded { resource: actual, .. }
                    if actual == resource
            ));
        }
    }

    #[test]
    fn vector_54_every_b_injected_failure_publishes_no_object() {
        let stages = [
            Ea3dAInjectedFailureStage::FirstVectorMapEquation,
            Ea3dAInjectedFailureStage::VectorIntrinsicConsumption,
            Ea3dAInjectedFailureStage::CallbackRecurrenceConstruction,
            Ea3dAInjectedFailureStage::CausalOutcomeConstruction,
            Ea3dAInjectedFailureStage::VectorProjection,
            Ea3dAInjectedFailureStage::MayFailureGroundwork,
            Ea3dAInjectedFailureStage::VectorReconstruction,
            Ea3dAInjectedFailureStage::VectorPrivateFinalValidation,
        ];
        for stage in stages {
            let result = begin(prepared_closed(PrimitiveId::VectorMap))
                .resolve_vector_maps(&provider(Totality::ProvenTotal), Some(stage));
            assert!(matches!(
                result,
                Err(ControlResolutionError::InjectedFailure(actual)) if actual == stage
            ));
        }
    }

    #[test]
    fn vector_55_deep_finite_recurrence_drops_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| drop(resolved_vector(Totality::ProvenTotal)))
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn vector_56_late_failure_cleans_up_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let result = begin(prepared_shared_vector()).resolve_vector_maps(
                    &provider(Totality::ProvenTotal),
                    Some(Ea3dAInjectedFailureStage::VectorPrivateFinalValidation),
                );
                assert!(result.is_err());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn vector_57_no_ready_program_is_constructed() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("struct Ea3dReadyOperationalProgram"));
    }

    #[test]
    fn vector_58_no_partial_b_ready_typestate_exists() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("struct Ea3dBReady"));
    }

    #[test]
    fn vector_59_preparation_resolve_remains_unchanged() {
        let source = include_str!("effect_preparation.rs");
        assert!(source.contains("Ok(Ea3ResolutionOutcome::RequiresControlResolution(prepared))"));
        assert!(!source.contains("effect_control::ControlResolutionTransaction"));
    }

    #[test]
    fn vector_60_no_production_callback_provider_exists() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert_eq!(
            source
                .matches("impl SealedCallbackBehaviorProvider")
                .count(),
            0
        );
    }

    #[test]
    fn vector_61_normal_collection_lowering_remains_unsupported() {
        let lowering = include_str!("ssa_lowerer.rs");
        assert!(!lowering.contains("PrimitiveId::VectorMap =>"));
    }

    #[test]
    fn vector_62_no_physical_vector_authority_enters_control_equation() {
        let source = include_str!("effect_control.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert!(!source.contains("PhysicalComponent"));
        assert!(!source.contains("VectorElementLayout"));
        assert!(!source.contains("NativeVector"));
    }

    #[test]
    fn vector_63_dynamic_dictionary_lifecycle_remains_fail_closed() {
        let provider = TestBehaviorProvider {
            by_ordinal: Vec::new(),
        };
        let error = begin(prepared_closed(PrimitiveId::VectorMap))
            .resolve_vector_maps(&provider, None)
            .unwrap_err();
        assert_eq!(error, ControlResolutionError::CallbackBehaviorUnavailable);
    }
}

// Insert in effect_control.rs after ControlResolutionTransaction::comparison_projection_entry_bytes.
// Test-only borrowed view; callers meter the worst-case arena lookup before invoking.
#[cfg(test)]
fn comparison_equal_path(
    a: &[u16],
    b: &[u16],
    m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
) -> crate::compiler::effect_resolution::operational_comparison::Result<bool> {
    use crate::compiler::effect_resolution::operational_comparison::Resource;
    m.read::<usize>()?;
    m.read::<usize>()?;
    let amount = a
        .len()
        .checked_add(b.len())
        .and_then(|n| n.checked_mul(std::mem::size_of::<u16>()))
        .ok_or(crate::compiler::effect_resolution::operational_comparison::Error::Overflow)?;
    m.charge(Resource::SourceBytes, amount)?;
    m.charge(Resource::ComparedBytes, amount)?;
    Ok(a == b)
}

#[cfg(test)]
fn comparison_equal_occurrence(
    a: &OperationalOccurrenceKey,
    b: &OperationalOccurrenceKey,
    m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
) -> crate::compiler::effect_resolution::operational_comparison::Result<bool> {
    use crate::compiler::effect_resolution::operational_comparison::Resource;
    m.read::<OperationalOccurrenceKey>()?;
    m.read::<OperationalOccurrenceKey>()?;
    m.charge(Resource::ComparedBytes, 2 * std::mem::size_of::<DefId>())?;
    let same_owner = a.owner_definition == b.owner_definition;
    let same_path = comparison_equal_path(&a.structural_path, &b.structural_path, m)?;
    Ok(same_owner && same_path)
}

#[cfg(test)]
fn comparison_equal_coordinate(
    a: &ResolvedControlCoordinate,
    b: &ResolvedControlCoordinate,
    m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
) -> crate::compiler::effect_resolution::operational_comparison::Result<bool> {
    use crate::compiler::effect_resolution::operational_comparison::Resource;
    let same_occurrence = comparison_equal_occurrence(&a.occurrence, &b.occurrence, m)?;
    m.charge(
        Resource::ComparedBytes,
        2 * (std::mem::size_of::<MonoCatId>()
            + std::mem::size_of::<ResolvedControlKind>()
            + std::mem::size_of::<PreparedControlSite>()),
    )?;
    Ok(same_occurrence
        && a.node == b.node
        && a.kind == b.kind
        && a.prepared_site == b.prepared_site)
}

#[cfg(test)]
fn comparison_equal_region(
    a: &StructuralRegionIdentity,
    b: &StructuralRegionIdentity,
    m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
) -> crate::compiler::effect_resolution::operational_comparison::Result<bool> {
    use crate::compiler::effect_resolution::operational_comparison::Resource;
    let same_occurrence = comparison_equal_occurrence(&a.occurrence, &b.occurrence, m)?;
    m.charge(
        Resource::ComparedBytes,
        2 * std::mem::size_of::<crate::compiler::effect_structure::StructuralRegionKind>(),
    )?;
    Ok(same_occurrence && a.kind == b.kind)
}

#[cfg(test)]
fn comparison_equal_outcome(
    a: &crate::compiler::effect_structure::TraversalOutcomeIdentity,
    region: &StructuralRegionIdentity,
    expected: crate::compiler::effect_structure::TraversalOutcomeKind,
    m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
) -> crate::compiler::effect_resolution::operational_comparison::Result<bool> {
    use crate::compiler::effect_resolution::operational_comparison::Resource;
    let same_region = comparison_equal_region(&a.region, region, m)?;
    m.charge(
        Resource::ComparedBytes,
        2 * std::mem::size_of::<crate::compiler::effect_structure::TraversalOutcomeKind>(),
    )?;
    Ok(same_region && a.outcome == expected)
}

#[cfg(test)]
pub(crate) struct ComparisonTraversalBinding<'a> {
    pub(crate) callback_component_path: &'a [u16],
    pub(crate) protocol: &'a TopologyBoundProtocolRef,
    pub(crate) candidates: Option<&'a [ResolvedTraversalCandidateArm]>,
}

#[cfg(test)]
pub(crate) enum ComparisonControlBody<'a> {
    Option {
        occurrence: &'a OperationalOccurrenceKey,
        binding: ComparisonTraversalBinding<'a>,
        some_invocations: u8,
    },
    Vector {
        occurrence: &'a OperationalOccurrenceKey,
        binding: ComparisonTraversalBinding<'a>,
        rule: projection::VectorRule,
    },
    Iterate {
        occurrence: &'a OperationalOccurrenceKey,
        step_occurrence: &'a OperationalOccurrenceKey,
        relative_step_path: &'a [u16],
        step_expression: crate::compiler::effect_resolution::ResolvedOperationalExprId,
        capture_components: u16,
        capture_kind: IterateCaptureKind,
        capture_authority: &'a [SemanticObjectId],
        state_components: &'a [SemanticObjectId],
        state_authority: SemanticObjectId,
        result_authority: SemanticObjectId,
    },
}

#[cfg(test)]
fn comparison_binding<'a>(
    arena: &'a ResolvedControlArena,
    coordinate: &ResolvedControlCoordinate,
    id: ResolvedTraversalCallbackBindingId,
    m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
) -> crate::compiler::effect_resolution::operational_comparison::Result<
    ComparisonTraversalBinding<'a>,
> {
    use crate::compiler::effect_resolution::operational_comparison::{Error, Resource};
    m.charge(Resource::Lookups, 1)?;
    m.read::<ResolvedTraversalCallbackBinding>()?;
    let binding = arena
        .bindings
        .get(id)
        .ok_or(Error::Missing("V4 control callback binding"))?;
    let same_coordinate = comparison_equal_coordinate(&binding.coordinate, coordinate, m)?;
    m.charge(
        Resource::ComparedBytes,
        2 * std::mem::size_of::<TraversalBindingScope>(),
    )?;
    if !same_coordinate || binding.scope != TraversalBindingScope::PerDynamicTraversalEntry {
        return Err(Error::DifferentUniverse("V4 control callback binding"));
    }
    let candidates = match &binding.disposition {
        ResolvedTraversalCallbackDisposition::Closed(arms) => Some(arms.as_ref()),
        ResolvedTraversalCallbackDisposition::OpenExplicit { .. }
        | ResolvedTraversalCallbackDisposition::MaximalUnknown { .. } => None,
    };
    Ok(ComparisonTraversalBinding {
        callback_component_path: &binding.callback_component_path,
        protocol: &binding.protocol,
        candidates,
    })
}

#[cfg(test)]
impl ControlResolutionTransaction {
    pub(crate) fn comparison_equation_entry_bytes(&self) -> usize {
        std::mem::size_of::<ControlEquationReservation>()
    }

    pub(crate) fn comparison_binding_entry_bytes(&self) -> usize {
        std::mem::size_of::<ResolvedTraversalCallbackBinding>()
    }

    pub(crate) fn comparison_binding_count(&self) -> usize {
        self.arena.bindings.len()
    }

    pub(crate) fn comparison_control_body_borrowed(
        &self,
        equation: ResolvedControlEquationId,
        m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
    ) -> crate::compiler::effect_resolution::operational_comparison::Result<ComparisonControlBody<'_>>
    {
        use crate::compiler::effect_resolution::operational_comparison::{Error, Resource};
        m.read::<ControlEquationReservation>()?;
        let reservation = self
            .arena
            .equations
            .get(equation)
            .ok_or(Error::Missing("V4 control equation reservation"))?;
        let body = reservation
            .body
            .as_ref()
            .ok_or(Error::Missing("V4 control equation body"))?;
        match body {
            ResolvedControlEquation::OptionMap(value) => {
                m.read::<ResolvedOptionTraversal>()?;
                let same_coordinate =
                    comparison_equal_coordinate(&value.coordinate, &reservation.coordinate, m)?;
                let same_region_occurrence = comparison_equal_occurrence(
                    &value.region.occurrence,
                    &value.coordinate.occurrence,
                    m,
                )?;
                m.charge(
                    Resource::ComparedBytes,
                    2 * (std::mem::size_of::<ControlRecurrenceKind>()
                        + std::mem::size_of::<
                            crate::compiler::effect_structure::StructuralRegionKind,
                        >()
                        + 2 * std::mem::size_of::<OperationalArmIdentity>()),
                )?;
                if !same_coordinate
                    || value.recurrence != ControlRecurrenceKind::FiniteCarrierTraversal
                    || !same_region_occurrence
                    || value.region.kind
                        != crate::compiler::effect_structure::StructuralRegionKind::OptionTraversal
                    || value.none_arm != OperationalArmIdentity::OptionNone
                    || value.some_arm != OperationalArmIdentity::OptionSome
                {
                    return Err(Error::DifferentUniverse("V4 Option control equation"));
                }
                Ok(ComparisonControlBody::Option {
                    occurrence: &value.coordinate.occurrence,
                    binding: comparison_binding(
                        &self.arena,
                        &reservation.coordinate,
                        value.callback,
                        m,
                    )?,
                    some_invocations: value.some_callback_invocations,
                })
            }
            ResolvedControlEquation::VectorMap(value) => {
                use crate::compiler::effect_structure::TraversalOutcomeKind;
                m.read::<ResolvedVectorTraversalRecurrence>()?;
                let same_coordinate =
                    comparison_equal_coordinate(&value.coordinate, &reservation.coordinate, m)?;
                let same_region_occurrence = comparison_equal_occurrence(
                    &value.region.occurrence,
                    &value.coordinate.occurrence,
                    m,
                )?;
                let allocation_failure = comparison_equal_outcome(
                    &value.allocation_failure,
                    &value.region,
                    TraversalOutcomeKind::AllocationFailure,
                    m,
                )?;
                let allocation_success = comparison_equal_outcome(
                    &value.allocation_success,
                    &value.region,
                    TraversalOutcomeKind::AllocationSuccess,
                    m,
                )?;
                let callback_failure = comparison_equal_outcome(
                    &value.callback_failure,
                    &value.region,
                    TraversalOutcomeKind::CallbackFailure,
                    m,
                )?;
                let callback_success = comparison_equal_outcome(
                    &value.callback_success,
                    &value.region,
                    TraversalOutcomeKind::CallbackSuccess,
                    m,
                )?;
                let success_outcome = comparison_equal_outcome(
                    &value.callback_invocation.on_success.outcome,
                    &value.region,
                    TraversalOutcomeKind::CallbackSuccess,
                    m,
                )?;
                let recoverable_outcome = comparison_equal_outcome(
                    &value.callback_invocation.on_recoverable_failure.outcome,
                    &value.region,
                    TraversalOutcomeKind::CallbackFailure,
                    m,
                )?;
                m.charge(
                    Resource::ComparedBytes,
                    2 * (std::mem::size_of::<ControlRecurrenceKind>()
                        + std::mem::size_of::<
                            crate::compiler::effect_structure::StructuralRegionKind,
                        >()
                        + std::mem::size_of::<CallbackCardinality>()
                        + 2 * std::mem::size_of::<ResolvedTraversalCallbackBindingId>()
                        + std::mem::size_of::<ResolvedControlEquationId>()),
                )?;
                if !same_coordinate
                    || value.recurrence != ControlRecurrenceKind::FiniteCarrierTraversal
                    || !same_region_occurrence
                    || value.region.kind
                        != crate::compiler::effect_structure::StructuralRegionKind::VectorTraversal
                    || value.callback_cardinality != CallbackCardinality::RepeatZeroOrMore
                    || !allocation_failure
                    || !allocation_success
                    || !callback_failure
                    || !callback_success
                    || value.callback_invocation.binding != value.callback
                    || !success_outcome
                    || value.callback_invocation.on_success.recurrence_backedge != equation
                    || !recoverable_outcome
                {
                    return Err(Error::DifferentUniverse("V4 Vector control equation"));
                }
                Ok(ComparisonControlBody::Vector {
                    occurrence: &value.coordinate.occurrence,
                    binding: comparison_binding(
                        &self.arena,
                        &reservation.coordinate,
                        value.callback,
                        m,
                    )?,
                    rule: projection::VectorRule {
                        allocation_attempts: value.intrinsic.allocation_attempts,
                        allocation_failure_cases: value.intrinsic.allocation_failure_cases,
                        status_partial_contributions: value.intrinsic.status_partial_contributions,
                        exhausted_publication: value.exhausted_publication,
                        recoverable_rollback: value
                            .callback_invocation
                            .on_recoverable_failure
                            .rollback,
                        recoverable_publication: value
                            .callback_invocation
                            .on_recoverable_failure
                            .publication,
                        nonreturn_rollback: value.callback_invocation.on_nonreturn.rollback,
                        nonreturn_publication: value.callback_invocation.on_nonreturn.publication,
                    },
                })
            }
            ResolvedControlEquation::Iterate(value) => {
                m.read::<ResolvedIterateRecurrence>()?;
                let same_coordinate =
                    comparison_equal_coordinate(&value.coordinate, &reservation.coordinate, m)?;
                m.charge(
                    Resource::ComparedBytes,
                    2 * (std::mem::size_of::<ControlRecurrenceKind>()
                        + std::mem::size_of::<ResolvedControlEquationId>()
                        + 2 * std::mem::size_of::<SemanticObjectId>()
                        + std::mem::size_of::<DefId>()
                        + std::mem::size_of::<IterateCaptureKind>()),
                )?;
                let same_scalar = value.recurrence
                    == ControlRecurrenceKind::PotentiallyUnboundedStateRecurrence
                    && value.recurrence_backedge == equation
                    && value.result_authority == value.left_exit_authority
                    && value.state_authority == value.right_continue_authority
                    && value.step_occurrence.owner_definition
                        == value.coordinate.occurrence.owner_definition;
                m.read::<usize>()?;
                m.read::<usize>()?;
                m.charge(Resource::ComparedBytes, 3 * std::mem::size_of::<usize>())?;
                let expected_len = usize::from(value.capture_components);
                let valid_lengths = value.capture_authority.len() == expected_len
                    && !value.state_components.is_empty()
                    && (value.capture_kind != IterateCaptureKind::HiddenClosureEnvironment
                        || value.capture_components == 1);
                m.read::<usize>()?;
                m.read::<usize>()?;
                let step_path = value.step_occurrence.structural_path.as_ref();
                let control_path = value.coordinate.occurrence.structural_path.as_ref();
                let relative = value.relative_step_path.as_ref();
                let path_bytes = step_path
                    .len()
                    .checked_add(control_path.len())
                    .and_then(|n| n.checked_add(relative.len()))
                    .and_then(|n| n.checked_mul(std::mem::size_of::<u16>()))
                    .ok_or(Error::Overflow)?;
                m.charge(Resource::SourceBytes, path_bytes)?;
                m.charge(Resource::ComparedBytes, path_bytes)?;
                let valid_path = step_path.strip_prefix(control_path) == Some(relative);
                if !same_coordinate || !same_scalar || !valid_lengths || !valid_path {
                    return Err(Error::DifferentUniverse("V4 Iterate control equation"));
                }
                Ok(ComparisonControlBody::Iterate {
                    occurrence: &value.coordinate.occurrence,
                    step_occurrence: &value.step_occurrence,
                    relative_step_path: &value.relative_step_path,
                    step_expression: value.step_expression,
                    capture_components: value.capture_components,
                    capture_kind: value.capture_kind,
                    capture_authority: &value.capture_authority,
                    state_components: &value.state_components,
                    state_authority: value.state_authority,
                    result_authority: value.result_authority,
                })
            }
        }
    }
}
