#![cfg(test)]

use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::compiler::pipeline::{CompilationSession, CompilerPipeline};
use crate::lir::module::LirModule;
use crate::pcg::module::MonoCatModule;
use anyhow::Result;

use crate::structure_graph::StructureGraph;

/// Legacy compatibility wrapper around the canonical MonoCat-to-LIR pipeline.
#[cfg(test)]
pub(crate) fn translate(module: MonoCatModule, structures: &StructureGraph) -> Result<LirModule> {
    let monomorphized = MonomorphizedMonoCatProgram::from_parts(module, structures.clone());
    let session = CompilationSession::host_default();
    Ok(CompilerPipeline::new(&session)
        .lower_to_lir(monomorphized)?
        .into_lir())
}
