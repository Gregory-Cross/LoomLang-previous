// Phase 9: LIR Lowering Pipeline
// Translates Monomorphic Categorical representation to SSA-based machine functions.

use crate::compiler::callable_materialization::CallableMaterialization;
use crate::compiler::effect_audit::EffectAudit;
use crate::compiler::representation_classifier::{
    RepresentationClassifier, UnclassifiedMonoCatModule,
};
use crate::compiler::ssa_lowerer::SSALowerer;
use crate::lir::module::LirModule;
use crate::pcg::module::MonoCatModule;
use anyhow::Result;

use crate::structure_graph::StructureGraph;

pub fn translate(module: MonoCatModule, structures: &StructureGraph) -> Result<LirModule> {
    // 1. Callable Materialization (Phase 7.6)
    let materialized = CallableMaterialization::run(module)?;

    // 2. Effect, Usage, and Linearity Audit (Phase 7.8)
    let audited = EffectAudit::run(materialized)?;

    // 3. Representation & ABI Classification (Phase 8)
    let unclassified = UnclassifiedMonoCatModule {
        module: audited,
        structures: structures.clone(), // Note: structures requires cloning here, or better passing ownership
    };
    let lowerable = RepresentationClassifier::classify(unclassified)
        .map_err(|e| anyhow::anyhow!("Classification error: {:?}", e))?;

    // 4. Two-Pass SSA Lowering (Phase 9)
    SSALowerer::lower(lowerable).map_err(|e| anyhow::anyhow!("Lowering error: {:?}", e))
}
