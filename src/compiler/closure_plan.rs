use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::ids::{
    AbiSignatureId, CaptureFieldId, ClosureLayoutId, ClosurePlanId, ClosureSiteId,
    StackEnvironmentSlot,
};
use crate::lir::types::{CaptureLayoutEntry, CaptureLocation, ClosureLayout};
use crate::pcg::ids::{BoundId, DefId, MonoCatId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallableKind {
    Static {
        function: DefId,
    },
    Closure {
        helper: DefId,
        /// Filled after ABI classification interns the physical signature.
        entry_signature: Option<AbiSignatureId>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureMode {
    Elided,
    Copy,
    Move,
    Retain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentStorageClass {
    None,
    Static,
    StackCandidate,
    RcHeap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturePlan {
    pub binder: BoundId,
    pub representation: RepresentationId,
    pub mode: CaptureMode,
    pub location: CaptureLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosurePlan {
    pub site: ClosureSiteId,
    pub helper: DefId,
    pub callable_kind: CallableKind,
    pub storage: EnvironmentStorageClass,
    pub layout: ClosureLayoutId,
    pub captures: Vec<CapturePlan>,
}

#[derive(Clone, Debug)]
pub struct FunctionFramePlan {
    pub stack_environments: SecondaryMap<ClosureSiteId, Option<StackEnvironmentSlot>>,
    next_slot: u32,
}

impl FunctionFramePlan {
    fn new() -> Self {
        Self {
            stack_environments: SecondaryMap::new(),
            next_slot: 0,
        }
    }

    fn assign(&mut self, site: ClosureSiteId) -> StackEnvironmentSlot {
        let slot = StackEnvironmentSlot::from_u32(self.next_slot);
        self.next_slot += 1;
        self.stack_environments[site] = Some(slot);
        slot
    }
}

#[derive(Clone, Debug)]
pub struct ClosurePlanning {
    pub sites: PrimaryMap<ClosureSiteId, MonoCatId>,
    pub plans: PrimaryMap<ClosurePlanId, ClosurePlan>,
    pub plan_by_node: SecondaryMap<MonoCatId, Option<ClosurePlanId>>,
    pub layouts: PrimaryMap<ClosureLayoutId, ClosureLayout>,
    pub frame_plans: SecondaryMap<DefId, Option<FunctionFramePlan>>,
}

impl ClosurePlanning {
    pub fn new() -> Self {
        Self {
            sites: PrimaryMap::new(),
            plans: PrimaryMap::new(),
            plan_by_node: SecondaryMap::new(),
            layouts: PrimaryMap::new(),
            frame_plans: SecondaryMap::new(),
        }
    }

    pub fn stack_slot(&self, owner: DefId, site: ClosureSiteId) -> Option<StackEnvironmentSlot> {
        self.frame_plans
            .get(owner)
            .and_then(|plan| plan.as_ref())
            .and_then(|plan| plan.stack_environments.get(site))
            .and_then(|slot| *slot)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UseKind {
    DirectCalleeOfEval,
    Other,
}

#[derive(Clone, Copy, Debug)]
struct ClosureUse {
    parent: MonoCatId,
    kind: UseKind,
}

pub struct ClosurePlanner;

impl ClosurePlanner {
    pub fn analyze(module: &MonoCatModule) -> ClosurePlanning {
        let mut planning = ClosurePlanning::new();
        let mut uses: HashMap<MonoCatId, Vec<ClosureUse>> = HashMap::new();
        let mut owners: SecondaryMap<MonoCatId, Option<DefId>> = SecondaryMap::new();

        for (node_id, node) in module.graph.nodes.iter() {
            for (child, kind) in child_uses(node) {
                uses.entry(child).or_default().push(ClosureUse {
                    parent: node_id,
                    kind,
                });
            }
        }

        for (definition, data) in module.definitions.iter() {
            assign_owner(module, data.root, definition, &mut owners);
            // Returning a closure construction is an escape even if its graph
            // node has no ordinary parent.
            uses.entry(data.root).or_default().push(ClosureUse {
                parent: data.root,
                kind: UseKind::Other,
            });
        }

        for (node_id, node) in module.graph.nodes.iter() {
            let (helper, binders, is_fix) = match node {
                MonoCatNode::CatCurry { func, captures } => (*func, captures.as_slice(), false),
                MonoCatNode::CatFix { func } => (*func, &[][..], true),
                _ => continue,
            };

            let site = planning.sites.push(node_id);
            let capture_representations: Vec<_> = binders
                .iter()
                .copied()
                .map(|binder| (binder, RepresentationId::from_u32(1)))
                .collect();
            let captures = Self::plan_captures(&capture_representations);
            let layout = planning.layouts.push(ClosureLayout {
                captures: captures
                    .iter()
                    .map(|capture| CaptureLayoutEntry {
                        binder: capture.binder,
                        representation: capture.representation,
                        location: capture.location.clone(),
                    })
                    .collect(),
                environment_representation: RepresentationId::from_u32(1),
            });

            let material_capture = captures
                .iter()
                .any(|capture| capture.mode != CaptureMode::Elided);
            let exact_uses = uses.get(&node_id).map(Vec::as_slice).unwrap_or_default();
            let direct_owner = if exact_uses.len() == 1
                && exact_uses[0].kind == UseKind::DirectCalleeOfEval
                && owners[node_id] == owners[exact_uses[0].parent]
            {
                owners[exact_uses[0].parent]
            } else {
                None
            };
            let storage = if is_fix {
                EnvironmentStorageClass::RcHeap
            } else if !material_capture {
                EnvironmentStorageClass::Static
            } else if direct_owner.is_some() {
                EnvironmentStorageClass::StackCandidate
            } else {
                EnvironmentStorageClass::RcHeap
            };

            let plan_id = planning.plans.push(ClosurePlan {
                site,
                helper,
                callable_kind: CallableKind::Closure {
                    helper,
                    entry_signature: None,
                },
                storage,
                layout,
                captures,
            });
            planning.plan_by_node[node_id] = Some(plan_id);

            if storage == EnvironmentStorageClass::StackCandidate {
                let owner = direct_owner.expect("stack candidate must have a direct-call owner");
                if planning.frame_plans[owner].is_none() {
                    planning.frame_plans[owner] = Some(FunctionFramePlan::new());
                }
                planning.frame_plans[owner]
                    .as_mut()
                    .expect("frame plan was just created")
                    .assign(site);
            }
        }

        planning
    }

    /// Builds deterministic capture metadata. Representation zero is the
    /// compiler's current ZST convention: the binder remains present in the
    /// side table but consumes neither a field nor runtime storage.
    pub fn plan_captures(captures: &[(BoundId, RepresentationId)]) -> Vec<CapturePlan> {
        let mut field = 0u32;
        captures
            .iter()
            .map(|&(binder, representation)| {
                if representation == RepresentationId::from_u32(0) {
                    CapturePlan {
                        binder,
                        representation,
                        mode: CaptureMode::Elided,
                        location: CaptureLocation::Elided,
                    }
                } else {
                    let capture_field = CaptureFieldId::from_u32(field);
                    // This is the bootstrap direct-word layout. Concrete
                    // storage legalization is responsible for recomputing
                    // target-specific size/alignment and never includes an RC
                    // header in these payload-relative offsets.
                    let offset = field * 8;
                    field += 1;
                    CapturePlan {
                        binder,
                        representation,
                        mode: CaptureMode::Copy,
                        location: CaptureLocation::EnvironmentField {
                            field: capture_field,
                            offset,
                        },
                    }
                }
            })
            .collect()
    }
}

fn assign_owner(
    module: &MonoCatModule,
    node: MonoCatId,
    definition: DefId,
    owners: &mut SecondaryMap<MonoCatId, Option<DefId>>,
) {
    if owners[node].is_some() {
        return;
    }
    owners[node] = Some(definition);
    if let Some(data) = module.graph.get_node(node) {
        for (child, _) in child_uses(data) {
            assign_owner(module, child, definition, owners);
        }
    }
}

fn child_uses(node: &MonoCatNode) -> Vec<(MonoCatId, UseKind)> {
    use MonoCatNode::*;
    let other = UseKind::Other;
    match node {
        CatCompose { outer, inner }
        | CatFanout {
            left: outer,
            right: inner,
        } => {
            vec![(*outer, other), (*inner, other)]
        }
        CatCase { left, right } => vec![(*left, other), (*right, other)],
        CatSelect {
            cond,
            then_branch,
            else_branch,
        }
        | CatIf {
            cond,
            then_branch,
            else_branch,
        } => vec![(*cond, other), (*then_branch, other), (*else_branch, other)],
        CatEval { closure, arguments } => std::iter::once((*closure, UseKind::DirectCalleeOfEval))
            .chain(arguments.iter().copied().map(|argument| (argument, other)))
            .collect(),
        CatApplyStatic { args, .. } => vec![(*args, other)],
        CatIterate { step, .. } => vec![(*step, other)],
        CatCaptureAccess { env, .. } => vec![(*env, other)],
        Drop { value, cascade } | RcInc { value, cascade } => std::iter::once((*value, other))
            .chain(cascade.iter().copied().map(|child| (child, other)))
            .collect(),
        Metadata { target, .. } => vec![(*target, other)],
        CatIdentity
        | CatFst
        | CatSnd
        | CatUnit
        | CatInl
        | CatInr
        | CatPrimitive { .. }
        | CatConstant(_)
        | CatCurry { .. }
        | CatUncurry { .. }
        | CatFix { .. }
        | CatTailRec { .. } => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};

    #[test]
    fn zst_capture_remains_in_plan_but_has_no_field() {
        let binder = BoundId::from_u32(7);
        let captures = ClosurePlanner::plan_captures(&[(binder, RepresentationId::from_u32(0))]);
        assert_eq!(captures.len(), 1);
        assert_eq!(captures[0].binder, binder);
        assert_eq!(captures[0].mode, CaptureMode::Elided);
        assert_eq!(captures[0].location, CaptureLocation::Elided);
    }

    #[test]
    fn same_helper_can_be_stack_at_one_site_and_heap_at_another() {
        let mut graph = MonoCatGraph::new();
        let identity = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let helper = module.definitions.push(MonoCatDefinition {
            name: "helper".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: identity,
            signature: None,
            provenance: SourceAnchor::default(),
        });
        let capture = BoundId::from_u32(3);
        let direct_site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![capture],
            },
            SourceAnchor::default(),
        );
        let escaping_site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![capture],
            },
            SourceAnchor::default(),
        );
        let direct_call = module.graph.add_node(
            MonoCatNode::CatEval {
                closure: direct_site,
                arguments: smallvec::smallvec![identity],
            },
            SourceAnchor::default(),
        );
        let caller_root = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: direct_call,
                right: escaping_site,
            },
            SourceAnchor::default(),
        );
        let caller = module.definitions.push(MonoCatDefinition {
            name: "caller".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: caller_root,
            signature: None,
            provenance: SourceAnchor::default(),
        });

        let planning = ClosurePlanner::analyze(&module);
        let direct_plan =
            &planning.plans[planning.plan_by_node[direct_site].expect("direct site plan")];
        let escaping_plan =
            &planning.plans[planning.plan_by_node[escaping_site].expect("escaping site plan")];

        assert_eq!(direct_plan.helper, helper);
        assert_eq!(escaping_plan.helper, helper);
        assert_ne!(direct_plan.site, escaping_plan.site);
        assert_ne!(direct_plan.layout, escaping_plan.layout);
        assert_eq!(direct_plan.storage, EnvironmentStorageClass::StackCandidate);
        assert_eq!(escaping_plan.storage, EnvironmentStorageClass::RcHeap);
        assert!(planning.stack_slot(caller, direct_plan.site).is_some());
    }
}
