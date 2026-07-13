use crate::lir::module::LirModule;

pub struct RepresentationSelector;

impl RepresentationSelector {
    pub fn new() -> Self {
        Self
    }
    pub fn select(&self, _graph: &LirModule) {}
}
