//! CP008-F01 stage 3: semantic inference and its solver on explicit stacks.
//! The reference half of this file is the parent's recursive inference and
//! solver, extracted verbatim from d2f5ead (methods/make_tests.py) and only
//! renamed, so equality is checked against the parent's own code.
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::primitive::PrimitiveId;

fn on_stack<T: Send + 'static>(bytes: usize, work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

const SMALL: usize = 512 * 1024;
const LARGE: usize = 64 * 1024 * 1024;

fn definition(
    name: &str,
    root: MonoCatId,
    kind: DefinitionKind,
    parameters: u16,
) -> MonoCatDefinition {
    MonoCatDefinition {
        name: name.into(),
        kind,
        user_parameter_count: parameters,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    }
}

fn node(graph: &mut MonoCatGraph, node: MonoCatNode) -> MonoCatId {
    graph.add_node(node, SourceAnchor::Synthetic)
}

fn negate(graph: &mut MonoCatGraph) -> MonoCatId {
    node(
        graph,
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64NegWrapping,
            arity: 1,
        },
    )
}

/// A global initializer whose root nests `depth` compositions inner-first.
fn compose_chain(depth: usize) -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let mut root = node(&mut graph, MonoCatNode::CatConstant("1".into()));
    let negate = negate(&mut graph);
    for _ in 0..depth {
        root = node(
            &mut graph,
            MonoCatNode::CatCompose {
                outer: negate,
                inner: root,
            },
        );
    }
    let mut module = MonoCatModule::new(graph);
    module.definitions.push(definition(
        "chain",
        root,
        DefinitionKind::GlobalInitializer,
        0,
    ));
    module
}

/// `length` functions, each applying the next to its argument; the last
/// negates it. Every definition derives through all the later ones.
fn definition_chain(length: u32) -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let mut roots = Vec::new();
    for index in 0..length {
        let args = node(&mut graph, MonoCatNode::CatIdentity);
        roots.push(node(
            &mut graph,
            MonoCatNode::CatApplyStatic {
                callee: DefId::from_u32(index + 1),
                args,
            },
        ));
    }
    roots.push(negate(&mut graph));
    let mut module = MonoCatModule::new(graph);
    for root in roots {
        module
            .definitions
            .push(definition("link", root, DefinitionKind::Function, 1));
    }
    module
}

/// The complete derivation result or its full error chain, by either form.
fn outcome(module: &MonoCatModule, structures: &StructureGraph, reference: bool) -> String {
    let result = Derivation::new(module, structures).and_then(|mut derivation| {
        if reference {
            derivation.reference_derive_all()
        } else {
            derivation.derive_all()
        }
    });
    match result {
        Ok((definitions, nodes)) => format!("{definitions:?}\n{nodes:?}"),
        Err(error) => format!("ERR {error:#}"),
    }
}

fn assert_same(name: &str, module: MonoCatModule) -> String {
    let structures = StructureGraph::new();
    let machine = outcome(&module, &structures, false);
    let reference = outcome(&module, &structures, true);
    assert_eq!(
        machine, reference,
        "{name}: explicit stack differs from recursion"
    );
    machine
}

#[test]
fn cp008_s3_deep_compose_chain_derives_on_a_512_kib_stack() {
    let derived = on_stack(SMALL, || {
        let module = compose_chain(200_000);
        let mut derivation = Derivation::new(&module, &StructureGraph::new()).unwrap();
        let (definitions, nodes) = derivation.derive_all().unwrap();
        (definitions, nodes.len())
    });
    assert_eq!(derived.0.len(), 1);
    assert_eq!(derived.0[0].1, SemanticType::Unit);
    assert_eq!(derived.0[0].2, SemanticType::I64);
    assert_eq!(derived.1, 200_002);
    println!("CP008_S3 compose_depth=200000 nodes={}", derived.1);
}

#[test]
fn cp008_s3_deep_definition_chain_derives_on_a_512_kib_stack() {
    let definitions = on_stack(SMALL, || {
        let module = definition_chain(2_000);
        let mut derivation = Derivation::new(&module, &StructureGraph::new()).unwrap();
        derivation.derive_all().unwrap().0
    });
    assert_eq!(definitions.len(), 2_001);
    for (_, input, output) in &definitions {
        assert_eq!((input, output), (&SemanticType::I64, &SemanticType::I64));
    }
    println!("CP008_S3 definition_chain=2001");
}

fn nested(depth: usize, leaf: SemanticType, side: SemanticType) -> SemanticType {
    let mut ty = leaf;
    for _ in 0..depth {
        ty = SemanticType::Product(vec![ty, side.clone()].into());
    }
    ty
}

#[test]
fn cp008_s3_deep_type_terms_unify_on_a_512_kib_stack() {
    on_stack(SMALL, || {
        let mut solver = TypeSolver::default();
        let a = solver.fresh();
        let b = solver.fresh();
        let left = nested(1_000, a.clone(), SemanticType::I64);
        let right = nested(1_000, SemanticType::I64, b.clone());
        solver.unify(left.clone(), right.clone()).unwrap();
        let expected = nested(1_000, SemanticType::I64, SemanticType::I64);
        assert!(solver.resolve(left) == expected);
        assert!(solver.resolve(right) == expected);
        assert!(!contains_variable(&expected));
        let c = solver.fresh();
        let SemanticType::Variable(variable) = c else {
            unreachable!()
        };
        let error = solver
            .unify(c.clone(), nested(1_000, c, SemanticType::I64))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("recursive semantic type involving variable {variable}")
        );
        assert_eq!(flatten_product(expected).len(), 1_001);
    });
}

#[test]
fn cp008_s3_solver_matches_the_recursive_solver() {
    on_stack(LARGE, || {
        // Deterministic random terms over a small variable pool, including
        // shape mismatches, incompatible scalars and recursive types.
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        fn term(next: &mut impl FnMut(u64) -> u64, depth: u32) -> SemanticType {
            let choice = if depth == 0 { next(4) } else { next(9) };
            match choice {
                0 => SemanticType::Variable(next(12) as usize),
                1 => SemanticType::I64,
                2 => SemanticType::Bool,
                3 => SemanticType::Unit,
                4 => SemanticType::Environment(SemanticBox::new(term(&mut *next, depth - 1))),
                5 => SemanticType::Callable {
                    domain: SemanticBox::new(term(&mut *next, depth - 1)),
                    codomain: SemanticBox::new(term(&mut *next, depth - 1)),
                },
                6 | 7 => SemanticType::Product(
                    (0..next(4)).map(|_| term(&mut *next, depth - 1)).collect(),
                ),
                _ => SemanticType::Sum((0..next(3)).map(|_| term(&mut *next, depth - 1)).collect()),
            }
        }
        let mut errors = 0;
        for round in 0..400 {
            let mut machine = TypeSolver::default();
            let mut reference = ReferenceSolver::default();
            for _ in 0..12 {
                machine.fresh();
                reference.fresh();
            }
            for step in 0..8 {
                let left = term(&mut next, 4);
                let right = term(&mut next, 4);
                let ours = machine
                    .unify(left.clone(), right.clone())
                    .map_err(|e| format!("{e:#}"));
                let theirs = reference.unify(left, right).map_err(|e| format!("{e:#}"));
                assert_eq!(ours, theirs, "round {round} step {step}");
                errors += usize::from(ours.is_err());
                assert_eq!(
                    format!("{:?}", machine.bindings),
                    format!("{:?}", reference.bindings),
                    "round {round} step {step}: bindings and path compression"
                );
            }
            for variable in 0..12 {
                let ours = machine.resolve(SemanticType::Variable(variable));
                let theirs = reference.resolve(SemanticType::Variable(variable));
                assert_eq!(ours, theirs);
                assert_eq!(contains_variable(&ours), reference_contains_variable(&ours));
                assert_eq!(
                    flatten_product(ours.clone()),
                    reference_flatten_product(ours)
                );
            }
        }
        assert!(errors > 0, "the generator must reach failing unifications");
        // A deep case for both forms on the large stack.
        let mut machine = TypeSolver::default();
        let mut reference = ReferenceSolver::default();
        for solver_variables in [machine.fresh(), reference.fresh()] {
            assert_eq!(solver_variables, SemanticType::Variable(0));
        }
        machine.fresh();
        reference.fresh();
        let left = nested(2_000, SemanticType::Variable(0), SemanticType::I64);
        let right = nested(2_000, SemanticType::Bool, SemanticType::Variable(1));
        let ours = machine
            .unify(left.clone(), right.clone())
            .map_err(|e| format!("{e:#}"));
        let theirs = reference
            .unify(left.clone(), right)
            .map_err(|e| format!("{e:#}"));
        assert_eq!(ours, theirs);
        assert!(machine.resolve(left.clone()) == reference.resolve(left));
        println!("CP008_S3 solver rounds=400 failing_unifications={errors}");
    });
}

fn synthetic_modules() -> Vec<(&'static str, MonoCatModule)> {
    let mut modules = vec![
        ("compose_chain", compose_chain(40)),
        ("definition_chain", definition_chain(25)),
    ];
    // A cycle through a composition's inner edge.
    let mut graph = MonoCatGraph::new();
    let unit = node(&mut graph, MonoCatNode::CatUnit);
    let cycle = node(
        &mut graph,
        MonoCatNode::CatCompose {
            outer: unit,
            inner: unit,
        },
    );
    graph.nodes[cycle] = MonoCatNode::CatCompose {
        outer: unit,
        inner: cycle,
    };
    let mut module = MonoCatModule::new(graph);
    module.definitions.push(definition(
        "cyclic",
        cycle,
        DefinitionKind::GlobalInitializer,
        0,
    ));
    modules.push(("cycle", module));
    // A shape error inside a callee: contexts for the callee, then the caller.
    let mut graph = MonoCatGraph::new();
    let args = node(&mut graph, MonoCatNode::CatIdentity);
    let outer_root = node(
        &mut graph,
        MonoCatNode::CatApplyStatic {
            callee: DefId::from_u32(1),
            args,
        },
    );
    let left = node(&mut graph, MonoCatNode::CatIdentity);
    let right = node(&mut graph, MonoCatNode::CatIdentity);
    let pair = node(&mut graph, MonoCatNode::CatFanout { left, right });
    let negated = negate(&mut graph);
    let inner_root = node(
        &mut graph,
        MonoCatNode::CatCompose {
            outer: negated,
            inner: pair,
        },
    );
    let mut module = MonoCatModule::new(graph);
    module
        .definitions
        .push(definition("outer", outer_root, DefinitionKind::Function, 1));
    module
        .definitions
        .push(definition("inner", inner_root, DefinitionKind::Function, 1));
    modules.push(("nested_error", module));
    // A non-boolean condition, a case over an injection, and an evaluation
    // of a number, each its own module.
    for name in ["condition", "case", "evaluation"] {
        modules.push((name, scalar_module(name)));
    }
    modules
}

fn scalar_module(name: &'static str) -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let root = match name {
        "condition" => {
            let cond = node(&mut graph, MonoCatNode::CatConstant("1".into()));
            let then_branch = node(&mut graph, MonoCatNode::CatConstant("2".into()));
            let else_branch = node(&mut graph, MonoCatNode::CatConstant("3".into()));
            node(
                &mut graph,
                MonoCatNode::CatIf {
                    cond,
                    then_branch,
                    else_branch,
                },
            )
        }
        "case" => {
            let one = node(&mut graph, MonoCatNode::CatConstant("1".into()));
            let inl = node(&mut graph, MonoCatNode::CatInl);
            let injected = node(
                &mut graph,
                MonoCatNode::CatCompose {
                    outer: inl,
                    inner: one,
                },
            );
            let left = node(&mut graph, MonoCatNode::CatIdentity);
            let right = node(&mut graph, MonoCatNode::CatIdentity);
            let case = node(&mut graph, MonoCatNode::CatCase { left, right });
            node(
                &mut graph,
                MonoCatNode::CatCompose {
                    outer: case,
                    inner: injected,
                },
            )
        }
        _ => {
            let callee = node(&mut graph, MonoCatNode::CatConstant("4".into()));
            let argument = node(&mut graph, MonoCatNode::CatConstant("5".into()));
            node(
                &mut graph,
                MonoCatNode::CatEval {
                    closure: callee,
                    arguments: vec![argument].into(),
                },
            )
        }
    };
    let mut module = MonoCatModule::new(graph);
    module
        .definitions
        .push(definition(name, root, DefinitionKind::GlobalInitializer, 0));
    module
}

#[test]
fn cp008_s3_machine_matches_recursive_inference_on_synthetic_modules() {
    on_stack(LARGE, || {
        for (name, module) in synthetic_modules() {
            let outcome = assert_same(name, module);
            println!(
                "CP008_S3 synthetic={name} {}",
                outcome
                    .lines()
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(160)
                    .collect::<String>()
            );
        }
    });
}

#[test]
fn cp008_s3_machine_matches_recursive_inference_on_textual_fixtures() {
    on_stack(LARGE, || {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut pending = vec![root.join("tests"), root.join("tools").join("tests")];
        let mut files = Vec::new();
        while let Some(directory) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(&directory) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path
                    .extension()
                    .is_some_and(|extension| extension == "loom")
                {
                    files.push(path);
                }
            }
        }
        files.sort();
        let (mut compared, mut errors, mut skipped) = (0, 0, 0);
        for path in &files {
            let Ok(program) =
                crate::compiler::linker::Linker::new().link_unclassified(path.to_str().unwrap())
            else {
                skipped += 1;
                continue;
            };
            let Ok(erased) = EvidenceErasedMonoCatProgram::validate(program) else {
                skipped += 1;
                continue;
            };
            let (module, structures) = erased.open_for_semantic_pass(SemanticPassAccess::new());
            let machine = outcome(&module, &structures, false);
            let reference = outcome(&module, &structures, true);
            assert_eq!(machine, reference, "{}", path.display());
            compared += 1;
            errors += usize::from(machine.starts_with("ERR "));
        }
        println!(
            "CP008_S3 fixtures={} compared={compared} derive_errors={errors} not_linked={skipped}",
            files.len()
        );
        assert!(
            compared > 0,
            "no textual fixture reached semantic derivation"
        );
    });
}

// ---- Reference: the parent's recursive form, extracted verbatim. ----

trait ResultContext<T> {
    fn with_context(self, context: impl FnOnce() -> String) -> Result<T>;
}

impl<T> ResultContext<T> for Result<T> {
    fn with_context(self, context: impl FnOnce() -> String) -> Result<T> {
        self.map_err(|error| error.context(context()))
    }
}

#[derive(Default)]
struct ReferenceSolver {
    bindings: Vec<Option<SemanticType>>,
}

impl ReferenceSolver {
    fn fresh(&mut self) -> SemanticType {
        let variable = self.bindings.len();
        self.bindings.push(None);
        SemanticType::Variable(variable)
    }

    fn resolve(&mut self, ty: SemanticType) -> SemanticType {
        match ty {
            SemanticType::Variable(variable) => match self.bindings[variable].clone() {
                Some(binding) => {
                    let resolved = self.resolve(binding);
                    self.bindings[variable] = Some(resolved.clone());
                    resolved
                }
                None => SemanticType::Variable(variable),
            },
            SemanticType::Product(fields) => SemanticType::Product(
                fields
                    .into_iter()
                    .map(|field| self.resolve(field))
                    .collect(),
            ),
            SemanticType::Sum(variants) => SemanticType::Sum(
                variants
                    .into_iter()
                    .map(|variant| self.resolve(variant))
                    .collect(),
            ),
            SemanticType::Environment(captures) => {
                SemanticType::Environment(SemanticBox::new(self.resolve(captures.into_inner())))
            }
            SemanticType::Callable { domain, codomain } => SemanticType::Callable {
                domain: SemanticBox::new(self.resolve(domain.into_inner())),
                codomain: SemanticBox::new(self.resolve(codomain.into_inner())),
            },
            concrete => concrete,
        }
    }

    fn unify(&mut self, left: SemanticType, right: SemanticType) -> Result<()> {
        let left = self.resolve(left);
        let right = self.resolve(right);
        match (left, right) {
            (SemanticType::Variable(variable), ty) | (ty, SemanticType::Variable(variable)) => {
                self.bind(variable, ty)
            }
            (SemanticType::Unit, SemanticType::Unit)
            | (SemanticType::I64, SemanticType::I64)
            | (SemanticType::Bool, SemanticType::Bool) => Ok(()),
            (SemanticType::Environment(left), SemanticType::Environment(right)) => {
                self.unify(left.into_inner(), right.into_inner())
            }
            (
                SemanticType::Callable {
                    domain: left_domain,
                    codomain: left_codomain,
                },
                SemanticType::Callable {
                    domain: right_domain,
                    codomain: right_codomain,
                },
            ) => {
                self.unify(left_domain.into_inner(), right_domain.into_inner())?;
                self.unify(left_codomain.into_inner(), right_codomain.into_inner())
            }
            (SemanticType::Product(left), SemanticType::Product(right))
            | (SemanticType::Sum(left), SemanticType::Sum(right)) => {
                if left.len() != right.len() {
                    bail!(
                        "semantic shape mismatch: {} components versus {}",
                        left.len(),
                        right.len()
                    );
                }
                for (left, right) in left.into_iter().zip(right) {
                    self.unify(left, right)?;
                }
                Ok(())
            }
            (left, right) => bail!("incompatible semantic types: {left:?} and {right:?}"),
        }
    }

    fn bind(&mut self, variable: usize, ty: SemanticType) -> Result<()> {
        if ty == SemanticType::Variable(variable) {
            return Ok(());
        }
        if self.occurs(variable, ty.clone()) {
            bail!("recursive semantic type involving variable {variable}");
        }
        self.bindings[variable] = Some(ty);
        Ok(())
    }

    fn occurs(&mut self, variable: usize, ty: SemanticType) -> bool {
        match self.resolve(ty) {
            SemanticType::Variable(other) => variable == other,
            SemanticType::Product(fields) | SemanticType::Sum(fields) => {
                fields.into_iter().any(|field| self.occurs(variable, field))
            }
            SemanticType::Environment(captures) => self.occurs(variable, captures.into_inner()),
            SemanticType::Callable { domain, codomain } => {
                self.occurs(variable, domain.into_inner())
                    || self.occurs(variable, codomain.into_inner())
            }
            SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => false,
        }
    }
}

fn reference_contains_variable(ty: &SemanticType) -> bool {
    match ty {
        SemanticType::Variable(_) => true,
        SemanticType::Product(fields) | SemanticType::Sum(fields) => {
            fields.iter().any(reference_contains_variable)
        }
        SemanticType::Environment(captures) => reference_contains_variable(captures),
        SemanticType::Callable { domain, codomain } => {
            reference_contains_variable(domain) || reference_contains_variable(codomain)
        }
        SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => false,
    }
}

fn reference_flatten_product(semantic: SemanticType) -> Vec<SemanticType> {
    match semantic {
        SemanticType::Product(fields) => fields
            .into_iter()
            .flat_map(reference_flatten_product)
            .collect(),
        other => vec![other],
    }
}

impl Derivation<'_> {
    fn reference_derive_all(
        &mut self,
    ) -> Result<(
        Vec<(DefId, SemanticType, SemanticType)>,
        Vec<(MonoCatId, DefinitionTypes)>,
    )> {
        let definitions = self.module.definitions.keys().collect::<Vec<_>>();
        for definition in &definitions {
            self.reference_infer_definition(*definition)?;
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

    fn reference_infer_definition(&mut self, definition: DefId) -> Result<SemanticType> {
        let types = self.definition_types(definition)?;
        if !self.visiting_definitions.insert(definition) {
            return Ok(types.output);
        }

        let root = self.module.definitions[definition].root;
        let result = self.reference_infer_node(root, types.input, &mut HashSet::new());
        self.visiting_definitions.remove(&definition);
        let result = result.with_context(|| {
            format!(
                "while deriving definition '{}'",
                self.module.definitions[definition].name
            )
        })?;
        self.solver.unify(types.output.clone(), result)?;
        Ok(types.output)
    }

    fn reference_infer_node(
        &mut self,
        node_id: MonoCatId,
        input: SemanticType,
        stack: &mut HashSet<MonoCatId>,
    ) -> Result<SemanticType> {
        if !stack.insert(node_id) {
            bail!("cyclic categorical graph at {node_id:?}");
        }
        let node_input = input.clone();
        let node = self
            .module
            .graph
            .get_node(node_id)
            .cloned()
            .ok_or_else(|| anyhow!("missing categorical node {node_id:?}"))?;

        let result = match node {
            MonoCatNode::CatIdentity => input,
            MonoCatNode::CatCurrentClosure => {
                let exposed = self.expose_environment(input);
                let environment = self.solver.fresh();
                let argument = self.solver.fresh();
                self.solver.unify(
                    exposed,
                    SemanticType::Product(vec![environment, argument.clone()].into()),
                )?;
                SemanticType::Callable {
                    domain: SemanticBox::new(argument),
                    codomain: SemanticBox::new(self.solver.fresh()),
                }
            }
            MonoCatNode::CatCompose { outer, inner } => {
                let intermediate = self.reference_infer_node(inner, input, stack)?;
                self.reference_infer_node(outer, intermediate, stack)?
            }
            MonoCatNode::CatFanout { left, right } => SemanticType::Product(
                vec![
                    self.reference_infer_node(left, input.clone(), stack)?,
                    self.reference_infer_node(right, input, stack)?,
                ]
                .into(),
            ),
            MonoCatNode::CatFst => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Product(vec![left.clone(), right].into()),
                )?;
                left
            }
            MonoCatNode::CatSnd => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Product(vec![left, right.clone()].into()),
                )?;
                right
            }
            MonoCatNode::CatUnit => SemanticType::Unit,
            MonoCatNode::CatInl => SemanticType::Sum(vec![input, self.solver.fresh()].into()),
            MonoCatNode::CatInr => SemanticType::Sum(vec![self.solver.fresh(), input].into()),
            MonoCatNode::CatCase { left, right } => {
                let left_input = self.solver.fresh();
                let right_input = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Sum(vec![left_input.clone(), right_input.clone()].into()),
                )?;
                let left_result = self.reference_infer_node(left, left_input, stack)?;
                let right_result = self.reference_infer_node(right, right_input, stack)?;
                self.solver.unify(left_result.clone(), right_result)?;
                left_result
            }
            MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                let condition = self.reference_infer_node(cond, input.clone(), stack)?;
                self.solver.unify(condition, SemanticType::Bool)?;
                let then_result = self.reference_infer_node(then_branch, input.clone(), stack)?;
                let else_result = self.reference_infer_node(else_branch, input, stack)?;
                self.solver.unify(then_result.clone(), else_result)?;
                then_result
            }
            MonoCatNode::CatPrimitive { primitive, arity } => {
                self.infer_primitive(primitive, arity, input)?
            }
            MonoCatNode::CatEvidenceOperation { .. } => anyhow::bail!(
                "static evidence operation reached semantic signature inference before erasure"
            ),
            MonoCatNode::CatConstant(value) => {
                if let Some((definition, kind)) = checked_static_definition(self.module, node_id)? {
                    if kind == DefinitionKind::GlobalInitializer {
                        self.reference_infer_definition(definition)?
                    } else {
                        self.callable_type(definition)?
                    }
                } else if value.parse::<i64>().is_ok() {
                    SemanticType::I64
                } else {
                    bail!("unsupported non-numeric constant '{value}'")
                }
            }
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => {
                let capture_type = self.closure_capture_type(func)?;
                self.solver.unify(capture_type, input.clone())?;
                self.reference_infer_definition(func)?;
                self.callable_type(func)?
            }
            MonoCatNode::CatUncurry { .. } => {
                bail!("uncurry lacks a concrete semantic rule in the bootstrap language")
            }
            MonoCatNode::CatEval { closure, arguments } => {
                self.reference_infer_evaluation(closure, &arguments, input, stack)?
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                let argument = self.reference_infer_node(args, input, stack)?;
                let callee_types = self.definition_types(callee)?;
                self.solver.unify(callee_types.input, argument)?;
                self.reference_infer_definition(callee)?
            }
            MonoCatNode::CatTailRec { func } => self.reference_infer_definition(func)?,
            MonoCatNode::CatIterate {
                step,
                capture_components,
            } => {
                let result = self.solver.fresh();
                let step_result = self.reference_infer_node(step, input.clone(), stack)?;
                let flattened_input = reference_flatten_product(input);
                let capture_count = usize::from(capture_components);
                if flattened_input.len() <= capture_count {
                    bail!(
                        "iterate input has {} components but reserves {} captures",
                        flattened_input.len(),
                        capture_count
                    );
                }
                let state = parameter_tuple(flattened_input[capture_count..].to_vec());
                self.solver.unify(
                    step_result,
                    SemanticType::Sum(vec![result.clone(), state].into()),
                )?;
                result
            }
            MonoCatNode::CatCaptureAccess { .. } => self.solver.fresh(),
            MonoCatNode::Drop { value, .. } => {
                self.reference_infer_node(value, input, stack)?;
                SemanticType::Unit
            }
            MonoCatNode::RcInc { value, .. } => self.reference_infer_node(value, input, stack)?,
            MonoCatNode::Metadata { target, .. } => {
                self.reference_infer_node(target, input, stack)?
            }
        };

        stack.remove(&node_id);
        if let Some(existing) = self.nodes[node_id].clone() {
            self.solver.unify(existing.input, node_input.clone())?;
            self.solver.unify(existing.output, result.clone())?;
        } else {
            self.nodes[node_id] = Some(DefinitionTypes {
                input: node_input,
                output: result.clone(),
            });
        }
        Ok(result)
    }

    fn reference_infer_evaluation(
        &mut self,
        closure: MonoCatId,
        arguments: &[MonoCatId],
        input: SemanticType,
        stack: &mut HashSet<MonoCatId>,
    ) -> Result<SemanticType> {
        let closure_type = self.reference_infer_node(closure, input.clone(), stack)?;
        let argument_types = arguments
            .iter()
            .map(|argument| self.reference_infer_node(*argument, input.clone(), stack))
            .collect::<Result<Vec<_>>>()?;

        if let Some(callable) = resolve_callable_definition(self.module, closure)?
            && self.module.definitions[callable].kind == DefinitionKind::Function
        {
            self.solver
                .unify(closure_type, self.callable_type(callable)?)?;
            self.constrain_call(callable, argument_types)?;
            return self.reference_infer_definition(callable);
        }

        let mut current = closure_type;
        for argument in argument_types {
            let result = self.solver.fresh();
            self.solver.unify(
                current,
                SemanticType::Callable {
                    domain: SemanticBox::new(argument),
                    codomain: SemanticBox::new(result.clone()),
                },
            )?;
            current = result;
        }
        Ok(current)
    }
}
