//! Test-only M2-B receiving adapter. Oracles never enter translation/execution.
use super::*;
use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
use crate::lir::types::P0S1Profile;
use lean_transpiler::{
    m2b::{self, FreshModule, Profile, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};
const FACT: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m2b/fact.ndjson");
const SUM: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m2b/sum_to.ndjson");
const MODULE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2b/MilestoneBC.lean");
const FACT_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2b/eval-fact.stdout");
const FACT_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2b/reduce-fact.stdout");
const SUM_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2b/eval-sumTo.stdout");
const SUM_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2b/reduce-sumTo.stdout");
fn fresh(s: &str) -> FreshModule<'_> {
    FreshModule {
        source: s,
        lean_binary_sha256: lean_transpiler::m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: lean_transpiler::m2::EXPORTER_BINARY_SHA256,
    }
}
fn subject(sum: bool) -> (NormalizedExportV1, usize) {
    let raw = decode(if sum { SUM } else { FACT }).unwrap();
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
            "LeanLoomM2.sumTo"
        } else {
            "LeanLoomM2.fact"
        },
    );
    (g, r)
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
struct Parts {
    head: LeanExprRef,
    motive: LeanExprRef,
    aux: usize,
    matcher: usize,
    step: LeanExprRef,
}
fn parts(g: &NormalizedExportV1, r: usize) -> Parts {
    let (h, a) = spine(g, body(g, g.declarations[r].body.unwrap()));
    let aux = constant_id(g, a[2]);
    let (m, ma) = spine(g, body(g, body(g, g.declarations[aux].body.unwrap())));
    Parts {
        head: h,
        motive: a[0],
        aux,
        matcher: constant_id(g, m),
        step: body(g, body(g, ma[3])),
    }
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
fn route(
    t: &Translation,
    inputs: &[i64],
    overflow_control: bool,
    a: &mut Attempts,
) -> Result<Vec<(i64, i64)>, BridgeError> {
    if overflow_control {
        assert_eq!(inputs, [21]);
        assert_eq!(t.receipt.checked.profile(), Profile::Fact);
    }
    let file = SourceFile::new(&t.source);
    let identity = SourceCompilationIdentityContextV1::new(
        vec!["lean".into(), "m2b".into()],
        vec!["m2_fn0".into()],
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
        .map_err(|e| BridgeError::Route(format!("FIRST AUTHENTIC ROUTE REFUSAL at link: {e:#}")))?;
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    let mut rows = Vec::new();
    println!("M2B_SOURCE {:?} RECEIPT {:?}", t.source, t.receipt);
    for &n in inputs {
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
        a.invoke += 1;
        let result = interpreter.execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(n)],
            profile,
        );
        if overflow_control {
            println!("M2B_OVERFLOW FIRST_STATUS {result:?}");
            assert_eq!(
                result.as_ref().err().map(String::as_str),
                Some("Integer overflow")
            );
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
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        assert_eq!(state.2, 0);
        if overflow_control {
            assert_eq!(state.5, 1);
            println!("M2B_OVERFLOW CLEANUP receipt={receipt:?} state={state:?}");
            continue;
        }
        let values = result
            .map_err(|e| BridgeError::Route(format!("FIRST AUTHENTIC ROUTE REFUSAL n={n}: {e}")))?;
        let [value] = values.as_slice() else {
            return Err(BridgeError::Route("result arity".into()));
        };
        let value = value
            .as_i64()
            .map_err(|e| BridgeError::Route(e.to_string()))?;
        assert!((0..=t.receipt.checked.output_max()).contains(&value));
        println!(
            "M2B_ROW input={n} value={value} setup={} receipt={receipt:?}",
            profile.setup_request_bytes
        );
        rows.push((n, value));
    }
    println!("M2B_STEPS {}", interpreter.p0_s1_entry_state_for_test().0);
    executable_finish(&mut interpreter, &environment);
    println!("M2B_TERMINAL caller root released after receipt checks; finish clean");
    Ok(rows)
}
fn execute(
    g: &NormalizedExportV1,
    r: usize,
    source: &str,
    t: &Translation,
    inputs: &[String],
    a: &mut Attempts,
) -> Result<Vec<(i64, i64)>, BridgeError> {
    a.check += 1;
    let checked = m2b::check(g, r, Some(fresh(source)), t)?;
    let inputs = inputs
        .iter()
        .map(|s| m2b::input(checked, s))
        .collect::<Result<Vec<_>, _>>()?;
    route(t, &inputs, false, a)
}
fn oracle(s: &str, count: usize) -> Vec<(i64, i64)> {
    let s = s.trim();
    assert!(s.starts_with('[') && s.ends_with(']'));
    assert!(
        s.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c))
    );
    let ns = s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(ns.len(), 2 * count);
    let rows = ns.chunks_exact(2).map(|x| (x[0], x[1])).collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.0, i as i64)
    }
    rows
}
fn authentic(sum: bool) {
    let (g, r) = subject(sum);
    let t = m2b::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m2b::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    let count = if sum { 256 } else { 21 };
    assert_eq!(checked.input_max(), (count - 1) as i64);
    let inputs = (0..count)
        .map(|i| {
            if sum {
                ((i * 73 + 19) % 256).to_string()
            } else {
                ((i * 8 + 3) % 21).to_string()
            }
        })
        .collect::<Vec<_>>();
    let mut a = Attempts::default();
    let actual = execute(&g, r, MODULE, &t, &inputs, &mut a).unwrap();
    let eval = oracle(if sum { SUM_EVAL } else { FACT_EVAL }, count);
    let reduce = oracle(if sum { SUM_REDUCE } else { FACT_REDUCE }, count);
    assert_eq!(eval, reduce);
    let mut seen = vec![false; count];
    for (n, v) in actual {
        let i = n as usize;
        assert!(!seen[i]);
        seen[i] = true;
        assert_eq!(v, eval[i].1, "#eval n={n}");
        assert_eq!(v, reduce[i].1, "#reduce n={n}");
    }
    assert!(seen.into_iter().all(|x| x));
    assert_eq!((a.check, a.link, a.invoke), (1, 1, count));
    println!("M2B_ORACLE sum={sum}: {count}/{count} #eval and #reduce");
}
#[test]
fn m2b_authentic_fact_21() {
    authentic(false)
}
#[test]
fn m2b_authentic_sum_to_256() {
    authentic(true)
}
fn refusal(g: &NormalizedExportV1, r: usize, source: &str, e: Refusal, label: &str) {
    let (valid, vr) = subject(false);
    assert_eq!(vr, r);
    let t = m2b::translate(&valid, vr, Some(fresh(MODULE))).unwrap();
    assert_eq!(m2b::translate(g, r, Some(fresh(source))), Err(e), "{label}");
    assert_eq!(m2b::check(g, r, Some(fresh(source)), &t), Err(e), "{label}");
    let mut a = Attempts::default();
    assert_eq!(
        execute(g, r, source, &t, &["0".into()], &mut a),
        Err(BridgeError::Admission(e)),
        "{label}"
    );
    assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
    println!("M2B_REFUSAL {label}: {e:?}, attempts={a:?}");
}
// Constructed countermodels, never passed off as additional authentic captures.
fn replace_constant(g: &mut NormalizedExportV1, at: LeanExprRef, dotted: &str) {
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
#[test]
fn m2b_refuses_other_recursor_or_inductive() {
    for n in ["List.rec", "List.brecOn"] {
        let (mut g, r) = subject(false);
        let p = parts(&g, r);
        replace_constant(&mut g, p.head, n);
        refusal(&g, r, MODULE, Refusal::Recursor, n);
    }
}
#[test]
fn m2b_refuses_universe_or_dependent_motive() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    if let LeanExprV1::Const {
        universe_arguments, ..
    } = &mut g.exprs[p.head.0 as usize]
    {
        *universe_arguments = vec![LeanLevelRef(0)].into();
    }
    refusal(&g, r, MODULE, Refusal::Universe, "brecOn universe zero");
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    let local = g
        .exprs
        .iter()
        .position(|e| matches!(e, LeanExprV1::Local { de_bruijn_index: 0 }))
        .unwrap();
    if let LeanExprV1::Lambda { body, .. } = &mut g.exprs[p.motive.0 as usize] {
        *body = LeanExprRef(local as u32);
    }
    refusal(&g, r, MODULE, Refusal::Motive, "dependent motive");
}
#[test]
fn m2b_refuses_non_two_case_matcher() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    g.declarations[p.matcher].body = Some(g.declarations[r].body.unwrap());
    refusal(
        &g,
        r,
        MODULE,
        Refusal::Matcher,
        "matcher record replaced by a brecOn root instead of zero/succ casesOn",
    );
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
fn accumulator(g: &NormalizedExportV1, step: LeanExprRef) -> LeanExprRef {
    let mut todo = vec![step];
    while let Some(r) = todo.pop() {
        match g.exprs[r.0 as usize] {
            LeanExprV1::Projection {
                field_index: 0,
                value,
                ..
            } if matches!(
                g.exprs[value.0 as usize],
                LeanExprV1::Local { de_bruijn_index: 0 }
            ) =>
            {
                return r;
            }
            LeanExprV1::App { function, argument } => todo.extend([function, argument]),
            _ => (),
        }
    }
    panic!()
}
#[test]
fn m2b_refuses_bare_second_and_deeper_recursive_result() {
    for label in ["bare x", "x.2", "x.2.1"] {
        let (mut g, r) = subject(false);
        let p = parts(&g, r);
        let acc = accumulator(&g, p.step);
        let LeanExprV1::Projection {
            structure, value, ..
        } = g.exprs[acc.0 as usize]
        else {
            panic!()
        };
        let replacement = if label == "bare x" {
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
            if label == "x.2" {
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
        let f = g.declarations[p.aux].body.unwrap();
        let f = rewrite(&mut g, f, acc, replacement);
        g.declarations[p.aux].body = Some(f);
        refusal(&g, r, MODULE, Refusal::RecursiveResult, label);
    }
}
#[test]
fn m2b_refuses_constants_outside_table() {
    for n in [
        "Nat.sub",
        "HSub.hSub",
        "HDiv.hDiv",
        "HMod.hMod",
        "HPow.hPow",
    ] {
        let (mut g, r) = subject(false);
        let p = parts(&g, r);
        let (head, _) = spine(&g, p.step);
        replace_constant(&mut g, head, n);
        refusal(&g, r, MODULE, Refusal::ArithmeticConstant, n);
    }
}
#[test]
fn m2b_refuses_literal_above_i64() {
    let (mut g, r) = subject(false);
    let one = g
        .exprs
        .iter()
        .position(|e| matches!(e,LeanExprV1::Literal(LeanLiteralV1::Natural(s))if s.as_ref()=="1"))
        .unwrap();
    g.exprs[one] = LeanExprV1::Literal(LeanLiteralV1::Natural("9223372036854775808".into()));
    refusal(&g, r, MODULE, Refusal::LiteralOverflow, "literal I64_MAX+1");
}
#[test]
fn m2b_refuses_out_of_domain_before_link() {
    for sum in [false, true] {
        let (g, r) = subject(sum);
        let t = m2b::translate(&g, r, Some(fresh(MODULE))).unwrap();
        let checked = m2b::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
        for n in [
            (checked.input_max() + 1).to_string(),
            "999999999999999999999999999".into(),
        ] {
            let mut a = Attempts::default();
            assert_eq!(
                execute(&g, r, MODULE, &t, &[n.clone()], &mut a),
                Err(BridgeError::Admission(Refusal::OutOfDomain))
            );
            assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
            println!("M2B_REFUSAL out-of-domain sum={sum} input={n}");
        }
        assert_eq!(m2b::input_i64(checked, -1), Err(Refusal::OutOfDomain));
    }
}
#[test]
fn m2b_refuses_well_founded_and_mutual_recursion() {
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    replace_constant(&mut g, p.head, "WellFounded.fix");
    refusal(
        &g,
        r,
        MODULE,
        Refusal::WellFoundedRecursion,
        "WellFounded.fix",
    );
    let (mut g, r) = subject(false);
    let p = parts(&g, r);
    g.declarations[r].declaration_group = Some(LeanDeclarationGroupMemberV1 {
        members: vec![
            g.declarations[r].qualified_name.clone(),
            g.declarations[p.aux].qualified_name.clone(),
        ]
        .into(),
        ordinal: Some(0),
    });
    refusal(&g, r, MODULE, Refusal::MutualRecursion, "mutual group");
}
#[test]
fn m2b_refuses_non_nat_argument() {
    let (mut g, r) = subject(false);
    let unit=g.exprs.iter().position(|e|matches!(e,LeanExprV1::Const{declaration,universe_arguments}if g.names.qualified(*declaration)==LeanQualifiedName::from_dotted("Unit")&&universe_arguments.is_empty())).unwrap();
    let mut ty = g.exprs[g.declarations[r].declared_type.0 as usize].clone();
    if let LeanExprV1::Pi { binder, .. } = &mut ty {
        binder.binder_type = LeanExprRef(unit as u32);
    }
    let ty = append(&mut g, ty);
    g.declarations[r].declared_type = ty;
    refusal(
        &g,
        r,
        MODULE,
        Refusal::NonNatArgument,
        "Unit -> Nat argument",
    );
}
#[test]
fn m2b_refuses_source_mismatch() {
    let (g, r) = subject(false);
    refusal(
        &g,
        r,
        &MODULE.replace("def LeanLoomM2.fact", "unsafe def LeanLoomM2.fact"),
        Refusal::FreshSource,
        "source mismatch",
    );
}
#[test]
fn m2b_overflow_second_guard_fact_21() {
    let (g, r) = subject(false);
    let t = m2b::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m2b::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    assert_eq!(m2b::input_i64(checked, 21), Err(Refusal::OutOfDomain));
    let mut a = Attempts::default();
    let rows = route(&t, &[21], true, &mut a).unwrap();
    assert!(rows.is_empty());
    assert_eq!((a.link, a.invoke), (1, 1));
}
#[test]
fn m2b_checker_rejects_target_receipt_core_and_tool_tampering() {
    let (mut g, r) = subject(false);
    let t = m2b::translate(&g, r, Some(fresh(MODULE))).unwrap();
    for (from, to) in [("mul{", "add{"), ("eq{", "lt{"), ("sub{", "add{")] {
        let mut bad = t.clone();
        bad.source = bad.source.replacen(from, to, 1);
        assert_eq!(
            m2b::check(&g, r, Some(fresh(MODULE)), &bad),
            Err(Refusal::Target)
        );
    }
    for i in 0..t.receipt.mappings.len() {
        let mut bad = t.clone();
        bad.receipt.mappings[i].start += 1;
        assert_eq!(
            m2b::check(&g, r, Some(fresh(MODULE)), &bad),
            Err(Refusal::Receipt)
        );
    }
    let mul = id(&g, "Nat.mul");
    g.declarations[mul].body = Some(LeanExprRef(1));
    assert_eq!(
        m2b::translate(&g, r, Some(fresh(MODULE))),
        Err(Refusal::CoreRecord)
    );
    let (g, r) = subject(false);
    let mut evidence = fresh(MODULE);
    evidence.exporter_binary_sha256 = "00";
    assert_eq!(
        m2b::translate(&g, r, Some(evidence)),
        Err(Refusal::Toolchain)
    );
}
