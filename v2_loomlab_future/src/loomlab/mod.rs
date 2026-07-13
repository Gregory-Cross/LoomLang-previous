pub mod domain;
pub mod blackboard;
pub mod harmonic_controller;

use std::sync::{Arc, RwLock};
use self::domain::OptimizationDomain;
use self::blackboard::Blackboard;
use self::harmonic_controller::HarmonicController;

/// The top-level API facade for bootstrapping the LoomLab Discovery Engine.
pub struct LoomLabController<D: OptimizationDomain> {
    pub harmonic_controller: HarmonicController<D>,
    pub blackboard: Arc<RwLock<Blackboard<D::Element>>>,
}

impl<D: OptimizationDomain> LoomLabController<D> {
    pub fn new(domain: D) -> Self {
        let blackboard = Arc::new(RwLock::new(Blackboard::new()));
        let harmonic_controller = HarmonicController::new(domain, Arc::clone(&blackboard));

        Self {
            harmonic_controller,
            blackboard,
        }
    }

    /// Triggers one step of the self-optimizing engine.
    pub fn step(&self) {
        self.harmonic_controller.step();
    }
}

