//! EA-3P-A authority for explicit open-call operational contracts.
//!
//! This module is deliberately crate-private. It establishes canonical EA-1
//! interpretation identities and validates operational summaries, but it does
//! not resolve a program, select an EA-2 route, or publish an audited artifact.

use crate::compiler::effect_audit::{
    EffectAudit, FailureAndTotalitySummary, LocalNodeSemanticsRule, LocalOperationalFacts,
    OperationalComposition, OperationalSummary, OrderedFailureExpr, RecoverableFailureIdentity,
    ResourceObservation, ResourceObservationExpr, SemanticEffectExpr, SemanticEffectIdentity,
    Totality,
};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;

const PRIMITIVE_REGISTRY_DOMAIN: &[u8] = b"loom.effect-audit.ea1.primitive-registry.v1";
const NODE_PROFILE_DOMAIN: &[u8] = b"loom.effect-audit.ea1.node-profile.v1";
const SUMMARY_SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.operational-summary-schema.v1";
const IDENTITY_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OperationalAuthorityFingerprint([u64; 4]);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrimitiveOperationalRegistryIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LocalNodeSemanticsProfileIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OperationalSummarySchemaIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Debug)]
pub(crate) struct SealedEa1LocalOperationalSemanticsAuthority {
    primitive_registry: PrimitiveOperationalRegistryIdentity,
    node_profile: LocalNodeSemanticsProfileIdentity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OperationalEncodingLimits {
    pub max_expression_depth: usize,
    pub max_expression_nodes: usize,
    pub max_canonical_bytes: usize,
}

impl Default for OperationalEncodingLimits {
    fn default() -> Self {
        Self {
            max_expression_depth: 256,
            max_expression_nodes: 16_384,
            max_canonical_bytes: 1 << 20,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum EffectPreparationError {
    #[error("EA-1 primitive registry omitted primitive {0}")]
    MissingPrimitive(PrimitiveId),
    #[error("EA-1 primitive registry contains duplicate primitive {0}")]
    DuplicatePrimitive(PrimitiveId),
    #[error("EA-1 node profile omitted rule {0:?}")]
    MissingNodeRule(LocalNodeSemanticsRule),
    #[error("EA-1 node profile contains duplicate rule {0:?}")]
    DuplicateNodeRule(LocalNodeSemanticsRule),
    #[error("EA-1 authority version does not match the supported version")]
    AuthorityVersionMismatch,
    #[error("matching authority digest names unequal canonical bytes")]
    CanonicalDigestCollision,
    #[error("the executable EA-1 rule disagrees with its canonical descriptor")]
    ExecutableRuleIdentityDrift,
    #[error("operational expression depth {actual} exceeds limit {limit}")]
    ExpressionDepthExceeded { actual: usize, limit: usize },
    #[error("operational expression node count {actual} exceeds limit {limit}")]
    ExpressionNodeBudgetExceeded { actual: usize, limit: usize },
    #[error("operational canonical bytes exceed limit {limit}")]
    CanonicalByteBudgetExceeded { limit: usize },
    #[error("explicit operational contracts cannot contain recursive-SCC expressions")]
    RecursiveSccNotAdmissible,
    #[error("the operational claim is weaker than its observed summary")]
    OperationalClaimExceeded,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CanonicalOperationalSummary {
    summary: OperationalSummary,
    canonical_bytes: Box<[u8]>,
    fingerprint: OperationalAuthorityFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OperationalBoundProfileV1 {
    ExactOrMaximalUnknown,
}

impl PrimitiveOperationalRegistryIdentity {
    fn reconstruct() -> Result<Self, EffectPreparationError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut bytes = authority_header(PRIMITIVE_REGISTRY_DOMAIN);
        put_len(&mut bytes, PrimitiveId::ALL.len());
        for primitive in PrimitiveId::ALL.iter().copied() {
            if !seen.insert(primitive) {
                return Err(EffectPreparationError::DuplicatePrimitive(primitive));
            }
            bytes.push(primitive_tag(primitive));
            bytes.extend_from_slice(&(primitive.semantic_arity() as u64).to_le_bytes());
            let facts = EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
                primitive,
                arity: primitive.semantic_arity(),
            })
            .map_err(|_| EffectPreparationError::ExecutableRuleIdentityDrift)?;
            encode_local_facts(&facts, &mut bytes, OperationalEncodingLimits::default())?;
        }
        for primitive in PrimitiveId::ALL {
            if !seen.contains(primitive) {
                return Err(EffectPreparationError::MissingPrimitive(*primitive));
            }
        }
        Ok(Self::from_bytes(bytes.into_boxed_slice()))
    }

    fn from_bytes(canonical_bytes: Box<[u8]>) -> Self {
        let fingerprint = stable_fingerprint(PRIMITIVE_REGISTRY_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }

    fn collision_checked_equal(&self, other: &Self) -> Result<bool, EffectPreparationError> {
        collision_checked_equal(
            self.fingerprint,
            &self.canonical_bytes,
            other.fingerprint,
            &other.canonical_bytes,
        )
    }
}

impl LocalNodeSemanticsProfileIdentity {
    fn reconstruct() -> Result<Self, EffectPreparationError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut bytes = authority_header(NODE_PROFILE_DOMAIN);
        put_len(&mut bytes, LocalNodeSemanticsRule::ALL.len());
        for rule in LocalNodeSemanticsRule::ALL.iter().copied() {
            if !seen.insert(rule) {
                return Err(EffectPreparationError::DuplicateNodeRule(rule));
            }
            encode_node_rule(rule, &mut bytes);
        }
        for rule in LocalNodeSemanticsRule::ALL {
            if !seen.contains(rule) {
                return Err(EffectPreparationError::MissingNodeRule(*rule));
            }
        }
        Ok(Self::from_bytes(bytes.into_boxed_slice()))
    }

    fn from_bytes(canonical_bytes: Box<[u8]>) -> Self {
        let fingerprint = stable_fingerprint(NODE_PROFILE_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }

    fn collision_checked_equal(&self, other: &Self) -> Result<bool, EffectPreparationError> {
        collision_checked_equal(
            self.fingerprint,
            &self.canonical_bytes,
            other.fingerprint,
            &other.canonical_bytes,
        )
    }
}

impl OperationalSummarySchemaIdentity {
    fn current() -> Self {
        let mut bytes = authority_header(SUMMARY_SCHEMA_DOMAIN);
        bytes.extend_from_slice(b"exact-tree-order;recursive-schema;explicit-no-recursive-scc");
        let canonical_bytes = bytes.into_boxed_slice();
        let fingerprint = stable_fingerprint(SUMMARY_SCHEMA_DOMAIN, &canonical_bytes);
        Self {
            canonical_bytes,
            fingerprint,
        }
    }
}

impl SealedEa1LocalOperationalSemanticsAuthority {
    pub(crate) fn reconstruct() -> Result<Self, EffectPreparationError> {
        Ok(Self {
            primitive_registry: PrimitiveOperationalRegistryIdentity::reconstruct()?,
            node_profile: LocalNodeSemanticsProfileIdentity::reconstruct()?,
        })
    }

    pub(crate) fn primitive_registry(&self) -> &PrimitiveOperationalRegistryIdentity {
        &self.primitive_registry
    }

    pub(crate) fn node_profile(&self) -> &LocalNodeSemanticsProfileIdentity {
        &self.node_profile
    }

    pub(crate) fn validate_against_executable(&self) -> Result<(), EffectPreparationError> {
        let reconstructed = Self::reconstruct()?;
        if !self
            .primitive_registry
            .collision_checked_equal(&reconstructed.primitive_registry)?
            || !self
                .node_profile
                .collision_checked_equal(&reconstructed.node_profile)?
        {
            return Err(EffectPreparationError::ExecutableRuleIdentityDrift);
        }
        Ok(())
    }
}

impl CanonicalOperationalSummary {
    pub(crate) fn explicit_contract(
        summary: &OperationalSummary,
        limits: OperationalEncodingLimits,
    ) -> Result<Self, EffectPreparationError> {
        reject_recursive_scc(summary)?;
        let mut bytes = authority_header(SUMMARY_SCHEMA_DOMAIN);
        encode_summary(summary, &mut bytes, limits)?;
        let canonical_bytes = bytes.into_boxed_slice();
        let fingerprint = stable_fingerprint(SUMMARY_SCHEMA_DOMAIN, &canonical_bytes);
        Ok(Self {
            summary: summary.clone(),
            canonical_bytes,
            fingerprint,
        })
    }

    pub(crate) fn summary(&self) -> &OperationalSummary {
        &self.summary
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }
}

impl OperationalBoundProfileV1 {
    pub(crate) fn accepts(
        self,
        claim: &OperationalSummary,
        observed: &OperationalSummary,
    ) -> Result<(), EffectPreparationError> {
        let effect_ok = matches!(claim.effects, SemanticEffectExpr::UnknownOrdered)
            || claim.effects == observed.effects;
        let failure_ok = matches!(
            claim.failure.ordered_failures,
            OrderedFailureExpr::UnknownOrdered
        ) || claim.failure.ordered_failures == observed.failure.ordered_failures;
        let resource_ok = matches!(claim.resources, ResourceObservationExpr::UnknownOrdered)
            || claim.resources == observed.resources;
        let totality_ok = match claim.failure.totality {
            Totality::Unknown => true,
            Totality::ProvenTotal => observed.failure.totality == Totality::ProvenTotal,
            Totality::StatusPartial => matches!(
                observed.failure.totality,
                Totality::ProvenTotal | Totality::StatusPartial
            ),
            Totality::GeneralRecursive => matches!(
                observed.failure.totality,
                Totality::ProvenTotal | Totality::StatusPartial | Totality::GeneralRecursive
            ),
        };
        if effect_ok && failure_ok && resource_ok && totality_ok {
            Ok(())
        } else {
            Err(EffectPreparationError::OperationalClaimExceeded)
        }
    }
}

fn authority_header(domain: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(domain.len() + 16);
    put_bytes(&mut bytes, domain);
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    bytes
}

fn primitive_tag(primitive: PrimitiveId) -> u8 {
    match primitive {
        PrimitiveId::I64AddChecked => 0x01,
        PrimitiveId::I64AddWrapping => 0x02,
        PrimitiveId::I64AddSaturating => 0x03,
        PrimitiveId::I64SubChecked => 0x04,
        PrimitiveId::I64SubWrapping => 0x05,
        PrimitiveId::I64SubSaturating => 0x06,
        PrimitiveId::I64MulChecked => 0x07,
        PrimitiveId::I64MulWrapping => 0x08,
        PrimitiveId::I64MulSaturating => 0x09,
        PrimitiveId::I64NegChecked => 0x0a,
        PrimitiveId::I64NegWrapping => 0x0b,
        PrimitiveId::I64NegSaturating => 0x0c,
        PrimitiveId::I64DivChecked => 0x0d,
        PrimitiveId::I64ModChecked => 0x0e,
        PrimitiveId::I64ShiftLeftChecked => 0x0f,
        PrimitiveId::I64ShiftRightChecked => 0x10,
        PrimitiveId::I64Eq => 0x11,
        PrimitiveId::I64Ne => 0x12,
        PrimitiveId::I64Lt => 0x13,
        PrimitiveId::I64Le => 0x14,
        PrimitiveId::I64Gt => 0x15,
        PrimitiveId::I64Ge => 0x16,
        PrimitiveId::BoolAnd => 0x17,
        PrimitiveId::BoolOr => 0x18,
        PrimitiveId::BoolNot => 0x19,
        PrimitiveId::OptionMap => 0x1a,
        PrimitiveId::VectorMap => 0x1b,
    }
}

fn encode_node_rule(rule: LocalNodeSemanticsRule, bytes: &mut Vec<u8>) {
    bytes.push(0xa1);
    bytes.push(rule.canonical_tag());
    let (composition, parameter) = match rule {
        LocalNodeSemanticsRule::Identity
        | LocalNodeSemanticsRule::Fst
        | LocalNodeSemanticsRule::Snd
        | LocalNodeSemanticsRule::Unit
        | LocalNodeSemanticsRule::Inl
        | LocalNodeSemanticsRule::Inr
        | LocalNodeSemanticsRule::Constant
        | LocalNodeSemanticsRule::CurrentClosure => (OperationalComposition::Leaf, 0x00),
        LocalNodeSemanticsRule::Compose => (OperationalComposition::InnerThenOuter, 0x00),
        LocalNodeSemanticsRule::Fanout => (OperationalComposition::LeftThenRight, 0x00),
        LocalNodeSemanticsRule::Case => (OperationalComposition::SelectedBranch, 0x00),
        LocalNodeSemanticsRule::Select | LocalNodeSemanticsRule::If => {
            (OperationalComposition::ConditionThenSelectedBranch, 0x00)
        }
        LocalNodeSemanticsRule::Primitive => (OperationalComposition::Leaf, 0x01),
        LocalNodeSemanticsRule::EvidenceOperation => (OperationalComposition::Leaf, 0xff),
        LocalNodeSemanticsRule::Curry => (OperationalComposition::CallableConstruction, 0x02),
        LocalNodeSemanticsRule::Uncurry => (OperationalComposition::CallableConstruction, 0x00),
        LocalNodeSemanticsRule::Eval => (
            OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall,
            0x00,
        ),
        LocalNodeSemanticsRule::ApplyStatic => (
            OperationalComposition::EvaluateArgumentsThenDirectCall,
            0x00,
        ),
        LocalNodeSemanticsRule::Fix => {
            (OperationalComposition::RecursiveCallableConstruction, 0x00)
        }
        LocalNodeSemanticsRule::TailRec => (OperationalComposition::TailCall, 0x00),
        LocalNodeSemanticsRule::Iterate => (OperationalComposition::RepeatStep, 0x03),
        LocalNodeSemanticsRule::CaptureAccess | LocalNodeSemanticsRule::Metadata => {
            (OperationalComposition::TransparentChild, 0x00)
        }
        LocalNodeSemanticsRule::Drop | LocalNodeSemanticsRule::RcInc => {
            (OperationalComposition::OwnershipBookkeeping, 0x00)
        }
    };
    bytes.push(composition_tag(composition));
    bytes.push(parameter);
    bytes.push(0x1a);
}

fn encode_local_facts(
    facts: &LocalOperationalFacts,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    bytes.push(composition_tag(facts.composition));
    encode_summary(&facts.intrinsic, bytes, limits)
}

fn composition_tag(composition: OperationalComposition) -> u8 {
    match composition {
        OperationalComposition::Leaf => 0x01,
        OperationalComposition::InnerThenOuter => 0x02,
        OperationalComposition::LeftThenRight => 0x03,
        OperationalComposition::SelectedBranch => 0x04,
        OperationalComposition::ConditionThenSelectedBranch => 0x05,
        OperationalComposition::TransparentChild => 0x06,
        OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall => 0x07,
        OperationalComposition::EvaluateArgumentsThenDirectCall => 0x08,
        OperationalComposition::CallableConstruction => 0x09,
        OperationalComposition::RecursiveCallableConstruction => 0x0a,
        OperationalComposition::TailCall => 0x0b,
        OperationalComposition::RepeatStep => 0x0c,
        OperationalComposition::OptionTraversal => 0x0d,
        OperationalComposition::VectorTraversal => 0x0e,
        OperationalComposition::OwnershipBookkeeping => 0x0f,
    }
}

fn encode_summary(
    summary: &OperationalSummary,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    bytes.push(0xb0);
    encode_effect_expr(&summary.effects, bytes, limits)?;
    bytes.push(totality_tag(summary.failure.totality));
    encode_failure_expr(&summary.failure.ordered_failures, bytes, limits)?;
    encode_resource_expr(&summary.resources, bytes, limits)?;
    bytes.push(0x0b);
    if bytes.len() > limits.max_canonical_bytes {
        return Err(EffectPreparationError::CanonicalByteBudgetExceeded {
            limit: limits.max_canonical_bytes,
        });
    }
    Ok(())
}

fn encode_effect_expr(
    root: &SemanticEffectExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    let mut stack = vec![(root, 1usize)];
    let mut nodes = 0usize;
    while let Some((expr, depth)) = stack.pop() {
        check_node_budget(&mut nodes, depth, limits)?;
        match expr {
            SemanticEffectExpr::Empty => bytes.push(0x01),
            SemanticEffectExpr::Event(event) => {
                bytes.push(0x02);
                bytes.push(effect_tag(*event));
            }
            SemanticEffectExpr::Seq(children) | SemanticEffectExpr::Choice(children) => {
                bytes.push(if matches!(expr, SemanticEffectExpr::Seq(_)) {
                    0x03
                } else {
                    0x04
                });
                put_len(bytes, children.len());
                for child in children.iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            SemanticEffectExpr::Repeat(body) => {
                bytes.push(0x05);
                stack.push((body, depth + 1));
            }
            SemanticEffectExpr::RecursiveScc { scc, body } => {
                bytes.push(0x06);
                put_scc(bytes, scc.0);
                stack.push((body, depth + 1));
            }
            SemanticEffectExpr::UnknownOrdered => bytes.push(0x07),
        }
    }
    Ok(())
}

fn encode_failure_expr(
    root: &OrderedFailureExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    let mut stack = vec![(root, 1usize)];
    let mut nodes = 0usize;
    while let Some((expr, depth)) = stack.pop() {
        check_node_budget(&mut nodes, depth, limits)?;
        match expr {
            OrderedFailureExpr::Empty => bytes.push(0x11),
            OrderedFailureExpr::Case(case) => {
                bytes.push(0x12);
                bytes.push(failure_tag(*case));
            }
            OrderedFailureExpr::PrioritizedCases(cases) => {
                bytes.push(0x13);
                put_len(bytes, cases.len());
                for case in cases.iter().copied() {
                    bytes.push(failure_tag(case));
                }
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                bytes.push(if matches!(expr, OrderedFailureExpr::Seq(_)) {
                    0x14
                } else {
                    0x15
                });
                put_len(bytes, children.len());
                for child in children.iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            OrderedFailureExpr::Repeat(body) => {
                bytes.push(0x16);
                stack.push((body, depth + 1));
            }
            OrderedFailureExpr::RecursiveScc { scc, body } => {
                bytes.push(0x17);
                put_scc(bytes, scc.0);
                stack.push((body, depth + 1));
            }
            OrderedFailureExpr::UnknownOrdered => bytes.push(0x18),
        }
    }
    Ok(())
}

fn encode_resource_expr(
    root: &ResourceObservationExpr,
    bytes: &mut Vec<u8>,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    let mut stack = vec![(root, 1usize)];
    let mut nodes = 0usize;
    while let Some((expr, depth)) = stack.pop() {
        check_node_budget(&mut nodes, depth, limits)?;
        match expr {
            ResourceObservationExpr::Empty => bytes.push(0x21),
            ResourceObservationExpr::Observe(observation) => {
                bytes.push(0x22);
                encode_observation(*observation, bytes);
            }
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                bytes.push(if matches!(expr, ResourceObservationExpr::Seq(_)) {
                    0x23
                } else {
                    0x24
                });
                put_len(bytes, children.len());
                for child in children.iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            ResourceObservationExpr::Repeat(body) => {
                bytes.push(0x25);
                stack.push((body, depth + 1));
            }
            ResourceObservationExpr::RecursiveScc { scc, body } => {
                bytes.push(0x26);
                put_scc(bytes, scc.0);
                stack.push((body, depth + 1));
            }
            ResourceObservationExpr::UnknownOrdered => bytes.push(0x27),
        }
    }
    Ok(())
}

fn reject_recursive_scc(summary: &OperationalSummary) -> Result<(), EffectPreparationError> {
    let mut effects = vec![&summary.effects];
    while let Some(expr) = effects.pop() {
        match expr {
            SemanticEffectExpr::RecursiveScc { .. } => {
                return Err(EffectPreparationError::RecursiveSccNotAdmissible);
            }
            SemanticEffectExpr::Seq(children) | SemanticEffectExpr::Choice(children) => {
                effects.extend(children.iter());
            }
            SemanticEffectExpr::Repeat(body) => effects.push(body),
            SemanticEffectExpr::Empty
            | SemanticEffectExpr::Event(_)
            | SemanticEffectExpr::UnknownOrdered => {}
        }
    }
    let mut failures = vec![&summary.failure.ordered_failures];
    while let Some(expr) = failures.pop() {
        match expr {
            OrderedFailureExpr::RecursiveScc { .. } => {
                return Err(EffectPreparationError::RecursiveSccNotAdmissible);
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                failures.extend(children.iter());
            }
            OrderedFailureExpr::Repeat(body) => failures.push(body),
            OrderedFailureExpr::Empty
            | OrderedFailureExpr::Case(_)
            | OrderedFailureExpr::PrioritizedCases(_)
            | OrderedFailureExpr::UnknownOrdered => {}
        }
    }
    let mut resources = vec![&summary.resources];
    while let Some(expr) = resources.pop() {
        match expr {
            ResourceObservationExpr::RecursiveScc { .. } => {
                return Err(EffectPreparationError::RecursiveSccNotAdmissible);
            }
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                resources.extend(children.iter())
            }
            ResourceObservationExpr::Repeat(body) => resources.push(body),
            ResourceObservationExpr::Empty
            | ResourceObservationExpr::Observe(_)
            | ResourceObservationExpr::UnknownOrdered => {}
        }
    }
    Ok(())
}

fn check_node_budget(
    nodes: &mut usize,
    depth: usize,
    limits: OperationalEncodingLimits,
) -> Result<(), EffectPreparationError> {
    if depth > limits.max_expression_depth {
        return Err(EffectPreparationError::ExpressionDepthExceeded {
            actual: depth,
            limit: limits.max_expression_depth,
        });
    }
    *nodes = nodes.saturating_add(1);
    if *nodes > limits.max_expression_nodes {
        return Err(EffectPreparationError::ExpressionNodeBudgetExceeded {
            actual: *nodes,
            limit: limits.max_expression_nodes,
        });
    }
    Ok(())
}

fn effect_tag(effect: SemanticEffectIdentity) -> u8 {
    match effect {
        SemanticEffectIdentity::StandardOutputWrite => 0x01,
        SemanticEffectIdentity::StandardErrorWrite => 0x02,
        SemanticEffectIdentity::ExternalInputRead => 0x03,
        SemanticEffectIdentity::ExternalStateMutation => 0x04,
    }
}

fn failure_tag(failure: RecoverableFailureIdentity) -> u8 {
    match failure {
        RecoverableFailureIdentity::IntegerOverflow => 0x01,
        RecoverableFailureIdentity::IntegerDivisionByZero => 0x02,
        RecoverableFailureIdentity::InvalidBounds => 0x03,
        RecoverableFailureIdentity::AllocationFailure => 0x04,
    }
}

fn totality_tag(totality: Totality) -> u8 {
    match totality {
        Totality::ProvenTotal => 0x01,
        Totality::StatusPartial => 0x02,
        Totality::GeneralRecursive => 0x03,
        Totality::Unknown => 0x04,
    }
}

fn encode_observation(observation: ResourceObservation, bytes: &mut Vec<u8>) {
    match observation {
        ResourceObservation::CallableEnvironmentConstruction { capture_count } => {
            bytes.push(0x01);
            bytes.extend_from_slice(&capture_count.to_le_bytes());
        }
        ResourceObservation::VectorDestinationAllocationAttempt => bytes.push(0x02),
        ResourceObservation::AllocationFailure => bytes.push(0x03),
        ResourceObservation::ResultPublication => bytes.push(0x04),
        ResourceObservation::InitializedPrefixRollback => bytes.push(0x05),
    }
}

fn put_scc(bytes: &mut Vec<u8>, lanes: [u64; 4]) {
    for lane in lanes {
        bytes.extend_from_slice(&lane.to_le_bytes());
    }
}

fn put_len(bytes: &mut Vec<u8>, len: usize) {
    bytes.extend_from_slice(&(len as u64).to_le_bytes());
}

fn put_bytes(bytes: &mut Vec<u8>, value: &[u8]) {
    put_len(bytes, value.len());
    bytes.extend_from_slice(value);
}

fn stable_fingerprint(domain: &[u8], bytes: &[u8]) -> OperationalAuthorityFingerprint {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    for (index, byte) in domain.iter().chain(bytes).enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    OperationalAuthorityFingerprint(lanes)
}

fn collision_checked_equal(
    left_fingerprint: OperationalAuthorityFingerprint,
    left_bytes: &[u8],
    right_fingerprint: OperationalAuthorityFingerprint,
    right_bytes: &[u8],
) -> Result<bool, EffectPreparationError> {
    if left_fingerprint != right_fingerprint {
        return Ok(false);
    }
    if left_bytes != right_bytes {
        return Err(EffectPreparationError::CanonicalDigestCollision);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partial(failure: OrderedFailureExpr) -> OperationalSummary {
        OperationalSummary {
            effects: SemanticEffectExpr::Empty,
            failure: FailureAndTotalitySummary {
                totality: Totality::StatusPartial,
                ordered_failures: failure,
            },
            resources: ResourceObservationExpr::Empty,
        }
    }

    #[test]
    fn ea1_authority_is_complete_and_reconstructable() {
        let authority = SealedEa1LocalOperationalSemanticsAuthority::reconstruct().unwrap();
        authority.validate_against_executable().unwrap();
        assert_eq!(PrimitiveId::ALL.len(), 27);
        assert_eq!(LocalNodeSemanticsRule::ALL.len(), 26);
        assert!(!authority.primitive_registry().canonical_bytes.is_empty());
        assert!(!authority.node_profile().canonical_bytes.is_empty());
    }

    #[test]
    fn ea1_digest_collision_is_not_identity() {
        let left = PrimitiveOperationalRegistryIdentity::from_bytes(Box::from([1]));
        let mut right = PrimitiveOperationalRegistryIdentity::from_bytes(Box::from([2]));
        right.fingerprint = left.fingerprint;
        assert_eq!(
            left.collision_checked_equal(&right),
            Err(EffectPreparationError::CanonicalDigestCollision)
        );
    }

    #[test]
    fn canonical_summary_preserves_tree_shape_and_order() {
        let first = partial(OrderedFailureExpr::Seq(Box::new([
            OrderedFailureExpr::Case(RecoverableFailureIdentity::IntegerOverflow),
            OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
        ])));
        let second = partial(OrderedFailureExpr::Seq(Box::new([
            OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
            OrderedFailureExpr::Case(RecoverableFailureIdentity::IntegerOverflow),
        ])));
        let nested = partial(OrderedFailureExpr::Seq(Box::new([
            OrderedFailureExpr::Seq(Box::new([OrderedFailureExpr::Case(
                RecoverableFailureIdentity::IntegerOverflow,
            )])),
            OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
        ])));
        let limits = OperationalEncodingLimits::default();
        let first = CanonicalOperationalSummary::explicit_contract(&first, limits).unwrap();
        let second = CanonicalOperationalSummary::explicit_contract(&second, limits).unwrap();
        let nested = CanonicalOperationalSummary::explicit_contract(&nested, limits).unwrap();
        assert_ne!(first.canonical_bytes(), second.canonical_bytes());
        assert_ne!(first.canonical_bytes(), nested.canonical_bytes());
    }

    #[test]
    fn explicit_contract_rejects_recursive_scc_in_each_dimension() {
        let scc = crate::compiler::effect_audit::OperationalSccFingerprint([7; 4]);
        let mut summary = OperationalSummary::total_and_observation_free();
        summary.effects = SemanticEffectExpr::RecursiveScc {
            scc,
            body: Box::new(SemanticEffectExpr::Empty),
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        );
        summary.effects = SemanticEffectExpr::Empty;
        summary.failure.ordered_failures = OrderedFailureExpr::RecursiveScc {
            scc,
            body: Box::new(OrderedFailureExpr::Empty),
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        );
        summary.failure.ordered_failures = OrderedFailureExpr::Empty;
        summary.resources = ResourceObservationExpr::RecursiveScc {
            scc,
            body: Box::new(ResourceObservationExpr::Empty),
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits::default()
            ),
            Err(EffectPreparationError::RecursiveSccNotAdmissible)
        );
    }

    #[test]
    fn exact_or_maximal_unknown_profile_orders_totality_and_dimensions_independently() {
        let observed = partial(OrderedFailureExpr::Case(
            RecoverableFailureIdentity::IntegerOverflow,
        ));
        let mut claim = observed.clone();
        claim.effects = SemanticEffectExpr::UnknownOrdered;
        claim.failure.ordered_failures = OrderedFailureExpr::UnknownOrdered;
        claim.resources = ResourceObservationExpr::UnknownOrdered;
        claim.failure.totality = Totality::GeneralRecursive;
        OperationalBoundProfileV1::ExactOrMaximalUnknown
            .accepts(&claim, &observed)
            .unwrap();

        claim.failure.totality = Totality::ProvenTotal;
        assert_eq!(
            OperationalBoundProfileV1::ExactOrMaximalUnknown.accepts(&claim, &observed),
            Err(EffectPreparationError::OperationalClaimExceeded)
        );
        claim.failure.totality = Totality::Unknown;
        OperationalBoundProfileV1::ExactOrMaximalUnknown
            .accepts(&claim, &observed)
            .unwrap();
    }

    #[test]
    fn depth_and_node_budgets_fail_closed() {
        let summary = OperationalSummary {
            effects: SemanticEffectExpr::Repeat(Box::new(SemanticEffectExpr::Repeat(Box::new(
                SemanticEffectExpr::Empty,
            )))),
            ..OperationalSummary::total_and_observation_free()
        };
        assert_eq!(
            CanonicalOperationalSummary::explicit_contract(
                &summary,
                OperationalEncodingLimits {
                    max_expression_depth: 2,
                    ..OperationalEncodingLimits::default()
                }
            ),
            Err(EffectPreparationError::ExpressionDepthExceeded {
                actual: 3,
                limit: 2
            })
        );
    }

    #[test]
    fn summary_schema_identity_is_versioned_and_stable() {
        let left = OperationalSummarySchemaIdentity::current();
        let right = OperationalSummarySchemaIdentity::current();
        assert_eq!(left, right);
        assert!(left.canonical_bytes.windows(2).any(|bytes| bytes == [1, 0]));
    }
}
