use super::*;
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::arena::SourceAnchor;
use cranelift_entity::EntityRef;

const LEVELS: usize = 100_000;
const STACK_BYTES: usize = 512 * 1024;

fn parsed(source: &str) -> SurfaceGraph {
    Parser::new(Lexer::lex(source).unwrap())
        .parse_to_pcg_instance()
        .unwrap()
}
fn atom(g: &mut SurfaceGraph, name: &str) -> SurfaceId {
    g.add_node(SurfaceNode::Atom(name.into()), SourceAnchor::Synthetic)
}
fn structure(g: &mut SurfaceGraph, head: SurfaceId, body: &[SurfaceId]) -> SurfaceId {
    g.add_node(
        SurfaceNode::Structure {
            head,
            delim: DelimiterPair::Brace,
            body: body.iter().copied().collect(),
            type_params: SmallVec::new(),
        },
        SourceAnchor::Synthetic,
    )
}
fn compare_graphs(a: &BoundGraph, b: &BoundGraph) {
    macro_rules! same { ($($field:ident),*) => { $(assert_eq!(format!("{:?}", a.$field), format!("{:?}", b.$field), stringify!($field));)* }; }
    same!(
        nodes,
        provenance,
        roots,
        source_identity_context,
        source_root_authorities,
        source_authority_required_roots,
        generated_form_coordinates
    );
}
fn compare(g: &SurfaceGraph) {
    match (
        BindingResolver::resolve(g),
        BindingResolver::cp008_parent_resolve(g),
    ) {
        (Ok(a), Ok(b)) => compare_graphs(&a, &b),
        (Err(a), Err(b)) => assert_eq!(format!("{a:#}"), format!("{b:#}")),
        (a, b) => panic!(
            "different binding outcome: current_ok={} parent_ok={}",
            a.is_ok(),
            b.is_ok()
        ),
    }
}
fn deep() {
    let mut g = SurfaceGraph::new();
    let wrap = atom(&mut g, "wrap");
    let let_head = atom(&mut g, "let");
    let name = atom(&mut g, "x");
    let value = atom(&mut g, "0");
    let mut root = name;
    for level in 0..LEVELS {
        root = if level % 4 == 0 {
            structure(&mut g, let_head, &[name, value, root])
        } else {
            structure(&mut g, wrap, &[root])
        };
    }
    g.mark_as_root(root);
    let out = BindingResolver::resolve(&g).unwrap();
    assert_eq!(out.nodes.len(), 2 * LEVELS + LEVELS / 4 + 1);
    let mut root = out.roots[0];
    for _ in 0..LEVELS {
        root = match &out.nodes[root] {
            BoundNode::Structure { body, .. } => {
                assert_eq!(body.len(), 1);
                body[0]
            }
            BoundNode::Let { body, .. } => *body,
            n => panic!("missing wrapper: {n:?}"),
        };
    }
    let BoundNode::Variable(binder) = out.nodes[root] else {
        panic!("innermost lexical x must resolve");
    };
    assert_eq!(out.nodes[binder], BoundNode::Binder("x".into()));
}
#[test]
fn cp008_binding_deep_small_stack() {
    const SELECTOR: &str =
        "pcg::phases::binding::cp008_stage2_tests::cp008_binding_deep_small_stack";
    isolated(SELECTOR, "binding", deep);
}
#[test]
fn cp008_binding_matches_parent_fixtures_and_errors() {
    for source in [
        include_str!("../../../../tests/fixtures/lir/recursive_factorial.loom"),
        include_str!("../../../../tests/fixtures/lir/iterate_factorial.loom"),
        include_str!("../../../../tests/fixtures/lir/captured_tail_recursion.loom"),
        "fn{f,{x},let{x,add{x,1},fn{g,{y},add{x,y}}}}",
        "fn{a,{x},b{x}} fn{b,{y},a{y}}",
        "fn{_,{_,x,x},if{x,let{x,1,x},x}}",
        "fn{p0_field,{},0} p0_field{1,0}",
        "let{x,1,let{x,2,x}}",
        "let{0x1,1,2}",
        "fn{0x1,{},2}",
        "fn{f,{0x1},2}",
        "fn{f,x,2}",
        "p0_field{1,x}",
        "if{1,2,3}",
    ] {
        compare(&parsed(source));
    }
    let mut graph = SurfaceGraph::new();
    let missing = SurfaceId::new(999);
    graph.mark_as_root(missing);
    compare(&graph);
}
#[test]
fn cp008_binding_preserves_scope_and_failure_prefix() {
    let mut graphs = Vec::new();
    let mut g = parsed("let{x,1,x}");
    let missing = SurfaceId::new(g.nodes.len() + 50);
    let SurfaceNode::Structure { body, .. } = &mut g.nodes[g.roots[0]] else {
        panic!();
    };
    body[2] = missing;
    graphs.push(g);
    graphs.push(parsed("fn{f,{x,x,_},let{y,x,if{y,x,f{x}}}}"));
    let mut g = parsed("fn{f,{x},let{y,x,x}}");
    let root = g.roots[0];
    let SurfaceNode::Structure { body, .. } = &mut g.nodes[root] else {
        panic!();
    };
    body[2] = SurfaceId::new(9_999);
    graphs.push(g);
    for g in graphs {
        let mut a = BoundGraph::new();
        let initial = a.add_node(BoundNode::Binder("outer".into()), SourceAnchor::Synthetic);
        let mut b = a.clone();
        let mut ae = Env::new();
        ae.push("x".into(), initial, 0);
        let mut be = Env::new();
        be.push("x".into(), initial, 0);
        let mut am = HashMap::new();
        let mut bm = HashMap::new();
        let mut ac = HashMap::new();
        let mut bc = HashMap::new();
        let ar = BindingResolver::visit(
            &g,
            &mut a,
            g.roots[0],
            &mut ae,
            &mut am,
            1,
            Some(initial),
            &mut ac,
        )
        .map_err(|e| format!("{e:#}"));
        let br = BindingResolver::cp008_parent_visit(
            &g,
            &mut b,
            g.roots[0],
            &mut be,
            &mut bm,
            1,
            Some(initial),
            &mut bc,
        )
        .map_err(|e| format!("{e:#}"));
        assert_eq!(ar, br);
        assert_eq!(ae.map, be.map);
        assert_eq!(am, bm);
        assert_eq!(ac, bc);
        compare_graphs(&a, &b);
    }
}

// PARENT_REFERENCE

fn isolated(selector: &str, mode: &str, deep: fn()) {
    if std::env::var("LOOM_CP008_H_STAGE2_CHILD").as_deref() == Ok(mode) {
        #[cfg(windows)]
        unsafe {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn SetErrorMode(mode: u32) -> u32;
            }
            SetErrorMode(0x8003);
        }
        println!("CP008-STAGE2-CHILD-START {mode}");
        std::io::Write::flush(&mut std::io::stdout()).unwrap();
        std::thread::Builder::new()
            .name(format!("cp008-{mode}-512k"))
            .stack_size(STACK_BYTES)
            .spawn(deep)
            .unwrap()
            .join()
            .unwrap();
        println!("CP008-STAGE2-100000-512K-OK {mode}");
        return;
    }
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([selector, "--exact", "--nocapture", "--test-threads=1"])
        .env("LOOM_CP008_H_STAGE2_CHILD", mode);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains(&format!("CP008-STAGE2-100000-512K-OK {mode}")),
        "isolated child status={}\nstdout={stdout}\nstderr={stderr}",
        output.status
    );
    println!("{stdout}");
}

// Exact renamed predecessor reference; formatting is intentionally preserved.
#[rustfmt::skip]
impl BindingResolver {
    fn cp008_parent_resolve(surface_graph: &SurfaceGraph) -> Result<BoundGraph> {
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
            let new_root = Self::cp008_parent_visit(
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
    fn cp008_parent_visit(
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
                            let value_poly_id = Self::cp008_parent_visit(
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
                            let body_poly_id = Self::cp008_parent_visit(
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

                            let body_poly_id = Self::cp008_parent_visit(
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
                        let cond_id = Self::cp008_parent_visit(
                            surface,
                            poly,
                            body[0],
                            env,
                            node_map,
                            depth,
                            current_lambda,
                            lambda_captures,
                        )?;
                        let then_id = Self::cp008_parent_visit(
                            surface,
                            poly,
                            body[1],
                            env,
                            node_map,
                            depth,
                            current_lambda,
                            lambda_captures,
                        )?;
                        let else_id = Self::cp008_parent_visit(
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
                let head_poly = Self::cp008_parent_visit(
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
                    body_poly.push(Self::cp008_parent_visit(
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
                let val_poly = Self::cp008_parent_visit(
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
