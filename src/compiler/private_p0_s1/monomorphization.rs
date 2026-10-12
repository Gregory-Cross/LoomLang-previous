//! Private monomorphization of the real private Cat producer.
use super::categorical_graph::PrivateP0CategoricalGraph as CatGraph;
use super::monomorphic_graph::{
    PrivateDefinitionKind as DefinitionKind, PrivateMonoDefinition as MonoCatDefinition,
    PrivateMonoGraph as MonoCatGraph, PrivateMonoModule as MonoCatModule,
};
use crate::pcg::primitive::PrimitiveId;
use crate::pcg::private_p0_s1::{
    PrivateP0CatId as CatId, PrivateP0CatNode as CatNode, PrivateP0CorePrimitive,
    PrivateP0MonoDefId as DefId, PrivateP0MonoId as MonoCatId, PrivateP0MonoNode as MonoCatNode,
};
use crate::pcg::source_entry::{
    DeclaredSourceEntryV1, DeclaredSourceStageV1, GeneratedLetBindingV1, NestedClosureLayerV1,
    SourceApplicationV1, SourceEntryRealizationV1, SourceTailTransferV1,
};
use crate::pcg::source_identity::{SourceExecutableDefinitionOriginV1, SourceIdentityError};
use anyhow::{Result, anyhow};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::{HashMap, VecDeque};

pub struct PrivateMonomorphizer {
    node_map: HashMap<CatId, MonoCatId>,
    root_definitions: HashMap<CatId, DefId>,
    worklist: VecDeque<CatId>,
}

impl PrivateMonomorphizer {
    pub fn new() -> Self {
        Self {
            node_map: HashMap::new(),
            root_definitions: HashMap::new(),
            worklist: VecDeque::new(),
        }
    }

    pub fn monomorphize(
        &mut self,
        cat_graph: &CatGraph,
    ) -> Result<(MonoCatModule, HashMap<CatId, MonoCatId>)> {
        self.node_map.clear();
        self.root_definitions.clear();
        self.worklist.clear();
        let mut mono_graph = MonoCatGraph::new_with_capacity(cat_graph.node_count());
        let mut definitions = PrimaryMap::new();
        let mut source_definition_origins = SecondaryMap::new();
        let mut root_definitions = Vec::new();

        for &root_id in &cat_graph.roots {
            if !self.node_map.contains_key(&root_id) {
                let placeholder_anchor = cat_graph.provenance[root_id].clone();
                let mono_id =
                    mono_graph.add_node(MonoCatNode::Identity, placeholder_anchor.clone());
                self.node_map.insert(root_id, mono_id);
                mono_graph.mark_as_root(mono_id);
                self.worklist.push_back(root_id);

                // Signatures will be assigned by test fixtures or real semantic analysis.
                // For now we leave them unassigned, and they MUST be populated before Representation Classification.
                let name = cat_graph
                    .names
                    .get(root_id)
                    .cloned()
                    .unwrap_or_else(|| format!("fn_{}", root_id.as_u32()));
                let def_id = definitions.push(MonoCatDefinition {
                    name,
                    kind: DefinitionKind::Function,
                    user_parameter_count: cat_graph.parameter_counts[root_id],
                    root: mono_id,
                    signature: None,
                    provenance: placeholder_anchor,
                });
                self.root_definitions.insert(root_id, def_id);
                root_definitions.push((def_id, mono_id));
                if let Some(bound) = cat_graph.source_root_authorities.get(&root_id).cloned() {
                    source_definition_origins[def_id] =
                        Some(SourceExecutableDefinitionOriginV1::monomorphic(bound)?);
                } else if cat_graph.source_authority_required_roots.contains(&root_id) {
                    return Err(SourceIdentityError::MissingSourceRootAuthority.into());
                }
            }
        }

        while let Some(cat_id) = self.worklist.pop_back() {
            let mono_id = *self
                .node_map
                .get(&cat_id)
                .ok_or_else(|| anyhow!("Worklist item {:?} has no mapped MonoCatId", cat_id))?;

            let cat_node = cat_graph
                .get_node(cat_id)
                .ok_or_else(|| anyhow!("Node {:?} not found in CatGraph", cat_id))?;

            let anchor = cat_graph.provenance[cat_id].clone();
            let mono_node =
                self.translate_node(cat_graph, &mut mono_graph, cat_node, &mut definitions)?;

            if let Some(slot) = mono_graph.get_node_mut(mono_id) {
                *slot = mono_node;
            }
            mono_graph.provenance[mono_id] = anchor;
            mono_graph.private_bound_origins[mono_id] = cat_graph.private_bound_origins[cat_id];
            // Roots are preallocated before resolve_id. Transport the source
            // application boundary on every translated node, including roots.
            if let Some(count) = cat_graph
                .application_argument_counts
                .get(cat_id)
                .and_then(|v| *v)
            {
                mono_graph.set_application_argument_count(mono_id, count);
            }
        }

        for (definition, root) in root_definitions {
            if matches!(
                mono_graph.get_node(root),
                Some(MonoCatNode::Curry { .. } | MonoCatNode::Fix { .. })
            ) {
                definitions[definition].kind = DefinitionKind::GlobalInitializer;
            }
        }

        let mut module = MonoCatModule::new(mono_graph);
        module.definitions = definitions;
        module.source_identity_context = cat_graph.source_identity_context.clone();
        module.source_definition_origins = source_definition_origins;
        module.source_definition_authority_required = cat_graph
            .source_authority_required_roots
            .iter()
            .filter_map(|root| self.root_definitions.get(root).copied())
            .collect();
        for (reference, target_root) in cat_graph.static_definition_roots.iter() {
            let Some(target_root) = target_root else {
                continue;
            };
            let Some(reference) = self.node_map.get(&reference).copied() else {
                // Categorical elaboration may create a discarded intermediate
                // while constructing an equivalent product application. Only
                // reachable nodes enter MonoCat authority.
                continue;
            };
            let target = self
                .root_definitions
                .get(target_root)
                .copied()
                .ok_or_else(|| {
                    anyhow!(
                        "static declaration root {:?} has no definition",
                        target_root
                    )
                })?;
            module.static_definition_targets[reference] = Some(target);
        }
        for ((site, binder), authority) in &cat_graph.capture_source_authorities {
            if let Some(site) = self.node_map.get(site).copied() {
                module
                    .capture_source_authorities
                    .insert((site, *binder), *authority);
            }
        }
        for (site, recursive) in cat_graph.recursive_callable_sites.iter() {
            if *recursive && let Some(site) = self.node_map.get(&site).copied() {
                module.recursive_callable_sites[site] = true;
            }
        }

        for ((site, binder), path) in &cat_graph.capture_source_paths {
            if let Some(site) = self.node_map.get(site).copied() {
                module
                    .capture_source_paths
                    .insert((site, *binder), path.clone());
            }
        }

        self.transport_source_entries(cat_graph, &mut module)?;

        Ok((module, std::mem::take(&mut self.node_map)))
    }

    fn transport_source_entries(
        &self,
        cat_graph: &CatGraph,
        module: &mut MonoCatModule,
    ) -> Result<()> {
        let node = |id: CatId| {
            self.node_map
                .get(&id)
                .copied()
                .ok_or_else(|| anyhow!("selected source association has unmapped CatId {:?}", id))
        };
        let nodes = |ids: &[CatId]| -> Result<Box<[MonoCatId]>> {
            ids.iter().map(|id| node(*id)).collect()
        };
        let definition = |id: CatId| {
            self.root_definitions
                .get(&id)
                .copied()
                .ok_or_else(|| anyhow!("selected source root {:?} has no exact definition", id))
        };

        for (root, binder) in &cat_graph.source_root_binders {
            module
                .source_root_binders
                .insert(definition(*root)?, *binder);
        }
        for (root, entry) in &cat_graph.source_entries {
            if *root != entry.root {
                return Err(anyhow!("selected source entry root/key mismatch"));
            }
            let mut stages = Vec::new();
            for stage in &entry.stages {
                if !matches!(
                    cat_graph.get_node(stage.construction),
                    Some(CatNode::Curry { func, .. }) if *func == stage.helper
                ) {
                    return Err(anyhow!("selected source stage is not its exact Cat Curry"));
                }
                let construction = node(stage.construction)?;
                let Some(MonoCatNode::Curry { func, .. }) = module.graph.get_node(construction)
                else {
                    return Err(anyhow!(
                        "selected source stage did not become MonoCat Curry"
                    ));
                };
                let helper = *func;
                if module.definitions[helper].root != node(stage.helper)? {
                    return Err(anyhow!(
                        "selected source stage helper changed during transport"
                    ));
                }
                stages.push(DeclaredSourceStageV1 {
                    construction,
                    helper,
                    applied_parameters: stage.applied_parameters.clone(),
                });
            }
            module.source_entries.insert(
                definition(*root)?,
                DeclaredSourceEntryV1 {
                    source_binder: entry.source_binder,
                    parameter_binders: entry.parameter_binders.clone(),
                    root: node(entry.root)?,
                    realization: entry.realization,
                    stages: stages.into_boxed_slice(),
                },
            );
        }
        for (reference, target) in &cat_graph.source_entry_references {
            let reference = node(*reference)?;
            let target = definition(*target)?;
            if module.static_definition_targets[reference] != Some(target) {
                return Err(anyhow!(
                    "selected source reference lost its exact static target"
                ));
            }
            module.source_entry_references.insert(reference, target);
        }
        for application in &cat_graph.source_applications {
            module.source_applications.push(SourceApplicationV1 {
                source_owner: application.source_owner,
                source: application.source,
                reference: node(application.reference)?,
                actuals: nodes(&application.actuals)?,
                stage_calls: nodes(&application.stage_calls)?,
            });
        }
        for binding in &cat_graph.generated_let_bindings {
            module.generated_let_bindings.push(GeneratedLetBindingV1 {
                source_owner: binding.source_owner,
                source: binding.source,
                occurrence: binding.occurrence,
                binder: binding.binder,
                value: node(binding.value)?,
                construction: node(binding.construction)?,
                invocation: node(binding.invocation)?,
                parameter_ordinal: binding.parameter_ordinal,
                uses: nodes(&binding.uses)?,
            });
        }
        for layer in &cat_graph.nested_closure_layers {
            if !matches!(
                cat_graph.get_node(layer.construction),
                Some(CatNode::Curry { func, .. }) if *func == layer.helper
            ) {
                return Err(anyhow!("nested source layer is not its exact Cat Curry"));
            }
            let construction = node(layer.construction)?;
            let Some(MonoCatNode::Curry { func, .. }) = module.graph.get_node(construction) else {
                return Err(anyhow!("nested source layer did not become MonoCat Curry"));
            };
            // A Cat helper can participate in more than one construction.
            // Resolve the exact helper DefId from this transported Curry.
            let helper = *func;
            let definition = module
                .definitions
                .get(helper)
                .ok_or_else(|| anyhow!("nested source layer has no exact helper definition"))?;
            if definition.kind != DefinitionKind::Closure || definition.root != node(layer.helper)?
            {
                return Err(anyhow!(
                    "nested source layer helper changed during transport"
                ));
            }
            let user_parameter_count = match layer.realization {
                SourceEntryRealizationV1::CurriedStages => 1,
                SourceEntryRealizationV1::SaturatedUnaryIterate => {
                    let Some(CatNode::Iterate {
                        state_components, ..
                    }) = cat_graph.get_node(layer.helper)
                    else {
                        return Err(anyhow!(
                            "nested Iterate layer lost its exact Iterate helper"
                        ));
                    };
                    *state_components
                }
            };
            if definition.user_parameter_count != user_parameter_count {
                return Err(anyhow!(
                    "nested source layer changed its helper parameter count"
                ));
            }
            module.nested_closure_layers.push(NestedClosureLayerV1 {
                source_owner: layer.source_owner,
                source: layer.source,
                lambda_ordinal: layer.lambda_ordinal,
                layer_ordinal: layer.layer_ordinal,
                realization: layer.realization,
                construction,
                helper,
            });
        }
        for transfer in &cat_graph.source_tail_transfers {
            module.source_tail_transfers.push(SourceTailTransferV1 {
                source_owner: transfer.source_owner,
                source: transfer.source,
                target: transfer.target,
                actuals: nodes(&transfer.actuals)?,
                transfer: node(transfer.transfer)?,
            });
        }
        Ok(())
    }

    fn resolve_id(
        &mut self,
        mono_graph: &mut MonoCatGraph,
        cat_graph: &CatGraph,
        id: CatId,
        _definitions: &mut PrimaryMap<DefId, MonoCatDefinition>,
    ) -> MonoCatId {
        if let Some(&mono_id) = self.node_map.get(&id) {
            return mono_id;
        }

        let anchor = cat_graph.provenance[id].clone();
        let mono_id = mono_graph.add_node(MonoCatNode::Identity, anchor);
        if let Some(count) = cat_graph
            .application_argument_counts
            .get(id)
            .and_then(|value| *value)
        {
            mono_graph.set_application_argument_count(mono_id, count);
        }
        self.node_map.insert(id, mono_id);
        self.worklist.push_back(id);
        mono_id
    }

    fn translate_node(
        &mut self,
        cat_graph: &CatGraph,
        mono_graph: &mut MonoCatGraph,
        node: &CatNode,
        definitions: &mut PrimaryMap<DefId, MonoCatDefinition>,
    ) -> Result<MonoCatNode> {
        let mono_node = match node {
            CatNode::Identity => MonoCatNode::Identity,

            CatNode::Compose { outer, inner } => {
                let o = self.resolve_id(mono_graph, cat_graph, *outer, definitions);
                let i = self.resolve_id(mono_graph, cat_graph, *inner, definitions);
                MonoCatNode::Compose { outer: o, inner: i }
            }

            CatNode::Fanout { left, right } => {
                let l = self.resolve_id(mono_graph, cat_graph, *left, definitions);
                let r = self.resolve_id(mono_graph, cat_graph, *right, definitions);
                MonoCatNode::Fanout { left: l, right: r }
            }

            CatNode::Fst => MonoCatNode::Fst,
            CatNode::Snd => MonoCatNode::Snd,
            CatNode::Unit => MonoCatNode::Unit,
            CatNode::Inl => MonoCatNode::Inl,
            CatNode::Inr => MonoCatNode::Inr,

            CatNode::Case { left, right } => {
                let l = self.resolve_id(mono_graph, cat_graph, *left, definitions);
                let r = self.resolve_id(mono_graph, cat_graph, *right, definitions);
                MonoCatNode::Case { left: l, right: r }
            }

            CatNode::ResolvedPrimitive { primitive, arity } => MonoCatNode::Primitive {
                primitive: *primitive,
                arity: *arity,
            },

            CatNode::Primitive { name, arity } => MonoCatNode::Primitive {
                primitive: PrivateP0CorePrimitive::from_production(
                    PrimitiveId::from_source_name(name)
                        .ok_or_else(|| anyhow!("unknown core primitive '{name}'"))?,
                )?,
                arity: *arity,
            },

            CatNode::P0 { operation, arity } => MonoCatNode::P0 {
                operation: *operation,
                arity: *arity,
            },

            CatNode::Constant(val) => MonoCatNode::Constant(val.clone()),

            CatNode::If {
                cond,
                then_branch,
                else_branch,
            } => MonoCatNode::If {
                cond: self.resolve_id(mono_graph, cat_graph, *cond, definitions),
                then_branch: self.resolve_id(mono_graph, cat_graph, *then_branch, definitions),
                else_branch: self.resolve_id(mono_graph, cat_graph, *else_branch, definitions),
            },

            CatNode::Curry { func, captures } => {
                let f = self.resolve_id(mono_graph, cat_graph, *func, definitions);
                let user_parameter_count = match cat_graph.get_node(*func) {
                    Some(CatNode::Iterate {
                        state_components, ..
                    }) => *state_components,
                    _ => 1,
                };
                let def_id = definitions.push(MonoCatDefinition {
                    name: format!("closure_{}", func.as_u32()),
                    kind: DefinitionKind::Closure,
                    user_parameter_count,
                    root: f,
                    signature: None,
                    provenance: crate::pcg::arena::SourceAnchor::Synthetic,
                });
                MonoCatNode::Curry {
                    func: def_id,
                    captures: captures.clone(),
                }
            }

            CatNode::Uncurry { func } => {
                let f = self.resolve_id(mono_graph, cat_graph, *func, definitions);
                let def_id = definitions.push(MonoCatDefinition {
                    name: format!("uncurry_closure_{}", func.as_u32()),
                    kind: DefinitionKind::Closure,
                    user_parameter_count: 1,
                    root: f,
                    signature: None,
                    provenance: crate::pcg::arena::SourceAnchor::Synthetic,
                });
                MonoCatNode::Uncurry { func: def_id }
            }

            CatNode::Eval { closure, arguments } => MonoCatNode::Eval {
                closure: self.resolve_id(mono_graph, cat_graph, *closure, definitions),
                arguments: arguments
                    .iter()
                    .map(|argument| self.resolve_id(mono_graph, cat_graph, *argument, definitions))
                    .collect(),
            },

            CatNode::Fix { func } => {
                let f = self.resolve_id(mono_graph, cat_graph, *func, definitions);
                let def_id = definitions.push(MonoCatDefinition {
                    name: format!("fix_{}", func.as_u32()),
                    kind: DefinitionKind::Closure,
                    user_parameter_count: 1,
                    root: f,
                    signature: None,
                    provenance: crate::pcg::arena::SourceAnchor::Synthetic,
                });
                MonoCatNode::Fix { func: def_id }
            }

            CatNode::CurrentClosure => MonoCatNode::CurrentClosure,

            CatNode::Iterate {
                step,
                capture_components,
                ..
            } => {
                let s = self.resolve_id(mono_graph, cat_graph, *step, definitions);
                MonoCatNode::Iterate {
                    step: s,
                    capture_components: *capture_components,
                }
            }
        };

        Ok(mono_node)
    }
}
