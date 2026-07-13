use crate::lir::module::LirModule;
use crate::pcg::ids::LirId;
use crate::pcg::types::{LIROp, Span};
use std::collections::HashSet;

pub struct LifetimeAnalyzer;

impl LifetimeAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&mut self, graph: &mut LirModule) -> Result<(), String> {
        // Last-Use Analysis stub for LirModule
        Ok(())
    }
}
