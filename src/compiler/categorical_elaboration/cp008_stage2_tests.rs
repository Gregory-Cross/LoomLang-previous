use super::*;
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::phases::binding::BindingResolver;
use crate::pcg::types::{DelimiterPair, EscapeAnalysis};
use cranelift_entity::EntityRef;

const LEVELS: usize = 100_000;
const STACK_BYTES: usize = 512 * 1024;

fn compare_graphs(a: &CatGraph, b: &CatGraph) {
    macro_rules! same { ($($field:ident),*) => { $(assert_eq!(format!("{:?}", a.$field), format!("{:?}", b.$field), stringify!($field));)* }; }
    same!(
        nodes,
        provenance,
        names,
        parameter_counts,
        application_argument_counts,
        static_definition_roots,
        source_root_binders,
        source_entries,
        source_entry_references,
        source_applications,
        generated_let_bindings,
        nested_closure_layers,
        source_tail_transfers,
        capture_source_authorities,
        recursive_callable_sites,
        roots,
        source_identity_context,
        source_root_authorities,
        source_authority_required_roots
    );
}
fn add(g: &mut BoundGraph, n: BoundNode) -> BoundId {
    g.add_node(n, SourceAnchor::Synthetic)
}
fn deep() {
    {
        let mut g = BoundGraph::new();
        let head = add(&mut g, BoundNode::HIR(Intrinsic::AddChecked));
        let leaf = add(&mut g, BoundNode::Literal("leaf".into()));
        let mut root = leaf;
        for _ in 0..LEVELS {
            root = add(
                &mut g,
                BoundNode::Structure {
                    head,
                    delim: DelimiterPair::Brace,
                    body: smallvec::smallvec![leaf, root],
                    type_params: SmallVec::new(),
                },
            );
        }
        g.mark_as_root(root);
        let out = elaborate(&g).unwrap();
        assert_eq!(out.nodes.len(), 4 * LEVELS + 1);
        let mut root = out.roots[0];
        for _ in 0..LEVELS {
            let CatNode::Compose { inner, .. } = out.nodes[root] else {
                panic!("missing primitive compose");
            };
            let CatNode::Fanout { left, right } = out.nodes[inner] else {
                panic!("missing right-associated product");
            };
            assert_eq!(out.nodes[left], CatNode::Constant("leaf".into()));
            root = right;
        }
        assert_eq!(out.nodes[root], CatNode::Constant("leaf".into()));
    }
    let mut g = BoundGraph::new();
    let mut root = add(&mut g, BoundNode::Literal("zero-lambda-leaf".into()));
    for _ in 0..LEVELS {
        root = add(
            &mut g,
            BoundNode::Lambda {
                name: None,
                params: SmallVec::new(),
                body: root,
                captures: SmallVec::new(),
                escape_info: EscapeAnalysis::NotAnalyzed,
                is_recursive: false,
                is_tail_recursive: false,
                is_pure: true,
            },
        );
    }
    g.mark_as_root(root);
    let out = elaborate(&g).unwrap();
    assert_eq!(out.nodes.len(), 1);
    assert_eq!(
        out.nodes[out.roots[0]],
        CatNode::Constant("zero-lambda-leaf".into())
    );
}
#[test]
fn cp008_elaboration_deep_small_stack() {
    isolated(
        "compiler::categorical_elaboration::cp008_stage2_tests::cp008_elaboration_deep_small_stack",
        "elaboration",
        deep,
    );
}
#[test]
fn cp008_elaboration_matches_parent_fixtures_and_metadata() {
    for source in [
        include_str!("../../../tests/fixtures/lir/recursive_factorial.loom"),
        include_str!("../../../tests/fixtures/lir/iterate_factorial.loom"),
        include_str!("../../../tests/fixtures/lir/captured_tail_recursion.loom"),
        include_str!("fixtures/returned_callable/A.loom"),
        include_str!("fixtures/returned_callable/B.loom"),
        include_str!("fixtures/returned_callable/CAPTURED.loom"),
        include_str!("fixtures/returned_callable/LET.loom"),
        include_str!("fixtures/returned_callable/NONRECURSIVE.loom"),
        include_str!("fixtures/returned_callable/SCALAR.loom"),
        include_str!("fixtures/returned_callable/TOP.loom"),
        include_str!("fixtures/returned_callable/VARIABLE.loom"),
        "fn{f,{x,y,z},if{x,let{a,y,add{a,z}},f{x,y,z}}}",
        "fn{f,{x},fn{g,{y},add{x,y}}}",
        "tuple_new{1,2,3}",
        "{}",
        "fn{f,{},1}",
    ] {
        let graph = Parser::new(Lexer::lex(source).unwrap())
            .parse_to_pcg_instance()
            .unwrap();
        let graph = crate::compiler::hir_transform::desugar_match(&graph).unwrap();
        let graph = BindingResolver::resolve(&graph).unwrap();
        let graph = crate::pcg::phases::tco_detector::detect_tail_calls(&graph).unwrap();
        match (elaborate(&graph), parent_elaborate(&graph)) {
            (Ok(a), Ok(b)) => compare_graphs(&a, &b),
            (Err(a), Err(b)) => assert_eq!(a, b),
            (a, b) => panic!(
                "different elaboration outcome: current_ok={} parent_ok={}",
                a.is_ok(),
                b.is_ok()
            ),
        }
    }
}
#[test]
fn cp008_elaboration_preserves_errors_and_partial_metadata() {
    let mut g = BoundGraph::new();
    let p = add(&mut g, BoundNode::Binder("x".into()));
    let leaf = add(&mut g, BoundNode::Literal("a".into()));
    let hir = add(&mut g, BoundNode::HIR(Intrinsic::AddChecked));
    let lambda = add(
        &mut g,
        BoundNode::Lambda {
            name: Some("f".into()),
            params: smallvec::smallvec![p],
            body: leaf,
            captures: SmallVec::new(),
            escape_info: EscapeAnalysis::NotAnalyzed,
            is_recursive: true,
            is_tail_recursive: false,
            is_pure: true,
        },
    );
    let v = add(&mut g, BoundNode::Variable(lambda));
    let missing = BoundId::new(1_000_000);
    let empty = add(&mut g, BoundNode::Literal("".into()));
    for body in [
        smallvec::smallvec![],
        smallvec::smallvec![leaf],
        smallvec::smallvec![leaf, leaf],
    ] {
        add(
            &mut g,
            BoundNode::Structure {
                head: empty,
                delim: DelimiterPair::Brace,
                body,
                type_params: SmallVec::new(),
            },
        );
    }
    for children in [
        smallvec::smallvec![],
        smallvec::smallvec![leaf],
        smallvec::smallvec![leaf, missing],
        smallvec::smallvec![missing, leaf],
        smallvec::smallvec![leaf, hir, leaf],
    ] {
        add(
            &mut g,
            BoundNode::Structure {
                head: hir,
                delim: DelimiterPair::Brace,
                body: children,
                type_params: SmallVec::new(),
            },
        );
    }
    add(
        &mut g,
        BoundNode::Structure {
            head: v,
            delim: DelimiterPair::Brace,
            body: smallvec::smallvec![leaf, leaf],
            type_params: SmallVec::new(),
        },
    );
    add(
        &mut g,
        BoundNode::Apply {
            func: v,
            args: leaf,
        },
    );
    add(
        &mut g,
        BoundNode::Apply {
            func: missing,
            args: leaf,
        },
    );
    add(
        &mut g,
        BoundNode::Let {
            pattern: p,
            value: v,
            body: missing,
        },
    );
    let good_let = add(
        &mut g,
        BoundNode::Let {
            pattern: p,
            value: v,
            body: leaf,
        },
    );
    g.generated_form_coordinates
        .insert(good_let, GeneratedFormCoordinateV1::Let { ordinal: 0 });
    add(
        &mut g,
        BoundNode::Let {
            pattern: leaf,
            value: missing,
            body: leaf,
        },
    );
    add(
        &mut g,
        BoundNode::If {
            condition: leaf,
            then_branch: missing,
            else_branch: p,
        },
    );
    add(
        &mut g,
        BoundNode::Constructor {
            name: "C".into(),
            fields: smallvec::smallvec![missing, leaf],
        },
    );
    add(
        &mut g,
        BoundNode::Constructor {
            name: "C".into(),
            fields: smallvec::smallvec![leaf, missing],
        },
    );
    add(
        &mut g,
        BoundNode::Constructor {
            name: "Empty".into(),
            fields: SmallVec::new(),
        },
    );
    add(
        &mut g,
        BoundNode::Structure {
            head: missing,
            delim: DelimiterPair::Brace,
            body: smallvec::smallvec![p],
            type_params: SmallVec::new(),
        },
    );
    let nested = add(
        &mut g,
        BoundNode::Lambda {
            name: None,
            params: smallvec::smallvec![p],
            body: v,
            captures: SmallVec::new(),
            escape_info: EscapeAnalysis::NotAnalyzed,
            is_recursive: false,
            is_tail_recursive: false,
            is_pure: true,
        },
    );
    g.generated_form_coordinates
        .insert(nested, GeneratedFormCoordinateV1::Lambda { ordinal: 0 });
    add(
        &mut g,
        BoundNode::Lambda {
            name: None,
            params: SmallVec::new(),
            body: leaf,
            captures: SmallVec::new(),
            escape_info: EscapeAnalysis::NotAnalyzed,
            is_recursive: true,
            is_tail_recursive: false,
            is_pure: true,
        },
    );
    add(
        &mut g,
        BoundNode::Lambda {
            name: Some("bad_parameter".into()),
            params: smallvec::smallvec![leaf],
            body: missing,
            captures: SmallVec::new(),
            escape_info: EscapeAnalysis::NotAnalyzed,
            is_recursive: false,
            is_tail_recursive: false,
            is_pure: true,
        },
    );
    add(
        &mut g,
        BoundNode::Metadata {
            target: leaf,
            key: "k".into(),
            value: "v".into(),
        },
    );
    add(
        &mut g,
        BoundNode::Drop {
            value: leaf,
            cascade: None,
        },
    );
    add(
        &mut g,
        BoundNode::RcInc {
            value: leaf,
            cascade: None,
        },
    );
    add(&mut g, BoundNode::Variable(missing));
    let ids: Vec<_> = g.nodes.keys().chain([missing]).collect();
    for id in ids {
        for mode in 0..4 {
            let mut a = CatGraph::new();
            let mut b = CatGraph::new();
            let mut left = context(&g, &mut a, lambda, mode);
            let mut right = context(&g, &mut b, lambda, mode);
            let mut env = BinderEnvironment::new();
            env.insert(
                p,
                ProjectionPath {
                    steps: smallvec::smallvec![ProjectionStep::Snd],
                },
                CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
            );
            let tail = (mode == 1).then_some(lambda);
            let recursive = (mode == 2).then_some(lambda);
            let ar = left.abstract_node_with_tail(id, &env, tail, recursive);
            let br = right.cp008_parent_node(id, &env, tail, recursive);
            assert_eq!(ar, br, "node={id:?} mode={mode}");
            assert_eq!(left.pending_static_targets, right.pending_static_targets);
            assert_eq!(left.let_uses, right.let_uses);
            assert_eq!(
                left.selected_callable_values,
                right.selected_callable_values
            );
            assert_eq!(left.selected_let_binders, right.selected_let_binders);
            compare_graphs(left.out, right.out);
        }
    }
}
fn context<'a>(
    g: &'a BoundGraph,
    out: &'a mut CatGraph,
    lambda: BoundId,
    mode: usize,
) -> ElabCtx<'a> {
    ElabCtx {
        src: g,
        out,
        pending_static_targets: Vec::new(),
        selected_roots: if mode == 3 {
            [lambda].into_iter().collect()
        } else {
            BTreeSet::new()
        },
        active_source_root: (mode == 3).then_some(lambda),
        let_uses: BTreeMap::new(),
        selected_callable_values: BTreeMap::new(),
        selected_let_binders: BTreeMap::new(),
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

#[rustfmt::skip]
fn parent_elaborate(graph: &BoundGraph) -> Result<CatGraph, ElaborationError> {
    if let Some(error) = crate::compiler::private_p0_s1::first_production_gate_error(graph)
        .map_err(|error| ElaborationError::PrivateSourceInspection {
            message: error.to_string(),
        })?
    {
        return Err(error.into());
    }
    let capacity = graph.node_count() * 2;
    let mut out = CatGraph::new_with_capacity(capacity);
    out.source_identity_context = graph.source_identity_context.clone();

    let mut ctx = ElabCtx {
        src: graph,
        out: &mut out,
        pending_static_targets: Vec::new(),
        selected_roots: graph
            .roots
            .iter()
            .copied()
            .filter(|root| {
                graph.source_root_authorities.contains_key(root)
                    && matches!(
                        graph.get_node(*root),
                        Some(BoundNode::Lambda {
                            name: Some(_),
                            params,
                            ..
                        }) if !params.is_empty()
                    )
            })
            .collect(),
        active_source_root: None,
        let_uses: BTreeMap::new(),
        selected_callable_values: BTreeMap::new(),
        selected_let_binders: BTreeMap::new(),
    };

    let env = BinderEnvironment::new();
    let old_roots = graph.roots.clone();
    let mut categorical_roots = BTreeMap::new();
    for &root_id in &old_roots {
        ctx.active_source_root = graph
            .source_root_authorities
            .contains_key(&root_id)
            .then_some(root_id);
        let new_root = ctx.cp008_parent_node(root_id, &env, None, None)?;
        categorical_roots.insert(root_id, new_root);
        ctx.out.mark_as_root(new_root);
        if let Some(authority) = graph.source_root_authorities.get(&root_id) {
            ctx.out.source_root_binders.insert(new_root, root_id);
            ctx.out
                .source_root_authorities
                .insert(new_root, authority.clone());
            ctx.out.source_authority_required_roots.insert(new_root);
        } else if graph.source_authority_required_roots.contains(&root_id) {
            return Err(ElaborationError::MissingBoundSourceAuthority { node: root_id });
        }
        let root_metadata = if let BoundNode::Lambda {
            name: Some(n),
            params,
            ..
        } = ctx.bound_node(root_id)?
        {
            Some((n.clone(), params.len()))
        } else {
            None
        };
        if let Some((name, parameter_count)) = root_metadata {
            ctx.out.names[new_root] = name;
            ctx.out.parameter_counts[new_root] = u16::try_from(parameter_count).map_err(|_| {
                ElaborationError::ParameterCountOverflow {
                    node: root_id,
                    count: parameter_count,
                }
            })?;
        }
    }

    for (reference, use_node, target) in ctx.pending_static_targets {
        let target_root = categorical_roots
            .get(&target)
            .copied()
            .ok_or(ElaborationError::InvalidStaticDefinitionTarget { use_node, target })?;
        ctx.out.static_definition_roots[reference] = Some(target_root);
        if ctx.selected_roots.contains(&target) {
            ctx.out
                .source_entry_references
                .insert(reference, target_root);
        }
    }

    Ok(out)
}

#[rustfmt::skip]
impl<'a> ElabCtx<'a> {
    fn cp008_parent_product(
        &mut self,
        children: &[BoundId],
        env: &BinderEnvironment,
        recursive_context: Option<BoundId>,
        provenance: &SourceAnchor,
    ) -> Result<Option<CatId>, ElaborationError> {
        let mut reversed = children.iter().rev();
        let Some(&last) = reversed.next() else {
            return Ok(None);
        };
        let mut product = self.cp008_parent_node(last, env, None, recursive_context)?;
        for &child in reversed {
            let left = self.cp008_parent_node(child, env, None, recursive_context)?;
            product = self.add_cat(
                CatNode::Fanout {
                    left,
                    right: product,
                },
                provenance.clone(),
            );
        }
        Ok(Some(product))
    }

    fn cp008_parent_node(
        &mut self,
        node_id: BoundId,
        env: &BinderEnvironment,
        tail_context: Option<BoundId>,
        recursive_context: Option<BoundId>,
    ) -> Result<CatId, ElaborationError> {
        let node = self.bound_node(node_id)?.clone();
        let anchor = self.source_anchor(node_id)?;

        if let Some(enclosing) = recursive_context
            && enclosing != node_id
            && !self.src.roots.contains(&enclosing)
            && env.get(&enclosing).is_none()
            && matches!(&node, BoundNode::Lambda { .. })
            && self.references_binder(node_id, enclosing)?
        {
            // The enclosing callable is a value at this construction site.
            // Introduce the exact Lambda BoundId as a lexical binder, just as
            // `let {saved, self, nested_lambda}` does for an explicit alias.
            // The nested lambda still establishes its own recursive context.
            let mut capture_env = env.clone();
            self.prefix_environment(&mut capture_env, node_id, &anchor)?;
            capture_env.insert(
                enclosing,
                ProjectionPath {
                    steps: smallvec::smallvec![ProjectionStep::Snd],
                },
                CaptureSourceAuthority::LocalLexicalBinder {
                    lexical_ordinal: u32::try_from(env.order.len()).map_err(|_| {
                        ElaborationError::ParameterCountOverflow {
                            node: enclosing,
                            count: env.order.len(),
                        }
                    })?,
                },
            );
            let value = self.add_cat(CatNode::CurrentClosure, anchor.clone());
            let body = self.cp008_parent_node(
                node_id,
                &capture_env,
                tail_context,
                recursive_context,
            )?;
            let binding = self.add_curry(body, &env.order, env, false, anchor.clone())?;
            return Ok(self.add_cat(
                CatNode::Eval {
                    closure: binding,
                    arguments: smallvec::smallvec![value],
                },
                anchor,
            ));
        }

        match node {
            BoundNode::Lambda {
                name,
                params,
                body,
                is_recursive,
                is_tail_recursive,
                ..
            } => {
                if is_recursive && name.is_none() {
                    return Err(ElaborationError::InvalidRecursiveReference {
                        use_node: node_id,
                        target: node_id,
                        provenance: anchor,
                    });
                }
                let selected_root = self.selected_roots.contains(&node_id);
                if selected_root && !env.order.is_empty() {
                    return Err(ElaborationError::SelectedRootHasLexicalEnvironment {
                        node: node_id,
                    });
                }
                let current_recursive = (is_recursive && name.is_some()).then_some(node_id);
                if params.is_empty() {
                    let result =
                        self.cp008_parent_node(body, env, tail_context, current_recursive)?;
                    self.record_nested_closure_layers(
                        node_id,
                        0,
                        result,
                        SourceEntryRealizationV1::CurriedStages,
                    )?;
                    return Ok(result);
                }

                let mut current_env = env.clone();

                for (parameter_ordinal, &param) in params.iter().enumerate() {
                    if !matches!(self.bound_node(param)?, BoundNode::Binder(_)) {
                        return Err(ElaborationError::InvalidLambdaParameter {
                            lambda: node_id,
                            parameter: param,
                            provenance: anchor,
                        });
                    }
                    self.source_anchor(param)?;
                    self.prefix_environment(&mut current_env, node_id, &anchor)?;

                    current_env.insert(
                        param,
                        ProjectionPath {
                            steps: smallvec::smallvec![ProjectionStep::Snd],
                        },
                        CaptureSourceAuthority::LocalLexicalBinder {
                            lexical_ordinal: u32::try_from(env.order.len() + parameter_ordinal)
                                .map_err(|_| ElaborationError::ParameterCountOverflow {
                                    node: param,
                                    count: env.order.len() + parameter_ordinal,
                                })?,
                        },
                    );
                }

                // Multi-parameter selected entries keep their public unary
                // Curry spine. Iterate is optional, not a public tuple ABI.
                let use_iterate = is_tail_recursive
                    && (!selected_root
                        || (params.len() == 1
                            && crate::pcg::phases::tco_detector::has_only_saturated_tail_self_calls(
                                self.src, node_id,
                            )));
                let target_tail_id = if use_iterate { Some(node_id) } else { None };
                let abs_body = self.cp008_parent_node(
                    body,
                    &current_env,
                    target_tail_id,
                    current_recursive,
                )?;
                if is_recursive && name.is_some() && use_iterate {
                    // Materialize Curry(Iterate(step)): the hidden closure
                    // environment remains constant while the complete user
                    // parameter tuple is loop state.
                    let iterate = self.add_cat(
                        CatNode::Iterate {
                            step: abs_body,
                            capture_components: 1,
                            state_components: u16::try_from(params.len()).map_err(|_| {
                                ElaborationError::ParameterCountOverflow {
                                    node: node_id,
                                    count: params.len(),
                                }
                            })?,
                        },
                        anchor.clone(),
                    );
                    let result = self.add_curry(iterate, &env.order, env, true, anchor)?;
                    if selected_root {
                        self.record_source_entry(
                            node_id,
                            &params,
                            result,
                            SourceEntryRealizationV1::SaturatedUnaryIterate,
                        )?;
                    }
                    self.record_nested_closure_layers(
                        node_id,
                        params.len(),
                        result,
                        SourceEntryRealizationV1::SaturatedUnaryIterate,
                    )?;
                    return Ok(result);
                }

                // Currying proceeds from the final parameter outward. The
                // inner helper captures the outer lexical context plus every
                // already-applied parameter; each wrapping curry removes one
                // more parameter. This preserves deterministic lexical order.
                let layer_environment = |applied_parameters: usize| -> Result<_, ElaborationError> {
                    let mut layer = current_env.clone();
                    if applied_parameters > 0 {
                        for (capture_ordinal, binder) in env.order.iter().copied().enumerate() {
                            layer.capture_sources[binder] =
                                Some(CaptureSourceAuthority::CurrentEnvironmentSlot {
                                    capture_ordinal: u32::try_from(capture_ordinal).map_err(
                                        |_| ElaborationError::ParameterCountOverflow {
                                            node: binder,
                                            count: capture_ordinal,
                                        },
                                    )?,
                                });
                        }
                        for (parameter_ordinal, binder) in
                            params.iter().copied().take(applied_parameters).enumerate()
                        {
                            layer.capture_sources[binder] =
                                Some(CaptureSourceAuthority::LocalLexicalBinder {
                                    lexical_ordinal: u32::try_from(
                                        env.order.len() + parameter_ordinal,
                                    )
                                    .map_err(|_| ElaborationError::ParameterCountOverflow {
                                        node: binder,
                                        count: env.order.len() + parameter_ordinal,
                                    })?,
                                });
                        }
                    } else {
                        for binder in &env.order {
                            layer.capture_sources[*binder] = env.capture_sources[*binder];
                        }
                    }
                    Ok(layer)
                };
                let mut applied_parameters = params.len() - 1;
                let mut curry_captures = current_env.order.clone();
                curry_captures.pop();
                let authority_environment = layer_environment(applied_parameters)?;
                let mut result = self.add_curry(
                    abs_body,
                    &curry_captures,
                    &authority_environment,
                    is_recursive && name.is_some() && !selected_root,
                    anchor.clone(),
                )?;

                if params.len() > 1 {
                    for _ in 1..params.len() {
                        applied_parameters -= 1;
                        curry_captures.pop();
                        let authority_environment = layer_environment(applied_parameters)?;
                        result = self.add_curry(
                            result,
                            &curry_captures,
                            &authority_environment,
                            false,
                            anchor.clone(),
                        )?;
                    }
                }

                if selected_root {
                    self.record_source_entry(
                        node_id,
                        &params,
                        result,
                        SourceEntryRealizationV1::CurriedStages,
                    )?;
                }
                self.record_nested_closure_layers(
                    node_id,
                    params.len(),
                    result,
                    SourceEntryRealizationV1::CurriedStages,
                )?;

                if tail_context.is_some() {
                    // A constructed callable terminates the enclosing Iterate.
                    let inl = self.add_cat(CatNode::Inl, anchor.clone());
                    Ok(self.add_cat(
                        CatNode::Compose {
                            outer: inl,
                            inner: result,
                        },
                        anchor,
                    ))
                } else {
                    Ok(result)
                }
            }

            BoundNode::Variable(binder_id) => {
                let mut res = if self.selected_roots.contains(&binder_id) {
                    let BoundNode::Lambda {
                        name: Some(name),
                        params,
                        ..
                    } = self.bound_node(binder_id)?
                    else {
                        return Err(ElaborationError::InvalidStaticDefinitionTarget {
                            use_node: node_id,
                            target: binder_id,
                        });
                    };
                    let name = name.clone();
                    let parameter_count = params.len();
                    let reference = self.add_cat(CatNode::Constant(name), anchor.clone());
                    self.selected_callable_values
                        .insert(reference, parameter_count);
                    self.pending_static_targets
                        .push((reference, node_id, binder_id));
                    reference
                } else if recursive_context == Some(binder_id) {
                    if !matches!(
                        self.bound_node(binder_id)?,
                        BoundNode::Lambda {
                            name: Some(_),
                            is_recursive: true,
                            ..
                        }
                    ) {
                        return Err(ElaborationError::InvalidRecursiveReference {
                            use_node: node_id,
                            target: binder_id,
                            provenance: anchor,
                        });
                    }
                    self.add_cat(CatNode::CurrentClosure, anchor.clone())
                } else if let Some(path) = env.get(&binder_id) {
                    let projection = self.projection(node_id, binder_id, path, &anchor)?;
                    if let Some(uses) = self.let_uses.get_mut(&binder_id) {
                        uses.push(projection);
                    }
                    if let Some(remaining) = self.selected_let_binders.get(&binder_id).copied() {
                        self.selected_callable_values.insert(projection, remaining);
                    }
                    projection
                } else {
                    match self.src.get_node(binder_id) {
                        Some(BoundNode::Lambda {
                            name: Some(name), ..
                        }) if self.src.roots.contains(&binder_id) => {
                            self.source_anchor(binder_id)?;
                            let reference =
                                self.add_cat(CatNode::Constant(name.clone()), anchor.clone());
                            self.pending_static_targets
                                .push((reference, node_id, binder_id));
                            reference
                        }
                        Some(_) | None => {
                            return Err(ElaborationError::UnresolvedBinder {
                                use_node: node_id,
                                binder: binder_id,
                                provenance: anchor,
                            });
                        }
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

            BoundNode::Binder(_) => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::Binder,
                provenance: anchor,
            }),

            BoundNode::HIR(intrinsic) => {
                if let Some(identity) =
                    crate::pcg::private_p0_s1::PrivateP0BindingIdentity::from_intrinsic(&intrinsic)
                {
                    return Err(crate::compiler::private_p0_s1::gate_error(identity, anchor, Some(node_id),
                        crate::compiler::errors::PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat).into());
                }
                let mut res = self.add_cat(intrinsic_node(&intrinsic)?, anchor.clone());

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
                    if let BoundNode::Variable(v_id) = self.bound_node(head)? {
                        if *v_id == target_id
                            && crate::pcg::phases::tco_detector::self_call_is_saturated(
                                self.src, target_id, node_id,
                            )
                        {
                            let arg_eval = if body.is_empty() {
                                self.add_cat(CatNode::Unit, anchor.clone())
                            } else if body.len() == 1 {
                                let only = *body
                                    .first()
                                    .ok_or(ElaborationError::MissingBoundNode { node: head })?;
                                self.cp008_parent_node(only, env, None, recursive_context)?
                            } else {
                                self.cp008_parent_product(
                                    &body,
                                    env,
                                    recursive_context,
                                    &anchor,
                                )?
                                .ok_or(ElaborationError::MissingBoundNode { node: head })?
                            };
                            let inr = self.add_cat(CatNode::Inr, anchor.clone());
                            let transfer = self.add_cat(
                                CatNode::Compose {
                                    outer: inr,
                                    inner: arg_eval,
                                },
                                anchor,
                            );
                            if self.selected_roots.contains(&target_id) {
                                self.out.source_tail_transfers.push(SourceTailTransferV1 {
                                    source_owner: target_id,
                                    source: node_id,
                                    target: target_id,
                                    actuals: Box::new([arg_eval]),
                                    transfer,
                                });
                            }
                            return Ok(transfer);
                        }
                    }
                }

                let abs_head = self.cp008_parent_node(head, env, None, recursive_context)?;
                let is_primitive = matches!(self.bound_node(head)?, BoundNode::HIR(_));

                if self.selected_callable_values.contains_key(&abs_head) {
                    let actuals = body
                        .iter()
                        .map(|argument| {
                            self.cp008_parent_node(*argument, env, None, recursive_context)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let mut result =
                        self.source_application(node_id, abs_head, actuals, anchor.clone())?;
                    if tail_context.is_some() {
                        let inl = self.add_cat(CatNode::Inl, anchor.clone());
                        result = self.add_cat(
                            CatNode::Compose {
                                outer: inl,
                                inner: result,
                            },
                            anchor,
                        );
                    }
                    return Ok(result);
                }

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
                        if self.generated_is_empty_constant(node_id, abs_head)? {
                            return Ok(unit);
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
                    let only = *body
                        .first()
                        .ok_or(ElaborationError::MissingBoundNode { node: head })?;
                    let abs_arg =
                        self.cp008_parent_node(only, env, None, recursive_context)?;
                    if is_primitive {
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: abs_arg,
                            },
                            anchor.clone(),
                        )
                    } else {
                        if self.generated_is_empty_constant(node_id, abs_head)? {
                            return Ok(abs_arg);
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
                    let is_product = self.generated_is_empty_constant(node_id, abs_head)?;
                    if is_primitive || is_product {
                        let current_product = self
                            .cp008_parent_product(
                                &body,
                                env,
                                recursive_context,
                                &anchor,
                            )?
                            .ok_or(ElaborationError::MissingBoundNode { node: head })?;
                        if is_product {
                            return Ok(current_product);
                        }
                        self.add_cat(
                            CatNode::Compose {
                                outer: abs_head,
                                inner: current_product,
                            },
                            anchor.clone(),
                        )
                    } else {
                        let arguments = body
                            .iter()
                            .map(|argument| {
                                self.cp008_parent_node(
                                    *argument,
                                    env,
                                    None,
                                    recursive_context,
                                )
                            })
                            .collect::<Result<SmallVec<[CatId; 4]>, ElaborationError>>()?;
                        self.add_cat(
                            CatNode::Eval {
                                closure: abs_head,
                                arguments,
                            },
                            anchor.clone(),
                        )
                    }
                };

                if matches!(self.out.get_node(res), Some(CatNode::Eval { .. })) {
                    // The source owns logical arity, including zero versus one
                    // Unit and one product versus several whole arguments.
                    self.out.application_argument_counts[res] = Some(body.len());
                }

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
                    self.cp008_parent_node(condition, env, None, recursive_context)?;
                let abs_then = self.cp008_parent_node(
                    then_branch,
                    env,
                    tail_context,
                    recursive_context,
                )?;
                let abs_else = self.cp008_parent_node(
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

            BoundNode::Let {
                pattern,
                value,
                body,
            } => {
                if !matches!(self.bound_node(pattern)?, BoundNode::Binder(_)) {
                    return Err(ElaborationError::InvalidLetBinder {
                        let_node: node_id,
                        binder: pattern,
                        provenance: anchor,
                    });
                }
                self.source_anchor(pattern)?;

                let abs_value =
                    self.cp008_parent_node(value, env, None, recursive_context)?;
                if self.active_source_root.is_some() {
                    self.let_uses.insert(pattern, Vec::new());
                }
                if let Some(remaining) = self.selected_callable_values.get(&abs_value).copied() {
                    self.selected_let_binders.insert(pattern, remaining);
                }
                let mut body_env = env.clone();
                self.prefix_environment(&mut body_env, node_id, &anchor)?;
                body_env.insert(
                    pattern,
                    ProjectionPath {
                        steps: smallvec::smallvec![ProjectionStep::Snd],
                    },
                    CaptureSourceAuthority::LocalLexicalBinder {
                        lexical_ordinal: u32::try_from(env.order.len()).map_err(|_| {
                            ElaborationError::ParameterCountOverflow {
                                node: pattern,
                                count: env.order.len(),
                            }
                        })?,
                    },
                );
                let abs_body =
                    self.cp008_parent_node(body, &body_env, tail_context, recursive_context)?;
                self.selected_let_binders.remove(&pattern);
                let curried_body =
                    self.add_curry(abs_body, &env.order, env, false, anchor.clone())?;

                let invocation = self.add_cat(
                    CatNode::Eval {
                        closure: curried_body,
                        arguments: smallvec::smallvec![abs_value],
                    },
                    anchor,
                );
                if let Some(source_owner) = self.active_source_root {
                    let uses = self.let_uses.remove(&pattern).unwrap_or_default();
                    let Some(GeneratedFormCoordinateV1::Let { ordinal }) =
                        self.src.generated_form_coordinates.get(&node_id)
                    else {
                        return Err(ElaborationError::InvalidGeneratedFormCoordinate {
                            source_owner,
                            node: node_id,
                        });
                    };
                    self.out.generated_let_bindings.push(GeneratedLetBindingV1 {
                        source_owner,
                        source: node_id,
                        occurrence: *ordinal,
                        binder: pattern,
                        value: abs_value,
                        construction: curried_body,
                        invocation,
                        parameter_ordinal: 0,
                        uses: uses.into_boxed_slice(),
                    });
                }
                Ok(invocation)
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

                    let current_product = self
                        .cp008_parent_product(
                            &fields,
                            env,
                            recursive_context,
                            &anchor,
                        )?
                        .ok_or(ElaborationError::MissingBoundNode { node: node_id })?;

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
                // BindingResolver's selected textual path produces Structure.
                // Do not silently apply its saturation rule to a packed fixture.
                if let Some(owner) = self.active_source_root {
                    return Err(ElaborationError::UnsupportedSelectedApply {
                        owner,
                        node: node_id,
                    });
                }
                if let Some(target_id) = tail_context {
                    if let BoundNode::Variable(v_id) = self.bound_node(func)? {
                        if *v_id == target_id {
                            let arg_eval =
                                self.cp008_parent_node(args, env, None, recursive_context)?;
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

                let f = self.cp008_parent_node(func, env, None, recursive_context)?;
                let a = self.cp008_parent_node(args, env, None, recursive_context)?;
                let is_primitive = matches!(self.bound_node(func)?, BoundNode::HIR(_));

                // Preserve the source application boundary independently of
                // the packed categorical argument value. The callee must not
                // later be consulted to decide zero-vs-Unit or product
                // grouping.
                let logical_argument_count = match self.bound_node(args)? {
                    BoundNode::Structure { body, .. } => body.len(),
                    _ => 1,
                };

                let mut res = if is_primitive {
                    self.add_cat(CatNode::Compose { outer: f, inner: a }, anchor.clone())
                } else {
                    let application = self.add_cat(
                        CatNode::Eval {
                            closure: f,
                            arguments: smallvec::smallvec![a],
                        },
                        anchor.clone(),
                    );
                    self.out.application_argument_counts[application] =
                        Some(logical_argument_count);
                    application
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

            BoundNode::Metadata { .. } => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::Metadata,
                provenance: anchor,
            }),
            BoundNode::Drop { .. } => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::Drop,
                provenance: anchor,
            }),
            BoundNode::RcInc { .. } => Err(ElaborationError::UnexpectedBoundNode {
                node: node_id,
                kind: BoundNodeKind::RcInc,
                provenance: anchor,
            }),
        }
    }
}
