use crate::pcg::arena::{BoundGraph, SourceAnchor, SurfaceGraph};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::ids::{BoundId, SurfaceId};
use crate::pcg::private_p0_s1::{PrivateP0BindingIdentity, PrivateP0S1Operation};
use crate::pcg::source_entry::GeneratedFormCoordinateV1;
use crate::pcg::source_identity::{BoundRootDeclarationAuthorityV1, SourceIdentityError};
use crate::pcg::surface_node::SurfaceNode;
use crate::pcg::types::{DelimiterPair, EscapeAnalysis, Intrinsic};
use anyhow::{Result, anyhow};
use smallvec::SmallVec;
use std::collections::HashMap;

pub struct BindingResolver {}

/// A diagnostic in the path-only linked scope, without I2A identity authority.
#[derive(Debug, thiserror::Error)]
pub enum BindingError {
    #[error(
        "duplicate top-level definition '{name}' at {duplicate_anchor:?} ({duplicate:?}); first at {first_anchor:?} ({first:?})"
    )]
    DuplicateTopLevelName {
        name: String,
        first: SurfaceId,
        duplicate: SurfaceId,
        first_anchor: SourceAnchor,
        duplicate_anchor: SourceAnchor,
    },
}

struct Env {
    // Maps a name to a stack of (Binder BoundId, scope_depth)
    map: HashMap<String, Vec<(BoundId, usize)>>,
}

impl Env {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn push(&mut self, name: String, id: BoundId, depth: usize) {
        self.map.entry(name).or_default().push((id, depth));
    }

    fn pop(&mut self, name: &str) {
        if let Some(stack) = self.map.get_mut(name) {
            stack.pop();
        }
    }

    fn get(&self, name: &str) -> Option<(BoundId, usize)> {
        self.map.get(name).and_then(|stack| stack.last().copied())
    }
}

// Global built-ins mapping to Intrinsic
pub(crate) fn resolve_intrinsic(name: &str) -> Option<Intrinsic> {
    match name {
        "print" => Some(Intrinsic::Print),
        "intrinsic_is_variant" => Some(Intrinsic::IsVariant),
        "intrinsic_get_field" => Some(Intrinsic::GetField),
        "loom_panic" => Some(Intrinsic::Panic),
        "+" | "add" | "add_checked" => Some(Intrinsic::AddChecked),
        "add_wrapping" => Some(Intrinsic::AddWrapping),
        "add_saturating" => Some(Intrinsic::AddSaturating),
        "-" | "sub" | "sub_checked" => Some(Intrinsic::SubChecked),
        "sub_wrapping" => Some(Intrinsic::SubWrapping),
        "sub_saturating" => Some(Intrinsic::SubSaturating),
        "*" | "mul" | "mul_checked" => Some(Intrinsic::MulChecked),
        "mul_wrapping" => Some(Intrinsic::MulWrapping),
        "mul_saturating" => Some(Intrinsic::MulSaturating),
        "neg" | "neg_checked" => Some(Intrinsic::NegChecked),
        "neg_wrapping" => Some(Intrinsic::NegWrapping),
        "neg_saturating" => Some(Intrinsic::NegSaturating),
        "/" | "div" | "div_checked" => Some(Intrinsic::DivChecked),
        "%" | "mod" | "mod_checked" => Some(Intrinsic::ModChecked),
        "shl" | "shl_checked" => Some(Intrinsic::ShiftLeftChecked),
        "shr" | "shr_checked" => Some(Intrinsic::ShiftRightChecked),
        "==" | "eq" => Some(Intrinsic::Eq),
        "!=" => Some(Intrinsic::Neq),
        "<" => Some(Intrinsic::Lt),
        "<=" => Some(Intrinsic::Lte),
        ">" => Some(Intrinsic::Gt),
        ">=" => Some(Intrinsic::Gte),
        "and" => Some(Intrinsic::And),
        "or" => Some(Intrinsic::Or),
        "not" => Some(Intrinsic::Not),
        "tuple_new" => Some(Intrinsic::TupleNew),
        "tuple_get" => Some(Intrinsic::TupleGet),
        "tuple_set" => Some(Intrinsic::TupleSet),
        "p0_zero" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::NewZero,
        ))),
        "p0_length" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::Length,
        ))),
        "p0_drop" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::Drop,
        ))),
        "p0_read" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::Read,
        ))),
        "p0_write" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::Write,
        ))),
        "p0_import" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::Import,
        ))),
        "p0_task_read" => Some(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
            PrivateP0S1Operation::ReadTask,
        ))),
        "p0_field" => Some(Intrinsic::PrivateP0(
            PrivateP0BindingIdentity::UnspecializedField,
        )),
        "p0_take" => Some(Intrinsic::PrivateP0(
            PrivateP0BindingIdentity::UnspecializedTake,
        )),
        "inl" => Some(Intrinsic::Inl),
        "inr" => Some(Intrinsic::Inr),
        _ => None,
    }
}

impl BindingResolver {
    fn specialize_p0_selector(
        poly: &mut BoundGraph,
        head: BoundId,
        body: SmallVec<[BoundId; 4]>,
        anchor: crate::pcg::arena::SourceAnchor,
    ) -> Result<(BoundId, SmallVec<[BoundId; 4]>)> {
        let take = match poly.get_node(head) {
            Some(BoundNode::HIR(Intrinsic::PrivateP0(
                PrivateP0BindingIdentity::UnspecializedField,
            ))) => false,
            Some(BoundNode::HIR(Intrinsic::PrivateP0(
                PrivateP0BindingIdentity::UnspecializedTake,
            ))) => true,
            _ => return Ok((head, body)),
        };
        if body.len() != 2 {
            return Err(anyhow!(
                "P0-S1 selector requires product and genuine ordinal literal"
            ));
        }
        let ordinal = match poly.get_node(body[1]) {
            Some(BoundNode::Literal(s)) if s == "0" => 0,
            Some(BoundNode::Literal(s)) if s == "1" => 1,
            _ => {
                return Err(anyhow!(
                    "P0-S1 selector ordinal must resolve to literal 0 or 1 before BoundGraph; variable/dynamic/negative ordinals refuse"
                ));
            }
        };
        let intrinsic = match (take, ordinal) {
            (false, 0) => Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
                PrivateP0S1Operation::BorrowField0,
            )),
            (false, 1) => Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
                PrivateP0S1Operation::BorrowField1,
            )),
            (true, 0) => Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
                PrivateP0S1Operation::TakeField0,
            )),
            (true, 1) => Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
                PrivateP0S1Operation::TakeField1,
            )),
            _ => unreachable!("ordinal checked above"),
        };
        let specialized = poly.add_node(BoundNode::HIR(intrinsic), anchor);
        Ok((specialized, smallvec::smallvec![body[0]]))
    }

    pub fn resolve(surface_graph: &SurfaceGraph) -> Result<BoundGraph> {
        let mut poly_graph = BoundGraph::new_with_capacity(surface_graph.nodes.len());
        poly_graph.source_identity_context = surface_graph.source_identity_context.clone();
        let mut env = Env::new();
        let mut node_map = HashMap::new();
        let mut bound_roots = HashMap::new();
        let mut linked_names = HashMap::<String, SurfaceId>::new();
        let mut named_roots = Vec::new();

        let mut lambda_captures = HashMap::new();

        // Reserve every named top-level declaration before visiting any body.
        // Forward references and mutual recursion therefore receive the same
        // exact BoundId authority as backward references; unresolved atoms are
        // never repaired later by string lookup.
        for &root in &surface_graph.roots {
            let Some(SurfaceNode::Structure { head, body, .. }) = surface_graph.get_node(root)
            else {
                continue;
            };
            let Some(SurfaceNode::Atom(head_name)) = surface_graph.get_node(*head) else {
                continue;
            };
            if head_name != "fn" || body.len() != 3 {
                continue;
            }
            if matches!(
                surface_graph.get_node(body[0]),
                Some(SurfaceNode::IntegerLiteral(_))
            ) {
                return Err(anyhow!("integer literal cannot name a function"));
            }
            let Some(SurfaceNode::Atom(name)) = surface_graph.get_node(body[0]) else {
                continue;
            };
            if name == "_" {
                if surface_graph.source_identity_context.is_some() {
                    return Err(SourceIdentityError::AnonymousSourceDeclaration.into());
                }
                continue;
            }
            if let Some(first) = linked_names.insert(name.clone(), root) {
                if surface_graph.source_identity_context.is_some() {
                    return Err(SourceIdentityError::DuplicateBoundName(name.clone()).into());
                }
                return Err(BindingError::DuplicateTopLevelName {
                    name: name.clone(),
                    first,
                    duplicate: root,
                    first_anchor: surface_graph.provenance[first].clone(),
                    duplicate_anchor: surface_graph.provenance[root].clone(),
                }
                .into());
            }
            named_roots.push((root, name.clone()));
        }

        drop(linked_names);

        // Validate the entire linked scope before publishing any binder.
        for (root, name) in named_roots {
            let placeholder = poly_graph.add_node(
                BoundNode::Literal("placeholder".to_string()),
                surface_graph.provenance[root].clone(),
            );
            node_map.insert(root, placeholder);
            env.push(name, placeholder, 0);
        }

        for &root in &surface_graph.roots {
            let new_root = Self::visit(
                surface_graph,
                &mut poly_graph,
                root,
                &mut env,
                &mut node_map,
                0,
                None,
                &mut lambda_captures,
            )?;
            poly_graph.mark_as_root(new_root);
            bound_roots.insert(root, new_root);
        }

        // Resolve captures for Lambda nodes
        for (lam_id, captures) in lambda_captures {
            if let Some(BoundNode::Lambda { captures: c, .. }) = poly_graph.nodes.get_mut(lam_id) {
                *c = captures.into();
            }
        }

        if let Some(context) = surface_graph.source_identity_context.as_ref() {
            for (&surface_root, &bound_root) in &bound_roots {
                let Some(source) = surface_graph
                    .source_root_origins
                    .get(&surface_root)
                    .cloned()
                else {
                    // Parsed Import roots remain in the frozen V4 graph but
                    // are not source declarations and mint no I2A authority.
                    continue;
                };
                let parameter_count = match poly_graph.get_node(bound_root) {
                    Some(BoundNode::Lambda { params, .. }) => params.len(),
                    _ => return Err(SourceIdentityError::UnsupportedSourceRoot.into()),
                };
                let (let_count, lambda_parameters) =
                    Self::generated_form_census(&mut poly_graph, bound_root)?;
                let authority = BoundRootDeclarationAuthorityV1::bind_with_generated_forms(
                    context,
                    source,
                    parameter_count,
                    let_count,
                    &lambda_parameters,
                )?;
                poly_graph
                    .source_root_authorities
                    .insert(bound_root, authority);
                poly_graph
                    .source_authority_required_roots
                    .insert(bound_root);
            }
        }

        Ok(poly_graph)
    }

    /// Walk the completed bound root's body, excluding its declaration Lambda.
    /// Binding has already copied structural source occurrences into distinct
    /// BoundIds. Binder/reference/capture edges are not structural children.
    fn generated_form_census(graph: &mut BoundGraph, root: BoundId) -> Result<(usize, Vec<u16>)> {
        let Some(BoundNode::Lambda { body, .. }) = graph.get_node(root) else {
            return Err(SourceIdentityError::UnsupportedSourceRoot.into());
        };
        let mut pending = vec![*body];
        let mut let_count = 0usize;
        let mut lambda_parameters = Vec::new();
        while let Some(id) = pending.pop() {
            let node = graph
                .get_node(id)
                .ok_or_else(|| anyhow!("generated-form census has missing bound node {id:?}"))?;
            let mut children = Vec::new();
            let coordinate = match node {
                BoundNode::Let { value, body, .. } => {
                    let ordinal = u32::try_from(let_count)
                        .map_err(|_| SourceIdentityError::CanonicalLengthOverflow)?;
                    let_count = let_count
                        .checked_add(1)
                        .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
                    children.extend([*value, *body]);
                    Some(GeneratedFormCoordinateV1::Let { ordinal })
                }
                BoundNode::Lambda { params, body, .. } => {
                    let ordinal = u32::try_from(lambda_parameters.len())
                        .map_err(|_| SourceIdentityError::CanonicalLengthOverflow)?;
                    let parameter_count = u16::try_from(params.len())
                        .map_err(|_| SourceIdentityError::ParameterCountOverflow(params.len()))?;
                    // Zero-parameter nested lambdas remain source occurrences,
                    // although categorical elaboration emits no Curry for them.
                    lambda_parameters.push(parameter_count);
                    children.push(*body);
                    Some(GeneratedFormCoordinateV1::Lambda { ordinal })
                }
                BoundNode::Structure { head, body, .. } => {
                    children.push(*head);
                    children.extend(body.iter().copied());
                    None
                }
                BoundNode::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    children.extend([*condition, *then_branch, *else_branch]);
                    None
                }
                BoundNode::Apply { func, args } => {
                    children.extend([*func, *args]);
                    None
                }
                BoundNode::Constructor { fields, .. } => {
                    children.extend(fields.iter().copied());
                    None
                }
                BoundNode::Metadata { target, .. } => {
                    children.push(*target);
                    None
                }
                BoundNode::Drop { value, cascade } | BoundNode::RcInc { value, cascade } => {
                    children.push(*value);
                    children.extend(cascade.iter().copied());
                    None
                }
                BoundNode::Variable(_)
                | BoundNode::Binder(_)
                | BoundNode::HIR(_)
                | BoundNode::Literal(_) => None,
            };
            if let Some(coordinate) = coordinate
                && graph
                    .generated_form_coordinates
                    .insert(id, coordinate)
                    .is_some()
            {
                return Err(anyhow!(
                    "generated source occurrence {id:?} has multiple structural owners"
                ));
            }
            pending.extend(children.into_iter().rev());
        }
        Ok((let_count, lambda_parameters))
    }

    #[allow(clippy::too_many_arguments)]
    fn visit(
        surface: &SurfaceGraph,
        poly: &mut BoundGraph,
        node_id: SurfaceId,
        env: &mut Env,
        node_map: &mut HashMap<SurfaceId, BoundId>,
        depth: usize,
        current_lambda: Option<BoundId>,
        lambda_captures: &mut HashMap<BoundId, Vec<BoundId>>,
    ) -> Result<BoundId> {
        if surface.source_identity_context.is_some() {
            crate::pcg::source_identity::validate_i2a_lexical_depth(depth)?;
        }
        // Since lexical scope dictates that a node evaluates differently based on the environment,
        // we can't memoize AST nodes globally if they contain variables.
        // For simplicity and correctness in this pure compiler, we'll recreate nodes unless they are truly stateless.
        // To be safe, we will just construct new nodes. (A true DAG memoization would require an Env-aware key).
        // If we hit an issue with code size, we can implement alpha-equivalence hashing.

        let node = surface
            .get_node(node_id)
            .ok_or_else(|| anyhow!("Node not found"))?;
        let anchor = surface.provenance[node_id].clone();

        match node {
            SurfaceNode::IntegerLiteral(literal) => {
                let value = literal.checked_value().map_err(|error| {
                    anyhow!(
                        "invalid {:?} integer literal {:?} at {:?}: {}",
                        literal.radix,
                        literal.digits,
                        anchor,
                        error
                    )
                })?;
                Ok(poly.add_node(BoundNode::Literal(value.to_string()), anchor))
            }

            SurfaceNode::Atom(name) => {
                if name.is_empty() {
                    return Ok(poly.add_node(BoundNode::Literal("".to_string()), anchor));
                }

                // Only new P0 spellings use lexical declaration priority;
                // arithmetic's historical binding behavior stays unchanged.
                let p0 = matches!(resolve_intrinsic(name), Some(Intrinsic::PrivateP0(_)));
                if (!p0 || env.get(name).is_none())
                    && let Some(intrinsic) = resolve_intrinsic(name)
                {
                    return Ok(poly.add_node(BoundNode::HIR(intrinsic), anchor));
                }

                if let Some((def_id, def_depth)) = env.get(name) {
                    // Check for lexical capture
                    if def_depth < depth {
                        if let Some(lam_id) = current_lambda {
                            let captures = lambda_captures.entry(lam_id).or_insert_with(Vec::new);
                            if !captures.contains(&def_id) {
                                captures.push(def_id);
                            }
                        }
                    }
                    return Ok(poly.add_node(BoundNode::Variable(def_id), anchor));
                }

                // Unresolved symbol? Treat it as a literal (e.g. constructor tag, string constant, unquoted string in legacy syntax)
                Ok(poly.add_node(BoundNode::Literal(name.clone()), anchor))
            }

            SurfaceNode::Structure {
                head,
                delim,
                body,
                type_params,
            } => {
                let head_node = surface.get_node(*head);
                if let Some(SurfaceNode::Atom(head_name)) = head_node {
                    if head_name == "let" && body.len() == 3 {
                        let name_node_id = body[0];
                        let value_node_id = body[1];
                        let body_node_id = body[2];

                        let name_node = surface.get_node(name_node_id);
                        if matches!(name_node, Some(SurfaceNode::IntegerLiteral(_))) {
                            return Err(anyhow!("integer literal cannot name a let binding"));
                        }
                        if let Some(SurfaceNode::Atom(var_name)) = name_node {
                            // 1. Evaluate value
                            let value_poly_id = Self::visit(
                                surface,
                                poly,
                                value_node_id,
                                env,
                                node_map,
                                depth,
                                current_lambda,
                                lambda_captures,
                            )?;

                            // 2. Create Binder node
                            let binder_anchor = surface.provenance[name_node_id].clone();
                            let binder_id =
                                poly.add_node(BoundNode::Binder(var_name.clone()), binder_anchor);

                            // 3. Bind in env
                            env.push(var_name.clone(), binder_id, depth);

                            // 4. Evaluate body
                            let body_poly_id = Self::visit(
                                surface,
                                poly,
                                body_node_id,
                                env,
                                node_map,
                                depth,
                                current_lambda,
                                lambda_captures,
                            )?;

                            // 5. Unbind
                            env.pop(var_name);

                            return Ok(poly.add_node(
                                BoundNode::Let {
                                    pattern: binder_id,
                                    value: value_poly_id,
                                    body: body_poly_id,
                                },
                                anchor,
                            ));
                        }
                    } else if head_name == "fn" && body.len() == 3 {
                        let name_node_id = body[0];
                        let params_node_id = body[1];
                        let body_node_id = body[2];

                        let name_node = surface.get_node(name_node_id);
                        if matches!(name_node, Some(SurfaceNode::IntegerLiteral(_))) {
                            return Err(anyhow!("integer literal cannot name a function"));
                        }
                        if let Some(SurfaceNode::Atom(func_name)) = name_node {
                            let mut param_names = Vec::new();
                            let mut param_spans = Vec::new();

                            if let Some(SurfaceNode::Structure {
                                body: param_body, ..
                            }) = surface.get_node(params_node_id)
                            {
                                for &pid in param_body {
                                    if matches!(
                                        surface.get_node(pid),
                                        Some(SurfaceNode::IntegerLiteral(_))
                                    ) {
                                        return Err(anyhow!(
                                            "integer literal cannot name a parameter"
                                        ));
                                    }
                                    if let Some(SurfaceNode::Atom(pname)) = surface.get_node(pid) {
                                        param_names.push(pname.clone());
                                        param_spans.push(surface.provenance[pid].clone());
                                    } else {
                                        return Err(anyhow!(
                                            "unsupported formal parameter: expected an atom"
                                        ));
                                    }
                                }
                            } else {
                                return Err(anyhow!("function parameters must be a structure"));
                            }

                            // We need an ID for the Lambda node itself for recursive bindings
                            // But we haven't built the body yet!
                            // Fortunately `EntityRef` allows us to reserve or just build a dummy node, then replace it.
                            let predeclared = node_map.get(&node_id).copied();
                            let lambda_id = predeclared.unwrap_or_else(|| {
                                poly.add_node(
                                    BoundNode::Literal("placeholder".to_string()),
                                    anchor.clone(),
                                )
                            });

                            let new_depth = depth + 1;

                            if func_name != "_" && predeclared.is_none() {
                                // A recursive function binds its own name directly to its lambda_id
                                env.push(func_name.clone(), lambda_id, depth);
                            }

                            let mut param_binder_ids = SmallVec::new();
                            for (pname, pspan) in param_names.iter().zip(param_spans.into_iter()) {
                                if pname != "_" {
                                    let pb_id =
                                        poly.add_node(BoundNode::Binder(pname.clone()), pspan);
                                    param_binder_ids.push(pb_id);
                                    env.push(pname.clone(), pb_id, new_depth);
                                } else {
                                    let pb_id =
                                        poly.add_node(BoundNode::Binder("_".to_string()), pspan);
                                    param_binder_ids.push(pb_id);
                                }
                            }

                            let body_poly_id = Self::visit(
                                surface,
                                poly,
                                body_node_id,
                                env,
                                node_map,
                                new_depth,
                                Some(lambda_id),
                                lambda_captures,
                            )?;

                            // Unbind
                            for pname in &param_names {
                                if pname != "_" {
                                    env.pop(pname);
                                }
                            }
                            if func_name != "_" && predeclared.is_none() {
                                env.pop(func_name);
                            }

                            // Replace placeholder with actual Lambda
                            poly.nodes[lambda_id] = BoundNode::Lambda {
                                name: if func_name == "_" {
                                    None
                                } else {
                                    Some(func_name.clone())
                                },
                                params: param_binder_ids,
                                body: body_poly_id,
                                captures: SmallVec::new(), // Populated in final pass
                                escape_info: EscapeAnalysis::NotAnalyzed,
                                is_recursive: func_name != "_",
                                is_tail_recursive: false,
                                is_pure: true, // We assume true for now, Phase 4 will refine
                            };

                            return Ok(lambda_id);
                        }
                    } else if head_name == "if" && body.len() == 3 {
                        // The desugarer generated purely syntactic `if`. We translate it directly here.
                        let cond_id = Self::visit(
                            surface,
                            poly,
                            body[0],
                            env,
                            node_map,
                            depth,
                            current_lambda,
                            lambda_captures,
                        )?;
                        let then_id = Self::visit(
                            surface,
                            poly,
                            body[1],
                            env,
                            node_map,
                            depth,
                            current_lambda,
                            lambda_captures,
                        )?;
                        let else_id = Self::visit(
                            surface,
                            poly,
                            body[2],
                            env,
                            node_map,
                            depth,
                            current_lambda,
                            lambda_captures,
                        )?;

                        return Ok(poly.add_node(
                            BoundNode::If {
                                condition: cond_id,
                                then_branch: then_id,
                                else_branch: else_id,
                            },
                            anchor,
                        ));
                    }
                }

                // Generic structure mapping
                let head_poly = Self::visit(
                    surface,
                    poly,
                    *head,
                    env,
                    node_map,
                    depth,
                    current_lambda,
                    lambda_captures,
                )?;
                let mut body_poly = SmallVec::new();
                for &child_id in body {
                    body_poly.push(Self::visit(
                        surface,
                        poly,
                        child_id,
                        env,
                        node_map,
                        depth,
                        current_lambda,
                        lambda_captures,
                    )?);
                }

                let (head_poly, body_poly) =
                    Self::specialize_p0_selector(poly, head_poly, body_poly, anchor.clone())?;
                Ok(poly.add_node(
                    BoundNode::Structure {
                        head: head_poly,
                        delim: *delim,
                        body: body_poly,
                        type_params: type_params.clone(),
                    },
                    anchor,
                ))
            }

            // For other SurfaceNode variants that might still exist, we map them directly if they occur.
            // Since we completely removed them from standard parsers, they are unlikely, but if present, we map.
            SurfaceNode::Let { pattern, value } => {
                // If we encounter a desugared `Let`
                let val_poly = Self::visit(
                    surface,
                    poly,
                    *value,
                    env,
                    node_map,
                    depth,
                    current_lambda,
                    lambda_captures,
                )?;

                // Bind pattern
                if let Some(SurfaceNode::Atom(name)) = surface.get_node(*pattern) {
                    let pb = poly.add_node(
                        BoundNode::Binder(name.clone()),
                        surface.provenance[*pattern].clone(),
                    );
                    env.push(name.clone(), pb, depth);
                    let invalid_body_id = poly.add_node(
                        BoundNode::Literal("missing_body".to_string()),
                        anchor.clone(),
                    );
                    let let_node = poly.add_node(
                        BoundNode::Let {
                            pattern: pb,
                            value: val_poly,
                            body: invalid_body_id, // Invalid surface structure!
                        },
                        anchor,
                    );
                    env.pop(name);
                    Ok(let_node)
                } else {
                    Err(anyhow!("SurfaceNode::Let has invalid pattern"))
                }
            }

            SurfaceNode::HIR(intrinsic) => {
                Ok(poly.add_node(BoundNode::HIR(intrinsic.clone()), anchor))
            }

            _ => {
                // Fallback for Metadata, Constructor, etc.
                Ok(poly.add_node(
                    BoundNode::Literal(format!("Unimplemented SurfaceNode: {:?}", node)),
                    anchor,
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_source_spellings_bind_to_exact_intrinsics() {
        for (name, expected) in [
            ("add", Intrinsic::AddChecked),
            ("add_checked", Intrinsic::AddChecked),
            ("add_wrapping", Intrinsic::AddWrapping),
            ("add_saturating", Intrinsic::AddSaturating),
            ("sub", Intrinsic::SubChecked),
            ("sub_wrapping", Intrinsic::SubWrapping),
            ("sub_saturating", Intrinsic::SubSaturating),
            ("mul", Intrinsic::MulChecked),
            ("mul_wrapping", Intrinsic::MulWrapping),
            ("mul_saturating", Intrinsic::MulSaturating),
            ("neg", Intrinsic::NegChecked),
            ("neg_wrapping", Intrinsic::NegWrapping),
            ("neg_saturating", Intrinsic::NegSaturating),
            ("div", Intrinsic::DivChecked),
            ("mod", Intrinsic::ModChecked),
            ("shl", Intrinsic::ShiftLeftChecked),
            ("shr", Intrinsic::ShiftRightChecked),
        ] {
            assert_eq!(resolve_intrinsic(name), Some(expected), "{name}");
        }
    }
}

#[cfg(test)]
mod formal_syntax_tests;
