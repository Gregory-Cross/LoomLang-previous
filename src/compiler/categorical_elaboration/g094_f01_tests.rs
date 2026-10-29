use super::*;
use crate::parser::lexer::Lexer;
use crate::parser::parser::Parser;
use crate::pcg::phases::{binding::BindingResolver, flow::FlowAnalysis, tco_detector};

const NAMED: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{k, fn{inner, {y}, loop{y}}, k{sub{x, 1}}}}}, f{n}}}";
const ANONYMOUS: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{k, fn{_, {y}, loop{y}}, k{sub{x, 1}}}}}, f{n}}}";
const ALIAS: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{saved, loop, let{k, fn{inner, {y}, saved{y}}, k{sub{x, 1}}}}}}, f{n}}}";

fn bind(source: &str) -> BoundGraph {
    let tokens = Lexer::lex(source).expect("real source must lex");
    let surface = Parser::new(tokens)
        .parse_to_pcg_instance()
        .expect("real source must parse");
    let surface = crate::compiler::hir_transform::desugar_match(&surface).unwrap();
    let bound = BindingResolver::resolve(&surface).expect("real source must bind");
    let flow = FlowAnalysis::analyze(&bound).unwrap();
    let tco = tco_detector::detect_tail_calls(&flow).unwrap();
    assert_eq!(bound.nodes.len(), tco.nodes.len());
    for (id, node) in bound.nodes.iter() {
        if let BoundNode::Variable(target) = node {
            assert_eq!(tco.get_node(id), Some(&BoundNode::Variable(*target)));
        }
    }
    tco
}

fn lambda(bound: &BoundGraph, name: Option<&str>) -> BoundId {
    let ids: Vec<_> = bound
        .nodes
        .iter()
        .filter_map(|(id, node)| {
            matches!(node, BoundNode::Lambda { name: actual, .. } if actual.as_deref() == name)
                .then_some(id)
        })
        .collect();
    assert_eq!(ids.len(), 1, "unique source lambda {name:?}");
    ids[0]
}

fn lexical_binder(bound: &BoundGraph, name: &str) -> BoundId {
    let ids: Vec<_> = bound
        .nodes
        .iter()
        .filter_map(|(id, node)| {
            matches!(node, BoundNode::Binder(actual) if actual == name).then_some(id)
        })
        .collect();
    assert_eq!(ids.len(), 1);
    ids[0]
}

fn same_anchor(cat: &CatGraph, id: CatId, bound: &BoundGraph, source: BoundId) -> bool {
    format!("{:?}", cat.provenance.get(id)) == format!("{:?}", bound.provenance.get(source))
}

fn source_curry(
    cat: &CatGraph,
    bound: &BoundGraph,
    source: BoundId,
    capture: BoundId,
) -> (CatId, CatId) {
    let sites: Vec<_> = cat
        .nodes
        .iter()
        .filter_map(|(site, node)| match node {
            CatNode::Curry { func, captures }
                if captures.contains(&capture) && same_anchor(cat, site, bound, source) =>
            {
                Some((site, *func))
            }
            _ => None,
        })
        .collect();
    assert_eq!(sites.len(), 1, "one lexical capture at the source lambda");
    sites[0]
}

fn references_current(cat: &CatGraph, root: CatId) -> bool {
    let mut todo = vec![root];
    let mut seen = BTreeSet::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        match cat.get_node(id).unwrap() {
            CatNode::CurrentClosure => return true,
            CatNode::Compose { outer, inner } => todo.extend([*outer, *inner]),
            CatNode::Fanout { left, right } | CatNode::Case { left, right } => {
                todo.extend([*left, *right])
            }
            CatNode::If {
                cond,
                then_branch,
                else_branch,
            } => todo.extend([*cond, *then_branch, *else_branch]),
            CatNode::Eval { closure, arguments } => {
                todo.push(*closure);
                todo.extend(arguments.iter().copied());
            }
            // A constructed closure has a new current-callable boundary.
            CatNode::Curry { .. } => {}
            _ => {}
        }
    }
    false
}

fn capture_bridge(cat: &CatGraph, nested_site: CatId) -> CatId {
    let bridges: Vec<_> = cat.nodes.iter().filter_map(|(id, node)| {
        let CatNode::Eval { closure, arguments } = node else { return None; };
        if arguments.len() != 1 || cat.get_node(arguments[0]) != Some(&CatNode::CurrentClosure) {
            return None;
        }
        matches!(cat.get_node(*closure), Some(CatNode::Curry { func, .. }) if *func == nested_site)
            .then_some(id)
    }).collect();
    assert_eq!(
        bridges.len(),
        1,
        "capture must be populated by the enclosing CurrentClosure"
    );
    bridges[0]
}

fn require_local_capture(
    source: &str,
    inner_name: Option<&str>,
) -> (BoundGraph, CatGraph, BoundId, CatId, CatId) {
    let bound = bind(source);
    reference_zero_inputs(&bound);
    let outer = lambda(&bound, Some("loop"));
    let inner = lambda(&bound, inner_name);
    assert!(
        !bound.roots.contains(&outer),
        "the discovery is local, not a static root"
    );
    assert!(matches!(
        bound.get_node(outer),
        Some(BoundNode::Lambda {
            is_recursive: true,
            is_tail_recursive: false,
            ..
        })
    ));
    assert!(
        matches!(bound.get_node(inner), Some(BoundNode::Lambda { captures, .. }) if captures.contains(&outer))
    );
    let cat = elaborate(&bound).unwrap_or_else(|e| {
        panic!("G094-F01: exact enclosing binder {outer:?} must elaborate: {e:?}")
    });
    let (site, body) = source_curry(&cat, &bound, inner, outer);
    assert!(matches!(
        cat.capture_source_authorities.get(&(site, outer)),
        Some(CaptureSourceAuthority::LocalLexicalBinder { .. })
    ));
    capture_bridge(&cat, site);
    assert!(
        !cat.nodes
            .iter()
            .any(|(site, node)| same_anchor(&cat, site, &bound, outer)
                && matches!(node, CatNode::Curry { captures, .. } if captures.contains(&outer))),
        "outer self is not stored in its own environment"
    );
    (bound, cat, outer, site, body)
}

#[test]
fn g094_t01_named_capture_exact_outer_self() {
    let (_, cat, _, _, body) = require_local_capture(NAMED, Some("inner"));
    assert!(!references_current(&cat, body));
    assert!(
        !cat.nodes
            .values()
            .any(|n| matches!(n, CatNode::Iterate { .. }))
    );
}

#[test]
fn g094_t01_anonymous_capture_exact_outer_self() {
    let (_, cat, _, _, body) = require_local_capture(ANONYMOUS, None);
    assert!(
        !references_current(&cat, body),
        "the outer callee is a projection, never anonymous-inner CurrentClosure"
    );
    assert!(
        !cat.nodes
            .values()
            .any(|n| matches!(n, CatNode::Iterate { .. }))
    );
}

#[test]
fn g094_t02_explicit_alias_matches_implicit_capture_at_elaboration() {
    // Run the already-valid control first so the parent failure is isolated to
    // the direct reference rather than parsing or the explicit alias route.
    let alias_bound = bind(ALIAS);
    reference_zero_inputs(&alias_bound);
    let alias_cat = elaborate(&alias_bound).expect("explicit saved=self alias already elaborates");
    let saved = lexical_binder(&alias_bound, "saved");
    let inner = lambda(&alias_bound, Some("inner"));
    let (alias_site, alias_body) = source_curry(&alias_cat, &alias_bound, inner, saved);
    assert!(alias_cat.nodes.values().any(|node| matches!(node, CatNode::Eval { arguments, .. } if arguments.len() == 1 && alias_cat.get_node(arguments[0]) == Some(&CatNode::CurrentClosure))));
    let (_, direct_cat, outer, direct_site, direct_body) =
        require_local_capture(NAMED, Some("inner"));
    assert_eq!(
        alias_cat.capture_source_authorities[&(alias_site, saved)],
        direct_cat.capture_source_authorities[&(direct_site, outer)]
    );
    fn shape(cat: &CatGraph, node: CatId) -> String {
        match cat.get_node(node).unwrap() {
            CatNode::Eval { closure, arguments } => format!(
                "eval({},{:?})",
                shape(cat, *closure),
                arguments
                    .iter()
                    .map(|id| shape(cat, *id))
                    .collect::<Vec<_>>()
            ),
            CatNode::Compose { outer, inner } => {
                format!("compose({},{})", shape(cat, *outer), shape(cat, *inner))
            }
            other => format!("{other:?}"),
        }
    }
    assert_eq!(
        shape(&alias_cat, alias_body),
        shape(&direct_cat, direct_body)
    );
}

#[test]
fn g094_t03_nested_current_owner_and_deeper_capture() {
    // Preserving the anonymous closure's boundary distinguishes this repair
    // from propagating the outer recursive_context into its body.
    let (_, cat, _, _, body) = require_local_capture(ANONYMOUS, None);
    assert!(!references_current(&cat, body));

    let own = "fn{main,{n},let{f,fn{loop,{x},if{eq{x,0},0,let{k,fn{inner,{y},if{eq{y,0},loop{0},add{0,inner{sub{y,1}}}}},k{sub{x,1}}}}},f{n}}}";
    let (_, cat, _, site, body) = require_local_capture(own, Some("inner"));
    assert!(cat.recursive_callable_sites[site]);
    assert!(
        references_current(&cat, body),
        "inner own recursion retains inner CurrentClosure"
    );

    let deep = "fn{main,{n},let{f,fn{loop,{x},if{eq{x,0},0,let{m,fn{middle,{z},let{k,fn{_,{y},loop{sub{y,1}}},k{z}}},m{x}}}},f{n}}}";
    let bound = bind(deep);
    reference_zero_inputs(&bound);
    let outer = lambda(&bound, Some("loop"));
    let middle = lambda(&bound, Some("middle"));
    let anonymous = lambda(&bound, None);
    let cat = elaborate(&bound).expect("outer self must cross a lambda with no direct use");
    let (middle_site, _) = source_curry(&cat, &bound, middle, outer);
    capture_bridge(&cat, middle_site);
    let (inner_site, inner_body) = source_curry(&cat, &bound, anonymous, outer);
    assert!(!references_current(&cat, inner_body));
    assert!(matches!(
        cat.capture_source_authorities.get(&(inner_site, outer)),
        Some(CaptureSourceAuthority::LocalLexicalBinder { .. })
    ));
}

#[test]
fn g094_t03_own_recursion_shadowing_static_roots_and_parameter_preservation() {
    let bound = bind("fn{main,{n},let{k,fn{inner,{y},if{eq{y,0},0,add{0,inner{sub{y,1}}}}},k{n}}}");
    reference_zero_inputs(&bound);
    let inner = lambda(&bound, Some("inner"));
    let cat = elaborate(&bound).expect("direct own recursion remains valid");
    assert!(cat.nodes.iter().any(|(site,node)| matches!(node, CatNode::Curry { func, .. } if same_anchor(&cat, site, &bound, inner) && cat.recursive_callable_sites[site] && references_current(&cat,*func))));

    let shadow = "fn{main,{n},let{f,fn{loop,{x},let{k,fn{inner,{loop},loop},k{x}}},f{n}}}";
    let bound = bind(shadow);
    let outer = lambda(&bound, Some("loop"));
    let cat = elaborate(&bound).expect("same-spelled parameter shadows by identity");
    assert!(
        !cat.nodes.values().any(
            |node| matches!(node, CatNode::Curry { captures, .. } if captures.contains(&outer))
        )
    );

    let bound = bind("fn{loop,{x},let{k,fn{_,{y},loop{y}},k{x}}}");
    let outer = lambda(&bound, Some("loop"));
    let cat = elaborate(&bound).expect("top-level references remain static");
    assert!(cat.static_definition_roots.values().any(Option::is_some));
    assert!(
        !cat.nodes.values().any(
            |node| matches!(node, CatNode::Curry { captures, .. } if captures.contains(&outer))
        )
    );

    let bound = bind("fn{main,{x},let{k,fn{_,{y},add{x,y}},k{1}}}");
    let cat = elaborate(&bound).expect("ordinary parameter capture remains valid");
    let x = lexical_binder(&bound, "x");
    assert!(
        cat.nodes
            .values()
            .any(|node| matches!(node, CatNode::Curry { captures, .. } if captures.contains(&x)))
    );
}

#[test]
fn g094_t04_missing_binder_and_malformed_graph_refusals_preserved() {
    for missing in [false, true] {
        let mut bound = BoundGraph::new();
        let binder = if missing {
            BoundId::from_u32(99)
        } else {
            bound.add_node(BoundNode::Binder("loop".into()), SourceAnchor::Synthetic)
        };
        let use_node = bound.add_node(BoundNode::Variable(binder), SourceAnchor::Synthetic);
        bound.mark_as_root(use_node);
        assert!(
            matches!(elaborate(&bound), Err(ElaborationError::UnresolvedBinder { use_node: actual, binder: target, .. }) if actual == use_node && target == binder)
        );
    }
    let mut bound = BoundGraph::new();
    let binder = bound.add_node(BoundNode::Binder("loop".into()), SourceAnchor::Synthetic);
    bound.mark_as_root(binder);
    assert!(
        matches!(elaborate(&bound), Err(ElaborationError::UnexpectedBoundNode { node, kind: BoundNodeKind::Binder, .. }) if node == binder)
    );
}

// A small lexical reference for these scalar source programs. It evaluates
// BoundGraph, not CatGraph or a native backend, and has an explicit step bound.
// The CatGraph assertions separately tie the produced capture to exact identity.
#[derive(Clone)]
enum ReferenceValue {
    I64(i64),
    Bool(bool),
    Closure(BoundId, std::rc::Rc<BTreeMap<BoundId, ReferenceValue>>),
}

fn reference_apply(
    bound: &BoundGraph,
    callable: ReferenceValue,
    args: Vec<ReferenceValue>,
    fuel: &mut usize,
) -> ReferenceValue {
    let ReferenceValue::Closure(id, captured) = callable.clone() else {
        panic!("reference expected callable");
    };
    let BoundNode::Lambda {
        name, params, body, ..
    } = bound.get_node(id).unwrap()
    else {
        unreachable!()
    };
    assert_eq!(params.len(), args.len());
    let mut env = (*captured).clone();
    if name.is_some() {
        env.insert(id, callable);
    }
    env.extend(params.iter().copied().zip(args));
    reference_eval(bound, *body, &env, fuel)
}

fn reference_eval(
    bound: &BoundGraph,
    id: BoundId,
    env: &BTreeMap<BoundId, ReferenceValue>,
    fuel: &mut usize,
) -> ReferenceValue {
    *fuel = fuel.checked_sub(1).expect("finite reference step bound");
    match bound.get_node(id).unwrap() {
        BoundNode::Variable(target) => env.get(target).expect("exact reference binder").clone(),
        BoundNode::Literal(text) => ReferenceValue::I64(text.parse().unwrap()),
        BoundNode::Lambda { .. } => ReferenceValue::Closure(id, std::rc::Rc::new(env.clone())),
        BoundNode::Let {
            pattern,
            value,
            body,
        } => {
            let value = reference_eval(bound, *value, env, fuel);
            let mut body_env = env.clone();
            body_env.insert(*pattern, value);
            reference_eval(bound, *body, &body_env, fuel)
        }
        BoundNode::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let ReferenceValue::Bool(condition) = reference_eval(bound, *condition, env, fuel)
            else {
                panic!("reference condition");
            };
            reference_eval(
                bound,
                if condition {
                    *then_branch
                } else {
                    *else_branch
                },
                env,
                fuel,
            )
        }
        BoundNode::Structure { head, body, .. } => {
            let args: Vec<_> = body
                .iter()
                .map(|id| reference_eval(bound, *id, env, fuel))
                .collect();
            if let Some(BoundNode::HIR(intrinsic)) = bound.get_node(*head) {
                let [ReferenceValue::I64(left), ReferenceValue::I64(right)] = args.as_slice()
                else {
                    panic!("reference binary scalars");
                };
                match intrinsic {
                    Intrinsic::Eq => ReferenceValue::Bool(left == right),
                    Intrinsic::SubChecked => ReferenceValue::I64(left.checked_sub(*right).unwrap()),
                    Intrinsic::AddChecked => ReferenceValue::I64(left.checked_add(*right).unwrap()),
                    other => panic!("unsupported reference intrinsic {other:?}"),
                }
            } else {
                let callable = reference_eval(bound, *head, env, fuel);
                reference_apply(bound, callable, args, fuel)
            }
        }
        other => panic!("unsupported reference node {other:?}"),
    }
}

fn reference_zero_inputs(bound: &BoundGraph) {
    for input in 0..=8 {
        let mut fuel = 10_000;
        let callable = reference_eval(bound, bound.roots[0], &BTreeMap::new(), &mut fuel);
        let result = reference_apply(bound, callable, vec![ReferenceValue::I64(input)], &mut fuel);
        assert!(
            matches!(result, ReferenceValue::I64(0)),
            "finite lexical reference input {input}"
        );
    }
    println!("SOURCE_REFERENCE_EVALUATIONS=9; inputs=0..8; result=0; backend=NOT_RUN");
}
