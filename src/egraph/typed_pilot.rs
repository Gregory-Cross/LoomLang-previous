//! Feature-gated, bounded typed equality-saturation pilot.
//!
//! This module deliberately accepts only already-settled categorical regions.
//! It contains no surface names, storage operations, runtime dictionaries, or
//! ownership instructions. Every public failure path returns the original
//! region unchanged.

use crate::compiler::evidence::EvidencePolicy;
use crate::compiler::primitive_semantics::{
    ConstantEvaluation, PrimitiveConstant, PrimitiveEvaluationContext, evaluate_primitive_constant,
};
use crate::pcg::ids::{EvidenceId, ModelId, StructureId};
use crate::pcg::primitive::PrimitiveId;
use egg::{Analysis, DidMerge, EGraph, Id, Language};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StablePilotCallableIdentity(pub [u64; 4]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PilotSignature {
    pub domain: StructureId,
    pub codomain: StructureId,
    pub callable_identity: Option<StablePilotCallableIdentity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EffectSummary {
    pub pure: bool,
    pub allocation_neutral: bool,
    pub dynamic_evidence: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TotalitySummary {
    Total,
    MayFailOrTrap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OwnershipBehavior {
    Neutral,
    Observed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProvenanceSetId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatEClassData {
    pub signature: PilotSignature,
    pub effects: EffectSummary,
    pub totality: TotalitySummary,
    pub ownership: OwnershipBehavior,
    pub constant: Option<PrimitiveConstant>,
    pub provenance: ProvenanceSetId,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PilotOp {
    Identity,
    Compose,
    Fanout,
    Fst,
    Snd,
    Unit,
    Inl,
    Inr,
    Case,
    Primitive {
        primitive: PrimitiveId,
        arity: u16,
    },
    Constant(PrimitiveConstant),
    PrimitiveApplication {
        primitive: PrimitiveId,
        model: Option<ModelId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatENode {
    pub op: PilotOp,
    pub data: CatEClassData,
    pub children: Vec<Id>,
}

impl Language for CatENode {
    fn matches(&self, other: &Self) -> bool {
        self.op == other.op
            && self.data == other.data
            && self.children.len() == other.children.len()
    }

    fn children(&self) -> &[Id] {
        &self.children
    }

    fn children_mut(&mut self) -> &mut [Id] {
        &mut self.children
    }
}

#[derive(Default)]
pub struct CatAnalysis;

impl Analysis<CatENode> for CatAnalysis {
    type Data = CatEClassData;

    fn make(_egraph: &EGraph<CatENode, Self>, enode: &CatENode) -> Self::Data {
        enode.data
    }

    fn merge(&mut self, to: &mut Self::Data, from: Self::Data) -> DidMerge {
        // Public unions reject incompatible data before calling egg. Reaching
        // this assertion means a rule bypassed the typed union firewall.
        assert!(
            semantically_compatible(*to, from),
            "incompatible typed e-class merge"
        );
        let old = *to;
        to.constant = match (to.constant, from.constant) {
            (Some(left), Some(right)) => {
                assert_eq!(left, right, "conflicting e-class constants");
                Some(left)
            }
            (constant @ Some(_), None) | (None, constant @ Some(_)) => constant,
            (None, None) => None,
        };
        DidMerge(*to != old, from != *to)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PilotExpr {
    pub op: PilotOp,
    pub data: CatEClassData,
    pub children: Vec<PilotExpr>,
}

impl PilotExpr {
    pub fn leaf(op: PilotOp, data: CatEClassData) -> Self {
        Self {
            op,
            data,
            children: Vec::new(),
        }
    }

    pub fn node(op: PilotOp, data: CatEClassData, children: Vec<Self>) -> Self {
        Self { op, data, children }
    }

    pub fn node_count(&self) -> usize {
        1 + self.children.iter().map(Self::node_count).sum::<usize>()
    }

    pub fn stable_hash(&self) -> u64 {
        let mut hasher = StableHasher::default();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

#[derive(Default)]
struct StableHasher(u64);

impl Hasher for StableHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        if self.0 == 0 {
            self.0 = 0xcbf29ce484222325;
        }
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedCatRegion {
    pub root: PilotExpr,
    pub recursive: bool,
}

impl ValidatedCatRegion {
    /// Implements `impl:OPT-EGRAPH-TYPING-VALIDATOR`.
    /// Requirements: `OPT-EGRAPH-TYPING-001`.
    pub fn validate(&self) -> Result<(), PilotError> {
        if self.recursive {
            return Err(PilotError::IneligibleRegion("recursive region"));
        }
        validate_expr(&self.root)
    }
}

fn validate_expr(expr: &PilotExpr) -> Result<(), PilotError> {
    if !expr.data.effects.pure {
        return Err(PilotError::IneligibleRegion("effectful region"));
    }
    if !expr.data.effects.allocation_neutral {
        return Err(PilotError::IneligibleRegion("allocation-changing region"));
    }
    if expr.data.effects.dynamic_evidence {
        return Err(PilotError::IneligibleRegion("dynamic evidence"));
    }
    if expr.data.totality != TotalitySummary::Total {
        return Err(PilotError::IneligibleRegion("partial or trapping region"));
    }
    if expr.data.ownership != OwnershipBehavior::Neutral {
        return Err(PilotError::IneligibleRegion("ownership-observing region"));
    }
    for child in &expr.children {
        validate_expr(child)?;
    }
    match (&expr.op, expr.children.as_slice()) {
        (PilotOp::Identity, []) if expr.data.signature.domain == expr.data.signature.codomain => {}
        (PilotOp::Compose, [outer, inner])
            if inner.data.signature.codomain == outer.data.signature.domain
                && expr.data.signature.domain == inner.data.signature.domain
                && expr.data.signature.codomain == outer.data.signature.codomain => {}
        (PilotOp::Fanout, [left, right])
            if left.data.signature.domain == right.data.signature.domain
                && expr.data.signature.domain == left.data.signature.domain => {}
        (PilotOp::Case, [left, right])
            if left.data.signature.codomain == right.data.signature.codomain
                && expr.data.signature.codomain == left.data.signature.codomain => {}
        (PilotOp::PrimitiveApplication { .. }, operands)
            if !operands.is_empty()
                && operands
                    .iter()
                    .all(|operand| operand.data.signature == expr.data.signature) => {}
        (PilotOp::Primitive { .. }, []) => {}
        (PilotOp::Constant(value), []) if expr.data.constant == Some(*value) => {}
        (PilotOp::Fst | PilotOp::Snd | PilotOp::Unit | PilotOp::Inl | PilotOp::Inr, []) => {}
        _ => return Err(PilotError::InvalidExpression("operator shape or signature")),
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PilotError {
    IneligibleRegion(&'static str),
    InvalidExpression(&'static str),
    IncompatibleEClassMerge {
        left: PilotSignature,
        right: PilotSignature,
    },
    LimitReached,
    CertificateReplayFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LawId {
    CategoryLeftIdentity,
    CategoryRightIdentity,
    ProductFstFanout,
    ProductSndFanout,
    ProductEta,
    CoproductLeftBeta,
    CoproductRightBeta,
    PrimitiveConstantEvaluation,
    MonoidLeftUnit,
    MonoidRightUnit,
    MonoidAssociativity,
    FunctorComposition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RewriteRuleId {
    ComposeIdentityLeft,
    ComposeIdentityRight,
    FstAfterFanout,
    SndAfterFanout,
    FanoutProjections,
    CaseAfterInl,
    CaseAfterInr,
    FoldPrimitiveConstant,
    ApplyMonoidLeftUnit,
    ApplyMonoidRightUnit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedRewriteCertificate {
    pub rule: RewriteRuleId,
    pub law: LawId,
    pub source: PilotExpr,
    pub target: PilotExpr,
    pub evidence: Vec<EvidenceId>,
}

/// Implements `impl:OPT-REWRITE-CERT`.
/// Requirements: `OPT-REWRITE-CERT-001`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptimizationCertificate {
    pub source: u64,
    pub target: u64,
    pub resource_failure_semantics:
        crate::compiler::operational_semantics::ResourceFailureSemantics,
    pub rewrites: Vec<AppliedRewriteCertificate>,
}

#[derive(Clone, Debug)]
pub struct MonoidUnitAuthorization {
    pub model: ModelId,
    pub evidence: EvidenceId,
    pub primitive: PrimitiveId,
    pub unit: PrimitiveConstant,
    pub accepted_policy: EvidencePolicy,
}

#[derive(Clone, Debug)]
pub struct OptimizationEvidenceContext {
    pub policy: EvidencePolicy,
    pub resource_failure_semantics:
        crate::compiler::operational_semantics::ResourceFailureSemantics,
    pub monoid_units: Vec<MonoidUnitAuthorization>,
}

impl Default for OptimizationEvidenceContext {
    fn default() -> Self {
        Self {
            policy: EvidencePolicy::Bootstrap,
            resource_failure_semantics:
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            monoid_units: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaturationLimits {
    pub iteration_limit: usize,
    pub node_limit: usize,
    pub node_growth_multiplier: usize,
    pub time_limit: Duration,
    pub memory_limit_bytes: usize,
}

impl Default for SaturationLimits {
    fn default() -> Self {
        Self {
            iteration_limit: 8,
            node_limit: 10_000,
            node_growth_multiplier: 4,
            time_limit: Duration::from_millis(50),
            memory_limit_bytes: 2 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExtractionCost {
    pub invalid: bool,
    pub allocation_count: u32,
    pub indirect_call_count: u32,
    pub branch_count: u32,
    pub primitive_cost: u64,
    pub node_count: u32,
    pub canonical_tiebreak: u64,
}

pub type SemanticExtractionCost = ExtractionCost;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableCategoricalHash(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateFrontierConfig {
    pub maximum_candidates: usize,
}

impl Default for CandidateFrontierConfig {
    fn default() -> Self {
        Self {
            maximum_candidates: 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoricalCandidate {
    pub stable_hash: StableCategoricalHash,
    pub expression: ValidatedCatRegion,
    pub semantic_cost: SemanticExtractionCost,
    pub certificate: OptimizationCertificate,
    pub provenance: ProvenanceSetId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoricalCandidateFrontier {
    pub original: CategoricalCandidate,
    pub alternatives: Vec<CategoricalCandidate>,
    pub generated_candidates: usize,
    pub peak_egraph_nodes: usize,
    pub peak_egraph_classes: usize,
    pub resource_limited: bool,
    pub elapsed: Duration,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotReport {
    pub original_nodes: usize,
    pub optimized_nodes: usize,
    pub peak_egraph_nodes: usize,
    pub peak_egraph_classes: usize,
    pub certificate_steps: usize,
    pub iterations: usize,
    pub elapsed: Duration,
    pub fell_back: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotOutcome {
    pub region: ValidatedCatRegion,
    pub certificate: OptimizationCertificate,
    pub report: PilotReport,
}

pub struct TypedEGraphPilot {
    pub limits: SaturationLimits,
    pub constants: PrimitiveEvaluationContext,
    pub evidence: OptimizationEvidenceContext,
}

impl TypedEGraphPilot {
    /// Implements `impl:OPT-CANDIDATE-FRONTIER`.
    /// Requirements: `OPT-CANDIDATE-FRONTIER-001`.
    /// Produces a bounded deterministic frontier of independently replayable
    /// candidates. Candidate zero is always the original expression. This is
    /// a local certified frontier under the pilot's current rules and limits;
    /// it is not claimed to be globally complete or globally optimal.
    pub fn candidate_frontier(
        &self,
        original: &ValidatedCatRegion,
        config: CandidateFrontierConfig,
    ) -> CategoricalCandidateFrontier {
        let start = Instant::now();
        let maximum_candidates = config.maximum_candidates.clamp(1, 4);
        let original_candidate = categorical_candidate(
            original,
            OptimizationCertificate {
                source: original.root.stable_hash(),
                target: original.root.stable_hash(),
                resource_failure_semantics: self.evidence.resource_failure_semantics,
                rewrites: Vec::new(),
            },
        );
        let original_nodes = original.root.node_count();
        if original.validate().is_err()
            || self.exceeds_limits(original_nodes, original_nodes, start)
        {
            return CategoricalCandidateFrontier {
                original: original_candidate,
                alternatives: Vec::new(),
                generated_candidates: 1,
                peak_egraph_nodes: 0,
                peak_egraph_classes: 0,
                resource_limited: true,
                elapsed: start.elapsed(),
            };
        }

        let mut discovered = BTreeMap::new();
        discovered.insert(original_candidate.stable_hash, original_candidate.clone());
        let mut queue = VecDeque::from([original_candidate.clone()]);
        let mut egraph = EGraph::<CatENode, CatAnalysis>::default();
        let original_eclass = add_expr(&mut egraph, &original.root);
        let mut peak_egraph_nodes = egraph.total_number_of_nodes();
        let mut peak_egraph_classes = egraph.number_of_classes();
        let mut expansions = 0usize;
        let mut resource_limited = false;

        while let Some(candidate) = queue.pop_front() {
            if candidate.certificate.rewrites.len() >= self.limits.iteration_limit {
                continue;
            }
            if self.exceeds_limits(
                original_nodes,
                candidate.expression.root.node_count(),
                start,
            ) || discovered.len() >= self.limits.node_limit
                || egraph.total_number_of_nodes() >= self.limits.node_limit
                || egraph
                    .total_number_of_nodes()
                    .saturating_mul(std::mem::size_of::<CatENode>())
                    > self.limits.memory_limit_bytes
            {
                resource_limited = true;
                break;
            }
            let alternatives = rewrite_alternatives_once(&candidate.expression.root, self);
            expansions = expansions.saturating_add(alternatives.len());
            for (expression, step) in alternatives {
                if self.exceeds_limits(original_nodes, expression.node_count(), start) {
                    resource_limited = true;
                    break;
                }
                let mut rewrites = candidate.certificate.rewrites.clone();
                rewrites.push(step);
                let certificate = OptimizationCertificate {
                    source: original.root.stable_hash(),
                    target: expression.stable_hash(),
                    resource_failure_semantics: self.evidence.resource_failure_semantics,
                    rewrites,
                };
                let region = ValidatedCatRegion {
                    root: expression,
                    recursive: false,
                };
                if replay_certificate(original, &certificate, self).as_ref() != Ok(&region) {
                    continue;
                }
                let candidate = categorical_candidate(&region, certificate);
                if discovered.contains_key(&candidate.stable_hash) {
                    continue;
                }
                let candidate_eclass = add_expr(&mut egraph, &candidate.expression.root);
                if try_union_typed(&mut egraph, original_eclass, candidate_eclass).is_err() {
                    continue;
                }
                egraph.rebuild();
                peak_egraph_nodes = peak_egraph_nodes.max(egraph.total_number_of_nodes());
                peak_egraph_classes = peak_egraph_classes.max(egraph.number_of_classes());
                discovered.insert(candidate.stable_hash, candidate.clone());
                queue.push_back(candidate);
            }
            if resource_limited {
                break;
            }
        }

        if resource_limited {
            return CategoricalCandidateFrontier {
                original: original_candidate,
                alternatives: Vec::new(),
                generated_candidates: discovered.len().max(expansions),
                peak_egraph_nodes,
                peak_egraph_classes,
                resource_limited: true,
                elapsed: start.elapsed(),
            };
        }

        let mut alternatives = discovered
            .into_values()
            .filter(|candidate| candidate.stable_hash != original_candidate.stable_hash)
            .collect::<Vec<_>>();
        alternatives.sort_by_key(|candidate| (candidate.semantic_cost, candidate.stable_hash));
        alternatives.truncate(maximum_candidates.saturating_sub(1));
        let frontier = CategoricalCandidateFrontier {
            original: original_candidate,
            alternatives,
            generated_candidates: expansions.saturating_add(1),
            peak_egraph_nodes,
            peak_egraph_classes,
            resource_limited: false,
            elapsed: start.elapsed(),
        };
        if validate_candidate_frontier(original, &frontier, self, maximum_candidates).is_err() {
            return CategoricalCandidateFrontier {
                original: categorical_candidate(
                    original,
                    OptimizationCertificate {
                        source: original.root.stable_hash(),
                        target: original.root.stable_hash(),
                        resource_failure_semantics: self.evidence.resource_failure_semantics,
                        rewrites: Vec::new(),
                    },
                ),
                alternatives: Vec::new(),
                generated_candidates: frontier.generated_candidates,
                peak_egraph_nodes: frontier.peak_egraph_nodes,
                peak_egraph_classes: frontier.peak_egraph_classes,
                resource_limited: true,
                elapsed: start.elapsed(),
            };
        }
        frontier
    }

    pub fn optimize(&self, original: &ValidatedCatRegion) -> PilotOutcome {
        let start = Instant::now();
        let original_nodes = original.root.node_count();
        if original.validate().is_err()
            || self.exceeds_limits(original_nodes, original_nodes, start)
        {
            return fallback(
                original,
                original_nodes,
                start.elapsed(),
                0,
                0,
                0,
                self.evidence.resource_failure_semantics,
            );
        }

        let mut egraph = EGraph::<CatENode, CatAnalysis>::default();
        let mut current = original.root.clone();
        let mut current_id = add_expr(&mut egraph, &current);
        let mut peak_egraph_nodes = egraph.total_number_of_nodes();
        let mut peak_egraph_classes = egraph.number_of_classes();
        let mut certificates = Vec::new();
        let mut iterations = 0;

        while iterations < self.limits.iteration_limit {
            if self.exceeds_limits(original_nodes, current.node_count(), start) {
                return fallback(
                    original,
                    original_nodes,
                    start.elapsed(),
                    peak_egraph_nodes,
                    peak_egraph_classes,
                    iterations,
                    self.evidence.resource_failure_semantics,
                );
            }
            let Some((next, mut steps)) = rewrite_once(&current, self) else {
                break;
            };
            if validate_expr(&next).is_err()
                || self.exceeds_limits(original_nodes, next.node_count(), start)
            {
                return fallback(
                    original,
                    original_nodes,
                    start.elapsed(),
                    peak_egraph_nodes,
                    peak_egraph_classes,
                    iterations,
                    self.evidence.resource_failure_semantics,
                );
            }
            if extraction_cost(&next) >= extraction_cost(&current) {
                break;
            }
            let next_id = add_expr(&mut egraph, &next);
            if try_union_typed(&mut egraph, current_id, next_id).is_err() {
                return fallback(
                    original,
                    original_nodes,
                    start.elapsed(),
                    peak_egraph_nodes,
                    peak_egraph_classes,
                    iterations,
                    self.evidence.resource_failure_semantics,
                );
            }
            egraph.rebuild();
            peak_egraph_nodes = peak_egraph_nodes.max(egraph.total_number_of_nodes());
            peak_egraph_classes = peak_egraph_classes.max(egraph.number_of_classes());
            certificates.append(&mut steps);
            current = next;
            current_id = next_id;
            iterations += 1;
        }

        let region = ValidatedCatRegion {
            root: current,
            recursive: false,
        };
        let certificate = OptimizationCertificate {
            source: original.root.stable_hash(),
            target: region.root.stable_hash(),
            resource_failure_semantics: self.evidence.resource_failure_semantics,
            rewrites: certificates,
        };
        if replay_certificate(original, &certificate, self).as_ref() != Ok(&region) {
            return fallback(
                original,
                original_nodes,
                start.elapsed(),
                peak_egraph_nodes,
                peak_egraph_classes,
                iterations,
                self.evidence.resource_failure_semantics,
            );
        }
        PilotOutcome {
            report: PilotReport {
                original_nodes,
                optimized_nodes: region.root.node_count(),
                peak_egraph_nodes,
                peak_egraph_classes,
                certificate_steps: certificate.rewrites.len(),
                iterations,
                elapsed: start.elapsed(),
                fell_back: false,
            },
            region,
            certificate,
        }
    }

    fn exceeds_limits(&self, original: usize, current: usize, start: Instant) -> bool {
        current > self.limits.node_limit
            || current > original.saturating_mul(self.limits.node_growth_multiplier)
            || current.saturating_mul(std::mem::size_of::<CatENode>())
                > self.limits.memory_limit_bytes
            || start.elapsed() > self.limits.time_limit
    }
}

/// Implements `impl:OPT-CANDIDATE-FRONTIER-VALIDATOR`.
/// Requirements: `OPT-CANDIDATE-FRONTIER-001`.
fn validate_candidate_frontier(
    original: &ValidatedCatRegion,
    frontier: &CategoricalCandidateFrontier,
    pilot: &TypedEGraphPilot,
    maximum_candidates: usize,
) -> Result<(), PilotError> {
    if frontier.original.expression != *original
        || frontier.original.certificate.rewrites.len() != 0
        || frontier.alternatives.len().saturating_add(1) > maximum_candidates.min(4)
    {
        return Err(PilotError::InvalidExpression("invalid candidate frontier"));
    }
    let mut hashes = BTreeSet::from([frontier.original.stable_hash]);
    let mut previous = None;
    for candidate in &frontier.alternatives {
        if candidate.expression.root.data.signature != original.root.data.signature
            || !hashes.insert(candidate.stable_hash)
            || replay_certificate(original, &candidate.certificate, pilot).as_ref()
                != Ok(&candidate.expression)
        {
            return Err(PilotError::CertificateReplayFailed);
        }
        let key = (candidate.semantic_cost, candidate.stable_hash);
        if previous.is_some_and(|previous| previous > key) {
            return Err(PilotError::InvalidExpression(
                "nondeterministic candidate frontier order",
            ));
        }
        previous = Some(key);
    }
    Ok(())
}

fn categorical_candidate(
    expression: &ValidatedCatRegion,
    certificate: OptimizationCertificate,
) -> CategoricalCandidate {
    CategoricalCandidate {
        stable_hash: StableCategoricalHash(expression.root.stable_hash()),
        expression: expression.clone(),
        semantic_cost: extraction_cost(&expression.root),
        certificate,
        provenance: expression.root.data.provenance,
    }
}

fn fallback(
    original: &ValidatedCatRegion,
    nodes: usize,
    elapsed: Duration,
    peak_egraph_nodes: usize,
    peak_egraph_classes: usize,
    iterations: usize,
    resource_failure_semantics: crate::compiler::operational_semantics::ResourceFailureSemantics,
) -> PilotOutcome {
    PilotOutcome {
        region: original.clone(),
        certificate: OptimizationCertificate {
            source: original.root.stable_hash(),
            target: original.root.stable_hash(),
            resource_failure_semantics,
            rewrites: Vec::new(),
        },
        report: PilotReport {
            original_nodes: nodes,
            optimized_nodes: nodes,
            peak_egraph_nodes,
            peak_egraph_classes,
            certificate_steps: 0,
            iterations,
            elapsed,
            fell_back: true,
        },
    }
}

fn add_expr(egraph: &mut EGraph<CatENode, CatAnalysis>, expr: &PilotExpr) -> Id {
    let children = expr
        .children
        .iter()
        .map(|child| add_expr(egraph, child))
        .collect();
    egraph.add(CatENode {
        op: expr.op.clone(),
        data: expr.data,
        children,
    })
}

/// Implements `impl:OPT-EGRAPH-TYPED-MERGE`.
/// Requirements: `OPT-EGRAPH-TYPING-001`.
fn try_union_typed(
    egraph: &mut EGraph<CatENode, CatAnalysis>,
    left: Id,
    right: Id,
) -> Result<(), PilotError> {
    let left_data = egraph[egraph.find(left)].data;
    let right_data = egraph[egraph.find(right)].data;
    if !semantically_compatible(left_data, right_data)
        || matches!((left_data.constant, right_data.constant), (Some(left), Some(right)) if left != right)
    {
        return Err(PilotError::IncompatibleEClassMerge {
            left: left_data.signature,
            right: right_data.signature,
        });
    }
    egraph.union(left, right);
    Ok(())
}

fn semantically_compatible(left: CatEClassData, right: CatEClassData) -> bool {
    left.signature == right.signature
        && left.effects == right.effects
        && left.totality == right.totality
        && left.ownership == right.ownership
}

fn rewrite_once(
    expr: &PilotExpr,
    pilot: &TypedEGraphPilot,
) -> Option<(PilotExpr, Vec<AppliedRewriteCertificate>)> {
    let mut rewritten = expr.clone();
    let mut certificates = Vec::new();
    for (index, child) in expr.children.iter().enumerate() {
        if let Some((next, mut child_certificates)) = rewrite_once(child, pilot) {
            rewritten.children[index] = next;
            certificates.append(&mut child_certificates);
        }
    }
    if rewritten != *expr {
        return Some((rewritten, certificates));
    }
    apply_root_rule(expr, pilot).map(|certificate| (certificate.target.clone(), vec![certificate]))
}

fn rewrite_alternatives_once(
    expr: &PilotExpr,
    pilot: &TypedEGraphPilot,
) -> Vec<(PilotExpr, AppliedRewriteCertificate)> {
    let mut alternatives = Vec::new();
    if let Some(certificate) = apply_root_rule(expr, pilot) {
        alternatives.push((certificate.target.clone(), certificate));
    }
    for (child_index, child) in expr.children.iter().enumerate() {
        for (replacement, certificate) in rewrite_alternatives_once(child, pilot) {
            let mut expression = expr.clone();
            expression.children[child_index] = replacement;
            if validate_expr(&expression).is_ok() {
                alternatives.push((expression, certificate));
            }
        }
    }
    alternatives.sort_by_key(|(expression, certificate)| {
        (
            extraction_cost(expression),
            expression.stable_hash(),
            certificate.rule,
        )
    });
    alternatives.dedup_by_key(|(expression, _)| expression.stable_hash());
    alternatives
}

/// Implements `impl:OPT-REWRITE-AUTH`.
/// Requirements: `OPT-REWRITE-AUTH-001`.
fn apply_root_rule(
    expr: &PilotExpr,
    pilot: &TypedEGraphPilot,
) -> Option<AppliedRewriteCertificate> {
    let structural = match (&expr.op, expr.children.as_slice()) {
        (PilotOp::Compose, [outer, inner]) if outer.op == PilotOp::Identity => Some((
            RewriteRuleId::ComposeIdentityLeft,
            LawId::CategoryLeftIdentity,
            inner.clone(),
        )),
        (PilotOp::Compose, [outer, inner]) if inner.op == PilotOp::Identity => Some((
            RewriteRuleId::ComposeIdentityRight,
            LawId::CategoryRightIdentity,
            outer.clone(),
        )),
        (PilotOp::Compose, [outer, inner])
            if outer.op == PilotOp::Fst && inner.op == PilotOp::Fanout =>
        {
            inner.children.first().cloned().map(|target| {
                (
                    RewriteRuleId::FstAfterFanout,
                    LawId::ProductFstFanout,
                    target,
                )
            })
        }
        (PilotOp::Compose, [outer, inner])
            if outer.op == PilotOp::Snd && inner.op == PilotOp::Fanout =>
        {
            inner.children.get(1).cloned().map(|target| {
                (
                    RewriteRuleId::SndAfterFanout,
                    LawId::ProductSndFanout,
                    target,
                )
            })
        }
        (PilotOp::Fanout, [left, right])
            if left.op == PilotOp::Fst
                && right.op == PilotOp::Snd
                && expr.data.signature.domain == expr.data.signature.codomain =>
        {
            Some((
                RewriteRuleId::FanoutProjections,
                LawId::ProductEta,
                PilotExpr::leaf(PilotOp::Identity, expr.data),
            ))
        }
        (PilotOp::Compose, [outer, _]) if outer.op == PilotOp::Case => {
            match outer.children.as_slice() {
                [left, _] if expr.children[1].op == PilotOp::Inl => Some((
                    RewriteRuleId::CaseAfterInl,
                    LawId::CoproductLeftBeta,
                    left.clone(),
                )),
                [_, right] if expr.children[1].op == PilotOp::Inr => Some((
                    RewriteRuleId::CaseAfterInr,
                    LawId::CoproductRightBeta,
                    right.clone(),
                )),
                _ => None,
            }
        }
        _ => None,
    };
    if let Some((rule, law, target)) = structural {
        if semantically_compatible(target.data, expr.data) {
            return Some(certificate(rule, law, expr, target, Vec::new()));
        }
    }

    let PilotOp::PrimitiveApplication { primitive, model } = expr.op else {
        return None;
    };
    let constants = expr
        .children
        .iter()
        .map(|child| child.data.constant)
        .collect::<Vec<_>>();
    if constants.iter().all(Option::is_some) {
        if let ConstantEvaluation::Value(value) =
            evaluate_primitive_constant(primitive, &constants, &pilot.constants)
        {
            let mut data = expr.data;
            data.constant = Some(value);
            return Some(certificate(
                RewriteRuleId::FoldPrimitiveConstant,
                LawId::PrimitiveConstantEvaluation,
                expr,
                PilotExpr::leaf(PilotOp::Constant(value), data),
                Vec::new(),
            ));
        }
    }

    let authorization = pilot.evidence.monoid_units.iter().find(|authorization| {
        model == Some(authorization.model) && primitive == authorization.primitive
    })?;
    if pilot.evidence.policy != authorization.accepted_policy {
        return None;
    }
    if expr.children.len() == 2 {
        if expr.children[0].data.constant == Some(authorization.unit)
            && semantically_compatible(expr.children[1].data, expr.data)
        {
            return Some(certificate(
                RewriteRuleId::ApplyMonoidLeftUnit,
                LawId::MonoidLeftUnit,
                expr,
                expr.children[1].clone(),
                vec![authorization.evidence],
            ));
        }
        if expr.children[1].data.constant == Some(authorization.unit)
            && semantically_compatible(expr.children[0].data, expr.data)
        {
            return Some(certificate(
                RewriteRuleId::ApplyMonoidRightUnit,
                LawId::MonoidRightUnit,
                expr,
                expr.children[0].clone(),
                vec![authorization.evidence],
            ));
        }
    }
    None
}

fn certificate(
    rule: RewriteRuleId,
    law: LawId,
    source: &PilotExpr,
    target: PilotExpr,
    evidence: Vec<EvidenceId>,
) -> AppliedRewriteCertificate {
    AppliedRewriteCertificate {
        rule,
        law,
        source: source.clone(),
        target,
        evidence,
    }
}

pub fn replay_certificate(
    source: &ValidatedCatRegion,
    certificate: &OptimizationCertificate,
    pilot: &TypedEGraphPilot,
) -> Result<ValidatedCatRegion, PilotError> {
    if source.root.stable_hash() != certificate.source
        || certificate.resource_failure_semantics != pilot.evidence.resource_failure_semantics
    {
        return Err(PilotError::CertificateReplayFailed);
    }
    let mut current = source.root.clone();
    for applied in &certificate.rewrites {
        if current == applied.source {
            verify_applied_rewrite(applied, pilot)?;
            current = applied.target.clone();
        } else {
            current = replace_certified_subexpression(&current, applied, pilot)?;
        }
    }
    if current.stable_hash() != certificate.target {
        return Err(PilotError::CertificateReplayFailed);
    }
    let result = ValidatedCatRegion {
        root: current,
        recursive: false,
    };
    result.validate()?;
    Ok(result)
}

/// Implements `impl:OPT-REWRITE-CERT-CHECKER`.
/// Requirements: `OPT-REWRITE-CERT-001`.
///
/// Replay-only certificate boundary used by the live compiler integration.
/// It does not run saturation, extraction, or the optimizer's rule dispatcher.
pub struct RewriteCertificateChecker<'a> {
    pub pilot: &'a TypedEGraphPilot,
}

impl RewriteCertificateChecker<'_> {
    pub fn verify(
        &self,
        source: &ValidatedCatRegion,
        certificate: &OptimizationCertificate,
    ) -> Result<ValidatedCatRegion, PilotError> {
        replay_certificate(source, certificate, self.pilot)
    }
}

fn replace_certified_subexpression(
    current: &PilotExpr,
    applied: &AppliedRewriteCertificate,
    pilot: &TypedEGraphPilot,
) -> Result<PilotExpr, PilotError> {
    if current == &applied.source {
        verify_applied_rewrite(applied, pilot)?;
        return Ok(applied.target.clone());
    }
    for (index, child) in current.children.iter().enumerate() {
        if contains_expr(child, &applied.source) {
            let mut result = current.clone();
            result.children[index] = replace_certified_subexpression(child, applied, pilot)?;
            return Ok(result);
        }
    }
    Err(PilotError::CertificateReplayFailed)
}

fn verify_applied_rewrite(
    applied: &AppliedRewriteCertificate,
    pilot: &TypedEGraphPilot,
) -> Result<(), PilotError> {
    let source = &applied.source;
    let target = &applied.target;
    if !semantically_compatible(source.data, target.data) {
        return Err(PilotError::CertificateReplayFailed);
    }

    let structurally_valid = match (applied.rule, applied.law) {
        (RewriteRuleId::ComposeIdentityLeft, LawId::CategoryLeftIdentity) => {
            matches!((&source.op, source.children.as_slice()),
                (PilotOp::Compose, [outer, inner])
                    if outer.op == PilotOp::Identity && target == inner)
        }
        (RewriteRuleId::ComposeIdentityRight, LawId::CategoryRightIdentity) => {
            matches!((&source.op, source.children.as_slice()),
                (PilotOp::Compose, [outer, inner])
                    if inner.op == PilotOp::Identity && target == outer)
        }
        (RewriteRuleId::FstAfterFanout, LawId::ProductFstFanout) => {
            matches!((&source.op, source.children.as_slice()),
                (PilotOp::Compose, [outer, inner])
                    if outer.op == PilotOp::Fst
                        && inner.op == PilotOp::Fanout
                        && inner.children.first() == Some(target))
        }
        (RewriteRuleId::SndAfterFanout, LawId::ProductSndFanout) => {
            matches!((&source.op, source.children.as_slice()),
                (PilotOp::Compose, [outer, inner])
                    if outer.op == PilotOp::Snd
                        && inner.op == PilotOp::Fanout
                        && inner.children.get(1) == Some(target))
        }
        (RewriteRuleId::FanoutProjections, LawId::ProductEta) => {
            matches!((&source.op, source.children.as_slice(), &target.op, target.children.as_slice()),
                (PilotOp::Fanout, [left, right], PilotOp::Identity, [])
                    if left.op == PilotOp::Fst
                        && right.op == PilotOp::Snd
                        && source.data.signature.domain == source.data.signature.codomain)
        }
        (RewriteRuleId::CaseAfterInl, LawId::CoproductLeftBeta) => {
            matches!((&source.op, source.children.as_slice()),
                (PilotOp::Compose, [outer, injection])
                    if outer.op == PilotOp::Case
                        && injection.op == PilotOp::Inl
                        && outer.children.first() == Some(target))
        }
        (RewriteRuleId::CaseAfterInr, LawId::CoproductRightBeta) => {
            matches!((&source.op, source.children.as_slice()),
                (PilotOp::Compose, [outer, injection])
                    if outer.op == PilotOp::Case
                        && injection.op == PilotOp::Inr
                        && outer.children.get(1) == Some(target))
        }
        (RewriteRuleId::FoldPrimitiveConstant, LawId::PrimitiveConstantEvaluation) => {
            let PilotOp::PrimitiveApplication { primitive, .. } = source.op else {
                return Err(PilotError::CertificateReplayFailed);
            };
            let Some(constants) = source
                .children
                .iter()
                .map(|child| child.data.constant)
                .collect::<Option<Vec<_>>>()
            else {
                return Err(PilotError::CertificateReplayFailed);
            };
            let constants = constants.into_iter().map(Some).collect::<Vec<_>>();
            matches!(
                evaluate_primitive_constant(primitive, &constants, &pilot.constants),
                ConstantEvaluation::Value(value)
                    if target.op == PilotOp::Constant(value)
                        && target.children.is_empty()
                        && target.data.constant == Some(value)
            )
        }
        (RewriteRuleId::ApplyMonoidLeftUnit, LawId::MonoidLeftUnit)
        | (RewriteRuleId::ApplyMonoidRightUnit, LawId::MonoidRightUnit) => {
            verify_monoid_unit_rewrite(applied, pilot)
        }
        _ => false,
    };

    if !structurally_valid
        || (!matches!(
            applied.rule,
            RewriteRuleId::ApplyMonoidLeftUnit | RewriteRuleId::ApplyMonoidRightUnit
        ) && !applied.evidence.is_empty())
    {
        return Err(PilotError::CertificateReplayFailed);
    }
    Ok(())
}

/// Implements `impl:OPT-REWRITE-AUTH-VALIDATOR`.
/// Requirements: `OPT-REWRITE-AUTH-001`.
fn verify_monoid_unit_rewrite(
    applied: &AppliedRewriteCertificate,
    pilot: &TypedEGraphPilot,
) -> bool {
    let PilotOp::PrimitiveApplication { primitive, model } = applied.source.op else {
        return false;
    };
    let [left, right] = applied.source.children.as_slice() else {
        return false;
    };
    let Some(authorization) = pilot.evidence.monoid_units.iter().find(|authorization| {
        model == Some(authorization.model)
            && primitive == authorization.primitive
            && pilot.evidence.policy == authorization.accepted_policy
            && applied.evidence.as_slice() == [authorization.evidence]
    }) else {
        return false;
    };
    match applied.rule {
        RewriteRuleId::ApplyMonoidLeftUnit => {
            left.data.constant == Some(authorization.unit) && &applied.target == right
        }
        RewriteRuleId::ApplyMonoidRightUnit => {
            right.data.constant == Some(authorization.unit) && &applied.target == left
        }
        _ => false,
    }
}

fn contains_expr(haystack: &PilotExpr, needle: &PilotExpr) -> bool {
    haystack == needle
        || haystack
            .children
            .iter()
            .any(|child| contains_expr(child, needle))
}

pub fn extraction_cost(expr: &PilotExpr) -> ExtractionCost {
    let branch_count = matches!(expr.op, PilotOp::Case) as u32;
    let primitive_cost = matches!(
        expr.op,
        PilotOp::Primitive { .. } | PilotOp::PrimitiveApplication { .. }
    ) as u64;
    let children = expr
        .children
        .iter()
        .map(extraction_cost)
        .collect::<Vec<_>>();
    ExtractionCost {
        invalid: false,
        allocation_count: 0,
        indirect_call_count: 0,
        branch_count: branch_count + children.iter().map(|cost| cost.branch_count).sum::<u32>(),
        primitive_cost: primitive_cost
            + children.iter().map(|cost| cost.primitive_cost).sum::<u64>(),
        node_count: 1 + children.iter().map(|cost| cost.node_count).sum::<u32>(),
        canonical_tiebreak: expr.stable_hash(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PilotValue {
    I64(i64),
    Bool(bool),
    Pair(Box<PilotValue>, Box<PilotValue>),
    Left(Box<PilotValue>),
    Right(Box<PilotValue>),
    Unit,
}

/// Denotational interpreter for the pilot's admitted categorical language.
pub fn interpret_region(
    expression: &PilotExpr,
    input: PilotValue,
    context: &PrimitiveEvaluationContext,
) -> Result<PilotValue, PilotError> {
    match (&expression.op, expression.children.as_slice()) {
        (PilotOp::Identity, []) => Ok(input),
        (PilotOp::Compose, [outer, inner]) => {
            let intermediate = interpret_region(inner, input, context)?;
            interpret_region(outer, intermediate, context)
        }
        (PilotOp::Fanout, [left, right]) => Ok(PilotValue::Pair(
            Box::new(interpret_region(left, input.clone(), context)?),
            Box::new(interpret_region(right, input, context)?),
        )),
        (PilotOp::Fst, []) => match input {
            PilotValue::Pair(left, _) => Ok(*left),
            _ => Err(PilotError::InvalidExpression("fst input")),
        },
        (PilotOp::Snd, []) => match input {
            PilotValue::Pair(_, right) => Ok(*right),
            _ => Err(PilotError::InvalidExpression("snd input")),
        },
        (PilotOp::Unit, []) => Ok(PilotValue::Unit),
        (PilotOp::Inl, []) => Ok(PilotValue::Left(Box::new(input))),
        (PilotOp::Inr, []) => Ok(PilotValue::Right(Box::new(input))),
        (PilotOp::Case, [left, right]) => match input {
            PilotValue::Left(value) => interpret_region(left, *value, context),
            PilotValue::Right(value) => interpret_region(right, *value, context),
            _ => Err(PilotError::InvalidExpression("case input")),
        },
        (PilotOp::Primitive { primitive, .. }, []) => {
            let operands = pilot_value_operands(input)?;
            evaluation_to_pilot_value(evaluate_primitive_constant(*primitive, &operands, context))
        }
        (PilotOp::Constant(value), []) => primitive_to_pilot_value(*value),
        (PilotOp::PrimitiveApplication { primitive, .. }, operands) => {
            let values = operands
                .iter()
                .map(|operand| interpret_region(operand, input.clone(), context))
                .collect::<Result<Vec<_>, _>>()?;
            let constants = values
                .into_iter()
                .map(pilot_value_to_primitive)
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            evaluation_to_pilot_value(evaluate_primitive_constant(*primitive, &constants, context))
        }
        _ => Err(PilotError::InvalidExpression("interpreter shape")),
    }
}

fn pilot_value_operands(input: PilotValue) -> Result<Vec<Option<PrimitiveConstant>>, PilotError> {
    let values = match input {
        PilotValue::Pair(left, right) => vec![*left, *right],
        value => vec![value],
    };
    values
        .into_iter()
        .map(pilot_value_to_primitive)
        .map(|result| result.map(Some))
        .collect()
}

fn pilot_value_to_primitive(value: PilotValue) -> Result<PrimitiveConstant, PilotError> {
    match value {
        PilotValue::I64(value) => Ok(PrimitiveConstant::I64(value)),
        PilotValue::Bool(value) => Ok(PrimitiveConstant::Bool(value)),
        _ => Err(PilotError::InvalidExpression("primitive operand")),
    }
}

fn primitive_to_pilot_value(value: PrimitiveConstant) -> Result<PilotValue, PilotError> {
    Ok(match value {
        PrimitiveConstant::I64(value) => PilotValue::I64(value),
        PrimitiveConstant::Bool(value) => PilotValue::Bool(value),
    })
}

fn evaluation_to_pilot_value(evaluation: ConstantEvaluation) -> Result<PilotValue, PilotError> {
    match evaluation {
        ConstantEvaluation::Value(value) => primitive_to_pilot_value(value),
        ConstantEvaluation::KnownFailure(_) => Err(PilotError::InvalidExpression(
            "unexpected admitted primitive failure",
        )),
        ConstantEvaluation::NotConstant | ConstantEvaluation::Unsupported => Err(
            PilotError::InvalidExpression("unsupported primitive evaluation"),
        ),
    }
}

pub fn eclass_signatures(
    region: &ValidatedCatRegion,
) -> Result<BTreeSet<PilotSignature>, PilotError> {
    region.validate()?;
    let mut egraph = EGraph::<CatENode, CatAnalysis>::default();
    add_expr(&mut egraph, &region.root);
    Ok(egraph.classes().map(|class| class.data.signature).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::target_layout::TargetLayoutFingerprint;
    use cranelift_entity::EntityRef;

    fn signature(domain: u32, codomain: u32) -> PilotSignature {
        PilotSignature {
            domain: StructureId::new(domain as usize),
            codomain: StructureId::new(codomain as usize),
            callable_identity: None,
        }
    }

    fn data(signature: PilotSignature) -> CatEClassData {
        CatEClassData {
            signature,
            effects: EffectSummary {
                pure: true,
                allocation_neutral: true,
                dynamic_evidence: false,
            },
            totality: TotalitySummary::Total,
            ownership: OwnershipBehavior::Neutral,
            constant: None,
            provenance: ProvenanceSetId(0),
        }
    }

    fn leaf(op: PilotOp, signature: PilotSignature) -> PilotExpr {
        PilotExpr::leaf(op, data(signature))
    }

    fn pilot() -> TypedEGraphPilot {
        TypedEGraphPilot {
            limits: SaturationLimits::default(),
            constants: PrimitiveEvaluationContext {
                target: TargetLayoutFingerprint(1),
                integer_semantics: crate::compiler::primitive_semantics::IntegerSemantics::ExactI64,
                float_semantics: crate::compiler::primitive_semantics::FloatSemantics::Unsupported,
            },
            evidence: OptimizationEvidenceContext::default(),
        }
    }

    #[test]
    fn three_structural_regions_shrink_deterministically() {
        let f = leaf(PilotOp::Fst, signature(1, 2));
        let identity = leaf(PilotOp::Identity, signature(2, 2));
        let composition = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::Compose,
                data(signature(1, 2)),
                vec![identity, f.clone()],
            ),
            recursive: false,
        };

        let g = leaf(PilotOp::Snd, signature(1, 3));
        let fanout = PilotExpr::node(PilotOp::Fanout, data(signature(1, 4)), vec![f.clone(), g]);
        let projection = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::Compose,
                data(signature(1, 2)),
                vec![leaf(PilotOp::Fst, signature(4, 2)), fanout],
            ),
            recursive: false,
        };

        let left = leaf(PilotOp::Fst, signature(5, 2));
        let right = leaf(PilotOp::Snd, signature(6, 2));
        let case = PilotExpr::node(
            PilotOp::Case,
            data(signature(7, 2)),
            vec![left.clone(), right],
        );
        let coproduct = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::Compose,
                data(signature(5, 2)),
                vec![case, leaf(PilotOp::Inl, signature(5, 7))],
            ),
            recursive: false,
        };

        for (index, region) in [composition, projection, coproduct].into_iter().enumerate() {
            let first = pilot().optimize(&region);
            let second = pilot().optimize(&region);
            assert!(!first.report.fell_back, "region {index} fell back");
            assert!(first.report.optimized_nodes < first.report.original_nodes);
            assert!(first.report.peak_egraph_nodes >= first.report.original_nodes);
            assert!(first.report.peak_egraph_classes > 0);
            assert_eq!(
                first.report.certificate_steps,
                first.certificate.rewrites.len()
            );
            assert!(first.report.certificate_steps > 0);
            assert_eq!(first.region, second.region);
            assert_eq!(first.certificate, second.certificate);
        }
    }

    #[test]
    fn certified_frontier_contains_original_and_three_deterministic_alternatives() {
        let left = PilotExpr::node(
            PilotOp::Compose,
            data(signature(1, 2)),
            vec![
                leaf(PilotOp::Identity, signature(2, 2)),
                leaf(PilotOp::Fst, signature(1, 2)),
            ],
        );
        let right = PilotExpr::node(
            PilotOp::Compose,
            data(signature(1, 3)),
            vec![
                leaf(PilotOp::Identity, signature(3, 3)),
                leaf(PilotOp::Snd, signature(1, 3)),
            ],
        );
        let region = ValidatedCatRegion {
            root: PilotExpr::node(PilotOp::Fanout, data(signature(1, 4)), vec![left, right]),
            recursive: false,
        };
        let configured = pilot();
        let first = configured.candidate_frontier(&region, CandidateFrontierConfig::default());
        let second = configured.candidate_frontier(&region, CandidateFrontierConfig::default());

        assert_eq!(first.original, second.original);
        assert_eq!(first.alternatives, second.alternatives);
        assert_eq!(first.generated_candidates, second.generated_candidates);
        assert_eq!(first.resource_limited, second.resource_limited);
        assert_eq!(first.alternatives.len(), 3);
        assert_eq!(first.original.expression, region);
        let mut hashes = BTreeSet::from([first.original.stable_hash]);
        for candidate in &first.alternatives {
            assert!(hashes.insert(candidate.stable_hash));
            assert_eq!(
                replay_certificate(&region, &candidate.certificate, &configured),
                Ok(candidate.expression.clone())
            );
            assert_eq!(candidate.expression.root.data, region.root.data);
        }
    }

    #[test]
    fn candidate_frontier_deduplicates_and_falls_back_before_planning_on_limits() {
        let identity = leaf(PilotOp::Identity, signature(1, 1));
        let region = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::Compose,
                data(signature(1, 1)),
                vec![identity.clone(), identity],
            ),
            recursive: false,
        };
        let configured = pilot();
        let frontier = configured.candidate_frontier(&region, CandidateFrontierConfig::default());
        assert_eq!(frontier.alternatives.len(), 1);

        let limited = TypedEGraphPilot {
            limits: SaturationLimits {
                node_limit: 0,
                ..SaturationLimits::default()
            },
            ..pilot()
        }
        .candidate_frontier(&region, CandidateFrontierConfig::default());
        assert!(limited.resource_limited);
        assert!(limited.alternatives.is_empty());
        assert_eq!(limited.original.expression, region);
    }

    #[test]
    fn independent_certificate_checker_rejects_tampered_rewrite() {
        let operation = leaf(PilotOp::Fst, signature(1, 2));
        let region = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::Compose,
                data(signature(1, 2)),
                vec![leaf(PilotOp::Identity, signature(2, 2)), operation],
            ),
            recursive: false,
        };
        let configured = pilot();
        let outcome = configured.optimize(&region);
        let checker = RewriteCertificateChecker { pilot: &configured };
        assert_eq!(
            checker.verify(&region, &outcome.certificate),
            Ok(outcome.region.clone())
        );

        let mut wrong_law = outcome.certificate.clone();
        wrong_law.rewrites[0].law = LawId::ProductEta;
        assert_eq!(
            checker.verify(&region, &wrong_law),
            Err(PilotError::CertificateReplayFailed)
        );

        let mut wrong_target = outcome.certificate.clone();
        wrong_target.rewrites[0].target = leaf(PilotOp::Snd, signature(1, 2));
        wrong_target.target = wrong_target.rewrites[0].target.stable_hash();
        assert_eq!(
            checker.verify(&region, &wrong_target),
            Err(PilotError::CertificateReplayFailed)
        );

        let mut wrong_resource_policy = outcome.certificate.clone();
        wrong_resource_policy
            .resource_failure_semantics
            .allocation_failure = crate::compiler::operational_semantics::ResourceFailureObservability::OutsideContextualEquivalence;
        assert_eq!(
            checker.verify(&region, &wrong_resource_policy),
            Err(PilotError::CertificateReplayFailed)
        );
    }

    #[test]
    fn constant_folding_uses_shared_primitive_semantics() {
        let sig = signature(0, 1);
        let constant = |value| {
            let mut constant_data = data(sig);
            constant_data.constant = Some(PrimitiveConstant::I64(value));
            PilotExpr::leaf(
                PilotOp::Constant(PrimitiveConstant::I64(value)),
                constant_data,
            )
        };
        let region = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::PrimitiveApplication {
                    primitive: PrimitiveId::I64AddWrapping,
                    model: None,
                },
                data(sig),
                vec![constant(i64::MAX), constant(1)],
            ),
            recursive: false,
        };
        let outcome = pilot().optimize(&region);
        assert_eq!(
            outcome.region.root.data.constant,
            Some(PrimitiveConstant::I64(i64::MIN))
        );
        assert_eq!(
            outcome.certificate.rewrites[0].law,
            LawId::PrimitiveConstantEvaluation
        );
    }

    #[test]
    fn monoid_unit_rewrite_requires_exact_model_evidence() {
        let sig = signature(0, 1);
        let value = leaf(PilotOp::Fst, sig);
        let mut unit_data = data(sig);
        unit_data.constant = Some(PrimitiveConstant::I64(0));
        let unit = PilotExpr::leaf(PilotOp::Constant(PrimitiveConstant::I64(0)), unit_data);
        let model = ModelId::new(7);
        let evidence = EvidenceId::new(9);
        let region = ValidatedCatRegion {
            root: PilotExpr::node(
                PilotOp::PrimitiveApplication {
                    primitive: PrimitiveId::I64AddWrapping,
                    model: Some(model),
                },
                data(sig),
                vec![value.clone(), unit],
            ),
            recursive: false,
        };
        let mut configured = pilot();
        configured
            .evidence
            .monoid_units
            .push(MonoidUnitAuthorization {
                model,
                evidence,
                primitive: PrimitiveId::I64AddWrapping,
                unit: PrimitiveConstant::I64(0),
                accepted_policy: EvidencePolicy::Certified,
            });
        configured.evidence.policy = EvidencePolicy::Certified;
        let outcome = configured.optimize(&region);
        assert_eq!(outcome.region.root, value);
        assert_eq!(outcome.certificate.rewrites[0].evidence, vec![evidence]);
    }

    #[test]
    fn w0d_wrapping_boundary_matrix_folds_with_checked_certificates() {
        use crate::compiler::primitive_semantics::w0d_cases;
        let mut visited = 0;
        // Only these four integer families are admitted by the current
        // categorical region converter; no checked/saturating support implied.
        for primitive in [
            PrimitiveId::I64AddWrapping,
            PrimitiveId::I64SubWrapping,
            PrimitiveId::I64MulWrapping,
            PrimitiveId::I64NegWrapping,
        ] {
            for row in w0d_cases::cases(primitive) {
                visited += 1;
                let sig = signature(0, 1);
                let children = row
                    .inputs
                    .iter()
                    .map(|&value| {
                        let value = PrimitiveConstant::I64(value);
                        let mut facts = data(sig);
                        facts.constant = Some(value);
                        PilotExpr::leaf(PilotOp::Constant(value), facts)
                    })
                    .collect();
                let region = ValidatedCatRegion {
                    root: PilotExpr::node(
                        PilotOp::PrimitiveApplication {
                            primitive,
                            model: None,
                        },
                        data(sig),
                        children,
                    ),
                    recursive: false,
                };
                let engine = pilot();
                let outcome = engine.optimize(&region);
                assert_eq!(
                    RewriteCertificateChecker { pilot: &engine }
                        .verify(&region, &outcome.certificate),
                    Ok(outcome.region.clone())
                );
                assert_eq!(
                    outcome.region.root.data.constant,
                    Some(PrimitiveConstant::I64(row.expected.unwrap())),
                    "{primitive:?}: {row:?}"
                );
                assert_eq!(
                    outcome.certificate.rewrites[0].law,
                    LawId::PrimitiveConstantEvaluation
                );
            }
        }
        assert_eq!(visited, 80);
    }

    #[test]
    fn incompatible_eclass_merges_fail_closed() {
        let mut egraph = EGraph::<CatENode, CatAnalysis>::default();
        let left = add_expr(&mut egraph, &leaf(PilotOp::Fst, signature(0, 1)));
        let right = add_expr(&mut egraph, &leaf(PilotOp::Fst, signature(0, 2)));
        assert!(matches!(
            try_union_typed(&mut egraph, left, right),
            Err(PilotError::IncompatibleEClassMerge { .. })
        ));
        assert_ne!(egraph.find(left), egraph.find(right));
    }

    #[test]
    fn limits_and_ineligible_regions_return_original_unchanged() {
        let mut region = ValidatedCatRegion {
            root: leaf(PilotOp::Identity, signature(1, 1)),
            recursive: false,
        };
        let mut limited = pilot();
        limited.limits.node_limit = 0;
        let outcome = limited.optimize(&region);
        assert!(outcome.report.fell_back);
        assert_eq!(outcome.region, region);

        region.root.data.effects.dynamic_evidence = true;
        let outcome = pilot().optimize(&region);
        assert!(outcome.report.fell_back);
        assert_eq!(outcome.region, region);
    }
}
