use crate::compiler::evidence::EvidenceErasedModule;
#[cfg(feature = "categorical-egraph-pilot")]
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::MonoCatModule;
use cranelift_entity::SecondaryMap;

#[derive(Clone, Debug)]
pub struct CategoricalEGraphConfig {
    pub enabled: bool,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub limits: crate::egraph::typed_pilot::SaturationLimits,
}

impl Default for CategoricalEGraphConfig {
    fn default() -> Self {
        Self {
            enabled: cfg!(feature = "categorical-egraph-pilot"),
            #[cfg(feature = "categorical-egraph-pilot")]
            limits: crate::egraph::typed_pilot::SaturationLimits::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegionFallbackReason {
    UnsupportedNode,
    MissingSignature,
    Ineligible,
    ResourceLimit,
    NoCostImprovement,
    CertificateRejected,
    CandidateValidationFailed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionOptimizationReport {
    pub original_root: MonoCatId,
    pub replacement_root: Option<MonoCatId>,
    pub original_nodes: usize,
    pub optimized_nodes: usize,
    pub peak_egraph_nodes: usize,
    pub peak_egraph_classes: usize,
    pub certificate_steps: usize,
    pub elapsed_micros: u128,
    pub fallback: Option<RegionFallbackReason>,
    pub certificate_hash: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FunctionOptimizationReport {
    pub regions: Vec<RegionOptimizationReport>,
}

#[derive(Clone, Debug)]
pub struct EGraphOptimizedMonoCatModule {
    module: MonoCatModule,
    pub reports: SecondaryMap<DefId, Option<FunctionOptimizationReport>>,
}

impl EGraphOptimizedMonoCatModule {
    pub fn into_module(self) -> MonoCatModule {
        self.module
    }

    pub fn module(&self) -> &MonoCatModule {
        &self.module
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EGraphIntegrationError {
    #[error("categorical e-graph integration failed: {0}")]
    Internal(String),
}

/// Implements `impl:OPT-FALLBACK`.
/// Requirements: `OPT-FALLBACK-001`.
///
/// The only live compiler entry point for the categorical e-graph pilot.
/// Feature-disabled builds execute an exact identity transition.
pub fn optimize_categorical_module(
    module: EvidenceErasedModule,
    config: &CategoricalEGraphConfig,
) -> Result<EGraphOptimizedMonoCatModule, EGraphIntegrationError> {
    let module = module.into_module();
    if !config.enabled {
        return Ok(EGraphOptimizedMonoCatModule {
            module,
            reports: SecondaryMap::new(),
        });
    }

    #[cfg(feature = "categorical-egraph-pilot")]
    {
        optimize_enabled(module, config)
    }

    #[cfg(not(feature = "categorical-egraph-pilot"))]
    {
        Ok(EGraphOptimizedMonoCatModule {
            module,
            reports: SecondaryMap::new(),
        })
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
fn optimize_enabled(
    original: MonoCatModule,
    config: &CategoricalEGraphConfig,
) -> Result<EGraphOptimizedMonoCatModule, EGraphIntegrationError> {
    use crate::compiler::primitive_semantics::{
        FloatSemantics, IntegerSemantics, PrimitiveEvaluationContext,
    };
    use crate::compiler::target_layout::SelectedTarget;
    use crate::egraph::typed_pilot::{
        OptimizationEvidenceContext, RewriteCertificateChecker, TypedEGraphPilot,
    };
    use std::collections::{HashMap, HashSet};

    // Work against a clone. The original module is never mutated, which makes
    // every failure path a true transactional fallback.
    let mut candidate = original.clone();
    let pilot = TypedEGraphPilot {
        limits: config.limits,
        constants: PrimitiveEvaluationContext {
            target: SelectedTarget::bootstrap_host().fingerprint,
            integer_semantics: IntegerSemantics::WrappingI64,
            float_semantics: FloatSemantics::Unsupported,
        },
        evidence: OptimizationEvidenceContext::default(),
    };
    let checker = RewriteCertificateChecker { pilot: &pilot };
    let mut reports = SecondaryMap::new();
    let definitions = original.definitions.keys().collect::<Vec<_>>();

    for definition in definitions {
        let definition_snapshot = candidate.clone();
        let root = original.definitions[definition].root;
        let reachable = reachable_nodes(&original, root);
        let mut supported = HashMap::new();
        for node in &reachable {
            let mut visiting = HashSet::new();
            let _ = region_supported(&original, *node, &mut supported, &mut visiting);
        }
        let parents = parent_map(&original, &reachable);
        let region_roots = reachable
            .iter()
            .copied()
            .filter(|node| supported.get(node) == Some(&true))
            .filter(|node| {
                parents.get(node).is_none_or(|node_parents| {
                    node_parents
                        .iter()
                        .all(|parent| supported.get(parent) != Some(&true))
                })
            })
            .collect::<Vec<_>>();

        let mut replacements = HashMap::new();
        let mut function_report = FunctionOptimizationReport::default();
        for region_root in region_roots {
            let source = match convert_region(&original, region_root) {
                Ok(source) => source,
                Err(reason) => {
                    function_report
                        .regions
                        .push(fallback_report(region_root, reason));
                    continue;
                }
            };
            let outcome = pilot.optimize(&source);
            if outcome.report.fell_back {
                function_report.regions.push(RegionOptimizationReport {
                    original_root: region_root,
                    replacement_root: None,
                    original_nodes: outcome.report.original_nodes,
                    optimized_nodes: outcome.report.optimized_nodes,
                    peak_egraph_nodes: outcome.report.peak_egraph_nodes,
                    peak_egraph_classes: outcome.report.peak_egraph_classes,
                    certificate_steps: outcome.report.certificate_steps,
                    elapsed_micros: outcome.report.elapsed.as_micros(),
                    fallback: Some(RegionFallbackReason::ResourceLimit),
                    certificate_hash: None,
                });
                continue;
            }
            if outcome.report.optimized_nodes >= outcome.report.original_nodes {
                function_report.regions.push(RegionOptimizationReport {
                    original_root: region_root,
                    replacement_root: None,
                    original_nodes: outcome.report.original_nodes,
                    optimized_nodes: outcome.report.optimized_nodes,
                    peak_egraph_nodes: outcome.report.peak_egraph_nodes,
                    peak_egraph_classes: outcome.report.peak_egraph_classes,
                    certificate_steps: outcome.report.certificate_steps,
                    elapsed_micros: outcome.report.elapsed.as_micros(),
                    fallback: Some(RegionFallbackReason::NoCostImprovement),
                    certificate_hash: None,
                });
                continue;
            }
            if checker.verify(&source, &outcome.certificate).as_ref() != Ok(&outcome.region) {
                function_report.regions.push(RegionOptimizationReport {
                    original_root: region_root,
                    replacement_root: None,
                    original_nodes: outcome.report.original_nodes,
                    optimized_nodes: outcome.report.optimized_nodes,
                    peak_egraph_nodes: outcome.report.peak_egraph_nodes,
                    peak_egraph_classes: outcome.report.peak_egraph_classes,
                    certificate_steps: outcome.report.certificate_steps,
                    elapsed_micros: outcome.report.elapsed.as_micros(),
                    fallback: Some(RegionFallbackReason::CertificateRejected),
                    certificate_hash: None,
                });
                continue;
            }

            let anchor = ProvenanceSet::from_region(&original, region_root, &source);
            let mut region_candidate = candidate.clone();
            let replacement = match materialize_candidate(
                &mut region_candidate,
                &outcome.region.root,
                region_root,
                &anchor,
            ) {
                Ok(replacement) => replacement,
                Err(_) => {
                    function_report.regions.push(RegionOptimizationReport {
                        original_root: region_root,
                        replacement_root: None,
                        original_nodes: outcome.report.original_nodes,
                        optimized_nodes: outcome.report.optimized_nodes,
                        peak_egraph_nodes: outcome.report.peak_egraph_nodes,
                        peak_egraph_classes: outcome.report.peak_egraph_classes,
                        certificate_steps: outcome.report.certificate_steps,
                        elapsed_micros: outcome.report.elapsed.as_micros(),
                        fallback: Some(RegionFallbackReason::CandidateValidationFailed),
                        certificate_hash: None,
                    });
                    continue;
                }
            };
            candidate = region_candidate;
            replacements.insert(region_root, replacement);
            function_report.regions.push(RegionOptimizationReport {
                original_root: region_root,
                replacement_root: Some(replacement),
                original_nodes: outcome.report.original_nodes,
                optimized_nodes: outcome.report.optimized_nodes,
                peak_egraph_nodes: outcome.report.peak_egraph_nodes,
                peak_egraph_classes: outcome.report.peak_egraph_classes,
                certificate_steps: outcome.report.certificate_steps,
                elapsed_micros: outcome.report.elapsed.as_micros(),
                fallback: None,
                certificate_hash: Some(outcome.certificate.target),
            });
        }

        if !replacements.is_empty() {
            let rebuilt = rebuild_with_replacements(
                &mut candidate,
                &original,
                root,
                &replacements,
                &mut HashMap::new(),
            );
            match rebuilt {
                Ok(rebuilt) => candidate.definitions[definition].root = rebuilt,
                Err(_) => {
                    candidate = definition_snapshot.clone();
                    for region in &mut function_report.regions {
                        if region.replacement_root.take().is_some() {
                            region.fallback = Some(RegionFallbackReason::CandidateValidationFailed);
                            region.certificate_hash = None;
                        }
                    }
                }
            }
        }
        validate_transactional_fallback(
            &definition_snapshot,
            &candidate,
            definition,
            &function_report,
        )?;
        reports[definition] = Some(function_report);
    }

    Ok(EGraphOptimizedMonoCatModule {
        module: candidate,
        reports,
    })
}

/// Implements `impl:OPT-FALLBACK-VALIDATOR`.
/// Requirements: `OPT-FALLBACK-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn validate_transactional_fallback(
    snapshot: &MonoCatModule,
    candidate: &MonoCatModule,
    definition: DefId,
    report: &FunctionOptimizationReport,
) -> Result<(), EGraphIntegrationError> {
    let applied = report
        .regions
        .iter()
        .any(|region| region.replacement_root.is_some());
    if !applied
        && (candidate.definitions[definition].root != snapshot.definitions[definition].root
            || candidate.graph.node_count() != snapshot.graph.node_count())
    {
        return Err(EGraphIntegrationError::Internal(
            "categorical e-graph fallback changed the source function".into(),
        ));
    }
    Ok(())
}

#[cfg(feature = "categorical-egraph-pilot")]
#[derive(Clone, Debug)]
pub struct ProvenanceSet {
    pub primary: SourceAnchor,
    pub contributing: Vec<SourceAnchor>,
    pub source_root: MonoCatId,
}

#[cfg(feature = "categorical-egraph-pilot")]
impl ProvenanceSet {
    fn from_region(
        module: &MonoCatModule,
        root: MonoCatId,
        region: &crate::egraph::typed_pilot::ValidatedCatRegion,
    ) -> Self {
        let mut contributing = Vec::new();
        collect_region_anchors(module, root, &mut contributing);
        contributing.dedup();
        let _ = region;
        Self {
            primary: module.graph.provenance[root].clone(),
            contributing,
            source_root: root,
        }
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
fn fallback_report(root: MonoCatId, reason: RegionFallbackReason) -> RegionOptimizationReport {
    RegionOptimizationReport {
        original_root: root,
        replacement_root: None,
        original_nodes: 0,
        optimized_nodes: 0,
        peak_egraph_nodes: 0,
        peak_egraph_classes: 0,
        certificate_steps: 0,
        elapsed_micros: 0,
        fallback: Some(reason),
        certificate_hash: None,
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
fn reachable_nodes(module: &MonoCatModule, root: MonoCatId) -> Vec<MonoCatId> {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if seen.insert(node) {
            stack.extend(node_children(&module.graph.nodes[node]));
        }
    }
    let mut nodes = seen.into_iter().collect::<Vec<_>>();
    nodes.sort_by_key(|node| node.as_u32());
    nodes
}

#[cfg(feature = "categorical-egraph-pilot")]
fn parent_map(
    module: &MonoCatModule,
    nodes: &[MonoCatId],
) -> std::collections::HashMap<MonoCatId, Vec<MonoCatId>> {
    use std::collections::{HashMap, HashSet};
    let included = nodes.iter().copied().collect::<HashSet<_>>();
    let mut parents = HashMap::<MonoCatId, Vec<MonoCatId>>::new();
    for parent in nodes {
        for child in node_children(&module.graph.nodes[*parent]) {
            if included.contains(&child) {
                parents.entry(child).or_default().push(*parent);
            }
        }
    }
    parents
}

#[cfg(feature = "categorical-egraph-pilot")]
fn region_supported(
    module: &MonoCatModule,
    node: MonoCatId,
    memo: &mut std::collections::HashMap<MonoCatId, bool>,
    visiting: &mut std::collections::HashSet<MonoCatId>,
) -> bool {
    if let Some(result) = memo.get(&node) {
        return *result;
    }
    if !visiting.insert(node) {
        memo.insert(node, false);
        return false;
    }
    let local = supported_local_node(&module.graph.nodes[node])
        && module
            .node_signatures
            .get(node)
            .and_then(Clone::clone)
            .is_some();
    let result = local
        && node_children(&module.graph.nodes[node])
            .into_iter()
            .all(|child| region_supported(module, child, memo, visiting));
    visiting.remove(&node);
    memo.insert(node, result);
    result
}

#[cfg(feature = "categorical-egraph-pilot")]
fn supported_local_node(node: &crate::pcg::mono_cat_node::MonoCatNode) -> bool {
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;
    match node {
        MonoCatNode::CatIdentity
        | MonoCatNode::CatCompose { .. }
        | MonoCatNode::CatFanout { .. }
        | MonoCatNode::CatFst
        | MonoCatNode::CatSnd
        | MonoCatNode::CatUnit
        | MonoCatNode::CatInl
        | MonoCatNode::CatInr
        | MonoCatNode::CatCase { .. }
        | MonoCatNode::CatConstant(_) => true,
        MonoCatNode::CatPrimitive { primitive, .. } => matches!(
            primitive,
            PrimitiveId::I64Add
                | PrimitiveId::I64Sub
                | PrimitiveId::I64Mul
                | PrimitiveId::I64Neg
                | PrimitiveId::I64Eq
                | PrimitiveId::I64Ne
                | PrimitiveId::I64Lt
                | PrimitiveId::I64Le
                | PrimitiveId::I64Gt
                | PrimitiveId::I64Ge
        ),
        _ => false,
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
fn convert_region(
    module: &MonoCatModule,
    root: MonoCatId,
) -> Result<crate::egraph::typed_pilot::ValidatedCatRegion, RegionFallbackReason> {
    use std::collections::HashSet;
    let mut visiting = HashSet::new();
    Ok(crate::egraph::typed_pilot::ValidatedCatRegion {
        root: convert_expr(module, root, &mut visiting)?,
        recursive: false,
    })
}

#[cfg(feature = "categorical-egraph-pilot")]
pub fn interpret_mono_cat_region(
    module: &MonoCatModule,
    root: MonoCatId,
    input: crate::egraph::typed_pilot::PilotValue,
) -> Result<crate::egraph::typed_pilot::PilotValue, EGraphIntegrationError> {
    use crate::compiler::primitive_semantics::{
        FloatSemantics, IntegerSemantics, PrimitiveEvaluationContext,
    };
    use crate::compiler::target_layout::SelectedTarget;
    let region = convert_region(module, root)
        .map_err(|reason| EGraphIntegrationError::Internal(format!("{reason:?}")))?;
    crate::egraph::typed_pilot::interpret_region(
        &region.root,
        input,
        &PrimitiveEvaluationContext {
            target: SelectedTarget::bootstrap_host().fingerprint,
            integer_semantics: IntegerSemantics::WrappingI64,
            float_semantics: FloatSemantics::Unsupported,
        },
    )
    .map_err(|error| EGraphIntegrationError::Internal(format!("{error:?}")))
}

#[cfg(feature = "categorical-egraph-pilot")]
fn convert_expr(
    module: &MonoCatModule,
    node: MonoCatId,
    visiting: &mut std::collections::HashSet<MonoCatId>,
) -> Result<crate::egraph::typed_pilot::PilotExpr, RegionFallbackReason> {
    use crate::compiler::primitive_semantics::PrimitiveConstant;
    use crate::egraph::typed_pilot::{
        CatEClassData, EffectSummary, OwnershipBehavior, PilotExpr, PilotOp, PilotSignature,
        ProvenanceSetId, TotalitySummary,
    };
    use crate::pcg::mono_cat_node::MonoCatNode;
    if !visiting.insert(node) {
        return Err(RegionFallbackReason::Ineligible);
    }
    let signature = module
        .node_signatures
        .get(node)
        .and_then(Clone::clone)
        .ok_or(RegionFallbackReason::MissingSignature)?;
    let data = CatEClassData {
        signature: PilotSignature {
            domain: signature.source,
            codomain: signature.target,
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
        provenance: ProvenanceSetId(node.as_u32()),
    };
    let children = node_children(&module.graph.nodes[node])
        .into_iter()
        .map(|child| convert_expr(module, child, visiting))
        .collect::<Result<Vec<_>, _>>()?;
    let (op, constant) = match &module.graph.nodes[node] {
        MonoCatNode::CatIdentity => (PilotOp::Identity, None),
        MonoCatNode::CatCompose { .. } => (PilotOp::Compose, None),
        MonoCatNode::CatFanout { .. } => (PilotOp::Fanout, None),
        MonoCatNode::CatFst => (PilotOp::Fst, None),
        MonoCatNode::CatSnd => (PilotOp::Snd, None),
        MonoCatNode::CatUnit => (PilotOp::Unit, None),
        MonoCatNode::CatInl => (PilotOp::Inl, None),
        MonoCatNode::CatInr => (PilotOp::Inr, None),
        MonoCatNode::CatCase { .. } => (PilotOp::Case, None),
        MonoCatNode::CatPrimitive { primitive, arity } => (
            PilotOp::Primitive {
                primitive: *primitive,
                arity: (*arity)
                    .try_into()
                    .map_err(|_| RegionFallbackReason::Ineligible)?,
            },
            None,
        ),
        MonoCatNode::CatConstant(value) => {
            let value = value
                .parse::<i64>()
                .map_err(|_| RegionFallbackReason::UnsupportedNode)?;
            (
                PilotOp::Constant(PrimitiveConstant::I64(value)),
                Some(PrimitiveConstant::I64(value)),
            )
        }
        _ => return Err(RegionFallbackReason::UnsupportedNode),
    };
    visiting.remove(&node);
    Ok(PilotExpr::node(
        op,
        CatEClassData { constant, ..data },
        children,
    ))
}

#[cfg(feature = "categorical-egraph-pilot")]
fn materialize_candidate(
    module: &mut MonoCatModule,
    expression: &crate::egraph::typed_pilot::PilotExpr,
    source_root: MonoCatId,
    provenance: &ProvenanceSet,
) -> Result<MonoCatId, EGraphIntegrationError> {
    use crate::compiler::primitive_semantics::PrimitiveConstant;
    use crate::egraph::typed_pilot::PilotOp;
    use crate::pcg::mono_cat_node::MonoCatNode;

    let children = expression
        .children
        .iter()
        .map(|child| materialize_candidate(module, child, source_root, provenance))
        .collect::<Result<Vec<_>, _>>()?;
    let node = match (&expression.op, children.as_slice()) {
        (PilotOp::Identity, []) => MonoCatNode::CatIdentity,
        (PilotOp::Compose, [outer, inner]) => MonoCatNode::CatCompose {
            outer: *outer,
            inner: *inner,
        },
        (PilotOp::Fanout, [left, right]) => MonoCatNode::CatFanout {
            left: *left,
            right: *right,
        },
        (PilotOp::Fst, []) => MonoCatNode::CatFst,
        (PilotOp::Snd, []) => MonoCatNode::CatSnd,
        (PilotOp::Unit, []) => MonoCatNode::CatUnit,
        (PilotOp::Inl, []) => MonoCatNode::CatInl,
        (PilotOp::Inr, []) => MonoCatNode::CatInr,
        (PilotOp::Case, [left, right]) => MonoCatNode::CatCase {
            left: *left,
            right: *right,
        },
        (PilotOp::Primitive { primitive, arity }, []) => MonoCatNode::CatPrimitive {
            primitive: *primitive,
            arity: usize::from(*arity),
        },
        (PilotOp::Constant(PrimitiveConstant::I64(value)), []) => {
            MonoCatNode::CatConstant(value.to_string())
        }
        _ => {
            return Err(EGraphIntegrationError::Internal(
                "unsupported extracted pilot node".into(),
            ));
        }
    };
    let anchor = SourceAnchor::Derived {
        old_id: source_root.as_u32(),
        rule: "certified categorical egraph",
    };
    let id = module.graph.add_node(node, anchor);
    module.node_signatures[id] = Some(crate::lir::types::ConcreteMorphismSignature {
        source: expression.data.signature.domain,
        target: expression.data.signature.codomain,
    });
    module.node_semantic_signatures[id] = None;
    let _ = provenance;
    Ok(id)
}

#[cfg(feature = "categorical-egraph-pilot")]
fn rebuild_with_replacements(
    candidate: &mut MonoCatModule,
    original: &MonoCatModule,
    node: MonoCatId,
    replacements: &std::collections::HashMap<MonoCatId, MonoCatId>,
    memo: &mut std::collections::HashMap<MonoCatId, MonoCatId>,
) -> Result<MonoCatId, EGraphIntegrationError> {
    if let Some(replacement) = replacements.get(&node) {
        return Ok(*replacement);
    }
    if let Some(rebuilt) = memo.get(&node) {
        return Ok(*rebuilt);
    }
    let old_children = node_children(&original.graph.nodes[node]);
    let new_children = old_children
        .iter()
        .map(|child| rebuild_with_replacements(candidate, original, *child, replacements, memo))
        .collect::<Result<Vec<_>, _>>()?;
    if old_children == new_children {
        memo.insert(node, node);
        return Ok(node);
    }
    let rebuilt_node = replace_node_children(&original.graph.nodes[node], &new_children)?;
    let rebuilt = candidate
        .graph
        .add_node(rebuilt_node, original.graph.provenance[node].clone());
    candidate.node_signatures[rebuilt] = original.node_signatures.get(node).and_then(Clone::clone);
    candidate.node_semantic_signatures[rebuilt] = original
        .node_semantic_signatures
        .get(node)
        .copied()
        .flatten();
    memo.insert(node, rebuilt);
    Ok(rebuilt)
}

#[cfg(feature = "categorical-egraph-pilot")]
fn node_children(node: &crate::pcg::mono_cat_node::MonoCatNode) -> Vec<MonoCatId> {
    use crate::pcg::mono_cat_node::MonoCatNode;
    match node {
        MonoCatNode::CatCompose { outer, inner } => vec![*outer, *inner],
        MonoCatNode::CatFanout { left, right } | MonoCatNode::CatCase { left, right } => {
            vec![*left, *right]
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
        } => vec![*cond, *then_branch, *else_branch],
        MonoCatNode::CatEval { closure, arguments } => {
            let mut result = vec![*closure];
            result.extend(arguments.iter().copied());
            result
        }
        MonoCatNode::CatApplyStatic { args, .. }
        | MonoCatNode::CatIterate { step: args, .. }
        | MonoCatNode::CatCaptureAccess { env: args, .. } => vec![*args],
        MonoCatNode::Drop { value, cascade } | MonoCatNode::RcInc { value, cascade } => {
            let mut result = vec![*value];
            result.extend(cascade.iter().copied());
            result
        }
        MonoCatNode::Metadata { target, .. } => vec![*target],
        _ => Vec::new(),
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
fn replace_node_children(
    node: &crate::pcg::mono_cat_node::MonoCatNode,
    children: &[MonoCatId],
) -> Result<crate::pcg::mono_cat_node::MonoCatNode, EGraphIntegrationError> {
    use crate::pcg::mono_cat_node::MonoCatNode;
    Ok(match (node, children) {
        (MonoCatNode::CatCompose { .. }, [outer, inner]) => MonoCatNode::CatCompose {
            outer: *outer,
            inner: *inner,
        },
        (MonoCatNode::CatFanout { .. }, [left, right]) => MonoCatNode::CatFanout {
            left: *left,
            right: *right,
        },
        (MonoCatNode::CatCase { .. }, [left, right]) => MonoCatNode::CatCase {
            left: *left,
            right: *right,
        },
        _ if children.is_empty() => node.clone(),
        _ => {
            return Err(EGraphIntegrationError::Internal(
                "unsupported parent rebuilding shape".into(),
            ));
        }
    })
}

#[cfg(feature = "categorical-egraph-pilot")]
fn collect_region_anchors(
    module: &MonoCatModule,
    node: MonoCatId,
    anchors: &mut Vec<SourceAnchor>,
) {
    anchors.push(module.graph.provenance[node].clone());
    for child in node_children(&module.graph.nodes[node]) {
        collect_region_anchors(module, child, anchors);
    }
}

#[cfg(all(test, feature = "categorical-egraph-pilot"))]
mod tests {
    use super::*;
    use crate::compiler::evidence::EvidenceErasedModule;
    use crate::egraph::typed_pilot::SaturationLimits;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::ids::StructureId;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;
    use cranelift_entity::EntityRef;
    use std::time::Duration;

    fn reducible_module() -> (MonoCatModule, DefId, MonoCatId) {
        let pair = StructureId::new(0);
        let i64_structure = StructureId::new(1);
        let mut graph = MonoCatGraph::new();
        let primitive = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64Add,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let identity = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: identity,
                inner: primitive,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        module.node_signatures[primitive] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        module.node_signatures[identity] = Some(ConcreteMorphismSignature {
            source: i64_structure,
            target: i64_structure,
        });
        module.node_signatures[root] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        let definition = module.definitions.push(MonoCatDefinition {
            name: "add_with_identity".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 2,
            root,
            signature: Some(ConcreteMorphismSignature {
                source: pair,
                target: i64_structure,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        (module, definition, root)
    }

    #[test]
    fn live_module_region_is_substituted_only_after_certificate_validation() {
        let (module, definition, root) = reducible_module();
        let original_count = module.graph.node_count();
        let optimized = optimize_categorical_module(
            EvidenceErasedModule::validate(module).unwrap(),
            &CategoricalEGraphConfig::default(),
        )
        .unwrap();
        let report = optimized.reports[definition].as_ref().unwrap();
        assert_eq!(report.regions.len(), 1);
        assert_eq!(report.regions[0].original_root, root);
        assert!(
            report.regions[0].fallback.is_none(),
            "unexpected fallback: {:?}",
            report.regions[0]
        );
        assert!(report.regions[0].optimized_nodes < report.regions[0].original_nodes);
        let replacement = report.regions[0].replacement_root.unwrap();
        assert_eq!(optimized.module().definitions[definition].root, replacement);
        assert!(matches!(
            optimized.module().graph.nodes[replacement],
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64Add,
                arity: 2
            }
        ));
        assert!(optimized.module().graph.node_count() > original_count);
    }

    #[test]
    fn disabled_and_resource_limited_passes_preserve_the_source_root() {
        let (module, definition, root) = reducible_module();
        let disabled = optimize_categorical_module(
            EvidenceErasedModule::validate(module.clone()).unwrap(),
            &CategoricalEGraphConfig {
                enabled: false,
                limits: SaturationLimits::default(),
            },
        )
        .unwrap();
        assert_eq!(disabled.module().definitions[definition].root, root);
        assert_eq!(
            disabled.module().graph.node_count(),
            module.graph.node_count()
        );

        let limited = optimize_categorical_module(
            EvidenceErasedModule::validate(module.clone()).unwrap(),
            &CategoricalEGraphConfig {
                enabled: true,
                limits: SaturationLimits {
                    iteration_limit: 0,
                    node_limit: 0,
                    node_growth_multiplier: 1,
                    time_limit: Duration::ZERO,
                    memory_limit_bytes: 0,
                },
            },
        )
        .unwrap();
        assert_eq!(limited.module().definitions[definition].root, root);
        assert_eq!(
            limited.module().graph.node_count(),
            module.graph.node_count()
        );
    }

    #[test]
    fn recursion_and_dynamic_application_delimit_regions() {
        let (mut module, definition, _) = reducible_module();
        let fix = module.graph.add_node(
            MonoCatNode::CatFix { func: definition },
            SourceAnchor::Synthetic,
        );
        module.definitions[definition].root = fix;
        let original_count = module.graph.node_count();
        let optimized = optimize_categorical_module(
            EvidenceErasedModule::validate(module).unwrap(),
            &CategoricalEGraphConfig::default(),
        )
        .unwrap();
        assert_eq!(optimized.module().definitions[definition].root, fix);
        assert_eq!(optimized.module().graph.node_count(), original_count);
    }

    #[test]
    fn failed_parent_rebuild_is_transactional_and_preserves_function() {
        let (mut module, definition, reducible_root) = reducible_module();
        let wrapper = module.graph.add_node(
            MonoCatNode::Metadata {
                target: reducible_root,
                key: "optimizer-boundary".into(),
                value: "preserve".into(),
            },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[wrapper] = module.node_signatures[reducible_root].clone();
        module.definitions[definition].root = wrapper;
        let original_count = module.graph.node_count();
        let optimized = optimize_categorical_module(
            EvidenceErasedModule::validate(module).unwrap(),
            &CategoricalEGraphConfig::default(),
        )
        .unwrap();
        assert_eq!(optimized.module().definitions[definition].root, wrapper);
        assert_eq!(optimized.module().graph.node_count(), original_count);
        assert!(
            optimized.reports[definition]
                .as_ref()
                .unwrap()
                .regions
                .iter()
                .all(|region| region.replacement_root.is_none())
        );
    }
}
