#[cfg(test)]
use crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram;
use crate::compiler::mono_cat_phase::MonoCatArtifact;
use crate::compiler::target_layout::SelectedTarget;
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
    #[cfg(feature = "categorical-egraph-pilot")]
    pub frontier: crate::egraph::typed_pilot::CandidateFrontierConfig,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub physical_profile: PhysicalOptimizationProfile,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub floating_point_policy:
        crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub resource_failure_semantics:
        crate::compiler::operational_semantics::ResourceFailureSemantics,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub traversal_execution_contract:
        crate::compiler::operational_semantics::TraversalExecutionContract,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub planning_cache_mode: crate::compiler::planning_cache::PlanningCacheMode,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub reassociation_evidence:
        crate::compiler::reassociation::OperationalReassociationEvidenceRegistry,
    #[cfg(feature = "matroid-selection-pilot")]
    pub matroid_optimization_budget: Option<u32>,
    #[cfg(feature = "laminar-matroid-pilot")]
    pub laminar_optimization_budget:
        Option<crate::compiler::laminar_budget::LaminarOptimizationBudget>,
    #[cfg(feature = "traversal-fusion-pilot")]
    pub option_traversal_applications:
        crate::compiler::option_fusion::OptionTraversalApplicationRegistry,
    #[cfg(feature = "traversal-fusion-pilot")]
    pub traversal_fusion_evidence:
        crate::compiler::traversal_fusion::TraversalFusionEvidenceRegistry,
}

impl Default for CategoricalEGraphConfig {
    fn default() -> Self {
        Self {
            enabled: cfg!(feature = "categorical-egraph-pilot"),
            #[cfg(feature = "categorical-egraph-pilot")]
            limits: crate::egraph::typed_pilot::SaturationLimits::default(),
            #[cfg(feature = "categorical-egraph-pilot")]
            frontier: crate::egraph::typed_pilot::CandidateFrontierConfig::default(),
            #[cfg(feature = "categorical-egraph-pilot")]
            physical_profile: PhysicalOptimizationProfile::Balanced,
            #[cfg(feature = "categorical-egraph-pilot")]
            floating_point_policy:
                crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy::STRICT_IEEE,
            #[cfg(feature = "categorical-egraph-pilot")]
            resource_failure_semantics:
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
            #[cfg(feature = "categorical-egraph-pilot")]
            traversal_execution_contract:
                crate::compiler::operational_semantics::TraversalExecutionContract::STRICT_EAGER,
            #[cfg(feature = "categorical-egraph-pilot")]
            planning_cache_mode: crate::compiler::planning_cache::PlanningCacheMode::Enabled,
            #[cfg(feature = "categorical-egraph-pilot")]
            reassociation_evidence:
                crate::compiler::reassociation::OperationalReassociationEvidenceRegistry::new(),
            #[cfg(feature = "matroid-selection-pilot")]
            matroid_optimization_budget: None,
            #[cfg(feature = "laminar-matroid-pilot")]
            laminar_optimization_budget: None,
            #[cfg(feature = "traversal-fusion-pilot")]
            option_traversal_applications:
                crate::compiler::option_fusion::OptionTraversalApplicationRegistry::new(),
            #[cfg(feature = "traversal-fusion-pilot")]
            traversal_fusion_evidence:
                crate::compiler::traversal_fusion::TraversalFusionEvidenceRegistry::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhysicalOptimizationProfile {
    #[default]
    Balanced,
    LowAllocation,
    LowRcTraffic,
    LowDispatch,
    SmallCode,
    LowDependencyDepth,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case", tag = "status", content = "depth")]
pub enum DependencyDepth {
    Known(u32),
    #[default]
    Unavailable,
}

impl DependencyDepth {
    #[cfg(feature = "categorical-egraph-pilot")]
    fn selection_value(self) -> u64 {
        match self {
            Self::Known(value) => u64::from(value),
            Self::Unavailable => u64::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct PhysicalPlanCost {
    pub heap_allocations: u32,
    pub heap_dictionary_allocations: u32,
    pub stack_slots: u32,
    pub stack_bytes: u32,
    pub retains: u32,
    pub releases: u32,
    pub indirect_calls: u32,
    pub branches: u32,
    pub backend_instructions: u32,
    /// Exact longest unit-latency def-use chain in backend-legal SSA. This is
    /// not a target cycle estimate.
    pub backend_unit_dependency_depth: DependencyDepth,
    pub managed_loads: u32,
    pub categorical_nodes: u32,
    pub stable_tiebreak: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SemanticCandidateCost {
    pub invalid: bool,
    pub allocation_count: u32,
    pub indirect_call_count: u32,
    pub branch_count: u32,
    pub primitive_cost: u64,
    pub node_count: u32,
    pub canonical_tiebreak: u64,
}

#[cfg(feature = "categorical-egraph-pilot")]
impl From<crate::egraph::typed_pilot::SemanticExtractionCost> for SemanticCandidateCost {
    fn from(cost: crate::egraph::typed_pilot::SemanticExtractionCost) -> Self {
        Self {
            invalid: cost.invalid,
            allocation_count: cost.allocation_count,
            indirect_call_count: cost.indirect_call_count,
            branch_count: cost.branch_count,
            primitive_cost: cost.primitive_cost,
            node_count: cost.node_count,
            canonical_tiebreak: cost.canonical_tiebreak,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum CandidatePlanningFailure {
    Materialization,
    SignatureValidation,
    CertificateReplay,
    RepresentationClassification,
    SsaLowering,
    OwnershipValidation,
    StorageLegalization,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CandidatePlanningReport {
    pub stable_hash: u64,
    pub stable_fingerprint: Option<String>,
    pub semantic_cost: SemanticCandidateCost,
    pub physical_cost: Option<PhysicalPlanCost>,
    pub failure: Option<CandidatePlanningFailure>,
    pub selected: bool,
    pub planning_micros: u128,
    pub representation_cache_hits: Option<u64>,
    pub representation_cache_misses: Option<u64>,
    pub layout_cache_hits: Option<u64>,
    pub layout_cache_misses: Option<u64>,
    pub abi_cache_hits: Option<u64>,
    pub abi_cache_misses: Option<u64>,
    pub effect_cache_hits: Option<u64>,
    pub effect_cache_misses: Option<u64>,
    pub evidence_cache_hits: Option<u64>,
    pub evidence_cache_misses: Option<u64>,
    pub primitive_cache_hits: Option<u64>,
    pub primitive_cache_misses: Option<u64>,
    pub representation_classification_micros: u128,
    pub ssa_lowering_micros: u128,
    pub ownership_validation_micros: u128,
    pub storage_legalization_micros: u128,
}

#[cfg(feature = "categorical-egraph-pilot")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CandidatePlanningTelemetry {
    planning_cache: crate::compiler::planning_cache::PlanningCacheTelemetry,
    representation_classification_micros: u128,
    ssa_lowering_micros: u128,
    ownership_validation_micros: u128,
    storage_legalization_micros: u128,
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
    pub candidate_count: usize,
    pub valid_candidate_count: usize,
    pub physical_frontier_size: usize,
    pub selected_candidate_hash: Option<u64>,
    pub selected_candidate_fingerprint: Option<String>,
    pub selected_candidate_index: usize,
    pub selected_profile: PhysicalOptimizationProfile,
    pub candidate_generation_micros: u128,
    pub candidate_planning_micros: u128,
    pub selection_micros: u128,
    pub candidates: Vec<CandidatePlanningReport>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FunctionOptimizationReport {
    pub regions: Vec<RegionOptimizationReport>,
    #[cfg(feature = "categorical-egraph-pilot")]
    pub associative_regions: Vec<AssociativeRegionOptimizationReport>,
    #[cfg(feature = "matroid-selection-pilot")]
    pub matroid_budget_selected: Option<bool>,
    #[cfg(feature = "traversal-fusion-pilot")]
    pub option_fusion_regions: Vec<OptionFusionRegionOptimizationReport>,
}

#[cfg(feature = "traversal-fusion-pilot")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionFusionCandidatePlanningReport {
    pub kind: crate::compiler::option_fusion::OptionFusionCandidateKind,
    pub stable_fingerprint: String,
    pub physical_cost: Option<PhysicalPlanCost>,
    pub failure: Option<CandidatePlanningFailure>,
    pub selected: bool,
    pub planning_micros: u128,
    pub planning_cache: crate::compiler::planning_cache::PlanningCacheTelemetry,
}

#[cfg(feature = "traversal-fusion-pilot")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionFusionRegionOptimizationReport {
    pub original_root: MonoCatId,
    pub fused_root: Option<MonoCatId>,
    pub selected_fused: bool,
    pub selected_fingerprint: String,
    pub certificate_validated: bool,
    pub certificate: Option<crate::compiler::option_fusion::TraversalFusionCertificate>,
    pub candidates: Vec<OptionFusionCandidatePlanningReport>,
    #[cfg(feature = "laminar-matroid-pilot")]
    pub site: Option<crate::compiler::site_accounting::OptimizationSiteId>,
    #[cfg(feature = "laminar-matroid-pilot")]
    pub site_footprint: Option<crate::compiler::site_accounting::SiteSsaFootprint>,
}

#[cfg(feature = "categorical-egraph-pilot")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociativeCandidatePlanningReport {
    pub schedule: crate::compiler::associative_scheduling::AssociativeSchedule,
    pub stable_fingerprint: String,
    pub physical_cost: Option<PhysicalPlanCost>,
    pub failure: Option<CandidatePlanningFailure>,
    pub selected: bool,
    pub planning_micros: u128,
    pub planning_cache: crate::compiler::planning_cache::PlanningCacheTelemetry,
}

#[cfg(feature = "categorical-egraph-pilot")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssociativeRegionOptimizationReport {
    pub original_root: MonoCatId,
    pub operand_count: usize,
    pub selected_schedule: crate::compiler::associative_scheduling::AssociativeSchedule,
    pub selected_fingerprint: String,
    pub selected_profile: PhysicalOptimizationProfile,
    pub certificate_validated: bool,
    pub candidates: Vec<AssociativeCandidatePlanningReport>,
}

#[derive(Clone, Debug)]
pub struct EGraphOptimizationReports {
    disposition: EGraphOptimizationDisposition,
    reports: SecondaryMap<DefId, Option<FunctionOptimizationReport>>,
    #[cfg(feature = "matroid-selection-pilot")]
    matroid_budget_report: Option<crate::compiler::matroid_budget::MatroidBudgetSelectionReport>,
    #[cfg(feature = "laminar-matroid-pilot")]
    laminar_budget_report: Option<crate::compiler::laminar_budget::LaminarBudgetSelectionReport>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EGraphOptimizationDisposition {
    DisabledPassThrough,
    Executed,
    /// Internal report authority used only while costing a certified trial
    /// candidate. It never escapes as a final optimized program.
    CandidatePlanning,
}

impl EGraphOptimizationReports {
    #[cfg(feature = "categorical-egraph-pilot")]
    fn candidate_planning() -> Self {
        Self {
            disposition: EGraphOptimizationDisposition::CandidatePlanning,
            reports: SecondaryMap::new(),
            #[cfg(feature = "matroid-selection-pilot")]
            matroid_budget_report: None,
            #[cfg(feature = "laminar-matroid-pilot")]
            laminar_budget_report: None,
        }
    }

    pub fn disposition(&self) -> EGraphOptimizationDisposition {
        self.disposition
    }

    pub fn functions(&self) -> &SecondaryMap<DefId, Option<FunctionOptimizationReport>> {
        &self.reports
    }

    #[cfg(feature = "matroid-selection-pilot")]
    pub fn matroid_budget(
        &self,
    ) -> Option<&crate::compiler::matroid_budget::MatroidBudgetSelectionReport> {
        self.matroid_budget_report.as_ref()
    }

    #[cfg(feature = "laminar-matroid-pilot")]
    pub fn laminar_budget(
        &self,
    ) -> Option<&crate::compiler::laminar_budget::LaminarBudgetSelectionReport> {
        self.laminar_budget_report.as_ref()
    }
}

#[derive(Clone)]
pub struct EGraphOptimizedMonoCatProgram {
    artifact: MonoCatArtifact,
    selected_target: SelectedTarget,
    optimization_reports: EGraphOptimizationReports,
}

pub(crate) struct OptimizationPassAccess {
    _private: (),
}

impl OptimizationPassAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct OptimizationCompletionCertificate {
    _private: (),
}

impl OptimizationCompletionCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
pub(crate) struct CandidateValidationCertificate {
    _private: (),
}

#[cfg(feature = "categorical-egraph-pilot")]
impl CandidateValidationCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
pub(crate) struct CertifiedOptimizerCandidate {
    artifact: MonoCatArtifact,
    selected_target: SelectedTarget,
    planning_reports: EGraphOptimizationReports,
}

#[cfg(feature = "categorical-egraph-pilot")]
impl CertifiedOptimizerCandidate {
    fn certify(
        module: MonoCatModule,
        structures: crate::structure_graph::StructureGraph,
        selected_target: SelectedTarget,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::after_candidate_validation(
                module,
                structures,
                CandidateValidationCertificate::new(),
            ),
            selected_target,
            planning_reports: EGraphOptimizationReports::candidate_planning(),
        }
    }

    pub(crate) fn open_for_candidate_classification(
        self,
        _access: crate::compiler::representation_classifier::CandidateClassificationAccess,
    ) -> (MonoCatArtifact, SelectedTarget, EGraphOptimizationReports) {
        (self.artifact, self.selected_target, self.planning_reports)
    }
}

impl EGraphOptimizedMonoCatProgram {
    pub fn module(&self) -> &MonoCatModule {
        self.artifact.module()
    }

    pub fn structures(&self) -> &crate::structure_graph::StructureGraph {
        self.artifact.structures()
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        &self.selected_target
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    fn complete(
        module: MonoCatModule,
        structures: crate::structure_graph::StructureGraph,
        selected_target: SelectedTarget,
        optimization_reports: EGraphOptimizationReports,
    ) -> Self {
        Self {
            artifact: MonoCatArtifact::after_optimization(
                module,
                structures,
                OptimizationCompletionCertificate::new(),
            ),
            selected_target,
            optimization_reports,
        }
    }

    pub(crate) fn begin_target_signing(
        self,
        _access: crate::compiler::representation_classifier::TargetSigningAccess,
    ) -> crate::compiler::representation_classifier::TargetSigningInput {
        crate::compiler::representation_classifier::TargetSigningInput::accept(
            self.artifact,
            self.selected_target,
            self.optimization_reports,
        )
    }
}

struct OptimizedModule {
    module: MonoCatModule,
    reports: EGraphOptimizationReports,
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
#[cfg(test)]
pub(crate) fn optimize_categorical_module(
    program: CallableMaterializedMonoCatProgram,
    config: &CategoricalEGraphConfig,
) -> Result<EGraphOptimizedMonoCatProgram, EGraphIntegrationError> {
    optimize_categorical_module_for_target(program, SelectedTarget::bootstrap_host(), config)
}

/// SPIKE (throwaway): the public route's checked optimization boundary in its
/// O0 disposition. The target spec permits an exact OriginalRetained result
/// (TARGET-PIPE-010 and the pipeline section). This runs exactly what the
/// disabled optimizer runs: the identity pass-through, then the
/// callable-topology preservation check, and records DisabledPassThrough.
/// Its only caller is the spike's usage-audited lowering in `pipeline.rs`.
pub(crate) fn retain_original_for_target(
    program: crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
    selected_target: SelectedTarget,
) -> Result<EGraphOptimizedMonoCatProgram, EGraphIntegrationError> {
    let (module, structures) = program.open_for_original_retention(OptimizationPassAccess::new());
    let optimized = validate_callable_topology(disabled_optimization(module))?;
    Ok(EGraphOptimizedMonoCatProgram::complete(
        optimized.module,
        structures,
        selected_target,
        optimized.reports,
    ))
}

fn disabled_optimization(module: MonoCatModule) -> OptimizedModule {
    OptimizedModule {
        module,
        reports: EGraphOptimizationReports {
            disposition: EGraphOptimizationDisposition::DisabledPassThrough,
            reports: SecondaryMap::new(),
            #[cfg(feature = "matroid-selection-pilot")]
            matroid_budget_report: None,
            #[cfg(feature = "laminar-matroid-pilot")]
            laminar_budget_report: None,
        },
    }
}

fn validate_callable_topology(
    mut optimized: OptimizedModule,
) -> Result<OptimizedModule, EGraphIntegrationError> {
    let topology = crate::compiler::callable_materialization::CallableMaterialization::verify_topology_preserved(
        &optimized.module,
    ).map_err(|error| {
        EGraphIntegrationError::Internal(format!(
            "optimizer violated callable topology authority: {error}"
        ))
    })?;
    optimized.module.callable_topology = Some(topology);
    Ok(optimized)
}

/// Runs target-aware categorical optimization and binds its output to the
/// exact selected target. Disabled optimization still executes this consuming
/// pass-through boundary and records an empty report set.
#[cfg(test)]
pub(crate) fn optimize_categorical_module_for_target(
    program: CallableMaterializedMonoCatProgram,
    selected_target: SelectedTarget,
    config: &CategoricalEGraphConfig,
) -> Result<EGraphOptimizedMonoCatProgram, EGraphIntegrationError> {
    let (module, structures) = program.open_for_optimization(OptimizationPassAccess::new());
    if !config.enabled {
        let optimized = validate_callable_topology(disabled_optimization(module))?;
        return Ok(EGraphOptimizedMonoCatProgram::complete(
            optimized.module,
            structures,
            selected_target,
            optimized.reports,
        ));
    }

    #[cfg(feature = "categorical-egraph-pilot")]
    {
        let optimized = validate_callable_topology(optimize_enabled(
            module,
            config,
            Some(PhysicalPlanningContext {
                structures: &structures,
                target: &selected_target,
            }),
        )?)?;
        Ok(EGraphOptimizedMonoCatProgram::complete(
            optimized.module,
            structures,
            selected_target,
            optimized.reports,
        ))
    }

    #[cfg(not(feature = "categorical-egraph-pilot"))]
    {
        let optimized = validate_callable_topology(disabled_optimization(module))?;
        Ok(EGraphOptimizedMonoCatProgram::complete(
            optimized.module,
            structures,
            selected_target,
            optimized.reports,
        ))
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
#[derive(Clone, Copy)]
struct PhysicalPlanningContext<'a> {
    structures: &'a crate::structure_graph::StructureGraph,
    target: &'a crate::compiler::target_layout::SelectedTarget,
}

#[cfg(feature = "categorical-egraph-pilot")]
fn optimize_enabled(
    original: MonoCatModule,
    config: &CategoricalEGraphConfig,
    planning: Option<PhysicalPlanningContext<'_>>,
) -> Result<OptimizedModule, EGraphIntegrationError> {
    use crate::compiler::primitive_semantics::{
        FloatSemantics, IntegerSemantics, PrimitiveEvaluationContext,
    };
    use crate::egraph::typed_pilot::{
        OptimizationEvidenceContext, RewriteCertificateChecker, TypedEGraphPilot,
    };
    use std::collections::{HashMap, HashSet};
    use std::time::Instant;

    // Work against a clone. The original module is never mutated, which makes
    // every failure path a true transactional fallback.
    let mut candidate = original.clone();
    crate::compiler::operational_semantics::validate_resource_failure_semantics(
        config.resource_failure_semantics,
    );
    crate::compiler::operational_semantics::validate_traversal_contract(
        config.traversal_execution_contract,
    )
    .map_err(|error| EGraphIntegrationError::Internal(error.to_string()))?;
    let exact_planning = planning.ok_or_else(|| {
        EGraphIntegrationError::Internal(
            "target-bound optimization requires an exact physical planning context".into(),
        )
    })?;
    let pilot = TypedEGraphPilot {
        limits: config.limits,
        constants: PrimitiveEvaluationContext {
            target: exact_planning.target.compact_fingerprint(),
            integer_semantics: IntegerSemantics::ExactI64,
            float_semantics: FloatSemantics::Unsupported,
        },
        evidence: OptimizationEvidenceContext {
            resource_failure_semantics: config.resource_failure_semantics,
            ..OptimizationEvidenceContext::default()
        },
    };
    let checker = RewriteCertificateChecker { pilot: &pilot };
    let mut reports = SecondaryMap::new();
    let mut planning_caches =
        crate::compiler::planning_cache::PhysicalPlanningCaches::new(config.planning_cache_mode);
    let semantic_context = planning.map(|planning| {
        crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint::with_policies(
            planning.target,
            pilot.evidence.policy,
            config.floating_point_policy,
            config.resource_failure_semantics,
            config.traversal_execution_contract,
        )
    });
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
        #[cfg(feature = "traversal-fusion-pilot")]
        let contains_registered_traversal = config
            .option_traversal_applications
            .contains_any(&reachable);
        #[cfg(not(feature = "traversal-fusion-pilot"))]
        let contains_registered_traversal = false;
        let region_roots = if contains_registered_traversal {
            Vec::new()
        } else {
            reachable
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
                .collect::<Vec<_>>()
        };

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
            let generation_start = Instant::now();
            let frontier = pilot.candidate_frontier(&source, config.frontier);
            let generation_elapsed = generation_start.elapsed();
            if frontier.resource_limited {
                let mut report = fallback_report(region_root, RegionFallbackReason::ResourceLimit);
                report.original_nodes = source.root.node_count();
                report.optimized_nodes = source.root.node_count();
                report.candidate_count = 1;
                report.valid_candidate_count = 1;
                report.candidate_generation_micros = generation_elapsed.as_micros();
                report.elapsed_micros = generation_elapsed.as_micros();
                function_report.regions.push(report);
                continue;
            }

            let anchor = ProvenanceSet::from_region(&original, region_root, &source);
            let mut semantic_candidates = Vec::with_capacity(1 + frontier.alternatives.len());
            semantic_candidates.push(frontier.original);
            semantic_candidates.extend(frontier.alternatives);
            let mut reports_for_candidates = Vec::with_capacity(semantic_candidates.len());
            let mut valid = Vec::<PlannedRegionCandidate>::new();
            let planning_start = Instant::now();

            for (candidate_index, semantic) in semantic_candidates.iter().enumerate() {
                let candidate_start = Instant::now();
                let planned = prepare_region_candidate(RegionCandidatePreparation {
                    current: &candidate,
                    original: &original,
                    definition,
                    definition_root: root,
                    region_root,
                    replacements: &replacements,
                    semantic,
                    source: &source,
                    anchor: &anchor,
                    checker: &checker,
                    planning,
                    semantic_context,
                    physical_profile: config.physical_profile,
                    planning_caches: &mut planning_caches,
                });
                match planned {
                    Ok(mut planned) => {
                        planned.original_index = candidate_index;
                        reports_for_candidates.push(CandidatePlanningReport {
                            stable_hash: semantic.stable_hash.0,
                            stable_fingerprint: planned
                                .stable_fingerprint
                                .map(|fingerprint| fingerprint.hexadecimal()),
                            semantic_cost: semantic.semantic_cost.into(),
                            physical_cost: planned.physical_cost,
                            failure: None,
                            selected: false,
                            planning_micros: candidate_start.elapsed().as_micros(),
                            representation_cache_hits: Some(
                                planned.telemetry.planning_cache.representation_hits,
                            ),
                            representation_cache_misses: Some(
                                planned.telemetry.planning_cache.representation_misses,
                            ),
                            layout_cache_hits: Some(planned.telemetry.planning_cache.layout_hits),
                            layout_cache_misses: Some(
                                planned.telemetry.planning_cache.layout_misses,
                            ),
                            abi_cache_hits: Some(
                                planned.telemetry.planning_cache.callable_abi_hits,
                            ),
                            abi_cache_misses: Some(
                                planned.telemetry.planning_cache.callable_abi_misses,
                            ),
                            effect_cache_hits: Some(planned.telemetry.planning_cache.effect_hits),
                            effect_cache_misses: Some(
                                planned.telemetry.planning_cache.effect_misses,
                            ),
                            evidence_cache_hits: Some(
                                planned.telemetry.planning_cache.evidence_hits,
                            ),
                            evidence_cache_misses: Some(
                                planned.telemetry.planning_cache.evidence_misses,
                            ),
                            primitive_cache_hits: Some(
                                planned.telemetry.planning_cache.primitive_hits,
                            ),
                            primitive_cache_misses: Some(
                                planned.telemetry.planning_cache.primitive_misses,
                            ),
                            representation_classification_micros: planned
                                .telemetry
                                .representation_classification_micros,
                            ssa_lowering_micros: planned.telemetry.ssa_lowering_micros,
                            ownership_validation_micros: planned
                                .telemetry
                                .ownership_validation_micros,
                            storage_legalization_micros: planned
                                .telemetry
                                .storage_legalization_micros,
                        });
                        valid.push(planned);
                    }
                    Err(failure) => reports_for_candidates.push(CandidatePlanningReport {
                        stable_hash: semantic.stable_hash.0,
                        stable_fingerprint: semantic_context.map(|context| {
                            crate::compiler::optimizer_fingerprint::fingerprint_candidate(
                                &semantic.expression.root,
                                planning
                                    .expect("semantic context requires planning")
                                    .structures,
                                context,
                                config.physical_profile,
                                &[],
                                &[],
                            )
                            .hexadecimal()
                        }),
                        semantic_cost: semantic.semantic_cost.into(),
                        physical_cost: None,
                        failure: Some(failure),
                        selected: false,
                        planning_micros: candidate_start.elapsed().as_micros(),
                        representation_cache_hits: None,
                        representation_cache_misses: None,
                        layout_cache_hits: None,
                        layout_cache_misses: None,
                        abi_cache_hits: None,
                        abi_cache_misses: None,
                        effect_cache_hits: None,
                        effect_cache_misses: None,
                        evidence_cache_hits: None,
                        evidence_cache_misses: None,
                        primitive_cache_hits: None,
                        primitive_cache_misses: None,
                        representation_classification_micros: 0,
                        ssa_lowering_micros: 0,
                        ownership_validation_micros: 0,
                        storage_legalization_micros: 0,
                    }),
                }
            }
            let planning_elapsed = planning_start.elapsed();
            let selection_start = Instant::now();
            let physical_frontier = if planning.is_some() {
                physical_pareto_frontier(&valid)
            } else {
                (0..valid.len()).collect()
            };
            let selected_valid = select_candidate(
                &valid,
                &physical_frontier,
                config.physical_profile,
                planning.is_some(),
            );
            let selection_elapsed = selection_start.elapsed();

            let Some(selected_valid) = selected_valid else {
                let mut report =
                    fallback_report(region_root, RegionFallbackReason::CandidateValidationFailed);
                report.original_nodes = source.root.node_count();
                report.optimized_nodes = source.root.node_count();
                report.candidate_count = semantic_candidates.len();
                report.valid_candidate_count = valid.len();
                report.physical_frontier_size = physical_frontier.len();
                report.selected_profile = config.physical_profile;
                report.candidate_generation_micros = generation_elapsed.as_micros();
                report.candidate_planning_micros = planning_elapsed.as_micros();
                report.selection_micros = selection_elapsed.as_micros();
                report.elapsed_micros =
                    (generation_elapsed + planning_elapsed + selection_elapsed).as_micros();
                report.candidates = reports_for_candidates;
                function_report.regions.push(report);
                continue;
            };
            let selected = valid.swap_remove(selected_valid);
            if let Some(report) = reports_for_candidates.get_mut(selected.original_index) {
                report.selected = true;
            }
            let chose_original = selected.original_index == 0;
            let replacement = selected.replacement;
            if !chose_original {
                candidate = selected.module;
                if let Some(replacement) = replacement {
                    replacements.insert(region_root, replacement);
                }
            }
            function_report.regions.push(RegionOptimizationReport {
                original_root: region_root,
                replacement_root: if chose_original { None } else { replacement },
                original_nodes: source.root.node_count(),
                optimized_nodes: selected.semantic.expression.root.node_count(),
                peak_egraph_nodes: frontier.peak_egraph_nodes,
                peak_egraph_classes: frontier.peak_egraph_classes,
                certificate_steps: selected.semantic.certificate.rewrites.len(),
                elapsed_micros: (generation_elapsed + planning_elapsed + selection_elapsed)
                    .as_micros(),
                fallback: chose_original.then_some(RegionFallbackReason::NoCostImprovement),
                certificate_hash: (!chose_original).then_some(selected.semantic.certificate.target),
                candidate_count: semantic_candidates.len(),
                valid_candidate_count: valid.len() + 1,
                physical_frontier_size: physical_frontier.len(),
                selected_candidate_hash: Some(selected.semantic.stable_hash.0),
                selected_candidate_fingerprint: selected
                    .stable_fingerprint
                    .map(|fingerprint| fingerprint.hexadecimal()),
                selected_candidate_index: selected.original_index,
                selected_profile: config.physical_profile,
                candidate_generation_micros: generation_elapsed.as_micros(),
                candidate_planning_micros: planning_elapsed.as_micros(),
                selection_micros: selection_elapsed.as_micros(),
                candidates: reports_for_candidates,
            });
        }
        if let Some(planning) = planning {
            optimize_associative_regions(
                &mut candidate,
                definition,
                config,
                planning,
                semantic_context.expect("physical planning has semantic context"),
                &mut planning_caches,
                &mut function_report,
            )?;
            #[cfg(feature = "traversal-fusion-pilot")]
            optimize_option_fusion_regions(
                &mut candidate,
                definition,
                config,
                planning,
                semantic_context.expect("physical planning has semantic context"),
                &mut planning_caches,
                &mut function_report,
            )?;
        }
        validate_transactional_fallback(
            &definition_snapshot,
            &candidate,
            definition,
            &function_report,
        )?;
        reports[definition] = Some(function_report);
    }

    #[cfg(all(feature = "matroid-selection-pilot", feature = "laminar-matroid-pilot"))]
    let laminar_requested = config.laminar_optimization_budget.is_some();
    #[cfg(all(
        feature = "matroid-selection-pilot",
        not(feature = "laminar-matroid-pilot")
    ))]
    let laminar_requested = false;

    #[cfg(feature = "matroid-selection-pilot")]
    let matroid_budget_report = if laminar_requested {
        None
    } else if let Some(rank) = config.matroid_optimization_budget {
        Some(
            crate::compiler::matroid_budget::apply_partition_matroid_budget(
                &original,
                &mut candidate,
                &mut reports,
                rank,
            )
            .map_err(|error| EGraphIntegrationError::Internal(error.to_string()))?,
        )
    } else {
        None
    };

    #[cfg(feature = "laminar-matroid-pilot")]
    let laminar_budget_report = if let (Some(budget), Some(planning)) =
        (config.laminar_optimization_budget.as_ref(), planning)
    {
        apply_live_laminar_site_budget(
            &original,
            &mut candidate,
            &reports,
            budget,
            planning,
            semantic_context.expect("physical laminar selection has semantic context"),
        )?
    } else {
        None
    };

    Ok(OptimizedModule {
        module: candidate,
        reports: EGraphOptimizationReports {
            disposition: EGraphOptimizationDisposition::Executed,
            reports,
            #[cfg(feature = "matroid-selection-pilot")]
            matroid_budget_report,
            #[cfg(feature = "laminar-matroid-pilot")]
            laminar_budget_report,
        },
    })
}

#[cfg(feature = "laminar-matroid-pilot")]
fn traversal_site_certificate_fingerprint(
    certificate: &crate::compiler::option_fusion::TraversalFusionCertificate,
) -> crate::compiler::optimizer_fingerprint::StableCandidateFingerprint {
    use crate::compiler::optimizer_fingerprint::StableHashWriter;
    let mut writer = StableHashWriter::new("loom.optimizer.site-traversal-certificate");
    certificate.source_hash.write_canonical(&mut writer);
    certificate.target_hash.write_canonical(&mut writer);
    certificate.functor_model.0.write_canonical(&mut writer);
    certificate.map_operation.0.write_canonical(&mut writer);
    certificate.fusion_evidence.0.write_canonical(&mut writer);
    certificate.outer_function.0.write_canonical(&mut writer);
    certificate.inner_function.0.write_canonical(&mut writer);
    certificate.source_contract.0.write_canonical(&mut writer);
    certificate.target_contract.0.write_canonical(&mut writer);
    certificate
        .resource_semantics
        .0
        .write_canonical(&mut writer);
    certificate.input_hash.write_canonical(&mut writer);
    writer.finish()
}

#[cfg(feature = "laminar-matroid-pilot")]
fn measure_definition_backend_instructions(
    module: &MonoCatModule,
    definition: DefId,
    planning: PhysicalPlanningContext<'_>,
) -> Result<u32, EGraphIntegrationError> {
    let expression = convert_region(module, module.definitions[definition].root).map_err(|_| {
        EGraphIntegrationError::Internal("laminar measurement conversion failed".into())
    })?;
    plan_candidate(module, definition, &expression, 0, planning)
        .map(|(cost, _)| cost.backend_instructions)
        .map_err(|failure| {
            EGraphIntegrationError::Internal(format!(
                "laminar measurement planning failed: {failure:?}"
            ))
        })
}

#[cfg(feature = "laminar-matroid-pilot")]
fn apply_live_laminar_site_budget(
    original: &MonoCatModule,
    candidate: &mut MonoCatModule,
    reports: &SecondaryMap<DefId, Option<FunctionOptimizationReport>>,
    budget: &crate::compiler::laminar_budget::LaminarOptimizationBudget,
    planning: PhysicalPlanningContext<'_>,
    semantic_context: crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint,
) -> Result<
    Option<crate::compiler::laminar_budget::LaminarBudgetSelectionReport>,
    EGraphIntegrationError,
> {
    use crate::compiler::certified_matroid::MatroidWeight;
    use crate::compiler::matroid_budget::OptimizationAlternativeOrigin;
    use crate::compiler::site_accounting::{
        CertifiedModularMetric, CertifiedSiteWeight, StableSourceRegionFingerprint,
        stable_optimization_site_fingerprint,
    };
    use crate::compiler::site_alternatives::{
        ModularityEvidence, SiteOptimizationAlternative, SiteOptimizationAlternativeCertificate,
        certify_site_alternatives, exhaustively_validate_small_site_modularity,
    };

    let mut by_function =
        std::collections::BTreeMap::<DefId, Vec<SiteOptimizationAlternative>>::new();
    for (definition, _) in original.definitions.iter() {
        let Some(report) = reports.get(definition).and_then(Option::as_ref) else {
            continue;
        };
        if !report.regions.is_empty() || !report.associative_regions.is_empty() {
            continue;
        }
        for region in report.option_fusion_regions.iter() {
            if !region.selected_fused || !region.certificate_validated {
                continue;
            }
            let (Some(site), Some(footprint), Some(replacement_root), Some(certificate)) = (
                region.site,
                region.site_footprint.clone(),
                region.fused_root,
                region.certificate.as_ref(),
            ) else {
                continue;
            };
            let Some(original_plan) = region.candidates.iter().find(|candidate| {
                candidate.kind
                    == crate::compiler::option_fusion::OptionFusionCandidateKind::Original
            }) else {
                continue;
            };
            let Some(fused_plan) = region.candidates.iter().find(|candidate| {
                candidate.kind == crate::compiler::option_fusion::OptionFusionCandidateKind::Fused
                    && candidate.selected
            }) else {
                continue;
            };
            let (Some(original_cost), Some(fused_cost)) =
                (original_plan.physical_cost, fused_plan.physical_cost)
            else {
                continue;
            };
            let reduction = i64::from(original_cost.backend_instructions)
                - i64::from(fused_cost.backend_instructions);
            if reduction <= 0 {
                continue;
            }
            let Some(candidate_fingerprint) =
                crate::compiler::optimizer_fingerprint::StableCandidateFingerprint::from_hexadecimal(
                    &fused_plan.stable_fingerprint,
                )
            else {
                continue;
            };
            let stable_site = stable_optimization_site_fingerprint(site);
            let ground_element =
                crate::compiler::site_alternatives::stable_site_ground_element_fingerprint(
                    site,
                    candidate_fingerprint,
                );
            by_function
                .entry(definition)
                .or_default()
                .push(SiteOptimizationAlternative {
                    site,
                    function: definition,
                    candidate: ground_element,
                    source_root: region.original_root,
                    replacement_root,
                    origin: OptimizationAlternativeOrigin::TraversalFusion,
                    local_physical_cost: fused_cost,
                    modular_weight: CertifiedSiteWeight {
                        site,
                        metric: CertifiedModularMetric::BackendLegalInstructionReduction,
                        delta: MatroidWeight(reduction),
                        original_region: site.source_region,
                        replacement_region: StableSourceRegionFingerprint(candidate_fingerprint),
                        original_metric: original_cost.backend_instructions,
                        replacement_metric: fused_cost.backend_instructions,
                        planning_context: semantic_context,
                    },
                    certificate: SiteOptimizationAlternativeCertificate {
                        origin: OptimizationAlternativeOrigin::TraversalFusion,
                        semantic_certificate: traversal_site_certificate_fingerprint(certificate),
                        source_site: stable_site,
                    },
                    footprint,
                    modularity: ModularityEvidence::Unproven,
                });
        }
    }

    let mut audited = Vec::new();
    for (definition, mut alternatives) in by_function {
        alternatives.sort_by_key(|alternative| alternative.candidate);
        let baseline = measure_definition_backend_instructions(original, definition, planning)?;
        let materialization_alternatives = alternatives.clone();
        let audit = exhaustively_validate_small_site_modularity(
            &mut alternatives,
            baseline,
            8,
            |selected| {
                let module = crate::compiler::laminar_budget::materialize_site_subset(
                    original,
                    candidate,
                    &materialization_alternatives,
                    selected,
                )
                .map_err(|_| crate::compiler::site_alternatives::SiteAlternativeError::ExhaustiveModularityFailed)?;
                measure_definition_backend_instructions(&module, definition, planning)
                    .map_err(|_| crate::compiler::site_alternatives::SiteAlternativeError::ExhaustiveModularityFailed)
            },
        );
        if audit.is_ok() {
            audited.extend(alternatives);
        }
    }
    if audited.is_empty() {
        return Ok(None);
    }
    let certified = certify_site_alternatives(audited)
        .map_err(|error| EGraphIntegrationError::Internal(error.to_string()))?;
    let function_names = original
        .definitions
        .iter()
        .map(|(definition, record)| (definition, record.name.clone()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let result = crate::compiler::laminar_budget::apply_laminar_budget_transactionally(
        original,
        candidate,
        &certified,
        &function_names,
        budget,
        |module, definition| {
            measure_definition_backend_instructions(module, definition, planning)
                .map_err(|_| crate::compiler::laminar_budget::LaminarBudgetError::Materialization)
        },
    )
    .map_err(|error| EGraphIntegrationError::Internal(error.to_string()))?;
    Ok(Some(result))
}

#[cfg(feature = "traversal-fusion-pilot")]
struct PlannedOptionFusionCandidate {
    kind: crate::compiler::option_fusion::OptionFusionCandidateKind,
    module: MonoCatModule,
    replacement_root: MonoCatId,
    physical_cost: PhysicalPlanCost,
    stable_fingerprint: crate::compiler::optimizer_fingerprint::StableCandidateFingerprint,
    certificate: Option<crate::compiler::option_fusion::TraversalFusionCertificate>,
    target_application: Option<crate::compiler::option_fusion::ResolvedTraversalApplication>,
    planning_micros: u128,
    planning_cache: crate::compiler::planning_cache::PlanningCacheTelemetry,
}

/// Implements `impl:OPT-OPTION-FUSION`.
/// Implements `impl:OPT-TRAVERSAL-FUSION-TRANSACTION`.
/// Requirements: `OPT-OPTION-FUSION-001`, `OPT-TRAVERSAL-FUSION-TRANSACTION-001`.
#[cfg(feature = "traversal-fusion-pilot")]
#[allow(clippy::too_many_arguments)]
fn optimize_option_fusion_regions(
    candidate: &mut MonoCatModule,
    definition: DefId,
    config: &CategoricalEGraphConfig,
    planning: PhysicalPlanningContext<'_>,
    semantic_context: crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint,
    planning_caches: &mut crate::compiler::planning_cache::PhysicalPlanningCaches,
    report: &mut FunctionOptimizationReport,
) -> Result<(), EGraphIntegrationError> {
    use crate::compiler::option_fusion::{
        OptionFusionCandidateKind, discover_option_fusion_plans, make_traversal_fusion_certificate,
        materialize_fused_option_plan, verify_traversal_fusion_certificate,
    };
    use std::collections::HashMap;
    use std::time::Instant;

    let mut plans = discover_option_fusion_plans(
        candidate,
        candidate.definitions[definition].root,
        &config.option_traversal_applications,
        &config.traversal_fusion_evidence,
        planning.structures,
        config.resource_failure_semantics,
    );
    plans.sort_by_key(|plan| plan.root.as_u32());
    for plan in plans {
        let source = candidate.clone();
        let definition_root = source.definitions[definition].root;
        #[cfg(feature = "laminar-matroid-pilot")]
        let site_descriptor = crate::compiler::option_fusion::describe_option_fusion_site(
            &source,
            definition,
            &plan,
            planning.structures,
        )
        .ok();
        let validated = config
            .traversal_fusion_evidence
            .get(plan.fusion_evidence)
            .ok_or_else(|| {
                EGraphIntegrationError::Internal(
                    "Option fusion plan lost validated traversal evidence".into(),
                )
            })?;
        let mut planned = Vec::new();
        let mut reports = Vec::new();
        for kind in [
            OptionFusionCandidateKind::Original,
            OptionFusionCandidateKind::Fused,
        ] {
            let started = Instant::now();
            let result = (|| {
                let mut temporary = source.clone();
                let (replacement_root, target_application, certificate) = match kind {
                    OptionFusionCandidateKind::Original => (plan.root, None, None),
                    OptionFusionCandidateKind::Fused => {
                        let (fused_root, application) = materialize_fused_option_plan(
                            &mut temporary,
                            &plan,
                            planning.structures,
                        )
                        .map_err(|_| CandidatePlanningFailure::Materialization)?;
                        let replacements = HashMap::from([(plan.root, fused_root)]);
                        let rebuilt = rebuild_with_replacements(
                            &mut temporary,
                            &source,
                            definition_root,
                            &replacements,
                            &mut HashMap::new(),
                        )
                        .map_err(|_| CandidatePlanningFailure::Materialization)?;
                        temporary.definitions[definition].root = rebuilt;
                        let certificate = make_traversal_fusion_certificate(
                            &source,
                            &temporary,
                            &plan,
                            fused_root,
                            &config.traversal_fusion_evidence,
                            planning.structures,
                            config.resource_failure_semantics,
                        )
                        .map_err(|_| CandidatePlanningFailure::CertificateReplay)?;
                        verify_traversal_fusion_certificate(
                            &source,
                            &temporary,
                            &plan,
                            fused_root,
                            &application,
                            &certificate,
                            &config.traversal_fusion_evidence,
                            planning.structures,
                            config.resource_failure_semantics,
                        )
                        .map_err(|_| CandidatePlanningFailure::CertificateReplay)?;
                        (fused_root, Some(application), Some(certificate))
                    }
                };
                let full_expression =
                    convert_region(&temporary, temporary.definitions[definition].root)
                        .map_err(|_| CandidatePlanningFailure::SignatureValidation)?;
                let fingerprint = crate::compiler::optimizer_fingerprint::fingerprint_candidate(
                    &full_expression.root,
                    planning.structures,
                    semantic_context,
                    config.physical_profile,
                    &[validated.model_fingerprint],
                    &[validated.evidence_fingerprint],
                );
                let local_plans = planning_caches.prepare_candidate(
                    &full_expression.root,
                    fingerprint,
                    planning.structures,
                    planning.target.layout(),
                    semantic_context,
                );
                let (physical_cost, mut telemetry) = plan_candidate(
                    &temporary,
                    definition,
                    &full_expression,
                    fingerprint.tie_break(),
                    planning,
                )?;
                telemetry.planning_cache = local_plans.telemetry;
                Ok::<_, CandidatePlanningFailure>(PlannedOptionFusionCandidate {
                    kind,
                    module: temporary,
                    replacement_root,
                    physical_cost,
                    stable_fingerprint: fingerprint,
                    certificate,
                    target_application,
                    planning_micros: started.elapsed().as_micros(),
                    planning_cache: telemetry.planning_cache,
                })
            })();
            match result {
                Ok(value) => {
                    reports.push(OptionFusionCandidatePlanningReport {
                        kind,
                        stable_fingerprint: value.stable_fingerprint.hexadecimal(),
                        physical_cost: Some(value.physical_cost),
                        failure: None,
                        selected: false,
                        planning_micros: value.planning_micros,
                        planning_cache: value.planning_cache,
                    });
                    planned.push(value);
                }
                Err(failure) => reports.push(OptionFusionCandidatePlanningReport {
                    kind,
                    stable_fingerprint: String::new(),
                    physical_cost: None,
                    failure: Some(failure),
                    selected: false,
                    planning_micros: started.elapsed().as_micros(),
                    planning_cache:
                        crate::compiler::planning_cache::PlanningCacheTelemetry::default(),
                }),
            }
        }
        let Some(original_index) = planned
            .iter()
            .position(|candidate| candidate.kind == OptionFusionCandidateKind::Original)
        else {
            report
                .option_fusion_regions
                .push(OptionFusionRegionOptimizationReport {
                    original_root: plan.root,
                    fused_root: None,
                    selected_fused: false,
                    selected_fingerprint: String::new(),
                    certificate_validated: false,
                    certificate: None,
                    candidates: reports,
                    #[cfg(feature = "laminar-matroid-pilot")]
                    site: site_descriptor.as_ref().map(|(site, _)| *site),
                    #[cfg(feature = "laminar-matroid-pilot")]
                    site_footprint: site_descriptor
                        .as_ref()
                        .map(|(_, footprint)| footprint.clone()),
                });
            continue;
        };
        let fused_index = planned
            .iter()
            .position(|candidate| candidate.kind == OptionFusionCandidateKind::Fused);
        let selected = fused_index
            .filter(|fused| {
                compare_physical_quality(
                    planned[*fused].physical_cost,
                    planned[original_index].physical_cost,
                    config.physical_profile,
                ) == std::cmp::Ordering::Less
            })
            .unwrap_or(original_index);
        let selected_candidate = planned.swap_remove(selected);
        if let Some(entry) = reports.iter_mut().find(|entry| {
            entry.kind == selected_candidate.kind
                && entry.stable_fingerprint == selected_candidate.stable_fingerprint.hexadecimal()
        }) {
            entry.selected = true;
        }
        let selected_fused = selected_candidate.kind == OptionFusionCandidateKind::Fused;
        let certificate_validated = if let (Some(certificate), Some(application)) = (
            selected_candidate.certificate.as_ref(),
            selected_candidate.target_application.as_ref(),
        ) {
            verify_traversal_fusion_certificate(
                &source,
                &selected_candidate.module,
                &plan,
                selected_candidate.replacement_root,
                application,
                certificate,
                &config.traversal_fusion_evidence,
                planning.structures,
                config.resource_failure_semantics,
            )
            .is_ok()
        } else {
            !selected_fused
        };
        if selected_fused && certificate_validated {
            *candidate = selected_candidate.module.clone();
        }
        report
            .option_fusion_regions
            .push(OptionFusionRegionOptimizationReport {
                original_root: plan.root,
                fused_root: selected_fused.then_some(selected_candidate.replacement_root),
                selected_fused,
                selected_fingerprint: selected_candidate.stable_fingerprint.hexadecimal(),
                certificate_validated,
                certificate: selected_candidate.certificate.clone(),
                candidates: reports,
                #[cfg(feature = "laminar-matroid-pilot")]
                site: site_descriptor.as_ref().map(|(site, _)| *site),
                #[cfg(feature = "laminar-matroid-pilot")]
                site_footprint: site_descriptor
                    .as_ref()
                    .map(|(_, footprint)| footprint.clone()),
            });
    }
    Ok(())
}

#[cfg(feature = "categorical-egraph-pilot")]
struct PlannedAssociativeCandidate {
    schedule: crate::compiler::associative_scheduling::AssociativeSchedule,
    module: MonoCatModule,
    replacement_root: MonoCatId,
    physical_cost: PhysicalPlanCost,
    stable_fingerprint: crate::compiler::optimizer_fingerprint::StableCandidateFingerprint,
    certificate: crate::compiler::associative_scheduling::AssociativeSchedulingCertificate,
    planning_micros: u128,
    planning_cache: crate::compiler::planning_cache::PlanningCacheTelemetry,
}

/// Implements `impl:OPT-ASSOCIATIVE-SCHEDULING`.
/// Requirements: `OPT-ASSOCIATIVE-SCHEDULING-001`.
#[cfg(feature = "categorical-egraph-pilot")]
#[allow(clippy::too_many_arguments)]
fn optimize_associative_regions(
    candidate: &mut MonoCatModule,
    definition: DefId,
    config: &CategoricalEGraphConfig,
    planning: PhysicalPlanningContext<'_>,
    semantic_context: crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint,
    planning_caches: &mut crate::compiler::planning_cache::PhysicalPlanningCaches,
    report: &mut FunctionOptimizationReport,
) -> Result<(), EGraphIntegrationError> {
    use crate::compiler::associative_scheduling::{
        AssociativeSchedule, discover_associative_plans, make_scheduling_certificate,
        materialize_schedule, verify_scheduling_certificate,
    };
    use std::collections::{BTreeSet, HashMap};
    use std::time::Instant;

    if config.reassociation_evidence.find_any().is_none() {
        return Ok(());
    }
    let mut plans = discover_associative_plans(
        candidate,
        definition,
        &config.reassociation_evidence,
        planning.structures,
    );
    // Outer/maximal regions are evaluated first. This prevents a later parent
    // schedule from referring to a stale pre-replacement shared child.
    plans.sort_by_key(|plan| (std::cmp::Reverse(plan.operands.len()), plan.root.as_u32()));

    for plan in plans {
        let source = candidate.clone();
        let definition_root = source.definitions[definition].root;
        if !reachable_nodes(&source, definition_root).contains(&plan.root) {
            continue;
        }
        let validated = config
            .reassociation_evidence
            .get(plan.operational_evidence)
            .ok_or_else(|| {
                EGraphIntegrationError::Internal(
                    "associative plan lost validated operational evidence".into(),
                )
            })?;
        if validated.evidence.target != planning.target.compact_fingerprint()
            || validated.evidence.active_floating_policy != config.floating_point_policy
        {
            continue;
        }
        let mut planned = Vec::<PlannedAssociativeCandidate>::new();
        let mut reports = Vec::<AssociativeCandidatePlanningReport>::new();
        let mut fingerprints = BTreeSet::new();
        for schedule in [
            AssociativeSchedule::Original,
            AssociativeSchedule::LeftAssociated,
            AssociativeSchedule::RightAssociated,
            AssociativeSchedule::Balanced,
        ] {
            let started = Instant::now();
            let result = (|| {
                let mut temporary = source.clone();
                let scheduled_root = materialize_schedule(&mut temporary, &plan, schedule)
                    .map_err(|_| CandidatePlanningFailure::Materialization)?;
                if schedule != AssociativeSchedule::Original {
                    let replacements = HashMap::from([(plan.root, scheduled_root)]);
                    let rebuilt = rebuild_with_replacements(
                        &mut temporary,
                        &source,
                        definition_root,
                        &replacements,
                        &mut HashMap::new(),
                    )
                    .map_err(|_| CandidatePlanningFailure::Materialization)?;
                    temporary.definitions[definition].root = rebuilt;
                }
                let expression = convert_region(&temporary, scheduled_root)
                    .map_err(|_| CandidatePlanningFailure::SignatureValidation)?;
                let fingerprint = crate::compiler::optimizer_fingerprint::fingerprint_candidate(
                    &expression.root,
                    planning.structures,
                    semantic_context,
                    config.physical_profile,
                    &[validated.model_fingerprint],
                    &[validated.evidence_fingerprint],
                );
                if !fingerprints.insert(fingerprint) {
                    return Ok(None);
                }
                let certificate = make_scheduling_certificate(
                    &source,
                    &temporary,
                    &plan,
                    scheduled_root,
                    schedule,
                    &config.reassociation_evidence,
                    planning.structures,
                    config.resource_failure_semantics,
                )
                .map_err(|_| CandidatePlanningFailure::CertificateReplay)?;
                verify_scheduling_certificate(
                    &source,
                    &temporary,
                    &plan,
                    scheduled_root,
                    &certificate,
                    &config.reassociation_evidence,
                    planning.structures,
                    config.resource_failure_semantics,
                )
                .map_err(|_| CandidatePlanningFailure::CertificateReplay)?;
                let local_plans = planning_caches.prepare_candidate(
                    &expression.root,
                    fingerprint,
                    planning.structures,
                    planning.target.layout(),
                    semantic_context,
                );
                let (physical_cost, mut telemetry) = plan_candidate(
                    &temporary,
                    definition,
                    &expression,
                    fingerprint.tie_break(),
                    planning,
                )?;
                telemetry.planning_cache = local_plans.telemetry;
                Ok(Some(PlannedAssociativeCandidate {
                    schedule,
                    module: temporary,
                    replacement_root: scheduled_root,
                    physical_cost,
                    stable_fingerprint: fingerprint,
                    certificate,
                    planning_micros: started.elapsed().as_micros(),
                    planning_cache: telemetry.planning_cache,
                }))
            })();
            match result {
                Ok(Some(value)) => {
                    reports.push(AssociativeCandidatePlanningReport {
                        schedule,
                        stable_fingerprint: value.stable_fingerprint.hexadecimal(),
                        physical_cost: Some(value.physical_cost),
                        failure: None,
                        selected: false,
                        planning_micros: value.planning_micros,
                        planning_cache: value.planning_cache,
                    });
                    planned.push(value);
                }
                Ok(None) => {}
                Err(failure) => reports.push(AssociativeCandidatePlanningReport {
                    schedule,
                    stable_fingerprint: String::new(),
                    physical_cost: None,
                    failure: Some(failure),
                    selected: false,
                    planning_micros: started.elapsed().as_micros(),
                    planning_cache:
                        crate::compiler::planning_cache::PlanningCacheTelemetry::default(),
                }),
            }
        }
        let Some(original_index) = planned
            .iter()
            .position(|candidate| candidate.schedule == AssociativeSchedule::Original)
        else {
            continue;
        };
        let frontier = (0..planned.len())
            .filter(|index| {
                !(0..planned.len()).any(|other| {
                    other != *index
                        && physically_dominates(
                            planned[other].physical_cost,
                            planned[*index].physical_cost,
                        )
                })
            })
            .collect::<Vec<_>>();
        let best = frontier
            .into_iter()
            .min_by(|left, right| {
                compare_physical(
                    planned[*left].physical_cost,
                    planned[*right].physical_cost,
                    config.physical_profile,
                )
            })
            .unwrap_or(original_index);
        let selected = if compare_physical_quality(
            planned[best].physical_cost,
            planned[original_index].physical_cost,
            config.physical_profile,
        ) == std::cmp::Ordering::Less
        {
            best
        } else {
            original_index
        };
        let selected_candidate = planned.swap_remove(selected);
        if let Some(entry) = reports.iter_mut().find(|entry| {
            entry.schedule == selected_candidate.schedule
                && entry.stable_fingerprint == selected_candidate.stable_fingerprint.hexadecimal()
        }) {
            entry.selected = true;
        }
        let certificate_validated = verify_scheduling_certificate(
            &source,
            &selected_candidate.module,
            &plan,
            selected_candidate.replacement_root,
            &selected_candidate.certificate,
            &config.reassociation_evidence,
            planning.structures,
            config.resource_failure_semantics,
        )
        .is_ok();
        if selected_candidate.schedule != AssociativeSchedule::Original {
            *candidate = selected_candidate.module.clone();
        }
        report
            .associative_regions
            .push(AssociativeRegionOptimizationReport {
                original_root: plan.root,
                operand_count: plan.operands.len(),
                selected_schedule: selected_candidate.schedule,
                selected_fingerprint: selected_candidate.stable_fingerprint.hexadecimal(),
                selected_profile: config.physical_profile,
                certificate_validated,
                candidates: reports,
            });
    }
    Ok(())
}

#[cfg(feature = "categorical-egraph-pilot")]
struct RegionCandidatePreparation<'a> {
    current: &'a MonoCatModule,
    original: &'a MonoCatModule,
    definition: DefId,
    definition_root: MonoCatId,
    region_root: MonoCatId,
    replacements: &'a std::collections::HashMap<MonoCatId, MonoCatId>,
    semantic: &'a crate::egraph::typed_pilot::CategoricalCandidate,
    source: &'a crate::egraph::typed_pilot::ValidatedCatRegion,
    anchor: &'a ProvenanceSet,
    checker: &'a crate::egraph::typed_pilot::RewriteCertificateChecker<'a>,
    planning: Option<PhysicalPlanningContext<'a>>,
    semantic_context:
        Option<crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint>,
    physical_profile: PhysicalOptimizationProfile,
    planning_caches: &'a mut crate::compiler::planning_cache::PhysicalPlanningCaches,
}

#[cfg(feature = "categorical-egraph-pilot")]
struct PlannedRegionCandidate {
    original_index: usize,
    semantic: crate::egraph::typed_pilot::CategoricalCandidate,
    module: MonoCatModule,
    replacement: Option<MonoCatId>,
    physical_cost: Option<PhysicalPlanCost>,
    telemetry: CandidatePlanningTelemetry,
    stable_fingerprint: Option<crate::compiler::optimizer_fingerprint::StableCandidateFingerprint>,
}

/// Implements `impl:OPT-CANDIDATE-TRANSACTION`.
/// Requirements: `OPT-CANDIDATE-TRANSACTION-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn prepare_region_candidate(
    input: RegionCandidatePreparation<'_>,
) -> Result<PlannedRegionCandidate, CandidatePlanningFailure> {
    if input
        .checker
        .verify(input.source, &input.semantic.certificate)
        .as_ref()
        != Ok(&input.semantic.expression)
    {
        return Err(CandidatePlanningFailure::CertificateReplay);
    }
    input
        .semantic
        .expression
        .validate()
        .map_err(|_| CandidatePlanningFailure::SignatureValidation)?;
    if input.semantic.expression.root.data.signature != input.source.root.data.signature {
        return Err(CandidatePlanningFailure::SignatureValidation);
    }

    let is_original = input.semantic.stable_hash.0 == input.source.root.stable_hash();
    let mut temporary = input.current.clone();
    let replacement = if is_original {
        None
    } else {
        let replacement = materialize_candidate(
            &mut temporary,
            &input.semantic.expression.root,
            input.region_root,
            input.anchor,
        )
        .map_err(|_| CandidatePlanningFailure::Materialization)?;
        let mut replacements = input.replacements.clone();
        replacements.insert(input.region_root, replacement);
        let rebuilt = rebuild_with_replacements(
            &mut temporary,
            input.original,
            input.definition_root,
            &replacements,
            &mut std::collections::HashMap::new(),
        )
        .map_err(|_| CandidatePlanningFailure::Materialization)?;
        temporary.definitions[input.definition].root = rebuilt;
        Some(replacement)
    };

    let (physical_cost, telemetry, stable_fingerprint) = match input.planning {
        Some(planning) => {
            let fingerprint = crate::compiler::optimizer_fingerprint::fingerprint_candidate(
                &input.semantic.expression.root,
                planning.structures,
                input
                    .semantic_context
                    .expect("planning has semantic context"),
                input.physical_profile,
                &[],
                &[],
            );
            let local_plans = input.planning_caches.prepare_candidate(
                &input.semantic.expression.root,
                fingerprint,
                planning.structures,
                planning.target.layout(),
                input
                    .semantic_context
                    .expect("planning has semantic context"),
            );
            let planned = plan_candidate(
                &temporary,
                input.definition,
                &input.semantic.expression,
                fingerprint.tie_break(),
                planning,
            )?;
            let mut telemetry = planned.1;
            telemetry.planning_cache = local_plans.telemetry;
            (Some(planned.0), telemetry, Some(fingerprint))
        }
        None => (None, CandidatePlanningTelemetry::default(), None),
    };
    Ok(PlannedRegionCandidate {
        original_index: 0,
        semantic: input.semantic.clone(),
        module: temporary,
        replacement,
        physical_cost,
        telemetry,
        stable_fingerprint,
    })
}

/// Implements `impl:OPT-PHYSICAL-PLANNING`.
/// Implements `impl:OPT-PHYSICAL-PLANNING-VALIDATOR`.
/// Requirements: `OPT-PHYSICAL-PLANNING-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn plan_candidate(
    module: &MonoCatModule,
    definition: DefId,
    expression: &crate::egraph::typed_pilot::ValidatedCatRegion,
    stable_hash: u64,
    planning: PhysicalPlanningContext<'_>,
) -> Result<(PhysicalPlanCost, CandidatePlanningTelemetry), CandidatePlanningFailure> {
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::lir::backend_legal::{BackendInstruction, BackendTerminator};
    use crate::lir::function::FunctionOrigin;

    let candidate = CertifiedOptimizerCandidate::certify(
        module.clone(),
        planning.structures.clone(),
        planning.target.clone(),
    );
    let classification_start = std::time::Instant::now();
    let lowerable = RepresentationClassifier::classify_optimizer_candidate(candidate).map_err(
        |failure| match failure {
            crate::compiler::representation_classifier::CandidateClassificationFailure::Signing => {
                CandidatePlanningFailure::SignatureValidation
            }
            crate::compiler::representation_classifier::CandidateClassificationFailure::Representation => {
                CandidatePlanningFailure::RepresentationClassification
            }
        },
    )?;
    let representation_classification_micros = classification_start.elapsed().as_micros();
    let ssa_start = std::time::Instant::now();
    let lir = crate::compiler::ssa_lowerer::SSALowerer::lower(lowerable)
        .map_err(|_| CandidatePlanningFailure::SsaLowering)?;
    let ssa_lowering_micros = ssa_start.elapsed().as_micros();
    let ownership_start = std::time::Instant::now();
    let validated = crate::lir::validated::OwnershipValidatedLirModule::validate(lir)
        .map_err(|_| CandidatePlanningFailure::OwnershipValidation)?;
    let ownership_validation_micros = ownership_start.elapsed().as_micros();
    let storage_start = std::time::Instant::now();
    let legal = crate::compiler::storage_legalizer::legalize_storage(validated, planning.target)
        .map_err(|_| CandidatePlanningFailure::StorageLegalization)?;
    legal
        .validate_for_target(planning.target)
        .map_err(|_| CandidatePlanningFailure::StorageLegalization)?;
    let storage_legalization_micros = storage_start.elapsed().as_micros();

    let mut cost = PhysicalPlanCost {
        categorical_nodes: expression.root.node_count().try_into().unwrap_or(u32::MAX),
        stable_tiebreak: stable_hash,
        ..PhysicalPlanCost::default()
    };
    for (function_id, function) in legal.functions.iter() {
        if function.origin != FunctionOrigin::Source(definition) {
            continue;
        }
        cost.backend_instructions = cost
            .backend_instructions
            .saturating_add(function.instructions.len().try_into().unwrap_or(u32::MAX));
        cost.backend_unit_dependency_depth = backend_unit_dependency_depth(function);
        validate_exact_width_backend_arithmetic(function)?;
        for (_, instruction) in function.instructions.iter() {
            match &instruction.operation {
                BackendInstruction::AllocateEnvironment { .. } => {
                    cost.heap_allocations = cost.heap_allocations.saturating_add(1)
                }
                BackendInstruction::AllocateHeapDictionary { .. } => {
                    cost.heap_dictionary_allocations =
                        cost.heap_dictionary_allocations.saturating_add(1)
                }
                BackendInstruction::Retain { .. } => cost.retains = cost.retains.saturating_add(1),
                BackendInstruction::Release { .. } => {
                    cost.releases = cost.releases.saturating_add(1)
                }
                BackendInstruction::CallIndirect { .. } => {
                    cost.indirect_calls = cost.indirect_calls.saturating_add(1)
                }
                BackendInstruction::LoadDictionaryMethod { .. } => {
                    cost.managed_loads = cost.managed_loads.saturating_add(2)
                }
                BackendInstruction::LoadEnvironmentField { .. }
                | BackendInstruction::TakeOwnedCaptureForDrop { .. }
                | BackendInstruction::TakeOwnedSumFieldForDrop { .. }
                | BackendInstruction::TakeOwnedDictionaryFieldForDrop { .. } => {
                    cost.managed_loads = cost.managed_loads.saturating_add(1)
                }
                _ => {}
            }
        }
        for (_, block) in function.blocks.iter() {
            if matches!(
                block.terminator,
                Some(BackendTerminator::Branch { .. } | BackendTerminator::Switch { .. })
            ) {
                cost.branches = cost.branches.saturating_add(1);
            }
        }
        if let Some(frame) = legal.frame_plans.get(function_id).and_then(Option::as_ref) {
            for (_, slot) in frame.slots.iter() {
                if let Some(slot) = slot {
                    cost.stack_slots = cost.stack_slots.saturating_add(1);
                    cost.stack_bytes = cost.stack_bytes.saturating_add(slot.size);
                }
            }
            for (_, slot) in frame.dictionary_slots.iter() {
                if let Some(slot) = slot {
                    cost.stack_slots = cost.stack_slots.saturating_add(1);
                    cost.stack_bytes = cost.stack_bytes.saturating_add(slot.size);
                }
            }
        }
    }
    Ok((
        cost,
        CandidatePlanningTelemetry {
            planning_cache: crate::compiler::planning_cache::PlanningCacheTelemetry::default(),
            representation_classification_micros,
            ssa_lowering_micros,
            ownership_validation_micros,
            storage_legalization_micros,
        },
    ))
}

/// Implements `impl:OPT-REASSOCIATION-WIDTH-BACKEND-VALIDATOR`.
/// Requirements: `OPT-REASSOCIATION-WIDTH-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn validate_exact_width_backend_arithmetic(
    function: &crate::lir::backend_legal::BackendLegalFunction,
) -> Result<(), CandidatePlanningFailure> {
    use crate::lir::backend_legal::{BackendInstruction, BackendValueKind};
    use crate::lir::types::LirType;
    let is_i64 = |value| {
        matches!(
            function.values.get(value).map(|data| data.kind),
            Some(BackendValueKind::Scalar(LirType::I64))
        )
    };
    for (_, instruction) in function.instructions.iter() {
        if let BackendInstruction::IAddWrapping { lhs, rhs }
        | BackendInstruction::IMulWrapping { lhs, rhs } = &instruction.operation
        {
            if !is_i64(*lhs)
                || !is_i64(*rhs)
                || instruction
                    .results
                    .iter()
                    .copied()
                    .any(|value| !is_i64(value))
            {
                return Err(CandidatePlanningFailure::StorageLegalization);
            }
        }
    }
    Ok(())
}

/// Implements `impl:OPT-DEPENDENCY-DEPTH`.
/// Implements `impl:OPT-DEPENDENCY-DEPTH-VALIDATOR`.
/// Requirements: `OPT-DEPENDENCY-DEPTH-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn backend_unit_dependency_depth(
    function: &crate::lir::backend_legal::BackendLegalFunction,
) -> DependencyDepth {
    use crate::lir::backend_legal::{
        BackendInstruction, BackendTerminator, BackendValueDefinition,
    };
    use crate::lir::ids::{BackendInstId, BackendValueId};
    use std::collections::{HashMap, HashSet};

    fn value_depth(
        function: &crate::lir::backend_legal::BackendLegalFunction,
        value: BackendValueId,
        memo: &mut HashMap<BackendValueId, u32>,
        visiting: &mut HashSet<BackendValueId>,
    ) -> Option<u32> {
        if let Some(depth) = memo.get(&value) {
            return Some(*depth);
        }
        if !visiting.insert(value) {
            return None;
        }
        let depth = match function.values.get(value)?.definition {
            BackendValueDefinition::BlockParameter { .. } => 0,
            BackendValueDefinition::InstructionResult { instruction, .. } => {
                instruction_depth(function, instruction, memo, visiting)?
            }
        };
        visiting.remove(&value);
        memo.insert(value, depth);
        Some(depth)
    }

    fn instruction_depth(
        function: &crate::lir::backend_legal::BackendLegalFunction,
        instruction: BackendInstId,
        memo: &mut HashMap<BackendValueId, u32>,
        visiting: &mut HashSet<BackendValueId>,
    ) -> Option<u32> {
        let operation = &function.instructions.get(instruction)?.operation;
        let binary = |left, right, memo: &mut HashMap<_, _>, visiting: &mut HashSet<_>| {
            Some(
                value_depth(function, left, memo, visiting)?
                    .max(value_depth(function, right, memo, visiting)?)
                    .saturating_add(1),
            )
        };
        match operation {
            BackendInstruction::IConst { .. }
            | BackendInstruction::FunctionRef { .. }
            | BackendInstruction::StaticDictionaryRef { .. }
            | BackendInstruction::ImmortalStaticEnvironment { .. } => Some(0),
            BackendInstruction::IAddWrapping { lhs, rhs }
            | BackendInstruction::ISubWrapping { lhs, rhs }
            | BackendInstruction::IMulWrapping { lhs, rhs }
            | BackendInstruction::IDivChecked { lhs, rhs }
            | BackendInstruction::IModChecked { lhs, rhs }
            | BackendInstruction::ICmp { lhs, rhs, .. } => binary(*lhs, *rhs, memo, visiting),
            BackendInstruction::BorrowProjection { value }
            | BackendInstruction::Retain { value }
            | BackendInstruction::CallableCode { callable: value }
            | BackendInstruction::CallableEnvironment { callable: value } => {
                value_depth(function, *value, memo, visiting)
            }
            // Calls, memory, CFG-sensitive capabilities, and opaque aggregates
            // intentionally make the first unit-depth metric unavailable.
            _ => None,
        }
    }

    let mut memo = HashMap::new();
    let mut visiting = HashSet::new();
    let mut maximum = 0;
    let mut saw_return = false;
    for (_, block) in function.blocks.iter() {
        let Some(BackendTerminator::Return { values }) = &block.terminator else {
            continue;
        };
        saw_return = true;
        for value in values {
            let Some(depth) = value_depth(function, *value, &mut memo, &mut visiting) else {
                return DependencyDepth::Unavailable;
            };
            maximum = maximum.max(depth);
        }
    }
    if saw_return {
        DependencyDepth::Known(maximum)
    } else {
        DependencyDepth::Unavailable
    }
}

/// Implements `impl:OPT-PHYSICAL-SELECTION-VALIDATOR`.
/// Requirements: `OPT-PHYSICAL-SELECTION-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn physical_pareto_frontier(candidates: &[PlannedRegionCandidate]) -> Vec<usize> {
    let mut frontier = candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| candidate.physical_cost.is_some())
        .filter(|(index, candidate)| {
            let cost = candidate.physical_cost.expect("filtered physical cost");
            !candidates.iter().enumerate().any(|(other_index, other)| {
                other_index != *index
                    && other
                        .physical_cost
                        .is_some_and(|other_cost| physically_dominates(other_cost, cost))
            })
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    frontier.sort_by_key(|index| candidates[*index].semantic.stable_hash);
    frontier
}

#[cfg(feature = "categorical-egraph-pilot")]
fn physically_dominates(left: PhysicalPlanCost, right: PhysicalPlanCost) -> bool {
    let left_values = physical_coordinates(left);
    let right_values = physical_coordinates(right);
    left_values
        .iter()
        .zip(&right_values)
        .all(|(left, right)| left <= right)
        && left_values
            .iter()
            .zip(&right_values)
            .any(|(left, right)| left < right)
}

#[cfg(feature = "categorical-egraph-pilot")]
fn physical_coordinates(cost: PhysicalPlanCost) -> [u64; 12] {
    [
        u64::from(cost.heap_allocations),
        u64::from(cost.heap_dictionary_allocations),
        u64::from(cost.stack_slots),
        u64::from(cost.stack_bytes),
        u64::from(cost.retains),
        u64::from(cost.releases),
        u64::from(cost.indirect_calls),
        u64::from(cost.branches),
        u64::from(cost.backend_instructions),
        cost.backend_unit_dependency_depth.selection_value(),
        u64::from(cost.managed_loads),
        u64::from(cost.categorical_nodes),
    ]
}

/// Implements `impl:OPT-PHYSICAL-SELECTION`.
/// Requirements: `OPT-PHYSICAL-SELECTION-001`.
#[cfg(feature = "categorical-egraph-pilot")]
fn select_candidate(
    candidates: &[PlannedRegionCandidate],
    frontier: &[usize],
    profile: PhysicalOptimizationProfile,
    use_physical_cost: bool,
) -> Option<usize> {
    let original = candidates
        .iter()
        .position(|candidate| candidate.original_index == 0)?;
    let mut eligible = if use_physical_cost {
        frontier.to_vec()
    } else {
        (0..candidates.len()).collect()
    };
    eligible.sort_by(|left, right| {
        if use_physical_cost {
            compare_physical(
                candidates[*left].physical_cost.expect("physical candidate"),
                candidates[*right]
                    .physical_cost
                    .expect("physical candidate"),
                profile,
            )
        } else {
            candidates[*left]
                .semantic
                .semantic_cost
                .cmp(&candidates[*right].semantic.semantic_cost)
        }
    });
    let best = *eligible.first()?;
    let strictly_better = if use_physical_cost {
        compare_physical_quality(
            candidates[best].physical_cost?,
            candidates[original].physical_cost?,
            profile,
        ) == std::cmp::Ordering::Less
    } else {
        candidates[best].semantic.semantic_cost < candidates[original].semantic.semantic_cost
    };
    Some(if strictly_better { best } else { original })
}

#[cfg(feature = "categorical-egraph-pilot")]
fn compare_physical_quality(
    mut left: PhysicalPlanCost,
    mut right: PhysicalPlanCost,
    profile: PhysicalOptimizationProfile,
) -> std::cmp::Ordering {
    // The stable hash makes selection deterministic among equally good
    // alternatives; it is not itself a physical improvement over candidate
    // zero.
    left.stable_tiebreak = 0;
    right.stable_tiebreak = 0;
    compare_physical(left, right, profile)
}

#[cfg(feature = "categorical-egraph-pilot")]
fn compare_physical(
    left: PhysicalPlanCost,
    right: PhysicalPlanCost,
    profile: PhysicalOptimizationProfile,
) -> std::cmp::Ordering {
    fn rc(cost: PhysicalPlanCost) -> u32 {
        cost.retains.saturating_add(cost.releases)
    }
    fn heaps(cost: PhysicalPlanCost) -> u32 {
        cost.heap_allocations
            .saturating_add(cost.heap_dictionary_allocations)
    }
    let left_key = match profile {
        PhysicalOptimizationProfile::Balanced => [
            u64::from(heaps(left)),
            u64::from(rc(left)),
            u64::from(left.indirect_calls),
            u64::from(left.backend_instructions),
            u64::from(left.branches),
            u64::from(left.stack_bytes),
            u64::from(left.categorical_nodes),
            left.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowAllocation => [
            u64::from(heaps(left)),
            u64::from(left.stack_bytes),
            u64::from(rc(left)),
            u64::from(left.backend_instructions),
            u64::from(left.indirect_calls),
            u64::from(left.branches),
            u64::from(left.categorical_nodes),
            left.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowRcTraffic => [
            u64::from(rc(left)),
            u64::from(heaps(left)),
            u64::from(left.managed_loads),
            u64::from(left.backend_instructions),
            u64::from(left.indirect_calls),
            u64::from(left.branches),
            u64::from(left.categorical_nodes),
            left.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowDispatch => [
            u64::from(left.indirect_calls),
            u64::from(left.branches),
            u64::from(heaps(left)),
            u64::from(rc(left)),
            u64::from(left.backend_instructions),
            u64::from(left.stack_bytes),
            u64::from(left.categorical_nodes),
            left.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::SmallCode => [
            u64::from(left.backend_instructions),
            u64::from(left.categorical_nodes),
            u64::from(left.branches),
            u64::from(left.indirect_calls),
            u64::from(heaps(left)),
            u64::from(rc(left)),
            u64::from(left.stack_bytes),
            left.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowDependencyDepth => [
            u64::from(heaps(left)),
            u64::from(rc(left)),
            u64::from(left.indirect_calls),
            left.backend_unit_dependency_depth.selection_value(),
            u64::from(left.backend_instructions),
            u64::from(left.branches),
            u64::from(left.stack_bytes),
            left.stable_tiebreak,
        ],
    };
    let right_key = match profile {
        PhysicalOptimizationProfile::Balanced => [
            u64::from(heaps(right)),
            u64::from(rc(right)),
            u64::from(right.indirect_calls),
            u64::from(right.backend_instructions),
            u64::from(right.branches),
            u64::from(right.stack_bytes),
            u64::from(right.categorical_nodes),
            right.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowAllocation => [
            u64::from(heaps(right)),
            u64::from(right.stack_bytes),
            u64::from(rc(right)),
            u64::from(right.backend_instructions),
            u64::from(right.indirect_calls),
            u64::from(right.branches),
            u64::from(right.categorical_nodes),
            right.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowRcTraffic => [
            u64::from(rc(right)),
            u64::from(heaps(right)),
            u64::from(right.managed_loads),
            u64::from(right.backend_instructions),
            u64::from(right.indirect_calls),
            u64::from(right.branches),
            u64::from(right.categorical_nodes),
            right.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowDispatch => [
            u64::from(right.indirect_calls),
            u64::from(right.branches),
            u64::from(heaps(right)),
            u64::from(rc(right)),
            u64::from(right.backend_instructions),
            u64::from(right.stack_bytes),
            u64::from(right.categorical_nodes),
            right.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::SmallCode => [
            u64::from(right.backend_instructions),
            u64::from(right.categorical_nodes),
            u64::from(right.branches),
            u64::from(right.indirect_calls),
            u64::from(heaps(right)),
            u64::from(rc(right)),
            u64::from(right.stack_bytes),
            right.stable_tiebreak,
        ],
        PhysicalOptimizationProfile::LowDependencyDepth => [
            u64::from(heaps(right)),
            u64::from(rc(right)),
            u64::from(right.indirect_calls),
            right.backend_unit_dependency_depth.selection_value(),
            u64::from(right.backend_instructions),
            u64::from(right.branches),
            u64::from(right.stack_bytes),
            right.stable_tiebreak,
        ],
    };
    left_key.cmp(&right_key)
}

/// Implements `impl:OPT-FALLBACK-VALIDATOR`.
/// Implements `impl:OPT-CANDIDATE-TRANSACTION-VALIDATOR`.
/// Implements `impl:OPT-TRAVERSAL-FUSION-TRANSACTION-VALIDATOR`.
/// Requirements: `OPT-FALLBACK-001`, `OPT-CANDIDATE-TRANSACTION-001`,
/// `OPT-TRAVERSAL-FUSION-TRANSACTION-001`.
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
        .any(|region| region.replacement_root.is_some())
        || report.associative_regions.iter().any(|region| {
            region.selected_schedule
                != crate::compiler::associative_scheduling::AssociativeSchedule::Original
        })
        || {
            #[cfg(feature = "traversal-fusion-pilot")]
            {
                report
                    .option_fusion_regions
                    .iter()
                    .any(|region| region.selected_fused)
            }
            #[cfg(not(feature = "traversal-fusion-pilot"))]
            {
                false
            }
        };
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
        candidate_count: 0,
        valid_candidate_count: 0,
        physical_frontier_size: 0,
        selected_candidate_hash: None,
        selected_candidate_fingerprint: None,
        selected_candidate_index: 0,
        selected_profile: PhysicalOptimizationProfile::Balanced,
        candidate_generation_micros: 0,
        candidate_planning_micros: 0,
        selection_micros: 0,
        candidates: Vec::new(),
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
            PrimitiveId::I64AddWrapping
                | PrimitiveId::I64SubWrapping
                | PrimitiveId::I64MulWrapping
                | PrimitiveId::I64NegWrapping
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
    selected_target: &crate::compiler::target_layout::SelectedTarget,
) -> Result<crate::egraph::typed_pilot::PilotValue, EGraphIntegrationError> {
    use crate::compiler::primitive_semantics::{
        FloatSemantics, IntegerSemantics, PrimitiveEvaluationContext,
    };
    let region = convert_region(module, root)
        .map_err(|reason| EGraphIntegrationError::Internal(format!("{reason:?}")))?;
    crate::egraph::typed_pilot::interpret_region(
        &region.root,
        input,
        &PrimitiveEvaluationContext {
            target: selected_target.compact_fingerprint(),
            integer_semantics: IntegerSemantics::ExactI64,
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
    let mut children = Vec::new();
    node.visit_children(|child| children.push(child));
    children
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
    use crate::egraph::typed_pilot::SaturationLimits;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::ids::StructureId;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    use cranelift_entity::EntityRef;
    use std::time::Duration;

    fn typed_fixture(
        module: MonoCatModule,
        structures: StructureGraph,
    ) -> CallableMaterializedMonoCatProgram {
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

    fn optimize_fixture(
        module: MonoCatModule,
        structures: StructureGraph,
        config: &CategoricalEGraphConfig,
    ) -> EGraphOptimizedMonoCatProgram {
        optimize_categorical_module(typed_fixture(module, structures), config).unwrap()
    }

    fn optimize_fixture_for_target(
        module: MonoCatModule,
        structures: StructureGraph,
        target: SelectedTarget,
        config: &CategoricalEGraphConfig,
    ) -> EGraphOptimizedMonoCatProgram {
        optimize_categorical_module_for_target(typed_fixture(module, structures), target, config)
            .unwrap()
    }

    fn reducible_module() -> (MonoCatModule, DefId, MonoCatId) {
        let pair = StructureId::new(0);
        let i64_structure = StructureId::new(1);
        let mut graph = MonoCatGraph::new();
        let primitive = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddWrapping,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let multiply = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64MulWrapping,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let fanout = graph.add_node(
            MonoCatNode::CatFanout {
                left: primitive,
                right: multiply,
            },
            SourceAnchor::Synthetic,
        );
        let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: fst,
                inner: fanout,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        module.node_signatures[primitive] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        module.node_signatures[multiply] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        module.node_signatures[fst] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        module.node_signatures[fanout] = Some(ConcreteMorphismSignature {
            source: pair,
            target: pair,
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

    fn reducible_structures() -> StructureGraph {
        let mut structures = StructureGraph::new();
        let pair = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        structures.nodes[pair] = ConcreteStructure::Product {
            fields: smallvec::smallvec![i64_structure, i64_structure],
        };
        structures
    }

    fn associative_optimizer_fixture(
        primitive: PrimitiveId,
        operand_count: usize,
        first_operand_depth: usize,
    ) -> (
        MonoCatModule,
        DefId,
        StructureGraph,
        crate::compiler::reassociation::OperationalReassociationEvidenceRegistry,
    ) {
        use crate::compiler::evidence::{
            EvidencePolicy, EvidenceRegistry, register_initial_i64_models,
        };
        use crate::compiler::optimizer_fingerprint::{
            FloatingPointOptimizationPolicy, RepresentationSemanticFingerprint,
            fingerprint_resolved_operation, fingerprint_structure,
        };
        use crate::compiler::reassociation::{
            ConcreteOperationSemantics, FloatingPointOptimizationPolicyRequirement,
            IntegerOperationSemanticsFingerprint, OperationalReassociationEvidence,
            OperationalReassociationEvidenceRegistry, ReassociationAllocationBehavior,
            ReassociationOwnershipBehavior, ReassociationStatusBehavior, ReassociationTrapBehavior,
        };
        use crate::egraph::typed_pilot::LawId;
        use crate::pcg::module::StaticOperationEvidenceSelection;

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
        let model_id = if primitive == PrimitiveId::I64AddWrapping {
            models.additive_monoid
        } else {
            models.multiplicative_monoid
        };
        let model = algebra.model(model_id).unwrap();
        let operation = model.operations[0].clone();
        let evidence = model.evidence;
        let target = crate::compiler::target_layout::SelectedTarget::bootstrap_host();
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
                    target: target.compact_fingerprint(),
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
        let operation_node = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[operation_node] = Some(ConcreteMorphismSignature {
            source: pair,
            target: i64_structure,
        });
        module.static_operation_evidence[operation_node] = Some(StaticOperationEvidenceSelection {
            model: model_id,
            evidence,
            operation_ordinal: 0,
        });
        let identities = (0..operand_count)
            .map(|_| {
                let identity = module
                    .graph
                    .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
                module.node_signatures[identity] = Some(ConcreteMorphismSignature {
                    source: i64_structure,
                    target: i64_structure,
                });
                identity
            })
            .collect::<Vec<_>>();
        let mut first = identities[0];
        if first_operand_depth > 0 {
            let subtract = module.graph.add_node(
                MonoCatNode::CatPrimitive {
                    primitive: PrimitiveId::I64SubWrapping,
                    arity: 2,
                },
                SourceAnchor::Synthetic,
            );
            module.node_signatures[subtract] = Some(ConcreteMorphismSignature {
                source: pair,
                target: i64_structure,
            });
            for _ in 0..first_operand_depth {
                let fanout = module.graph.add_node(
                    MonoCatNode::CatFanout {
                        left: first,
                        right: identities[1],
                    },
                    SourceAnchor::Synthetic,
                );
                module.node_signatures[fanout] = Some(ConcreteMorphismSignature {
                    source: i64_structure,
                    target: pair,
                });
                first = module.graph.add_node(
                    MonoCatNode::CatCompose {
                        outer: subtract,
                        inner: fanout,
                    },
                    SourceAnchor::Synthetic,
                );
                module.node_signatures[first] = Some(ConcreteMorphismSignature {
                    source: i64_structure,
                    target: i64_structure,
                });
            }
        }
        let mut root = first;
        for identity in &identities[1..] {
            let fanout = module.graph.add_node(
                MonoCatNode::CatFanout {
                    left: root,
                    right: *identity,
                },
                SourceAnchor::Synthetic,
            );
            module.node_signatures[fanout] = Some(ConcreteMorphismSignature {
                source: i64_structure,
                target: pair,
            });
            root = module.graph.add_node(
                MonoCatNode::CatCompose {
                    outer: operation_node,
                    inner: fanout,
                },
                SourceAnchor::Synthetic,
            );
            module.node_signatures[root] = Some(ConcreteMorphismSignature {
                source: i64_structure,
                target: i64_structure,
            });
        }
        let definition = module.definitions.push(MonoCatDefinition {
            name: "associative_chain".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: Some(ConcreteMorphismSignature {
                source: i64_structure,
                target: i64_structure,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        (module, definition, structures, registry)
    }

    #[test]
    fn live_module_region_is_substituted_only_after_certificate_validation() {
        let (module, definition, root) = reducible_module();
        let original_count = module.graph.node_count();
        let optimized = optimize_fixture(
            module,
            reducible_structures(),
            &CategoricalEGraphConfig::default(),
        );
        let report = optimized.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap();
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
                primitive: PrimitiveId::I64AddWrapping,
                arity: 2
            }
        ));
        assert!(optimized.module().graph.node_count() > original_count);
    }

    #[test]
    fn disabled_and_resource_limited_passes_preserve_the_source_root() {
        let (module, definition, root) = reducible_module();
        let disabled = optimize_fixture(
            module.clone(),
            reducible_structures(),
            &CategoricalEGraphConfig {
                enabled: false,
                limits: SaturationLimits::default(),
                ..CategoricalEGraphConfig::default()
            },
        );
        assert_eq!(disabled.module().definitions[definition].root, root);
        assert_eq!(
            disabled.module().graph.node_count(),
            module.graph.node_count()
        );

        let limited = optimize_fixture(
            module.clone(),
            reducible_structures(),
            &CategoricalEGraphConfig {
                enabled: true,
                limits: SaturationLimits {
                    iteration_limit: 0,
                    node_limit: 0,
                    node_growth_multiplier: 1,
                    time_limit: Duration::ZERO,
                    memory_limit_bytes: 0,
                },
                ..CategoricalEGraphConfig::default()
            },
        );
        assert_eq!(limited.module().definitions[definition].root, root);
        assert_eq!(
            limited.module().graph.node_count(),
            module.graph.node_count()
        );
    }

    #[test]
    fn exact_selected_target_survives_disabled_enabled_and_signing_boundaries() {
        use crate::compiler::target_layout::{
            NativeCallingConvention, TargetDataLayout, TargetTriple,
        };

        let layout = TargetDataLayout::bootstrap_64();
        let target_a = SelectedTarget::new(
            TargetTriple("p2a1-target-a".into()),
            layout.clone(),
            NativeCallingConvention::SystemV,
        )
        .unwrap();
        let target_b = SelectedTarget::new(
            TargetTriple("p2a1-target-b".into()),
            layout,
            NativeCallingConvention::SystemV,
        )
        .unwrap();
        assert_eq!(target_a.layout(), target_b.layout());
        assert_ne!(target_a.native_identity(), target_b.native_identity());
        assert_ne!(
            target_a.compact_fingerprint(),
            target_b.compact_fingerprint()
        );

        let (module, _, _) = reducible_module();
        let disabled = optimize_fixture_for_target(
            module,
            reducible_structures(),
            target_a.clone(),
            &CategoricalEGraphConfig {
                enabled: false,
                ..CategoricalEGraphConfig::default()
            },
        );
        assert_eq!(disabled.selected_target(), &target_a);
        assert_eq!(
            disabled.optimization_reports().disposition(),
            EGraphOptimizationDisposition::DisabledPassThrough
        );
        let signed =
            crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(
                disabled,
            )
            .unwrap();
        assert_eq!(signed.selected_target(), &target_a);

        let (module_a, definition_a, _) = reducible_module();
        let enabled_a = optimize_fixture_for_target(
            module_a,
            reducible_structures(),
            target_a.clone(),
            &CategoricalEGraphConfig::default(),
        );
        let (module_b, definition_b, _) = reducible_module();
        let enabled_b = optimize_fixture_for_target(
            module_b,
            reducible_structures(),
            target_b.clone(),
            &CategoricalEGraphConfig::default(),
        );
        assert_eq!(enabled_a.selected_target(), &target_a);
        assert_eq!(enabled_b.selected_target(), &target_b);
        let fingerprint_a = enabled_a.optimization_reports().functions()[definition_a]
            .as_ref()
            .and_then(|report| report.regions.first())
            .and_then(|region| region.selected_candidate_fingerprint.as_ref())
            .expect("enabled target A must report a selected candidate");
        let fingerprint_b = enabled_b.optimization_reports().functions()[definition_b]
            .as_ref()
            .and_then(|report| report.regions.first())
            .and_then(|region| region.selected_candidate_fingerprint.as_ref())
            .expect("enabled target B must report a selected candidate");
        assert_ne!(fingerprint_a, fingerprint_b);
    }

    #[test]
    fn recursion_and_dynamic_application_delimit_regions() {
        let (mut module, definition, _) = reducible_module();
        let definition_signature = module.definitions[definition].signature.clone().unwrap();
        let fix = module.graph.add_node(
            MonoCatNode::CatFix { func: definition },
            SourceAnchor::Synthetic,
        );
        module.node_signatures[fix] = Some(definition_signature);
        let i64_object = module
            .callable_signatures
            .objects
            .push(crate::pcg::callable_signature::SemanticObject::I64);
        let pair_object = module.callable_signatures.objects.push(
            crate::pcg::callable_signature::SemanticObject::Product(smallvec::smallvec![
                i64_object, i64_object
            ]),
        );
        let callable = module.callable_signatures.declare(
            crate::pcg::callable_signature::CallableEntrySignature {
                domain: pair_object,
                codomain: i64_object,
                parameter_ownership: crate::pcg::callable_signature::OwnershipConvention::Consumed,
                result_ownership: crate::pcg::callable_signature::OwnershipConvention::Produced,
                effects: module.callable_signatures.pure_effects,
            },
        );
        module.callable_signatures.by_definition[definition] = Some(callable);
        module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        module.definitions[definition].root = fix;
        let original_count = module.graph.node_count();
        let optimized = optimize_fixture(
            module,
            reducible_structures(),
            &CategoricalEGraphConfig::default(),
        );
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
        let optimized = optimize_fixture(
            module,
            reducible_structures(),
            &CategoricalEGraphConfig::default(),
        );
        assert_eq!(optimized.module().definitions[definition].root, wrapper);
        assert_eq!(optimized.module().graph.node_count(), original_count);
        assert!(
            optimized.optimization_reports().functions()[definition]
                .as_ref()
                .unwrap()
                .regions
                .iter()
                .all(|region| region.replacement_root.is_none())
        );
    }

    #[test]
    fn exact_physical_planning_selects_lower_backend_instruction_candidate() {
        let (module, definition, _) = reducible_module();
        let optimized = optimize_fixture_for_target(
            module,
            reducible_structures(),
            crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
            &CategoricalEGraphConfig::default(),
        );
        let region = &optimized.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .regions[0];
        assert_eq!(region.candidate_count, 2);
        assert_eq!(region.valid_candidate_count, 2);
        assert_eq!(region.physical_frontier_size, 1);
        assert_eq!(region.selected_candidate_index, 1);
        let original = region.candidates[0].physical_cost.unwrap();
        let selected = region.candidates[region.selected_candidate_index]
            .physical_cost
            .unwrap();
        assert!(
            selected.backend_instructions < original.backend_instructions,
            "original={original:?}, selected={selected:?}, region={region:?}"
        );
        assert!(region.candidates[region.selected_candidate_index].selected);
    }

    #[cfg(feature = "matroid-selection-pilot")]
    #[test]
    fn matroid_budget_selects_two_functions_and_is_cache_deterministic() {
        use crate::compiler::planning_cache::PlanningCacheMode;

        let (mut module, first, original_root) = reducible_module();
        module.definitions[first].name = "budget_function_0".into();
        for index in 1..4 {
            module.definitions.push(MonoCatDefinition {
                name: format!("budget_function_{index}"),
                kind: module.definitions[first].kind,
                user_parameter_count: module.definitions[first].user_parameter_count,
                root: original_root,
                signature: module.definitions[first].signature.clone(),
                provenance: SourceAnchor::Synthetic,
            });
        }
        let compile = |rank, cache| {
            optimize_fixture_for_target(
                module.clone(),
                reducible_structures(),
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &CategoricalEGraphConfig {
                    matroid_optimization_budget: Some(rank),
                    planning_cache_mode: cache,
                    ..CategoricalEGraphConfig::default()
                },
            )
        };

        let cached = compile(2, PlanningCacheMode::Enabled);
        let uncached = compile(2, PlanningCacheMode::Disabled);
        let cached_budget = cached.optimization_reports().matroid_budget().unwrap();
        let uncached_budget = uncached.optimization_reports().matroid_budget().unwrap();
        assert_eq!(cached_budget.eligible_candidates, 4);
        assert_eq!(cached_budget.certificate, uncached_budget.certificate);
        assert_eq!(
            cached_budget
                .decisions
                .iter()
                .filter(|decision| decision.selected)
                .count(),
            2
        );
        assert_eq!(
            cached
                .module()
                .definitions
                .values()
                .filter(|definition| definition.root != original_root)
                .count(),
            2
        );
        assert_eq!(
            cached
                .module()
                .definitions
                .values()
                .map(|definition| definition.root != original_root)
                .collect::<Vec<_>>(),
            uncached
                .module()
                .definitions
                .values()
                .map(|definition| definition.root != original_root)
                .collect::<Vec<_>>()
        );

        let none = compile(0, PlanningCacheMode::Enabled);
        assert!(
            none.module()
                .definitions
                .values()
                .all(|definition| definition.root == original_root)
        );
        let all = compile(4, PlanningCacheMode::Enabled);
        assert!(
            all.module()
                .definitions
                .values()
                .all(|definition| definition.root != original_root)
        );
    }

    #[test]
    fn low_dependency_depth_selects_balanced_eight_operand_schedule() {
        use crate::compiler::associative_scheduling::AssociativeSchedule;
        let (module, definition, structures, registry) =
            associative_optimizer_fixture(PrimitiveId::I64AddWrapping, 8, 0);
        let optimized = optimize_fixture_for_target(
            module,
            structures,
            crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
            &CategoricalEGraphConfig {
                physical_profile: PhysicalOptimizationProfile::LowDependencyDepth,
                reassociation_evidence: registry,
                ..CategoricalEGraphConfig::default()
            },
        );
        let associative = &optimized.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .associative_regions;
        assert_eq!(associative.len(), 1, "{associative:?}");
        assert_eq!(associative[0].operand_count, 8);
        assert_eq!(
            associative[0].selected_schedule,
            AssociativeSchedule::Balanced
        );
        let depth = |schedule| {
            associative[0]
                .candidates
                .iter()
                .find(|candidate| candidate.schedule == schedule)
                .and_then(|candidate| candidate.physical_cost)
                .map(|cost| cost.backend_unit_dependency_depth)
        };
        assert_eq!(
            depth(AssociativeSchedule::Original),
            Some(DependencyDepth::Known(7))
        );
        assert_eq!(
            depth(AssociativeSchedule::RightAssociated),
            Some(DependencyDepth::Known(7))
        );
        assert_eq!(
            depth(AssociativeSchedule::Balanced),
            Some(DependencyDepth::Known(3))
        );
        assert!(associative[0].certificate_validated);
    }

    #[test]
    fn low_dependency_depth_uses_actual_asymmetric_operand_arrival_depths() {
        use crate::compiler::associative_scheduling::AssociativeSchedule;
        let (module, definition, structures, registry) =
            associative_optimizer_fixture(PrimitiveId::I64AddWrapping, 4, 10);
        let optimized = optimize_fixture_for_target(
            module,
            structures,
            crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
            &CategoricalEGraphConfig {
                physical_profile: PhysicalOptimizationProfile::LowDependencyDepth,
                reassociation_evidence: registry,
                ..CategoricalEGraphConfig::default()
            },
        );
        let associative = &optimized.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .associative_regions[0];
        assert_eq!(
            associative.selected_schedule,
            AssociativeSchedule::RightAssociated
        );
        let depth = |schedule| {
            associative
                .candidates
                .iter()
                .find(|candidate| candidate.schedule == schedule)
                .and_then(|candidate| candidate.physical_cost)
                .map(|cost| cost.backend_unit_dependency_depth)
        };
        assert_eq!(
            depth(AssociativeSchedule::Balanced),
            Some(DependencyDepth::Known(12))
        );
        assert_eq!(
            depth(AssociativeSchedule::RightAssociated),
            Some(DependencyDepth::Known(11))
        );
    }

    #[test]
    fn associative_scheduling_is_identical_with_enabled_and_disabled_caches() {
        use crate::compiler::planning_cache::PlanningCacheMode;
        let compile = |mode| {
            let (module, definition, structures, registry) =
                associative_optimizer_fixture(PrimitiveId::I64MulWrapping, 8, 0);
            let optimized = optimize_fixture_for_target(
                module,
                structures,
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &CategoricalEGraphConfig {
                    physical_profile: PhysicalOptimizationProfile::LowDependencyDepth,
                    planning_cache_mode: mode,
                    reassociation_evidence: registry,
                    ..CategoricalEGraphConfig::default()
                },
            );
            optimized.optimization_reports().functions()[definition]
                .as_ref()
                .unwrap()
                .associative_regions[0]
                .clone()
        };
        let cached = compile(PlanningCacheMode::Enabled);
        let uncached = compile(PlanningCacheMode::Disabled);
        assert_eq!(cached.selected_schedule, uncached.selected_schedule);
        assert_eq!(cached.selected_fingerprint, uncached.selected_fingerprint);
        assert_eq!(
            cached
                .candidates
                .iter()
                .map(|candidate| (
                    candidate.schedule,
                    candidate.stable_fingerprint.clone(),
                    candidate.physical_cost,
                ))
                .collect::<Vec<_>>(),
            uncached
                .candidates
                .iter()
                .map(|candidate| (
                    candidate.schedule,
                    candidate.stable_fingerprint.clone(),
                    candidate.physical_cost,
                ))
                .collect::<Vec<_>>()
        );
        assert!(
            cached
                .candidates
                .iter()
                .any(|candidate| candidate.planning_cache.representation_hits > 0)
        );
        assert!(uncached.candidates.iter().all(|candidate| {
            candidate.planning_cache.representation_hits == 0
                && candidate.planning_cache.effect_hits == 0
        }));
    }

    #[test]
    fn physical_selection_is_deterministic_across_repeated_compilation() {
        let (module, definition, root) = reducible_module();
        let compile = || {
            optimize_fixture_for_target(
                module.clone(),
                reducible_structures(),
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &CategoricalEGraphConfig::default(),
            )
        };
        let first = compile();
        let second = compile();
        let first_report = &first.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .regions[0];
        let second_report = &second.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .regions[0];
        assert_eq!(
            first_report.selected_candidate_hash,
            second_report.selected_candidate_hash
        );
        assert_eq!(first_report.selected_candidate_index, 1);
        assert_ne!(first.module().definitions[definition].root, root);
        assert_eq!(
            first_report
                .candidates
                .iter()
                .map(|candidate| (candidate.stable_hash, candidate.physical_cost))
                .collect::<Vec<_>>(),
            second_report
                .candidates
                .iter()
                .map(|candidate| (candidate.stable_hash, candidate.physical_cost))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn cache_enabled_and_disabled_select_identical_physical_candidate() {
        use crate::compiler::planning_cache::PlanningCacheMode;
        let (module, definition, _) = reducible_module();
        let compile = |mode| {
            optimize_fixture_for_target(
                module.clone(),
                reducible_structures(),
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &CategoricalEGraphConfig {
                    planning_cache_mode: mode,
                    ..CategoricalEGraphConfig::default()
                },
            )
        };
        let cached = compile(PlanningCacheMode::Enabled);
        let uncached = compile(PlanningCacheMode::Disabled);
        let cached_region = &cached.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .regions[0];
        let uncached_region = &uncached.optimization_reports().functions()[definition]
            .as_ref()
            .unwrap()
            .regions[0];
        assert_eq!(
            cached_region.selected_candidate_index,
            uncached_region.selected_candidate_index
        );
        assert_eq!(
            cached_region.selected_candidate_fingerprint,
            uncached_region.selected_candidate_fingerprint
        );
        assert_eq!(
            cached_region
                .candidates
                .iter()
                .map(|candidate| candidate.physical_cost)
                .collect::<Vec<_>>(),
            uncached_region
                .candidates
                .iter()
                .map(|candidate| candidate.physical_cost)
                .collect::<Vec<_>>(),
        );
        assert!(
            cached_region
                .candidates
                .iter()
                .any(|candidate| candidate.representation_cache_hits.unwrap_or_default() > 0)
        );
        assert!(
            uncached_region
                .candidates
                .iter()
                .all(|candidate| candidate.representation_cache_hits == Some(0))
        );
        let cached_misses = cached_region
            .candidates
            .iter()
            .map(|candidate| candidate.representation_cache_misses.unwrap_or_default())
            .sum::<u64>();
        let uncached_misses = uncached_region
            .candidates
            .iter()
            .map(|candidate| candidate.representation_cache_misses.unwrap_or_default())
            .sum::<u64>();
        assert!(cached_misses < uncached_misses);
    }

    #[test]
    fn failed_candidate_materialization_cannot_mutate_live_module() {
        use crate::egraph::typed_pilot::{PilotExpr, PilotOp};
        let (module, _, root) = reducible_module();
        let source = convert_region(&module, root).unwrap();
        let unsupported = PilotExpr::node(
            PilotOp::PrimitiveApplication {
                primitive: PrimitiveId::I64AddWrapping,
                model: None,
            },
            source.root.data,
            vec![source.root.clone()],
        );
        let anchor = ProvenanceSet::from_region(&module, root, &source);
        let live_nodes = module.graph.node_count();
        let live_root = module.definitions[DefId::new(0)].root;
        let mut temporary = module.clone();
        assert!(materialize_candidate(&mut temporary, &unsupported, root, &anchor).is_err());
        assert_eq!(module.graph.node_count(), live_nodes);
        assert_eq!(module.definitions[DefId::new(0)].root, live_root);
    }

    #[test]
    fn invalid_downstream_fixture_is_rejected_before_optimizer() {
        let (module, definition, root) = reducible_module();
        let expected_nodes = module.graph.node_count();
        let monomorphized =
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module.clone(),
                StructureGraph::new(),
            );
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let result = crate::compiler::semantic_signature::validate_existing(erased);
        assert!(matches!(
            result,
            Err(crate::compiler::semantic_signature::ExistingSemanticSignatureError::MissingStructure(_))
        ));
        assert_eq!(module.definitions[definition].root, root);
        assert_eq!(module.graph.node_count(), expected_nodes);
    }

    #[test]
    fn physical_pareto_selection_uses_complete_cost_vector() {
        let left = PhysicalPlanCost {
            heap_allocations: 1,
            backend_instructions: 2,
            stable_tiebreak: 1,
            ..PhysicalPlanCost::default()
        };
        let right = PhysicalPlanCost {
            heap_allocations: 0,
            backend_instructions: 3,
            stable_tiebreak: 2,
            ..PhysicalPlanCost::default()
        };
        assert!(!physically_dominates(left, right));
        assert!(!physically_dominates(right, left));
        assert_eq!(
            compare_physical(left, right, PhysicalOptimizationProfile::Balanced),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            compare_physical(left, right, PhysicalOptimizationProfile::SmallCode),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn original_wins_when_only_stable_tiebreak_differs() {
        let original = PhysicalPlanCost {
            stable_tiebreak: u64::MAX,
            ..PhysicalPlanCost::default()
        };
        let alternative = PhysicalPlanCost {
            stable_tiebreak: 0,
            ..PhysicalPlanCost::default()
        };
        assert_eq!(
            compare_physical_quality(alternative, original, PhysicalOptimizationProfile::Balanced,),
            std::cmp::Ordering::Equal
        );
    }
}
