use crate::lir::module::LirModule;
use crate::pcg::ids::LirId;
use crate::sre::fingerprint::StructureFingerprint;

pub struct DistortionAnalyzer;

impl DistortionAnalyzer {
    pub fn new() -> Self {
        Self
    }
    pub fn analyze(&self, _graph: &LirModule) {}
}
