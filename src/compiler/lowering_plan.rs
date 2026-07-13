use crate::pcg::ids::MonoCatId;
use crate::pcg::module::MonoCatModule;
use cranelift_entity::{SecondaryMap, entity_impl};

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RepresentationId(u32);
entity_impl!(RepresentationId, "repr");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PassingMode {
    ZeroSized = 0,
    Direct = 1,
    DirectPair = 2,
    Indirect = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum OwnershipAction {
    None = 0,
    Retain = 1,
    Release = 2,
    Move = 3,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct NodeLoweringPlan {
    pub representation: u32,
    pub passing_mode: PassingMode,
    pub ownership: OwnershipAction,
    pub padding: u32,
}

impl Default for NodeLoweringPlan {
    fn default() -> Self {
        Self {
            representation: 0,
            passing_mode: PassingMode::ZeroSized,
            ownership: OwnershipAction::None,
            padding: 0,
        }
    }
}

pub struct LoweringPlan {
    pub node_plans: SecondaryMap<MonoCatId, NodeLoweringPlan>,
}

impl LoweringPlan {
    pub fn new() -> Self {
        Self {
            node_plans: SecondaryMap::new(),
        }
    }
}

pub struct RepresentationPlanner;
impl RepresentationPlanner {
    pub fn plan(module: &MonoCatModule) -> LoweringPlan {
        let mut plan = LoweringPlan::new();
        // Traverse module and configure plans. Using stub defaults for now.
        for (def_id, def) in module.definitions.iter() {
            // Stub: default plans for all nodes up to node_count
        }
        plan
    }
}

pub struct OwnershipElaborator;
impl OwnershipElaborator {
    pub fn elaborate(module: &MonoCatModule, plan: &mut LoweringPlan) {
        // Traverse and assign Retain/Release based on PassingModes
    }
}
