use crate::lir::module::LirModule;

pub struct StructureFingerprint;

impl StructureFingerprint {
    pub fn new() -> Self {
        Self
    }
    pub fn fingerprint(&self, _module: &LirModule) {}
}
