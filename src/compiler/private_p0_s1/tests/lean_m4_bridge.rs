//! M4 receiving adapter; imported oracles never enter translation.
use super::*;
use lean_transpiler::{
    m4::{self, FreshModules, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};
const MASS: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/mass.ndjson");
const ENERGY: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/energy.ndjson");
const CALLER: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/MilestoneM4.lean");
const SUPPORT: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/M4Support.lean");
const CALLER_OLEAN: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/MilestoneM4.olean");
const SUPPORT_OLEAN: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/M4Support.olean");
const CUSTODY: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/custody.stdout");
const MASS_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/eval-mass.stdout");
const MASS_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/reduce-mass.stdout");
const ENERGY_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/eval-energy.stdout");
const ENERGY_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/reduce-energy.stdout");
const ORDER_GOOD: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/m4_control_order_good.loom");
const ORDER_BAD: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/m4_control_order_bad.loom");
const OVERFLOW: &str = include_str!(
    "../../../../tools/lean_transpiler/tests/fixtures/m4/m4_control_callee_overflow.loom"
);
const BRANCH: &str = include_str!(
    "../../../../tools/lean_transpiler/tests/fixtures/m4/m4_control_call_in_branch.loom"
);
const LOOP_STEP: &str = include_str!(
    "../../../../tools/lean_transpiler/tests/fixtures/m4/m4_control_call_in_loop_step.loom"
);
const NEG_PARTIAL: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/neg_partial.ndjson");
const NEG_HIGHER: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/neg_higher_order.ndjson");
const NEG_OPAQUE: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/neg_opaque.ndjson");
const NEG_CYCLE: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m4/neg_cycle.ndjson");

const M4_MAX_CALL_DEPTH: u32 = 32;
const M4_MASS_MAX_STEPS: u64 = 8_000_000;
const M4_ENERGY_MAX_STEPS: u64 = 1_000_000;
const M4_CONTROL_MAX_STEPS: u64 = 100_000;
const M4_MASS_CEILINGS: (u64, u64, u64) = (10_000, 1_000, 200);
const M4_ENERGY_CEILINGS: (u64, u64, u64) = (10_000, 2_000, 200);
fn fresh() -> FreshModules<'static> {
    FreshModules {
        caller_source: CALLER,
        support_source: SUPPORT,
        caller_olean: CALLER_OLEAN,
        support_olean: SUPPORT_OLEAN,
        custody: CUSTODY,
        lean_binary_sha256: lean_transpiler::m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: lean_transpiler::m2::EXPORTER_BINARY_SHA256,
    }
}
fn id(g: &NormalizedExportV1, n: &str) -> usize {
    let v = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| d.qualified_name == LeanQualifiedName::from_dotted(n))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(v.len(), 1);
    v[0]
}
fn subject(energy: bool) -> (NormalizedExportV1, usize) {
    let raw = decode(if energy { ENERGY } else { MASS }).unwrap();
    assert!(raw.unresolved_constants().is_empty());
    let g = normalize_within(
        &raw,
        NormalizeBudget {
            max_work: 1_000_000,
        },
    )
    .unwrap();
    let r = id(
        &g,
        if energy {
            "LeanLoomM4.regularizedPrefixEnergy"
        } else {
            "LeanLoomM4.shiftedWindowMass"
        },
    );
    (g, r)
}

fn control_pair(row: &[String], checks: &mut u32) -> Result<Vec<i64>, String> {
    *checks += 1;
    let (g, r) = subject(false);
    let t = m4::translate(&g, r, Some(fresh())).map_err(|e| e.to_string())?;
    let c = m4::check(&g, r, Some(fresh()), &t).map_err(|e| e.to_string())?;
    m4::input(&c, row).map_err(|e| e.to_string())
}
fn m4_iterations(name: &str, row: &[i64]) -> Option<u64> {
    match (name, row) {
        ("m4_count_loop" | "m4_sum_loop", [_, n]) => Some(*n as u64),
        ("m4_count_loop" | "m4_sum_loop" | "m4_sum_to_loop", [n]) => Some(*n as u64),
        ("m4_triple_loop", [n]) => {
            let n = *n as u64;
            let a = n.min(2) * (n + 1) + u64::from(n >= 2);
            assert!(a <= 2 * n + 3);
            Some(a)
        }
        _ => None,
    }
}

#[derive(Default, Debug)]
struct M4Counters {
    checks: u32,
    links: u32,
    interpreters: u32,
    invocations: u32,
}

fn m4_link(source: &str, unit: &str) -> Result<crate::lir::module::LirModule, String> {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            SourceCompilationIdentityContextV1::new(
                vec!["lean".into(), "m4".into(), "bridge".into()],
                vec![unit.into()],
                vec![],
            )
            .unwrap(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .map_err(|e| format!("{e:#}"))
}

/// The linked census: per function its retained source definition, instruction ticks (instructions + terminators over
/// all blocks: an upper bound per pass through an acyclic CFG or per loop pass), CFG cycle, and call targets per site
/// from the retained source call associations.
struct M4Census {
    ticks: std::collections::BTreeMap<crate::lir::ids::LirFunctionId, u64>,
    cyclic: std::collections::BTreeSet<crate::lir::ids::LirFunctionId>,
    calls: std::collections::BTreeMap<
        crate::lir::ids::LirFunctionId,
        Vec<crate::lir::ids::LirFunctionId>,
    >,
    source_name: std::collections::BTreeMap<crate::lir::ids::LirFunctionId, String>,
    initializer: crate::lir::ids::LirFunctionId,
    entry: crate::lir::ids::LirFunctionId,
}

impl M4Census {
    fn nonloop(&self, f: crate::lir::ids::LirFunctionId, depth: u32) -> u64 {
        assert!(depth < 64, "M4_PRICE the call graph is cyclic");
        if self.cyclic.contains(&f) {
            assert!(self.calls[&f].is_empty(), "M4_PRICE a loop function calls");
            return self.ticks[&f];
        }
        self.ticks[&f]
            + self.calls[&f]
                .iter()
                .map(|c| self.nonloop(*c, depth + 1))
                .sum::<u64>()
    }
    fn loops(
        &self,
        f: crate::lir::ids::LirFunctionId,
        out: &mut Vec<crate::lir::ids::LirFunctionId>,
    ) {
        if self.cyclic.contains(&f) {
            out.push(f);
        }
        for c in &self.calls[&f] {
            self.loops(*c, out);
        }
    }
    fn depth(&self, f: crate::lir::ids::LirFunctionId) -> u32 {
        1 + self.calls[&f]
            .iter()
            .map(|c| self.depth(*c))
            .max()
            .unwrap_or(0)
    }
}

fn m4_cyclic(f: &crate::lir::function::LirFunction) -> bool {
    use crate::lir::inst::Terminator;
    let succ = |b: crate::lir::ids::BlockId| -> Vec<crate::lir::ids::BlockId> {
        match f.blocks[b].terminator.as_ref().map(|t| &t.operation) {
            Some(Terminator::Jump { target, .. }) => vec![*target],
            Some(Terminator::Branch {
                then_target,
                else_target,
                ..
            }) => vec![*then_target, *else_target],
            Some(Terminator::Switch {
                arms,
                default_target,
                ..
            }) => arms
                .iter()
                .map(|a| a.target)
                .chain(std::iter::once(*default_target))
                .collect(),
            _ => vec![],
        }
    };
    let mut color = std::collections::HashMap::new();
    for start in f.blocks.keys() {
        if color.contains_key(&start) {
            continue;
        }
        color.insert(start, 1u8);
        let mut stack = vec![(start, succ(start))];
        while let Some((b, next)) = stack.last_mut() {
            if let Some(n) = next.pop() {
                match color.get(&n).copied() {
                    Some(1) => return true,
                    Some(_) => {}
                    None => {
                        color.insert(n, 1);
                        let s = succ(n);
                        stack.push((n, s));
                    }
                }
            } else {
                color.insert(*b, 2);
                stack.pop();
            }
        }
    }
    false
}

fn m4_ops(f: &crate::lir::function::LirFunction) -> Vec<String> {
    f.instructions
        .values()
        .map(|i| {
            let text = format!("{:?}", i.operation);
            let end = text
                .find(|c: char| c == ' ' || c == '{' || c == '(')
                .unwrap_or(text.len());
            text[..end].to_string()
        })
        .collect()
}

/// Dumps every linked function (source definition, kind, ABI, blocks, ticks, cycle, physical call instructions and
/// retained source call targets), checks that each function's physical calls equal its retained call associations,
/// and selects the source root by name among the initializers, then its callable through the initializer's retained
/// closure association (never roots()[0]).
fn m4_associate(label: &str, module: &mut crate::lir::module::LirModule, root: &str) -> M4Census {
    use crate::lir::function::FunctionOrigin;
    use crate::lir::inst::Instruction;
    let def_of = |f: &crate::lir::function::LirFunction| -> String {
        match f.origin {
            FunctionOrigin::PrivateP0S1(origin) => format!("{:?}", origin.definition()),
            other => format!("non-private {other:?}"),
        }
    };
    let (associations, kinds) = {
        let abi = module
            .private_p0_s1
            .as_mut()
            .expect("private source")
            .abi_mut_for_test();
        (
            abi.calls
                .iter()
                .map(|((d, ordinal), targets)| {
                    (
                        format!("{d:?}"),
                        *ordinal,
                        targets
                            .iter()
                            .map(|t| format!("{:?}", t.definition))
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>(),
            abi.declarations
                .iter()
                .map(|(d, decl)| (format!("{d:?}"), format!("{:?}", decl.kind)))
                .collect::<std::collections::BTreeMap<_, _>>(),
        )
    };
    let module = &*module;
    let source = module.private_p0_s1.as_ref().unwrap();
    let by_def = module
        .functions
        .iter()
        .map(|(id, f)| (def_of(f), id))
        .collect::<std::collections::BTreeMap<_, _>>();
    let roots = source.roots().to_vec();
    let mut source_name = std::collections::BTreeMap::new();
    for &r in &roots {
        let owner = def_of(&module.functions[r]);
        let built = source
            .closures()
            .filter(|c| format!("{:?}", c.owner) == owner)
            .collect::<Vec<_>>();
        println!(
            "M4_LINKED {label} root {r:?} {} constructs {:?}",
            module.functions[r].name,
            built
                .iter()
                .map(|c| (
                    c.function,
                    module.functions[c.function].name.clone(),
                    format!("{:?}", c.storage)
                ))
                .collect::<Vec<_>>()
        );
        source_name.insert(r, format!("{} (initializer)", module.functions[r].name));
        if let [only] = built.as_slice() {
            source_name.insert(only.function, module.functions[r].name.clone());
        }
    }
    let selected = roots
        .iter()
        .copied()
        .filter(|r| module.functions[*r].name == root)
        .collect::<Vec<_>>();
    assert_eq!(
        selected.len(),
        1,
        "M4_ROUTE {label} the source root {root} is not exactly one initializer"
    );
    let initializer = selected[0];
    let built = source
        .closures()
        .filter(|c| format!("{:?}", c.owner) == def_of(&module.functions[initializer]))
        .collect::<Vec<_>>();
    assert_eq!(
        built.len(),
        1,
        "M4_ROUTE {label} the root initializer does not construct exactly one callable"
    );
    let entry = built[0].function;
    let mut ticks = std::collections::BTreeMap::new();
    let mut cyclic = std::collections::BTreeSet::new();
    let mut calls = std::collections::BTreeMap::new();
    for (id, f) in module.functions.iter() {
        let def = def_of(f);
        let t = f
            .blocks
            .values()
            .map(|b| b.instructions.len() as u64 + 1)
            .sum::<u64>();
        let is_cyclic = m4_cyclic(f);
        let physical = f
            .instructions
            .values()
            .filter_map(|i| match &i.operation {
                Instruction::CallStatic { function, .. } => Some(format!(
                    "CallStatic {function:?} {}",
                    module.functions[*function].name
                )),
                Instruction::CallIndirect { signature, .. } => {
                    Some(format!("CallIndirect {signature:?}"))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut sites = Vec::new();
        for (owner, ordinal, targets) in &associations {
            if *owner != def {
                continue;
            }
            let ids = targets
                .iter()
                .map(|t| *by_def.get(t).expect("call target function"))
                .collect::<Vec<_>>();
            assert_eq!(
                ids.len(),
                1,
                "M4_ROUTE {label} a call site with {} targets",
                ids.len()
            );
            sites.push((*ordinal, ids[0]));
        }
        assert_eq!(
            physical.len(),
            sites.len(),
            "M4_ROUTE {label} {}: physical calls differ from retained associations",
            f.name
        );
        let ops = m4_ops(f);
        let count = |name: &str| ops.iter().filter(|op| op.as_str() == name).count();
        let static_calls = count("CallStatic");
        assert_eq!(
            count("CallIndirect"),
            static_calls,
            "initializer plus closure call pairs"
        );
        assert_eq!(
            count("BorrowProjection"),
            static_calls,
            "borrow each callee context"
        );
        assert_eq!(
            count("Release"),
            static_calls,
            "release each completed callee context"
        );
        for i in f.instructions.values() {
            if let Instruction::CallStatic { function, .. } = &i.operation {
                assert!(
                    sites.iter().any(|(_, t)| t == function),
                    "M4_ROUTE {label} a static call outside its association"
                );
            }
        }
        println!(
            "M4_LINKED {label} fn {id:?} {} source {:?} def {def} kind {:?} root {} conv {:?} params {:?} blocks {} instructions {} ticks {t} cyclic {is_cyclic} physical calls {physical:?} source call sites {:?} ops {:?}",
            f.name,
            source_name.get(&id),
            kinds.get(&def),
            roots.contains(&id),
            f.calling_convention,
            f.abi_signature
                .params
                .iter()
                .map(|p| (
                    format!("{:?}", p.ty),
                    format!("{:?}", p.role),
                    format!("{:?}", p.ownership)
                ))
                .collect::<Vec<_>>(),
            f.blocks.len(),
            f.instructions.len(),
            sites
                .iter()
                .map(|(o, t)| (*o, *t, source_name.get(t).cloned().unwrap_or_default()))
                .collect::<Vec<_>>(),
            m4_ops(f)
        );
        ticks.insert(id, t);
        if is_cyclic {
            cyclic.insert(id);
        }
        calls.insert(id, sites.into_iter().map(|(_, t)| t).collect::<Vec<_>>());
    }
    println!(
        "M4_ROUTE {label} root {root}: initializer {initializer:?}, callable {entry:?} ({:?}) by the retained closure association",
        source_name.get(&entry)
    );
    M4Census {
        ticks,
        cyclic,
        calls,
        source_name,
        initializer,
        entry,
    }
}

/// Certifies the fixed work price before any interpreter exists: the initializer, non-loop and per-visit tick bounds
/// against CARD1_PROPOSED.md's ceilings, the acyclic call depth against 32, and the total instruction bound and
/// ceiling price against max_steps. Returns the instruction bound.
fn m4_certify(
    label: &str,
    c: &M4Census,
    rows: &[Vec<i64>],
    ceilings: (u64, u64, u64),
    max_steps: u64,
) -> u64 {
    let init = c.nonloop(c.initializer, 0);
    let nonloop = c.nonloop(c.entry, 0);
    let mut loops = Vec::new();
    c.loops(c.entry, &mut loops);
    let visit = loops.iter().map(|l| c.ticks[l]).max().unwrap_or(0);
    let depth = c.depth(c.entry).max(c.depth(c.initializer));
    let mut visits = 0u64;
    let mut bound = init;
    for row in rows {
        bound += nonloop;
        for l in &loops {
            let name = c.source_name.get(l).map(String::as_str).unwrap_or("?");
            let passes = m4_iterations(name, row)
                .unwrap_or_else(|| panic!("M4_PRICE {label} no pass count for loop {name}"));
            visits += passes;
            bound += passes * c.ticks[l];
        }
    }
    let price = ceilings.0 + rows.len() as u64 * ceilings.1 + visits * ceilings.2;
    println!(
        "M4_PRICE {label}: rows {}; initializer ticks <= {init} (ceiling {}); non-loop ticks per row <= {nonloop} (ceiling {}); ticks per loop visit <= {visit} (ceiling {}); loops per row {:?}; loop visits {visits}; call depth {depth} (limit {M4_MAX_CALL_DEPTH}); ceiling price {price}; instruction bound {bound}; max_steps {max_steps} (stated before running)",
        rows.len(),
        ceilings.0,
        ceilings.1,
        ceilings.2,
        loops
            .iter()
            .map(|l| c.source_name.get(l).cloned().unwrap_or_default())
            .collect::<Vec<_>>()
    );
    assert!(
        init <= ceilings.0
            && nonloop <= ceilings.1
            && visit <= ceilings.2
            && depth <= 4
            && depth <= M4_MAX_CALL_DEPTH
            && bound <= price
            && price <= max_steps,
        "M4_PRICE {label} NOT CERTIFIED"
    );
    println!("M4_PRICE {label} CERTIFIED before execution");
    bound
}

fn m4_entry<'a>(
    label: &str,
    module: &'a crate::lir::module::LirModule,
    c: &M4Census,
    max_steps: u64,
) -> (
    crate::lir::interpreter::Interpreter<'a>,
    crate::lir::interpreter::RuntimeValue,
) {
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    let limits = InterpreterLimits {
        max_call_depth: M4_MAX_CALL_DEPTH,
        max_steps,
    };
    let mut interpreter = Interpreter::validate_with_limits(module, limits)
        .unwrap_or_else(|e| panic!("M4_ROUTE {label} REFUSED at validation: {e}"));
    let profile = executable_fund_setup(
        &interpreter,
        c.initializer,
        crate::lir::types::P0S1Profile::single(0).unwrap(),
    );
    let initialized = interpreter
        .initialize_p0_s1_root(c.initializer, profile)
        .unwrap_or_else(|e| panic!("M4_ROUTE {label} REFUSED at root initialization: {e:?}"));
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        panic!("M4_ROUTE {label} the root did not initialize a complete callable");
    };
    assert_eq!(
        *entry, c.entry,
        "M4_ROUTE {label} the initialized callable differs from the retained association"
    );
    println!(
        "M4_ROUTE {label} initialized: limits max_steps {max_steps}, max_call_depth {M4_MAX_CALL_DEPTH}; state {:?}",
        interpreter.p0_s1_entry_state_for_test()
    );
    (interpreter, environment.clone())
}

fn m4_profile(
    interpreter: &crate::lir::interpreter::Interpreter<'_>,
    entry: crate::lir::ids::LirFunctionId,
) -> crate::lir::types::P0S1Profile {
    use crate::lir::types::P0S1Profile;
    executable_fund_setup(
        interpreter,
        entry,
        P0S1Profile {
            root_records: 1,
            setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
            payload_request_bytes: 0,
            initialization_words: 0,
            terminal_records: 1,
        },
    )
}

/// Asserts the linked entry ABI (the hidden borrowed environment, then one trivial I64 per logical coordinate in
/// source order) and builds the arguments.
fn m4_args(
    label: &str,
    module: &crate::lir::module::LirModule,
    entry: crate::lir::ids::LirFunctionId,
    environment: &crate::lir::interpreter::RuntimeValue,
    values: &[i64],
) -> Vec<crate::lir::interpreter::RuntimeValue> {
    use crate::lir::interpreter::RuntimeValue;
    use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership};
    let params = &module.functions[entry].abi_signature.params;
    let shape_ok = params.len() == values.len() + 1
        && params[0].role == AbiParameterRole::HiddenEnvironment
        && params[0].ownership == ParameterOwnership::Borrowed
        && params[1..].iter().all(|p| {
            p.role == AbiParameterRole::User
                && p.ty == LirType::I64
                && p.ownership == ParameterOwnership::Trivial
        });
    assert!(
        shape_ok,
        "M4_ROUTE {label} entry ABI is not [borrowed environment, {} x I64]: {params:?}",
        values.len()
    );
    std::iter::once(environment.clone())
        .chain(values.iter().map(|v| RuntimeValue::I64(*v)))
        .collect()
}

/// One complete sweep: every row admitted before link, one link, the census and the certified price before any
/// interpreter, then one interpreter (stated limits), each invocation funded on the current state, its receipt checked.
fn m4_sweep(
    label: &str,
    source: &str,
    root: &str,
    raw: &[Vec<String>],
    admit: &dyn Fn(&[String], &mut u32) -> Result<Vec<i64>, String>,
    max_steps: u64,
    ceilings: (u64, u64, u64),
    counters: &mut M4Counters,
) -> Result<Vec<(Vec<i64>, i64)>, String> {
    let mut admitted = Vec::with_capacity(raw.len());
    for row in raw {
        admitted.push(admit(row, &mut counters.checks)?);
    }
    counters.links += 1;
    println!("M4_ROUTE {label} checked source or explicitly constructed route control: {source:?}");
    let mut module =
        m4_link(source, root).map_err(|e| format!("M4_ROUTE {label} REFUSED at link: {e}"))?;
    let census = m4_associate(label, &mut module, root);
    let bound = m4_certify(label, &census, &admitted, ceilings, max_steps);
    counters.interpreters += 1;
    let (mut interpreter, environment) = m4_entry(label, &module, &census, max_steps);
    let mut rows = Vec::with_capacity(admitted.len());
    use crate::lir::interpreter::{EnvironmentObject, OwnershipEvent};
    let per_context = (std::mem::size_of::<EnvironmentObject>()
        + 4 * std::mem::size_of::<OwnershipEvent>()) as u64;
    let contexts = census.calls[&census.entry]
        .iter()
        .filter(|id| {
            census
                .source_name
                .get(id)
                .is_some_and(|n| n.ends_with(" (initializer)"))
        })
        .count();
    fn initializers(c: &M4Census, id: crate::lir::ids::LirFunctionId) -> u64 {
        c.calls[&id]
            .iter()
            .map(|child| {
                u64::from(
                    c.source_name
                        .get(child)
                        .is_some_and(|n| n.ends_with(" (initializer)")),
                ) + initializers(c, *child)
            })
            .sum()
    }
    let contexts = initializers(&census, census.entry).max(contexts as u64);
    let setup_first = m4_profile(&interpreter, census.entry).setup_request_bytes;
    let setup_ceiling = setup_first + raw.len().saturating_sub(1) as u64 * contexts * per_context;
    println!(
        "M4_SETUP before sweep: {contexts} contexts/invocation; object {} + 4*event {} = {per_context} bytes; first {setup_first}; finite {} row ceiling {setup_ceiling}; dead entries and event history, no live context leak",
        std::mem::size_of::<EnvironmentObject>(),
        std::mem::size_of::<OwnershipEvent>(),
        raw.len()
    );
    assert!(setup_ceiling <= 2_000_000);
    for values in admitted {
        counters.invocations += 1;
        let args = m4_args(label, &module, census.entry, &environment, &values);
        let profile = m4_profile(&interpreter, census.entry);
        assert_eq!(
            profile.setup_request_bytes,
            setup_first + rows.len() as u64 * contexts * per_context
        );
        assert!(profile.setup_request_bytes <= setup_ceiling);
        let before = interpreter.p0_s1_entry_state_for_test();
        let result = interpreter
            .execute_with_p0_s1_profile(census.entry, &args, profile)
            .map_err(|e| format!("M4_ROUTE {label} REFUSED at invocation {values:?}: {e}"))?;
        let receipt = interpreter.p0_s1_receipt().expect("invocation receipt");
        let after = interpreter.p0_s1_entry_state_for_test();
        let out = result
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect::<Vec<_>>();
        println!(
            "M4_ROW {label} {} {out:?} setup {} before {before:?} after {after:?} roots {}/{}/{} backing {}/{} metadata {}/{}",
            values
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(" "),
            profile.setup_request_bytes,
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots,
            receipt.backing_allocations,
            receipt.backing_deallocations,
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (0, 0, 0),
            "M4_ROUTE {label} {values:?}: a store-free run publishes no store root"
        );
        assert_eq!(
            receipt.backing_allocations, receipt.backing_deallocations,
            "M4_ROUTE {label} {values:?}: backing"
        );
        assert_eq!(
            receipt.metadata_request_bytes, receipt.metadata_released_bytes,
            "M4_ROUTE {label} {values:?}: metadata"
        );
        assert_eq!(
            after.2, 0,
            "M4_ROUTE {label} {values:?}: the call depth returned to zero"
        );
        assert_eq!(out.len(), 1);
        rows.push((values, out[0]));
    }
    let steps = interpreter.p0_s1_entry_state_for_test().0 as u64;
    println!(
        "M4_ROUTE {label} steps after {} rows {steps} (instruction bound {bound}, max_steps {max_steps})",
        rows.len()
    );
    assert!(
        steps <= bound,
        "M4_ROUTE {label} steps exceed the certified bound"
    );
    executable_finish(&mut interpreter, &environment);
    println!(
        "M4_ROUTE {label} rows {}; root released after return cleanup; finish clean (no live heap objects or root tokens; allocations = destructions)",
        rows.len()
    );
    Ok(rows)
}

fn m4_rows(rows: &[(i64, i64)]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|(a, b)| vec![a.to_string(), b.to_string()])
        .collect()
}

// product in order and by a deliberately reversed caller; plus the authentic asymmetric pair A(1,7) and A(7,1).
#[test]
fn m4_wrong_argument_order_detected() {
    let pairs = [(1, 7), (7, 1), (0, 31), (31, 0)];
    let expected = [39i64, 225, 31, 992];
    let mut counters = M4Counters::default();
    let good = m4_sweep(
        "order_good",
        ORDER_GOOD,
        "m4_order_good",
        &m4_rows(&pairs),
        &control_pair,
        M4_CONTROL_MAX_STEPS,
        M4_MASS_CEILINGS,
        &mut counters,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    for ((values, got), want) in good.iter().zip(expected) {
        println!("M4_ORDER good {values:?} -> {got} (ordered expectation {want})");
        assert_eq!(*got, want);
    }
    let bad = m4_sweep(
        "order_bad",
        ORDER_BAD,
        "m4_order_bad",
        &m4_rows(&pairs),
        &control_pair,
        M4_CONTROL_MAX_STEPS,
        M4_MASS_CEILINGS,
        &mut counters,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let mut detected = 0;
    for ((values, got), want) in bad.iter().zip(expected) {
        let mismatch = *got != want;
        println!(
            "M4_ORDER reversed {values:?} -> {got} (ordered expectation {want}): mismatch detected {mismatch}"
        );
        detected += usize::from(mismatch);
    }
    assert_eq!(
        detected, 4,
        "every swap must be detected against the ordered expectation"
    );
    let (g, r) = subject(false);
    let t = m4::translate(&g, r, Some(fresh())).unwrap();
    let authentic = m4_sweep(
        "mass_asymmetric",
        &t.source,
        "m4_mass",
        &m4_rows(&[(1, 7), (7, 1)]),
        &control_pair,
        M4_CONTROL_MAX_STEPS,
        M4_MASS_CEILINGS,
        &mut counters,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    println!(
        "M4_ORDER authentic A(1,7) = {} and A(7,1) = {}",
        authentic[0].1, authentic[1].1
    );
    assert_eq!((authentic[0].1, authentic[1].1), (8, 2));
    println!("M4_COUNTERS order {counters:?}");
}

// Constructed control (not a Lean capture): a caller that only calls a callee computing checked
// mul{x,4611686018427387904}. x = 1 returns 2^62 (positive twin, its own interpreter); x = 2 overflows in the callee.
#[test]
fn m4_callee_overflow_first_status_cleanup_terminal() {
    let mut module = m4_link(OVERFLOW, "m4_overflow_caller")
        .unwrap_or_else(|e| panic!("M4_OVERFLOW REFUSED at link: {e}"));
    let census = m4_associate("overflow", &mut module, "m4_overflow_caller");
    // Attempt 2: one source call links as the callee's initializer call, then the indirect call of its closure.
    let targets = census.calls[&census.entry].clone();
    let names = targets
        .iter()
        .map(|t| census.source_name.get(t).cloned().unwrap_or_default())
        .collect::<Vec<_>>();
    println!(
        "M4_OVERFLOW the caller's linked call sites target {names:?} (one source call: the callee's initializer, then its closure)"
    );
    assert_eq!(
        names,
        ["m4_overflow_callee (initializer)", "m4_overflow_callee"],
        "the caller's call sites are the callee's"
    );
    let callee = targets[1];
    let mul_owners = module
        .functions
        .iter()
        .filter(|(_, f)| m4_ops(f).iter().any(|o| o == "IMulChecked"))
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    assert_eq!(
        mul_owners,
        [callee],
        "the callee's body holds the module's only checked multiply"
    );
    let caller_ops = m4_ops(&module.functions[census.entry]);
    let callee_ops = m4_ops(&module.functions[callee]);
    let full = |f: crate::lir::ids::LirFunctionId| {
        module.functions[f]
            .instructions
            .values()
            .map(|i| format!("{:?}", i.operation))
            .collect::<Vec<_>>()
    };
    println!(
        "M4_OVERFLOW caller {:?} ops {caller_ops:?} full {:?}",
        census.source_name.get(&census.entry),
        full(census.entry)
    );
    println!(
        "M4_OVERFLOW callee {:?} ops {callee_ops:?} full {:?}",
        census.source_name.get(&callee),
        full(callee)
    );
    fn full_count(ops: &[String]) -> usize {
        ops.iter()
            .filter(|o| {
                o.contains("Mul")
                    || o.contains("Add")
                    || o.contains("Sub")
                    || o.contains("Binary")
                    || o.contains("Arith")
            })
            .count()
    }
    println!(
        "M4_OVERFLOW arithmetic-looking ops: caller {}, callee {}",
        full_count(&caller_ops),
        full_count(&callee_ops)
    );
    assert_eq!(
        full_count(&caller_ops),
        0,
        "the caller performs no arithmetic"
    );
    m4_certify(
        "overflow",
        &census,
        &[vec![1], vec![2]],
        M4_MASS_CEILINGS,
        M4_CONTROL_MAX_STEPS,
    );
    {
        let (mut interpreter, environment) =
            m4_entry("overflow_positive", &module, &census, M4_CONTROL_MAX_STEPS);
        let args = m4_args(
            "overflow_positive",
            &module,
            census.entry,
            &environment,
            &[1],
        );
        let profile = m4_profile(&interpreter, census.entry);
        let result = interpreter.execute_with_p0_s1_profile(census.entry, &args, profile);
        println!(
            "M4_OVERFLOW positive twin x = 1: {result:?}; state {:?}",
            interpreter.p0_s1_entry_state_for_test()
        );
        let values = result.expect("x = 1 stays in range");
        assert_eq!(
            values
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect::<Vec<_>>(),
            [4_611_686_018_427_387_904i64]
        );
        executable_finish(&mut interpreter, &environment);
    }
    let (mut interpreter, environment) =
        m4_entry("overflow", &module, &census, M4_CONTROL_MAX_STEPS);
    let args = m4_args("overflow", &module, census.entry, &environment, &[2]);
    let profile = m4_profile(&interpreter, census.entry);
    let before = interpreter.p0_s1_entry_state_for_test();
    let result = interpreter.execute_with_p0_s1_profile(census.entry, &args, profile);
    println!("M4_OVERFLOW x = 2: first status {result:?} (state before {before:?})");
    let receipt = interpreter.p0_s1_receipt();
    let state = interpreter.p0_s1_entry_state_for_test();
    println!(
        "M4_OVERFLOW cleanup at return, caller root still retained: receipt {receipt:?}; entry state {state:?}"
    );
    let error = result
        .err()
        .expect("the callee's checked overflow must refuse");
    assert_eq!(error, "Integer overflow");
    let receipt = receipt.expect("a refused invocation still publishes its receipt");
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (0, 0, 0)
    );
    assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
    assert_eq!(
        receipt.metadata_request_bytes,
        receipt.metadata_released_bytes
    );
    assert_eq!(state.2, 0, "the call depth unwound");
    executable_finish(&mut interpreter, &environment);
    println!(
        "M4_OVERFLOW terminal: the retained caller root released only after return cleanup; finish clean (no live heap objects or root tokens; allocations = destructions)"
    );
}

// Constructed control: a call inside a J-1 branch arm. The unchanged route must refuse at the current J-1 guard.
#[test]
fn m4_call_in_j1_branch_refuses() {
    let error = m4_link(BRANCH, "m4_branch_caller")
        .err()
        .expect("a call inside a J-1 branch must refuse");
    println!("M4_J1 first refusal (link): {error}");
    assert!(
        error
            .contains("private executable CFG ownership joins/stack frame plans remain unfinished"),
        "not the J-1 guard"
    );
}

// Constructed control: an otherwise M2-A-shaped scalar loop whose update calls a helper. The unchanged route must refuse
// at the sequence loop-body acquisition check.
#[test]
fn m4_call_in_loop_step_refuses() {
    let error = m4_link(LOOP_STEP, "m4_step_caller")
        .err()
        .expect("a call inside a loop step must refuse");
    println!("M4_LOOP_STEP first refusal (link): {error}");
    assert!(
        error.contains("private loop step acquires storage outside the first loop profile"),
        "not the loop-body check"
    );
}

#[derive(Debug, PartialEq, Eq)]
enum BridgeError {
    Admission(Refusal),
    Route(String),
}
fn receive(
    g: &NormalizedExportV1,
    r: usize,
    context: FreshModules<'_>,
    t: &Translation,
    raw: &[Vec<String>],
    counters: &mut M4Counters,
) -> Result<Vec<(Vec<i64>, i64)>, BridgeError> {
    counters.checks += 1;
    let checked = m4::check(g, r, Some(context), t).map_err(BridgeError::Admission)?;
    for row in raw {
        m4::input(&checked, row).map_err(BridgeError::Admission)?;
    }
    let energy = checked.profile() == m4::Profile::Energy;
    m4_sweep(
        if energy { "energy" } else { "mass" },
        &t.source,
        &checked.root_name(),
        raw,
        &|row, n| {
            *n += 1;
            m4::input(&checked, row).map_err(|e| e.to_string())
        },
        if energy {
            M4_ENERGY_MAX_STEPS
        } else {
            M4_MASS_MAX_STEPS
        },
        if energy {
            M4_ENERGY_CEILINGS
        } else {
            M4_MASS_CEILINGS
        },
        counters,
    )
    .map_err(BridgeError::Route)
}
fn oracle(s: &str, k: usize, expected: usize) -> Vec<(Vec<i64>, i64)> {
    assert!(s.trim().starts_with('[') && s.trim().ends_with(']'));
    assert!(
        s.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c)),
        "elided or nonliteral oracle"
    );
    let v = s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(v.len(), (k + 1) * expected);
    let rows = v
        .chunks_exact(k + 1)
        .map(|x| (x[..k].to_vec(), x[k]))
        .collect::<Vec<_>>();
    for (i, (args, _)) in rows.iter().enumerate() {
        assert_eq!(
            *args,
            if k == 2 {
                vec![(i / 32) as i64, (i % 32) as i64]
            } else {
                vec![i as i64]
            }
        );
    }
    rows
}
fn authentic(energy: bool) {
    let (g, r) = subject(energy);
    let t = m4::translate(&g, r, Some(fresh())).unwrap();
    let checked = m4::check(&g, r, Some(fresh()), &t).unwrap();
    assert_eq!(t.receipt.records.len(), if energy { 95 } else { 90 });
    assert_eq!(
        (t.receipt.classes.len(), t.receipt.edges.len()),
        if energy { (8, 7) } else { (4, 3) }
    );
    assert_eq!(t.receipt.bounds.len(), t.receipt.edges.len());
    assert_eq!(t.receipt.linked_depth_bound, if energy { 4 } else { 3 });
    for edge in &t.receipt.edges {
        let position = |id| {
            t.receipt
                .topological_order
                .iter()
                .position(|i| *i == id)
                .unwrap()
        };
        assert!(position(edge.callee) < position(edge.owner));
    }
    assert_eq!(
        t.receipt.argument_order,
        if energy { vec!["n"] } else { vec!["cut", "n"] }
    );
    assert_eq!(
        t.receipt.abi_order,
        if energy {
            vec!["Borrowed EnvironmentRef env", "Trivial I64 n"]
        } else {
            vec![
                "Borrowed EnvironmentRef env",
                "Trivial I64 cut",
                "Trivial I64 n",
            ]
        }
    );
    // The captured handwritten smoke is only a test oracle for target shape.
    // The translator never reads it, and the independent checker parses our output.
    let smoke = if energy {
        include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/m4_energy.loom")
    } else {
        include_str!("../../../../tools/lean_transpiler/tests/fixtures/m4/m4_mass.loom")
    };
    assert_eq!(
        t.source.lines().collect::<std::collections::BTreeSet<_>>(),
        smoke.lines().collect::<std::collections::BTreeSet<_>>()
    );
    let size = if energy { 23 } else { 1024 };
    let raw = (0..size)
        .map(|i| {
            if energy {
                vec![((i * 7) % 23).to_string()]
            } else {
                let j = (i * 389) % 1024;
                vec![(j / 32).to_string(), (j % 32).to_string()]
            }
        })
        .collect::<Vec<_>>();
    let mut attempts = M4Counters::default();
    let actual = receive(&g, r, fresh(), &t, &raw, &mut attempts).unwrap();
    let eval = oracle(
        if energy { ENERGY_EVAL } else { MASS_EVAL },
        if energy { 1 } else { 2 },
        size,
    );
    let reduce = oracle(
        if energy { ENERGY_REDUCE } else { MASS_REDUCE },
        if energy { 1 } else { 2 },
        size,
    );
    assert_eq!(eval, reduce);
    let expected = eval
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut seen = std::collections::BTreeSet::new();
    for (args, v) in actual {
        assert!(seen.insert(args.clone()));
        assert_eq!(v, expected[&args], "#eval and #reduce {args:?}");
        assert!((0..=checked.output_max()).contains(&v));
    }
    assert_eq!(
        (
            seen.len(),
            attempts.links,
            attempts.interpreters,
            attempts.invocations
        ),
        (size, 1, 1, size as u32)
    );
    println!(
        "M4_ORACLES energy={energy}: {size}/{size} against both #eval and #reduce; {attempts:?}"
    );
    for entry in &t.receipt.core {
        println!(
            "M4_CORE {:?} {} present={}",
            entry.name,
            entry
                .record_sha256
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            entry.present_in_subject
        );
    }
    println!("M4_TRANSLATION {:?}", t.source);
    println!("M4_RECEIPT {:?}", t.receipt);
}
#[test]
fn m4_authentic_mass_1024() {
    authentic(false)
}
#[test]
fn m4_authentic_energy_23() {
    authentic(true)
}

fn append(g: &mut NormalizedExportV1, e: LeanExprV1) -> LeanExprRef {
    let mut v = g.exprs.to_vec();
    let r = LeanExprRef(v.len() as u32);
    v.push(e);
    g.exprs = v.into();
    r
}
fn apply(g: &mut NormalizedExportV1, h: LeanExprRef, args: &[LeanExprRef]) -> LeanExprRef {
    args.iter().fold(h, |function, argument| {
        append(
            g,
            LeanExprV1::App {
                function,
                argument: *argument,
            },
        )
    })
}
fn body(g: &NormalizedExportV1, r: LeanExprRef) -> LeanExprRef {
    let LeanExprV1::Lambda { body, .. } = g.exprs[r.0 as usize] else {
        panic!("lambda")
    };
    body
}
fn rewrite(
    g: &mut NormalizedExportV1,
    r: LeanExprRef,
    target: LeanExprRef,
    replacement: LeanExprRef,
) -> LeanExprRef {
    if r == target {
        return replacement;
    }
    let mut e = g.exprs[r.0 as usize].clone();
    let mut changed = false;
    let mut child = |r: &mut LeanExprRef| {
        let n = rewrite(g, *r, target, replacement);
        changed |= n != *r;
        *r = n;
    };
    match &mut e {
        LeanExprV1::App { function, argument } => {
            child(function);
            child(argument);
        }
        LeanExprV1::Lambda { binder, body } | LeanExprV1::Pi { binder, body } => {
            child(&mut binder.binder_type);
            child(body);
        }
        LeanExprV1::Projection { value, .. } => child(value),
        _ => (),
    }
    if changed { append(g, e) } else { r }
}
fn const_ref(g: &mut NormalizedExportV1, id: usize) -> LeanExprRef {
    let name = g.declarations[id].qualified_name.clone();
    let n = (0..g.names.entries.len())
        .map(|i| LeanNameRef(i as u32))
        .find(|n| g.names.qualified(*n) == name)
        .unwrap();
    append(
        g,
        LeanExprV1::Const {
            declaration: n,
            universe_arguments: Vec::new().into(),
        },
    )
}
fn replace_body(g: &mut NormalizedExportV1, id: usize, replacement: LeanExprRef) {
    let outer = g.declarations[id].body.unwrap();
    let mut inner = outer;
    while let LeanExprV1::Lambda { body, .. } = g.exprs[inner.0 as usize] {
        inner = body;
    }
    let new = rewrite(g, outer, inner, replacement);
    g.declarations[id].body = Some(new);
}
fn refusal(
    g: &NormalizedExportV1,
    r: usize,
    context: FreshModules<'_>,
    expected: Refusal,
    label: &str,
) {
    let (good, gr) = subject(false);
    let t = m4::translate(&good, gr, Some(fresh())).unwrap();
    assert_eq!(
        m4::translate(g, r, Some(context)),
        Err(expected),
        "translate {label}"
    );
    assert_eq!(
        m4::check(g, r, Some(context), &t),
        Err(expected),
        "checker {label}"
    );
    let mut attempts = M4Counters::default();
    assert_eq!(
        receive(
            g,
            r,
            context,
            &t,
            &[vec!["0".into(), "0".into()]],
            &mut attempts
        ),
        Err(BridgeError::Admission(expected)),
        "adapter {label}"
    );
    assert_eq!(
        (attempts.links, attempts.interpreters, attempts.invocations),
        (0, 0, 0)
    );
    println!("M4_REFUSAL {label}: {expected}; {attempts:?}");
}
fn negative(bytes: &[u8], root: &str, expected: Refusal) {
    let raw = decode(bytes).unwrap();
    let g = normalize(&raw);
    let r = id(&g, root);
    refusal(&g, r, fresh(), expected, root);
}
#[test]
fn m4_refuses_partial_application_before_link() {
    negative(
        NEG_PARTIAL,
        "LeanLoomM4Neg.partialCount",
        Refusal::PartialApplication,
    )
}
#[test]
fn m4_refuses_higher_order_dynamic_target_before_link() {
    negative(
        NEG_HIGHER,
        "LeanLoomM4Neg.higherOrder",
        Refusal::HigherOrder,
    );
    let (mut g, r) = subject(false);
    let lhs = append(&mut g, LeanExprV1::Local { de_bruijn_index: 1 });
    let rhs = append(&mut g, LeanExprV1::Local { de_bruijn_index: 0 });
    let e = apply(&mut g, lhs, &[rhs]);
    replace_body(&mut g, r, e);
    refusal(&g, r, fresh(), Refusal::HigherOrder, "dynamic local head");
}
#[test]
fn m4_refuses_cross_definition_cycle_before_link() {
    // Constructed normalized-AST cycle. Lean's captured mutual negative uses a
    // product-valued brecOn and is not misrepresented as a direct exported cycle.
    let (mut g, r) = subject(false);
    let callee = id(&g, "LeanLoomM3.countBelow");
    let h = const_ref(&mut g, r);
    let x = append(&mut g, LeanExprV1::Local { de_bruijn_index: 1 });
    let y = append(&mut g, LeanExprV1::Local { de_bruijn_index: 0 });
    let e = apply(&mut g, h, &[x, y]);
    replace_body(&mut g, callee, e);
    refusal(&g, r, fresh(), Refusal::Cycle, "A -> count -> A");
}
#[test]
fn m4_refuses_opaque_non_definition_target_before_link() {
    negative(NEG_OPAQUE, "LeanLoomM4Neg.callsOpaque", Refusal::TargetKind)
}
#[test]
fn m4_refuses_conflicting_custody_before_link() {
    let (g, r) = subject(false);
    let conflicting = format!(
        "{CUSTODY}CUSTODY LeanLoomM4.shiftedWindowMass LeanLoomM1.bump module AnotherModule kind definition safety=safe hints=regular:1 levels 0 extern false implemented_by none noncomputable false\n"
    );
    let mut c = fresh();
    c.custody = &conflicting;
    refusal(
        &g,
        r,
        c,
        Refusal::Custody,
        "conflicting defining-module record",
    );
}
#[test]
fn m4_refuses_callee_domain_before_link() {
    let (g, r) = subject(true);
    let t = m4::translate(&g, r, Some(fresh())).unwrap();
    let mut a = M4Counters::default();
    assert_eq!(
        receive(&g, r, fresh(), &t, &[vec!["23".into()]], &mut a),
        Err(BridgeError::Admission(Refusal::CalleeDomain))
    );
    assert_eq!((a.links, a.interpreters, a.invocations), (0, 0, 0));
    println!("M4_REFUSAL SumTo(23)=276 exceeds ClampSq domain255; {a:?}");
}
#[test]
fn m4_refuses_out_of_domain_input_before_link() {
    for energy in [false, true] {
        let (g, r) = subject(energy);
        let t = m4::translate(&g, r, Some(fresh())).unwrap();
        for bad in ["32", "-1", "abc", "99999999999999999999999", "00", ""] {
            for coordinate in 0..if energy { 1 } else { 2 } {
                let mut row = vec!["0".to_string(); if energy { 1 } else { 2 }];
                row[coordinate] = bad.into();
                let mut a = M4Counters::default();
                let result = receive(&g, r, fresh(), &t, &[row], &mut a);
                assert_eq!(
                    result,
                    Err(BridgeError::Admission(if bad == "32" {
                        Refusal::OutOfDomain
                    } else {
                        Refusal::InvalidInput
                    }))
                );
                assert_eq!((a.links, a.interpreters, a.invocations), (0, 0, 0));
                println!("M4_REFUSAL input energy={energy} coordinate={coordinate} {bad:?}; {a:?}");
            }
        }
    }
}
#[test]
fn m4_refuses_source_mismatch_before_link() {
    let (g, r) = subject(false);
    let changed = format!("{CALLER}\n-- changed\n");
    let mut c = fresh();
    c.caller_source = &changed;
    refusal(&g, r, c, Refusal::SourceMismatch, "caller source bytes");
    let changed = format!("{SUPPORT}\n-- changed\n");
    let mut c = fresh();
    c.support_source = &changed;
    refusal(&g, r, c, Refusal::SourceMismatch, "support source bytes");
    let mut o = CALLER_OLEAN.to_vec();
    o[0] ^= 1;
    let mut c = fresh();
    c.caller_olean = &o;
    refusal(&g, r, c, Refusal::SourceMismatch, "caller olean bytes");
    let mut o = SUPPORT_OLEAN.to_vec();
    o[0] ^= 1;
    let mut c = fresh();
    c.support_olean = &o;
    refusal(&g, r, c, Refusal::SourceMismatch, "support olean bytes");
}
#[test]
fn m4_refuses_caller_own_control_before_link() {
    let (mut g, r) = subject(false);
    let count = id(&g, "LeanLoomM3.countBelow");
    let outer = g.declarations[count].body.unwrap();
    let e = body(&g, body(&g, outer));
    replace_body(&mut g, r, e);
    refusal(
        &g,
        r,
        fresh(),
        Refusal::CallerControl,
        "caller owns brecOn rather than a straight-line call",
    );
    let (mut g, r) = subject(true);
    let clamp = id(&g, "LeanLoomM2.clampSq");
    let e = body(&g, g.declarations[clamp].body.unwrap());
    replace_body(&mut g, r, e);
    refusal(&g, r, fresh(), Refusal::CallerControl, "caller owns ite");
}
#[test]
fn m4_refuses_leaf_outside_admitted_classes_before_link() {
    let (mut g, r) = subject(false);
    let leaf = id(&g, "LeanLoomM1.bump");
    let lit = append(
        &mut g,
        LeanExprV1::Literal(LeanLiteralV1::Natural("17".into())),
    );
    replace_body(&mut g, leaf, lit);
    refusal(&g, r, fresh(), Refusal::LeafClass, "uncaptured scalar leaf");
    // The actual mutual-recursion capture is a product-valued recurrence, beyond
    // the scalar leaf classes. It refuses at its outer recursor grammar.
    negative(
        NEG_CYCLE,
        "LeanLoomM4Neg.evenSteps",
        Refusal::MutualRecursion,
    );
}
#[test]
fn m4_checker_rejects_target_receipt_graph_core_and_tool_tampering() {
    let (g, r) = subject(true);
    let t = m4::translate(&g, r, Some(fresh())).unwrap();
    let mut bad = t.clone();
    bad.source = bad.source.replacen("add{", "mul{", 1);
    assert_eq!(m4::check(&g, r, Some(fresh()), &bad), Err(Refusal::Target));
    let mut mutations = Vec::new();
    let mut x = t.clone();
    x.receipt.linked_depth_bound = 5;
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.version = 6;
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.edges[0].callee = r;
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.topological_order.reverse();
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.core[0].record_sha256[0] ^= 1;
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.records[0].defining_module = "elsewhere".into();
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.bounds[0].argument_max[0] += 1;
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.mappings[0].start += 1;
    mutations.push(x);
    let mut x = t.clone();
    x.receipt.abi_order.reverse();
    mutations.push(x);
    for bad in mutations {
        assert_eq!(m4::check(&g, r, Some(fresh()), &bad), Err(Refusal::Receipt));
    }
    let mut c = fresh();
    c.lean_binary_sha256 = "wrong";
    assert_eq!(m4::check(&g, r, Some(c), &t), Err(Refusal::Toolchain));
    let mut c = fresh();
    c.exporter_binary_sha256 = "wrong";
    assert_eq!(m4::check(&g, r, Some(c), &t), Err(Refusal::Toolchain));
    assert_eq!(
        m4::check(&g, r, None, &t),
        Err(Refusal::UnknownExecutionContext)
    );
    let mut changed = g.clone();
    let core = id(&changed, "Nat.brecOn.go");
    changed.declarations[core].body = Some(changed.declarations[r].body.unwrap());
    assert!(matches!(
        m4::translate(&changed, r, Some(fresh())),
        Err(Refusal::SourceMismatch) | Err(Refusal::CoreRecord)
    ));
    for energy in [false, true] {
        let (g, r) = subject(energy);
        let valid = m4::translate(&g, r, Some(fresh())).unwrap();
        let mut present = 0;
        let mut absent = 0;
        for entry in &valid.receipt.core {
            let mut changed = g.clone();
            if let Some(index) = changed
                .declarations
                .iter()
                .position(|d| d.qualified_name == entry.name)
            {
                // Full kernel facts, bodies and types are in the canonical pin.
                changed.declarations[index].declared_type = changed.declarations[r].declared_type;
                changed.declarations[index].body = Some(changed.declarations[r].body.unwrap());
                present += 1;
            } else {
                let mut forged = changed.declarations[r].clone();
                forged.qualified_name = entry.name.clone();
                let mut declarations = changed.declarations.to_vec();
                declarations.push(forged);
                changed.declarations = declarations.into();
                absent += 1;
            }
            assert!(
                m4::translate(&changed, r, Some(fresh())).is_err(),
                "unbound core record {:?}",
                entry.name
            );
            assert!(
                m4::check(&changed, r, Some(fresh()), &valid).is_err(),
                "checker accepted changed core {:?}",
                entry.name
            );
        }
        println!(
            "M4_CORE_TAMPER energy={energy}: {present} present changed and {absent} absent forged; all rejected"
        );
    }
}
