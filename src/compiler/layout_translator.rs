// Phase 9: LIR Lowering Pipeline
// Translates Monomorphic Categorical representation to SSA-based machine functions.

use crate::compiler::callable_materialization::CallableMaterialization;
use crate::compiler::effect_audit::EffectAudit;
use crate::compiler::evidence::EvidenceErasedModule;
use crate::compiler::representation_classifier::{RepresentationClassifier, SignedMonoCatModule};
use crate::compiler::ssa_lowerer::SSALowerer;
use crate::lir::module::LirModule;
use crate::pcg::module::MonoCatModule;
use anyhow::Result;

use crate::structure_graph::StructureGraph;

pub fn translate(module: MonoCatModule, structures: &StructureGraph) -> Result<LirModule> {
    // 1. Callable Materialization (Phase 7.6)
    let erased = EvidenceErasedModule::validate(module)?;
    let optimized = crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
        erased,
        structures,
        &crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &crate::compiler::categorical_egraph::CategoricalEGraphConfig::default(),
    )?;
    let materialized = CallableMaterialization::run_optimized(optimized)?;

    // 2. Effect, Usage, and Linearity Audit (Phase 7.8)
    let audited = EffectAudit::run(materialized)?;

    // 3. Representation & ABI Classification (Phase 8)
    let signed = SignedMonoCatModule::try_new(audited, structures.clone())
        .map_err(|e| anyhow::anyhow!("Signature boundary error: {:?}", e))?;
    let lowerable = RepresentationClassifier::classify(signed)
        .map_err(|e| anyhow::anyhow!("Classification error: {:?}", e))?;

    // 4. Two-Pass SSA Lowering (Phase 9)
    SSALowerer::lower(lowerable).map_err(|e| anyhow::anyhow!("Lowering error: {:?}", e))
}
