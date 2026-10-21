//! M3 receiving adapter. Captured oracles never enter translation or execution.
use super::*;
use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
use crate::lir::types::{AbiParameterRole, LirType, P0S1Profile, ParameterOwnership};
use lean_transpiler::{
    m3::{self, FreshModule, InputPair, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};
const MODULE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/MilestoneM3.lean");
const COUNT: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m3/count_below.ndjson");
const SUM: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m3/sum_below_cut.ndjson");
const COUNT_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/eval-countBelow.stdout");
const SUM_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/eval-sumBelowCut.stdout");
const COUNT_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/reduce2-countBelow.stdout");
const SUM_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/reduce2-sumBelowCut.stdout");
const COUNT_TARGET: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/m3_count_below.loom");
const SUM_TARGET: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m3/m3_sum_below_cut.loom");
const TAKEN: &str = include_str!(
    "../../../../tools/lean_transpiler/tests/fixtures/m3/m3_control_taken_overflow.loom"
);
const UNTAKEN: &str = include_str!(
    "../../../../tools/lean_transpiler/tests/fixtures/m3/m3_control_untaken_lazy.loom"
);
const MAX_STEPS: u64 = 4_000_000; // Card 1 price: 1,024*50 + 15,872*100 = 1,638,400.
fn fresh(source: &str) -> FreshModule<'_> {
    FreshModule {
        source,
        lean_binary_sha256: lean_transpiler::m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: lean_transpiler::m2::EXPORTER_BINARY_SHA256,
    }
}
fn subject(sum: bool) -> (NormalizedExportV1, usize) {
    let raw = decode(if sum { SUM } else { COUNT }).unwrap();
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
        if sum {
            "LeanLoomM3.sumBelowCut"
        } else {
            "LeanLoomM3.countBelow"
        },
    );
    (g, r)
}
#[derive(Default, Debug)]
struct Attempts {
    check: usize,
    link: usize,
    invoke: usize,
}
#[derive(Debug, PartialEq, Eq)]
enum BridgeError {
    Admission(Refusal),
    Route(String),
}
impl From<Refusal> for BridgeError {
    fn from(e: Refusal) -> Self {
        Self::Admission(e)
    }
}
fn id(g: &NormalizedExportV1, n: &str) -> usize {
    let ids = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| d.qualified_name == LeanQualifiedName::from_dotted(n))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 1);
    ids[0]
}
fn spine(g: &NormalizedExportV1, mut r: LeanExprRef) -> (LeanExprRef, Vec<LeanExprRef>) {
    let mut args = Vec::new();
    while let LeanExprV1::App { function, argument } = g.exprs[r.0 as usize] {
        args.push(argument);
        r = function;
    }
    args.reverse();
    (r, args)
}
fn body(g: &NormalizedExportV1, r: LeanExprRef) -> LeanExprRef {
    let LeanExprV1::Lambda { body, .. } = g.exprs[r.0 as usize] else {
        panic!()
    };
    body
}
fn constant_id(g: &NormalizedExportV1, r: LeanExprRef) -> usize {
    let LeanExprV1::Const { declaration, .. } = g.exprs[r.0 as usize] else {
        panic!()
    };
    let n = g.names.qualified(declaration);
    g.declarations
        .iter()
        .position(|d| d.qualified_name == n)
        .unwrap()
}
fn replace_constant(g: &mut NormalizedExportV1, at: LeanExprRef, dotted: &str) {
    let wanted = LeanQualifiedName::from_dotted(dotted);
    if g.declarations.iter().any(|d| d.qualified_name == wanted) {
        let n = (0..g.names.entries.len())
            .map(|i| LeanNameRef(i as u32))
            .find(|r| g.names.qualified(*r) == wanted)
            .unwrap();
        if let LeanExprV1::Const { declaration, .. } = &mut g.exprs[at.0 as usize] {
            *declaration = n;
        }
        return;
    }
    let old = constant_id(g, at);
    let mut names = g.names.entries.to_vec();
    let mut parent = LeanNameRef(0);
    for segment in dotted.split('.') {
        let next = LeanNameRef(names.len() as u32);
        names.push(LeanNameEntryV1::Child {
            parent,
            segment: LeanNameSegmentV1::String(segment.into()),
        });
        parent = next;
    }
    g.names.entries = names.into();
    let mut declarations = g.declarations.to_vec();
    let mut d = declarations[old].clone();
    d.qualified_name = LeanQualifiedName::from_dotted(dotted);
    d.declaration_group = Some(LeanDeclarationGroupMemberV1 {
        members: vec![d.qualified_name.clone()].into(),
        ordinal: Some(0),
    });
    declarations.push(d);
    g.declarations = declarations.into();
    if let LeanExprV1::Const { declaration, .. } = &mut g.exprs[at.0 as usize] {
        *declaration = parent;
    }
}
fn append(g: &mut NormalizedExportV1, e: LeanExprV1) -> LeanExprRef {
    let mut es = g.exprs.to_vec();
    let r = LeanExprRef(es.len() as u32);
    es.push(e);
    g.exprs = es.into();
    r
}

// Rebuild only changed ancestors, preserving backwards edges in refusal graphs.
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
    let mut child = |x: &mut LeanExprRef| {
        let n = rewrite(g, *x, target, replacement);
        changed |= n != *x;
        *x = n;
    };
    match &mut e {
        LeanExprV1::App { function, argument } => {
            child(function);
            child(argument)
        }
        LeanExprV1::Lambda { binder, body } | LeanExprV1::Pi { binder, body } => {
            child(&mut binder.binder_type);
            child(body)
        }
        LeanExprV1::Projection { value, .. } => child(value),
        _ => (),
    };
    if changed { append(g, e) } else { r }
}

fn route(
    source: &str,
    pairs: &[InputPair],
    output_max: i64,
    overflow: bool,
    a: &mut Attempts,
) -> Result<Vec<(i64, i64, i64)>, BridgeError> {
    let file = SourceFile::new(source);
    let identity = SourceCompilationIdentityContextV1::new(
        vec!["lean".into(), "m3".into()],
        vec!["m3_fn0".into()],
        vec![],
    )
    .unwrap();
    a.link += 1;
    let module = Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            identity,
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .map_err(|e| BridgeError::Route(format!("FIRST ROUTE REFUSAL at link: {e:#}")))?;
    let limits = InterpreterLimits {
        max_steps: MAX_STEPS,
        ..InterpreterLimits::default()
    };
    let (mut interpreter, entry, environment) = executable_entry(&module, limits);
    let params = &module.functions[entry].abi_signature.params;
    assert_eq!(params.len(), 3);
    assert_eq!(
        (
            params[0].ty.clone(),
            params[0].role.clone(),
            params[0].ownership.clone()
        ),
        (
            LirType::EnvironmentRef,
            AbiParameterRole::HiddenEnvironment,
            ParameterOwnership::Borrowed
        )
    );
    for p in &params[1..] {
        assert_eq!(
            (p.ty.clone(), p.role.clone(), p.ownership.clone()),
            (
                LirType::I64,
                AbiParameterRole::User,
                ParameterOwnership::Trivial
            )
        );
    }
    println!("M3_ABI [env, I64 cut, I64 n] {params:?}; max_steps={MAX_STEPS}; one interpreter");
    let mut rows = Vec::new();
    for pair in pairs {
        let [cut, n] = pair.components();
        let profile = executable_fund_setup(
            &interpreter,
            entry,
            P0S1Profile {
                root_records: 1,
                setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
                payload_request_bytes: 0,
                initialization_words: 0,
                terminal_records: 1,
            },
        );
        let args = [
            environment.clone(),
            RuntimeValue::I64(cut),
            RuntimeValue::I64(n),
        ];
        a.invoke += 1;
        let result = interpreter.execute_with_p0_s1_profile(entry, &args, profile);
        if overflow {
            assert_eq!(
                result.as_ref().err().map(String::as_str),
                Some("Integer overflow")
            );
            println!("M3_OVERFLOW FIRST_STATUS {result:?}");
        }
        let receipt = interpreter.p0_s1_receipt().unwrap();
        let state = interpreter.p0_s1_entry_state_for_test();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (0, 0, 0)
        );
        assert_eq!(
            (receipt.backing_allocations, receipt.backing_deallocations),
            (0, 0)
        );
        assert_eq!(
            (
                receipt.metadata_request_bytes,
                receipt.metadata_released_bytes
            ),
            (32, 32)
        );
        assert_eq!(state.2, 0);
        if overflow {
            assert_eq!(state.5, 1);
            println!("M3_OVERFLOW CLEANUP receipt={receipt:?} state={state:?}");
            continue;
        }
        let values = result
            .map_err(|e| BridgeError::Route(format!("FIRST ROUTE REFUSAL cut={cut} n={n}: {e}")))?;
        let [value] = values.as_slice() else {
            return Err(BridgeError::Route("result arity".into()));
        };
        let value = value
            .as_i64()
            .map_err(|e| BridgeError::Route(e.to_string()))?;
        assert!((0..=output_max).contains(&value));
        rows.push((cut, n, value));
        println!(
            "M3_ROW cut={cut} n={n} value={value} setup={}",
            profile.setup_request_bytes
        );
    }
    println!("M3_STEPS {}", interpreter.p0_s1_entry_state_for_test().0);
    executable_finish(&mut interpreter, &environment);
    println!("M3_TERMINAL receipt checks before caller root release; finish clean");
    Ok(rows)
}
fn execute(
    g: &NormalizedExportV1,
    r: usize,
    source: &str,
    t: &Translation,
    pairs: &[(String, String)],
    a: &mut Attempts,
) -> Result<Vec<(i64, i64, i64)>, BridgeError> {
    a.check += 1;
    let checked = m3::check(g, r, Some(fresh(source)), t)?;
    let inputs = pairs
        .iter()
        .map(|(cut, n)| m3::input(checked, cut, n))
        .collect::<Result<Vec<_>, _>>()?;
    route(&t.source, &inputs, checked.output_max(), false, a)
}
fn oracle(s: &str) -> Vec<(i64, i64, i64)> {
    let s = s.trim();
    assert!(s.starts_with('[') && s.ends_with(']'));
    assert!(
        s.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c)),
        "elided/nonliteral oracle"
    );
    let numbers = s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(numbers.len(), 3 * 1024);
    let rows = numbers
        .chunks_exact(3)
        .map(|x| (x[0], x[1], x[2]))
        .collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!((row.0, row.1), ((i / 32) as i64, (i % 32) as i64));
    }
    rows
}
fn authentic(sum: bool) {
    let (g, r) = subject(sum);
    let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
    assert_eq!(t.source, if sum { SUM_TARGET } else { COUNT_TARGET });
    let checked = m3::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    assert_eq!(
        (checked.input_max(), checked.output_max()),
        (31, if sum { 465 } else { 31 })
    );
    assert_eq!(t.receipt.argument_order, ["cut", "n"]);
    assert_eq!(
        t.receipt.abi_order,
        [
            "Borrowed EnvironmentRef env",
            "Trivial I64 cut",
            "Trivial I64 n"
        ]
    );
    let inputs = (0usize..1024)
        .map(|i| {
            let k = (i * 73 + 19) % 1024;
            ((k / 32).to_string(), (k % 32).to_string())
        })
        .collect::<Vec<_>>();
    let mut a = Attempts::default();
    let actual = execute(&g, r, MODULE, &t, &inputs, &mut a).unwrap();
    let eval = oracle(if sum { SUM_EVAL } else { COUNT_EVAL });
    let reduce = oracle(if sum { SUM_REDUCE } else { COUNT_REDUCE });
    assert_eq!(eval, reduce);
    let mut seen = [false; 1024];
    for (cut, n, value) in actual {
        let i = (cut * 32 + n) as usize;
        assert!(!seen[i]);
        seen[i] = true;
        assert_eq!(value, eval[i].2, "#eval ({cut},{n})");
        assert_eq!(value, reduce[i].2, "#reduce ({cut},{n})");
    }
    assert!(seen.into_iter().all(|x| x));
    assert_eq!((a.check, a.link, a.invoke), (1, 1, 1024));
    for entry in &t.receipt.core {
        println!(
            "M3_CORE {:?} {} present={}",
            entry.name,
            entry
                .record_sha256
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            entry.present_in_subject
        );
    }
    println!("M3_RECEIPT {:?}", t.receipt);
    println!("M3_ORACLE sum={sum}: 1024/1024 against both #eval and capture2 #reduce");
}
#[test]
fn m3_authentic_count_below_1024() {
    authentic(false)
}
#[test]
fn m3_authentic_sum_below_cut_1024() {
    authentic(true)
}
#[test]
fn m3_pair_abi_order_has_an_asymmetric_execution_control() {
    let (g, r) = subject(false);
    let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m3::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    let pairs =
        [(1, 7), (7, 1), (0, 31), (31, 0)].map(|(cut, n)| m3::input_i64(checked, cut, n).unwrap());
    let source = "fn{m3_fn0,{m3_arg0},add{mul{p0_field{m3_arg0,0},32},p0_field{m3_arg0,1}}}\n";
    let mut a = Attempts::default();
    let values = route(source, &pairs, 1023, false, &mut a).unwrap();
    assert_eq!(values, [(1, 7, 39), (7, 1, 225), (0, 31, 31), (31, 0, 992)]);
    assert_eq!((a.link, a.invoke), (1, 4));
    println!(
        "M3_ABI_CONTROL asymmetric 32*cut+n distinguishes swapped coordinates; constructed, not a Lean capture"
    );
}
#[test]
fn m3_taken_arm_overflow_first_status_cleanup_terminal() {
    let (g, r) = subject(false);
    let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m3::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    let pair = m3::input_i64(checked, 3, 4).unwrap();
    let mut a = Attempts::default();
    assert!(route(TAKEN, &[pair], 31, true, &mut a).unwrap().is_empty());
    assert_eq!((a.link, a.invoke), (1, 1));
}
#[test]
fn m3_untaken_arm_overflow_is_lazy() {
    let (g, r) = subject(false);
    let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m3::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    let pairs = [
        m3::input_i64(checked, 31, 3).unwrap(),
        m3::input_i64(checked, 31, 31).unwrap(),
    ];
    let mut a = Attempts::default();
    assert_eq!(
        route(UNTAKEN, &pairs, 31, false, &mut a).unwrap(),
        [(31, 3, 3), (31, 31, 31)]
    );
    assert_eq!((a.link, a.invoke), (1, 2));
    println!("M3_LAZY overflowing untaken branch never evaluated");
}

struct Parts {
    head: LeanExprRef,
    motive: LeanExprRef,
    major: LeanExprRef,
    fapp: LeanExprRef,
    aux: usize,
    matcher_head: LeanExprRef,
    matcher: usize,
    step: LeanExprRef,
    conditional: LeanExprRef,
    projection: LeanExprRef,
}
fn parts(g: &NormalizedExportV1, r: usize) -> Parts {
    let (h, a) = spine(g, body(g, body(g, g.declarations[r].body.unwrap())));
    let (fh, _) = spine(g, a[2]);
    let aux = constant_id(g, fh);
    let (mh, ma) = spine(
        g,
        body(g, body(g, body(g, g.declarations[aux].body.unwrap()))),
    );
    let step = body(g, body(g, ma[3]));
    let (_, sa) = spine(g, step);
    Parts {
        head: h,
        motive: a[0],
        major: a[1],
        fapp: a[2],
        aux,
        matcher_head: mh,
        matcher: constant_id(g, mh),
        step,
        conditional: sa[5],
        projection: sa[4],
    }
}
fn apply(g: &mut NormalizedExportV1, head: LeanExprRef, args: &[LeanExprRef]) -> LeanExprRef {
    args.iter().fold(head, |function, argument| {
        append(
            g,
            LeanExprV1::App {
                function,
                argument: *argument,
            },
        )
    })
}
fn set_root(g: &mut NormalizedExportV1, r: usize, h: LeanExprRef, args: &[LeanExprRef]) {
    let replacement = apply(g, h, args);
    let outer = g.declarations[r].body.unwrap();
    let old = body(g, body(g, outer));
    let new = rewrite(g, outer, old, replacement);
    g.declarations[r].body = Some(new);
}
fn set_step(g: &mut NormalizedExportV1, p: &Parts, new: LeanExprRef) {
    let old = g.declarations[p.aux].body.unwrap();
    let new = rewrite(g, old, p.step, new);
    g.declarations[p.aux].body = Some(new);
}
fn refusal(g: &NormalizedExportV1, r: usize, source: &str, e: Refusal, label: &str) {
    let (valid, vr) = subject(false);
    assert_eq!(vr, r);
    let t = m3::translate(&valid, vr, Some(fresh(MODULE))).unwrap();
    assert_eq!(
        m3::translate(g, r, Some(fresh(source))),
        Err(e),
        "translate {label}"
    );
    assert_eq!(
        m3::check(g, r, Some(fresh(source)), &t),
        Err(e),
        "check {label}"
    );
    let mut a = Attempts::default();
    assert_eq!(
        execute(g, r, source, &t, &[("0".into(), "0".into())], &mut a),
        Err(BridgeError::Admission(e)),
        "adapter {label}"
    );
    assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
    println!("M3_REFUSAL {label}: {e}, attempts={a:?}");
}
// Constructed normalized-AST countermodels. No new authentic Lean capture is claimed.
#[test]
fn m3_refuses_changed_recursive_parameter_before_link() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    let (h, mut add) = spine(&g, p.step);
    let (_, ca) = spine(&g, p.conditional);
    let (_, pa) = spine(&g, ca[1]);
    // A recursive function result re-applied at cut+1 is outside the admitted
    // scalar x.1 scheme. A changing-parameter Lean definition would need a
    // different recursion/motive encoding; this isolates its forbidden use.
    let cut = pa[3];
    let one = ca[3];
    let mut increment = add.clone();
    increment[4] = cut;
    increment[5] = one;
    let increment = apply(&mut g, h, &increment);
    add[4] = append(
        &mut g,
        LeanExprV1::App {
            function: p.projection,
            argument: increment,
        },
    );
    let new = apply(&mut g, h, &add);
    set_step(&mut g, &p, new);
    refusal(
        &g,
        r,
        MODULE,
        Refusal::RecursiveResult,
        "recursive result applied to changed invariant cut+1",
    );
}
#[test]
fn m3_refuses_recursion_on_first_argument_before_link() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    let (h, mut a) = spine(&g, body(&g, body(&g, g.declarations[r].body.unwrap())));
    let (fh, fa) = spine(&g, p.fapp);
    a[1] = fa[0];
    a[2] = apply(&mut g, fh, &[p.major]);
    set_root(&mut g, r, h, &a);
    refusal(
        &g,
        r,
        MODULE,
        Refusal::Major,
        "major is first binder, invariant is last binder",
    );
}
#[test]
fn m3_refuses_multiple_recursion_arguments_before_link() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    let (h, mut a) = spine(&g, body(&g, body(&g, g.declarations[r].body.unwrap())));
    let (fh, fa) = spine(&g, p.fapp);
    let inner_f = apply(&mut g, fh, &[p.major]);
    let inner = apply(&mut g, p.head, &[p.motive, fa[0], inner_f]);
    a[1] = inner;
    set_root(&mut g, r, h, &a);
    refusal(
        &g,
        r,
        MODULE,
        Refusal::Major,
        "two recursion majors via nested brecOn, not the final binder",
    );
}
#[test]
fn m3_refuses_dite_before_link() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    let (h, _) = spine(&g, p.conditional);
    replace_constant(&mut g, h, "dite");
    refusal(
        &g,
        r,
        MODULE,
        Refusal::DependentConditional,
        "dite in successor step",
    );
}
fn comparison_refusal(name: &str) {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    let (_, a) = spine(&g, p.conditional);
    let (h, _) = spine(&g, a[1]);
    replace_constant(&mut g, h, name);
    refusal(&g, r, MODULE, Refusal::Comparison, name);
}
#[test]
fn m3_refuses_le_before_link() {
    comparison_refusal("LE.le")
}
#[test]
fn m3_refuses_eq_before_link() {
    comparison_refusal("Eq")
}
#[test]
fn m3_refuses_non_first_recursive_result_before_link() {
    for kind in 0..3 {
        let (mut g, r) = subject(false);
        let p = parts(&g, r);
        let LeanExprV1::Projection {
            structure, value, ..
        } = g.exprs[p.projection.0 as usize]
        else {
            panic!()
        };
        let replacement = if kind == 0 {
            value
        } else {
            let second = append(
                &mut g,
                LeanExprV1::Projection {
                    structure,
                    field_index: 1,
                    value,
                },
            );
            if kind == 1 {
                second
            } else {
                append(
                    &mut g,
                    LeanExprV1::Projection {
                        structure,
                        field_index: 0,
                        value: second,
                    },
                )
            }
        };
        let old = g.declarations[p.aux].body.unwrap();
        let new = rewrite(&mut g, old, p.projection, replacement);
        g.declarations[p.aux].body = Some(new);
        refusal(
            &g,
            r,
            MODULE,
            Refusal::RecursiveResult,
            ["bare x", "x.2", "x.2.1"][kind],
        );
    }
}
#[test]
fn m3_refuses_nonleading_f_arguments_before_link() {
    for kind in 0..3 {
        let (mut g, r) = subject(false);
        let p = parts(&g, r);
        let (h, mut a) = spine(&g, body(&g, body(&g, g.declarations[r].body.unwrap())));
        let (fh, fa) = spine(&g, p.fapp);
        a[2] = match kind {
            0 => apply(&mut g, fh, &[p.major]),
            1 => fh,
            _ => apply(&mut g, fh, &[fa[0], p.major]),
        };
        set_root(&mut g, r, h, &a);
        refusal(
            &g,
            r,
            MODULE,
            Refusal::InvariantArguments,
            [
                "F receives n instead of cut",
                "bare F",
                "F receives cut and n",
            ][kind],
        );
    }
}
#[test]
fn m3_refuses_non_two_case_matcher_before_link() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    g.declarations[p.matcher].body = Some(g.declarations[r].body.unwrap());
    refusal(
        &g,
        r,
        MODULE,
        Refusal::Matcher,
        "matcher record replaced by root lambda",
    );
}
#[test]
fn m3_refuses_out_of_domain_pair_before_link() {
    for sum in [false, true] {
        let (g, r) = subject(sum);
        let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
        let checked = m3::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
        for (bad, e) in [
            ("32", Refusal::OutOfDomain),
            ("-1", Refusal::InvalidInput),
            ("abc", Refusal::InvalidInput),
            ("99999999999999999999999", Refusal::OutOfDomain),
            ("00", Refusal::InvalidInput),
            ("", Refusal::InvalidInput),
        ] {
            for (cut, n) in [(bad, "0"), ("0", bad)] {
                let mut a = Attempts::default();
                assert_eq!(
                    execute(&g, r, MODULE, &t, &[(cut.into(), n.into())], &mut a),
                    Err(BridgeError::Admission(e))
                );
                assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
                println!("M3_REFUSAL pair=({cut:?},{n:?}) sum={sum}: {e}, attempts={a:?}");
            }
        }
        assert_eq!(m3::input_i64(checked, -1, 0), Err(Refusal::OutOfDomain));
        assert_eq!(m3::input_i64(checked, 0, -1), Err(Refusal::OutOfDomain));
    }
}
#[test]
fn m3_refuses_source_mismatch_before_link() {
    let (g, r) = subject(false);
    refusal(
        &g,
        r,
        &format!("{MODULE}\n-- drift"),
        Refusal::FreshSource,
        "fresh module mismatch",
    );
}
#[test]
fn m3_matcher_admission_uses_record_not_display_name() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    replace_constant(&mut g, p.matcher_head, "Unrelated.SharedMatcher");
    let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
    assert_eq!(t.source, COUNT_TARGET);
    assert!(m3::check(&g, r, Some(fresh(MODULE)), &t).is_ok());
    println!("M3_MATCHER alternate name, identical two-case record admitted");
}
#[test]
fn m3_checker_rejects_target_receipt_core_and_tool_tampering() {
    let (g, r) = subject(false);
    let t = m3::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let swapped = t
        .source
        .replace("p0_field{m3_arg0,1}", "SWAP")
        .replace("p0_field{m3_arg0,0}", "p0_field{m3_arg0,1}")
        .replace("SWAP", "p0_field{m3_arg0,0}");
    let changed_carry = t.source.replacen(
        ",{p0_field{p0_field{f,1},0},add",
        ",{add{p0_field{p0_field{f,1},0},1},add",
        1,
    );
    assert_ne!(changed_carry, t.source);
    for source in [
        swapped,
        changed_carry,
        t.source.replace("<{", "lt{"),
        t.source.replace(",1,0}", ",0,1}"),
        format!("{}\n", t.source),
    ] {
        let mut bad = t.clone();
        bad.source = source;
        assert_eq!(
            m3::check(&g, r, Some(fresh(MODULE)), &bad),
            Err(Refusal::Target)
        );
        let mut a = Attempts::default();
        assert_eq!(
            execute(&g, r, MODULE, &bad, &[("1".into(), "7".into())], &mut a),
            Err(BridgeError::Admission(Refusal::Target))
        );
        assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
    }
    let mut bad = t.clone();
    bad.receipt.argument_order.swap(0, 1);
    assert_eq!(
        m3::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut bad = t.clone();
    bad.receipt.abi_order.swap(1, 2);
    assert_eq!(
        m3::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut bad = t.clone();
    bad.receipt.mappings[0].end += 1;
    assert_eq!(
        m3::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut bad = t.clone();
    bad.receipt.core[0].record_sha256[0] ^= 1;
    assert_eq!(
        m3::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut bad = t.clone();
    bad.receipt.core[0].present_in_subject ^= true;
    assert_eq!(
        m3::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    for exporter in [false, true] {
        let mut ctx = fresh(MODULE);
        if exporter {
            ctx.exporter_binary_sha256 = "drift"
        } else {
            ctx.lean_binary_sha256 = "drift"
        };
        assert_eq!(m3::check(&g, r, Some(ctx), &t), Err(Refusal::Toolchain));
    }
    assert_eq!(
        m3::check(&g, r, None, &t),
        Err(Refusal::UnknownExecutionContext)
    );
    let mut present = 0;
    let mut absent = 0;
    for entry in &t.receipt.core {
        let mut changed = g.clone();
        if entry.present_in_subject {
            present += 1;
            let at = changed
                .declarations
                .iter()
                .position(|d| d.qualified_name == entry.name)
                .unwrap();
            changed.declarations[at].attributes = Provided::Present(
                vec![LeanAttributeV1 {
                    name: LeanQualifiedName::from_dotted("m3.changed"),
                }]
                .into(),
            );
        } else {
            absent += 1;
            let mut declarations = changed.declarations.to_vec();
            let mut forged = declarations[r].clone();
            forged.qualified_name = entry.name.clone();
            forged.declaration_group = Some(LeanDeclarationGroupMemberV1 {
                members: vec![entry.name.clone()].into(),
                ordinal: Some(0),
            });
            declarations.push(forged);
            changed.declarations = declarations.into();
        }
        assert_eq!(
            m3::check(&changed, r, Some(fresh(MODULE)), &t),
            Err(Refusal::CoreRecord),
            "record {:?}",
            entry.name
        );
    }
    println!(
        "M3_TAMPER {} core records: {present} present records changed, {absent} absent records forged; all rejected",
        t.receipt.core.len()
    );
}
