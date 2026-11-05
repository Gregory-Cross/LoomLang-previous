//! Stable, content-addressed identities used by optimizer decisions and reports.
//!
//! These identities deliberately have no blanket `Hash` implementation. Callers
//! must serialize canonical semantic content explicitly, which prevents local
//! arena identities from accidentally entering persistent optimizer decisions.

use crate::compiler::categorical_egraph::PhysicalOptimizationProfile;
use crate::compiler::evidence::{EvidencePolicy, EvidenceStatus, ResolvedOperation};
use crate::compiler::operational_semantics::{
    PartialInitializationPolicy, ResourceFailureObservability, ResourceFailureSemantics,
    ResultPublication, TraversalEagerness, TraversalExecutionContract, TraversalFailureCleanup,
    TraversalOrder,
};
use crate::compiler::target_layout::{SelectedTarget, TargetLayoutFingerprint};
use crate::egraph::typed_pilot::{PilotExpr, PilotOp, TotalitySummary};
use crate::structure_graph::{ConcreteStructure, MachineScalar, StructureGraph};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const STABLE_OPTIMIZER_FINGERPRINT_VERSION: u32 = 2;
pub const STATUS_ABI_VERSION: u32 = 1;
pub const PRIMITIVE_SEMANTICS_VERSION: u32 = 2;
pub const REPRESENTATION_POLICY_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct StableCandidateFingerprint(pub [u64; 4]);

impl StableCandidateFingerprint {
    pub fn hexadecimal(self) -> String {
        self.0.iter().map(|lane| format!("{lane:016x}")).collect()
    }

    pub const fn tie_break(self) -> u64 {
        self.0[0]
    }

    pub fn from_hexadecimal(value: &str) -> Option<Self> {
        if value.len() != 64 {
            return None;
        }
        let mut lanes = [0_u64; 4];
        for (index, lane) in lanes.iter_mut().enumerate() {
            let start = index * 16;
            *lane = u64::from_str_radix(&value[start..start + 16], 16).ok()?;
        }
        Some(Self(lanes))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct ModelSemanticFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct EvidenceSemanticFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct RepresentationSemanticFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct ResolvedOperationFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct OperationalReassociationEvidenceFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct TraversalFusionEvidenceFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct StableCallableFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct TraversalExecutionContractFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct ResourceFailureSemanticsFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OptimizerFingerprintError {
    #[error("a static function lacks a content-addressed semantic definition identity")]
    UnstableFunctionDefinitionIdentity,
}

pub fn fingerprint_traversal_contract(
    contract: TraversalExecutionContract,
) -> TraversalExecutionContractFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.traversal-contract");
    write_traversal_contract(contract, &mut writer);
    TraversalExecutionContractFingerprint(writer.finish())
}

pub fn fingerprint_resource_failure_semantics(
    semantics: ResourceFailureSemantics,
) -> ResourceFailureSemanticsFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.resource-failure-semantics");
    write_resource_failure_semantics(semantics, &mut writer);
    ResourceFailureSemanticsFingerprint(writer.finish())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub struct FloatingPointOptimizationPolicy {
    pub allow_reassociation: bool,
    pub allow_reciprocal: bool,
    pub allow_fma_contraction: bool,
    pub ignore_signed_zero: bool,
    pub assume_no_nan: bool,
    pub assume_no_infinity: bool,
    pub ignore_fp_exceptions: bool,
}

impl FloatingPointOptimizationPolicy {
    pub const STRICT_IEEE: Self = Self {
        allow_reassociation: false,
        allow_reciprocal: false,
        allow_fma_contraction: false,
        ignore_signed_zero: false,
        assume_no_nan: false,
        assume_no_infinity: false,
        ignore_fp_exceptions: false,
    };

    fn write_canonical(self, writer: &mut StableHashWriter) {
        writer.write_bool(self.allow_reassociation);
        writer.write_bool(self.allow_reciprocal);
        writer.write_bool(self.allow_fma_contraction);
        writer.write_bool(self.ignore_signed_zero);
        writer.write_bool(self.assume_no_nan);
        writer.write_bool(self.assume_no_infinity);
        writer.write_bool(self.ignore_fp_exceptions);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct PlanningSemanticContextFingerprint {
    pub target: TargetLayoutFingerprint,
    pub representation_policy_version: u32,
    pub status_abi_version: u32,
    pub primitive_semantics_version: u32,
    pub evidence_policy: EvidencePolicy,
    pub floating_policy: FloatingPointOptimizationPolicy,
    pub resource_failure_semantics: ResourceFailureSemantics,
    pub traversal_execution_contract: TraversalExecutionContract,
}

impl PlanningSemanticContextFingerprint {
    pub fn new(
        target: &SelectedTarget,
        evidence_policy: EvidencePolicy,
        floating_policy: FloatingPointOptimizationPolicy,
    ) -> Self {
        Self::with_policies(
            target,
            evidence_policy,
            floating_policy,
            ResourceFailureSemantics::EXACT,
            TraversalExecutionContract::STRICT_EAGER,
        )
    }

    pub fn with_policies(
        target: &SelectedTarget,
        evidence_policy: EvidencePolicy,
        floating_policy: FloatingPointOptimizationPolicy,
        resource_failure_semantics: ResourceFailureSemantics,
        traversal_execution_contract: TraversalExecutionContract,
    ) -> Self {
        Self {
            target: target.compact_fingerprint(),
            representation_policy_version: REPRESENTATION_POLICY_VERSION,
            status_abi_version: STATUS_ABI_VERSION,
            primitive_semantics_version: PRIMITIVE_SEMANTICS_VERSION,
            evidence_policy,
            floating_policy,
            resource_failure_semantics,
            traversal_execution_contract,
        }
    }

    pub fn stable_fingerprint(self) -> StableCandidateFingerprint {
        let mut writer = StableHashWriter::new("loom.optimizer.semantic-context");
        writer.write_u64(self.target.0);
        writer.write_u32(self.representation_policy_version);
        writer.write_u32(self.status_abi_version);
        writer.write_u32(self.primitive_semantics_version);
        writer.write_u8(evidence_policy_tag(self.evidence_policy));
        self.floating_policy.write_canonical(&mut writer);
        write_resource_failure_semantics(self.resource_failure_semantics, &mut writer);
        write_traversal_contract(self.traversal_execution_contract, &mut writer);
        writer.finish()
    }
}

/// Implements `impl:OPT-STABLE-TIEBREAK`.
/// Implements `impl:OPT-STABLE-TIEBREAK-VALIDATOR`.
/// Requirements: `OPT-STABLE-TIEBREAK-001`.
pub fn fingerprint_candidate(
    expression: &PilotExpr,
    structures: &StructureGraph,
    context: PlanningSemanticContextFingerprint,
    profile: PhysicalOptimizationProfile,
    models: &[ModelSemanticFingerprint],
    evidence: &[EvidenceSemanticFingerprint],
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.candidate");
    context.stable_fingerprint().write_canonical(&mut writer);
    writer.write_u8(profile_tag(profile));
    write_expression(expression, structures, &mut writer, &mut BTreeMap::new());
    writer.write_len(models.len());
    for model in models {
        model.0.write_canonical(&mut writer);
    }
    writer.write_len(evidence.len());
    for item in evidence {
        item.0.write_canonical(&mut writer);
    }
    writer.finish()
}

pub fn fingerprint_model(
    theory_name: &str,
    model_name: &str,
    sorts: &[StableCandidateFingerprint],
    operations: &[ResolvedOperation],
) -> Result<ModelSemanticFingerprint, OptimizerFingerprintError> {
    let mut writer = StableHashWriter::new("loom.optimizer.model");
    writer.write_str(theory_name);
    writer.write_str(model_name);
    writer.write_len(sorts.len());
    for sort in sorts {
        sort.write_canonical(&mut writer);
    }
    writer.write_len(operations.len());
    for operation in operations {
        match operation {
            ResolvedOperation::Intrinsic {
                primitive, arity, ..
            } => {
                writer.write_u8(0);
                writer.write_str(primitive.source_name());
                writer.write_u16(*arity);
            }
            ResolvedOperation::Function { .. } => {
                return Err(OptimizerFingerprintError::UnstableFunctionDefinitionIdentity);
            }
            ResolvedOperation::ConstantI64 { value, .. } => {
                writer.write_u8(2);
                writer.write_i64(*value);
            }
        }
    }
    Ok(ModelSemanticFingerprint(writer.finish()))
}

pub fn fingerprint_evidence(
    model: ModelSemanticFingerprint,
    law_names_and_statuses: &[(&str, EvidenceStatus)],
) -> EvidenceSemanticFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.evidence");
    model.0.write_canonical(&mut writer);
    writer.write_len(law_names_and_statuses.len());
    for (law, status) in law_names_and_statuses {
        writer.write_str(law);
        writer.write_u8(evidence_status_tag(*status));
    }
    EvidenceSemanticFingerprint(writer.finish())
}

pub fn fingerprint_resolved_operation(
    operation: &ResolvedOperation,
    structures: &StructureGraph,
) -> ResolvedOperationFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.resolved-operation");
    match operation {
        ResolvedOperation::Intrinsic {
            primitive,
            signature,
            arity,
        } => {
            writer.write_u8(0);
            writer.write_str(primitive.source_name());
            writer.write_u16(*arity);
            fingerprint_structure(signature.source, structures).write_canonical(&mut writer);
            fingerprint_structure(signature.target, structures).write_canonical(&mut writer);
        }
        // Static functions do not yet have a content-addressed definition
        // fingerprint. Operational reassociation therefore rejects them; this
        // sentinel is diagnostic identity, never authorization.
        ResolvedOperation::Function { signature, .. } => {
            writer.write_u8(1);
            fingerprint_structure(signature.source, structures).write_canonical(&mut writer);
            fingerprint_structure(signature.target, structures).write_canonical(&mut writer);
        }
        ResolvedOperation::ConstantI64 { value, signature } => {
            writer.write_u8(2);
            writer.write_i64(*value);
            fingerprint_structure(signature.source, structures).write_canonical(&mut writer);
            fingerprint_structure(signature.target, structures).write_canonical(&mut writer);
        }
    }
    ResolvedOperationFingerprint(writer.finish())
}

pub fn fingerprint_structure(
    structure: crate::pcg::ids::StructureId,
    graph: &StructureGraph,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.structure");
    write_structure(structure, graph, &mut writer, &mut BTreeSet::new());
    writer.finish()
}

fn write_expression(
    expression: &PilotExpr,
    structures: &StructureGraph,
    writer: &mut StableHashWriter,
    structure_memo: &mut BTreeMap<u32, StableCandidateFingerprint>,
) {
    match &expression.op {
        PilotOp::Identity => writer.write_u8(0),
        PilotOp::Compose => writer.write_u8(1),
        PilotOp::Fanout => writer.write_u8(2),
        PilotOp::Fst => writer.write_u8(3),
        PilotOp::Snd => writer.write_u8(4),
        PilotOp::Unit => writer.write_u8(5),
        PilotOp::Inl => writer.write_u8(6),
        PilotOp::Inr => writer.write_u8(7),
        PilotOp::Case => writer.write_u8(8),
        PilotOp::Primitive { primitive, arity } => {
            writer.write_u8(9);
            writer.write_str(primitive.source_name());
            writer.write_u16(*arity);
        }
        PilotOp::Constant(value) => {
            writer.write_u8(10);
            writer.write_str(&format!("{value:?}"));
        }
        PilotOp::PrimitiveApplication { primitive, model } => {
            writer.write_u8(11);
            writer.write_str(primitive.source_name());
            // Dense ModelId is intentionally excluded. Exact model content is
            // supplied separately through `ModelSemanticFingerprint`.
            writer.write_bool(model.is_some());
        }
    }
    let data = expression.data;
    cached_structure(data.signature.domain, structures, writer, structure_memo);
    cached_structure(data.signature.codomain, structures, writer, structure_memo);
    match data.signature.callable_identity {
        Some(identity) => {
            writer.write_u8(1);
            for word in identity.0 {
                writer.write_u64(word);
            }
        }
        None => writer.write_u8(0),
    }
    writer.write_bool(data.effects.pure);
    writer.write_bool(data.effects.allocation_neutral);
    writer.write_bool(data.effects.dynamic_evidence);
    writer.write_u8(match data.totality {
        TotalitySummary::Total => 0,
        TotalitySummary::MayFailOrTrap => 1,
    });
    writer.write_len(expression.children.len());
    for child in &expression.children {
        write_expression(child, structures, writer, structure_memo);
    }
}

fn cached_structure(
    id: crate::pcg::ids::StructureId,
    graph: &StructureGraph,
    writer: &mut StableHashWriter,
    memo: &mut BTreeMap<u32, StableCandidateFingerprint>,
) {
    let fingerprint = *memo
        .entry(id.as_u32())
        .or_insert_with(|| fingerprint_structure(id, graph));
    fingerprint.write_canonical(writer);
}

fn write_structure(
    id: crate::pcg::ids::StructureId,
    graph: &StructureGraph,
    writer: &mut StableHashWriter,
    visiting: &mut BTreeSet<u32>,
) {
    if !visiting.insert(id.as_u32()) {
        // This boundary does not authorize recursive physical structures.
        // Encode a stable recursion sentinel rather than recursing or leaking
        // a snapshot-local StructureId.
        writer.write_u8(0xFE);
        return;
    }
    let Some(structure) = graph.nodes.get(id) else {
        // Invalid candidate fixtures can reach fingerprinting before physical
        // signature validation. Encode a canonical invalid sentinel rather
        // than leaking the foreign arena index into persistent identity.
        writer.write_u8(u8::MAX);
        return;
    };
    match structure {
        ConcreteStructure::Unit => writer.write_u8(0),
        ConcreteStructure::Closure => writer.write_u8(1),
        // This planning identity covers the physical binding: a scalar or
        // carrier value space is written as its realization's machine tag,
        // byte for byte the encoding of the former mixed scalar node.
        ConcreteStructure::Scalar(_) | ConcreteStructure::Carrier => {
            writer.write_u8(2);
            writer.write_u8(machine_tag(
                graph
                    .realization(id)
                    .expect("scalar and carrier value spaces have a realization"),
            ));
        }
        ConcreteStructure::Product { fields } => {
            writer.write_u8(3);
            writer.write_len(fields.len());
            for field in fields {
                write_structure(*field, graph, writer, visiting);
            }
        }
        ConcreteStructure::Sum { variants } => {
            writer.write_u8(4);
            writer.write_len(variants.len());
            for variant in variants {
                write_structure(*variant, graph, writer, visiting);
            }
        }
    }
    visiting.remove(&id.as_u32());
}

fn machine_tag(scalar: MachineScalar) -> u8 {
    match scalar {
        MachineScalar::I8 => 0,
        MachineScalar::I16 => 1,
        MachineScalar::I32 => 2,
        MachineScalar::I64 => 3,
        MachineScalar::I128 => 4,
        MachineScalar::F32 => 5,
        MachineScalar::F64 => 6,
        MachineScalar::Bool => 7,
        MachineScalar::Pointer => 8,
        MachineScalar::MachineI64 => 9,
    }
}

fn profile_tag(profile: PhysicalOptimizationProfile) -> u8 {
    match profile {
        PhysicalOptimizationProfile::Balanced => 0,
        PhysicalOptimizationProfile::LowAllocation => 1,
        PhysicalOptimizationProfile::LowRcTraffic => 2,
        PhysicalOptimizationProfile::LowDispatch => 3,
        PhysicalOptimizationProfile::SmallCode => 4,
        PhysicalOptimizationProfile::LowDependencyDepth => 5,
    }
}

fn evidence_policy_tag(policy: EvidencePolicy) -> u8 {
    match policy {
        EvidencePolicy::Bootstrap => 0,
        EvidencePolicy::Standard => 1,
        EvidencePolicy::Certified => 2,
        EvidencePolicy::FullyVerified => 3,
    }
}

fn evidence_status_tag(status: EvidenceStatus) -> u8 {
    match status {
        EvidenceStatus::FormallyVerified => 0,
        EvidenceStatus::CertificateChecked => 1,
        EvidenceStatus::TrustedBuiltin => 2,
        EvidenceStatus::TestedOnly => 3,
        EvidenceStatus::Assumed => 4,
    }
}

fn write_resource_failure_semantics(
    semantics: ResourceFailureSemantics,
    writer: &mut StableHashWriter,
) {
    for observability in [
        semantics.allocation_failure,
        semantics.recursion_limit,
        semantics.stack_limit,
    ] {
        writer.write_u8(match observability {
            ResourceFailureObservability::OrderedObservable => 0,
            ResourceFailureObservability::ObservableWithoutOrdering => 1,
            ResourceFailureObservability::OutsideContextualEquivalence => 2,
        });
    }
}

fn write_traversal_contract(contract: TraversalExecutionContract, writer: &mut StableHashWriter) {
    writer.write_u8(match contract.order {
        TraversalOrder::LeftToRight => 0,
        TraversalOrder::RightToLeft => 1,
        TraversalOrder::Unspecified => 2,
    });
    writer.write_u8(match contract.eagerness {
        TraversalEagerness::Eager => 0,
        TraversalEagerness::Lazy => 1,
    });
    writer.write_u8(match contract.result_publication {
        ResultPublication::AfterCompleteSuccess => 0,
        ResultPublication::IncrementallyVisible => 1,
    });
    writer.write_u8(match contract.partial_initialization {
        PartialInitializationPolicy::NoPartialState => 0,
        PartialInitializationPolicy::TrackedInitializedPrefix => 1,
        PartialInitializationPolicy::Untracked => 2,
    });
    writer.write_u8(match contract.failure_cleanup {
        TraversalFailureCleanup::NoInitializedState => 0,
        TraversalFailureCleanup::DestroyInitializedPrefix => 1,
        TraversalFailureCleanup::Unspecified => 2,
    });
}

pub(crate) struct StableHashWriter {
    lanes: [u64; 4],
}

impl StableHashWriter {
    pub(crate) fn new(domain: &str) -> Self {
        let mut this = Self {
            lanes: [
                0xcbf29ce484222325,
                0x84222325cbf29ce4,
                0x9e3779b185ebca87,
                0xd6e8feb86659fd93,
            ],
        };
        this.write_u32(STABLE_OPTIMIZER_FINGERPRINT_VERSION);
        this.write_str(domain);
        this
    }

    fn write(&mut self, bytes: &[u8]) {
        const PRIMES: [u64; 4] = [0x100000001b3, 0x100000001c9, 0x100000001e7, 0x10000000233];
        for byte in bytes {
            for (lane, prime) in self.lanes.iter_mut().zip(PRIMES) {
                *lane ^= u64::from(*byte);
                *lane = lane.wrapping_mul(prime);
            }
        }
    }

    pub(crate) fn write_u8(&mut self, value: u8) {
        self.write(&[value]);
    }
    pub(crate) fn write_bool(&mut self, value: bool) {
        self.write_u8(u8::from(value));
    }
    pub(crate) fn write_u16(&mut self, value: u16) {
        self.write(&value.to_le_bytes());
    }
    pub(crate) fn write_u32(&mut self, value: u32) {
        self.write(&value.to_le_bytes());
    }
    pub(crate) fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }
    pub(crate) fn write_i64(&mut self, value: i64) {
        self.write(&value.to_le_bytes());
    }
    pub(crate) fn write_len(&mut self, value: usize) {
        self.write_u64(value.try_into().unwrap_or(u64::MAX));
    }
    pub(crate) fn write_str(&mut self, value: &str) {
        self.write_len(value.len());
        self.write(value.as_bytes());
    }
    pub(crate) fn finish(self) -> StableCandidateFingerprint {
        StableCandidateFingerprint(self.lanes)
    }
}

impl StableCandidateFingerprint {
    pub(crate) fn write_canonical(self, writer: &mut StableHashWriter) {
        for lane in self.0 {
            writer.write_u64(lane);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egraph::typed_pilot::{
        CatEClassData, EffectSummary, OwnershipBehavior, PilotSignature, ProvenanceSetId,
        StablePilotCallableIdentity,
    };
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::ids::{CallableEntrySignatureId, DefId};
    use smallvec::smallvec;

    #[test]
    fn strict_ieee_is_the_default_policy() {
        assert_eq!(
            FloatingPointOptimizationPolicy::default(),
            FloatingPointOptimizationPolicy::STRICT_IEEE
        );
        assert!(!FloatingPointOptimizationPolicy::STRICT_IEEE.allow_reassociation);
    }

    #[test]
    fn semantic_context_fingerprint_changes_with_resource_failure_policy() {
        let target = SelectedTarget::bootstrap_host();
        let exact = PlanningSemanticContextFingerprint::with_policies(
            &target,
            EvidencePolicy::Bootstrap,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
            ResourceFailureSemantics::EXACT,
            TraversalExecutionContract::STRICT_EAGER,
        );
        let relaxed = PlanningSemanticContextFingerprint::with_policies(
            &target,
            EvidencePolicy::Bootstrap,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
            ResourceFailureSemantics {
                allocation_failure: ResourceFailureObservability::OutsideContextualEquivalence,
                ..ResourceFailureSemantics::EXACT
            },
            TraversalExecutionContract::STRICT_EAGER,
        );
        assert_ne!(exact.stable_fingerprint(), relaxed.stable_fingerprint());
    }

    #[test]
    fn candidate_identity_uses_structure_content_not_arena_number() {
        fn fixture(prefix: usize) -> (StructureGraph, PilotExpr) {
            let mut graph = StructureGraph::new();
            for _ in 0..prefix {
                graph.nodes.push(ConcreteStructure::Unit);
            }
            let i64 = graph.push_realized(
                ConcreteStructure::Scalar(crate::structure_graph::ScalarStructure::I64),
                crate::structure_graph::MachineScalar::MachineI64,
            );
            let data = CatEClassData {
                signature: PilotSignature {
                    domain: i64,
                    codomain: i64,
                    callable_identity: None,
                },
                effects: EffectSummary {
                    pure: true,
                    allocation_neutral: true,
                    dynamic_evidence: false,
                },
                totality: TotalitySummary::Total,
                ownership: OwnershipBehavior::Neutral,
                constant: None,
                provenance: ProvenanceSetId(0),
            };
            (graph, PilotExpr::leaf(PilotOp::Identity, data))
        }
        let target = SelectedTarget::bootstrap_host();
        let context = PlanningSemanticContextFingerprint::new(
            &target,
            EvidencePolicy::Bootstrap,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
        );
        let (left_graph, left) = fixture(0);
        let (right_graph, right) = fixture(3);
        assert_eq!(
            fingerprint_candidate(
                &left,
                &left_graph,
                context,
                PhysicalOptimizationProfile::Balanced,
                &[],
                &[]
            ),
            fingerprint_candidate(
                &right,
                &right_graph,
                context,
                PhysicalOptimizationProfile::Balanced,
                &[],
                &[]
            ),
        );
    }

    #[test]
    fn candidate_identity_uses_complete_stable_callable_identity() {
        fn fixture(identity: StablePilotCallableIdentity) -> (StructureGraph, PilotExpr) {
            let mut graph = StructureGraph::new();
            let i64 = graph.push_realized(
                ConcreteStructure::Scalar(crate::structure_graph::ScalarStructure::I64),
                crate::structure_graph::MachineScalar::MachineI64,
            );
            let data = CatEClassData {
                signature: PilotSignature {
                    domain: i64,
                    codomain: i64,
                    callable_identity: Some(identity),
                },
                effects: EffectSummary {
                    pure: true,
                    allocation_neutral: true,
                    dynamic_evidence: false,
                },
                totality: TotalitySummary::Total,
                ownership: OwnershipBehavior::Neutral,
                constant: None,
                provenance: ProvenanceSetId(0),
            };
            (graph, PilotExpr::leaf(PilotOp::Identity, data))
        }

        let target = SelectedTarget::bootstrap_host();
        let context = PlanningSemanticContextFingerprint::new(
            &target,
            EvidencePolicy::Bootstrap,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
        );
        let (left_graph, left) = fixture(StablePilotCallableIdentity([1, 2, 3, 4]));
        let (right_graph, right) = fixture(StablePilotCallableIdentity([1, 2, 3, 5]));
        assert_ne!(
            fingerprint_candidate(
                &left,
                &left_graph,
                context,
                PhysicalOptimizationProfile::Balanced,
                &[],
                &[]
            ),
            fingerprint_candidate(
                &right,
                &right_graph,
                context,
                PhysicalOptimizationProfile::Balanced,
                &[],
                &[]
            ),
        );
    }

    #[test]
    fn recursive_structure_fingerprint_terminates_without_local_id_leakage() {
        fn fixture(prefix: usize) -> (StructureGraph, crate::pcg::ids::StructureId) {
            let mut graph = StructureGraph::new();
            for _ in 0..prefix {
                graph.nodes.push(ConcreteStructure::Unit);
            }
            let recursive = graph.nodes.push(ConcreteStructure::Unit);
            graph.nodes[recursive] = ConcreteStructure::Product {
                fields: smallvec![recursive],
            };
            (graph, recursive)
        }

        let (left_graph, left) = fixture(0);
        let (right_graph, right) = fixture(4);
        assert_eq!(
            fingerprint_structure(left, &left_graph),
            fingerprint_structure(right, &right_graph),
        );
    }

    #[test]
    fn model_fingerprint_rejects_function_without_stable_definition_identity() {
        let mut graph = StructureGraph::new();
        let i64 = graph.push_realized(
            ConcreteStructure::Scalar(crate::structure_graph::ScalarStructure::I64),
            crate::structure_graph::MachineScalar::MachineI64,
        );
        let operation = ResolvedOperation::Function {
            definition: DefId::from_u32(7),
            signature: ConcreteMorphismSignature {
                source: i64,
                target: i64,
            },
            entry_signature: CallableEntrySignatureId::from_u32(3),
        };
        assert_eq!(
            fingerprint_model("Theory", "Model", &[], &[operation]),
            Err(OptimizerFingerprintError::UnstableFunctionDefinitionIdentity)
        );
    }
}
