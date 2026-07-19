use crate::compiler::evidence::EvidenceErasedModule;
use crate::pcg::module::MonoCatModule;
use anyhow::Result;

pub struct CallableMaterialization;

impl CallableMaterialization {
    pub fn run(module: EvidenceErasedModule) -> Result<MonoCatModule> {
        // Stub: Phase 7.6
        // Extracts CatCurry and CatFix closures into independently callable MonoCatDefinitions.
        // Yields MaterializedMonoCatModule (for now just returning the module).
        Ok(module.into_module())
    }

    pub fn run_optimized(
        module: crate::compiler::categorical_egraph::EGraphOptimizedMonoCatModule,
    ) -> Result<MonoCatModule> {
        Ok(module.into_module())
    }
}
