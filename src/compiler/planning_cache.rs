//! Session-local caches for context-free physical planning facts.
//!
//! Cached values contain canonical immutable content only. Candidate-local
//! arena identities are created by stable sorted interning and never cross the
//! cache boundary. Escape, storage, borrow-region, cleanup, liveness, and RC
//! placement decisions are intentionally absent from this module.

use crate::compiler::optimizer_fingerprint::{
    PlanningSemanticContextFingerprint, StableCandidateFingerprint, fingerprint_structure,
};
use crate::egraph::typed_pilot::{EffectSummary, PilotExpr};
use crate::pcg::primitive::PrimitiveId;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanningCacheMode {
    Disabled,
    #[default]
    Enabled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PlanningCacheTelemetry {
    pub representation_hits: u64,
    pub representation_misses: u64,
    pub callable_abi_hits: u64,
    pub callable_abi_misses: u64,
    pub layout_hits: u64,
    pub layout_misses: u64,
    pub effect_hits: u64,
    pub effect_misses: u64,
    pub evidence_hits: u64,
    pub evidence_misses: u64,
    pub primitive_hits: u64,
    pub primitive_misses: u64,
}

impl PlanningCacheTelemetry {
    pub fn delta(self, earlier: Self) -> Self {
        Self {
            representation_hits: self.representation_hits - earlier.representation_hits,
            representation_misses: self.representation_misses - earlier.representation_misses,
            callable_abi_hits: self.callable_abi_hits - earlier.callable_abi_hits,
            callable_abi_misses: self.callable_abi_misses - earlier.callable_abi_misses,
            layout_hits: self.layout_hits - earlier.layout_hits,
            layout_misses: self.layout_misses - earlier.layout_misses,
            effect_hits: self.effect_hits - earlier.effect_hits,
            effect_misses: self.effect_misses - earlier.effect_misses,
            evidence_hits: self.evidence_hits - earlier.evidence_hits,
            evidence_misses: self.evidence_misses - earlier.evidence_misses,
            primitive_hits: self.primitive_hits - earlier.primitive_hits,
            primitive_misses: self.primitive_misses - earlier.primitive_misses,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepresentationCacheKey {
    pub structure: StableCandidateFingerprint,
    pub context: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallableAbiCacheKey {
    pub domain: StableCandidateFingerprint,
    pub codomain: StableCandidateFingerprint,
    pub callable_protocol: Option<StableCandidateFingerprint>,
    pub context: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LayoutCacheKey {
    pub schema: StableCandidateFingerprint,
    pub context: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EffectSummaryCacheKey {
    pub expression: StableCandidateFingerprint,
    pub resolved_models: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EvidenceAuthorizationKey {
    pub rule: u16,
    pub law: u16,
    pub model: StableCandidateFingerprint,
    pub evidence: StableCandidateFingerprint,
    pub policy: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PrimitiveConstantCacheKey {
    pub primitive: &'static str,
    pub operands: Box<[String]>,
    pub context: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LocalValueShape {
    ZeroSized,
    Scalar,
    Aggregate,
    CallablePair,
    MaterializedSum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum PhysicalComponentKind {
    Scalar,
    FunctionRef,
    EnvironmentRef,
    SumTag,
    Payload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PhysicalComponentPlan {
    pub kind: PhysicalComponentKind,
    pub offset: u32,
    pub size: u32,
    pub alignment: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum OwnershipClass {
    Trivial,
    Managed,
    Composite,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CachedRepresentationPlan {
    pub key: StableCandidateFingerprint,
    pub shape: LocalValueShape,
    pub physical_components: Box<[PhysicalComponentPlan]>,
    pub ownership_class: OwnershipClass,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AbiComponentPlan {
    pub structure: StableCandidateFingerprint,
    pub components: Box<[PhysicalComponentPlan]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CachedCallableAbiPlan {
    pub domain: AbiComponentPlan,
    pub codomain: AbiComponentPlan,
    pub status_abi_version: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PhysicalFieldPlan {
    pub ordinal: u16,
    pub offset: u32,
    pub size: u32,
    pub alignment: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CachedLayoutPlan {
    pub key: StableCandidateFingerprint,
    pub size: u32,
    pub alignment: u32,
    pub fields: Box<[PhysicalFieldPlan]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewriteAuthorizationResult {
    Authorized,
    Rejected,
}

/// Implements `impl:OPT-PLAN-CACHE-SOUNDNESS`.
/// Implements `impl:OPT-PLAN-CACHE-SOUNDNESS-VALIDATOR`.
/// Implements `impl:OPT-PLAN-CACHE-TARGET-ISOLATION`.
/// Implements `impl:OPT-PLAN-CACHE-LOCAL-ID`.
/// Implements `impl:OPT-PLAN-CACHE-DETERMINISM`.
/// Requirements: `OPT-PLAN-CACHE-SOUNDNESS-001`.
pub struct PhysicalPlanningCaches {
    mode: PlanningCacheMode,
    representations: BTreeMap<RepresentationCacheKey, Arc<CachedRepresentationPlan>>,
    callable_abis: BTreeMap<CallableAbiCacheKey, Arc<CachedCallableAbiPlan>>,
    layouts: BTreeMap<LayoutCacheKey, Arc<CachedLayoutPlan>>,
    effect_summaries: BTreeMap<EffectSummaryCacheKey, EffectSummary>,
    evidence_authorizations: BTreeMap<EvidenceAuthorizationKey, RewriteAuthorizationResult>,
    primitive_constants: BTreeMap<PrimitiveConstantCacheKey, String>,
    telemetry: PlanningCacheTelemetry,
}

impl PhysicalPlanningCaches {
    pub fn new(mode: PlanningCacheMode) -> Self {
        Self {
            mode,
            representations: BTreeMap::new(),
            callable_abis: BTreeMap::new(),
            layouts: BTreeMap::new(),
            effect_summaries: BTreeMap::new(),
            evidence_authorizations: BTreeMap::new(),
            primitive_constants: BTreeMap::new(),
            telemetry: PlanningCacheTelemetry::default(),
        }
    }

    pub const fn telemetry(&self) -> PlanningCacheTelemetry {
        self.telemetry
    }

    pub fn prepare_candidate(
        &mut self,
        expression: &PilotExpr,
        expression_fingerprint: StableCandidateFingerprint,
        structures: &StructureGraph,
        target: &crate::compiler::target_layout::TargetDataLayout,
        context: PlanningSemanticContextFingerprint,
    ) -> CandidateLocalPlanTable {
        let before = self.telemetry;
        let context_fingerprint = context.stable_fingerprint();
        let mut structures_to_intern = BTreeSet::new();
        collect_expression_structures(expression, structures, &mut structures_to_intern);
        let mut canonical = Vec::new();
        for (fingerprint, structure) in structures_to_intern {
            let key = RepresentationCacheKey {
                structure: fingerprint,
                context: context_fingerprint,
            };
            let plan = self.representation(key, || {
                derive_representation(structure, structures, target, context)
            });
            let layout_key = LayoutCacheKey {
                schema: fingerprint,
                context: context_fingerprint,
            };
            self.layout(layout_key, || derive_layout(&plan));
            canonical.push((fingerprint, plan));
        }
        let domain = fingerprint_structure(expression.data.signature.domain, structures);
        let codomain = fingerprint_structure(expression.data.signature.codomain, structures);
        let abi_key = CallableAbiCacheKey {
            domain,
            codomain,
            callable_protocol: None,
            context: context_fingerprint,
        };
        let domain_plan = canonical
            .iter()
            .find(|(key, _)| *key == domain)
            .map(|(_, plan)| Arc::clone(plan));
        let codomain_plan = canonical
            .iter()
            .find(|(key, _)| *key == codomain)
            .map(|(_, plan)| Arc::clone(plan));
        // A callable protocol must be keyed by its canonical semantic
        // signature, never its dense arena ID. The current pilot region does
        // not carry that registry, so fail closed and skip caching protocols
        // until the canonical identity is available.
        if expression.data.signature.callable_identity.is_none()
            && let (Some(domain_plan), Some(codomain_plan)) = (domain_plan, codomain_plan)
        {
            self.callable_abi(abi_key, || CachedCallableAbiPlan {
                domain: AbiComponentPlan {
                    structure: domain,
                    components: domain_plan.physical_components.clone(),
                },
                codomain: AbiComponentPlan {
                    structure: codomain,
                    components: codomain_plan.physical_components.clone(),
                },
                status_abi_version: context.status_abi_version,
            });
        }
        let effect_key = EffectSummaryCacheKey {
            expression: expression_fingerprint,
            resolved_models: StableCandidateFingerprint([0; 4]),
        };
        self.effect_summary(effect_key, || expression.data.effects);
        canonical.sort_by_key(|(fingerprint, _)| *fingerprint);
        CandidateLocalPlanTable {
            representations: canonical
                .into_iter()
                .enumerate()
                .map(
                    |(index, (fingerprint, plan))| CandidateLocalRepresentation {
                        id: CandidateLocalPlanId(index.try_into().unwrap_or(u32::MAX)),
                        fingerprint,
                        plan,
                    },
                )
                .collect(),
            telemetry: self.telemetry.delta(before),
        }
    }

    fn representation(
        &mut self,
        key: RepresentationCacheKey,
        derive: impl FnOnce() -> CachedRepresentationPlan,
    ) -> Arc<CachedRepresentationPlan> {
        if self.mode == PlanningCacheMode::Enabled {
            if let Some(plan) = self.representations.get(&key) {
                self.telemetry.representation_hits += 1;
                return Arc::clone(plan);
            }
        }
        self.telemetry.representation_misses += 1;
        let plan = Arc::new(derive());
        if self.mode == PlanningCacheMode::Enabled {
            self.representations.insert(key, Arc::clone(&plan));
        }
        plan
    }

    fn layout(
        &mut self,
        key: LayoutCacheKey,
        derive: impl FnOnce() -> CachedLayoutPlan,
    ) -> Arc<CachedLayoutPlan> {
        if self.mode == PlanningCacheMode::Enabled {
            if let Some(plan) = self.layouts.get(&key) {
                self.telemetry.layout_hits += 1;
                return Arc::clone(plan);
            }
        }
        self.telemetry.layout_misses += 1;
        let plan = Arc::new(derive());
        if self.mode == PlanningCacheMode::Enabled {
            self.layouts.insert(key, Arc::clone(&plan));
        }
        plan
    }

    fn callable_abi(
        &mut self,
        key: CallableAbiCacheKey,
        derive: impl FnOnce() -> CachedCallableAbiPlan,
    ) -> Arc<CachedCallableAbiPlan> {
        if self.mode == PlanningCacheMode::Enabled {
            if let Some(plan) = self.callable_abis.get(&key) {
                self.telemetry.callable_abi_hits += 1;
                return Arc::clone(plan);
            }
        }
        self.telemetry.callable_abi_misses += 1;
        let plan = Arc::new(derive());
        if self.mode == PlanningCacheMode::Enabled {
            self.callable_abis.insert(key, Arc::clone(&plan));
        }
        plan
    }

    fn effect_summary(
        &mut self,
        key: EffectSummaryCacheKey,
        derive: impl FnOnce() -> EffectSummary,
    ) -> EffectSummary {
        if self.mode == PlanningCacheMode::Enabled {
            if let Some(summary) = self.effect_summaries.get(&key) {
                self.telemetry.effect_hits += 1;
                return *summary;
            }
        }
        self.telemetry.effect_misses += 1;
        let summary = derive();
        if self.mode == PlanningCacheMode::Enabled {
            self.effect_summaries.insert(key, summary);
        }
        summary
    }

    pub fn authorize_evidence(
        &mut self,
        key: EvidenceAuthorizationKey,
        derive: impl FnOnce() -> RewriteAuthorizationResult,
    ) -> RewriteAuthorizationResult {
        if self.mode == PlanningCacheMode::Enabled {
            if let Some(result) = self.evidence_authorizations.get(&key) {
                self.telemetry.evidence_hits += 1;
                return *result;
            }
        }
        self.telemetry.evidence_misses += 1;
        let result = derive();
        if self.mode == PlanningCacheMode::Enabled {
            self.evidence_authorizations.insert(key, result);
        }
        result
    }

    pub fn primitive_constant(
        &mut self,
        primitive: PrimitiveId,
        operands: &[String],
        context: StableCandidateFingerprint,
        derive: impl FnOnce() -> String,
    ) -> String {
        let key = PrimitiveConstantCacheKey {
            primitive: primitive.source_name(),
            operands: operands.to_vec().into_boxed_slice(),
            context,
        };
        if self.mode == PlanningCacheMode::Enabled {
            if let Some(value) = self.primitive_constants.get(&key) {
                self.telemetry.primitive_hits += 1;
                return value.clone();
            }
        }
        self.telemetry.primitive_misses += 1;
        let value = derive();
        if self.mode == PlanningCacheMode::Enabled {
            self.primitive_constants.insert(key, value.clone());
        }
        value
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateLocalPlanId(pub u32);

pub struct CandidateLocalRepresentation {
    pub id: CandidateLocalPlanId,
    pub fingerprint: StableCandidateFingerprint,
    pub plan: Arc<CachedRepresentationPlan>,
}

pub struct CandidateLocalPlanTable {
    pub representations: Vec<CandidateLocalRepresentation>,
    pub telemetry: PlanningCacheTelemetry,
}

fn collect_expression_structures(
    expression: &PilotExpr,
    structures: &StructureGraph,
    output: &mut BTreeSet<(StableCandidateFingerprint, crate::pcg::ids::StructureId)>,
) {
    output.insert((
        fingerprint_structure(expression.data.signature.domain, structures),
        expression.data.signature.domain,
    ));
    output.insert((
        fingerprint_structure(expression.data.signature.codomain, structures),
        expression.data.signature.codomain,
    ));
    for child in &expression.children {
        collect_expression_structures(child, structures, output);
    }
}

fn derive_representation(
    structure: crate::pcg::ids::StructureId,
    graph: &StructureGraph,
    target: &crate::compiler::target_layout::TargetDataLayout,
    context: PlanningSemanticContextFingerprint,
) -> CachedRepresentationPlan {
    let key = fingerprint_structure(structure, graph);
    let pointer = target.pointer_size;
    let (shape, components, ownership_class) = match graph.nodes.get(structure) {
        Some(ConcreteStructure::Unit) => {
            (LocalValueShape::ZeroSized, vec![], OwnershipClass::Trivial)
        }
        Some(ConcreteStructure::Closure) => (
            LocalValueShape::CallablePair,
            vec![
                PhysicalComponentPlan {
                    kind: PhysicalComponentKind::FunctionRef,
                    offset: 0,
                    size: pointer,
                    alignment: pointer,
                },
                PhysicalComponentPlan {
                    kind: PhysicalComponentKind::EnvironmentRef,
                    offset: pointer,
                    size: pointer,
                    alignment: pointer,
                },
            ],
            OwnershipClass::Managed,
        ),
        Some(ConcreteStructure::Scalar(scalar)) => {
            let (size, alignment) = scalar_layout(scalar, target);
            (
                LocalValueShape::Scalar,
                vec![PhysicalComponentPlan {
                    kind: PhysicalComponentKind::Scalar,
                    offset: 0,
                    size,
                    alignment,
                }],
                OwnershipClass::Trivial,
            )
        }
        Some(ConcreteStructure::Product { fields }) => {
            let mut components = Vec::new();
            for field in fields {
                components.extend(
                    derive_representation(*field, graph, target, context).physical_components,
                );
            }
            (
                LocalValueShape::Aggregate,
                components,
                OwnershipClass::Composite,
            )
        }
        Some(ConcreteStructure::Sum { .. }) => (
            LocalValueShape::MaterializedSum,
            vec![
                PhysicalComponentPlan {
                    kind: PhysicalComponentKind::SumTag,
                    offset: 0,
                    size: 1,
                    alignment: 1,
                },
                PhysicalComponentPlan {
                    kind: PhysicalComponentKind::Payload,
                    offset: pointer,
                    size: pointer,
                    alignment: pointer,
                },
            ],
            OwnershipClass::Composite,
        ),
        None => (LocalValueShape::ZeroSized, vec![], OwnershipClass::Trivial),
    };
    let _ = context;
    CachedRepresentationPlan {
        key,
        shape,
        physical_components: components.into_boxed_slice(),
        ownership_class,
    }
}

fn derive_layout(plan: &CachedRepresentationPlan) -> CachedLayoutPlan {
    let mut fields = Vec::new();
    let mut offset = 0u32;
    let mut alignment = 1u32;
    for (ordinal, component) in plan.physical_components.iter().enumerate() {
        alignment = alignment.max(component.alignment);
        offset = align(offset, component.alignment);
        fields.push(PhysicalFieldPlan {
            ordinal: ordinal.try_into().unwrap_or(u16::MAX),
            offset,
            size: component.size,
            alignment: component.alignment,
        });
        offset = offset.saturating_add(component.size);
    }
    CachedLayoutPlan {
        key: plan.key,
        size: align(offset, alignment),
        alignment,
        fields: fields.into_boxed_slice(),
    }
}

fn scalar_layout(
    scalar: &ScalarStructure,
    target: &crate::compiler::target_layout::TargetDataLayout,
) -> (u32, u32) {
    match scalar {
        ScalarStructure::I8 => (1, 1),
        ScalarStructure::Bool => (target.boolean.size, target.boolean.alignment),
        ScalarStructure::I16 => (2, 2),
        ScalarStructure::I32 | ScalarStructure::F32 => (4, 4),
        ScalarStructure::I64 | ScalarStructure::F64 => (8, 8),
        ScalarStructure::MachineI64 => (target.machine_i64.size, target.machine_i64.alignment),
        ScalarStructure::Pointer => (target.pointer_size, target.pointer_alignment),
        ScalarStructure::I128 => (16, 16),
    }
}

fn align(value: u32, alignment: u32) -> u32 {
    value.saturating_add(alignment - 1) & !(alignment - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::EvidencePolicy;
    use crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy;
    use crate::compiler::target_layout::{SelectedTarget, TargetDataLayout};
    use crate::egraph::typed_pilot::{
        CatEClassData, OwnershipBehavior, PilotOp, PilotSignature, ProvenanceSetId, TotalitySummary,
    };

    fn fixture() -> (
        StructureGraph,
        PilotExpr,
        PlanningSemanticContextFingerprint,
    ) {
        let mut structures = StructureGraph::new();
        let i64 = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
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
        let expression = PilotExpr::leaf(PilotOp::Identity, data);
        let context = PlanningSemanticContextFingerprint::new(
            &SelectedTarget::bootstrap_host(),
            EvidencePolicy::Bootstrap,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
        );
        (structures, expression, context)
    }

    /// Implements `impl:OPT-PLAN-CACHE-DETERMINISM-VALIDATOR`.
    /// Implements `impl:OPT-PLAN-CACHE-LOCAL-ID-VALIDATOR`.
    /// Requirements: `OPT-PLAN-CACHE-DETERMINISM-001`, `OPT-PLAN-CACHE-LOCAL-ID-001`.
    #[test]
    fn warm_cold_and_local_interning_are_deterministic() {
        let (structures, expression, context) = fixture();
        let fingerprint = fingerprint_structure(expression.data.signature.domain, &structures);
        let mut cache = PhysicalPlanningCaches::new(PlanningCacheMode::Enabled);
        let layout = TargetDataLayout::bootstrap_64();
        let cold = cache.prepare_candidate(&expression, fingerprint, &structures, &layout, context);
        let warm = cache.prepare_candidate(&expression, fingerprint, &structures, &layout, context);
        assert_eq!(
            cold.representations[0].fingerprint,
            warm.representations[0].fingerprint
        );
        assert_eq!(cold.representations[0].id, warm.representations[0].id);
        assert!(cold.telemetry.representation_misses > 0);
        assert!(warm.telemetry.representation_hits > 0);
    }

    /// Implements `impl:OPT-PLAN-CACHE-TARGET-ISOLATION-VALIDATOR`.
    /// Requirements: `OPT-PLAN-CACHE-TARGET-ISOLATION-001`.
    #[test]
    fn target_and_callable_protocol_keys_are_isolated() {
        let (_, _, context) = fixture();
        let different = PlanningSemanticContextFingerprint::new(
            &SelectedTarget::bootstrap_for_layout(TargetDataLayout {
                pointer_size: 4,
                pointer_alignment: 4,
                ..TargetDataLayout::bootstrap_64()
            })
            .unwrap(),
            EvidencePolicy::Bootstrap,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
        );
        assert_ne!(context.stable_fingerprint(), different.stable_fingerprint());
        let base = StableCandidateFingerprint([1; 4]);
        let left = CallableAbiCacheKey {
            domain: base,
            codomain: base,
            callable_protocol: Some(StableCandidateFingerprint([2; 4])),
            context: context.stable_fingerprint(),
        };
        let right = CallableAbiCacheKey {
            callable_protocol: Some(StableCandidateFingerprint([3; 4])),
            ..left
        };
        assert_ne!(left, right);
    }

    #[test]
    fn disabled_cache_preserves_plans_but_reports_only_misses() {
        let (structures, expression, context) = fixture();
        let fingerprint = fingerprint_structure(expression.data.signature.domain, &structures);
        let mut cache = PhysicalPlanningCaches::new(PlanningCacheMode::Disabled);
        let layout = TargetDataLayout::bootstrap_64();
        let first =
            cache.prepare_candidate(&expression, fingerprint, &structures, &layout, context);
        let second =
            cache.prepare_candidate(&expression, fingerprint, &structures, &layout, context);
        assert_eq!(
            first.representations[0].plan,
            second.representations[0].plan
        );
        assert_eq!(second.telemetry.representation_hits, 0);
        assert!(second.telemetry.representation_misses > 0);
    }

    #[test]
    fn candidate_order_does_not_change_cache_telemetry_or_local_plans() {
        let (structures, expression, context) = fixture();
        let layout = TargetDataLayout::bootstrap_64();
        let fingerprints = [
            StableCandidateFingerprint([11; 4]),
            StableCandidateFingerprint([22; 4]),
        ];
        let run = |order: [usize; 2]| {
            let mut cache = PhysicalPlanningCaches::new(PlanningCacheMode::Enabled);
            let mut plans = Vec::new();
            for index in order {
                let local = cache.prepare_candidate(
                    &expression,
                    fingerprints[index],
                    &structures,
                    &layout,
                    context,
                );
                plans.push(
                    local
                        .representations
                        .iter()
                        .map(|item| item.fingerprint)
                        .collect::<Vec<_>>(),
                );
            }
            (cache.telemetry(), plans)
        };
        let (forward_telemetry, forward_plans) = run([0, 1]);
        let (reverse_telemetry, reverse_plans) = run([1, 0]);
        assert_eq!(forward_telemetry, reverse_telemetry);
        assert_eq!(forward_plans, reverse_plans);
    }
}
