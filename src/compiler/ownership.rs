use crate::compiler::closure_plan::{CaptureMode, ClosurePlanning};
use crate::lir::ids::ClosurePlanId;
use crate::lir::module::RepresentationTable;
use crate::pcg::ids::MonoCatId;
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use cranelift_entity::SecondaryMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureOwnershipAction {
    None,
    Copy,
    Borrow,
    TransferOwned,
    RetainAndTransfer,
    RetainTransferAndReleaseSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalleeOwnershipAction {
    Borrow,
    ReleaseOwnedAfterCall,
}

#[derive(Clone, Debug)]
pub struct OwnershipPlanning {
    pub captures: SecondaryMap<ClosurePlanId, Option<Vec<CaptureOwnershipAction>>>,
    pub callees: SecondaryMap<MonoCatId, Option<CalleeOwnershipAction>>,
}

impl OwnershipPlanning {
    pub fn new() -> Self {
        Self {
            captures: SecondaryMap::new(),
            callees: SecondaryMap::new(),
        }
    }

    pub fn analyze(
        closure_planning: &ClosurePlanning,
        representations: &RepresentationTable,
        module: &MonoCatModule,
        function_abis: &SecondaryMap<
            crate::pcg::ids::DefId,
            Option<crate::lir::types::AbiSignature>,
        >,
    ) -> Self {
        let mut planning = Self::new();
        for (plan_id, plan) in closure_planning.plans.iter() {
            planning.captures[plan_id] = Some(
                plan.captures
                    .iter()
                    .map(|capture| {
                        if representations.is_zero_sized(capture.stored_representation) {
                            return CaptureOwnershipAction::None;
                        }
                        match capture.mode {
                            CaptureMode::Elided => CaptureOwnershipAction::None,
                            CaptureMode::Copy => CaptureOwnershipAction::Copy,
                            CaptureMode::Borrow => CaptureOwnershipAction::Borrow,
                            CaptureMode::Move => CaptureOwnershipAction::TransferOwned,
                            CaptureMode::Retain => {
                                let consumes_source = function_abis[plan.owner]
                                    .as_ref()
                                    .and_then(|abi| {
                                        abi.params.get(usize::from(capture.source_component))
                                    })
                                    .is_some_and(|parameter| {
                                        parameter.ownership
                                            == crate::lir::types::ParameterOwnership::Consumed
                                    });
                                if consumes_source {
                                    // The consumed ABI parameter is already an owned token and
                                    // the prior retain+release convention proved that no source
                                    // ownership survives construction. Transfer that token
                                    // directly; MakeEnvironment remains the atomic ownership sink.
                                    CaptureOwnershipAction::TransferOwned
                                } else {
                                    CaptureOwnershipAction::RetainAndTransfer
                                }
                            }
                        }
                    })
                    .collect(),
            );
        }
        for (node, data) in module.graph.nodes.iter() {
            if matches!(data, MonoCatNode::CatEval { .. }) {
                planning.callees[node] = Some(CalleeOwnershipAction::ReleaseOwnedAfterCall);
            }
        }
        planning
    }

    pub fn actions(&self, plan: ClosurePlanId) -> &[CaptureOwnershipAction] {
        self.captures
            .get(plan)
            .and_then(|actions| actions.as_deref())
            .unwrap_or_default()
    }

    pub fn callee_action(&self, node: MonoCatId) -> CalleeOwnershipAction {
        self.callees
            .get(node)
            .and_then(|action| *action)
            .unwrap_or(CalleeOwnershipAction::Borrow)
    }
}
