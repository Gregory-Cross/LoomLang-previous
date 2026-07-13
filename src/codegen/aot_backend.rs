use crate::codegen::{Backend, CodegenConfig};
use crate::lir::module::LirModule;
use anyhow::Result;

pub struct AotBackend {
    config: CodegenConfig,
}

impl AotBackend {
    pub fn new(config: CodegenConfig) -> Self {
        Self { config }
    }

    pub fn compile_to_object(&mut self, _graph: &LirModule, _output_path: &std::path::Path) -> Result<()> {
        Err(anyhow::anyhow!("AOT not yet implemented for LirModule"))
    }
}

impl Backend for AotBackend {
    fn name(&self) -> &str {
        "AOT Object Emitter"
    }

    fn generate(&mut self, _graph: &LirModule) -> Result<String> {
        Err(anyhow::anyhow!("AOT generate string not supported"))
    }
}

