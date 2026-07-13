use crate::pcg::arena::{CatGraph, MonoCatGraph, SourceAnchor};
use crate::pcg::cat_node::CatNode;
use crate::pcg::ids::{CatId, DefId, MonoCatId};
use crate::pcg::module::{MonoCatDefinition, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::structure_graph::StructureGraph;
use anyhow::{Result, anyhow};
use cranelift_entity::PrimaryMap;
use std::collections::{HashMap, VecDeque};

pub struct Monomorphizer {
    node_map: HashMap<CatId, MonoCatId>,
    worklist: VecDeque<CatId>,
}

impl Monomorphizer {
    pub fn new() -> Self {
        Self {
            node_map: HashMap::new(),
            worklist: VecDeque::new(),
        }
    }

    pub fn monomorphize(
        &mut self,
        cat_graph: &CatGraph,
        structures: &mut StructureGraph,
    ) -> Result<MonoCatModule> {
        let mut mono_graph = MonoCatGraph::new_with_capacity(cat_graph.node_count());
        let mut definitions = PrimaryMap::new();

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
                let name = cat_graph.names.get(root_id).cloned().unwrap_or_else(|| format!("fn_{}", root_id.as_u32()));
                let def_id = definitions.push(MonoCatDefinition {
                    name,
                    root: mono_id,
                    signature: None,
                    provenance: crate::pcg::arena::SourceAnchor::default(),
                });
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
            let mono_node = self.translate_node(cat_graph, &mut mono_graph, cat_node, &mut definitions)?;

            if let Some(slot) = mono_graph.get_node_mut(mono_id) {
                *slot = mono_node;
            }
            mono_graph.provenance[mono_id] = anchor;
        }

        let mut module = MonoCatModule::new(mono_graph);
        module.definitions = definitions;

        Ok(module)
    }

    fn resolve_id(
        &mut self,
        mono_graph: &mut MonoCatGraph,
        cat_graph: &CatGraph,
        id: CatId,
        definitions: &mut PrimaryMap<DefId, MonoCatDefinition>,
    ) -> MonoCatId {
        if let Some(&mono_id) = self.node_map.get(&id) {
            return mono_id;
        }

        let anchor = cat_graph.provenance[id].clone();
        let mono_id = mono_graph.add_node(MonoCatNode::CatIdentity, anchor);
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
                let outer_node = cat_graph.get_node(*outer).unwrap();
                let inner_node = cat_graph.get_node(*inner).unwrap();

                if let CatNode::Eval = outer_node {
                    if let CatNode::Fanout { left, right } = inner_node {
                        let l = self.resolve_id(mono_graph, cat_graph, *left, definitions);
                        let r = self.resolve_id(mono_graph, cat_graph, *right, definitions);
                        return Ok(MonoCatNode::CatEval { closure: l, args: r });
                    }
                }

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

            CatNode::Primitive { name, arity } => MonoCatNode::CatPrimitive {
                name: name.clone(),
                arity: *arity,
            },

            CatNode::Constant(val) => MonoCatNode::CatConstant(val.clone()),

            CatNode::If { cond, then_branch, else_branch } => MonoCatNode::CatIf {
                cond: self.resolve_id(mono_graph, cat_graph, *cond, definitions),
                then_branch: self.resolve_id(mono_graph, cat_graph, *then_branch, definitions),
                else_branch: self.resolve_id(mono_graph, cat_graph, *else_branch, definitions),
            },

            CatNode::Curry { func } => {
                let f = self.resolve_id(mono_graph, cat_graph, *func, definitions);
                let sig = cat_graph.get_signature(*func).unwrap();
                let def_id = definitions.push(MonoCatDefinition {
                    name: format!("closure_{}", func.as_u32()),
                    root: f,
                    signature: Some(crate::lir::types::ConcreteMorphismSignature {
                        source: sig.source,
                        target: sig.target,
                    }),
                    provenance: crate::pcg::arena::SourceAnchor::Synthetic,
                });
                MonoCatNode::CatCurry { func: def_id }
            }

            CatNode::Uncurry { func } => {
                let f = self.resolve_id(mono_graph, cat_graph, *func, definitions);
                let sig = cat_graph.get_signature(*func).unwrap();
                let def_id = definitions.push(MonoCatDefinition {
                    name: format!("uncurry_closure_{}", func.as_u32()),
                    root: f,
                    signature: Some(crate::lir::types::ConcreteMorphismSignature {
                        source: sig.source,
                        target: sig.target,
                    }),
                    provenance: crate::pcg::arena::SourceAnchor::Synthetic,
                });
                MonoCatNode::CatUncurry { func: def_id }
            }

            CatNode::Eval => {
                // Eval needs to be translated contextually into an application.
                // In the monomorphized graph, we'll keep it simple for now as Eval.
                MonoCatNode::CatEval {
                    closure: MonoCatId::from_u32(0),
                    args: MonoCatId::from_u32(0),
                } // TODO properly lower eval
            }

            CatNode::Fix { func } => {
                let f = self.resolve_id(mono_graph, cat_graph, *func, definitions);
                let sig = cat_graph.get_signature(*func).unwrap();
                let def_id = definitions.push(MonoCatDefinition {
                    name: format!("fix_{}", func.as_u32()),
                    root: f,
                    signature: Some(crate::lir::types::ConcreteMorphismSignature {
                        source: sig.source,
                        target: sig.target,
                    }),
                    provenance: crate::pcg::arena::SourceAnchor::Synthetic,
                });
                MonoCatNode::CatFix { func: def_id }
            }

            CatNode::Iterate { step } => {
                let s = self.resolve_id(mono_graph, cat_graph, *step, definitions);
                MonoCatNode::CatIterate { step: s }
            }

            _ => {
                return Err(anyhow!(
                    "Unsupported node type encountered during monomorphization: {:?}",
                    node
                ));
            }
        };

        Ok(mono_node)
    }
}
