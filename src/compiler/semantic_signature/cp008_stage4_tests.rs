//! CP008-F01 stage 4: `SemanticType`'s own traits and drop, the tuple
//! builders, `resolve_callable_definition` and the semantic walkers on heap
//! stacks. Expected answers come from the derived forms (a mirror enum with
//! the same shape and derives) and from the parent's recursive walkers below,
//! which differ from d2f5ead only where a boxed child is moved out (`unbox`).
//! Terms are built through `.into()`, so the file also compiles on stage 3.
use super::*;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::module::MonoCatDefinition;
use smallvec::SmallVec;
use std::hash::{Hash, Hasher};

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
const HUGE: usize = 1024 * 1024 * 1024;

mod derived {
    /// The parent's shape and derives, for the derived answers.
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub(super) enum SemanticType {
        Variable(usize),
        Unit,
        I64,
        Bool,
        Environment(Box<SemanticType>),
        Callable {
            domain: Box<SemanticType>,
            codomain: Box<SemanticType>,
        },
        Product(Vec<SemanticType>),
        Sum(Vec<SemanticType>),
    }
}
use derived::SemanticType as Derived;

trait Term: Sized {
    fn variable(index: usize) -> Self;
    fn unit() -> Self;
    fn int() -> Self;
    fn boolean() -> Self;
    fn environment(captures: Self) -> Self;
    fn callable(domain: Self, codomain: Self) -> Self;
    fn product(fields: Vec<Self>) -> Self;
    fn sum(variants: Vec<Self>) -> Self;
}

impl Term for SemanticType {
    fn variable(index: usize) -> Self {
        SemanticType::Variable(index)
    }
    fn unit() -> Self {
        SemanticType::Unit
    }
    fn int() -> Self {
        SemanticType::I64
    }
    fn boolean() -> Self {
        SemanticType::Bool
    }
    fn environment(captures: Self) -> Self {
        SemanticType::Environment(captures.into())
    }
    fn callable(domain: Self, codomain: Self) -> Self {
        SemanticType::Callable {
            domain: domain.into(),
            codomain: codomain.into(),
        }
    }
    fn product(fields: Vec<Self>) -> Self {
        SemanticType::Product(fields.into())
    }
    fn sum(variants: Vec<Self>) -> Self {
        SemanticType::Sum(variants.into())
    }
}

impl Term for Derived {
    fn variable(index: usize) -> Self {
        Derived::Variable(index)
    }
    fn unit() -> Self {
        Derived::Unit
    }
    fn int() -> Self {
        Derived::I64
    }
    fn boolean() -> Self {
        Derived::Bool
    }
    fn environment(captures: Self) -> Self {
        Derived::Environment(Box::new(captures))
    }
    fn callable(domain: Self, codomain: Self) -> Self {
        Derived::Callable {
            domain: Box::new(domain),
            codomain: Box::new(codomain),
        }
    }
    fn product(fields: Vec<Self>) -> Self {
        Derived::Product(fields)
    }
    fn sum(variants: Vec<Self>) -> Self {
        Derived::Sum(variants)
    }
}

#[derive(Clone)]
struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

/// A random term; `open` admits variables and environments.
fn random<T: Term>(rng: &mut Rng, depth: u32, open: bool) -> T {
    let choice = if depth == 0 {
        rng.below(4)
    } else {
        rng.below(9)
    };
    match choice {
        0 if open => T::variable(rng.below(12) as usize),
        0 => T::unit(),
        1 => T::int(),
        2 => T::boolean(),
        3 => T::unit(),
        4 if open => T::environment(random(rng, depth - 1, open)),
        4 => T::product(vec![random(rng, depth - 1, open)]),
        5 => {
            let domain = random(rng, depth - 1, open);
            let codomain = random(rng, depth - 1, open);
            T::callable(domain, codomain)
        }
        6 | 7 => {
            let count = rng.below(4);
            T::product((0..count).map(|_| random(rng, depth - 1, open)).collect())
        }
        _ => {
            let count = rng.below(3);
            T::sum((0..count).map(|_| random(rng, depth - 1, open)).collect())
        }
    }
}

/// One random term in both representations.
fn random_pair(rng: &mut Rng, depth: u32, open: bool) -> (SemanticType, Derived) {
    let mut twin = rng.clone();
    let ours = random(rng, depth, open);
    let theirs = random(&mut twin, depth, open);
    (ours, theirs)
}

/// A deep spine, mostly tuples, through every constructor.
fn spine<T: Term>(depth: usize, leaf: T) -> T {
    let mut term = leaf;
    for level in 0..depth {
        term = match level % 6 {
            0 => T::product(vec![term, T::int()]),
            1 => T::product(vec![T::boolean(), term, T::unit()]),
            2 => T::sum(vec![term, T::variable(level)]),
            3 => T::environment(term),
            4 => T::callable(T::variable(level), term),
            _ => T::callable(term, T::product(Vec::new())),
        };
    }
    term
}

fn to_derived(term: &SemanticType) -> Derived {
    match term {
        SemanticType::Variable(index) => Derived::Variable(*index),
        SemanticType::Unit => Derived::Unit,
        SemanticType::I64 => Derived::I64,
        SemanticType::Bool => Derived::Bool,
        SemanticType::Environment(captures) => Derived::Environment(Box::new(to_derived(captures))),
        SemanticType::Callable { domain, codomain } => Derived::Callable {
            domain: Box::new(to_derived(domain)),
            codomain: Box::new(to_derived(codomain)),
        },
        SemanticType::Product(fields) => Derived::Product(fields.iter().map(to_derived).collect()),
        SemanticType::Sum(variants) => Derived::Sum(variants.iter().map(to_derived).collect()),
    }
}

/// Every hasher call, by kind and bytes, folded into one digest.
#[derive(Default)]
struct Tape {
    digest: u64,
    calls: usize,
}

impl Tape {
    fn mix(&mut self, kind: u8, bytes: &[u8]) {
        self.calls += 1;
        for byte in std::iter::once(kind).chain(bytes.iter().copied()) {
            self.digest = (self.digest ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
}

impl Hasher for Tape {
    fn finish(&self) -> u64 {
        self.digest
    }
    fn write(&mut self, bytes: &[u8]) {
        self.mix(0, bytes);
    }
    fn write_u8(&mut self, value: u8) {
        self.mix(1, &[value]);
    }
    fn write_u32(&mut self, value: u32) {
        self.mix(2, &value.to_le_bytes());
    }
    fn write_u64(&mut self, value: u64) {
        self.mix(3, &value.to_le_bytes());
    }
    fn write_usize(&mut self, value: usize) {
        self.mix(4, &value.to_le_bytes());
    }
    fn write_isize(&mut self, value: isize) {
        self.mix(5, &value.to_le_bytes());
    }
    fn write_i64(&mut self, value: i64) {
        self.mix(6, &value.to_le_bytes());
    }
}

fn hashes(value: &impl Hash) -> (u64, u64, usize) {
    let mut default = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut default);
    let mut tape = Tape::default();
    value.hash(&mut tape);
    (default.finish(), tape.digest, tape.calls)
}

fn debug_forms(value: &impl std::fmt::Debug) -> Vec<String> {
    vec![
        format!("{value:?}"),
        format!("{value:#?}"),
        format!("{value:x?}"),
        format!("{value:#X?}"),
        format!("{value:5?}"),
        format!("{value:<#7?}"),
        format!("{value:+?}"),
        format!("{value:08?}"),
        format!("{value:*^#9x?}"),
        format!("{:#?}", (1, Some(value))),
        format!("{:?}", [value, value]),
    ]
}

/// Clone, equality, hashing and every `Debug` form against the derived
/// forms, for one term and its mirror.
fn assert_derived(ours: &SemanticType, theirs: &Derived, context: &str) {
    assert_eq!(debug_forms(ours), debug_forms(theirs), "{context}: Debug");
    assert_eq!(hashes(ours), hashes(theirs), "{context}: hash");
    let copy = ours.clone();
    assert!(
        copy == *ours && !(copy != *ours),
        "{context}: clone equality"
    );
    assert_eq!(
        format!("{copy:#?}"),
        format!("{:#?}", theirs.clone()),
        "{context}: clone"
    );
    assert_eq!(hashes(&copy), hashes(theirs), "{context}: clone hash");
}

fn assert_equalities(ours: &[SemanticType], theirs: &[Derived], context: &str) {
    for (i, (left, left_mirror)) in ours.iter().zip(theirs).enumerate() {
        for (j, (right, right_mirror)) in ours.iter().zip(theirs).enumerate() {
            assert_eq!(
                (left == right, left != right),
                (left_mirror == right_mirror, left_mirror != right_mirror),
                "{context}: terms {i} and {j}"
            );
        }
    }
}

#[test]
fn cp008_s4_deep_tuple_type_clones_compares_hashes_prints_and_drops_on_a_512_kib_stack() {
    const DEPTH: usize = 100_000;
    // The derived forms recurse per level, so their answers need a big stack.
    let (text, hashed) = on_stack(HUGE, || {
        let theirs: Derived = spine(DEPTH, Derived::int());
        let answer = (format!("{theirs:?}"), hashes(&theirs));
        drop(theirs);
        answer
    });
    let observed = on_stack(SMALL, move || {
        let ours: SemanticType = spine(DEPTH, SemanticType::I64);
        let copy = ours.clone();
        assert!(copy == ours);
        let other: SemanticType = spine(DEPTH, SemanticType::Bool);
        assert!(other != ours && !(other == ours));
        assert_eq!(hashes(&ours), hashed);
        assert_eq!(hashes(&copy), hashed);
        assert_eq!(format!("{ours:?}"), text);
        assert_eq!(format!("{copy:?}"), text);
        let mut interner = HashMap::new();
        interner.insert(copy, 7);
        assert_eq!(interner.get(&ours), Some(&7));
        assert_eq!(interner.get(&other), None);
        let length = text.len();
        drop(interner);
        drop(other);
        drop(ours);
        length
    });
    println!("CP008_S4 deep_type depth={DEPTH} debug_bytes={observed}");
}

#[test]
fn cp008_s4_type_impls_match_the_derived_forms() {
    on_stack(LARGE, || {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let mut ours = Vec::new();
        let mut theirs = Vec::new();
        for index in 0..600 {
            let (term, mirror) = random_pair(&mut rng, 5, index % 3 != 0);
            assert_derived(&term, &mirror, &format!("random term {index}"));
            ours.push(term);
            theirs.push(mirror);
        }
        // Small terms repeat, so the matrix sees equal pairs too.
        assert_equalities(&ours, &theirs, "random terms");
        let equal_pairs = ours
            .iter()
            .enumerate()
            .flat_map(|(i, left)| ours[i + 1..].iter().filter(move |right| *right == left))
            .count();
        assert!(
            equal_pairs > 0,
            "the matrix must reach equal distinct terms"
        );
        for depth in [0, 1, 7, 64, 300] {
            let term: SemanticType = spine(depth, SemanticType::Unit);
            let mirror: Derived = spine(depth, Derived::Unit);
            assert_derived(&term, &mirror, &format!("spine {depth}"));
        }
        println!(
            "CP008_S4 derived_forms terms=600 debug_forms={} equal_pairs={equal_pairs}",
            debug_forms(&SemanticType::Unit).len()
        );
    });
}

/// `layers` alternating compositions and single evaluations over a curried
/// leaf; each definition in the cycle curries the next one.
fn closure_spine(layers: usize, cycle: u32, terminal: bool) -> (MonoCatModule, MonoCatId) {
    let mut graph = MonoCatGraph::new();
    let unit = node(&mut graph, MonoCatNode::CatUnit);
    let mut roots = Vec::new();
    for index in 0..cycle {
        roots.push(node(
            &mut graph,
            MonoCatNode::CatCurry {
                func: DefId::from_u32((index + 1) % cycle),
                captures: Default::default(),
            },
        ));
    }
    let leaf_target = if terminal { cycle } else { 0 };
    let mut top = node(
        &mut graph,
        MonoCatNode::CatCurry {
            func: DefId::from_u32(leaf_target),
            captures: Default::default(),
        },
    );
    for layer in 0..layers {
        let next = if layer % 2 == 0 {
            MonoCatNode::CatCompose {
                outer: top,
                inner: unit,
            }
        } else {
            MonoCatNode::CatEval {
                closure: top,
                arguments: vec![unit].into(),
            }
        };
        top = node(&mut graph, next);
    }
    let mut module = MonoCatModule::new(graph);
    for root in roots {
        module
            .definitions
            .push(definition("link", root, DefinitionKind::Closure, 1));
    }
    // A definition whose root is no callable ends every return chain.
    module
        .definitions
        .push(definition("end", unit, DefinitionKind::Closure, 1));
    (module, top)
}

#[test]
fn cp008_s4_long_closure_spine_resolves_on_a_512_kib_stack() {
    const LAYERS: usize = 200_000;
    let resolved = on_stack(SMALL, || {
        let (cyclic, top) = closure_spine(LAYERS, 3, false);
        let ended = closure_spine(LAYERS, 3, true);
        (
            resolve_callable_definition(&cyclic, top).unwrap(),
            resolve_callable_definition(&ended.0, ended.1).unwrap(),
        )
    });
    // 100,000 evaluations return through the three-definition cycle.
    assert_eq!(resolved.0, Some(DefId::from_u32((LAYERS as u32 / 2) % 3)));
    assert_eq!(resolved.1, None);
    println!(
        "CP008_S4 closure_spine layers={LAYERS} resolved={:?}",
        resolved.0
    );
}

/// Unification still resolves each reached pair again (quadratic in a tuple
/// spine, as in the parent), so the count stays far below `u16::MAX`.
const PARAMETERS: u16 = 12_000;

#[test]
fn cp008_s4_many_parameter_callable_derives_on_a_512_kib_stack() {
    let observed = on_stack(SMALL, || {
        let count = usize::from(PARAMETERS);
        let mut graph = MonoCatGraph::new();
        let body = node(&mut graph, MonoCatNode::CatIdentity);
        let reference = node(&mut graph, MonoCatNode::CatConstant("wide".into()));
        let argument = node(&mut graph, MonoCatNode::CatConstant("7".into()));
        let driver = node(
            &mut graph,
            MonoCatNode::CatEval {
                closure: reference,
                arguments: std::iter::repeat_n(argument, count).collect(),
            },
        );
        let mut module = MonoCatModule::new(graph);
        let wide = module.definitions.push(definition(
            "wide",
            body,
            DefinitionKind::Function,
            PARAMETERS,
        ));
        let main = module.definitions.push(definition(
            "driver",
            driver,
            DefinitionKind::GlobalInitializer,
            0,
        ));
        module.static_definition_targets[reference] = Some(wide);
        let mut derivation = Derivation::new(&module, &StructureGraph::new()).unwrap();
        let (definitions, nodes) = derivation.derive_all().unwrap();
        let expected = parameter_tuple(vec![SemanticType::I64; count]);
        let types = |id: DefId| {
            definitions
                .iter()
                .find(|(definition, _, _)| *definition == id)
                .map(|(_, input, output)| (input, output))
                .unwrap()
        };
        assert!(*types(wide).0 == expected && *types(wide).1 == expected);
        assert!(*types(main).0 == SemanticType::Unit && *types(main).1 == expected);
        assert_eq!(flatten_product(expected.clone()).len(), count);
        assert!(!contains_environment(&expected));
        assert!(projection_type(expected.clone()) == expected);
        let (table, signatures, _, _) =
            build_callable_signatures(&module, &definitions, &nodes).unwrap();
        let mut structures = StructureGraph::new();
        materialize_structure(&mut structures, expected.clone());
        let text = format!("{expected:?}").len();
        let published = signatures
            .values()
            .filter(|signature| signature.is_some())
            .count();
        (table.objects.len(), structures.nodes.len(), published, text)
    });
    // The domain tuple has one leaf per parameter and one fewer product.
    assert_eq!(observed.1, 2 * usize::from(PARAMETERS) - 1);
    println!(
        "CP008_S4 many_parameters={} objects={} structures={} node_signatures={} debug_bytes={}",
        PARAMETERS, observed.0, observed.1, observed.2, observed.3
    );
}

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

fn interned(
    interner: &HashMap<SemanticType, crate::pcg::ids::CallableEntrySignatureId>,
) -> Vec<String> {
    let mut entries = interner
        .iter()
        .map(|(key, value)| format!("{key:?}={value:?}"))
        .collect::<Vec<_>>();
    entries.sort();
    entries
}

/// Every walker against the parent's recursive form over one sequence of
/// terms, sharing one table and interner per form as `derive` does.
fn assert_walkers(terms: &[SemanticType], context: &str) -> (usize, usize) {
    let (mut ours, mut theirs) = (CallableSignatureTable::new(), CallableSignatureTable::new());
    let (mut our_interner, mut their_interner) = (HashMap::new(), HashMap::new());
    let mut failures = 0;
    for (index, term) in terms.iter().enumerate() {
        let context = format!("{context} term {index}");
        assert!(
            projection_type(term.clone()) == reference_projection_type(term.clone()),
            "{context}: projection"
        );
        assert_eq!(
            contains_environment(term),
            reference_contains_environment(term),
            "{context}: environment"
        );
        let got = materialize_semantic_object(&mut ours, term.clone(), &mut our_interner)
            .map_err(|error| format!("{error:#}"));
        let want =
            reference_materialize_semantic_object(&mut theirs, term.clone(), &mut their_interner)
                .map_err(|error| format!("{error:#}"));
        assert_eq!(got, want, "{context}: object");
        failures += usize::from(got.is_err());
        assert_eq!(
            format!("{ours:?}"),
            format!("{theirs:?}"),
            "{context}: table"
        );
        assert_eq!(
            interned(&our_interner),
            interned(&their_interner),
            "{context}: interner"
        );
    }
    for object in ours.objects.keys() {
        assert_eq!(
            semantic_contains_callable(&ours, object),
            reference_semantic_contains_callable(&theirs, object),
            "{context}: callable object {object:?}"
        );
    }
    let (mut our_structures, mut their_structures) = (StructureGraph::new(), StructureGraph::new());
    for term in terms.iter().filter(|term| !contains_variable(term)) {
        let got = materialize_structure(&mut our_structures, term.clone());
        let want = reference_materialize_structure(&mut their_structures, term.clone());
        assert_eq!(got, want, "{context}: structure");
    }
    assert_eq!(
        format!("{:?}", our_structures.nodes),
        format!("{:?}", their_structures.nodes),
        "{context}: structures"
    );
    (failures, ours.objects.len())
}

/// A random acyclic graph: every node refers only to earlier ones, and some
/// constants name a missing definition.
fn random_graph(rng: &mut Rng) -> MonoCatModule {
    let mut graph = MonoCatGraph::new();
    let mut static_targets = Vec::new();
    let definitions = 6;
    let unit = node(&mut graph, MonoCatNode::CatUnit);
    for _ in 0..60 {
        let earlier = graph.nodes.len() as u64;
        let pick = |rng: &mut Rng| MonoCatId::from_u32(rng.below(earlier) as u32);
        let next = match rng.below(8) {
            0 => MonoCatNode::CatCurry {
                func: DefId::from_u32(rng.below(definitions) as u32),
                captures: Default::default(),
            },
            1 => MonoCatNode::CatFix {
                func: DefId::from_u32(rng.below(definitions) as u32),
            },
            2 => MonoCatNode::CatConstant("1".into()),
            3 | 4 => MonoCatNode::CatCompose {
                outer: pick(rng),
                inner: unit,
            },
            5 | 6 => MonoCatNode::CatEval {
                closure: pick(rng),
                arguments: (0..rng.below(4)).map(|_| unit).collect(),
            },
            _ => MonoCatNode::CatIdentity,
        };
        let constant = matches!(next, MonoCatNode::CatConstant(_));
        let id = node(&mut graph, next);
        if constant && rng.below(4) != 0 {
            // One target in eight is past the definitions and must fail.
            static_targets.push((id, DefId::from_u32(rng.below(definitions + 1) as u32)));
        }
    }
    let roots = graph.nodes.len() as u64;
    let mut module = MonoCatModule::new(graph);
    for index in 0..definitions {
        let kind = match index % 3 {
            0 => DefinitionKind::Function,
            1 => DefinitionKind::Closure,
            _ => DefinitionKind::GlobalInitializer,
        };
        let root = MonoCatId::from_u32(rng.below(roots) as u32);
        module.definitions.push(definition("node", root, kind, 1));
    }
    for (id, target) in static_targets {
        module.static_definition_targets[id] = Some(target);
    }
    module
}

fn assert_callable_resolution(module: &MonoCatModule, context: &str) -> (usize, usize) {
    let (mut resolved, mut failures) = (0, 0);
    // One identifier past the graph has no node at all.
    let past = MonoCatId::from_u32(module.graph.nodes.len() as u32);
    for id in module.graph.nodes.keys().chain([past]) {
        let got = resolve_callable_definition(module, id).map_err(|error| format!("{error:#}"));
        let want =
            reference_resolve_callable_definition(module, id).map_err(|error| format!("{error:#}"));
        assert_eq!(got, want, "{context}: node {id:?}");
        resolved += usize::from(matches!(got, Ok(Some(_))));
        failures += usize::from(got.is_err());
    }
    (resolved, failures)
}

#[test]
fn cp008_s4_builders_and_walkers_match_the_recursive_forms() {
    on_stack(LARGE, || {
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        let (mut objects, mut failures) = (0, 0);
        for round in 0..60 {
            let terms = (0..10)
                .map(|index| random::<SemanticType>(&mut rng, 5, (round + index) % 4 == 0))
                .collect::<Vec<_>>();
            let (failed, count) = assert_walkers(&terms, &format!("round {round}"));
            failures += failed;
            objects += count;
            let parameters = terms[..(round % 7)].to_vec();
            assert!(
                parameter_tuple(parameters.clone())
                    == reference_parameter_tuple(parameters.clone()),
                "round {round}: parameter tuple"
            );
            assert!(
                right_associated_tuple(parameters.clone())
                    == reference_right_associated_tuple(parameters),
                "round {round}: right-associated tuple"
            );
        }
        let deep = vec![
            spine(400, SemanticType::I64),
            projection_type(spine(400, SemanticType::Bool)),
        ];
        let (deep_failures, _) = assert_walkers(&deep, "spines");
        let (mut resolved, mut resolution_failures) = (0, 0);
        for round in 0..200 {
            let module = random_graph(&mut rng);
            let (found, failed) = assert_callable_resolution(&module, &format!("graph {round}"));
            resolved += found;
            resolution_failures += failed;
        }
        for (layers, terminal) in [(0, false), (1, false), (2, true), (101, false), (400, true)] {
            let (module, _) = closure_spine(layers, 3, terminal);
            assert_callable_resolution(&module, &format!("spine {layers}"));
        }
        assert!(
            failures > 0 && objects > 0,
            "objects must reach both outcomes"
        );
        assert!(
            resolved > 0 && resolution_failures > 0,
            "resolution must reach both outcomes"
        );
        println!(
            "CP008_S4 walkers rounds=60 objects={objects} object_errors={failures} \
             spine_object_errors={deep_failures} graphs=200 resolved={resolved} \
             resolution_errors={resolution_failures}"
        );
    });
}

#[test]
fn cp008_s4_impls_and_walkers_match_on_textual_fixtures() {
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
        let (mut modules, mut derived_types, mut skipped) = (0, 0, 0);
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
            let context = path.display().to_string();
            assert_callable_resolution(&module, &context);
            modules += 1;
            let Ok(mut derivation) = Derivation::new(&module, &structures) else {
                continue;
            };
            let Ok((definitions, nodes)) = derivation.derive_all() else {
                continue;
            };
            let terms = definitions
                .iter()
                .flat_map(|(_, input, output)| [input.clone(), output.clone()])
                .chain(
                    nodes
                        .iter()
                        .flat_map(|(_, types)| [types.input.clone(), types.output.clone()]),
                )
                .collect::<Vec<_>>();
            let mirrors = terms.iter().map(to_derived).collect::<Vec<_>>();
            for (index, (term, mirror)) in terms.iter().zip(&mirrors).enumerate() {
                assert_derived(term, mirror, &format!("{context} type {index}"));
            }
            let sample = terms.len().min(80);
            assert_equalities(&terms[..sample], &mirrors[..sample], &context);
            assert_walkers(&terms, &context);
            derived_types += terms.len();
        }
        println!(
            "CP008_S4 fixtures={} modules={modules} derived_types={derived_types} not_linked={skipped}",
            files.len()
        );
        assert!(
            modules > 0 && derived_types > 0,
            "no textual fixture reached the walkers"
        );
    });
}

// ---- Reference: the parent's recursive forms from d2f5ead. ----

/// Moves a term out of either the parent's `Box` or stage 4's `SemanticBox`.
fn unbox(term: impl std::ops::Deref<Target = SemanticType>) -> SemanticType {
    (*term).clone()
}

fn reference_parameter_tuple(mut parameters: Vec<SemanticType>) -> SemanticType {
    match parameters.len() {
        0 => SemanticType::Unit,
        1 => parameters.pop().unwrap(),
        _ => {
            let last = parameters.pop().unwrap();
            SemanticType::Product(vec![reference_parameter_tuple(parameters), last].into())
        }
    }
}

fn reference_right_associated_tuple(mut parameters: Vec<SemanticType>) -> SemanticType {
    match parameters.len() {
        0 => SemanticType::Unit,
        1 => parameters.pop().unwrap(),
        _ => {
            let first = parameters.remove(0);
            SemanticType::Product(vec![first, reference_right_associated_tuple(parameters)].into())
        }
    }
}

fn reference_resolve_callable_definition(
    module: &MonoCatModule,
    morphism: MonoCatId,
) -> Result<Option<DefId>> {
    let Some(node) = module.graph.get_node(morphism) else {
        return Ok(None);
    };
    Ok(match node {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        MonoCatNode::CatConstant(_) => {
            checked_static_definition(module, morphism)?.and_then(|(definition, kind)| match kind {
                DefinitionKind::GlobalInitializer => callable_return_target(module, definition),
                DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
            })
        }
        MonoCatNode::CatCompose { outer, .. } => {
            reference_resolve_callable_definition(module, *outer)?
        }
        MonoCatNode::CatEval { closure, arguments } => {
            let mut callable = reference_resolve_callable_definition(module, *closure)?;
            for _ in arguments {
                callable =
                    callable.and_then(|definition| callable_return_target(module, definition));
            }
            callable
        }
        _ => None,
    })
}

fn reference_projection_type(semantic: SemanticType) -> SemanticType {
    match semantic {
        SemanticType::Environment(payload) => reference_projection_type(unbox(payload)),
        SemanticType::Product(fields) => {
            SemanticType::Product(fields.into_iter().map(reference_projection_type).collect())
        }
        SemanticType::Sum(fields) => {
            SemanticType::Sum(fields.into_iter().map(reference_projection_type).collect())
        }
        // Never erase an environment inside a callable's invocation protocol.
        other => other,
    }
}

fn reference_contains_environment(semantic: &SemanticType) -> bool {
    match semantic {
        SemanticType::Environment(_) => true,
        SemanticType::Callable { domain, codomain } => {
            reference_contains_environment(domain) || reference_contains_environment(codomain)
        }
        SemanticType::Product(fields) | SemanticType::Sum(fields) => {
            fields.iter().any(reference_contains_environment)
        }
        SemanticType::Variable(_) | SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => {
            false
        }
    }
}

fn reference_materialize_semantic_object(
    table: &mut CallableSignatureTable,
    semantic: SemanticType,
    callable_interner: &mut HashMap<SemanticType, crate::pcg::ids::CallableEntrySignatureId>,
) -> Result<crate::pcg::ids::SemanticObjectId> {
    let object = match semantic {
        SemanticType::Variable(variable) => {
            bail!("unresolved semantic variable {variable} entered callable identity")
        }
        SemanticType::Unit => SemanticObject::Unit,
        SemanticType::I64 => SemanticObject::I64,
        SemanticType::Bool => SemanticObject::Bool,
        SemanticType::Environment(_) => {
            bail!("hidden environment entered a source-visible callable object")
        }
        SemanticType::Callable { domain, codomain } => {
            let callable = SemanticType::Callable {
                domain: domain.clone(),
                codomain: codomain.clone(),
            };
            if let Some(signature) = callable_interner.get(&callable).copied() {
                return Ok(table.objects.push(SemanticObject::Callable(signature)));
            }
            // Reserve the identity before descending into higher-order domain
            // and codomain objects. Recursive protocols can therefore refer to
            // this stable ID once recursive semantic types are admitted.
            let signature = table.reserve_anonymous();
            callable_interner.insert(callable, signature);
            let domain =
                reference_materialize_semantic_object(table, unbox(domain), callable_interner)?;
            let codomain =
                reference_materialize_semantic_object(table, unbox(codomain), callable_interner)?;
            let parameter_ownership = if reference_semantic_contains_callable(table, domain) {
                OwnershipConvention::Consumed
            } else {
                OwnershipConvention::Trivial
            };
            let result_ownership = if reference_semantic_contains_callable(table, codomain) {
                OwnershipConvention::Produced
            } else {
                OwnershipConvention::Trivial
            };
            let effects = table.pure_effects;
            table.declare_reserved(
                signature,
                CallableEntrySignature {
                    domain,
                    codomain,
                    parameter_ownership,
                    result_ownership,
                    effects,
                },
            )?;
            SemanticObject::Callable(signature)
        }
        SemanticType::Product(fields) => SemanticObject::Product(
            fields
                .into_iter()
                .map(|field| reference_materialize_semantic_object(table, field, callable_interner))
                .collect::<Result<SmallVec<_>>>()?,
        ),
        SemanticType::Sum(variants) => SemanticObject::Sum(
            variants
                .into_iter()
                .map(|variant| {
                    reference_materialize_semantic_object(table, variant, callable_interner)
                })
                .collect::<Result<SmallVec<_>>>()?,
        ),
    };
    Ok(table.objects.push(object))
}

fn reference_semantic_contains_callable(
    table: &CallableSignatureTable,
    object: crate::pcg::ids::SemanticObjectId,
) -> bool {
    match &table.objects[object] {
        SemanticObject::Callable(_) => true,
        SemanticObject::Product(fields) | SemanticObject::Sum(fields) => fields
            .iter()
            .any(|field| reference_semantic_contains_callable(table, *field)),
        SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => false,
    }
}

fn reference_materialize_structure(
    structures: &mut StructureGraph,
    semantic: SemanticType,
) -> StructureId {
    let structure = match semantic {
        SemanticType::Variable(variable) => {
            unreachable!("unresolved semantic variable {variable} passed validation")
        }
        SemanticType::Unit => ConcreteStructure::Unit,
        SemanticType::I64 => ConcreteStructure::Scalar(ScalarStructure::I64),
        SemanticType::Bool => ConcreteStructure::Scalar(ScalarStructure::Bool),
        SemanticType::Environment(_) | SemanticType::Callable { .. } => ConcreteStructure::Closure,
        SemanticType::Product(fields) => ConcreteStructure::Product {
            fields: fields
                .into_iter()
                .map(|field| reference_materialize_structure(structures, field))
                .collect::<SmallVec<[StructureId; 4]>>(),
        },
        SemanticType::Sum(variants) => ConcreteStructure::Sum {
            variants: variants
                .into_iter()
                .map(|variant| reference_materialize_structure(structures, variant))
                .collect::<SmallVec<[StructureId; 4]>>(),
        },
    };
    if matches!(structure, ConcreteStructure::Closure)
        && let Some(existing) = structures
            .nodes
            .iter()
            .find_map(|(id, node)| matches!(node, ConcreteStructure::Closure).then_some(id))
    {
        existing
    } else {
        structures.nodes.push(structure)
    }
}
