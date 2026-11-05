pub mod layout_translator;

pub mod categorical_elaboration;
pub mod hir_transform;
pub mod introspection;
pub mod linker;
pub mod module_resolver;
pub mod mono_cat_phase;
pub mod monomorphization;
pub mod value;

#[cfg(test)]
mod backend_regression;

// New Modules
pub mod aggregate_consume;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod associative_scheduling;
pub mod callable_materialization;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod canonical_identity;
pub mod categorical_egraph;
#[cfg(feature = "matroid-selection-pilot")]
pub mod certified_matroid;
pub mod closure_plan;
pub mod dictionary;
pub mod effect_audit;
pub(crate) mod effect_preparation;
pub mod effect_resolution;
pub mod effect_scc;
pub mod effect_structure;
pub mod errors;
pub mod evidence;
pub mod heap_traversal;
pub mod hidden_environment_effect;
#[cfg(feature = "laminar-matroid-pilot")]
pub mod laminar_budget;
#[cfg(feature = "laminar-matroid-pilot")]
pub mod laminar_matroid;
pub mod lowering_plan;
#[cfg(feature = "heap-vector-pilot")]
pub mod managed_vector_trace;
#[cfg(feature = "matroid-selection-pilot")]
pub mod matroid_budget;
pub mod operational_semantics;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod optimizer_fingerprint;
#[cfg(feature = "traversal-fusion-pilot")]
pub mod option_fusion;
pub mod ownership;
pub mod pipeline;
pub mod usage_lattice;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod planning_cache;
pub mod primitive_semantics;

pub(crate) mod private_p0_s1;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod reassociation;
pub mod representation_classifier;
pub mod runtime_contract;
pub mod semantic_signature;
#[cfg(feature = "laminar-matroid-pilot")]
pub mod site_accounting;
#[cfg(feature = "laminar-matroid-pilot")]
pub mod site_alternatives;
pub(crate) mod source_entry_transport;
pub mod ssa_lowerer;
/// SPIKE (throwaway branch cloud/first-native-run-spike-1).
pub mod usage_linearity_spike;
pub mod storage_legalizer;
pub mod target_layout;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod traversal_fusion;
#[cfg(feature = "traversal-fusion-pilot")]
pub mod unique_traversal;
#[cfg(feature = "traversal-fusion-pilot")]
pub mod unique_traversal_fusion;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_element_layout;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_element_ownership;
#[cfg(all(feature = "heap-vector-pilot", feature = "traversal-fusion-pilot"))]
pub mod vector_fusion;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_i64;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_map_consumed;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_map_managed;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_map_retained;
#[cfg(feature = "heap-vector-pilot")]
pub mod vector_pair_i64;

pub use linker::SemanticNavigator;
pub use module_resolver::ModuleResolver;
