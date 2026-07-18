use crate::pcg::arena::{BoundGraph, CatGraph, SourceAnchor};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::cat_node::{CatNode, MorphismSignature};
use crate::pcg::ids::StructureId;
use crate::pcg::ids::{BoundId, CatId};
use crate::pcg::types::Intrinsic;
use anyhow::{Result, anyhow};
use cranelift_entity::{EntityRef, SecondaryMap};
use smallvec::SmallVec;

#[derive(Debug, Clone)]
pub enum ProjectionStep {
    Fst,
    Snd,
}

#[derive(Debug, Clone)]
pub struct ProjectionPath {
    pub steps: SmallVec<[ProjectionStep; 4]>,
}

#[derive(Debug, Clone)]
pub struct BinderEnvironment {
    pub order: Vec<BoundId>,
    pub projections: SecondaryMap<BoundId, Option<ProjectionPath>>,
}

impl BinderEnvironment {
    pub fn new() -> Self {
        Self {
            order: Vec::new(),
            projections: SecondaryMap::new(),
        }
    }

    pub fn insert(&mut self, id: BoundId, path: ProjectionPath) {
        if self.projections[id].is_none() {
            self.order.push(id);
        }
        self.projections[id] = Some(path);
    }

    pub fn get(&self, id: &BoundId) -> Option<&ProjectionPath> {
        self.projections[*id].as_ref()
    }

    // Removed values_mut, caller will iterate directly.
}

pub fn elaborate(graph: &BoundGraph) -> Result<CatGraph> {
    let capacity = graph.node_count() * 2;
    let mut out = CatGraph::new_with_capacity(capacity);

    let mut ctx = ElabCtx {
        src: graph,
        out: &mut out,
    };

    let env = BinderEnvironment::new();
    let old_roots = graph.roots.clone();
    for &root_id in &old_roots {
        let new_root = ctx.abstract_node(root_id, &env)?;
        ctx.out.mark_as_root(new_root);
        if let Some(crate::pcg::bound_node::BoundNode::Lambda {
            name: Some(n),
            params,
            ..
        }) = ctx.src.get_node(root_id)
        {
            ctx.out.names[new_root] = n.clone();
            ctx.out.parameter_counts[new_root] = params.len() as u16;
        }
    }

    Ok(out)
}

struct ElabCtx<'a> {
    src: &'a BoundGraph,
    out: &'a mut CatGraph,
}

impl<'a> ElabCtx<'a> {
    fn dummy_sig() -> MorphismSignature {
        MorphismSignature {
            source: StructureId::new(0),
            target: StructureId::new(0),
        }
    }

    fn add_cat(&mut self, node: CatNode, anchor: SourceAnchor) -> CatId {
        self.out.add_node(node, Self::dummy_sig(), anchor)
    }

    fn abstract_node(&mut self, node_id: BoundId, env: &BinderEnvironment) -> Result<CatId> {
        self.abstract_node_with_tail(node_id, env, None, None)
    }

    fn abstract_node_with_tail(
        &mut self,
        node_id: BoundId,
        env: &BinderEnvironment,
        tail_context: Option<BoundId>,
        recursive_context: Option<BoundId>,
    ) -> Result<CatId> {
        let anchor = self.src.provenance[node_id].clone();
        let node = self
            .src
            .get_node(node_id)
            .ok_or_else(|| anyhow!("Node {:?} not found during elaboration", node_id))?
            .clone();

        match node {
            BoundNode::Lambda {
                name,
                params,
                body,
                is_recursive,
                is_tail_recursive,
                ..
            } => {
                let current_recursive = (is_recursive && name.is_some()).then_some(node_id);
                if params.is_empty() {
                    return self.abstract_node_with_tail(
                        body,
                        env,
                        tail_context,
                        current_recursive,
                    );
                }

                let mut current_env = env.clone();

                for &param in &params {
                    for &id in &current_env.order {
                        if let Some(path) = current_env.projections[id].as_mut() {
                            path.steps.insert(0, ProjectionStep::Fst);
                        }
                    }

                    current_env.insert(
                        param,
                        ProjectionPath {
                            steps: smallvec::smallvec![ProjectionStep::Snd],
                        },
                    );
                }

                let target_tail_id = if is_tail_recursive {
                    Some(node_id)
                } else {
                    None
                };
                let abs_body = self.abstract_node_with_tail(
                    body,
                    &current_env,
                    target_tail_id,
                    current_recursive,
                )?;
                if is_recursive && name.is_some() && is_tail_recursive {
                    // Materialize Curry(Iterate(step)): the hidden closure
                    // environment remains constant while the complete user
                    // parameter tuple is loop state.
                    let iterate = self.add_cat(
                        CatNode::Iterate {
                            step: abs_body,
                            capture_components: 1,
                            state_components: params.len() as u16,
                        },
                        anchor.clone(),
                    );
                    return Ok(self.add_cat(
                        CatNode::Curry {
                            func: iterate,
                            captures: env.order.iter().copied().collect(),
                        },
                        anchor,
                    ));
                }

                // Currying proceeds from the final parameter outward. The
                // inner helper captures the outer lexical context plus every
                // already-applied parameter; each wrapping curry removes one
                // more parameter. This preserves deterministic lexical order.
                let mut curry_captures = current_env.order.clone();
                curry_captures.pop();
                let mut result = self.add_cat(
                    CatNode::Curry {
                        func: abs_body,
                        captures: curry_captures.iter().copied().collect(),
                    },
                    anchor.clone(),
                );

                if params.len() > 1 {
                    for _ in 1..params.len() {
                        curry_captures.pop();
                        result = self.add_cat(
                            CatNode::Curry {
                                func: result,
                                captures: curry_captures.iter().copied().collect(),
                            },
                            anchor.clone(),
                        );
                    }
                }

                if tail_context.is_some() {
                    let inr = self.add_cat(CatNode::Inr, anchor.clone());
                    Ok(self.add_cat(
                        CatNode::Compose {
                            outer: inr,
                            inner: result,
                        },
                        anchor,
                    ))
                } else {
                    Ok(result)
                }
            }

            BoundNode::Variable(binder_id) => {
                let mut res = if recursive_context == Some(binder_id) {
                    self.add_cat(CatNode::CurrentClosure, anchor.clone())
                } else if let Some(path) = env.get(&binder_id) {
                    if path.steps.is_empty() {
                        self.add_cat(CatNode::Identity, anchor.clone())
                    } else {
                        let mut current = None;
                        for step in &path.steps {
                            let step_node = match step {
                                ProjectionStep::Fst => self.add_cat(CatNode::Fst, anchor.clone()),
                                ProjectionStep::Snd => self.add_cat(CatNode::Snd, anchor.clone()),
                            };
                            current = match current {
                                None => Some(step_node),
                                Some(inner) => Some(self.add_cat(
                                    CatNode::Compose {
                                        outer: step_node,
                                        inner,
                                    },
                                    anchor.clone(),
                                )),
                            };
                        }
                        current.unwrap()
                    }
                } else {
                    let name = match self.src.get_node(binder_id) {
                        Some(BoundNode::Binder(name)) => Some(name.clone()),
                        Some(BoundNode::Lambda {
                            name: Some(name), ..
                        }) => Some(name.clone()),
                        _ => None,
                    };
                    if let Some(name) = name {
                        self.add_cat(CatNode::Constant(name), anchor.clone())
                    } else {
                        self.add_cat(CatNode::Identity, anchor.clone())
                    }
                };

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Binder(name) => {
                let mut res = self.add_cat(CatNode::Constant(name), anchor.clone());
                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::HIR(intrinsic) => {
                let mut res = if matches!(intrinsic, Intrinsic::Inl) {
                    self.add_cat(CatNode::Inl, anchor.clone())
                } else if matches!(intrinsic, Intrinsic::Inr) {
                    self.add_cat(CatNode::Inr, anchor.clone())
                } else {
                    let (name, arity) = intrinsic_info(&intrinsic);
                    self.add_cat(CatNode::Primitive { name, arity }, anchor.clone())
                };

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Structure { head, body, .. } => {
                if let Some(target_id) = tail_context {
                    if let Some(BoundNode::Variable(v_id)) = self.src.get_node(head) {
                        if *v_id == target_id {
                            let arg_eval = if body.is_empty() {
                                self.add_cat(CatNode::Unit, anchor.clone())
                            } else if body.len() == 1 {
                                self.abstract_node_with_tail(body[0], env, None, recursive_context)?
                            } else {
                                let last_idx = body.len() - 1;
                                let mut current_product = self.abstract_node_with_tail(
                                    body[last_idx],
                                    env,
                                    None,
                                    recursive_context,
                                )?;
                                for i in (0..last_idx).rev() {
                                    let left = self.abstract_node_with_tail(
                                        body[i],
                                        env,
                                        None,
                                        recursive_context,
                                    )?;
                                    current_product = self.add_cat(
                                        CatNode::Fanout {
                                            left,
                                            right: current_product,
                                        },
                                        anchor.clone(),
                                    );
                                }
                                current_product
                            };
                            let inr = self.add_cat(CatNode::Inr, anchor.clone());
                            return Ok(self.add_cat(
                                CatNode::Compose {
                                    outer: inr,
                                    inner: arg_eval,
                                },
                                anchor,
                            ));
                        }
                    }
                }

                let abs_head = self.abstract_node_with_tail(head, env, None, recursive_context)?;
                let is_primitive = matches!(self.src.get_node(head), Some(BoundNode::HIR(_)));

                let mut res = if body.is_empty() {
                    let unit = self.add_cat(CatNode::Unit, anchor.clone());
                    if is_primitive {
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: unit,
                            },
                            anchor.clone(),
                        )
                    } else {
                        if let CatNode::Constant(name) = self.out.get_node(abs_head).unwrap() {
                            if name.is_empty() {
                                return Ok(unit);
                            }
                        }
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments: SmallVec::new(),
                            },
                            anchor.clone(),
                        )
                    }
                } else if body.len() == 1 {
                    let abs_arg =
                        self.abstract_node_with_tail(body[0], env, None, recursive_context)?;
                    if is_primitive {
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: abs_arg,
                            },
                            anchor.clone(),
                        )
                    } else {
                        if let CatNode::Constant(name) = self.out.get_node(abs_head).unwrap() {
                            if name.is_empty() {
                                return Ok(abs_arg);
                            }
                        }
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments: smallvec::smallvec![abs_arg],
                            },
                            anchor.clone(),
                        )
                    }
                } else {
                    let last_idx = body.len() - 1;
                    let mut current_product =
                        self.abstract_node_with_tail(body[last_idx], env, None, recursive_context)?;
                    for i in (0..last_idx).rev() {
                        let left =
                            self.abstract_node_with_tail(body[i], env, None, recursive_context)?;
                        current_product = self.add_cat(
                            CatNode::Fanout {
                                left,
                                right: current_product,
                            },
                            anchor.clone(),
                        );
                    }
                    if is_primitive {
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: current_product,
                            },
                            anchor.clone(),
                        )
                    } else {
                        if let CatNode::Constant(name) = self.out.get_node(abs_head).unwrap() {
                            if name.is_empty() {
                                return Ok(current_product);
                            }
                        }
                        let arguments = body
                            .iter()
                            .map(|argument| {
                                self.abstract_node_with_tail(
                                    *argument,
                                    env,
                                    None,
                                    recursive_context,
                                )
                            })
                            .collect::<Result<SmallVec<[CatId; 4]>>>()?;
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments,
                            },
                            anchor.clone(),
                        )
                    }
                };

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                let abs_cond =
                    self.abstract_node_with_tail(condition, env, None, recursive_context)?;
                let abs_then = self.abstract_node_with_tail(
                    then_branch,
                    env,
                    tail_context,
                    recursive_context,
                )?;
                let abs_else = self.abstract_node_with_tail(
                    else_branch,
                    env,
                    tail_context,
                    recursive_context,
                )?;

                Ok(self.add_cat(
                    CatNode::If {
                        cond: abs_cond,
                        then_branch: abs_then,
                        else_branch: abs_else,
                    },
                    anchor,
                ))
            }

            BoundNode::Let { value, body, .. } => {
                let abs_value =
                    self.abstract_node_with_tail(value, env, None, recursive_context)?;
                let abs_body =
                    self.abstract_node_with_tail(body, env, tail_context, recursive_context)?;
                let curried_body = self.add_cat(
                    CatNode::Curry {
                        func: abs_body,
                        captures: env.order.iter().copied().collect(),
                    },
                    anchor.clone(),
                );

                Ok(self.add_cat(
                    CatNode::Eval {
                        closure: curried_body,
                        arguments: smallvec::smallvec![abs_value],
                    },
                    anchor,
                ))
            }

            BoundNode::Literal(value) => {
                let mut res = self.add_cat(CatNode::Constant(value), anchor.clone());
                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Constructor { name, fields } => {
                let mut res = if fields.is_empty() {
                    self.add_cat(CatNode::Constant(name), anchor.clone())
                } else {
                    let ctor = self.add_cat(
                        CatNode::Primitive {
                            name: name.clone(),
                            arity: fields.len(),
                        },
                        anchor.clone(),
                    );

                    let last_idx = fields.len() - 1;
                    let mut current_product = self.abstract_node_with_tail(
                        fields[last_idx],
                        env,
                        None,
                        recursive_context,
                    )?;
                    for i in (0..last_idx).rev() {
                        let left =
                            self.abstract_node_with_tail(fields[i], env, None, recursive_context)?;
                        current_product = self.add_cat(
                            CatNode::Fanout {
                                left,
                                right: current_product,
                            },
                            anchor.clone(),
                        );
                    }

                    self.add_cat(
                        CatNode::Compose {
                            outer: ctor,
                            inner: current_product,
                        },
                        anchor.clone(),
                    )
                };
                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            BoundNode::Apply { func, args } => {
                if let Some(target_id) = tail_context {
                    if let Some(BoundNode::Variable(v_id)) = self.src.get_node(func) {
                        if *v_id == target_id {
                            let arg_eval =
                                self.abstract_node_with_tail(args, env, None, recursive_context)?;
                            let inr = self.add_cat(CatNode::Inr, anchor.clone());
                            return Ok(self.add_cat(
                                CatNode::Compose {
                                    outer: inr,
                                    inner: arg_eval,
                                },
                                anchor,
                            ));
                        }
                    }
                }

                let f = self.abstract_node_with_tail(func, env, None, recursive_context)?;
                let a = self.abstract_node_with_tail(args, env, None, recursive_context)?;
                let is_primitive = matches!(self.src.get_node(func), Some(BoundNode::HIR(_)));

                let mut res = if is_primitive {
                    self.add_cat(CatNode::Compose { outer: f, inner: a }, anchor.clone())
                } else {
                    self.add_cat(
                        CatNode::Eval {
                            closure: f,
                            arguments: smallvec::smallvec![a],
                        },
                        anchor.clone(),
                    )
                };

                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }

            _ => {
                let mut res = self.add_cat(CatNode::Identity, anchor.clone());
                if tail_context.is_some() {
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    res = self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: res,
                        },
                        anchor,
                    );
                }
                Ok(res)
            }
        }
    }
}
fn intrinsic_info(intrinsic: &Intrinsic) -> (String, usize) {
    match intrinsic {
        Intrinsic::Add => ("add".into(), 2),
        Intrinsic::Sub => ("sub".into(), 2),
        Intrinsic::Mul => ("mul".into(), 2),
        Intrinsic::Div => ("div".into(), 2),
        Intrinsic::Mod => ("mod".into(), 2),
        Intrinsic::Eq => ("eq".into(), 2),
        Intrinsic::Neq => ("neq".into(), 2),
        Intrinsic::Lt => ("lt".into(), 2),
        Intrinsic::Lte => ("lte".into(), 2),
        Intrinsic::Gt => ("gt".into(), 2),
        Intrinsic::Gte => ("gte".into(), 2),
        Intrinsic::And => ("and".into(), 2),
        Intrinsic::Or => ("or".into(), 2),
        Intrinsic::Not => ("not".into(), 1),
        Intrinsic::TupleNew => ("tuple_new".into(), 0),
        Intrinsic::TupleGet => ("tuple_get".into(), 2),
        Intrinsic::TupleSet => ("tuple_set".into(), 3),
        Intrinsic::IsVariant => ("is_variant".into(), 2),
        Intrinsic::GetField => ("get_field".into(), 2),
        Intrinsic::Panic => ("panic".into(), 1),
        Intrinsic::Print => ("print".into(), 1),
        Intrinsic::Inl => ("inl".into(), 1),
        Intrinsic::Inr => ("inr".into(), 1),
    }
}
