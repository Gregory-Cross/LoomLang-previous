//! CP008, Codex C 0469's findings (Claude Q 0039): the worklist hint walk
//! and the context-link unwind against the parent's own code. The reference
//! half is df09857's recursive `constrain_from_structure` and its
//! `derive_all`, `infer_definition` and `unwind_inference`, copied verbatim
//! and only renamed, so results, bindings, every rendering, chains and first
//! errors are compared with the parent's code in one build.
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::primitive::PrimitiveId;

type Derived = (
    Vec<(DefId, SemanticType, SemanticType)>,
    Vec<(MonoCatId, DefinitionTypes)>,
);

impl Derivation<'_> {
    /// df09857's `Derivation::constrain_from_structure`, renamed.
    fn c469_reference_walk(
        &mut self,
        semantic: SemanticType,
        structure: StructureId,
        structures: &StructureGraph,
    ) -> Result<()> {
        let Some(concrete) = structures.nodes.get(structure) else {
            // Earlier front-end phases may still carry provisional structure
            // IDs from a graph that has not been materialized yet. Such IDs
            // are not semantic annotations and therefore provide no hint.
            return Ok(());
        };
        match concrete {
            ConcreteStructure::Unit => self.solver.unify(semantic, SemanticType::Unit),
            ConcreteStructure::Scalar(ScalarStructure::I64) => {
                self.solver.unify(semantic, SemanticType::I64)
            }
            ConcreteStructure::Scalar(ScalarStructure::Bool) => {
                self.solver.unify(semantic, SemanticType::Bool)
            }
            ConcreteStructure::Product { fields } => {
                let semantic_fields = flatten_product(self.solver.resolve(semantic));
                if semantic_fields.len() != fields.len() {
                    bail!(
                        "signature shape mismatch: semantic value has {} fields but concrete structure has {}",
                        semantic_fields.len(),
                        fields.len()
                    );
                }
                for (semantic, structure) in semantic_fields.into_iter().zip(fields) {
                    self.c469_reference_walk(semantic, *structure, structures)?;
                }
                Ok(())
            }
            ConcreteStructure::Sum { variants } => {
                let semantic = self.solver.resolve(semantic);
                let SemanticType::Sum(semantic_variants) = semantic else {
                    bail!("signature shape mismatch: expected semantic sum, got {semantic:?}");
                };
                if semantic_variants.len() != variants.len() {
                    bail!(
                        "signature shape mismatch: semantic sum has {} variants but concrete structure has {}",
                        semantic_variants.len(),
                        variants.len()
                    );
                }
                for (semantic, structure) in semantic_variants.into_iter().zip(variants) {
                    self.c469_reference_walk(semantic, *structure, structures)?;
                }
                Ok(())
            }
            ConcreteStructure::Closure => Ok(()),
            ConcreteStructure::Carrier => {
                bail!("unsupported carrier signature hint")
            }
        }
    }

    /// df09857's `Derivation::derive_all`, renamed, calling the renamed
    /// `infer_definition` below.
    fn c469_reference_derive_all(&mut self) -> Result<Derived> {
        let definitions = self.module.definitions.keys().collect::<Vec<_>>();
        for definition in &definitions {
            self.c469_reference_infer_definition(*definition)?;
        }

        let definitions = definitions
            .into_iter()
            .map(|definition| {
                let types = self.definition_types(definition)?;
                let name = &self.module.definitions[definition].name;
                let input = self
                    .solver
                    .concrete(types.input, &format!("input of '{name}'"))?;
                let output = self
                    .solver
                    .concrete(types.output, &format!("output of '{name}'"))?;
                Ok((definition, input, output))
            })
            .collect::<Result<Vec<_>>>()?;
        let nodes = self
            .nodes
            .iter()
            .filter_map(|(node, types)| types.clone().map(|types| (node, types)))
            .map(|(node, types)| {
                Ok((
                    node,
                    DefinitionTypes {
                        input: self
                            .solver
                            .concrete(types.input, &format!("input of node {node:?}"))?,
                        output: self
                            .solver
                            .concrete(types.output, &format!("output of node {node:?}"))?,
                    },
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((definitions, nodes))
    }

    /// df09857's `Derivation::infer_definition`, renamed.
    fn c469_reference_infer_definition(&mut self, definition: DefId) -> Result<SemanticType> {
        let mut steps = vec![InferStep::Definition(definition)];
        let mut values = Vec::new();
        // One cycle set per definition being derived; the recursive form
        // passed a fresh set to each definition's root.
        let mut cycles = Vec::new();
        while let Some(step) = steps.pop() {
            if let Err(error) = self.infer_step(step, &mut steps, &mut values, &mut cycles) {
                return Err(self.c469_reference_unwind(error, steps));
            }
        }
        Ok(values.pop().expect("definition result"))
    }

    /// df09857's `Derivation::unwind_inference`, renamed: one anyhow context
    /// per pending definition.
    fn c469_reference_unwind(
        &mut self,
        mut error: anyhow::Error,
        steps: Vec<InferStep>,
    ) -> anyhow::Error {
        for step in steps.into_iter().rev() {
            if let InferStep::DefinitionExit { definition, .. } = step {
                self.visiting_definitions.remove(&definition);
                error = error.context(format!(
                    "while deriving definition '{}'",
                    self.module.definitions[definition].name
                ));
            }
        }
        error
    }
}

struct C469Rng(u64);

impl C469Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

/// True when std captures backtraces (RUST_BACKTRACE or RUST_LIB_BACKTRACE).
/// The replaced chain printed the cause's backtrace in `{:?}` and the links
/// print one captured where they were made, so `{:?}` is compared only when
/// no backtrace is captured.
fn c469_backtraces() -> bool {
    matches!(
        std::backtrace::Backtrace::capture().status(),
        std::backtrace::BacktraceStatus::Captured
    )
}

/// Every rendering of an error the replaced chain offered.
fn c469_renderings(error: &anyhow::Error, backtraces: bool) -> Vec<String> {
    let mut seen = vec![
        error.to_string(),
        format!("{error:#}"),
        format!("{error:#?}"),
        error.root_cause().to_string(),
        error.chain().count().to_string(),
    ];
    if !backtraces {
        seen.push(format!("{error:?}"));
    }
    for cause in error.chain() {
        seen.push(cause.to_string());
        seen.push(format!("{cause:#?}"));
        if !backtraces {
            seen.push(format!("{cause:?}"));
        }
    }
    seen
}

#[derive(Debug, PartialEq, thiserror::Error)]
#[error("typed cause {0}")]
struct C469Typed(u32);

#[derive(Debug, thiserror::Error)]
#[error("cause over a std source\nwith a second line")]
struct C469WithSource(#[source] C469Typed);

fn c469_cause(kind: usize) -> anyhow::Error {
    match kind {
        0 => anyhow!("plain cause"),
        1 => anyhow!("first line\nsecond line"),
        2 => anyhow::Error::new(C469Typed(7)),
        3 => anyhow::Error::new(C469Typed(8)).context("an inner anyhow context"),
        _ => anyhow::Error::new(C469WithSource(C469Typed(9))),
    }
}

#[test]
fn c469_context_links_read_as_the_anyhow_chain() {
    let backtraces = c469_backtraces();
    let names = [
        "while deriving definition 'inner'",
        "while deriving definition 'q\"uo\\te\nnext \u{e9}'",
        "while deriving definition ''",
        "while deriving definition 'outer'",
    ];
    let mut compared = 0;
    for kind in 0..5 {
        for frames in 0..=names.len() {
            let contexts = names[..frames]
                .iter()
                .map(|name| name.to_string())
                .collect::<Vec<_>>();
            let linked = DefinitionContext::wrap(c469_cause(kind), contexts.clone());
            let chained = contexts
                .into_iter()
                .fold(c469_cause(kind), |error, context| error.context(context));
            assert_eq!(
                c469_renderings(&linked, backtraces),
                c469_renderings(&chained, backtraces),
                "cause {kind} under {frames} contexts"
            );
            let typed = |error: &anyhow::Error| {
                error
                    .chain()
                    .find_map(|cause| cause.downcast_ref::<C469Typed>())
                    .map(|typed| typed.0)
            };
            assert_eq!(typed(&linked), typed(&chained));
            compared += 1;
        }
    }
    // Without a context the cause is returned as is: anyhow's own downcast
    // still reaches it.
    let bare = DefinitionContext::wrap(anyhow::Error::new(C469Typed(3)), Vec::new());
    assert_eq!(bare.downcast_ref::<C469Typed>(), Some(&C469Typed(3)));
    println!("C469 context_links compared={compared} backtraces={backtraces}");
}

fn c469_definition(name: &str, root: MonoCatId, parameters: u16) -> MonoCatDefinition {
    MonoCatDefinition {
        name: name.into(),
        kind: DefinitionKind::Function,
        user_parameter_count: parameters,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    }
}

fn c469_node(graph: &mut MonoCatGraph, node: MonoCatNode) -> MonoCatId {
    graph.add_node(node, SourceAnchor::Synthetic)
}

/// `length + 1` functions, each applying the next, the last a non-numeric
/// constant.
fn c469_failing_chain(length: u32) -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let mut roots = Vec::new();
    for index in 0..length {
        let args = c469_node(&mut graph, MonoCatNode::CatIdentity);
        roots.push(c469_node(
            &mut graph,
            MonoCatNode::CatApplyStatic {
                callee: DefId::from_u32(index + 1),
                args,
            },
        ));
    }
    roots.push(c469_node(
        &mut graph,
        MonoCatNode::CatConstant("not_numeric".into()),
    ));
    let mut module = MonoCatModule::new(graph);
    for (index, root) in roots.into_iter().enumerate() {
        module
            .definitions
            .push(c469_definition(&format!("link{index}"), root, 1));
    }
    module
}

/// `outer` applies `inner`; `inner` negates a pair: a shape error inside the
/// callee, under both contexts.
fn c469_nested_shape_error() -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let args = c469_node(&mut graph, MonoCatNode::CatIdentity);
    let outer_root = c469_node(
        &mut graph,
        MonoCatNode::CatApplyStatic {
            callee: DefId::from_u32(1),
            args,
        },
    );
    let left = c469_node(&mut graph, MonoCatNode::CatIdentity);
    let right = c469_node(&mut graph, MonoCatNode::CatIdentity);
    let pair = c469_node(&mut graph, MonoCatNode::CatFanout { left, right });
    let negate = c469_node(
        &mut graph,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64NegWrapping,
            arity: 1,
        },
    );
    let inner_root = c469_node(
        &mut graph,
        MonoCatNode::CatCompose {
            outer: negate,
            inner: pair,
        },
    );
    let mut module = MonoCatModule::new(graph);
    module
        .definitions
        .push(c469_definition("outer", outer_root, 1));
    module
        .definitions
        .push(c469_definition("inner", inner_root, 1));
    module
}

/// `caller` applies `pair`; `pair` returns `(pair(x), 1)`, so its own final
/// unification fails, under the caller's context only.
fn c469_final_unification_error() -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let args = c469_node(&mut graph, MonoCatNode::CatIdentity);
    let caller_root = c469_node(
        &mut graph,
        MonoCatNode::CatApplyStatic {
            callee: DefId::from_u32(1),
            args,
        },
    );
    let self_args = c469_node(&mut graph, MonoCatNode::CatIdentity);
    let left = c469_node(
        &mut graph,
        MonoCatNode::CatApplyStatic {
            callee: DefId::from_u32(1),
            args: self_args,
        },
    );
    let right = c469_node(&mut graph, MonoCatNode::CatConstant("1".into()));
    let pair_root = c469_node(&mut graph, MonoCatNode::CatFanout { left, right });
    let mut module = MonoCatModule::new(graph);
    module
        .definitions
        .push(c469_definition("caller", caller_root, 1));
    module
        .definitions
        .push(c469_definition("pair", pair_root, 1));
    module
}

/// `caller` applies `dangling`, whose root names a missing static target:
/// a typed cause under both contexts.
fn c469_dangling_target_error() -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let args = c469_node(&mut graph, MonoCatNode::CatIdentity);
    let caller_root = c469_node(
        &mut graph,
        MonoCatNode::CatApplyStatic {
            callee: DefId::from_u32(1),
            args,
        },
    );
    let reference = c469_node(&mut graph, MonoCatNode::CatConstant("missing".into()));
    let mut module = MonoCatModule::new(graph);
    module
        .definitions
        .push(c469_definition("caller", caller_root, 1));
    module
        .definitions
        .push(c469_definition("dangling", reference, 1));
    module.static_definition_targets[reference] = Some(DefId::from_u32(99));
    module
}

type C469View = (
    Vec<String>,
    Option<MissingStaticDefinitionTarget>,
    usize,
    String,
);

fn c469_view(derivation: &Derivation, result: &Result<Derived>, backtraces: bool) -> C469View {
    let (renderings, typed) = match result {
        Ok((definitions, nodes)) => (
            vec![format!("OK {definitions:?}"), nodes.len().to_string()],
            None,
        ),
        Err(error) => (
            c469_renderings(error, backtraces),
            error
                .chain()
                .find_map(|cause| cause.downcast_ref::<MissingStaticDefinitionTarget>())
                .map(|typed| MissingStaticDefinitionTarget {
                    node: typed.node,
                    definition: typed.definition,
                }),
        ),
    };
    (
        renderings,
        typed,
        derivation.visiting_definitions.len(),
        format!("{:?}", derivation.solver.bindings),
    )
}

#[test]
fn c469_unwind_matches_the_recursive_contexts() {
    let backtraces = c469_backtraces();
    let mut modules = (0..=4)
        .map(|length| {
            (
                format!("failing_chain_{length}"),
                c469_failing_chain(length),
            )
        })
        .collect::<Vec<_>>();
    modules.push(("nested_shape_error".into(), c469_nested_shape_error()));
    modules.push((
        "final_unification_error".into(),
        c469_final_unification_error(),
    ));
    modules.push(("dangling_target_error".into(), c469_dangling_target_error()));
    for (name, module) in &modules {
        let structures = StructureGraph::new();
        let mut linked = Derivation::new(module, &structures).unwrap();
        let linked_result = linked.derive_all();
        let mut chained = Derivation::new(module, &structures).unwrap();
        let chained_result = chained.c469_reference_derive_all();
        let linked_view = c469_view(&linked, &linked_result, backtraces);
        let chained_view = c469_view(&chained, &chained_result, backtraces);
        assert!(linked_result.is_err(), "{name} must be rejected");
        assert_eq!(
            linked_view, chained_view,
            "{name}: links differ from the anyhow chain"
        );
        println!(
            "C469 unwind {name}: {}",
            linked_view.0[1].chars().take(160).collect::<String>()
        );
    }
    // The dangling target is found by the chain-based downcast.
    let structures = StructureGraph::new();
    let module = c469_dangling_target_error();
    let mut derivation = Derivation::new(&module, &structures).unwrap();
    let error = derivation.derive_all().unwrap_err();
    assert_eq!(
        error
            .chain()
            .find_map(|cause| cause.downcast_ref::<MissingStaticDefinitionTarget>())
            .map(|typed| typed.definition),
        Some(DefId::from_u32(99))
    );
}

/// Applies `prebind` unifications, then `hints` in order, stopping at the
/// first error as `Derivation::new` does, with either walk, on a fresh
/// derivation with `variables` fresh variables.
fn c469_apply(
    reference: bool,
    variables: usize,
    prebind: &[(SemanticType, SemanticType)],
    hints: &[(SemanticType, StructureId)],
    structures: &StructureGraph,
) -> (String, Vec<Option<SemanticType>>) {
    let module = MonoCatModule::new(MonoCatGraph::new());
    let empty = StructureGraph::new();
    let mut derivation = Derivation::new(&module, &empty).unwrap();
    for _ in 0..variables {
        derivation.solver.fresh();
    }
    for (left, right) in prebind {
        let _ = derivation.solver.unify(left.clone(), right.clone());
    }
    let mut result = Ok(());
    for (semantic, structure) in hints {
        result = if reference {
            derivation.c469_reference_walk(semantic.clone(), *structure, structures)
        } else {
            derivation.constrain_from_structure(semantic.clone(), *structure, structures)
        };
        if result.is_err() {
            break;
        }
    }
    let result = match result {
        Ok(()) => "OK".to_string(),
        Err(error) => format!("ERR {error:#}"),
    };
    (result, derivation.solver.bindings.clone())
}

fn c469_shapes(shapes: Vec<ConcreteStructure>) -> StructureGraph {
    let mut structures = StructureGraph::new();
    for shape in shapes {
        structures.nodes.push(shape);
    }
    structures
}

fn c469_ids(ids: &[u32]) -> smallvec::SmallVec<[StructureId; 4]> {
    ids.iter().map(|id| StructureId::from_u32(*id)).collect()
}

fn c469_var(variable: usize) -> SemanticType {
    SemanticType::Variable(variable)
}

fn c469_pair(left: SemanticType, right: SemanticType) -> SemanticType {
    SemanticType::Product(vec![left, right].into())
}

#[test]
fn c469_hint_walk_named_cases_match_the_recursive_walk() {
    let product = |ids: &[u32]| ConcreteStructure::Product {
        fields: c469_ids(ids),
    };
    let i64_shape = ConcreteStructure::Scalar(ScalarStructure::I64);
    let bool_shape = ConcreteStructure::Scalar(ScalarStructure::Bool);
    let cases = vec![
        (
            "one scalar node binds two independent variables",
            c469_shapes(vec![i64_shape.clone(), product(&[0, 0])]),
            (c469_pair(c469_var(0), c469_var(1)), 1),
            "OK",
            vec![Some(SemanticType::I64), Some(SemanticType::I64)],
        ),
        (
            "a missing first hint still lets the second bind",
            c469_shapes(vec![i64_shape.clone(), product(&[7, 0])]),
            (c469_pair(c469_var(0), c469_var(1)), 1),
            "OK",
            vec![None, Some(SemanticType::I64)],
        ),
        (
            "the first mismatch keeps the bindings made before it",
            c469_shapes(vec![
                i64_shape.clone(),
                bool_shape.clone(),
                product(&[1, 1]),
                product(&[0, 2]),
            ]),
            (c469_pair(c469_var(0), c469_var(1)), 3),
            "ERR signature shape mismatch: semantic value has 1 fields but concrete structure has 2",
            vec![Some(SemanticType::I64), None],
        ),
        (
            "a sum hint binds its variants in order",
            c469_shapes(vec![
                i64_shape.clone(),
                bool_shape.clone(),
                ConcreteStructure::Sum {
                    variants: c469_ids(&[0, 1]),
                },
            ]),
            (SemanticType::Sum(vec![c469_var(0), c469_var(1)].into()), 2),
            "OK",
            vec![Some(SemanticType::I64), Some(SemanticType::Bool)],
        ),
        (
            "an unsupported value space is refused",
            c469_shapes(vec![ConcreteStructure::Carrier]),
            (c469_var(0), 0),
            "ERR unsupported carrier signature hint",
            vec![None, None],
        ),
    ];
    for (name, structures, (semantic, structure), expected, bindings) in cases {
        let hints = [(semantic, StructureId::from_u32(structure))];
        let walked = c469_apply(false, 2, &[], &hints, &structures);
        let reference = c469_apply(true, 2, &[], &hints, &structures);
        assert_eq!(
            walked, reference,
            "{name}: the worklist differs from the recursion"
        );
        assert_eq!(walked.0, expected, "{name}");
        assert!(walked.1 == bindings, "{name}: bindings {:?}", walked.1);
        println!("C469 hint_walk named: {name}: {}", walked.0);
    }
}

fn c469_random_structures(rng: &mut C469Rng, cyclic: bool) -> StructureGraph {
    let mut structures = StructureGraph::new();
    let count = 1 + rng.below(7) as u32;
    for index in 0..count {
        let children = |rng: &mut C469Rng| -> smallvec::SmallVec<[StructureId; 4]> {
            let width = rng.below(4);
            (0..width)
                .map(|_| {
                    let bound = if cyclic { count } else { index };
                    if bound == 0 || rng.below(10) == 0 {
                        // A provisional, unmaterialized ID.
                        StructureId::from_u32(count + rng.below(2) as u32)
                    } else {
                        StructureId::from_u32(rng.below(u64::from(bound)) as u32)
                    }
                })
                .collect()
        };
        // Draw 2 is the I64 value space realized as the machine integer and
        // draw 4 an unmarked carrier: the split's forms of the former
        // MachineI64 and unsupported I32 nodes.
        let draw = rng.below(9);
        let shape = match draw {
            0 => ConcreteStructure::Unit,
            1 | 2 => ConcreteStructure::Scalar(ScalarStructure::I64),
            3 => ConcreteStructure::Scalar(ScalarStructure::Bool),
            4 => ConcreteStructure::Carrier,
            5 => ConcreteStructure::Closure,
            6 | 7 => ConcreteStructure::Product {
                fields: children(rng),
            },
            _ => ConcreteStructure::Sum {
                variants: children(rng),
            },
        };
        let id = structures.nodes.push(shape);
        if draw == 2 {
            structures.realize(id, crate::structure_graph::MachineScalar::MachineI64);
        }
    }
    structures
}

fn c469_random_term(rng: &mut C469Rng, variables: usize, depth: u32) -> SemanticType {
    match rng.below(if depth < 3 { 8 } else { 4 }) {
        0 | 1 => c469_var(rng.below(variables as u64) as usize),
        2 => SemanticType::I64,
        3 => {
            if rng.below(2) == 0 {
                SemanticType::Unit
            } else {
                SemanticType::Bool
            }
        }
        4 | 5 => {
            let width = rng.below(4);
            SemanticType::Product(
                (0..width)
                    .map(|_| c469_random_term(rng, variables, depth + 1))
                    .collect(),
            )
        }
        6 => {
            let width = 1 + rng.below(3);
            SemanticType::Sum(
                (0..width)
                    .map(|_| c469_random_term(rng, variables, depth + 1))
                    .collect(),
            )
        }
        _ => SemanticType::Environment(SemanticBox::new(c469_random_term(
            rng,
            variables,
            depth + 1,
        ))),
    }
}

/// Whether some node starts a run of one-field products that returns to a
/// node it already visited: the only input the recursion never finished.
fn c469_has_unary_cycle(structures: &StructureGraph) -> bool {
    structures.nodes.keys().any(|start| {
        let mut seen = HashSet::new();
        let mut current = start;
        loop {
            match structures.nodes.get(current) {
                Some(ConcreteStructure::Product { fields }) if fields.len() == 1 => {
                    if !seen.insert(current) {
                        return true;
                    }
                    current = fields[0];
                }
                _ => return false,
            }
        }
    })
}

#[test]
fn c469_hint_walk_random_cases_match_the_recursive_walk() {
    let mut rng = C469Rng(0x0039_c469_2026_1101);
    let (mut acyclic, mut cyclic, mut unary_cycles, mut rejected) = (0, 0, 0, 0);
    for case in 0..6_000 {
        let with_cycles = case % 2 == 1;
        let structures = c469_random_structures(&mut rng, with_cycles);
        let variables = 1 + rng.below(4) as usize;
        let prebind = (0..rng.below(3))
            .map(|_| {
                (
                    c469_var(rng.below(variables as u64) as usize),
                    c469_random_term(&mut rng, variables, 1),
                )
            })
            .collect::<Vec<_>>();
        let hints = (0..1 + rng.below(3))
            .map(|_| {
                (
                    c469_random_term(&mut rng, variables, 0),
                    StructureId::from_u32(rng.below(structures.nodes.len() as u64 + 1) as u32),
                )
            })
            .collect::<Vec<_>>();
        let walked = c469_apply(false, variables, &prebind, &hints, &structures);
        if with_cycles && c469_has_unary_cycle(&structures) {
            // The recursion would not finish here; the worklist must, either
            // as the recursion would have before the cycle or with the
            // cyclic-hint diagnostic.
            unary_cycles += 1;
            if walked.0.starts_with("ERR cyclic signature hint") {
                rejected += 1;
            }
            continue;
        }
        let reference = c469_apply(true, variables, &prebind, &hints, &structures);
        assert_eq!(
            walked, reference,
            "case {case}: the worklist differs from the recursion"
        );
        assert!(!walked.0.starts_with("ERR cyclic signature hint"));
        if with_cycles {
            cyclic += 1;
        } else {
            acyclic += 1;
        }
    }
    assert!(acyclic > 0 && cyclic > 0 && rejected > 0);
    println!(
        "C469 hint_walk random: acyclic={acyclic} cyclic_without_unary_cycle={cyclic} unary_cycle_graphs={unary_cycles} rejected={rejected}"
    );
}
