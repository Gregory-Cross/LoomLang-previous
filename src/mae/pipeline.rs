use crate::lir::module::LirModule;

pub struct MaePipeline;

impl MaePipeline {
    pub fn new() -> Self {
        Self
    }
    pub fn process(&self, _graph: &LirModule) {}
}
