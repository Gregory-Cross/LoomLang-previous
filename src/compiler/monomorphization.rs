use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use crate::pcg::arena::{CatGraph, MonoCatGraph};
use crate::pcg::cat_node::CatNode;
use crate::pcg::ids::{CatId, DefId, MonoCatId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use crate::pcg::source_entry::{
    DeclaredSourceEntryV1, DeclaredSourceStageV1, GeneratedLetBindingV1, NestedCaptureBindingV1,
    NestedClosureLayerV1, SourceApplicationV1, SourceEntryRealizationV1, SourceTailTransferV1,
};
use crate::pcg::source_identity::{SourceExecutableDefinitionOriginV1, SourceIdentityError};
use crate::structure_graph::StructureGraph;
use anyhow::{Result, anyhow};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::{HashMap, VecDeque};

pub struct Monomorphizer {
    node_map: HashMap<CatId, MonoCatId>,
    root_definitions: HashMap<CatId, DefId>,
    worklist: VecDeque<CatId>,
}

impl Monomorphizer {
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
        structures: StructureGraph,
    ) -> Result<MonomorphizedMonoCatProgram> {
        // A legacy raw Cat graph can bypass source binding. Refuse only its
        // explicitly stored reserved primitive names, before creating MonoCat.
        // This never looks up a declaration by display name.
        for (id, node) in cat_graph.nodes.iter() {
            if let CatNode::Primitive { name, .. } = node {
                crate::compiler::private_p0_s1::check_legacy_primitive(
                    name,
                    cat_graph.provenance[id].clone(),
                )?;
            }
        }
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
                    mono_graph.add_node(MonoCatNode::CatIdentity, placeholder_anchor.clone());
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
                Some(MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. })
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

        self.transport_source_entries(cat_graph, &mut module)?;

        Ok(MonomorphizedMonoCatProgram::from_parts(module, structures))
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
                let Some(MonoCatNode::CatCurry { func, .. }) = module.graph.get_node(construction)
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
            let Some(MonoCatNode::CatCurry { func, .. }) = module.graph.get_node(construction)
            else {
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
        for binding in &cat_graph.nested_capture_bindings {
            if !matches!(
                cat_graph.get_node(binding.construction),
                Some(CatNode::Curry { func, .. }) if *func == binding.helper
            ) {
                return Err(anyhow!("nested capture binding is not its exact Cat Curry"));
            }
            let construction = node(binding.construction)?;
            let Some(MonoCatNode::CatCurry { func, .. }) = module.graph.get_node(construction)
            else {
                return Err(anyhow!(
                    "nested capture binding did not become MonoCat Curry"
                ));
            };
            // Resolve the exact helper DefId from this transported Curry.
            let helper = *func;
            let definition = module
                .definitions
                .get(helper)
                .ok_or_else(|| anyhow!("nested capture binding has no exact helper definition"))?;
            if definition.kind != DefinitionKind::Closure
                || definition.root != node(binding.helper)?
            {
                return Err(anyhow!(
                    "nested capture binding helper changed during transport"
                ));
            }
            // The binding Curry takes the one CurrentClosure argument.
            if definition.user_parameter_count != 1 {
                return Err(anyhow!(
                    "nested capture binding changed its helper parameter count"
                ));
            }
            module.nested_capture_bindings.push(NestedCaptureBindingV1 {
                source_owner: binding.source_owner,
                source: binding.source,
                lambda_ordinal: binding.lambda_ordinal,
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
        let mono_id = mono_graph.add_node(MonoCatNode::CatIdentity, anchor);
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
            CatNode::Identity => MonoCatNode::CatIdentity,

            CatNode::Compose { outer, inner } => {
                let o = self.resolve_id(mono_graph, cat_graph, *outer, definitions);
                let i = self.resolve_id(mono_graph, cat_graph, *inner, definitions);
                MonoCatNode::CatCompose { outer: o, inner: i }
            }

            CatNode::Fanout { left, right } => {
                let l = self.resolve_id(mono_graph, cat_graph, *left, definitions);
                let r = self.resolve_id(mono_graph, cat_graph, *right, definitions);
                MonoCatNode::CatFanout { left: l, right: r }
            }

            CatNode::Fst => MonoCatNode::CatFst,
            CatNode::Snd => MonoCatNode::CatSnd,
            CatNode::Unit => MonoCatNode::CatUnit,
            CatNode::Inl => MonoCatNode::CatInl,
            CatNode::Inr => MonoCatNode::CatInr,

            CatNode::Case { left, right } => {
                let l = self.resolve_id(mono_graph, cat_graph, *left, definitions);
                let r = self.resolve_id(mono_graph, cat_graph, *right, definitions);
                MonoCatNode::CatCase { left: l, right: r }
            }

            CatNode::ResolvedPrimitive { primitive, arity } => MonoCatNode::CatPrimitive {
                primitive: *primitive,
                arity: *arity,
            },

            CatNode::Primitive { name, arity } => MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::from_source_name(name)
                    .ok_or_else(|| anyhow!("unknown primitive '{name}'"))?,
                arity: *arity,
            },

            CatNode::Constant(val) => MonoCatNode::CatConstant(val.clone()),

            CatNode::If {
                cond,
                then_branch,
                else_branch,
            } => MonoCatNode::CatIf {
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
                MonoCatNode::CatCurry {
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
                MonoCatNode::CatUncurry { func: def_id }
            }

            CatNode::Eval { closure, arguments } => MonoCatNode::CatEval {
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
                MonoCatNode::CatFix { func: def_id }
            }

            CatNode::CurrentClosure => MonoCatNode::CatCurrentClosure,

            CatNode::Iterate {
                step,
                capture_components,
                ..
            } => {
                let s = self.resolve_id(mono_graph, cat_graph, *step, definitions);
                MonoCatNode::CatIterate {
                    step: s,
                    capture_components: *capture_components,
                }
            }
        };

        Ok(mono_node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::SourceAnchor;

    #[test]
    fn ei80_root_application_retains_issued_argument_count() {
        let mut graph = CatGraph::new();
        let closure = add(&mut graph, CatNode::Constant("f".into()));
        let argument = add(&mut graph, CatNode::Constant("8".into()));
        let root = add(
            &mut graph,
            CatNode::Eval {
                closure,
                arguments: smallvec::smallvec![argument],
            },
        );
        graph.application_argument_counts[root] = Some(1);
        graph.mark_as_root(root);
        let program = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .unwrap();
        let module = program.module();
        let root = module.definitions.values().next().unwrap().root;
        assert_eq!(module.graph.application_argument_counts[root], Some(1));
        assert!(
            matches!(module.graph.get_node(root), Some(MonoCatNode::CatEval { arguments, .. }) if arguments.len()==1)
        );
    }

    fn add(graph: &mut CatGraph, node: CatNode) -> CatId {
        graph.add_node(node, SourceAnchor::default())
    }

    #[test]
    fn typed_primitive_arity_is_preserved_for_downstream_rejection() {
        use crate::compiler::effect_audit::{EffectAudit, LocalOperationalFactError};

        for arity in [0, 1, 2, 3] {
            let mut graph = CatGraph::new();
            let root = add(
                &mut graph,
                CatNode::ResolvedPrimitive {
                    primitive: PrimitiveId::I64AddChecked,
                    arity,
                },
            );
            graph.mark_as_root(root);
            let program = Monomorphizer::new()
                .monomorphize(&graph, StructureGraph::new())
                .expect("monomorphization must not normalize or reject supplied arity");
            let module = program.module();
            let actual = &module.graph.nodes[module.graph.roots[0]];
            assert_eq!(
                actual,
                &MonoCatNode::CatPrimitive {
                    primitive: PrimitiveId::I64AddChecked,
                    arity,
                }
            );
            if arity == 2 {
                assert!(EffectAudit::local_facts(actual).is_ok());
            } else {
                assert_eq!(
                    EffectAudit::local_facts(actual),
                    Err(LocalOperationalFactError::PrimitiveArityMismatch {
                        primitive: PrimitiveId::I64AddChecked,
                        expected: 2,
                        actual: arity,
                    })
                );
            }
        }
    }

    #[test]
    fn legacy_unknown_primitive_is_rejected_only_when_reachable() {
        let mut graph = CatGraph::new();
        let known = add(
            &mut graph,
            CatNode::Primitive {
                name: "add".into(),
                arity: 1,
            },
        );
        let unknown = add(
            &mut graph,
            CatNode::Primitive {
                name: "legacy_unknown".into(),
                arity: 3,
            },
        );
        graph.mark_as_root(known);
        let program = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .unwrap();
        let module = program.module();
        assert_eq!(
            module.graph.get_node(module.graph.roots[0]),
            Some(&MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: 1,
            })
        );
        graph.mark_as_root(unknown);
        let error = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .err()
            .expect("reachable unknown legacy primitive must fail");
        assert_eq!(error.to_string(), "unknown primitive 'legacy_unknown'");
    }

    #[test]
    fn product_argument_is_one_application_but_curried_arguments_are_two() {
        let mut graph = CatGraph::new();

        // Equivalent shape to apply{pair_function, pair{1, 2}}: the pair
        // morphism has two physical components but occupies one argument slot.
        let pair_function = add(&mut graph, CatNode::Constant("pair_function".into()));
        let one = add(&mut graph, CatNode::Constant("1".into()));
        let two = add(&mut graph, CatNode::Constant("2".into()));
        let pair = add(
            &mut graph,
            CatNode::Fanout {
                left: one,
                right: two,
            },
        );
        let product_application = add(
            &mut graph,
            CatNode::Eval {
                closure: pair_function,
                arguments: smallvec::smallvec![pair],
            },
        );
        graph.names[product_application] = "product_application".into();
        graph.mark_as_root(product_application);

        // Equivalent shape to apply{apply{curried_function, 1}, 2}.
        let curried_function = add(&mut graph, CatNode::Constant("curried_function".into()));
        let first_application = add(
            &mut graph,
            CatNode::Eval {
                closure: curried_function,
                arguments: smallvec::smallvec![one],
            },
        );
        let second_application = add(
            &mut graph,
            CatNode::Eval {
                closure: first_application,
                arguments: smallvec::smallvec![two],
            },
        );
        graph.names[second_application] = "curried_application".into();
        graph.mark_as_root(second_application);

        let program = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .unwrap();
        let module = program.module();

        let product_root = module
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == "product_application")
            .map(|(_, definition)| definition.root)
            .unwrap();
        let MonoCatNode::CatEval {
            arguments: product_arguments,
            ..
        } = &module.graph.nodes[product_root]
        else {
            panic!("product call did not remain an evaluation")
        };
        assert_eq!(product_arguments.len(), 1);
        assert!(matches!(
            module.graph.nodes[product_arguments[0]],
            MonoCatNode::CatFanout { .. }
        ));

        let curried_root = module
            .definitions
            .iter()
            .find(|(_, definition)| definition.name == "curried_application")
            .map(|(_, definition)| definition.root)
            .unwrap();
        let MonoCatNode::CatEval {
            closure,
            arguments: second_arguments,
        } = &module.graph.nodes[curried_root]
        else {
            panic!("outer curried call did not remain an evaluation")
        };
        assert_eq!(second_arguments.len(), 1);
        let MonoCatNode::CatEval {
            arguments: first_arguments,
            ..
        } = &module.graph.nodes[*closure]
        else {
            panic!("inner curried call was flattened away")
        };
        assert_eq!(first_arguments.len(), 1);
    }

    #[test]
    fn helper_definitions_are_unclassified_until_semantic_derivation() {
        let mut graph = CatGraph::new();
        let body = add(&mut graph, CatNode::Identity);
        let curry = add(
            &mut graph,
            CatNode::Curry {
                func: body,
                captures: smallvec::smallvec![],
            },
        );
        let fix = add(&mut graph, CatNode::Fix { func: body });
        for (name, root) in [("curry", curry), ("fix", fix)] {
            graph.names[root] = name.into();
            graph.mark_as_root(root);
        }

        let program = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .unwrap();
        let module = program.module();

        assert!(
            module
                .definitions
                .values()
                .all(|definition| definition.signature.is_none())
        );
        assert!(module.graph.nodes.keys().all(|node| {
            module
                .node_signatures
                .get(node)
                .and_then(Option::as_ref)
                .is_none()
        }));
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(program)
                .unwrap();
        assert!(crate::compiler::semantic_signature::derive(erased).is_err());
    }

    #[test]
    fn semantic_derivation_is_the_concrete_signature_authority() {
        let mut graph = CatGraph::new();
        let root = add(&mut graph, CatNode::Constant("42".into()));
        graph.names[root] = "answer".into();
        graph.mark_as_root(root);

        let program = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .unwrap();
        let module = program.module();
        assert!(
            module
                .definitions
                .values()
                .all(|definition| definition.signature.is_none())
        );

        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(program)
                .unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        let module = typed.module();

        assert!(
            module
                .definitions
                .values()
                .all(|definition| definition.signature.is_some())
        );
        assert!(
            module
                .graph
                .nodes
                .keys()
                .all(|node| module.node_signatures[node].is_some())
        );
    }

    #[test]
    fn unconstrained_identity_remains_rejected_after_monomorphization() {
        let mut graph = CatGraph::new();
        let root = add(&mut graph, CatNode::Identity);
        graph.names[root] = "identity".into();
        graph.parameter_counts[root] = 1;
        graph.mark_as_root(root);

        let program = Monomorphizer::new()
            .monomorphize(&graph, StructureGraph::new())
            .unwrap();
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(program)
                .unwrap();
        let error = crate::compiler::semantic_signature::derive(erased)
            .expect_err("unconstrained identity must not receive a fabricated scalar signature");
        assert!(
            error
                .to_string()
                .contains("cannot derive an exact semantic type")
        );
    }
}
