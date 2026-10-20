//! Test-only receiving adapter. Oracle values never enter translation or execution.
use super::*;
use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
use crate::lir::types::P0S1Profile;
use lean_transpiler::{
    m2::{self, FreshModule, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};

const TRIPLE: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m2/triple.ndjson");
const SUM: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m2/sum_below.ndjson");
const MODULE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2/Milestone.lean");
const TRIPLE_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2/eval-triple.stdout");
const TRIPLE_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2/reduce-triple.stdout");
const SUM_EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2/eval-sumBelow.stdout");
const SUM_REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2/reduce-sumBelow.stdout");

fn fresh(source: &str) -> FreshModule<'_> {
    FreshModule {
        source,
        lean_binary_sha256: m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: m2::EXPORTER_BINARY_SHA256,
    }
}
fn subject(sum: bool) -> (NormalizedExportV1, usize) {
    let raw = decode(if sum { SUM } else { TRIPLE }).unwrap();
    assert!(raw.unresolved_constants().is_empty());
    let g = normalize_within(&raw, NormalizeBudget { max_work: 100_000 }).unwrap();
    let n = LeanQualifiedName::from_dotted(if sum {
        "LeanLoomM2.sumBelow"
    } else {
        "LeanLoomM2.triple"
    });
    let roots = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| d.qualified_name == n)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(roots.len(), 1);
    (g, roots[0])
}
#[derive(Debug, Default)]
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
fn execute(
    g: &NormalizedExportV1,
    r: usize,
    source: &str,
    t: &Translation,
    inputs: &[String],
    a: &mut Attempts,
) -> Result<Vec<(i64, i64)>, BridgeError> {
    a.check += 1;
    let checked = m2::check(g, r, Some(fresh(source)), t)?;
    let inputs = inputs
        .iter()
        .map(|s| m2::input(s))
        .collect::<Result<Vec<_>, _>>()?;
    let file = SourceFile::new(&t.source);
    let identity = SourceCompilationIdentityContextV1::new(
        vec!["lean".into(), "m2".into()],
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
        .map_err(|e| BridgeError::Route(format!("FIRST REFUSAL at link: {e:#}")))?;
    // One interpreter per sweep (N2), default limits. Real initializer, retained
    // root and caller environment; the ordinary helper checks initialization.
    let (mut interpreter, entry, environment) =
        executable_entry(&module, InterpreterLimits::default());
    println!(
        "M2_SOURCE {:?} RECEIPT {:?} CHECKED {:?}",
        t.source, t.receipt, checked
    );
    let mut rows = Vec::new();
    for n in inputs {
        // N1: funding depends on the current interpreter state, every invocation.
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
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                profile,
            )
            .map_err(|e| BridgeError::Route(format!("FIRST REFUSAL at input {n}: {e}")))?;
        let [value] = values.as_slice() else {
            return Err(BridgeError::Route("result arity".into()));
        };
        let value = value
            .as_i64()
            .map_err(|e| BridgeError::Route(e.to_string()))?;
        assert!((0..=checked.output_max).contains(&value));
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (0, 0, 0)
        );
        assert_eq!(
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        println!(
            "M2_ROW input={n} value={value} setup={} receipt={receipt:?}",
            profile.setup_request_bytes
        );
        rows.push((n, value));
    }
    println!("M2_STEPS {}", interpreter.p0_s1_entry_state_for_test().0);
    // Required order: per-invocation receipts above, release caller root, finish.
    executable_finish(&mut interpreter, &environment);
    println!("M2_TERMINAL caller released; finish checked no live objects/roots");
    Ok(rows)
}
fn oracle(text: &str, label: &str) -> Vec<(i64, i64)> {
    let zeros = text.matches("Nat.zero").count();
    println!("M2_ORACLE_PARSE {label}: Nat.zero is read as 0; occurrences={zeros}");
    let normalized = text.replace("Nat.zero", "0");
    let s = normalized.trim();
    assert!(s.starts_with('[') && s.ends_with(']'));
    assert!(
        s.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c))
    );
    let numbers = s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(numbers.len(), 512);
    let rows = numbers
        .chunks_exact(2)
        .map(|x| (x[0], x[1]))
        .collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.0, i as i64);
    }
    rows
}
fn authentic(sum: bool) {
    let (g, r) = subject(sum);
    let t = m2::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m2::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    assert_eq!(checked.output_max, if sum { 32385 } else { 765 });
    assert_eq!(t.receipt.core.is_some(), sum);
    // Freeze translation before consulting either oracle. Permutation avoids a
    // runtime fixture lookup accidentally standing in for interpretation.
    let inputs = (0..256)
        .map(|i| ((i * 73 + 19) % 256).to_string())
        .collect::<Vec<_>>();
    let mut a = Attempts::default();
    let actual = execute(&g, r, MODULE, &t, &inputs, &mut a).unwrap();
    let eval = oracle(if sum { SUM_EVAL } else { TRIPLE_EVAL }, "#eval");
    let reduce = oracle(if sum { SUM_REDUCE } else { TRIPLE_REDUCE }, "#reduce");
    assert_eq!(eval, reduce);
    let mut seen = [false; 256];
    for (n, v) in actual {
        let i = n as usize;
        assert!(!seen[i]);
        seen[i] = true;
        assert_eq!(v, eval[i].1, "#eval n={n}");
        assert_eq!(v, reduce[i].1, "#reduce n={n}");
    }
    assert!(seen.into_iter().all(|x| x));
    assert_eq!((a.check, a.link, a.invoke), (1, 1, 256));
    println!("M2_ORACLE sum={sum}: 256/256 #eval and 256/256 #reduce");
}
#[test]
fn m2_bridge_authentic_triple_256() {
    authentic(false)
}
#[test]
fn m2_bridge_authentic_sum_below_256() {
    authentic(true)
}

fn refusal(g: &NormalizedExportV1, r: usize, source: &str, expected: Refusal) {
    let (valid, vr) = subject(false);
    assert_eq!(vr, r);
    let t = m2::translate(&valid, vr, Some(fresh(MODULE))).unwrap();
    assert_eq!(m2::translate(g, r, Some(fresh(source))), Err(expected));
    assert_eq!(m2::check(g, r, Some(fresh(source)), &t), Err(expected));
    let mut a = Attempts::default();
    assert_eq!(
        execute(g, r, source, &t, &["0".into()], &mut a),
        Err(BridgeError::Admission(expected))
    );
    assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
    println!("M2_REFUSAL {expected:?} attempts={a:?}");
}
fn rec_use(g: &NormalizedExportV1, r: usize) -> LeanExprRef {
    let LeanExprV1::Lambda { body, .. } = g.exprs[g.declarations[r].body.unwrap().0 as usize]
    else {
        panic!()
    };
    let mut at = body;
    while let LeanExprV1::App { function, .. } = g.exprs[at.0 as usize] {
        at = function;
    }
    at
}
#[test]
fn m2_bridge_refuses_list_recursor_before_link() {
    let (mut g, r) = subject(false);
    let head = rec_use(&g, r);
    // Construct a differently identified recursor, List.rec, keeping an otherwise
    // valid application. Name-only substitution must never acquire Nat semantics.
    let LeanExprV1::Const { declaration, .. } = g.exprs[head.0 as usize] else {
        panic!()
    };
    let old = g.names.qualified(declaration);
    let id = g
        .declarations
        .iter()
        .position(|d| d.qualified_name == old)
        .unwrap();
    // Give this constructed refusal record its own List namespace.
    let mut names = g.names.entries.to_vec();
    let list = LeanNameRef(names.len() as u32);
    names.push(LeanNameEntryV1::Child {
        parent: LeanNameRef(0),
        segment: LeanNameSegmentV1::String("List".into()),
    });
    let rec = LeanNameRef(names.len() as u32);
    names.push(LeanNameEntryV1::Child {
        parent: list,
        segment: LeanNameSegmentV1::String("rec".into()),
    });
    g.names.entries = names.into();
    g.declarations[id].qualified_name = LeanQualifiedName::from_dotted("List.rec");
    for e in g.exprs.iter_mut() {
        if let LeanExprV1::Const { declaration: n, .. } = e {
            if *n == declaration {
                *n = rec;
            }
        }
    }
    refusal(&g, r, MODULE, Refusal::Recursor);
}
#[test]
fn m2_bridge_refuses_dependent_motive_before_link() {
    let (mut g, r) = subject(false);
    // Capture's ie37 is the motive lambda. Find by the actual spine, not display name.
    let LeanExprV1::Lambda { body, .. } = g.exprs[g.declarations[r].body.unwrap().0 as usize]
    else {
        panic!()
    };
    let mut args = Vec::new();
    let mut at = body;
    while let LeanExprV1::App { function, argument } = g.exprs[at.0 as usize] {
        args.push(argument);
        at = function;
    }
    let motive = args[3];
    let zero_local = g
        .exprs
        .iter()
        .position(|e| matches!(e, LeanExprV1::Local { de_bruijn_index: 0 }))
        .unwrap();
    if let LeanExprV1::Lambda { body, .. } = &mut g.exprs[motive.0 as usize] {
        *body = LeanExprRef(zero_local as u32);
    }
    refusal(&g, r, MODULE, Refusal::Motive);
}
#[test]
fn m2_bridge_refuses_unadmitted_step_constant_before_link() {
    let (mut g, r) = subject(false);
    let zero=g.exprs.iter().position(|e|matches!(e,LeanExprV1::Const{declaration,universe_arguments} if g.names.qualified(*declaration)==LeanQualifiedName::from_dotted("Nat.zero")&&universe_arguments.is_empty())).unwrap();
    // Only the root step is changed, not the pinned successor/core records.
    let lambda = g.declarations[r].body.unwrap();
    let LeanExprV1::Lambda { body, .. } = g.exprs[lambda.0 as usize] else {
        panic!()
    };
    let LeanExprV1::App { function, .. } = g.exprs[body.0 as usize] else {
        panic!()
    };
    let LeanExprV1::App { argument: step, .. } = g.exprs[function.0 as usize] else {
        panic!()
    };
    let LeanExprV1::Lambda { body: acc, .. } = g.exprs[step.0 as usize] else {
        panic!()
    };
    let LeanExprV1::Lambda { body: e, .. } = g.exprs[acc.0 as usize] else {
        panic!()
    };
    if let LeanExprV1::App { function, .. } = &mut g.exprs[e.0 as usize] {
        *function = LeanExprRef(zero as u32);
    }
    refusal(&g, r, MODULE, Refusal::StepConstant);
}
#[test]
fn m2_bridge_refuses_universe_other_than_one_before_link() {
    let (mut g, r) = subject(false);
    let h = rec_use(&g, r);
    if let LeanExprV1::Const {
        universe_arguments, ..
    } = &mut g.exprs[h.0 as usize]
    {
        *universe_arguments = vec![LeanLevelRef(0)].into();
    }
    refusal(&g, r, MODULE, Refusal::Universe);
}
#[test]
fn m2_bridge_refuses_source_mismatch_before_link() {
    let (g, r) = subject(false);
    refusal(
        &g,
        r,
        &MODULE.replace("def LeanLoomM2.triple", "unsafe def LeanLoomM2.triple"),
        Refusal::FreshSource,
    );
}
#[test]
fn m2_bridge_refuses_out_of_domain_before_link() {
    let (g, r) = subject(false);
    let t = m2::translate(&g, r, Some(fresh(MODULE))).unwrap();
    for n in ["256", "9999999999999999999999999"] {
        let mut a = Attempts::default();
        assert_eq!(
            execute(&g, r, MODULE, &t, &[n.into()], &mut a),
            Err(BridgeError::Admission(Refusal::OutOfDomain))
        );
        assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
    }
    assert_eq!(m2::input_i64(-1), Err(Refusal::OutOfDomain));
    assert_eq!(m2::input("-1"), Err(Refusal::InvalidInput));
}
#[test]
fn m2_bridge_checker_rejects_target_receipt_and_core_tampering() {
    let (g, r) = subject(false);
    let t = m2::translate(&g, r, Some(fresh(MODULE))).unwrap();
    for (from, to) in [
        ("sub{", "add{"),
        ("m2_arg0,0", "m2_arg0,1"),
        ("eq{", "lt{"),
        ("add{add{add{", "sub{add{add{"),
    ] {
        let mut bad = t.clone();
        bad.source = bad.source.replacen(from, to, 1);
        assert_eq!(
            m2::check(&g, r, Some(fresh(MODULE)), &bad),
            Err(Refusal::SourceOutputMismatch)
        );
    }
    for i in 0..t.receipt.mappings.len() {
        let mut bad = t.clone();
        bad.receipt.mappings[i].start += 1;
        assert_eq!(
            m2::check(&g, r, Some(fresh(MODULE)), &bad),
            Err(Refusal::Receipt)
        );
    }
    let (mut sum, sr) = subject(true);
    let st = m2::translate(&sum, sr, Some(fresh(MODULE))).unwrap();
    let add = sum
        .declarations
        .iter()
        .position(|d| d.qualified_name == LeanQualifiedName::from_dotted("Nat.add"))
        .unwrap();
    sum.declarations[add].body = Some(LeanExprRef(1));
    assert_eq!(
        m2::check(&sum, sr, Some(fresh(MODULE)), &st),
        Err(Refusal::CoreConstant)
    );
    let mut wrong_tool = fresh(MODULE);
    wrong_tool.lean_binary_sha256 = "00";
    assert_eq!(
        m2::translate(&g, r, Some(wrong_tool)),
        Err(Refusal::Toolchain)
    );
}
