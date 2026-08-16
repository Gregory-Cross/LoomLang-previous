//! Certified allocation-neutral `Option` traversal fusion.
//!
//! The pilot recognizes only explicitly registered applications of one exact
//! `Functor<Option>` model. A canonical application is represented by the
//! existing coproduct combinators; structurally similar case trees without the
//! semantic registration are deliberately ineligible.

use crate::compiler::evidence::{
    AlgebraicTheory, EvidencePolicy, EvidenceRegistry, EvidenceStatus, ResolvedOperation,
    TheoryLaw, TheoryOperation,
};
use crate::compiler::operational_semantics::{
    ResourceFailureSemantics, TraversalExecutionContract,
};
use crate::compiler::optimizer_fingerprint::{
    ModelSemanticFingerprint, ResolvedOperationFingerprint, ResourceFailureSemanticsFingerprint,
    StableCallableFingerprint, StableCandidateFingerprint, StableHashWriter,
    TraversalExecutionContractFingerprint, TraversalFusionEvidenceFingerprint,
    fingerprint_resolved_operation, fingerprint_resource_failure_semantics, fingerprint_structure,
    fingerprint_traversal_contract,
};
#[cfg(feature = "laminar-matroid-pilot")]
use crate::compiler::site_accounting::{
    BoundaryValueClass, BoundaryValueUse, OptimizationOperationFingerprint, OptimizationSiteId,
    SiteSsaFootprint, StableSourceRegionFingerprint, VariantDispatchMetrics,
};
use crate::compiler::traversal_fusion::{
    TraversalFusionEvidenceRegistry, ValidatedTraversalFusionEvidence,
};
use crate::egraph::typed_pilot::LawId;
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, ModelId, MonoCatId, TraversalFusionEvidenceId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use cranelift_entity::SecondaryMap;
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedCallableIdentity {
    pub expression: MonoCatId,
    pub fingerprint: StableCallableFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedTraversalApplication {
    pub functor_model: ModelId,
    pub traversal_operation: ResolvedOperation,
    pub source_signature: ConcreteMorphismSignature,
    pub function: ResolvedCallableIdentity,
    pub input: MonoCatId,
    pub contract: TraversalExecutionContract,
    pub fusion_evidence: TraversalFusionEvidenceId,
}

#[derive(Clone, Debug, Default)]
pub struct OptionTraversalApplicationRegistry {
    applications: SecondaryMap<MonoCatId, Option<ResolvedTraversalApplication>>,
}

impl OptionTraversalApplicationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, root: MonoCatId, application: ResolvedTraversalApplication) {
        self.applications[root] = Some(application);
    }

    pub fn get(&self, root: MonoCatId) -> Option<&ResolvedTraversalApplication> {
        self.applications.get(root).and_then(Option::as_ref)
    }

    pub fn contains_any(&self, nodes: &[MonoCatId]) -> bool {
        nodes.iter().any(|node| self.get(*node).is_some())
    }
}

#[derive(Clone, Debug)]
pub struct RegisteredOptionFunctorModel {
    pub model: ModelId,
    pub map_operation: ResolvedOperation,
}

pub fn register_option_functor_model(
    registry: &mut EvidenceRegistry,
    option_carrier: crate::pcg::ids::StructureId,
    status: EvidenceStatus,
) -> RegisteredOptionFunctorModel {
    let signature = ConcreteMorphismSignature {
        source: option_carrier,
        target: option_carrier,
    };
    let operation = ResolvedOperation::Intrinsic {
        primitive: PrimitiveId::OptionMap,
        signature: signature.clone(),
        arity: 2,
    };
    let theory = registry.register_theory(AlgebraicTheory {
        name: "OptionFunctor".into(),
        sort_count: 1,
        operations: Box::new([TheoryOperation {
            name: "map".into(),
            signature,
        }]),
        laws: Box::new([TheoryLaw {
            name: "functor_composition".into(),
        }]),
    });
    let model = registry
        .register_model(
            "CanonicalOptionFunctor",
            theory,
            Box::new([option_carrier]),
            Box::new([operation.clone()]),
            true,
            status,
        )
        .expect("canonical Option model is well formed");
    RegisteredOptionFunctorModel {
        model,
        map_operation: operation,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OptionFusionError {
    #[error("the Option traversal application is not in canonical registered form")]
    InvalidApplicationShape,
    #[error("the callable is not a pure total allocation- and ownership-neutral static expression")]
    IneligibleCallable,
    #[error("the traversal model, operation, contract, or evidence does not match")]
    EvidenceMismatch,
    #[error("the Option carrier is not the direct Some(A) + None(Unit) representation")]
    InvalidOptionCarrier,
    #[error("the nested traversal intermediate has an executable external consumer")]
    SharedIntermediate,
    #[error("the fusion certificate does not replay")]
    CertificateMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionFusionPlan {
    pub root: MonoCatId,
    pub inner_root: MonoCatId,
    pub input: MonoCatId,
    pub outer_function: ResolvedCallableIdentity,
    pub inner_function: ResolvedCallableIdentity,
    pub functor_model: ModelId,
    pub traversal_operation: ResolvedOperation,
    pub fusion_evidence: TraversalFusionEvidenceId,
    pub contract: TraversalExecutionContract,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TraversalFusionCertificate {
    pub source_hash: StableCandidateFingerprint,
    pub target_hash: StableCandidateFingerprint,
    pub functor_model: ModelSemanticFingerprint,
    pub map_operation: ResolvedOperationFingerprint,
    pub fusion_evidence: TraversalFusionEvidenceFingerprint,
    pub outer_function: StableCallableFingerprint,
    pub inner_function: StableCallableFingerprint,
    pub source_contract: TraversalExecutionContractFingerprint,
    pub target_contract: TraversalExecutionContractFingerprint,
    pub resource_semantics: ResourceFailureSemanticsFingerprint,
    pub input_hash: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OptionFusionCandidateKind {
    Original,
    Fused,
}

fn signature(module: &MonoCatModule, node: MonoCatId) -> Option<ConcreteMorphismSignature> {
    module.node_signatures.get(node).and_then(Clone::clone)
}

fn is_trivial_i64_structure(
    structure: crate::pcg::ids::StructureId,
    structures: &StructureGraph,
) -> bool {
    match structures.nodes.get(structure) {
        Some(ConcreteStructure::Unit)
        | Some(ConcreteStructure::Scalar(ScalarStructure::I64 | ScalarStructure::MachineI64)) => {
            true
        }
        Some(ConcreteStructure::Product { fields }) => fields
            .iter()
            .all(|field| is_trivial_i64_structure(*field, structures)),
        _ => false,
    }
}

fn canonical_subgraph_fingerprint(
    module: &MonoCatModule,
    root: MonoCatId,
    structures: &StructureGraph,
) -> Result<StableCandidateFingerprint, OptionFusionError> {
    fn visit(
        module: &MonoCatModule,
        node: MonoCatId,
        structures: &StructureGraph,
        visiting: &mut HashSet<MonoCatId>,
        writer: &mut StableHashWriter,
    ) -> Result<(), OptionFusionError> {
        if !visiting.insert(node) {
            return Err(OptionFusionError::InvalidApplicationShape);
        }
        let signature =
            signature(module, node).ok_or(OptionFusionError::InvalidApplicationShape)?;
        fingerprint_structure(signature.source, structures).write_canonical(writer);
        fingerprint_structure(signature.target, structures).write_canonical(writer);
        match &module.graph.nodes[node] {
            MonoCatNode::CatIdentity => writer.write_u8(0),
            MonoCatNode::CatCompose { outer, inner } => {
                writer.write_u8(1);
                visit(module, *outer, structures, visiting, writer)?;
                visit(module, *inner, structures, visiting, writer)?;
            }
            MonoCatNode::CatFanout { left, right } => {
                writer.write_u8(2);
                visit(module, *left, structures, visiting, writer)?;
                visit(module, *right, structures, visiting, writer)?;
            }
            MonoCatNode::CatInl => writer.write_u8(3),
            MonoCatNode::CatInr => writer.write_u8(4),
            MonoCatNode::CatCase { left, right } => {
                writer.write_u8(5);
                visit(module, *left, structures, visiting, writer)?;
                visit(module, *right, structures, visiting, writer)?;
            }
            MonoCatNode::CatPrimitive { primitive, arity } => {
                writer.write_u8(6);
                writer.write_str(primitive.source_name());
                writer.write_len(*arity);
            }
            MonoCatNode::CatConstant(value) => {
                writer.write_u8(7);
                writer.write_i64(
                    value
                        .parse::<i64>()
                        .map_err(|_| OptionFusionError::InvalidApplicationShape)?,
                );
            }
            _ => return Err(OptionFusionError::InvalidApplicationShape),
        }
        visiting.remove(&node);
        Ok(())
    }

    let mut writer = StableHashWriter::new("loom.optimizer.option-subgraph");
    visit(module, root, structures, &mut HashSet::new(), &mut writer)?;
    Ok(writer.finish())
}

fn validate_initial_callable(
    module: &MonoCatModule,
    root: MonoCatId,
    structures: &StructureGraph,
) -> Result<ResolvedCallableIdentity, OptionFusionError> {
    fn validate(
        module: &MonoCatModule,
        node: MonoCatId,
        structures: &StructureGraph,
        visiting: &mut HashSet<MonoCatId>,
    ) -> Result<(), OptionFusionError> {
        if !visiting.insert(node) {
            return Err(OptionFusionError::IneligibleCallable);
        }
        let sig = signature(module, node).ok_or(OptionFusionError::IneligibleCallable)?;
        if !is_trivial_i64_structure(sig.source, structures)
            || !is_trivial_i64_structure(sig.target, structures)
        {
            return Err(OptionFusionError::IneligibleCallable);
        }
        match &module.graph.nodes[node] {
            MonoCatNode::CatIdentity | MonoCatNode::CatConstant(_) => {}
            MonoCatNode::CatCompose { outer, inner }
            | MonoCatNode::CatFanout {
                left: outer,
                right: inner,
            } => {
                validate(module, *outer, structures, visiting)?;
                validate(module, *inner, structures, visiting)?;
            }
            MonoCatNode::CatPrimitive { primitive, .. }
                if matches!(
                    primitive,
                    PrimitiveId::I64AddWrapping
                        | PrimitiveId::I64MulWrapping
                        | PrimitiveId::I64NegWrapping
                        | PrimitiveId::I64Eq
                        | PrimitiveId::I64Ne
                        | PrimitiveId::I64Lt
                        | PrimitiveId::I64Le
                        | PrimitiveId::I64Gt
                        | PrimitiveId::I64Ge
                ) => {}
            _ => return Err(OptionFusionError::IneligibleCallable),
        }
        visiting.remove(&node);
        Ok(())
    }
    validate(module, root, structures, &mut HashSet::new())?;
    Ok(ResolvedCallableIdentity {
        expression: root,
        fingerprint: StableCallableFingerprint(canonical_subgraph_fingerprint(
            module, root, structures,
        )?),
    })
}

fn validate_option_carrier(
    option: crate::pcg::ids::StructureId,
    element: crate::pcg::ids::StructureId,
    structures: &StructureGraph,
) -> Result<(), OptionFusionError> {
    let Some(ConcreteStructure::Sum { variants }) = structures.nodes.get(option) else {
        return Err(OptionFusionError::InvalidOptionCarrier);
    };
    if variants.len() != 2
        || variants[0] != element
        || !matches!(
            structures.nodes.get(variants[1]),
            Some(ConcreteStructure::Unit)
        )
    {
        return Err(OptionFusionError::InvalidOptionCarrier);
    }
    Ok(())
}

fn recognize_application_shape(
    module: &MonoCatModule,
    root: MonoCatId,
    application: &ResolvedTraversalApplication,
    structures: &StructureGraph,
) -> Result<(), OptionFusionError> {
    let root_signature =
        signature(module, root).ok_or(OptionFusionError::InvalidApplicationShape)?;
    if root_signature != application.source_signature {
        return Err(OptionFusionError::InvalidApplicationShape);
    }
    let MonoCatNode::CatCompose { outer, inner } = module.graph.nodes[root] else {
        return Err(OptionFusionError::InvalidApplicationShape);
    };
    if inner != application.input {
        return Err(OptionFusionError::InvalidApplicationShape);
    }
    let MonoCatNode::CatCase { left, right } = module.graph.nodes[outer] else {
        return Err(OptionFusionError::InvalidApplicationShape);
    };
    let MonoCatNode::CatCompose {
        outer: injection,
        inner: function,
    } = module.graph.nodes[left]
    else {
        return Err(OptionFusionError::InvalidApplicationShape);
    };
    if function != application.function.expression
        || !matches!(module.graph.nodes[injection], MonoCatNode::CatInl)
        || !matches!(module.graph.nodes[right], MonoCatNode::CatInr)
    {
        return Err(OptionFusionError::InvalidApplicationShape);
    }
    let callable = validate_initial_callable(module, function, structures)?;
    if callable != application.function {
        return Err(OptionFusionError::InvalidApplicationShape);
    }
    let function_signature =
        signature(module, function).ok_or(OptionFusionError::InvalidApplicationShape)?;
    let input_signature =
        signature(module, application.input).ok_or(OptionFusionError::InvalidApplicationShape)?;
    validate_option_carrier(
        input_signature.target,
        function_signature.source,
        structures,
    )?;
    validate_option_carrier(root_signature.target, function_signature.target, structures)?;
    Ok(())
}

pub fn materialize_registered_option_map(
    module: &mut MonoCatModule,
    function: MonoCatId,
    input: MonoCatId,
    functor_model: ModelId,
    traversal_operation: ResolvedOperation,
    contract: TraversalExecutionContract,
    fusion_evidence: TraversalFusionEvidenceId,
    structures: &StructureGraph,
    provenance_rule: &'static str,
) -> Result<(MonoCatId, ResolvedTraversalApplication), OptionFusionError> {
    let function_signature =
        signature(module, function).ok_or(OptionFusionError::InvalidApplicationShape)?;
    let input_signature =
        signature(module, input).ok_or(OptionFusionError::InvalidApplicationShape)?;
    validate_option_carrier(
        input_signature.target,
        function_signature.source,
        structures,
    )?;
    if function_signature.source != function_signature.target {
        return Err(OptionFusionError::InvalidOptionCarrier);
    }
    let option = input_signature.target;
    let anchor = SourceAnchor::Derived {
        old_id: input.as_u32(),
        rule: provenance_rule,
    };
    let inl = module.graph.add_node(MonoCatNode::CatInl, anchor.clone());
    module.node_signatures[inl] = Some(ConcreteMorphismSignature {
        source: function_signature.target,
        target: option,
    });
    let some = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: inl,
            inner: function,
        },
        anchor.clone(),
    );
    module.node_signatures[some] = Some(ConcreteMorphismSignature {
        source: function_signature.source,
        target: option,
    });
    let none = module.graph.add_node(MonoCatNode::CatInr, anchor.clone());
    let none_carrier = match &structures.nodes[option] {
        ConcreteStructure::Sum { variants } => variants[1],
        _ => return Err(OptionFusionError::InvalidOptionCarrier),
    };
    module.node_signatures[none] = Some(ConcreteMorphismSignature {
        source: none_carrier,
        target: option,
    });
    let case = module.graph.add_node(
        MonoCatNode::CatCase {
            left: some,
            right: none,
        },
        anchor.clone(),
    );
    module.node_signatures[case] = Some(ConcreteMorphismSignature {
        source: option,
        target: option,
    });
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: case,
            inner: input,
        },
        anchor,
    );
    let source_signature = ConcreteMorphismSignature {
        source: input_signature.source,
        target: option,
    };
    module.node_signatures[root] = Some(source_signature.clone());
    let application = ResolvedTraversalApplication {
        functor_model,
        traversal_operation,
        source_signature,
        function: validate_initial_callable(module, function, structures)?,
        input,
        contract,
        fusion_evidence,
    };
    recognize_application_shape(module, root, &application, structures)?;
    Ok((root, application))
}

fn validate_application_evidence<'a>(
    application: &ResolvedTraversalApplication,
    evidence_registry: &'a TraversalFusionEvidenceRegistry,
    structures: &StructureGraph,
    active_resource_semantics: ResourceFailureSemantics,
) -> Result<&'a ValidatedTraversalFusionEvidence, OptionFusionError> {
    let validated = evidence_registry
        .get(application.fusion_evidence)
        .ok_or(OptionFusionError::EvidenceMismatch)?;
    if validated.evidence.functor_model != application.functor_model
        || validated.evidence.map_operation != application.traversal_operation
        || validated.evidence.map_operation_fingerprint
            != fingerprint_resolved_operation(&application.traversal_operation, structures)
        || validated.evidence.functor_composition_law != LawId::FunctorComposition
        || validated.evidence.evidence_policy != EvidencePolicy::Certified
        || validated.evidence.source_contract != application.contract
        || validated.evidence.fused_contract != application.contract
        || validated.evidence.resource_failure_semantics != active_resource_semantics
        || application.contract != TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION
    {
        return Err(OptionFusionError::EvidenceMismatch);
    }
    Ok(validated)
}

fn definition_use_counts(module: &MonoCatModule, root: MonoCatId) -> BTreeMap<MonoCatId, u32> {
    fn visit(module: &MonoCatModule, node: MonoCatId, counts: &mut BTreeMap<MonoCatId, u32>) {
        module.graph.nodes[node].visit_children(|child| {
            *counts.entry(child).or_default() += 1;
            visit(module, child, counts);
        });
    }
    let mut counts = BTreeMap::new();
    visit(module, root, &mut counts);
    counts
}

/// Implements `impl:OPT-OPTION-FUSION-VALIDATOR`.
/// Requirement: `OPT-OPTION-FUSION-001`.
pub fn discover_option_fusion_plans(
    module: &MonoCatModule,
    definition_root: MonoCatId,
    applications: &OptionTraversalApplicationRegistry,
    evidence: &TraversalFusionEvidenceRegistry,
    structures: &StructureGraph,
    resource_semantics: ResourceFailureSemantics,
) -> Vec<OptionFusionPlan> {
    let uses = definition_use_counts(module, definition_root);
    let mut reachable = Vec::new();
    fn collect(module: &MonoCatModule, node: MonoCatId, output: &mut Vec<MonoCatId>) {
        output.push(node);
        module.graph.nodes[node].visit_children(|child| collect(module, child, output));
    }
    collect(module, definition_root, &mut reachable);
    reachable.sort_by_key(|node| node.as_u32());
    reachable.dedup();
    reachable
        .into_iter()
        .filter_map(|root| {
            let outer = applications.get(root)?;
            let inner = applications.get(outer.input)?;
            if uses.get(&outer.input).copied().unwrap_or(0) != 1
                || outer.functor_model != inner.functor_model
                || outer.traversal_operation != inner.traversal_operation
                || outer.fusion_evidence != inner.fusion_evidence
                || outer.contract != inner.contract
                || recognize_application_shape(module, root, outer, structures).is_err()
                || recognize_application_shape(module, outer.input, inner, structures).is_err()
                || validate_application_evidence(outer, evidence, structures, resource_semantics)
                    .is_err()
                || validate_application_evidence(inner, evidence, structures, resource_semantics)
                    .is_err()
            {
                return None;
            }
            Some(OptionFusionPlan {
                root,
                inner_root: outer.input,
                input: inner.input,
                outer_function: outer.function,
                inner_function: inner.function,
                functor_model: outer.functor_model,
                traversal_operation: outer.traversal_operation.clone(),
                fusion_evidence: outer.fusion_evidence,
                contract: outer.contract,
            })
        })
        .collect()
}

/// Implements `impl:OPT-OPTION-DISPATCH-METRIC`.
/// Requirement: `OPT-OPTION-DISPATCH-METRIC-001`.
#[cfg(feature = "laminar-matroid-pilot")]
pub fn option_variant_dispatch_metrics(
    module: &MonoCatModule,
    root: MonoCatId,
    applications: &OptionTraversalApplicationRegistry,
    structures: &StructureGraph,
) -> VariantDispatchMetrics {
    fn visit(
        module: &MonoCatModule,
        node: MonoCatId,
        applications: &OptionTraversalApplicationRegistry,
        structures: &StructureGraph,
        seen: &mut HashSet<MonoCatId>,
        dispatches: &mut u32,
    ) {
        if !seen.insert(node) {
            return;
        }
        if applications.get(node).is_some_and(|application| {
            recognize_application_shape(module, node, application, structures).is_ok()
        }) {
            *dispatches = dispatches.saturating_add(1);
        }
        module.graph.nodes[node].visit_children(|child| {
            visit(module, child, applications, structures, seen, dispatches);
        });
    }

    let mut option_variant_dispatches = 0;
    visit(
        module,
        root,
        applications,
        structures,
        &mut HashSet::new(),
        &mut option_variant_dispatches,
    );
    VariantDispatchMetrics {
        option_discriminant_loads: option_variant_dispatches,
        option_tag_tests: option_variant_dispatches,
        option_variant_dispatches,
        conditional_branch_instructions: 0,
        branchless_select_instructions: 0,
    }
}

#[cfg(feature = "laminar-matroid-pilot")]
fn stable_definition_path(
    module: &MonoCatModule,
    root: MonoCatId,
    target: MonoCatId,
) -> Option<Vec<u32>> {
    fn visit(
        module: &MonoCatModule,
        node: MonoCatId,
        target: MonoCatId,
        path: &mut Vec<u32>,
        active: &mut HashSet<MonoCatId>,
        best: &mut Option<Vec<u32>>,
    ) {
        if node == target {
            if best
                .as_ref()
                .is_none_or(|current| path.as_slice() < current.as_slice())
            {
                *best = Some(path.clone());
            }
            return;
        }
        if !active.insert(node) {
            return;
        }
        let mut children = Vec::new();
        module.graph.nodes[node].visit_children(|child| children.push(child));
        for (ordinal, child) in children.into_iter().enumerate() {
            path.push(u32::try_from(ordinal).unwrap_or(u32::MAX));
            visit(module, child, target, path, active, best);
            path.pop();
        }
        active.remove(&node);
    }
    let mut best = None;
    visit(
        module,
        root,
        target,
        &mut Vec::new(),
        &mut HashSet::new(),
        &mut best,
    );
    best
}

#[cfg(feature = "laminar-matroid-pilot")]
fn stable_path_fingerprint(
    definition_name: &str,
    path: &[u32],
    domain: &str,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new(domain);
    writer.write_str(definition_name);
    writer.write_len(path.len());
    for ordinal in path {
        writer.write_u32(*ordinal);
    }
    writer.finish()
}

#[cfg(feature = "laminar-matroid-pilot")]
fn application_interior_nodes(
    module: &MonoCatModule,
    root: MonoCatId,
) -> Result<[MonoCatId; 5], OptionFusionError> {
    let MonoCatNode::CatCompose { outer, .. } = module.graph.nodes[root] else {
        return Err(OptionFusionError::InvalidApplicationShape);
    };
    let MonoCatNode::CatCase { left, right } = module.graph.nodes[outer] else {
        return Err(OptionFusionError::InvalidApplicationShape);
    };
    let MonoCatNode::CatCompose {
        outer: injection, ..
    } = module.graph.nodes[left]
    else {
        return Err(OptionFusionError::InvalidApplicationShape);
    };
    Ok([root, outer, left, injection, right])
}

/// Builds the stable site identity and def-use footprint for one exact Option
/// fusion. Local `MonoCatId` and `DefId` values are used only to inspect the
/// owning definition and never enter a stable fingerprint.
#[cfg(feature = "laminar-matroid-pilot")]
pub fn describe_option_fusion_site(
    module: &MonoCatModule,
    definition: DefId,
    plan: &OptionFusionPlan,
    structures: &StructureGraph,
) -> Result<(OptimizationSiteId, SiteSsaFootprint), OptionFusionError> {
    let definition_record = &module.definitions[definition];
    let definition_root = definition_record.root;
    let root_path = stable_definition_path(module, definition_root, plan.root)
        .ok_or(OptionFusionError::InvalidApplicationShape)?;
    let source_region = StableSourceRegionFingerprint(stable_path_fingerprint(
        &definition_record.name,
        &root_path,
        "loom.optimizer.option-fusion-site-region",
    ));
    let operation = OptimizationOperationFingerprint(
        fingerprint_resolved_operation(&plan.traversal_operation, structures).0,
    );
    let site = OptimizationSiteId {
        function: definition,
        source_region,
        operation,
    };
    let mut internal_nodes = BTreeMap::<StableCandidateFingerprint, ()>::new();
    for local in application_interior_nodes(module, plan.root)?
        .into_iter()
        .chain(application_interior_nodes(module, plan.inner_root)?)
    {
        let path = stable_definition_path(module, definition_root, local)
            .ok_or(OptionFusionError::InvalidApplicationShape)?;
        internal_nodes.insert(
            stable_path_fingerprint(
                &definition_record.name,
                &path,
                "loom.optimizer.option-fusion-interior-node",
            ),
            (),
        );
    }
    let internal_nodes = internal_nodes
        .into_keys()
        .collect::<std::collections::BTreeSet<_>>();
    let input_hash = canonical_subgraph_fingerprint(module, plan.input, structures)?;
    let output_hash = stable_path_fingerprint(
        &definition_record.name,
        &root_path,
        "loom.optimizer.option-fusion-output",
    );
    let mut abi_writer = StableHashWriter::new("loom.optimizer.option-fusion-function-abi");
    let abi = definition_record
        .signature
        .as_ref()
        .ok_or(OptionFusionError::InvalidApplicationShape)?;
    fingerprint_structure(abi.source, structures).write_canonical(&mut abi_writer);
    fingerprint_structure(abi.target, structures).write_canonical(&mut abi_writer);
    let abi_fingerprint = abi_writer.finish();
    Ok((
        site,
        SiteSsaFootprint {
            internal_definitions: internal_nodes.clone(),
            internal_nodes,
            boundary_inputs: Box::new([BoundaryValueUse {
                value: input_hash,
                class: BoundaryValueClass::BorrowedUnchanged,
            }]),
            boundary_outputs: std::collections::BTreeSet::from([output_hash]),
            control_predicates: std::collections::BTreeSet::from([output_hash]),
            rewritten_control_predicates: std::collections::BTreeSet::from([output_hash]),
            recognition_root: Some(output_hash),
            abi_before: Some(abi_fingerprint),
            abi_after: Some(abi_fingerprint),
            ..SiteSsaFootprint::default()
        },
    ))
}

pub fn materialize_fused_option_plan(
    module: &mut MonoCatModule,
    plan: &OptionFusionPlan,
    structures: &StructureGraph,
) -> Result<(MonoCatId, ResolvedTraversalApplication), OptionFusionError> {
    let inner_signature = signature(module, plan.inner_function.expression)
        .ok_or(OptionFusionError::InvalidApplicationShape)?;
    let outer_signature = signature(module, plan.outer_function.expression)
        .ok_or(OptionFusionError::InvalidApplicationShape)?;
    if inner_signature.target != outer_signature.source {
        return Err(OptionFusionError::InvalidApplicationShape);
    }
    let composed = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: plan.outer_function.expression,
            inner: plan.inner_function.expression,
        },
        SourceAnchor::Derived {
            old_id: plan.root.as_u32(),
            rule: "certified Option traversal fusion",
        },
    );
    module.node_signatures[composed] = Some(ConcreteMorphismSignature {
        source: inner_signature.source,
        target: outer_signature.target,
    });
    materialize_registered_option_map(
        module,
        composed,
        plan.input,
        plan.functor_model,
        plan.traversal_operation.clone(),
        plan.contract,
        plan.fusion_evidence,
        structures,
        "certified Option traversal fusion",
    )
}

pub fn make_traversal_fusion_certificate(
    source: &MonoCatModule,
    target: &MonoCatModule,
    plan: &OptionFusionPlan,
    target_root: MonoCatId,
    evidence_registry: &TraversalFusionEvidenceRegistry,
    structures: &StructureGraph,
    resource_semantics: ResourceFailureSemantics,
) -> Result<TraversalFusionCertificate, OptionFusionError> {
    let validated = evidence_registry
        .get(plan.fusion_evidence)
        .ok_or(OptionFusionError::EvidenceMismatch)?;
    Ok(TraversalFusionCertificate {
        source_hash: canonical_subgraph_fingerprint(source, plan.root, structures)?,
        target_hash: canonical_subgraph_fingerprint(target, target_root, structures)?,
        functor_model: validated.model_fingerprint,
        map_operation: fingerprint_resolved_operation(&plan.traversal_operation, structures),
        fusion_evidence: validated.fingerprint,
        outer_function: plan.outer_function.fingerprint,
        inner_function: plan.inner_function.fingerprint,
        source_contract: fingerprint_traversal_contract(plan.contract),
        target_contract: fingerprint_traversal_contract(plan.contract),
        resource_semantics: fingerprint_resource_failure_semantics(resource_semantics),
        input_hash: canonical_subgraph_fingerprint(source, plan.input, structures)?,
    })
}

/// Implements `impl:OPT-TRAVERSAL-FUSION-CERTIFICATE-CHECKER`.
/// Implements `impl:OPT-TRAVERSAL-FUSION-ORDER-VALIDATOR`.
/// Requirements: `OPT-TRAVERSAL-FUSION-CERTIFICATE-001`,
/// `OPT-TRAVERSAL-FUSION-ORDER-001`.
pub fn verify_traversal_fusion_certificate(
    source: &MonoCatModule,
    target: &MonoCatModule,
    plan: &OptionFusionPlan,
    target_root: MonoCatId,
    target_application: &ResolvedTraversalApplication,
    certificate: &TraversalFusionCertificate,
    evidence_registry: &TraversalFusionEvidenceRegistry,
    structures: &StructureGraph,
    resource_semantics: ResourceFailureSemantics,
) -> Result<(), OptionFusionError> {
    let source_outer = ResolvedTraversalApplication {
        functor_model: plan.functor_model,
        traversal_operation: plan.traversal_operation.clone(),
        source_signature: signature(source, plan.root)
            .ok_or(OptionFusionError::CertificateMismatch)?,
        function: plan.outer_function,
        input: plan.inner_root,
        contract: plan.contract,
        fusion_evidence: plan.fusion_evidence,
    };
    let source_inner = ResolvedTraversalApplication {
        source_signature: signature(source, plan.inner_root)
            .ok_or(OptionFusionError::CertificateMismatch)?,
        function: plan.inner_function,
        input: plan.input,
        ..source_outer.clone()
    };
    recognize_application_shape(source, plan.root, &source_outer, structures)?;
    recognize_application_shape(source, plan.inner_root, &source_inner, structures)?;
    recognize_application_shape(target, target_root, target_application, structures)?;
    let MonoCatNode::CatCompose { outer: case, .. } = target.graph.nodes[target_root] else {
        return Err(OptionFusionError::CertificateMismatch);
    };
    let MonoCatNode::CatCase { left, .. } = target.graph.nodes[case] else {
        return Err(OptionFusionError::CertificateMismatch);
    };
    let MonoCatNode::CatCompose {
        inner: composed, ..
    } = target.graph.nodes[left]
    else {
        return Err(OptionFusionError::CertificateMismatch);
    };
    let MonoCatNode::CatCompose { outer, inner } = target.graph.nodes[composed] else {
        return Err(OptionFusionError::CertificateMismatch);
    };
    if outer != plan.outer_function.expression
        || inner != plan.inner_function.expression
        || target_application.input != plan.input
        || target_application.functor_model != plan.functor_model
        || target_application.traversal_operation != plan.traversal_operation
        || target_application.contract != plan.contract
    {
        return Err(OptionFusionError::CertificateMismatch);
    }
    let validated = validate_application_evidence(
        target_application,
        evidence_registry,
        structures,
        resource_semantics,
    )?;
    let expected = TraversalFusionCertificate {
        source_hash: canonical_subgraph_fingerprint(source, plan.root, structures)?,
        target_hash: canonical_subgraph_fingerprint(target, target_root, structures)?,
        functor_model: validated.model_fingerprint,
        map_operation: fingerprint_resolved_operation(&plan.traversal_operation, structures),
        fusion_evidence: validated.fingerprint,
        outer_function: plan.outer_function.fingerprint,
        inner_function: plan.inner_function.fingerprint,
        source_contract: fingerprint_traversal_contract(plan.contract),
        target_contract: fingerprint_traversal_contract(plan.contract),
        resource_semantics: fingerprint_resource_failure_semantics(resource_semantics),
        input_hash: canonical_subgraph_fingerprint(source, plan.input, structures)?,
    };
    if certificate != &expected {
        return Err(OptionFusionError::CertificateMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::operational_semantics::ResourceFailureSemantics;
    use crate::compiler::traversal_fusion::{
        AllocationEquivalenceDisposition, CardinalityBehavior, ElementwisePurity,
        OperationalEquivalence, TraversalAllocationBehavior, TraversalAllocationProtocol,
        TraversalFusionEvidence, validate_traversal_fusion_evidence,
    };
    use crate::egraph::typed_pilot::PilotValue;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::ids::{DefId, StructureId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};

    struct Fixture {
        module: MonoCatModule,
        definition: DefId,
        structures: StructureGraph,
        applications: OptionTraversalApplicationRegistry,
        fusion_evidence: TraversalFusionEvidenceRegistry,
        plan: OptionFusionPlan,
    }

    fn typed_fixture(
        module: MonoCatModule,
        structures: StructureGraph,
    ) -> crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram {
        let monomorphized =
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module, structures,
            );
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
        crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap()
    }

    fn optimize_fixture_for_target(
        module: MonoCatModule,
        structures: StructureGraph,
        config: &crate::compiler::categorical_egraph::CategoricalEGraphConfig,
    ) -> crate::compiler::categorical_egraph::EGraphOptimizedMonoCatProgram {
        crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
            typed_fixture(module, structures),
            crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
            config,
        )
        .unwrap()
    }

    fn add_node(
        module: &mut MonoCatModule,
        node: MonoCatNode,
        source: StructureId,
        target: StructureId,
    ) -> MonoCatId {
        let id = module.graph.add_node(node, SourceAnchor::Synthetic);
        module.node_signatures[id] = Some(ConcreteMorphismSignature { source, target });
        id
    }

    fn unary_wrapping_operation(
        module: &mut MonoCatModule,
        primitive: PrimitiveId,
        constant: i64,
        i64_structure: StructureId,
        pair: StructureId,
    ) -> MonoCatId {
        let identity = add_node(
            module,
            MonoCatNode::CatIdentity,
            i64_structure,
            i64_structure,
        );
        let constant = add_node(
            module,
            MonoCatNode::CatConstant(constant.to_string()),
            i64_structure,
            i64_structure,
        );
        let fanout = add_node(
            module,
            MonoCatNode::CatFanout {
                left: identity,
                right: constant,
            },
            i64_structure,
            pair,
        );
        let operation = add_node(
            module,
            MonoCatNode::CatPrimitive {
                primitive,
                arity: 2,
            },
            pair,
            i64_structure,
        );
        add_node(
            module,
            MonoCatNode::CatCompose {
                outer: operation,
                inner: fanout,
            },
            i64_structure,
            i64_structure,
        )
    }

    fn fixture(some: bool) -> Fixture {
        let mut structures = StructureGraph::new();
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let pair = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![i64_structure, i64_structure],
        });
        let option = structures.nodes.push(ConcreteStructure::Sum {
            variants: smallvec::smallvec![i64_structure, unit],
        });

        let mut algebra = EvidenceRegistry::new();
        let option_model =
            register_option_functor_model(&mut algebra, option, EvidenceStatus::CertificateChecked);
        let model_evidence = algebra.model(option_model.model).unwrap().evidence;
        let fusion = validate_traversal_fusion_evidence(
            TraversalFusionEvidence {
                functor_model: option_model.model,
                map_operation_ordinal: 0,
                map_operation: option_model.map_operation.clone(),
                map_operation_fingerprint: fingerprint_resolved_operation(
                    &option_model.map_operation,
                    &structures,
                ),
                functor_composition_law: LawId::FunctorComposition,
                functor_composition_evidence: model_evidence,
                evidence_policy: EvidencePolicy::Certified,
                source_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
                fused_contract: TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
                elementwise_purity: ElementwisePurity::PureTotalNonTrapping,
                cardinality: CardinalityBehavior::Preserved,
                status_equivalence: OperationalEquivalence::Exact,
                trap_equivalence: OperationalEquivalence::Exact,
                allocation_behavior: TraversalAllocationBehavior::AllocationNeutral,
                source_allocation_protocol: TraversalAllocationProtocol::no_allocation(),
                fused_allocation_protocol: TraversalAllocationProtocol::no_allocation(),
                allocation_equivalence: AllocationEquivalenceDisposition::ExactProtocolEquivalent,
                prefix_cleanup_equivalence: OperationalEquivalence::Exact,
                publication_equivalence: OperationalEquivalence::Exact,
                failure_order_equivalence: OperationalEquivalence::Exact,
                ownership_equivalence: OperationalEquivalence::Exact,
                destruction_order_equivalence: OperationalEquivalence::Exact,
                resource_failure_semantics: ResourceFailureSemantics::EXACT,
            },
            &algebra,
            &structures,
        )
        .unwrap();
        let mut fusion_evidence = TraversalFusionEvidenceRegistry::new();
        let fusion_evidence_id = fusion_evidence.register(fusion);

        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let input_source = unit;
        let input = if some {
            let value = add_node(
                &mut module,
                MonoCatNode::CatConstant("5".into()),
                unit,
                i64_structure,
            );
            let injection = add_node(&mut module, MonoCatNode::CatInl, i64_structure, option);
            add_node(
                &mut module,
                MonoCatNode::CatCompose {
                    outer: injection,
                    inner: value,
                },
                unit,
                option,
            )
        } else {
            add_node(&mut module, MonoCatNode::CatInr, unit, option)
        };
        let inner_function = unary_wrapping_operation(
            &mut module,
            PrimitiveId::I64AddWrapping,
            1,
            i64_structure,
            pair,
        );
        let outer_function = unary_wrapping_operation(
            &mut module,
            PrimitiveId::I64MulWrapping,
            2,
            i64_structure,
            pair,
        );
        let mut applications = OptionTraversalApplicationRegistry::new();
        let (inner, inner_application) = materialize_registered_option_map(
            &mut module,
            inner_function,
            input,
            option_model.model,
            option_model.map_operation.clone(),
            TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
            fusion_evidence_id,
            &structures,
            "Option fusion test inner",
        )
        .unwrap();
        applications.register(inner, inner_application);
        let (root, outer_application) = materialize_registered_option_map(
            &mut module,
            outer_function,
            inner,
            option_model.model,
            option_model.map_operation,
            TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
            fusion_evidence_id,
            &structures,
            "Option fusion test outer",
        )
        .unwrap();
        applications.register(root, outer_application);
        // The optimization region returns the direct Option sum. Observe it
        // through a scalar result so LIR and native differential tests use the
        // already-supported direct scalar ABI rather than an indirect
        // two-component sum result.
        let some_result = add_node(
            &mut module,
            MonoCatNode::CatIdentity,
            i64_structure,
            i64_structure,
        );
        let none_result = add_node(
            &mut module,
            MonoCatNode::CatConstant("-999".into()),
            unit,
            i64_structure,
        );
        let observe = add_node(
            &mut module,
            MonoCatNode::CatCase {
                left: some_result,
                right: none_result,
            },
            option,
            i64_structure,
        );
        let definition_root = add_node(
            &mut module,
            MonoCatNode::CatCompose {
                outer: observe,
                inner: root,
            },
            input_source,
            i64_structure,
        );
        let definition = module.definitions.push(MonoCatDefinition {
            name: "option_map_fusion".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: definition_root,
            signature: Some(ConcreteMorphismSignature {
                source: input_source,
                target: i64_structure,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        crate::compiler::evidence::validate_no_static_evidence(&module).unwrap();
        let plan = discover_option_fusion_plans(
            &module,
            definition_root,
            &applications,
            &fusion_evidence,
            &structures,
            ResourceFailureSemantics::EXACT,
        )
        .pop()
        .expect("the exact nested Option traversal is eligible");
        Fixture {
            module,
            definition,
            structures,
            applications,
            fusion_evidence,
            plan,
        }
    }

    #[test]
    fn exact_option_fusion_preserves_some_none_and_order() {
        let selected_target = crate::compiler::target_layout::SelectedTarget::bootstrap_host();
        for (fixture, input, expected) in [
            (
                fixture(true),
                PilotValue::Unit,
                PilotValue::Left(Box::new(PilotValue::I64(12))),
            ),
            (
                fixture(false),
                PilotValue::Unit,
                PilotValue::Right(Box::new(PilotValue::Unit)),
            ),
        ] {
            let mut fused = fixture.module.clone();
            let (fused_root, application) =
                materialize_fused_option_plan(&mut fused, &fixture.plan, &fixture.structures)
                    .unwrap();
            let certificate = make_traversal_fusion_certificate(
                &fixture.module,
                &fused,
                &fixture.plan,
                fused_root,
                &fixture.fusion_evidence,
                &fixture.structures,
                ResourceFailureSemantics::EXACT,
            )
            .unwrap();
            verify_traversal_fusion_certificate(
                &fixture.module,
                &fused,
                &fixture.plan,
                fused_root,
                &application,
                &certificate,
                &fixture.fusion_evidence,
                &fixture.structures,
                ResourceFailureSemantics::EXACT,
            )
            .unwrap();
            assert_eq!(
                crate::compiler::categorical_egraph::interpret_mono_cat_region(
                    &fixture.module,
                    fixture.plan.root,
                    input.clone(),
                    &selected_target,
                )
                .unwrap(),
                expected
            );
            assert_eq!(
                crate::compiler::categorical_egraph::interpret_mono_cat_region(
                    &fused,
                    fused_root,
                    input,
                    &selected_target,
                )
                .unwrap(),
                expected
            );
        }
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    #[test]
    fn option_dispatch_metric_counts_semantic_dispatches_not_hardware_branches() {
        let fixture = fixture(true);
        let original = option_variant_dispatch_metrics(
            &fixture.module,
            fixture.plan.root,
            &fixture.applications,
            &fixture.structures,
        );
        assert_eq!(original.option_variant_dispatches, 2);
        assert_eq!(original.conditional_branch_instructions, 0);

        let mut fused = fixture.module.clone();
        let (fused_root, fused_application) =
            materialize_fused_option_plan(&mut fused, &fixture.plan, &fixture.structures).unwrap();
        let mut applications = fixture.applications.clone();
        applications.register(fused_root, fused_application);
        let fused_metrics =
            option_variant_dispatch_metrics(&fused, fused_root, &applications, &fixture.structures);
        assert_eq!(fused_metrics.option_variant_dispatches, 1);
        assert_eq!(fused_metrics.conditional_branch_instructions, 0);
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    #[test]
    fn option_fusion_site_identity_and_footprint_are_stable_and_local_id_free() {
        let fixture = fixture(true);
        let (site, footprint) = describe_option_fusion_site(
            &fixture.module,
            fixture.definition,
            &fixture.plan,
            &fixture.structures,
        )
        .unwrap();
        let cloned = fixture.module.clone();
        let (cloned_site, cloned_footprint) = describe_option_fusion_site(
            &cloned,
            fixture.definition,
            &fixture.plan,
            &fixture.structures,
        )
        .unwrap();
        assert_eq!(site, cloned_site);
        assert_eq!(footprint, cloned_footprint);
        assert_eq!(footprint.boundary_inputs.len(), 1);
        assert!(footprint.internal_nodes.len() >= 8);
        assert_eq!(footprint.abi_before, footprint.abi_after);
    }

    #[test]
    fn structurally_similar_unregistered_map_is_not_discovered() {
        let fixture = fixture(true);
        assert!(
            discover_option_fusion_plans(
                &fixture.module,
                fixture.module.definitions[fixture.definition].root,
                &OptionTraversalApplicationRegistry::new(),
                &fixture.fusion_evidence,
                &fixture.structures,
                ResourceFailureSemantics::EXACT,
            )
            .is_empty()
        );
    }

    #[test]
    fn trapping_managed_and_dynamic_callables_are_rejected() {
        let mut fixture = fixture(true);
        let i64_structure = fixture.plan.inner_function.expression;
        let signature = fixture.module.node_signatures[i64_structure]
            .clone()
            .unwrap();
        let pair = fixture.structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![signature.source, signature.source],
        });
        let trapping = unary_wrapping_operation(
            &mut fixture.module,
            PrimitiveId::I64DivChecked,
            0,
            signature.source,
            pair,
        );
        assert_eq!(
            validate_initial_callable(&fixture.module, trapping, &fixture.structures),
            Err(OptionFusionError::IneligibleCallable)
        );
        let managed = add_node(
            &mut fixture.module,
            MonoCatNode::CatCurry {
                func: fixture.definition,
                captures: smallvec::smallvec![],
            },
            signature.source,
            signature.target,
        );
        assert_eq!(
            validate_initial_callable(&fixture.module, managed, &fixture.structures),
            Err(OptionFusionError::IneligibleCallable)
        );
        let dynamic = add_node(
            &mut fixture.module,
            MonoCatNode::CatEval {
                closure: managed,
                arguments: smallvec::smallvec![trapping],
            },
            signature.source,
            signature.target,
        );
        assert_eq!(
            validate_initial_callable(&fixture.module, dynamic, &fixture.structures),
            Err(OptionFusionError::IneligibleCallable)
        );
    }

    #[test]
    fn independent_certificate_checker_rejects_tampering() {
        let fixture = fixture(true);
        let mut fused = fixture.module.clone();
        let (fused_root, application) =
            materialize_fused_option_plan(&mut fused, &fixture.plan, &fixture.structures).unwrap();
        let certificate = make_traversal_fusion_certificate(
            &fixture.module,
            &fused,
            &fixture.plan,
            fused_root,
            &fixture.fusion_evidence,
            &fixture.structures,
            ResourceFailureSemantics::EXACT,
        )
        .unwrap();
        let mut variants = Vec::new();
        let mut reversed = certificate.clone();
        std::mem::swap(&mut reversed.outer_function, &mut reversed.inner_function);
        variants.push(reversed);
        let mut wrong_model = certificate.clone();
        wrong_model.functor_model = ModelSemanticFingerprint(StableCandidateFingerprint([7; 4]));
        variants.push(wrong_model);
        let mut wrong_operation = certificate.clone();
        wrong_operation.map_operation =
            ResolvedOperationFingerprint(StableCandidateFingerprint([8; 4]));
        variants.push(wrong_operation);
        let mut wrong_input = certificate.clone();
        wrong_input.input_hash = StableCandidateFingerprint([9; 4]);
        variants.push(wrong_input);
        let mut wrong_contract = certificate.clone();
        wrong_contract.target_contract =
            TraversalExecutionContractFingerprint(StableCandidateFingerprint([10; 4]));
        variants.push(wrong_contract);
        let mut wrong_resource = certificate.clone();
        wrong_resource.resource_semantics =
            ResourceFailureSemanticsFingerprint(StableCandidateFingerprint([11; 4]));
        variants.push(wrong_resource);
        let mut wrong_target = certificate;
        wrong_target.target_hash = StableCandidateFingerprint([12; 4]);
        variants.push(wrong_target);
        for tampered in variants {
            assert_eq!(
                verify_traversal_fusion_certificate(
                    &fixture.module,
                    &fused,
                    &fixture.plan,
                    fused_root,
                    &application,
                    &tampered,
                    &fixture.fusion_evidence,
                    &fixture.structures,
                    ResourceFailureSemantics::EXACT,
                ),
                Err(OptionFusionError::CertificateMismatch)
            );
        }
    }

    #[test]
    fn exact_physical_planning_commits_only_the_better_fused_candidate() {
        use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
        use crate::compiler::representation_classifier::RepresentationClassifier;
        use crate::lir::function::FunctionOrigin;
        use crate::lir::interpreter::{Interpreter, RuntimeValue};
        use crate::lir::validated::OwnershipValidatedLirModule;

        fn lower(module: MonoCatModule, structures: &StructureGraph) -> crate::lir::LirModule {
            let optimized = optimize_fixture_for_target(
                module,
                structures.clone(),
                &CategoricalEGraphConfig {
                    enabled: false,
                    ..CategoricalEGraphConfig::default()
                },
            );
            let signed =
                crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(
                    optimized,
                )
                .unwrap();
            crate::compiler::ssa_lowerer::SSALowerer::lower(
                RepresentationClassifier::classify(signed).unwrap(),
            )
            .unwrap()
        }

        let fixture = fixture(true);
        let original_module = fixture.module.clone();
        let original_lir = lower(original_module.clone(), &fixture.structures);
        let _validated = OwnershipValidatedLirModule::validate(original_lir).unwrap();
        let config = CategoricalEGraphConfig {
            option_traversal_applications: fixture.applications,
            traversal_fusion_evidence: fixture.fusion_evidence,
            resource_failure_semantics: ResourceFailureSemantics::EXACT,
            ..CategoricalEGraphConfig::default()
        };
        let optimized =
            optimize_fixture_for_target(fixture.module, fixture.structures.clone(), &config);
        let report = &optimized.optimization_reports().functions()[fixture.definition]
            .as_ref()
            .unwrap()
            .option_fusion_regions[0];
        assert_eq!(report.candidates.len(), 2);
        assert!(report.certificate_validated, "report={report:?}");
        assert!(report.selected_fused, "report={report:?}");
        let original = report.candidates[0].physical_cost.unwrap();
        let fused = report.candidates[1].physical_cost.unwrap();
        assert!(
            fused.backend_instructions < original.backend_instructions
                || fused.branches < original.branches
                || fused.categorical_nodes < original.categorical_nodes,
            "original={original:?}, fused={fused:?}"
        );
        for input in [PilotValue::Unit] {
            assert_eq!(
                crate::compiler::categorical_egraph::interpret_mono_cat_region(
                    &original_module,
                    original_module.definitions[fixture.definition].root,
                    input.clone(),
                    optimized.selected_target(),
                )
                .unwrap(),
                crate::compiler::categorical_egraph::interpret_mono_cat_region(
                    optimized.module(),
                    optimized.module().definitions[fixture.definition].root,
                    input,
                    optimized.selected_target(),
                )
                .unwrap()
            );
        }

        let original_lir = lower(original_module, &fixture.structures);
        let fused_lir = lower(optimized.module().clone(), &fixture.structures);
        let source_function = |module: &crate::lir::LirModule| {
            module
                .functions
                .iter()
                .find_map(|(function, data)| {
                    matches!(data.origin, FunctionOrigin::Source(source) if source == fixture.definition)
                        .then_some(function)
                })
                .unwrap()
        };
        let original_function = source_function(&original_lir);
        let fused_function = source_function(&fused_lir);
        let arguments = [];
        let mut original_interpreter = Interpreter::validate(&original_lir).unwrap();
        let mut fused_interpreter = Interpreter::validate(&fused_lir).unwrap();
        let original_result = original_interpreter
            .call(original_function, &arguments)
            .unwrap();
        let fused_result = fused_interpreter.call(fused_function, &arguments).unwrap();
        assert_eq!(fused_result, original_result);
        assert!(original_result.as_slice().contains(&RuntimeValue::I64(12)));
        original_interpreter.finish().unwrap();
        fused_interpreter.finish().unwrap();

        let original_target = original_lir.selected_target.clone();
        let fused_target = fused_lir.selected_target.clone();
        let original_artifact = crate::codegen::native_jit::compile(
            crate::compiler::storage_legalizer::legalize_storage(
                OwnershipValidatedLirModule::validate(original_lir).unwrap(),
                &original_target,
            )
            .unwrap(),
        )
        .unwrap();
        let fused_artifact = crate::codegen::native_jit::compile(
            crate::compiler::storage_legalizer::legalize_storage(
                OwnershipValidatedLirModule::validate(fused_lir).unwrap(),
                &fused_target,
            )
            .unwrap(),
        )
        .unwrap();
        let native_arguments = [];
        assert_eq!(
            fused_artifact
                .invoke(fused_function, &native_arguments)
                .unwrap(),
            original_artifact
                .invoke(original_function, &native_arguments)
                .unwrap()
        );
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    #[test]
    fn live_laminar_budget_selects_and_commits_option_fusion_site() {
        use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
        use crate::compiler::laminar_budget::LaminarOptimizationBudget;
        use std::collections::BTreeMap;

        let fixture = fixture(true);
        let original = fixture.module.clone();
        let config = CategoricalEGraphConfig {
            option_traversal_applications: fixture.applications,
            traversal_fusion_evidence: fixture.fusion_evidence,
            resource_failure_semantics: ResourceFailureSemantics::EXACT,
            matroid_optimization_budget: None,
            laminar_optimization_budget: Some(LaminarOptimizationBudget {
                module_capacity: 1,
                default_function_capacity: 1,
                function_capacities: BTreeMap::new(),
            }),
            ..CategoricalEGraphConfig::default()
        };
        let optimized = optimize_fixture_for_target(fixture.module, fixture.structures, &config);
        let budget = optimized
            .optimization_reports()
            .laminar_budget()
            .expect("the exact site enters the live laminar selector");
        assert_eq!(budget.ground_set_size, 1);
        assert_eq!(budget.certificate.accepted.len(), 1);
        assert!(budget.decisions[0].committed);
        assert!(budget.rolled_back_functions.is_empty());
        assert_ne!(
            optimized.module().definitions[fixture.definition].root,
            original.definitions[fixture.definition].root
        );

        let report = optimized.optimization_reports().functions()[fixture.definition]
            .as_ref()
            .unwrap();
        let site = report.option_fusion_regions[0].site.unwrap();
        let footprint = report.option_fusion_regions[0]
            .site_footprint
            .as_ref()
            .unwrap();
        assert_eq!(site.function, fixture.definition);
        assert!(!footprint.internal_nodes.is_empty());
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    #[test]
    fn live_laminar_function_capacity_selects_two_of_three_independent_option_sites() {
        use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
        use crate::compiler::laminar_budget::LaminarOptimizationBudget;
        use std::collections::BTreeMap;

        let mut fixture = fixture(true);
        let template = fixture.plan.clone();
        let source_signature = fixture.module.node_signatures[template.root]
            .clone()
            .unwrap();
        let mut roots = vec![template.root];
        for ordinal in 2..=3 {
            let (inner, inner_application) = materialize_registered_option_map(
                &mut fixture.module,
                template.inner_function.expression,
                template.input,
                template.functor_model,
                template.traversal_operation.clone(),
                template.contract,
                template.fusion_evidence,
                &fixture.structures,
                "laminar multi-site inner",
            )
            .unwrap();
            fixture.applications.register(inner, inner_application);
            let (outer, outer_application) = materialize_registered_option_map(
                &mut fixture.module,
                template.outer_function.expression,
                inner,
                template.functor_model,
                template.traversal_operation.clone(),
                template.contract,
                template.fusion_evidence,
                &fixture.structures,
                "laminar multi-site outer",
            )
            .unwrap();
            fixture.applications.register(outer, outer_application);
            roots.push(outer);
            assert_eq!(roots.len(), ordinal);
        }
        let pair = fixture.structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![source_signature.target, source_signature.target],
        });
        let first_pair = add_node(
            &mut fixture.module,
            MonoCatNode::CatFanout {
                left: roots[0],
                right: roots[1],
            },
            source_signature.source,
            pair,
        );
        let triple = fixture.structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![pair, source_signature.target],
        });
        let combined = add_node(
            &mut fixture.module,
            MonoCatNode::CatFanout {
                left: first_pair,
                right: roots[2],
            },
            source_signature.source,
            triple,
        );
        fixture.module.definitions[fixture.definition].root = combined;
        fixture.module.definitions[fixture.definition].signature =
            Some(ConcreteMorphismSignature {
                source: source_signature.source,
                target: triple,
            });
        let original = fixture.module.clone();
        let config = CategoricalEGraphConfig {
            option_traversal_applications: fixture.applications,
            traversal_fusion_evidence: fixture.fusion_evidence,
            resource_failure_semantics: ResourceFailureSemantics::EXACT,
            matroid_optimization_budget: None,
            laminar_optimization_budget: Some(LaminarOptimizationBudget {
                module_capacity: 3,
                default_function_capacity: 2,
                function_capacities: BTreeMap::new(),
            }),
            ..CategoricalEGraphConfig::default()
        };
        let optimized = optimize_fixture_for_target(fixture.module, fixture.structures, &config);
        let budget = optimized.optimization_reports().laminar_budget().unwrap();
        assert_eq!(budget.ground_set_size, 3);
        assert_eq!(budget.certificate.accepted.len(), 2);
        assert_eq!(
            budget
                .decisions
                .iter()
                .filter(|decision| decision.committed)
                .count(),
            2
        );
        assert_eq!(budget.rolled_back_functions.len(), 0);
        assert_eq!(
            crate::compiler::categorical_egraph::interpret_mono_cat_region(
                &original,
                original.definitions[fixture.definition].root,
                PilotValue::Unit,
                optimized.selected_target(),
            )
            .unwrap(),
            crate::compiler::categorical_egraph::interpret_mono_cat_region(
                optimized.module(),
                optimized.module().definitions[fixture.definition].root,
                PilotValue::Unit,
                optimized.selected_target(),
            )
            .unwrap(),
        );
    }

    #[cfg(feature = "matroid-selection-pilot")]
    #[test]
    fn matroid_budget_commits_and_rolls_back_option_fusion_transactionally() {
        fn optimize_with_rank(
            fixture: Fixture,
            rank: u32,
            planning_cache_mode: crate::compiler::planning_cache::PlanningCacheMode,
        ) -> (
            Fixture,
            crate::compiler::categorical_egraph::EGraphOptimizedMonoCatProgram,
        ) {
            let config = crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                option_traversal_applications: fixture.applications.clone(),
                traversal_fusion_evidence: fixture.fusion_evidence.clone(),
                resource_failure_semantics: ResourceFailureSemantics::EXACT,
                matroid_optimization_budget: Some(rank),
                planning_cache_mode,
                ..crate::compiler::categorical_egraph::CategoricalEGraphConfig::default()
            };
            let optimized = optimize_fixture_for_target(
                fixture.module.clone(),
                fixture.structures.clone(),
                &config,
            );
            (fixture, optimized)
        }

        let (rolled_back_fixture, rolled_back) = optimize_with_rank(
            fixture(true),
            0,
            crate::compiler::planning_cache::PlanningCacheMode::Enabled,
        );
        assert_eq!(
            rolled_back.module().definitions[rolled_back_fixture.definition].root,
            rolled_back_fixture.module.definitions[rolled_back_fixture.definition].root
        );
        assert_eq!(
            rolled_back
                .optimization_reports()
                .matroid_budget()
                .unwrap()
                .certificate
                .accepted
                .len(),
            0
        );

        let (selected_fixture, selected) = optimize_with_rank(
            fixture(true),
            1,
            crate::compiler::planning_cache::PlanningCacheMode::Enabled,
        );
        let (_, uncached) = optimize_with_rank(
            fixture(true),
            1,
            crate::compiler::planning_cache::PlanningCacheMode::Disabled,
        );
        assert_ne!(
            selected.module().definitions[selected_fixture.definition].root,
            selected_fixture.module.definitions[selected_fixture.definition].root
        );
        let budget = selected.optimization_reports().matroid_budget().unwrap();
        assert_eq!(budget.eligible_candidates, 1);
        assert_eq!(budget.certificate.accepted.len(), 1);
        assert_eq!(
            budget.certificate,
            uncached
                .optimization_reports()
                .matroid_budget()
                .unwrap()
                .certificate
        );
        for optimized in [&rolled_back, &selected] {
            assert_eq!(
                crate::compiler::categorical_egraph::interpret_mono_cat_region(
                    optimized.module(),
                    optimized.module().definitions[selected_fixture.definition].root,
                    PilotValue::Unit,
                    optimized.selected_target(),
                )
                .unwrap(),
                PilotValue::I64(12)
            );
        }
    }
}
