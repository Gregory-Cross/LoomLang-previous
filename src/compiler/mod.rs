pub mod layout_translator;
pub mod lifetime;

pub mod categorical_elaboration;
pub mod hir_transform;
pub mod introspection;
pub mod lifetime_verifier;
pub mod linker;
pub mod module_resolver;
pub mod monomorphization;
pub mod value;

// New Modules
pub mod aggregate_consume;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod associative_scheduling;
pub mod callable_materialization;
pub mod categorical_egraph;
#[cfg(feature = "matroid-selection-pilot")]
pub mod certified_matroid;
pub mod closure_plan;
pub mod dictionary;
pub mod effect_audit;
pub mod errors;
pub mod evidence;
pub mod hidden_environment_effect;
pub mod lowering_plan;
pub mod operational_semantics;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod optimizer_fingerprint;
pub mod ownership;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod planning_cache;
pub mod primitive_semantics;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod reassociation;
pub mod representation_classifier;
pub mod semantic_signature;
pub mod ssa_lowerer;
pub mod storage_legalizer;
pub mod target_layout;
#[cfg(feature = "categorical-egraph-pilot")]
pub mod traversal_fusion;

pub use lifetime_verifier::{AllocationPlan, AllocationStrategy};
pub use linker::SemanticNavigator;
pub use module_resolver::ModuleResolver;
