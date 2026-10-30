//! Raw EI80 producer associations. These records preserve source relationships;
//! they are not checked callable/origin authority. Consumers must reconstruct
//! their graph, declaration, capture, application and ingress relationships.

use crate::pcg::ids::BoundId;

/// Root-relative structural preorder coordinates issued by binding. Variable
/// references never revisit their declaration, parameter or capture targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GeneratedFormCoordinateV1 {
    Let { ordinal: u32 },
    Lambda { ordinal: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceEntryRealizationV1 {
    CurriedStages,
    SaturatedUnaryIterate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredSourceStageV1<N, D> {
    pub(crate) construction: N,
    /// Cat body before monomorphization; exact generated DefId afterward.
    pub(crate) helper: D,
    /// Earlier source parameters captured by this stage, in declared order.
    pub(crate) applied_parameters: Box<[BoundId]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredSourceEntryV1<N, D> {
    pub(crate) source_binder: BoundId,
    pub(crate) parameter_binders: Box<[BoundId]>,
    pub(crate) root: N,
    pub(crate) realization: SourceEntryRealizationV1,
    /// Public unary stages, in application order. No source body is copied.
    pub(crate) stages: Box<[DeclaredSourceStageV1<N, D>]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceApplicationV1<N> {
    pub(crate) source_owner: BoundId,
    pub(crate) source: BoundId,
    pub(crate) reference: N,
    /// The complete original source argument list, including zero vs one Unit.
    pub(crate) actuals: Box<[N]>,
    /// Unary generated evaluations, or the original zero-argument evaluation.
    /// Their local arities never replace the original source argument list.
    pub(crate) stage_calls: Box<[N]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GeneratedLetBindingV1<N> {
    pub(crate) source_owner: BoundId,
    pub(crate) source: BoundId,
    pub(crate) occurrence: u32,
    pub(crate) binder: BoundId,
    pub(crate) value: N,
    pub(crate) construction: N,
    pub(crate) invocation: N,
    pub(crate) parameter_ordinal: u16,
    /// Actual projections emitted for uses of this exact BoundId.
    pub(crate) uses: Box<[N]>,
}

/// Exact generated closure layers for one nested source lambda. These are raw
/// associations; application order starts with the outermost construction at 0.
/// A zero-parameter lambda has a census occurrence but generates no layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NestedClosureLayerV1<N, D> {
    pub(crate) source_owner: BoundId,
    pub(crate) source: BoundId,
    pub(crate) lambda_ordinal: u32,
    pub(crate) layer_ordinal: u16,
    pub(crate) realization: SourceEntryRealizationV1,
    pub(crate) construction: N,
    pub(crate) helper: D,
}

/// The exact generated capture binding of one nested source lambda that uses an
/// enclosing non-root recursive lambda as a value. This is a raw association:
/// `helper` is the binding Curry's function, and the census separately checks
/// that its root is that lambda's layer-0 construction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NestedCaptureBindingV1<N, D> {
    pub(crate) source_owner: BoundId,
    pub(crate) source: BoundId,
    pub(crate) lambda_ordinal: u32,
    pub(crate) construction: N,
    pub(crate) helper: D,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceTailTransferV1<N> {
    pub(crate) source_owner: BoundId,
    pub(crate) source: BoundId,
    pub(crate) target: BoundId,
    pub(crate) actuals: Box<[N]>,
    pub(crate) transfer: N,
}
