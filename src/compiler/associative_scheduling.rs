//! Bounded post-extraction scheduling for operationally authorized associative
//! operations. This module never adds associativity to equality saturation.

use crate::compiler::evidence::ResolvedOperation;
use crate::compiler::optimizer_fingerprint::{
    EvidenceSemanticFingerprint, FloatingPointOptimizationPolicy, ModelSemanticFingerprint,
    OperationalReassociationEvidenceFingerprint, ResolvedOperationFingerprint,
    StableCandidateFingerprint, StableHashWriter, fingerprint_structure,
};
use crate::compiler::reassociation::OperationalReassociationEvidenceRegistry;
use crate::egraph::typed_pilot::LawId;
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{EvidenceId, ModelId, MonoCatId, OperationalReassociationEvidenceId};
use crate::pcg::module::{MonoCatModule, StaticOperationEvidenceSelection};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::structure_graph::StructureGraph;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AssociativeUseSummary {
    pub in_region_uses: u16,
    pub out_of_region_uses: u16,
    pub is_definition_root: bool,
}

impl AssociativeUseSummary {
    pub fn is_reassociable_internal_node(self) -> bool {
        self.in_region_uses == 1 && self.out_of_region_uses == 0 && !self.is_definition_root
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedBinaryOperationApplication {
    pub node: MonoCatId,
    pub primitive_node: MonoCatId,
    pub model: ModelId,
    pub operation: ResolvedOperation,
    pub signature: ConcreteMorphismSignature,
    pub left: MonoCatId,
    pub right: MonoCatId,
    pub reassociation_evidence: OperationalReassociationEvidenceId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociativeLeafProof {
    pub expression: StableCandidateFingerprint,
    pub use_summary: AssociativeUseSummary,
    pub expanded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociativeCombinePlan {
    pub root: MonoCatId,
    pub model: ModelId,
    pub operation: ResolvedOperation,
    pub signature: ConcreteMorphismSignature,
    pub operands: Box<[MonoCatId]>,
    pub algebraic_evidence: EvidenceId,
    pub operational_evidence: OperationalReassociationEvidenceId,
    pub leaf_proofs: Box<[AssociativeLeafProof]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AssociativeSchedule {
    Original,
    LeftAssociated,
    RightAssociated,
    Balanced,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociativeSchedulingCertificate {
    pub source_hash: StableCandidateFingerprint,
    pub target_hash: StableCandidateFingerprint,
    pub model: ModelSemanticFingerprint,
    pub operation: ResolvedOperationFingerprint,
    pub associativity_law: LawId,
    pub associativity_evidence: EvidenceSemanticFingerprint,
    pub operational_evidence: OperationalReassociationEvidenceFingerprint,
    pub floating_policy: FloatingPointOptimizationPolicy,
    pub resource_failure_semantics:
        crate::compiler::operational_semantics::ResourceFailureSemantics,
    pub schedule: AssociativeSchedule,
    pub ordered_operand_hashes: Box<[StableCandidateFingerprint]>,
    pub leaf_proofs: Box<[AssociativeLeafProof]>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AssociativeSchedulingError {
    #[error("the node is not one canonical authorized binary application")]
    IneligibleApplication,
    #[error("the operation tree has fewer than three ordered operands")]
    TooFewOperands,
    #[error("the candidate changed an operand, its order, or the operation identity")]
    OperandOrOperationMismatch,
    #[error("the candidate changed the concrete categorical signature")]
    SignatureMismatch,
    #[error("the candidate certificate does not match active evidence or policy")]
    EvidenceOrPolicyMismatch,
    #[error("the candidate fingerprint is invalid")]
    FingerprintMismatch,
    #[error("the certificate expands a shared intermediate")]
    SharedIntermediate,
    #[error("the categorical graph contains a cycle in a supposedly nonrecursive region")]
    CyclicRegion,
}

/// Implements `impl:OPT-ASSOCIATIVE-COLLAPSE`.
/// Implements `impl:OPT-ASSOCIATIVE-SHARING`.
/// Requirements: `OPT-ASSOCIATIVE-COLLAPSE-001`,
/// `OPT-ASSOCIATIVE-SHARING-001`.
pub fn discover_associative_plans(
    module: &MonoCatModule,
    definition: crate::pcg::ids::DefId,
    registry: &OperationalReassociationEvidenceRegistry,
    structures: &StructureGraph,
) -> Vec<AssociativeCombinePlan> {
    let root = module.definitions[definition].root;
    let reachable = reachable_nodes(module, root);
    let use_counts = executable_use_counts(module, &reachable);
    let recognized = reachable
        .iter()
        .filter_map(|node| {
            recognize_binary_application(module, *node, registry).map(|view| (*node, view))
        })
        .collect::<HashMap<_, _>>();

    let mut candidates = reachable.iter().copied().collect::<Vec<_>>();
    candidates.sort_by_key(|node| node.as_u32());
    candidates
        .into_iter()
        .filter_map(|candidate| {
            let view = recognized.get(&candidate)?;
            let nested_in_expandable_parent = recognized.values().any(|parent| {
                (parent.left == candidate || parent.right == candidate)
                    && same_operation(parent, view)
                    && use_counts.get(&candidate).copied().unwrap_or(0) == 1
            });
            if nested_in_expandable_parent {
                return None;
            }
            collapse_plan(
                module,
                root,
                view,
                &recognized,
                &use_counts,
                registry,
                structures,
            )
            .ok()
        })
        .collect()
}

pub fn recognize_binary_application(
    module: &MonoCatModule,
    node: MonoCatId,
    registry: &OperationalReassociationEvidenceRegistry,
) -> Option<ResolvedBinaryOperationApplication> {
    let MonoCatNode::CatCompose { outer, inner } = module.graph.get_node(node)? else {
        return None;
    };
    let MonoCatNode::CatPrimitive {
        primitive,
        arity: 2,
    } = module.graph.get_node(*outer)?
    else {
        return None;
    };
    let selection = module
        .static_operation_evidence
        .get(*outer)
        .and_then(|value| *value)?;
    let (evidence_id, validated) = registry.find(
        selection.model,
        selection.evidence,
        selection.operation_ordinal,
    )?;
    let ResolvedOperation::Intrinsic {
        primitive: authorized,
        arity,
        ..
    } = &validated.evidence.operation
    else {
        return None;
    };
    if primitive != authorized || *arity != 2 {
        return None;
    }
    let MonoCatNode::CatFanout { left, right } = module.graph.get_node(*inner)? else {
        return None;
    };
    Some(ResolvedBinaryOperationApplication {
        node,
        primitive_node: *outer,
        model: selection.model,
        operation: validated.evidence.operation.clone(),
        signature: module.node_signatures.get(node).and_then(Clone::clone)?,
        left: *left,
        right: *right,
        reassociation_evidence: evidence_id,
    })
}

fn collapse_plan(
    module: &MonoCatModule,
    definition_root: MonoCatId,
    root: &ResolvedBinaryOperationApplication,
    recognized: &HashMap<MonoCatId, ResolvedBinaryOperationApplication>,
    use_counts: &HashMap<MonoCatId, u16>,
    registry: &OperationalReassociationEvidenceRegistry,
    structures: &StructureGraph,
) -> Result<AssociativeCombinePlan, AssociativeSchedulingError> {
    let mut operands = Vec::new();
    let mut leaf_proofs = Vec::new();
    let mut visiting = HashSet::new();
    flatten_operand(
        module,
        definition_root,
        root.left,
        root,
        recognized,
        use_counts,
        registry,
        structures,
        &mut operands,
        &mut leaf_proofs,
        &mut visiting,
    )?;
    flatten_operand(
        module,
        definition_root,
        root.right,
        root,
        recognized,
        use_counts,
        registry,
        structures,
        &mut operands,
        &mut leaf_proofs,
        &mut visiting,
    )?;
    if operands.len() < 3 {
        return Err(AssociativeSchedulingError::TooFewOperands);
    }
    let validated = registry
        .get(root.reassociation_evidence)
        .ok_or(AssociativeSchedulingError::EvidenceOrPolicyMismatch)?;
    Ok(AssociativeCombinePlan {
        root: root.node,
        model: root.model,
        operation: root.operation.clone(),
        signature: root.signature.clone(),
        operands: operands.into_boxed_slice(),
        algebraic_evidence: validated.evidence.associativity_evidence,
        operational_evidence: root.reassociation_evidence,
        leaf_proofs: leaf_proofs.into_boxed_slice(),
    })
}

#[allow(clippy::too_many_arguments)]
fn flatten_operand(
    module: &MonoCatModule,
    definition_root: MonoCatId,
    node: MonoCatId,
    root: &ResolvedBinaryOperationApplication,
    recognized: &HashMap<MonoCatId, ResolvedBinaryOperationApplication>,
    use_counts: &HashMap<MonoCatId, u16>,
    registry: &OperationalReassociationEvidenceRegistry,
    structures: &StructureGraph,
    operands: &mut Vec<MonoCatId>,
    leaf_proofs: &mut Vec<AssociativeLeafProof>,
    visiting: &mut HashSet<MonoCatId>,
) -> Result<(), AssociativeSchedulingError> {
    let child = recognized.get(&node);
    let compatible = child.is_some_and(|child| same_operation(root, child));
    let total_uses = use_counts.get(&node).copied().unwrap_or(0);
    let can_expand = compatible && total_uses == 1 && node != definition_root;
    let summary = AssociativeUseSummary {
        in_region_uses: u16::from(can_expand),
        out_of_region_uses: total_uses.saturating_sub(u16::from(can_expand)),
        is_definition_root: node == definition_root,
    };
    let expression = fingerprint_mono_expression(module, node, structures)?;
    leaf_proofs.push(AssociativeLeafProof {
        expression,
        use_summary: summary,
        expanded: can_expand,
    });
    if can_expand {
        if !visiting.insert(node) {
            return Err(AssociativeSchedulingError::CyclicRegion);
        }
        let child = child.expect("compatible recognized child");
        let validated = registry
            .get(child.reassociation_evidence)
            .ok_or(AssociativeSchedulingError::EvidenceOrPolicyMismatch)?;
        if validated.evidence.model != root.model {
            return Err(AssociativeSchedulingError::EvidenceOrPolicyMismatch);
        }
        flatten_operand(
            module,
            definition_root,
            child.left,
            root,
            recognized,
            use_counts,
            registry,
            structures,
            operands,
            leaf_proofs,
            visiting,
        )?;
        flatten_operand(
            module,
            definition_root,
            child.right,
            root,
            recognized,
            use_counts,
            registry,
            structures,
            operands,
            leaf_proofs,
            visiting,
        )?;
        visiting.remove(&node);
    } else {
        operands.push(node);
    }
    Ok(())
}

fn same_operation(
    left: &ResolvedBinaryOperationApplication,
    right: &ResolvedBinaryOperationApplication,
) -> bool {
    left.model == right.model
        && left.operation == right.operation
        && left.signature == right.signature
        && left.reassociation_evidence == right.reassociation_evidence
}

pub fn materialize_schedule(
    module: &mut MonoCatModule,
    plan: &AssociativeCombinePlan,
    schedule: AssociativeSchedule,
) -> Result<MonoCatId, AssociativeSchedulingError> {
    if schedule == AssociativeSchedule::Original {
        return Ok(plan.root);
    }
    let original = recognize_binary_application_placeholder(module, plan.root)?;
    let build = |module: &mut MonoCatModule,
                 left: MonoCatId,
                 right: MonoCatId|
     -> Result<MonoCatId, AssociativeSchedulingError> {
        let operation_signature = plan.operation.signature_for_scheduling();
        let fanout = module.graph.add_node(
            MonoCatNode::CatFanout { left, right },
            SourceAnchor::Derived {
                old_id: plan.root.as_u32(),
                rule: "associative schedule fanout",
            },
        );
        module.node_signatures[fanout] = Some(ConcreteMorphismSignature {
            source: plan.signature.source,
            target: operation_signature.source,
        });
        let compose = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: original,
                inner: fanout,
            },
            SourceAnchor::Derived {
                old_id: plan.root.as_u32(),
                rule: "associative schedule combine",
            },
        );
        module.node_signatures[compose] = Some(plan.signature.clone());
        Ok(compose)
    };

    fn left_fold(
        module: &mut MonoCatModule,
        operands: &[MonoCatId],
        build: &impl Fn(
            &mut MonoCatModule,
            MonoCatId,
            MonoCatId,
        ) -> Result<MonoCatId, AssociativeSchedulingError>,
    ) -> Result<MonoCatId, AssociativeSchedulingError> {
        let mut current = operands[0];
        for operand in &operands[1..] {
            current = build(module, current, *operand)?;
        }
        Ok(current)
    }
    fn right_fold(
        module: &mut MonoCatModule,
        operands: &[MonoCatId],
        build: &impl Fn(
            &mut MonoCatModule,
            MonoCatId,
            MonoCatId,
        ) -> Result<MonoCatId, AssociativeSchedulingError>,
    ) -> Result<MonoCatId, AssociativeSchedulingError> {
        if operands.len() == 1 {
            return Ok(operands[0]);
        }
        let right = right_fold(module, &operands[1..], build)?;
        build(module, operands[0], right)
    }
    fn balanced(
        module: &mut MonoCatModule,
        operands: &[MonoCatId],
        build: &impl Fn(
            &mut MonoCatModule,
            MonoCatId,
            MonoCatId,
        ) -> Result<MonoCatId, AssociativeSchedulingError>,
    ) -> Result<MonoCatId, AssociativeSchedulingError> {
        if operands.len() == 1 {
            return Ok(operands[0]);
        }
        // Left-biased midpoint: the left half owns the extra operand.
        let midpoint = operands.len().div_ceil(2);
        let left = balanced(module, &operands[..midpoint], build)?;
        let right = balanced(module, &operands[midpoint..], build)?;
        build(module, left, right)
    }

    match schedule {
        AssociativeSchedule::Original => unreachable!(),
        AssociativeSchedule::LeftAssociated => left_fold(module, &plan.operands, &build),
        AssociativeSchedule::RightAssociated => right_fold(module, &plan.operands, &build),
        AssociativeSchedule::Balanced => balanced(module, &plan.operands, &build),
    }
}

fn recognize_binary_application_placeholder(
    module: &MonoCatModule,
    root: MonoCatId,
) -> Result<MonoCatId, AssociativeSchedulingError> {
    let Some(MonoCatNode::CatCompose { outer, .. }) = module.graph.get_node(root) else {
        return Err(AssociativeSchedulingError::IneligibleApplication);
    };
    Ok(*outer)
}

trait ResolvedOperationSchedulingSignature {
    fn signature_for_scheduling(&self) -> ConcreteMorphismSignature;
}

impl ResolvedOperationSchedulingSignature for ResolvedOperation {
    fn signature_for_scheduling(&self) -> ConcreteMorphismSignature {
        match self {
            ResolvedOperation::Intrinsic { signature, .. }
            | ResolvedOperation::Function { signature, .. }
            | ResolvedOperation::ConstantI64 { signature, .. } => signature.clone(),
        }
    }
}

/// Implements `impl:OPT-ASSOCIATIVE-CERTIFICATE`.
/// Requirements: `OPT-ASSOCIATIVE-CERTIFICATE-001`.
pub fn make_scheduling_certificate(
    source: &MonoCatModule,
    target: &MonoCatModule,
    plan: &AssociativeCombinePlan,
    target_root: MonoCatId,
    schedule: AssociativeSchedule,
    registry: &OperationalReassociationEvidenceRegistry,
    structures: &StructureGraph,
    resource_failure_semantics: crate::compiler::operational_semantics::ResourceFailureSemantics,
) -> Result<AssociativeSchedulingCertificate, AssociativeSchedulingError> {
    let validated = registry
        .get(plan.operational_evidence)
        .ok_or(AssociativeSchedulingError::EvidenceOrPolicyMismatch)?;
    let ordered_operand_hashes = plan
        .operands
        .iter()
        .map(|operand| fingerprint_mono_expression(source, *operand, structures))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(AssociativeSchedulingCertificate {
        source_hash: fingerprint_mono_expression(source, plan.root, structures)?,
        target_hash: fingerprint_mono_expression(target, target_root, structures)?,
        model: validated.model_fingerprint,
        operation: validated.evidence.operation_fingerprint,
        associativity_law: validated.evidence.associativity_law,
        associativity_evidence: validated.evidence_fingerprint,
        operational_evidence: validated.fingerprint,
        floating_policy: validated.evidence.active_floating_policy,
        resource_failure_semantics,
        schedule,
        ordered_operand_hashes: ordered_operand_hashes.into_boxed_slice(),
        leaf_proofs: plan.leaf_proofs.clone(),
    })
}

/// Implements `impl:OPT-ASSOCIATIVE-CERTIFICATE-CHECKER`.
/// Implements `impl:OPT-ASSOCIATIVE-SHARING-VALIDATOR`.
/// Requirements: `OPT-ASSOCIATIVE-CERTIFICATE-001`,
/// `OPT-ASSOCIATIVE-SHARING-001`.
pub fn verify_scheduling_certificate(
    source: &MonoCatModule,
    target: &MonoCatModule,
    plan: &AssociativeCombinePlan,
    target_root: MonoCatId,
    certificate: &AssociativeSchedulingCertificate,
    registry: &OperationalReassociationEvidenceRegistry,
    structures: &StructureGraph,
    active_resource_failure_semantics: crate::compiler::operational_semantics::ResourceFailureSemantics,
) -> Result<(), AssociativeSchedulingError> {
    let validated = registry
        .get(plan.operational_evidence)
        .ok_or(AssociativeSchedulingError::EvidenceOrPolicyMismatch)?;
    if certificate.model != validated.model_fingerprint
        || certificate.operation != validated.evidence.operation_fingerprint
        || certificate.associativity_law != validated.evidence.associativity_law
        || certificate.associativity_evidence != validated.evidence_fingerprint
        || certificate.operational_evidence != validated.fingerprint
        || certificate.floating_policy != validated.evidence.active_floating_policy
        || certificate.resource_failure_semantics != active_resource_failure_semantics
    {
        return Err(AssociativeSchedulingError::EvidenceOrPolicyMismatch);
    }
    if certificate.source_hash != fingerprint_mono_expression(source, plan.root, structures)?
        || certificate.target_hash != fingerprint_mono_expression(target, target_root, structures)?
    {
        return Err(AssociativeSchedulingError::FingerprintMismatch);
    }
    let expected_operands = plan
        .operands
        .iter()
        .map(|operand| fingerprint_mono_expression(source, *operand, structures))
        .collect::<Result<Vec<_>, _>>()?;
    if certificate.ordered_operand_hashes.as_ref() != expected_operands.as_slice() {
        return Err(AssociativeSchedulingError::OperandOrOperationMismatch);
    }
    if certificate
        .leaf_proofs
        .iter()
        .any(|proof| proof.expanded && !proof.use_summary.is_reassociable_internal_node())
    {
        return Err(AssociativeSchedulingError::SharedIntermediate);
    }
    let target_operands = flatten_target_operands(target, target_root, plan, registry)?;
    let target_hashes = target_operands
        .iter()
        .map(|operand| fingerprint_mono_expression(target, *operand, structures))
        .collect::<Result<Vec<_>, _>>()?;
    if target_hashes != expected_operands {
        return Err(AssociativeSchedulingError::OperandOrOperationMismatch);
    }
    if target
        .node_signatures
        .get(target_root)
        .and_then(Clone::clone)
        != Some(plan.signature.clone())
    {
        return Err(AssociativeSchedulingError::SignatureMismatch);
    }
    Ok(())
}

fn flatten_target_operands(
    module: &MonoCatModule,
    node: MonoCatId,
    plan: &AssociativeCombinePlan,
    registry: &OperationalReassociationEvidenceRegistry,
) -> Result<Vec<MonoCatId>, AssociativeSchedulingError> {
    fn walk(
        module: &MonoCatModule,
        node: MonoCatId,
        plan: &AssociativeCombinePlan,
        registry: &OperationalReassociationEvidenceRegistry,
        out: &mut Vec<MonoCatId>,
    ) {
        if let Some(view) = recognize_binary_application(module, node, registry)
            && view.model == plan.model
            && view.operation == plan.operation
            && view.signature == plan.signature
            && view.reassociation_evidence == plan.operational_evidence
        {
            walk(module, view.left, plan, registry, out);
            walk(module, view.right, plan, registry, out);
        } else {
            out.push(node);
        }
    }
    let mut operands = Vec::new();
    walk(module, node, plan, registry, &mut operands);
    Ok(operands)
}

fn executable_use_counts(
    module: &MonoCatModule,
    reachable: &HashSet<MonoCatId>,
) -> HashMap<MonoCatId, u16> {
    let mut counts = HashMap::<MonoCatId, u16>::new();
    for node in reachable {
        let Some(value) = module.graph.get_node(*node) else {
            continue;
        };
        if matches!(value, MonoCatNode::Metadata { .. }) {
            continue;
        }
        value.visit_children(|child| {
            counts
                .entry(child)
                .and_modify(|uses| *uses = uses.saturating_add(1))
                .or_insert(1);
        });
    }
    counts
}

fn reachable_nodes(module: &MonoCatModule, root: MonoCatId) -> HashSet<MonoCatId> {
    fn visit(module: &MonoCatModule, node: MonoCatId, seen: &mut HashSet<MonoCatId>) {
        if !seen.insert(node) {
            return;
        }
        if let Some(value) = module.graph.get_node(node) {
            value.visit_children(|child| visit(module, child, seen));
        }
    }
    let mut seen = HashSet::new();
    visit(module, root, &mut seen);
    seen
}

pub fn fingerprint_mono_expression(
    module: &MonoCatModule,
    root: MonoCatId,
    structures: &StructureGraph,
) -> Result<StableCandidateFingerprint, AssociativeSchedulingError> {
    fn write_node(
        module: &MonoCatModule,
        node: MonoCatId,
        structures: &StructureGraph,
        writer: &mut StableHashWriter,
        visiting: &mut BTreeSet<u32>,
        memo: &mut BTreeMap<u32, StableCandidateFingerprint>,
    ) -> Result<(), AssociativeSchedulingError> {
        if let Some(fingerprint) = memo.get(&node.as_u32()) {
            fingerprint.write_canonical(writer);
            return Ok(());
        }
        if !visiting.insert(node.as_u32()) {
            return Err(AssociativeSchedulingError::CyclicRegion);
        }
        let mut local = StableHashWriter::new("loom.optimizer.monocat-expression-node");
        let value = module
            .graph
            .get_node(node)
            .ok_or(AssociativeSchedulingError::IneligibleApplication)?;
        match value {
            MonoCatNode::CatIdentity => local.write_u8(0),
            MonoCatNode::CatCompose { .. } => local.write_u8(1),
            MonoCatNode::CatFanout { .. } => local.write_u8(2),
            MonoCatNode::CatFst => local.write_u8(3),
            MonoCatNode::CatSnd => local.write_u8(4),
            MonoCatNode::CatUnit => local.write_u8(5),
            MonoCatNode::CatInl => local.write_u8(6),
            MonoCatNode::CatInr => local.write_u8(7),
            MonoCatNode::CatCase { .. } => local.write_u8(8),
            MonoCatNode::CatPrimitive { primitive, arity } => {
                local.write_u8(9);
                local.write_str(primitive.source_name());
                local.write_u64(*arity as u64);
            }
            MonoCatNode::CatConstant(value) => {
                local.write_u8(10);
                local.write_str(value);
            }
            _ => return Err(AssociativeSchedulingError::IneligibleApplication),
        }
        let signature = module
            .node_signatures
            .get(node)
            .and_then(Clone::clone)
            .ok_or(AssociativeSchedulingError::SignatureMismatch)?;
        fingerprint_structure(signature.source, structures).write_canonical(&mut local);
        fingerprint_structure(signature.target, structures).write_canonical(&mut local);
        let mut children = Vec::new();
        value.visit_children(|child| children.push(child));
        local.write_len(children.len());
        for child in children {
            write_node(module, child, structures, &mut local, visiting, memo)?;
        }
        visiting.remove(&node.as_u32());
        let fingerprint = local.finish();
        memo.insert(node.as_u32(), fingerprint);
        fingerprint.write_canonical(writer);
        Ok(())
    }

    let mut writer = StableHashWriter::new("loom.optimizer.monocat-expression");
    write_node(
        module,
        root,
        structures,
        &mut writer,
        &mut BTreeSet::new(),
        &mut BTreeMap::new(),
    )?;
    Ok(writer.finish())
}

pub fn attach_static_operation_metadata(
    module: &mut MonoCatModule,
    primitive: MonoCatId,
    selection: StaticOperationEvidenceSelection,
) {
    module.static_operation_evidence[primitive] = Some(selection);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::{
        EvidencePolicy, EvidenceRegistry, InitialI64Models, register_initial_i64_models,
    };
    use crate::compiler::optimizer_fingerprint::{
        FloatingPointOptimizationPolicy, RepresentationSemanticFingerprint,
        fingerprint_resolved_operation, fingerprint_structure,
    };
    use crate::compiler::reassociation::{
        ConcreteOperationSemantics, FloatingPointOptimizationPolicyRequirement,
        IntegerOperationSemanticsFingerprint, OperationalReassociationEvidence,
        ReassociationAllocationBehavior, ReassociationOwnershipBehavior,
        ReassociationStatusBehavior, ReassociationTrapBehavior,
    };
    use crate::compiler::target_layout::TargetLayoutFingerprint;
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::primitive::PrimitiveId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure};
    use cranelift_entity::PrimaryMap;

    struct Fixture {
        module: MonoCatModule,
        structures: StructureGraph,
        algebra: EvidenceRegistry,
        models: InitialI64Models,
        definition: crate::pcg::ids::DefId,
        registry: OperationalReassociationEvidenceRegistry,
        primitive: MonoCatId,
        unit: crate::pcg::ids::StructureId,
        i64_structure: crate::pcg::ids::StructureId,
        pair: crate::pcg::ids::StructureId,
    }

    fn fixture(primitive: PrimitiveId, operand_count: usize) -> Fixture {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let bool_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
        let pair = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![i64_structure, i64_structure],
        });
        let mut algebra = EvidenceRegistry::new();
        let models =
            register_initial_i64_models(&mut algebra, unit, pair, i64_structure, bool_structure)
                .unwrap();
        let model_id = match primitive {
            PrimitiveId::I64AddWrapping => models.additive_monoid,
            PrimitiveId::I64MulWrapping => models.multiplicative_monoid,
            _ => panic!("fixture supports associative I64 operations"),
        };
        let model = algebra.model(model_id).unwrap();
        let operation = model.operations[0].clone();
        let evidence = model.evidence;
        let mut registry = OperationalReassociationEvidenceRegistry::new();
        registry
            .register_validated(
                OperationalReassociationEvidence {
                    model: model_id,
                    operation_ordinal: 0,
                    operation_fingerprint: fingerprint_resolved_operation(&operation, &structures),
                    operation,
                    representation: RepresentationSemanticFingerprint(fingerprint_structure(
                        i64_structure,
                        &structures,
                    )),
                    target: TargetLayoutFingerprint(7),
                    associativity_law: LawId::MonoidAssociativity,
                    associativity_evidence: evidence,
                    evidence_policy: EvidencePolicy::Standard,
                    operation_semantics: ConcreteOperationSemantics::Integer(
                        IntegerOperationSemanticsFingerprint::WRAPPING_I64,
                    ),
                    status_behavior: ReassociationStatusBehavior::Neutral,
                    trap_behavior: ReassociationTrapBehavior::NonTrapping,
                    allocation_behavior: ReassociationAllocationBehavior::AllocationFree,
                    ownership_behavior: ReassociationOwnershipBehavior::OwnershipNeutral,
                    floating_policy_requirement: FloatingPointOptimizationPolicyRequirement::NONE,
                    active_floating_policy: FloatingPointOptimizationPolicy::STRICT_IEEE,
                },
                &algebra,
                &structures,
            )
            .unwrap();

        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let primitive_node = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[primitive_node] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        module.static_operation_evidence[primitive_node] = Some(StaticOperationEvidenceSelection {
            model: model_id,
            evidence,
            operation_ordinal: 0,
        });
        let operands = (1..=operand_count)
            .map(|value| {
                let node = module.graph.add_node(
                    MonoCatNode::CatConstant(value.to_string()),
                    SourceAnchor::Synthetic,
                );
                module.node_signatures[node] = Some(ConcreteMorphismSignature {
                    source: unit,
                    target: i64_structure,
                });
                node
            })
            .collect::<Vec<_>>();
        let root = operands
            .iter()
            .copied()
            .reduce(|left, right| {
                combine(
                    &mut module,
                    primitive_node,
                    left,
                    right,
                    unit,
                    pair,
                    i64_structure,
                )
            })
            .unwrap();
        let mut definitions = PrimaryMap::new();
        let definition = definitions.push(MonoCatDefinition {
            name: "associative_fixture".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: Some(ConcreteMorphismSignature {
                source: unit,
                target: i64_structure,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        module.definitions = definitions;
        Fixture {
            module,
            structures,
            algebra,
            models,
            definition,
            registry,
            primitive: primitive_node,
            unit,
            i64_structure,
            pair,
        }
    }

    fn combine(
        module: &mut MonoCatModule,
        primitive: MonoCatId,
        left: MonoCatId,
        right: MonoCatId,
        unit: crate::pcg::ids::StructureId,
        pair: crate::pcg::ids::StructureId,
        i64_structure: crate::pcg::ids::StructureId,
    ) -> MonoCatId {
        let fanout = module.graph.add_node(
            MonoCatNode::CatFanout { left, right },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[fanout] = Some(ConcreteMorphismSignature {
            source: unit,
            target: pair,
        });
        let compose = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: primitive,
                inner: fanout,
            },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[compose] = Some(ConcreteMorphismSignature {
            source: unit,
            target: i64_structure,
        });
        compose
    }

    #[test]
    fn unshared_eight_operand_tree_generates_four_certified_ordered_schedules() {
        let fixture = fixture(PrimitiveId::I64AddWrapping, 8);
        let plans = discover_associative_plans(
            &fixture.module,
            fixture.definition,
            &fixture.registry,
            &fixture.structures,
        );
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].operands.len(), 8);
        let source_hashes = plans[0]
            .operands
            .iter()
            .map(|operand| {
                fingerprint_mono_expression(&fixture.module, *operand, &fixture.structures).unwrap()
            })
            .collect::<Vec<_>>();
        let mut target_hashes = BTreeSet::new();
        for schedule in [
            AssociativeSchedule::Original,
            AssociativeSchedule::LeftAssociated,
            AssociativeSchedule::RightAssociated,
            AssociativeSchedule::Balanced,
        ] {
            let mut target = fixture.module.clone();
            let root = materialize_schedule(&mut target, &plans[0], schedule).unwrap();
            let certificate = make_scheduling_certificate(
                &fixture.module,
                &target,
                &plans[0],
                root,
                schedule,
                &fixture.registry,
                &fixture.structures,
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            )
            .unwrap();
            verify_scheduling_certificate(
                &fixture.module,
                &target,
                &plans[0],
                root,
                &certificate,
                &fixture.registry,
                &fixture.structures,
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            )
            .unwrap();
            assert_eq!(certificate.ordered_operand_hashes.as_ref(), source_hashes);
            target_hashes.insert(certificate.target_hash);
        }
        // Original and left-associated are identical for this fixture; the
        // bounded scheduler deduplicates them before physical planning.
        assert_eq!(target_hashes.len(), 3);
    }

    #[test]
    fn shared_intermediate_is_a_fixed_leaf_and_is_never_duplicated() {
        let mut fixture = fixture(PrimitiveId::I64AddWrapping, 3);
        let shared = fixture.module.definitions[fixture.definition].root;
        let four = fixture.module.graph.add_node(
            MonoCatNode::CatConstant("4".into()),
            SourceAnchor::Synthetic,
        );
        fixture.module.node_signatures[four] = Some(ConcreteMorphismSignature {
            source: fixture.unit,
            target: fixture.i64_structure,
        });
        let five = fixture.module.graph.add_node(
            MonoCatNode::CatConstant("5".into()),
            SourceAnchor::Synthetic,
        );
        fixture.module.node_signatures[five] = Some(ConcreteMorphismSignature {
            source: fixture.unit,
            target: fixture.i64_structure,
        });
        let parent = combine(
            &mut fixture.module,
            fixture.primitive,
            shared,
            four,
            fixture.unit,
            fixture.pair,
            fixture.i64_structure,
        );
        let parent = combine(
            &mut fixture.module,
            fixture.primitive,
            parent,
            five,
            fixture.unit,
            fixture.pair,
            fixture.i64_structure,
        );
        let observe = fixture.module.graph.add_node(
            MonoCatNode::CatFanout {
                left: parent,
                right: shared,
            },
            SourceAnchor::Synthetic,
        );
        fixture.module.node_signatures[observe] = Some(ConcreteMorphismSignature {
            source: fixture.unit,
            target: fixture.pair,
        });
        fixture.module.definitions[fixture.definition].root = observe;
        let plans = discover_associative_plans(
            &fixture.module,
            fixture.definition,
            &fixture.registry,
            &fixture.structures,
        );
        let parent_plan = plans
            .iter()
            .find(|plan| plan.operands.contains(&shared))
            .expect("parent tree treats shared combine as a leaf");
        assert_eq!(parent_plan.operands.len(), 3);
        assert!(parent_plan.leaf_proofs.iter().any(|proof| {
            proof.expression
                == fingerprint_mono_expression(&fixture.module, shared, &fixture.structures)
                    .unwrap()
                && !proof.expanded
                && proof.use_summary.out_of_region_uses > 0
        }));
    }

    #[test]
    fn scheduling_certificate_rejects_only_law_tampering_and_accepts_restoration() {
        let fixture = fixture(PrimitiveId::I64MulWrapping, 4);
        let plan = discover_associative_plans(
            &fixture.module,
            fixture.definition,
            &fixture.registry,
            &fixture.structures,
        )
        .remove(0);
        let mut target = fixture.module.clone();
        let root = materialize_schedule(&mut target, &plan, AssociativeSchedule::Balanced).unwrap();
        let mut certificate = make_scheduling_certificate(
            &fixture.module,
            &target,
            &plan,
            root,
            AssociativeSchedule::Balanced,
            &fixture.registry,
            &fixture.structures,
            crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
        )
        .unwrap();
        let verify = |certificate: &AssociativeSchedulingCertificate| {
            verify_scheduling_certificate(
                &fixture.module,
                &target,
                &plan,
                root,
                certificate,
                &fixture.registry,
                &fixture.structures,
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            )
        };
        assert_eq!(verify(&certificate), Ok(()));
        let original_law = certificate.associativity_law;
        assert_eq!(original_law, LawId::MonoidAssociativity);
        certificate.associativity_law = LawId::MonoidLeftUnit;
        assert_eq!(
            verify(&certificate),
            Err(AssociativeSchedulingError::EvidenceOrPolicyMismatch)
        );
        certificate.associativity_law = original_law;
        assert_eq!(verify(&certificate), Ok(()));
    }

    #[test]
    fn scheduling_certificate_rejects_reordered_operands_and_wrong_policy() {
        let fixture = fixture(PrimitiveId::I64MulWrapping, 4);
        let plan = discover_associative_plans(
            &fixture.module,
            fixture.definition,
            &fixture.registry,
            &fixture.structures,
        )
        .remove(0);
        let mut target = fixture.module.clone();
        let root = materialize_schedule(&mut target, &plan, AssociativeSchedule::Balanced).unwrap();
        let mut certificate = make_scheduling_certificate(
            &fixture.module,
            &target,
            &plan,
            root,
            AssociativeSchedule::Balanced,
            &fixture.registry,
            &fixture.structures,
            crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
        )
        .unwrap();
        certificate.ordered_operand_hashes.swap(0, 1);
        assert_eq!(
            verify_scheduling_certificate(
                &fixture.module,
                &target,
                &plan,
                root,
                &certificate,
                &fixture.registry,
                &fixture.structures,
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            ),
            Err(AssociativeSchedulingError::OperandOrOperationMismatch)
        );
        certificate.ordered_operand_hashes.swap(0, 1);
        certificate.floating_policy.allow_reassociation = true;
        assert_eq!(
            verify_scheduling_certificate(
                &fixture.module,
                &target,
                &plan,
                root,
                &certificate,
                &fixture.registry,
                &fixture.structures,
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            ),
            Err(AssociativeSchedulingError::EvidenceOrPolicyMismatch)
        );
        certificate.floating_policy.allow_reassociation = false;
        certificate
            .resource_failure_semantics
            .allocation_failure = crate::compiler::operational_semantics::ResourceFailureObservability::OutsideContextualEquivalence;
        assert_eq!(
            verify_scheduling_certificate(
                &fixture.module,
                &target,
                &plan,
                root,
                &certificate,
                &fixture.registry,
                &fixture.structures,
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            ),
            Err(AssociativeSchedulingError::EvidenceOrPolicyMismatch)
        );
    }

    #[test]
    fn physically_identical_operations_from_different_models_do_not_merge() {
        let mut fixture = fixture(PrimitiveId::I64AddWrapping, 3);
        let root = fixture.module.definitions[fixture.definition].root;
        let MonoCatNode::CatCompose { inner, .. } = fixture.module.graph.nodes[root].clone() else {
            panic!("combine root")
        };
        let MonoCatNode::CatFanout { left, .. } = fixture.module.graph.nodes[inner].clone() else {
            panic!("fanout")
        };
        let MonoCatNode::CatCompose { outer, .. } = fixture.module.graph.nodes[left].clone() else {
            panic!("nested combine")
        };
        fixture.module.static_operation_evidence[outer] = Some(StaticOperationEvidenceSelection {
            model: fixture.models.additive_group,
            evidence: fixture
                .algebra
                .model(fixture.models.additive_group)
                .unwrap()
                .evidence,
            operation_ordinal: 0,
        });
        // The registry contains only AdditiveMonoidI64 authorization, so the
        // operation with the same primitive but a different model fails closed.
        assert!(
            discover_associative_plans(
                &fixture.module,
                fixture.definition,
                &fixture.registry,
                &fixture.structures,
            )
            .is_empty()
        );
    }
}
