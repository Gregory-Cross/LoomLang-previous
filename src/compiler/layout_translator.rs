// Phase 9: LIR Lowering Pipeline
// Translates Monomorphic Categorical representation to SSA-based machine functions.

use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::compiler::representation_classifier::{
    RepresentationClassifier, TargetSignedMonoCatProgram,
};
use crate::compiler::ssa_lowerer::SSALowerer;
use crate::lir::module::LirModule;
use crate::pcg::module::MonoCatModule;
use anyhow::Result;

use crate::structure_graph::StructureGraph;

pub fn translate(module: MonoCatModule, structures: &StructureGraph) -> Result<LirModule> {
    let monomorphized = MonomorphizedMonoCatProgram::from_parts(module, structures.clone());
    let erased = EvidenceErasedMonoCatProgram::validate(monomorphized)?;
    let typed = crate::compiler::semantic_signature::derive(erased)?;
    let optimized = crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
        typed,
        crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &crate::compiler::categorical_egraph::CategoricalEGraphConfig::default(),
    )?;

    let signed = TargetSignedMonoCatProgram::validate(optimized)
        .map_err(|e| anyhow::anyhow!("Signature boundary error: {:?}", e))?;
    let lowerable = RepresentationClassifier::classify(signed)
        .map_err(|e| anyhow::anyhow!("Classification error: {:?}", e))?;

    // Two-Pass SSA Lowering (Phase 9)
    SSALowerer::lower(lowerable).map_err(|e| anyhow::anyhow!("Lowering error: {:?}", e))
}
