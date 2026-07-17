use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::target_layout::{LayoutError, TargetDataLayout, align_up};
use crate::lir::ids::{
    AbiSignatureId, CaptureFieldId, ClosureLayoutId, ClosurePlanId, ClosureSiteId, DropPlanId,
    EnvironmentSchemaId, StackEnvironmentSlot,
};
use crate::lir::module::{OwnershipClass, RepresentationTable};
use crate::lir::types::{
    CaptureLocation, ClosureField, DropAction, DropPlan, FieldOwnership, PhysicalClosureLayout,
};
use crate::pcg::ids::{BoundId, DefId, MonoBinderId, MonoCatId};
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
    Borrow,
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
    pub binder: MonoBinderId,
    /// Physical SSA component at the construction site. This is deliberately
    /// distinct from lexical capture order because closure helpers have a
    /// leading hidden-environment component.
    pub source_component: u16,
    pub source_representation: RepresentationId,
    pub stored_representation: RepresentationId,
    pub mode: CaptureMode,
    pub location: CaptureLocation,
    /// Finalized physical components for this one logical capture. Callable
    /// values contribute code and environment fields while remaining one
    /// indivisible source value.
    pub components: Vec<CaptureComponentPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureComponentPlan {
    pub source_component: u16,
    pub field: CaptureFieldId,
    pub offset: u32,
    pub representation: RepresentationId,
    pub ownership: FieldOwnership,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureSource {
    pub representation: RepresentationId,
    pub input_component: u16,
    pub ownership: crate::lir::types::ParameterOwnership,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosurePlan {
    pub site: ClosureSiteId,
    pub owner: DefId,
    pub helper: DefId,
    pub callable_kind: CallableKind,
    pub storage: EnvironmentStorageClass,
    pub environment_representation: RepresentationId,
    pub layout: ClosureLayoutId,
    pub captures: Vec<CapturePlan>,
}

/// Storage-independent physical payload contract for one monomorphic helper.
/// Field ownership remains site-specific (stack borrows versus heap ownership),
/// but identities, representations, ordering, and offsets must be identical.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentSchemaField {
    pub logical_capture: u16,
    pub binder: MonoBinderId,
    pub source_component: u16,
    pub source_representation: RepresentationId,
    pub stored_representation: RepresentationId,
    pub field: CaptureFieldId,
    pub offset: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentSchema {
    pub helper: DefId,
    pub payload_size: u32,
    pub payload_alignment: u32,
    pub fields: Vec<EnvironmentSchemaField>,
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
pub struct PreliminaryClosurePlan {
    pub site: ClosureSiteId,
    pub owner: DefId,
    pub helper: DefId,
    pub callable_kind: CallableKind,
    pub storage: EnvironmentStorageClass,
    pub binders: Vec<BoundId>,
}

#[derive(Clone, Debug)]
pub struct PreliminaryClosurePlanning {
    pub sites: PrimaryMap<ClosureSiteId, MonoCatId>,
    pub plans: PrimaryMap<ClosurePlanId, PreliminaryClosurePlan>,
    pub plan_by_node: SecondaryMap<MonoCatId, Option<ClosurePlanId>>,
    pub frame_plans: SecondaryMap<DefId, Option<FunctionFramePlan>>,
}

impl PreliminaryClosurePlanning {
    pub fn new() -> Self {
        Self {
            sites: PrimaryMap::new(),
            plans: PrimaryMap::new(),
            plan_by_node: SecondaryMap::new(),
            frame_plans: SecondaryMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinderInstance {
    pub definition: DefId,
    pub source: BoundId,
}

#[derive(Clone, Debug)]
pub struct BinderRepresentationTable {
    pub instances: PrimaryMap<MonoBinderId, BinderInstance>,
    pub by_binder: SecondaryMap<MonoBinderId, Option<RepresentationId>>,
    by_instance: HashMap<(DefId, BoundId), MonoBinderId>,
}

impl BinderRepresentationTable {
    pub fn new() -> Self {
        Self {
            instances: PrimaryMap::new(),
            by_binder: SecondaryMap::new(),
            by_instance: HashMap::new(),
        }
    }

    pub fn intern(
        &mut self,
        definition: DefId,
        source: BoundId,
        representation: RepresentationId,
    ) -> Result<MonoBinderId, ClosurePlanError> {
        if let Some(&binder) = self.by_instance.get(&(definition, source)) {
            let existing = self.by_binder[binder]
                .ok_or(ClosurePlanError::MissingBinderRepresentation { binder })?;
            if existing != representation {
                return Err(ClosurePlanError::ConflictingBinderRepresentation {
                    binder,
                    first: existing,
                    second: representation,
                });
            }
            return Ok(binder);
        }
        let binder = self.instances.push(BinderInstance { definition, source });
        self.by_binder[binder] = Some(representation);
        self.by_instance.insert((definition, source), binder);
        Ok(binder)
    }

    pub fn representation(&self, binder: MonoBinderId) -> Option<RepresentationId> {
        self.by_binder
            .get(binder)
            .and_then(|representation| *representation)
    }
}

#[derive(Clone, Debug)]
pub struct ClosurePlanning {
    pub sites: PrimaryMap<ClosureSiteId, MonoCatId>,
    pub plans: PrimaryMap<ClosurePlanId, ClosurePlan>,
    pub plan_by_node: SecondaryMap<MonoCatId, Option<ClosurePlanId>>,
    pub layouts: PrimaryMap<ClosureLayoutId, PhysicalClosureLayout>,
    pub drop_plans: PrimaryMap<DropPlanId, DropPlan>,
    pub drop_plan_by_layout: SecondaryMap<ClosureLayoutId, Option<DropPlanId>>,
    pub frame_plans: SecondaryMap<DefId, Option<FunctionFramePlan>>,
    pub environment_schemas: PrimaryMap<EnvironmentSchemaId, EnvironmentSchema>,
    pub schema_by_helper: SecondaryMap<DefId, Option<EnvironmentSchemaId>>,
    pub schema_by_plan: SecondaryMap<ClosurePlanId, Option<EnvironmentSchemaId>>,
}

impl ClosurePlanning {
    pub fn new() -> Self {
        Self {
            sites: PrimaryMap::new(),
            plans: PrimaryMap::new(),
            plan_by_node: SecondaryMap::new(),
            layouts: PrimaryMap::new(),
            drop_plans: PrimaryMap::new(),
            drop_plan_by_layout: SecondaryMap::new(),
            frame_plans: SecondaryMap::new(),
            environment_schemas: PrimaryMap::new(),
            schema_by_helper: SecondaryMap::new(),
            schema_by_plan: SecondaryMap::new(),
        }
    }

    pub fn stack_slot(&self, owner: DefId, site: ClosureSiteId) -> Option<StackEnvironmentSlot> {
        self.frame_plans
            .get(owner)
            .and_then(|plan| plan.as_ref())
            .and_then(|plan| plan.stack_environments.get(site))
            .and_then(|slot| *slot)
    }

    pub fn drop_plan(&self, layout: ClosureLayoutId) -> Option<&DropPlan> {
        self.drop_plan_by_layout
            .get(layout)
            .and_then(|plan| *plan)
            .and_then(|plan| self.drop_plans.get(plan))
    }

    pub fn helper_schema(&self, helper: DefId) -> Option<&EnvironmentSchema> {
        self.schema_by_helper
            .get(helper)
            .and_then(|schema| *schema)
            .and_then(|schema| self.environment_schemas.get(schema))
    }

    pub fn resolve_helper_capture(
        &self,
        helper: DefId,
        logical_capture: u16,
    ) -> Option<&EnvironmentSchemaField> {
        self.helper_schema(helper)?
            .fields
            .iter()
            .find(|field| field.logical_capture == logical_capture)
    }

    pub fn resolve_helper_capture_components(
        &self,
        helper: DefId,
        logical_capture: u16,
    ) -> Vec<&EnvironmentSchemaField> {
        self.helper_schema(helper)
            .map(|schema| {
                schema
                    .fields
                    .iter()
                    .filter(|field| field.logical_capture == logical_capture)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn logical_capture_for_field(
        &self,
        layout: ClosureLayoutId,
        field: CaptureFieldId,
    ) -> Option<u16> {
        let plan_id = self
            .plans
            .iter()
            .find_map(|(plan_id, plan)| (plan.layout == layout).then_some(plan_id))?;
        let schema =
            self.schema_by_plan[plan_id].and_then(|schema| self.environment_schemas.get(schema))?;
        schema
            .fields
            .iter()
            .find(|entry| entry.field == field)
            .map(|entry| entry.logical_capture)
    }

    /// Conservatively upgrades a provisional stack site after the hidden-
    /// environment effect pass discovers that its borrow can escape. Physical
    /// field representations were frozen independently of storage class, so
    /// promotion changes ownership and drop behavior without changing offsets.
    pub fn promote_to_rc_heap(
        &mut self,
        plan_id: ClosurePlanId,
        representations: &RepresentationTable,
    ) {
        let plan = &mut self.plans[plan_id];
        if plan.storage != EnvironmentStorageClass::StackCandidate {
            return;
        }
        plan.storage = EnvironmentStorageClass::RcHeap;
        plan.environment_representation = representations.builtins.managed_environment;

        let layout_id = plan.layout;
        for capture in &mut plan.captures {
            if capture.mode == CaptureMode::Elided {
                continue;
            }
            let metadata = &representations.entries[capture.stored_representation];
            if metadata.ownership == OwnershipClass::Managed {
                capture.mode = CaptureMode::Retain;
                for component in &mut capture.components {
                    if component.representation == representations.builtins.managed_environment {
                        component.ownership = FieldOwnership::Owned;
                        self.layouts[layout_id].fields[component.field.as_u32() as usize]
                            .ownership = FieldOwnership::Owned;
                    }
                }
            }
        }

        let actions = self.layouts[layout_id]
            .fields
            .iter()
            .filter_map(|field| {
                (field.ownership == FieldOwnership::Owned).then_some(DropAction::ReleaseField {
                    field: field.capture,
                })
            })
            .collect::<Vec<_>>();
        self.drop_plan_by_layout[layout_id] = Some(self.drop_plans.push(DropPlan {
            layout: layout_id,
            actions,
        }));
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ClosurePlanError {
    #[error("closure construction {node:?} is not owned by a monomorphic definition")]
    MissingOwner { node: MonoCatId },

    #[error("closure capture {index} in {owner:?} has no monomorphic source representation")]
    MissingCaptureRepresentation { owner: DefId, index: usize },

    #[error("monomorphic binder {binder:?} has no representation")]
    MissingBinderRepresentation { binder: MonoBinderId },

    #[error(
        "monomorphic binder {binder:?} has conflicting representations {first:?} and {second:?}"
    )]
    ConflictingBinderRepresentation {
        binder: MonoBinderId,
        first: RepresentationId,
        second: RepresentationId,
    },

    #[error("representation {0:?} is absent during closure layout finalization")]
    MissingRepresentation(RepresentationId),

    #[error(transparent)]
    Layout(#[from] LayoutError),

    #[error("construction sites for helper {helper:?} disagree on the physical environment schema")]
    InconsistentHelperSchema { helper: DefId },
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
    /// Performs only use/escape classification. No physical representation or
    /// byte offset is fabricated at this stage.
    pub fn analyze(module: &MonoCatModule) -> Result<PreliminaryClosurePlanning, ClosurePlanError> {
        let mut planning = PreliminaryClosurePlanning::new();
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
            let owner = owners[node_id].ok_or(ClosurePlanError::MissingOwner { node: node_id })?;
            let site = planning.sites.push(node_id);
            let material_capture = !binders.is_empty();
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

            let plan_id = planning.plans.push(PreliminaryClosurePlan {
                site,
                owner,
                helper,
                callable_kind: CallableKind::Closure {
                    helper,
                    entry_signature: None,
                },
                storage,
                binders: binders.to_vec(),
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

        Ok(planning)
    }

    /// Freezes capture representations and target-aware physical layouts. The
    /// source component lists come from monomorphic semantic classification,
    /// not from closure helper ABIs.
    pub fn finalize(
        preliminary: PreliminaryClosurePlanning,
        source_components: &SecondaryMap<DefId, Option<Vec<CaptureSource>>>,
        representations: &RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<(ClosurePlanning, BinderRepresentationTable), ClosurePlanError> {
        let mut planning = ClosurePlanning::new();
        planning.sites = preliminary.sites;
        planning.plan_by_node = preliminary.plan_by_node;
        planning.frame_plans = preliminary.frame_plans;
        let mut binders = BinderRepresentationTable::new();

        for (expected_id, preliminary_plan) in preliminary.plans.iter() {
            let owner_components = source_components
                .get(preliminary_plan.owner)
                .and_then(|components| components.as_ref())
                .map(Vec::as_slice)
                .unwrap_or_default();
            let capture_sources = if preliminary_plan.binders.is_empty() {
                &[][..]
            } else {
                owner_components
            };
            let mut captures = Vec::with_capacity(capture_sources.len());
            let mut fields = Vec::new();
            let mut offset = 0;
            let mut layout_alignment = 1;

            if preliminary_plan.binders.len() > capture_sources.len() {
                return Err(ClosurePlanError::MissingCaptureRepresentation {
                    owner: preliminary_plan.owner,
                    index: preliminary_plan.binders.len() - 1,
                });
            }
            let lexical_start = capture_sources.len() - preliminary_plan.binders.len();
            for (index, source) in capture_sources.iter().copied().enumerate() {
                let source_binder = if index >= lexical_start {
                    preliminary_plan.binders[index - lexical_start]
                } else {
                    // The current categorical closure ABI preserves its hidden
                    // lexical context as a leading capture component. Give
                    // that monomorphic component a definition-local identity
                    // without conflating it with a source binder.
                    BoundId::from_u32(u32::MAX - 1 - u32::from(source.input_component))
                };
                let source_representation = source.representation;
                let binder =
                    binders.intern(preliminary_plan.owner, source_binder, source_representation)?;
                let source_metadata = representations.get(source_representation).ok_or(
                    ClosurePlanError::MissingRepresentation(source_representation),
                )?;
                let callable_capture = source_metadata.kind.callable_signature().is_some();
                let stored_representation = if source_metadata.ownership
                    == OwnershipClass::BorrowableReference
                    && source_metadata.components.as_slice()
                        == [crate::lir::types::LirType::EnvironmentRef]
                {
                    representations.builtins.managed_environment
                } else {
                    source_representation
                };
                let representation = representations.get(stored_representation).ok_or(
                    ClosurePlanError::MissingRepresentation(stored_representation),
                )?;

                if representation.is_zero_sized() {
                    captures.push(CapturePlan {
                        binder,
                        source_component: source.input_component,
                        source_representation,
                        stored_representation,
                        mode: CaptureMode::Elided,
                        location: CaptureLocation::Elided,
                        components: Vec::new(),
                    });
                    continue;
                }

                let immortal_callable = callable_capture
                    && source.ownership == crate::lir::types::ParameterOwnership::Trivial;
                let (ownership, mode) = if immortal_callable {
                    (FieldOwnership::Trivial, CaptureMode::Copy)
                } else {
                    match (preliminary_plan.storage, representation.ownership) {
                        (EnvironmentStorageClass::RcHeap, OwnershipClass::Managed) => {
                            (FieldOwnership::Owned, CaptureMode::Retain)
                        }
                        (EnvironmentStorageClass::StackCandidate, OwnershipClass::Managed)
                        | (_, OwnershipClass::BorrowableReference) => {
                            (FieldOwnership::Borrowed, CaptureMode::Borrow)
                        }
                        _ => (FieldOwnership::Trivial, CaptureMode::Copy),
                    }
                };
                let physical_components = if callable_capture {
                    vec![
                        (
                            representations.builtins.function_ref,
                            FieldOwnership::Trivial,
                        ),
                        (
                            representations.builtins.managed_environment,
                            ownership.clone(),
                        ),
                    ]
                } else {
                    vec![(stored_representation, ownership.clone())]
                };
                let mut components = Vec::with_capacity(physical_components.len());
                for (source_component, (component_representation, component_ownership)) in
                    physical_components.into_iter().enumerate()
                {
                    let metadata = representations.get(component_representation).ok_or(
                        ClosurePlanError::MissingRepresentation(component_representation),
                    )?;
                    offset = align_up(offset, metadata.alignment)?;
                    let field = CaptureFieldId::from_u32(fields.len() as u32);
                    fields.push(ClosureField {
                        capture: field,
                        representation: component_representation,
                        offset,
                        ownership: component_ownership.clone(),
                    });
                    components.push(CaptureComponentPlan {
                        source_component: source_component as u16,
                        field,
                        offset,
                        representation: component_representation,
                        ownership: component_ownership,
                    });
                    offset = offset
                        .checked_add(metadata.size)
                        .ok_or(LayoutError::SizeOverflow)?;
                    layout_alignment = layout_alignment.max(metadata.alignment);
                }
                let location = components
                    .first()
                    .map(|component| CaptureLocation::EnvironmentField {
                        field: component.field,
                        offset: component.offset,
                    })
                    .unwrap_or(CaptureLocation::Elided);
                captures.push(CapturePlan {
                    binder,
                    source_component: source.input_component,
                    source_representation,
                    stored_representation,
                    mode,
                    location,
                    components,
                });
            }

            layout_alignment = layout_alignment.min(target.maximum_aggregate_alignment);
            let payload_size = align_up(offset, layout_alignment)?;
            let layout = planning.layouts.push(PhysicalClosureLayout {
                fields: fields.clone(),
                payload_size,
                payload_alignment: layout_alignment,
            });
            let actions = fields
                .iter()
                .filter_map(|field| {
                    (field.ownership == FieldOwnership::Owned).then_some(DropAction::ReleaseField {
                        field: field.capture,
                    })
                })
                .collect::<Vec<_>>();
            planning.drop_plan_by_layout[layout] = if actions.is_empty()
                && preliminary_plan.storage != EnvironmentStorageClass::RcHeap
            {
                None
            } else {
                Some(planning.drop_plans.push(DropPlan { layout, actions }))
            };
            let environment_representation = match preliminary_plan.storage {
                EnvironmentStorageClass::RcHeap => representations.builtins.managed_environment,
                EnvironmentStorageClass::StackCandidate => {
                    representations.builtins.borrowed_environment
                }
                EnvironmentStorageClass::Static | EnvironmentStorageClass::None => {
                    representations.builtins.static_environment
                }
            };
            let actual_id = planning.plans.push(ClosurePlan {
                site: preliminary_plan.site,
                owner: preliminary_plan.owner,
                helper: preliminary_plan.helper,
                callable_kind: preliminary_plan.callable_kind.clone(),
                storage: preliminary_plan.storage,
                environment_representation,
                layout,
                captures,
            });
            debug_assert_eq!(actual_id, expected_id);
        }

        finalize_helper_schemas(&mut planning)?;
        Ok((planning, binders))
    }
}

fn finalize_helper_schemas(planning: &mut ClosurePlanning) -> Result<(), ClosurePlanError> {
    for (plan_id, plan) in planning.plans.iter() {
        let layout = &planning.layouts[plan.layout];
        let mut logical_capture = 1u16;
        let mut fields = Vec::new();
        for capture in &plan.captures {
            if capture.components.is_empty() {
                continue;
            }
            for component in &capture.components {
                fields.push(EnvironmentSchemaField {
                    logical_capture,
                    binder: capture.binder,
                    source_component: component.source_component,
                    source_representation: capture.source_representation,
                    stored_representation: component.representation,
                    field: component.field,
                    offset: component.offset,
                });
            }
            logical_capture = logical_capture
                .checked_add(1)
                .expect("a closure cannot have more than u16::MAX physical captures");
        }
        let candidate = EnvironmentSchema {
            helper: plan.helper,
            payload_size: layout.payload_size,
            payload_alignment: layout.payload_alignment,
            fields,
        };
        let schema_id = if let Some(existing_id) = planning.schema_by_helper[plan.helper] {
            if planning.environment_schemas[existing_id] != candidate {
                return Err(ClosurePlanError::InconsistentHelperSchema {
                    helper: plan.helper,
                });
            }
            existing_id
        } else {
            let id = planning.environment_schemas.push(candidate);
            planning.schema_by_helper[plan.helper] = Some(id);
            id
        };
        planning.schema_by_plan[plan_id] = Some(schema_id);
    }
    Ok(())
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
        } => vec![(*outer, other), (*inner, other)],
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
    use crate::compiler::ownership::{CaptureOwnershipAction, OwnershipPlanning};
    use crate::lir::module::RepresentationTable;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};

    #[test]
    fn zst_capture_remains_logical_but_has_no_physical_field() {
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
        let site = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![BoundId::from_u32(7)],
            },
            SourceAnchor::default(),
        );
        let owner = module.definitions.push(MonoCatDefinition {
            name: "owner".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: site,
            signature: None,
            provenance: SourceAnchor::default(),
        });
        let target = TargetDataLayout::bootstrap_64();
        let representations = RepresentationTable::bootstrap(&target).unwrap();
        let preliminary = ClosurePlanner::analyze(&module).unwrap();
        let mut source_components = SecondaryMap::new();
        source_components[owner] = Some(vec![CaptureSource {
            representation: representations.builtins.zero_sized,
            input_component: 0,
            ownership: crate::lir::types::ParameterOwnership::Trivial,
        }]);
        let (planning, _) =
            ClosurePlanner::finalize(preliminary, &source_components, &representations, &target)
                .unwrap();
        let plan_id = planning.plan_by_node[site].unwrap();
        let plan = &planning.plans[plan_id];
        assert_eq!(plan.captures[0].mode, CaptureMode::Elided);
        assert_eq!(plan.captures[0].location, CaptureLocation::Elided);
        assert!(planning.layouts[plan.layout].fields.is_empty());
        assert!(
            planning
                .drop_plan(plan.layout)
                .is_some_and(|drop_plan| drop_plan.actions.is_empty())
        );
        let ownership =
            OwnershipPlanning::analyze(&planning, &representations, &module, &SecondaryMap::new());
        assert_eq!(ownership.actions(plan_id), [CaptureOwnershipAction::None]);
    }

    #[test]
    fn cat_fix_environment_does_not_capture_its_own_closure() {
        let mut graph = MonoCatGraph::new();
        let identity = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        let helper = module.definitions.push(MonoCatDefinition {
            name: "recursive.helper".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: identity,
            signature: None,
            provenance: SourceAnchor::default(),
        });
        let fix = module.graph.add_node(
            MonoCatNode::CatFix { func: helper },
            SourceAnchor::default(),
        );
        let owner = module.definitions.push(MonoCatDefinition {
            name: "recursive".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: fix,
            signature: None,
            provenance: SourceAnchor::default(),
        });

        let target = TargetDataLayout::bootstrap_64();
        let representations = RepresentationTable::bootstrap(&target).unwrap();
        let preliminary = ClosurePlanner::analyze(&module).unwrap();
        let preliminary_plan =
            &preliminary.plans[preliminary.plan_by_node[fix].expect("CatFix closure plan")];
        assert_eq!(preliminary_plan.storage, EnvironmentStorageClass::RcHeap);
        assert!(preliminary_plan.binders.is_empty());

        let mut source_components = SecondaryMap::new();
        source_components[owner] = Some(vec![CaptureSource {
            representation: representations.builtins.managed_environment,
            input_component: 0,
            ownership: crate::lir::types::ParameterOwnership::Consumed,
        }]);
        let (planning, _) =
            ClosurePlanner::finalize(preliminary, &source_components, &representations, &target)
                .unwrap();
        let plan = &planning.plans[planning.plan_by_node[fix].unwrap()];
        assert!(plan.captures.is_empty());
        assert!(planning.layouts[plan.layout].fields.is_empty());
        assert_eq!(planning.layouts[plan.layout].payload_size, 0);
        assert!(
            planning
                .drop_plan(plan.layout)
                .is_some_and(|drop_plan| drop_plan.actions.is_empty())
        );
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
        let target = TargetDataLayout::bootstrap_64();
        let representations = RepresentationTable::bootstrap(&target).unwrap();
        let preliminary = ClosurePlanner::analyze(&module).unwrap();
        let mut source_components = SecondaryMap::new();
        source_components[caller] = Some(vec![CaptureSource {
            representation: representations.builtins.machine_i64,
            input_component: 0,
            ownership: crate::lir::types::ParameterOwnership::Trivial,
        }]);
        let (planning, _) =
            ClosurePlanner::finalize(preliminary, &source_components, &representations, &target)
                .unwrap();
        let direct_plan = &planning.plans[planning.plan_by_node[direct_site].unwrap()];
        let escaping_plan = &planning.plans[planning.plan_by_node[escaping_site].unwrap()];
        assert_eq!(direct_plan.storage, EnvironmentStorageClass::StackCandidate);
        assert_eq!(escaping_plan.storage, EnvironmentStorageClass::RcHeap);
        assert_eq!(
            planning.schema_by_plan[planning.plan_by_node[direct_site].unwrap()],
            planning.schema_by_plan[planning.plan_by_node[escaping_site].unwrap()]
        );
        assert!(planning.stack_slot(caller, direct_plan.site).is_some());
        assert_eq!(planning.layouts[direct_plan.layout].fields[0].offset, 0);
    }
}
