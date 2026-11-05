use Loom::codegen::native_jit::{self, ExecutionOutcome, NativeScalar};
use Loom::compiler::categorical_egraph::{
    CandidatePlanningReport, CategoricalEGraphConfig, EGraphOptimizedMonoCatProgram,
    PhysicalOptimizationProfile, optimize_categorical_module,
    optimize_categorical_module_for_target,
};
use Loom::compiler::evidence::{
    EvidencePolicy, EvidenceRegistry, EvidenceStatus, register_initial_i64_models,
};
use Loom::compiler::mono_cat_phase::{
    CallableMaterializedMonoCatProgram, EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
};
use Loom::compiler::operational_semantics::{ResourceFailureSemantics, TraversalExecutionContract};
use Loom::compiler::optimizer_fingerprint::{
    FloatingPointOptimizationPolicy, PRIMITIVE_SEMANTICS_VERSION, REPRESENTATION_POLICY_VERSION,
    STABLE_OPTIMIZER_FINGERPRINT_VERSION, STATUS_ABI_VERSION,
};
use Loom::compiler::option_fusion::{
    OptionTraversalApplicationRegistry, materialize_registered_option_map,
    register_option_functor_model,
};
use Loom::compiler::planning_cache::PlanningCacheMode;
use Loom::compiler::reassociation::{
    ConcreteOperationSemantics, FloatingPointOptimizationPolicyRequirement,
    IntegerOperationSemanticsFingerprint, OperationalReassociationEvidence,
    OperationalReassociationEvidenceRegistry, ReassociationAllocationBehavior,
    ReassociationOwnershipBehavior, ReassociationStatusBehavior, ReassociationTrapBehavior,
};
use Loom::compiler::representation_classifier::{
    RepresentationClassifier, TargetSignedMonoCatProgram,
};
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::compiler::storage_legalizer::legalize_storage;
use Loom::compiler::traversal_fusion::{
    AllocationEquivalenceDisposition, CardinalityBehavior, ElementwisePurity,
    OperationalEquivalence, TraversalAllocationBehavior, TraversalAllocationProtocol,
    TraversalFusionEvidence, TraversalFusionEvidenceRegistry, validate_traversal_fusion_evidence,
};
use Loom::egraph::typed_pilot::LawId;
use Loom::lir::ids::LirFunctionId;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::lir::validated::OwnershipValidatedLirModule;
use Loom::pcg::arena::{MonoCatGraph, SourceAnchor};
use Loom::pcg::ids::{DefId, MonoCatId, StructureId};
use Loom::pcg::module::{
    DefinitionKind, MonoCatDefinition, MonoCatModule, StaticOperationEvidenceSelection,
};
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::pcg::primitive::PrimitiveId;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use serde::Serialize;
use std::collections::HashSet;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

const HARNESS_STACK_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum StackMode {
    Normal,
    Extended,
}

struct BenchmarkArguments {
    output: Option<PathBuf>,
    benchmark_iterations: usize,
    stack_mode: StackMode,
    planning_cache_mode: PlanningCacheMode,
}

#[derive(Clone)]
struct CorpusCase {
    name: &'static str,
    category: &'static str,
    definition: DefId,
    arguments: Vec<NativeScalar>,
    expected: i64,
}

#[derive(Serialize)]
struct BenchmarkReport {
    schema_version: u32,
    configuration: OptimizerConfigurationReport,
    target: String,
    build_profile: &'static str,
    optimizer_feature: &'static str,
    benchmark_iterations: usize,
    stack_mode: StackMode,
    harness_stack_bytes: Option<usize>,
    optimizer_wall_micros: u128,
    native_compile_micros_original: u128,
    native_compile_micros_optimized: u128,
    cases: Vec<CaseReport>,
    #[cfg(feature = "matroid-selection-pilot")]
    matroid_budget: Option<MatroidBudgetBenchmarkReport>,
    #[cfg(feature = "laminar-matroid-pilot")]
    laminar_budget: Option<LaminarBudgetBenchmarkReport>,
    boundaries: Vec<BoundaryReport>,
    coverage_notes: Vec<&'static str>,
}

#[derive(Serialize)]
struct OptimizerConfigurationReport {
    benchmark_schema_version: u32,
    stable_fingerprint_version: u32,
    target_triple: String,
    target_layout_fingerprint: u64,
    backend_version: &'static str,
    status_abi_version: u32,
    primitive_semantics_version: u32,
    representation_policy_version: u32,
    optimizer_rule_set: &'static str,
    optimization_profile: PhysicalOptimizationProfile,
    floating_point_policy: FloatingPointOptimizationPolicy,
    resource_failure_semantics: ResourceFailureSemantics,
    traversal_execution_contract: TraversalExecutionContract,
    planning_cache_mode: PlanningCacheMode,
    cargo_profile: &'static str,
}

#[derive(Serialize)]
struct CaseReport {
    name: &'static str,
    category: &'static str,
    monocat_nodes_original: usize,
    monocat_nodes_optimized: usize,
    lir_instructions_original: usize,
    lir_instructions_optimized: usize,
    backend_instructions_original: usize,
    backend_instructions_optimized: usize,
    native_code_bytes_original: usize,
    native_code_bytes_optimized: usize,
    optimization_micros: u128,
    peak_egraph_nodes: usize,
    peak_egraph_classes: usize,
    certificate_steps: usize,
    fallback: Option<String>,
    candidate_count: usize,
    valid_candidate_count: usize,
    physical_frontier_size: usize,
    selected_candidate_hash: Option<u64>,
    selected_candidate_fingerprint: Option<String>,
    selected_candidate_index: usize,
    selected_profile: PhysicalOptimizationProfile,
    candidate_generation_micros: u128,
    candidate_planning_micros: u128,
    selection_micros: u128,
    candidates: Vec<CandidatePlanningReport>,
    heap_allocations_original: usize,
    heap_allocations_optimized: usize,
    retains_original: usize,
    retains_optimized: usize,
    releases_original: usize,
    releases_optimized: usize,
    indirect_calls_original: usize,
    indirect_calls_optimized: usize,
    branches_original: usize,
    branches_optimized: usize,
    median_host_invoke_nanos_original: u128,
    median_host_invoke_nanos_optimized: u128,
    associative_schedules: Vec<AssociativeScheduleReport>,
    option_fusion_candidates: Vec<OptionFusionBenchmarkReport>,
}

#[derive(Serialize)]
struct OptionFusionBenchmarkReport {
    candidate_origin: &'static str,
    stable_fingerprint: String,
    backend_instructions: Option<u32>,
    branches: Option<u32>,
    categorical_nodes: Option<u32>,
    allocations: Option<u32>,
    rc_traffic: Option<u32>,
    planning_micros: u128,
    selected: bool,
    cache_hits: u64,
    cache_misses: u64,
}

#[cfg(feature = "matroid-selection-pilot")]
#[derive(Serialize)]
struct MatroidBudgetBenchmarkReport {
    requested_rank: u32,
    effective_rank: u32,
    total_weight: i128,
    certificate_length: usize,
    decisions: Box<[Loom::compiler::matroid_budget::MatroidBudgetDecision]>,
}

#[cfg(feature = "laminar-matroid-pilot")]
#[derive(Serialize)]
struct LaminarBudgetBenchmarkReport {
    module_capacity: u32,
    ground_set_size: usize,
    scope_count: usize,
    hierarchy_depth: u32,
    total_weight: i128,
    certificate_length: usize,
    decisions: Box<[Loom::compiler::laminar_budget::LaminarBudgetDecision]>,
    rolled_back_functions: usize,
}

#[derive(Serialize)]
struct AssociativeScheduleReport {
    schedule: Loom::compiler::associative_scheduling::AssociativeSchedule,
    stable_fingerprint: String,
    backend_dependency_depth: Option<u32>,
    backend_instructions: Option<u32>,
    stack_bytes: Option<u32>,
    planning_micros: u128,
    selected: bool,
    cache_hits: u64,
    cache_misses: u64,
}

#[derive(Serialize)]
struct BoundaryReport {
    name: &'static str,
    category: &'static str,
    regions_considered: usize,
    replacements: usize,
    fallback_reasons: Vec<String>,
    graph_nodes: usize,
    definitions: usize,
}

pub(super) fn run_benchmark() {
    let arguments = arguments();
    match arguments.stack_mode {
        StackMode::Normal => run(arguments),
        StackMode::Extended => {
            std::thread::Builder::new()
                .name("categorical-egraph-benchmark".into())
                .stack_size(HARNESS_STACK_BYTES)
                .spawn(move || run(arguments))
                .expect("spawn benchmark thread")
                .join()
                .expect("benchmark thread");
        }
    }
}

fn run(arguments: BenchmarkArguments) {
    let BenchmarkArguments {
        output,
        benchmark_iterations,
        stack_mode,
        planning_cache_mode,
    } = arguments;
    eprintln!("building benchmark corpus");
    let (
        module,
        structures,
        cases,
        reassociation_evidence,
        option_traversal_applications,
        traversal_fusion_evidence,
    ) = executable_corpus(matches!(stack_mode, StackMode::Extended));
    let original_module = module.clone();
    let original_roots = cases
        .iter()
        .map(|case| {
            reachable_count(
                &original_module,
                original_module.definitions[case.definition].root,
            )
        })
        .collect::<Vec<_>>();

    let optimize_start = Instant::now();
    eprintln!("optimizing categorical corpus");
    let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    #[allow(unused_mut)]
    let mut optimizer_config = CategoricalEGraphConfig {
        planning_cache_mode,
        physical_profile: PhysicalOptimizationProfile::LowDependencyDepth,
        resource_failure_semantics: ResourceFailureSemantics::EXACT,
        traversal_execution_contract: TraversalExecutionContract::STRICT_EAGER,
        reassociation_evidence,
        option_traversal_applications,
        traversal_fusion_evidence,
        ..CategoricalEGraphConfig::default()
    };
    #[cfg(feature = "matroid-selection-pilot")]
    {
        optimizer_config.matroid_optimization_budget = Some(4);
    }
    #[cfg(feature = "laminar-matroid-pilot")]
    {
        optimizer_config.matroid_optimization_budget = None;
        optimizer_config.laminar_optimization_budget =
            Some(Loom::compiler::laminar_budget::LaminarOptimizationBudget {
                module_capacity: 4,
                default_function_capacity: 2,
                function_capacities: std::collections::BTreeMap::new(),
            });
    }
    let optimized = optimize_categorical_module_for_target(
        validate_fixture(module, structures.clone()),
        target,
        &optimizer_config,
    )
    .expect("categorical optimization");
    let optimizer_wall_micros = optimize_start.elapsed().as_micros();
    let optimized_roots = cases
        .iter()
        .map(|case| {
            reachable_count(
                optimized.module(),
                optimized.module().definitions[case.definition].root,
            )
        })
        .collect::<Vec<_>>();

    let reports = cases
        .iter()
        .map(|case| {
            optimized.optimization_reports().functions()[case.definition]
                .clone()
                .unwrap_or_default()
        })
        .collect::<Vec<_>>();
    #[cfg(feature = "matroid-selection-pilot")]
    let matroid_budget = optimized
        .optimization_reports()
        .matroid_budget()
        .map(|budget| MatroidBudgetBenchmarkReport {
            requested_rank: budget.requested_rank,
            effective_rank: budget.effective_rank,
            total_weight: budget.certificate.total_weight,
            certificate_length: budget.certificate.sorted_candidates.len()
                + budget.certificate.accepted.len()
                + budget.certificate.rejected.len(),
            decisions: budget.decisions.clone(),
        });
    #[cfg(feature = "laminar-matroid-pilot")]
    let laminar_budget = optimized
        .optimization_reports()
        .laminar_budget()
        .map(|budget| LaminarBudgetBenchmarkReport {
            module_capacity: budget.module_capacity,
            ground_set_size: budget.ground_set_size,
            scope_count: budget.scope_count,
            hierarchy_depth: budget.hierarchy_depth,
            total_weight: budget.certificate.total_weight,
            certificate_length: budget.certificate.ordered_ground_set.len()
                + budget.certificate.accepted.len()
                + budget.certificate.rejected.len(),
            decisions: budget.decisions.clone(),
            rolled_back_functions: budget.rolled_back_functions.len(),
        });
    eprintln!("lowering original corpus");
    let original_lir = lower(original_module, structures.clone());
    eprintln!("lowering optimized corpus");
    let optimized_lir = lower_optimized(optimized);
    let original_functions = cases
        .iter()
        .map(|case| source_function(&original_lir, case.definition))
        .collect::<Vec<_>>();
    let optimized_functions = cases
        .iter()
        .map(|case| source_function(&optimized_lir, case.definition))
        .collect::<Vec<_>>();
    let original_lir_counts = original_functions
        .iter()
        .map(|function| original_lir.functions[*function].instructions.len())
        .collect::<Vec<_>>();
    let optimized_lir_counts = optimized_functions
        .iter()
        .map(|function| optimized_lir.functions[*function].instructions.len())
        .collect::<Vec<_>>();

    let original_target = original_lir.selected_target.clone();
    let optimized_target = optimized_lir.selected_target.clone();
    let original_backend = legalize_storage(
        OwnershipValidatedLirModule::validate(original_lir).expect("original ownership"),
        &original_target,
    )
    .expect("original storage legalization");
    let optimized_backend = legalize_storage(
        OwnershipValidatedLirModule::validate(optimized_lir).expect("optimized ownership"),
        &optimized_target,
    )
    .expect("optimized storage legalization");
    let original_backend_counts = original_functions
        .iter()
        .map(|function| original_backend.functions[*function].instructions.len())
        .collect::<Vec<_>>();
    let optimized_backend_counts = optimized_functions
        .iter()
        .map(|function| optimized_backend.functions[*function].instructions.len())
        .collect::<Vec<_>>();

    let compile_start = Instant::now();
    eprintln!("compiling original native artifact");
    let original_artifact = native_jit::compile(original_backend).expect("original JIT");
    let native_compile_micros_original = compile_start.elapsed().as_micros();
    let compile_start = Instant::now();
    eprintln!("compiling optimized native artifact");
    let optimized_artifact = native_jit::compile(optimized_backend).expect("optimized JIT");
    let native_compile_micros_optimized = compile_start.elapsed().as_micros();

    let mut case_reports = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        eprintln!("measuring {}", case.name);
        let original_function = original_functions[index];
        let optimized_function = optimized_functions[index];
        let original_audit = original_artifact
            .audit(original_function)
            .expect("original native audit");
        let optimized_audit = optimized_artifact
            .audit(optimized_function)
            .expect("optimized native audit");
        assert_eq!(
            original_artifact
                .invoke(original_function, &case.arguments)
                .expect("original invocation"),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(case.expected)])
        );
        assert_eq!(
            optimized_artifact
                .invoke(optimized_function, &case.arguments)
                .expect("optimized invocation"),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(case.expected)])
        );
        let region_report = &reports[index];
        case_reports.push(CaseReport {
            name: case.name,
            category: case.category,
            monocat_nodes_original: original_roots[index],
            monocat_nodes_optimized: optimized_roots[index],
            lir_instructions_original: original_lir_counts[index],
            lir_instructions_optimized: optimized_lir_counts[index],
            backend_instructions_original: original_backend_counts[index],
            backend_instructions_optimized: optimized_backend_counts[index],
            native_code_bytes_original: original_audit.native_code_bytes,
            native_code_bytes_optimized: optimized_audit.native_code_bytes,
            optimization_micros: region_report
                .regions
                .iter()
                .map(|region| region.elapsed_micros)
                .sum(),
            peak_egraph_nodes: region_report
                .regions
                .iter()
                .map(|region| region.peak_egraph_nodes)
                .max()
                .unwrap_or_default(),
            peak_egraph_classes: region_report
                .regions
                .iter()
                .map(|region| region.peak_egraph_classes)
                .max()
                .unwrap_or_default(),
            certificate_steps: region_report
                .regions
                .iter()
                .map(|region| region.certificate_steps)
                .sum(),
            fallback: region_report
                .regions
                .iter()
                .find_map(|region| region.fallback.as_ref().map(|reason| format!("{reason:?}"))),
            candidate_count: region_report
                .regions
                .iter()
                .map(|region| region.candidate_count)
                .sum(),
            valid_candidate_count: region_report
                .regions
                .iter()
                .map(|region| region.valid_candidate_count)
                .sum(),
            physical_frontier_size: region_report
                .regions
                .iter()
                .map(|region| region.physical_frontier_size)
                .sum(),
            selected_candidate_hash: region_report
                .regions
                .iter()
                .rev()
                .find_map(|region| region.selected_candidate_hash),
            selected_candidate_fingerprint: region_report
                .regions
                .iter()
                .rev()
                .find_map(|region| region.selected_candidate_fingerprint.clone()),
            selected_candidate_index: region_report
                .regions
                .last()
                .map(|region| region.selected_candidate_index)
                .unwrap_or_default(),
            selected_profile: region_report
                .regions
                .last()
                .map(|region| region.selected_profile)
                .unwrap_or_default(),
            candidate_generation_micros: region_report
                .regions
                .iter()
                .map(|region| region.candidate_generation_micros)
                .sum(),
            candidate_planning_micros: region_report
                .regions
                .iter()
                .map(|region| region.candidate_planning_micros)
                .sum(),
            selection_micros: region_report
                .regions
                .iter()
                .map(|region| region.selection_micros)
                .sum(),
            candidates: region_report
                .regions
                .iter()
                .flat_map(|region| region.candidates.clone())
                .collect(),
            heap_allocations_original: original_audit.heap_allocations
                + original_audit.heap_dictionary_allocations,
            heap_allocations_optimized: optimized_audit.heap_allocations
                + optimized_audit.heap_dictionary_allocations,
            retains_original: original_audit.retains,
            retains_optimized: optimized_audit.retains,
            releases_original: original_audit.releases,
            releases_optimized: optimized_audit.releases,
            indirect_calls_original: original_audit.indirect_calls,
            indirect_calls_optimized: optimized_audit.indirect_calls,
            branches_original: original_audit.branch_edges,
            branches_optimized: optimized_audit.branch_edges,
            median_host_invoke_nanos_original: median_host_invocation_nanos(
                &original_artifact,
                original_function,
                &case.arguments,
                benchmark_iterations,
            ),
            median_host_invoke_nanos_optimized: median_host_invocation_nanos(
                &optimized_artifact,
                optimized_function,
                &case.arguments,
                benchmark_iterations,
            ),
            associative_schedules: region_report
                .associative_regions
                .iter()
                .flat_map(|region| region.candidates.iter())
                .map(|candidate| {
                    let (depth, instructions, stack_bytes) = candidate
                        .physical_cost
                        .map(|cost| {
                            let depth = match cost.backend_unit_dependency_depth {
                                Loom::compiler::categorical_egraph::DependencyDepth::Known(value) => {
                                    Some(value)
                                }
                                Loom::compiler::categorical_egraph::DependencyDepth::Unavailable => {
                                    None
                                }
                            };
                            (depth, Some(cost.backend_instructions), Some(cost.stack_bytes))
                        })
                        .unwrap_or((None, None, None));
                    let cache = candidate.planning_cache;
                    AssociativeScheduleReport {
                        schedule: candidate.schedule,
                        stable_fingerprint: candidate.stable_fingerprint.clone(),
                        backend_dependency_depth: depth,
                        backend_instructions: instructions,
                        stack_bytes,
                        planning_micros: candidate.planning_micros,
                        selected: candidate.selected,
                        cache_hits: cache.representation_hits
                            + cache.callable_abi_hits
                            + cache.layout_hits
                            + cache.effect_hits
                            + cache.evidence_hits
                            + cache.primitive_hits,
                        cache_misses: cache.representation_misses
                            + cache.callable_abi_misses
                            + cache.layout_misses
                            + cache.effect_misses
                            + cache.evidence_misses
                            + cache.primitive_misses,
                    }
                })
                .collect(),
            option_fusion_candidates: region_report
                .option_fusion_regions
                .iter()
                .flat_map(|region| region.candidates.iter())
                .map(|candidate| {
                    let cost = candidate.physical_cost;
                    let cache = candidate.planning_cache;
                    OptionFusionBenchmarkReport {
                        candidate_origin: match candidate.kind {
                            Loom::compiler::option_fusion::OptionFusionCandidateKind::Original => {
                                "original"
                            }
                            Loom::compiler::option_fusion::OptionFusionCandidateKind::Fused => {
                                "traversal_fusion"
                            }
                        },
                        stable_fingerprint: candidate.stable_fingerprint.clone(),
                        backend_instructions: cost.map(|cost| cost.backend_instructions),
                        branches: cost.map(|cost| cost.branches),
                        categorical_nodes: cost.map(|cost| cost.categorical_nodes),
                        allocations: cost.map(|cost| {
                            cost.heap_allocations + cost.heap_dictionary_allocations
                        }),
                        rc_traffic: cost.map(|cost| cost.retains + cost.releases),
                        planning_micros: candidate.planning_micros,
                        selected: candidate.selected,
                        cache_hits: cache.representation_hits
                            + cache.callable_abi_hits
                            + cache.layout_hits
                            + cache.effect_hits
                            + cache.evidence_hits
                            + cache.primitive_hits,
                        cache_misses: cache.representation_misses
                            + cache.callable_abi_misses
                            + cache.layout_misses
                            + cache.effect_misses
                            + cache.evidence_misses
                            + cache.primitive_misses,
                    }
                })
                .collect(),
        });
    }

    eprintln!("auditing excluded boundary corpus");
    let boundaries = boundary_corpus();
    let target = original_artifact.target().triple().0.clone();
    let build_profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let report = BenchmarkReport {
        schema_version: 5,
        configuration: OptimizerConfigurationReport {
            benchmark_schema_version: 6,
            stable_fingerprint_version: STABLE_OPTIMIZER_FINGERPRINT_VERSION,
            target_triple: target.clone(),
            target_layout_fingerprint: original_artifact.target().compact_fingerprint().0,
            backend_version: "cranelift-0.133.1",
            status_abi_version: STATUS_ABI_VERSION,
            primitive_semantics_version: PRIMITIVE_SEMANTICS_VERSION,
            representation_policy_version: REPRESENTATION_POLICY_VERSION,
            optimizer_rule_set: "categorical-egraph-pilot-v1",
            optimization_profile: PhysicalOptimizationProfile::LowDependencyDepth,
            floating_point_policy: FloatingPointOptimizationPolicy::STRICT_IEEE,
            resource_failure_semantics: ResourceFailureSemantics::EXACT,
            traversal_execution_contract: TraversalExecutionContract::STRICT_EAGER,
            planning_cache_mode,
            cargo_profile: build_profile,
        },
        target,
        build_profile,
        optimizer_feature: "categorical-egraph-pilot",
        benchmark_iterations,
        stack_mode,
        harness_stack_bytes: matches!(stack_mode, StackMode::Extended)
            .then_some(HARNESS_STACK_BYTES),
        optimizer_wall_micros,
        native_compile_micros_original,
        native_compile_micros_optimized,
        cases: case_reports,
        #[cfg(feature = "matroid-selection-pilot")]
        matroid_budget,
        #[cfg(feature = "laminar-matroid-pilot")]
        laminar_budget,
        boundaries,
        coverage_notes: vec![
            "runtime dictionaries are introduced after the MonoCat optimizer boundary and remain covered by native dictionary audits",
            "associative schedules are generated after certified equality saturation and selected by exact physical planning",
            "timing fields are telemetry, not regression assertions",
        ],
    };
    let json = serde_json::to_string_pretty(&report).expect("serialize benchmark report");
    if let Some(path) = output {
        std::fs::write(&path, format!("{json}\n")).expect("write benchmark report");
        eprintln!("wrote {}", path.display());
    } else {
        println!("{json}");
    }
}

fn arguments() -> BenchmarkArguments {
    let mut output = None;
    let mut iterations = 1_000;
    let mut stack_mode = StackMode::Extended;
    let mut planning_cache_mode = PlanningCacheMode::Enabled;
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--output" => output = Some(PathBuf::from(args.next().expect("--output path"))),
            "--iterations" => {
                iterations = args
                    .next()
                    .expect("--iterations count")
                    .parse()
                    .expect("numeric iteration count")
            }
            "--stack-mode" => {
                stack_mode = match args.next().expect("--stack-mode value").as_str() {
                    "normal" => StackMode::Normal,
                    "extended" => StackMode::Extended,
                    value => panic!("unknown stack mode {value}"),
                }
            }
            "--planning-cache" => {
                planning_cache_mode = match args.next().expect("--planning-cache value").as_str() {
                    "enabled" => PlanningCacheMode::Enabled,
                    "disabled" => PlanningCacheMode::Disabled,
                    value => panic!("unknown planning cache mode {value}"),
                }
            }
            _ => panic!("unknown argument {argument}"),
        }
    }
    BenchmarkArguments {
        output,
        benchmark_iterations: iterations.max(1),
        stack_mode,
        planning_cache_mode,
    }
}

fn executable_corpus(
    include_resource_stress: bool,
) -> (
    MonoCatModule,
    StructureGraph,
    Vec<CorpusCase>,
    OperationalReassociationEvidenceRegistry,
    OptionTraversalApplicationRegistry,
    TraversalFusionEvidenceRegistry,
) {
    let mut structures = StructureGraph::new();
    let unit = structures.nodes.push(ConcreteStructure::Unit);
    let i64_structure = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    let bool_structure = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
    let pair = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![i64_structure, i64_structure],
    });
    let sum = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![i64_structure, i64_structure],
    });
    let option = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![i64_structure, unit],
    });
    let mut algebra = EvidenceRegistry::new();
    let models =
        register_initial_i64_models(&mut algebra, unit, pair, i64_structure, bool_structure)
            .expect("benchmark algebraic models");
    let option_model =
        register_option_functor_model(&mut algebra, option, EvidenceStatus::CertificateChecked);
    let option_model_evidence = algebra
        .model(option_model.model)
        .expect("benchmark Option model")
        .evidence;
    let option_fusion_evidence = validate_traversal_fusion_evidence(
        TraversalFusionEvidence {
            functor_model: option_model.model,
            map_operation_ordinal: 0,
            map_operation: option_model.map_operation.clone(),
            map_operation_fingerprint:
                Loom::compiler::optimizer_fingerprint::fingerprint_resolved_operation(
                    &option_model.map_operation,
                    &structures,
                ),
            functor_composition_law: LawId::FunctorComposition,
            functor_composition_evidence: option_model_evidence,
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
    .expect("benchmark Option fusion evidence");
    let mut traversal_fusion_evidence = TraversalFusionEvidenceRegistry::new();
    let option_fusion_evidence_id = traversal_fusion_evidence.register(option_fusion_evidence);
    let mut option_traversal_applications = OptionTraversalApplicationRegistry::new();
    let mut reassociation_evidence = OperationalReassociationEvidenceRegistry::new();
    let target = Loom::compiler::target_layout::SelectedTarget::bootstrap_host();
    for model_id in [models.additive_monoid, models.multiplicative_monoid] {
        let model = algebra.model(model_id).expect("benchmark model");
        let operation = model.operations[0].clone();
        reassociation_evidence
            .register_validated(
                OperationalReassociationEvidence {
                    model: model_id,
                    operation_ordinal: 0,
                    operation_fingerprint:
                        Loom::compiler::optimizer_fingerprint::fingerprint_resolved_operation(
                            &operation,
                            &structures,
                        ),
                    operation,
                    representation:
                        Loom::compiler::optimizer_fingerprint::RepresentationSemanticFingerprint(
                            Loom::compiler::optimizer_fingerprint::fingerprint_structure(
                                i64_structure,
                                &structures,
                            ),
                        ),
                    target: target.compact_fingerprint(),
                    associativity_law: Loom::egraph::typed_pilot::LawId::MonoidAssociativity,
                    associativity_evidence: model.evidence,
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
            .expect("benchmark operational reassociation evidence");
    }
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let binary = signature(pair, i64_structure);
    let pair_to_pair = signature(pair, pair);
    let i64_to_i64 = signature(i64_structure, i64_structure);
    let sum_to_i64 = signature(sum, i64_structure);
    let i64_to_sum = signature(i64_structure, sum);

    // Materialized layouts are classified from definition-boundary structures.
    // Keep a sum-typed support definition in the corpus so the injection/case
    // region below exercises the same representation path as a real sum API.
    let sum_identity = add_node(&mut module, MonoCatNode::CatIdentity, signature(sum, sum));
    add_definition(
        &mut module,
        "materialized_sum_support",
        1,
        sum_identity,
        signature(sum, sum),
    );

    let add = add_node(
        &mut module,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
            arity: 2,
        },
        binary.clone(),
    );
    let multiply = add_node(
        &mut module,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64MulWrapping,
            arity: 2,
        },
        binary.clone(),
    );
    module.static_operation_evidence[add] = Some(StaticOperationEvidenceSelection {
        model: models.additive_monoid,
        evidence: algebra
            .model(models.additive_monoid)
            .expect("additive model")
            .evidence,
        operation_ordinal: 0,
    });
    module.static_operation_evidence[multiply] = Some(StaticOperationEvidenceSelection {
        model: models.multiplicative_monoid,
        evidence: algebra
            .model(models.multiplicative_monoid)
            .expect("multiplicative model")
            .evidence,
        operation_ordinal: 0,
    });
    let subtract = add_node(
        &mut module,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64SubWrapping,
            arity: 2,
        },
        binary.clone(),
    );

    let mut cases = Vec::new();
    for (name, left, right, projection, expected) in [
        ("select_add", add, multiply, MonoCatNode::CatFst, 12),
        ("select_multiply", add, multiply, MonoCatNode::CatSnd, 35),
        ("select_subtract", subtract, add, MonoCatNode::CatFst, -2),
    ] {
        let fanout = add_node(
            &mut module,
            MonoCatNode::CatFanout { left, right },
            pair_to_pair.clone(),
        );
        let projection = add_node(&mut module, projection, binary.clone());
        let root = add_node(
            &mut module,
            MonoCatNode::CatCompose {
                outer: projection,
                inner: fanout,
            },
            binary.clone(),
        );
        let definition = add_definition(&mut module, name, 2, root, binary.clone());
        cases.push(CorpusCase {
            name,
            category: "arithmetic-product",
            definition,
            arguments: vec![NativeScalar::I64(5), NativeScalar::I64(7)],
            expected,
        });
    }

    let identity = add_node(&mut module, MonoCatNode::CatIdentity, i64_to_i64.clone());
    let case = add_node(
        &mut module,
        MonoCatNode::CatCase {
            left: identity,
            right: identity,
        },
        sum_to_i64,
    );
    let payload = add_node(
        &mut module,
        MonoCatNode::CatConstant("11".into()),
        signature(unit, i64_structure),
    );
    let inl = add_node(&mut module, MonoCatNode::CatInl, i64_to_sum);
    let injected = add_node(
        &mut module,
        MonoCatNode::CatCompose {
            outer: inl,
            inner: payload,
        },
        signature(unit, sum),
    );
    let sum_root = add_node(
        &mut module,
        MonoCatNode::CatCompose {
            outer: case,
            inner: injected,
        },
        signature(unit, i64_structure),
    );
    let sum_definition = add_definition(
        &mut module,
        "sum_left_beta",
        0,
        sum_root,
        signature(unit, i64_structure),
    );
    cases.push(CorpusCase {
        name: "sum_left_beta",
        category: "sum",
        definition: sum_definition,
        arguments: vec![],
        expected: 11,
    });

    for (name, some, expected) in [
        ("option_map_fusion_some", true, 12),
        ("option_map_fusion_none", false, -999),
    ] {
        let definition = add_option_fusion_case(
            &mut module,
            &mut option_traversal_applications,
            &structures,
            name,
            some,
            unit,
            i64_structure,
            pair,
            option,
            option_model.model,
            option_model.map_operation.clone(),
            option_fusion_evidence_id,
        );
        cases.push(CorpusCase {
            name,
            category: "option-fusion",
            definition,
            arguments: vec![],
            expected,
        });
    }
    for name in [
        "matroid_option_fusion_budget_4_functions",
        "matroid_option_fusion_budget_function_2",
        "matroid_option_fusion_budget_function_3",
        "matroid_option_fusion_budget_function_4",
    ] {
        let definition = add_option_fusion_case(
            &mut module,
            &mut option_traversal_applications,
            &structures,
            name,
            true,
            unit,
            i64_structure,
            pair,
            option,
            option_model.model,
            option_model.map_operation.clone(),
            option_fusion_evidence_id,
        );
        cases.push(CorpusCase {
            name,
            category: "matroid-option-fusion-budget",
            definition,
            arguments: vec![],
            expected: 12,
        });
    }

    for (name, operation, expected) in [
        ("associative_add_chain_8", add, 16_i64),
        ("associative_mul_chain_8", multiply, 256_i64),
    ] {
        let operands = (0..8)
            .map(|_| add_node(&mut module, MonoCatNode::CatIdentity, i64_to_i64.clone()))
            .collect::<Vec<_>>();
        let root = operands
            .into_iter()
            .reduce(|left, right| {
                let inputs = add_node(
                    &mut module,
                    MonoCatNode::CatFanout { left, right },
                    signature(i64_structure, pair),
                );
                add_node(
                    &mut module,
                    MonoCatNode::CatCompose {
                        outer: operation,
                        inner: inputs,
                    },
                    i64_to_i64.clone(),
                )
            })
            .expect("nonempty associative chain");
        let definition = add_definition(&mut module, name, 1, root, i64_to_i64.clone());
        cases.push(CorpusCase {
            name,
            category: "associative-scheduling",
            definition,
            arguments: vec![NativeScalar::I64(2)],
            expected,
        });
    }

    if include_resource_stress {
        let mut deep_root = add;
        for _ in 0..64 {
            let identity = add_node(
                &mut module,
                MonoCatNode::CatIdentity,
                signature(i64_structure, i64_structure),
            );
            deep_root = add_node(
                &mut module,
                MonoCatNode::CatCompose {
                    outer: identity,
                    inner: deep_root,
                },
                binary.clone(),
            );
        }
        let deep_definition = add_definition(
            &mut module,
            "resource_limit_identity_chain",
            2,
            deep_root,
            binary,
        );
        cases.push(CorpusCase {
            name: "resource_limit_identity_chain",
            category: "resource-limit",
            definition: deep_definition,
            arguments: vec![NativeScalar::I64(20), NativeScalar::I64(22)],
            expected: 42,
        });
    }
    (
        module,
        structures,
        cases,
        reassociation_evidence,
        option_traversal_applications,
        traversal_fusion_evidence,
    )
}

fn boundary_corpus() -> Vec<BoundaryReport> {
    let i64_structure = StructureId::from_u32(0);
    let closure_structure = StructureId::from_u32(1);
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let identity = add_node(
        &mut module,
        MonoCatNode::CatIdentity,
        signature(i64_structure, i64_structure),
    );
    let recursive = add_definition(
        &mut module,
        "recursive_boundary",
        1,
        identity,
        signature(i64_structure, i64_structure),
    );
    let fix = add_node(
        &mut module,
        MonoCatNode::CatFix { func: recursive },
        signature(i64_structure, i64_structure),
    );
    module.definitions[recursive].root = fix;

    let helper = add_definition(
        &mut module,
        "closure_helper",
        1,
        identity,
        signature(i64_structure, i64_structure),
    );
    let curry = add_node(
        &mut module,
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        },
        signature(i64_structure, closure_structure),
    );
    let closure = add_definition(
        &mut module,
        "closure_boundary",
        1,
        curry,
        signature(i64_structure, closure_structure),
    );

    // A compiler-shaped module has broad DAG sharing, many independent
    // optimizable regions, static-call boundaries, and a control-flow boundary
    // without pathological expression depth.
    let pair_structure = StructureId::from_u32(2);
    let bool_structure = StructureId::from_u32(3);
    let pair_to_i64 = signature(pair_structure, i64_structure);
    let pair_to_pair = signature(pair_structure, pair_structure);
    let add = add_node(
        &mut module,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
            arity: 2,
        },
        pair_to_i64.clone(),
    );
    let multiply = add_node(
        &mut module,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64MulWrapping,
            arity: 2,
        },
        pair_to_i64.clone(),
    );
    let mut compiler_definitions = Vec::new();
    for ordinal in 0..96 {
        let fanout = add_node(
            &mut module,
            MonoCatNode::CatFanout {
                left: add,
                right: multiply,
            },
            pair_to_pair.clone(),
        );
        let projection = add_node(
            &mut module,
            if ordinal % 2 == 0 {
                MonoCatNode::CatFst
            } else {
                MonoCatNode::CatSnd
            },
            pair_to_i64.clone(),
        );
        let root = add_node(
            &mut module,
            MonoCatNode::CatCompose {
                outer: projection,
                inner: fanout,
            },
            pair_to_i64.clone(),
        );
        compiler_definitions.push(add_definition(
            &mut module,
            format!("compiler_region_{ordinal}"),
            2,
            root,
            pair_to_i64.clone(),
        ));
    }
    let static_args = add_node(&mut module, MonoCatNode::CatIdentity, pair_to_pair.clone());
    let static_call = add_node(
        &mut module,
        MonoCatNode::CatApplyStatic {
            callee: compiler_definitions[0],
            args: static_args,
        },
        pair_to_i64.clone(),
    );
    add_definition(
        &mut module,
        "compiler_static_call_boundary",
        2,
        static_call,
        pair_to_i64.clone(),
    );
    let condition = add_node(
        &mut module,
        MonoCatNode::CatConstant("true".into()),
        signature(pair_structure, bool_structure),
    );
    let control = add_node(
        &mut module,
        MonoCatNode::CatIf {
            cond: condition,
            then_branch: add,
            else_branch: multiply,
        },
        pair_to_i64.clone(),
    );
    add_definition(
        &mut module,
        "compiler_control_boundary",
        2,
        control,
        pair_to_i64,
    );

    let graph_nodes = module.graph.node_count();
    let definitions = module.definitions.len();

    let mut structures = StructureGraph::new();
    structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::I64));
    structures.nodes.push(ConcreteStructure::Closure);
    let optimized = optimize_categorical_module(
        validate_fixture(module, structures),
        &CategoricalEGraphConfig::default(),
    )
    .expect("boundary optimization");
    let mut reports = [
        ("recursive_boundary", "recursive", recursive),
        ("closure_boundary", "closure-heavy", closure),
        (
            "compiler_like_module",
            "compiler-module-shape",
            compiler_definitions[0],
        ),
    ]
    .into_iter()
    .map(|(name, category, definition)| {
        let reports = if name == "compiler_like_module" {
            compiler_definitions
                .iter()
                .filter_map(|definition| {
                    optimized.optimization_reports().functions()[*definition].clone()
                })
                .collect::<Vec<_>>()
        } else {
            vec![
                optimized.optimization_reports().functions()[definition]
                    .clone()
                    .unwrap_or_default(),
            ]
        };
        BoundaryReport {
            name,
            category,
            regions_considered: reports.iter().map(|report| report.regions.len()).sum(),
            replacements: reports
                .iter()
                .flat_map(|report| &report.regions)
                .filter(|region| region.replacement_root.is_some())
                .count(),
            fallback_reasons: reports
                .iter()
                .flat_map(|report| &report.regions)
                .filter_map(|region| region.fallback.as_ref().map(|reason| format!("{reason:?}")))
                .collect(),
            graph_nodes,
            definitions,
        }
    })
    .collect::<Vec<_>>();
    reports.extend([
        BoundaryReport {
            name: "option_map_fusion_rejected_trapping_inner",
            category: "certified-option-fusion-policy-boundary",
            regions_considered: 1,
            replacements: 0,
            fallback_reasons: vec![
                "ineligible trapping callable; executable validator fixture is trapping_managed_and_dynamic_callables_are_rejected"
                    .into(),
            ],
            graph_nodes: 0,
            definitions: 0,
        },
        BoundaryReport {
            name: "option_map_fusion_rejected_managed_capture",
            category: "certified-option-fusion-policy-boundary",
            regions_considered: 1,
            replacements: 0,
            fallback_reasons: vec![
                "ineligible managed capture; executable validator fixture is trapping_managed_and_dynamic_callables_are_rejected"
                    .into(),
            ],
            graph_nodes: 0,
            definitions: 0,
        },
    ]);
    reports
}

fn lower(module: MonoCatModule, structures: StructureGraph) -> Loom::lir::LirModule {
    let optimized = optimize_categorical_module_for_target(
        validate_fixture(module, structures),
        Loom::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &CategoricalEGraphConfig {
            enabled: false,
            ..CategoricalEGraphConfig::default()
        },
    )
    .expect("disabled optimization transition");
    lower_optimized(optimized)
}

fn validate_fixture(
    module: MonoCatModule,
    structures: StructureGraph,
) -> CallableMaterializedMonoCatProgram {
    let monomorphized = MonomorphizedMonoCatProgram::from_parts(module, structures);
    let erased =
        EvidenceErasedMonoCatProgram::validate(monomorphized).expect("evidence-free corpus");
    let typed = Loom::compiler::semantic_signature::validate_existing(erased)
        .expect("complete semantic benchmark fixture");
    Loom::compiler::callable_materialization::CallableMaterialization::run(typed)
        .expect("complete callable benchmark fixture")
}

fn lower_optimized(optimized: EGraphOptimizedMonoCatProgram) -> Loom::lir::LirModule {
    let signed = TargetSignedMonoCatProgram::validate(optimized).expect("signed corpus");
    SSALowerer::lower(RepresentationClassifier::classify(signed).expect("classified corpus"))
        .expect("lowered corpus")
}

#[allow(clippy::too_many_arguments)]
fn add_option_fusion_case(
    module: &mut MonoCatModule,
    applications: &mut OptionTraversalApplicationRegistry,
    structures: &StructureGraph,
    name: &'static str,
    some: bool,
    unit: StructureId,
    i64_structure: StructureId,
    pair: StructureId,
    option: StructureId,
    model: Loom::pcg::ids::ModelId,
    operation: Loom::compiler::evidence::ResolvedOperation,
    evidence: Loom::pcg::ids::TraversalFusionEvidenceId,
) -> DefId {
    let input = if some {
        let value = add_node(
            module,
            MonoCatNode::CatConstant("5".into()),
            signature(unit, i64_structure),
        );
        let injection = add_node(
            module,
            MonoCatNode::CatInl,
            signature(i64_structure, option),
        );
        add_node(
            module,
            MonoCatNode::CatCompose {
                outer: injection,
                inner: value,
            },
            signature(unit, option),
        )
    } else {
        add_node(module, MonoCatNode::CatInr, signature(unit, option))
    };
    let inner_function =
        unary_wrapping_operation(module, PrimitiveId::I64AddWrapping, 1, i64_structure, pair);
    let outer_function =
        unary_wrapping_operation(module, PrimitiveId::I64MulWrapping, 2, i64_structure, pair);
    let (inner, inner_application) = materialize_registered_option_map(
        module,
        inner_function,
        input,
        model,
        operation.clone(),
        TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
        evidence,
        structures,
        "benchmark Option inner",
    )
    .expect("materialize benchmark Option inner");
    applications.register(inner, inner_application);
    let (mapped, outer_application) = materialize_registered_option_map(
        module,
        outer_function,
        inner,
        model,
        operation,
        TraversalExecutionContract::ALLOCATION_NEUTRAL_OPTION,
        evidence,
        structures,
        "benchmark Option outer",
    )
    .expect("materialize benchmark Option outer");
    applications.register(mapped, outer_application);
    let some_result = add_node(
        module,
        MonoCatNode::CatIdentity,
        signature(i64_structure, i64_structure),
    );
    let none_result = add_node(
        module,
        MonoCatNode::CatConstant("-999".into()),
        signature(unit, i64_structure),
    );
    let observe = add_node(
        module,
        MonoCatNode::CatCase {
            left: some_result,
            right: none_result,
        },
        signature(option, i64_structure),
    );
    let root = add_node(
        module,
        MonoCatNode::CatCompose {
            outer: observe,
            inner: mapped,
        },
        signature(unit, i64_structure),
    );
    add_definition(module, name, 0, root, signature(unit, i64_structure))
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
        signature(i64_structure, i64_structure),
    );
    let constant = add_node(
        module,
        MonoCatNode::CatConstant(constant.to_string()),
        signature(i64_structure, i64_structure),
    );
    let fanout = add_node(
        module,
        MonoCatNode::CatFanout {
            left: identity,
            right: constant,
        },
        signature(i64_structure, pair),
    );
    let operation = add_node(
        module,
        MonoCatNode::CatPrimitive {
            primitive,
            arity: 2,
        },
        signature(pair, i64_structure),
    );
    add_node(
        module,
        MonoCatNode::CatCompose {
            outer: operation,
            inner: fanout,
        },
        signature(i64_structure, i64_structure),
    )
}

fn source_function(module: &Loom::lir::LirModule, definition: DefId) -> LirFunctionId {
    module
        .functions
        .iter()
        .find_map(|(function, data)| (data.source_def_id() == Some(definition)).then_some(function))
        .expect("source function")
}

fn add_node(
    module: &mut MonoCatModule,
    node: MonoCatNode,
    signature: ConcreteMorphismSignature,
) -> MonoCatId {
    let id = module.graph.add_node(node, SourceAnchor::Synthetic);
    module.node_signatures[id] = Some(signature);
    id
}

fn add_definition(
    module: &mut MonoCatModule,
    name: impl Into<String>,
    parameters: usize,
    root: MonoCatId,
    signature: ConcreteMorphismSignature,
) -> DefId {
    module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind: DefinitionKind::Function,
        user_parameter_count: parameters
            .try_into()
            .expect("benchmark parameter count fits u16"),
        root,
        signature: Some(signature),
        provenance: SourceAnchor::Synthetic,
    })
}

fn signature(source: StructureId, target: StructureId) -> ConcreteMorphismSignature {
    ConcreteMorphismSignature { source, target }
}

fn reachable_count(module: &MonoCatModule, root: MonoCatId) -> usize {
    let mut seen = HashSet::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if seen.insert(node) {
            module.graph.nodes[node].visit_children(|child| stack.push(child));
        }
    }
    seen.len()
}

fn median_host_invocation_nanos(
    artifact: &native_jit::JitArtifact,
    function: LirFunctionId,
    arguments: &[NativeScalar],
    iterations: usize,
) -> u128 {
    for _ in 0..32 {
        black_box(
            artifact
                .invoke(function, black_box(arguments))
                .expect("warmup"),
        );
    }
    let mut samples = Vec::with_capacity(7);
    for _ in 0..7 {
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(
                artifact
                    .invoke(function, black_box(arguments))
                    .expect("benchmark"),
            );
        }
        samples.push(start.elapsed().as_nanos() / iterations as u128);
    }
    samples.sort_unstable();
    samples[samples.len() / 2]
}
