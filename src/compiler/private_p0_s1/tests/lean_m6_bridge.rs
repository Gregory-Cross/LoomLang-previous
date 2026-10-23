//! M6 receiving adapter: checker and all input gates precede link.
use super::*;
use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
use crate::lir::types::{AbiParameterRole, LirType, P0S1Profile, ParameterOwnership};
use lean_transpiler::{
    m6::{self, FreshModule, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};

macro_rules! fixture_str {
    ($p:literal) => {
        include_str!(concat!("../../../../tools/lean_transpiler/tests/fixtures/m6/", $p))
    };
}
macro_rules! fixture_bytes {
    ($p:literal) => {
        include_bytes!(concat!("../../../../tools/lean_transpiler/tests/fixtures/m6/", $p))
    };
}
const CUSTODY: &str = fixture_str!("custody.txt");
struct Subject {
    label: &'static str,
    root: &'static str,
    module: &'static str,
    source: &'static str,
    olean: &'static [u8],
    capture: &'static [u8],
    eval: &'static str,
    reduce: &'static str,
    arity: usize,
    kind: u8,
}
// Literal paths keep Rust's include boundary obvious to the patch inventory.
const LE: Subject = Subject {
    label: "leIf",
    root: "ArithCmp.leIf",
    module: "ArithCmp",
    source: fixture_str!("ArithCmp.lean"),
    olean: fixture_bytes!("ArithCmp.olean"),
    capture: fixture_bytes!("leIf.ndjson"),
    eval: fixture_str!("eval-leIf.stdout"),
    reduce: fixture_str!("reduce-leIf.stdout"),
    arity: 2,
    kind: 0,
};
const EQ: Subject = Subject {
    label: "eqIf",
    root: "ArithCmp.eqIf",
    module: "ArithCmp",
    source: fixture_str!("ArithCmp.lean"),
    olean: fixture_bytes!("ArithCmp.olean"),
    capture: fixture_bytes!("eqIf.ndjson"),
    eval: fixture_str!("eval-eqIf.stdout"),
    reduce: fixture_str!("reduce-eqIf.stdout"),
    arity: 2,
    kind: 1,
};
const NE: Subject = Subject {
    label: "neIf",
    root: "ArithCmp.neIf",
    module: "ArithCmp",
    source: fixture_str!("ArithCmp.lean"),
    olean: fixture_bytes!("ArithCmp.olean"),
    capture: fixture_bytes!("neIf.ndjson"),
    eval: fixture_str!("eval-neIf.stdout"),
    reduce: fixture_str!("reduce-neIf.stdout"),
    arity: 2,
    kind: 2,
};
const SUB: Subject = Subject {
    label: "subFn",
    root: "ArithSub.subFn",
    module: "ArithSub",
    source: fixture_str!("ArithSub.lean"),
    olean: fixture_bytes!("ArithSub.olean"),
    capture: fixture_bytes!("subFn.ndjson"),
    eval: fixture_str!("eval-subFn.stdout"),
    reduce: fixture_str!("reduce-subFn.stdout"),
    arity: 2,
    kind: 3,
};
const PRED: Subject = Subject {
    label: "predFn",
    root: "ArithSub.predFn",
    module: "ArithSub",
    source: fixture_str!("ArithSub.lean"),
    olean: fixture_bytes!("ArithSub.olean"),
    capture: fixture_bytes!("predFn.ndjson"),
    eval: fixture_str!("eval-predFn.stdout"),
    reduce: fixture_str!("reduce-predFn.stdout"),
    arity: 1,
    kind: 4,
};
const PRED_NAT: Subject = Subject {
    label: "predNat",
    root: "ArithSub.predNat",
    module: "ArithSub",
    source: fixture_str!("ArithSub.lean"),
    olean: fixture_bytes!("ArithSub.olean"),
    capture: fixture_bytes!("predNat.ndjson"),
    eval: fixture_str!("eval-predNat.stdout"),
    reduce: fixture_str!("reduce-predNat.stdout"),
    arity: 1,
    kind: 4,
};
const SUB_NAT: Subject = Subject {
    label: "subNat",
    root: "ArithSub.subNat",
    module: "ArithSub",
    source: fixture_str!("ArithSub.lean"),
    olean: fixture_bytes!("ArithSub.olean"),
    capture: fixture_bytes!("subNat.ndjson"),
    eval: fixture_str!("eval-subNat.stdout"),
    reduce: fixture_str!("reduce-subNat.stdout"),
    arity: 2,
    kind: 3,
};
fn ctx(s: &Subject) -> FreshModule<'static> {
    FreshModule {
        module: s.module,
        source: s.source,
        olean: s.olean,
        custody: CUSTODY,
        lean_binary_sha256: lean_transpiler::m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: lean_transpiler::m2::EXPORTER_BINARY_SHA256,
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
fn load(s: &Subject) -> (NormalizedExportV1, usize) {
    let d = decode(s.capture).unwrap();
    assert!(d.unresolved_constants().is_empty());
    let g = normalize_within(&d, NormalizeBudget { max_work: 1_000_000 }).unwrap();
    let r = id(&g, s.root);
    (g, r)
}
#[derive(Default, Debug, PartialEq, Eq)]
struct Attempts {
    checks: usize,
    links: usize,
    interpreters: usize,
    invocations: usize,
}
#[derive(Debug, PartialEq, Eq)]
enum Error {
    Admission(Refusal),
    Route(String),
}
impl From<Refusal> for Error {
    fn from(r: Refusal) -> Self {
        Self::Admission(r)
    }
}
fn receive(
    g: &NormalizedExportV1,
    r: usize,
    context: FreshModule<'_>,
    t: &Translation,
    raw: &[Vec<String>],
    attempts: &mut Attempts,
) -> Result<Vec<(Vec<i64>, i64)>, Error> {
    attempts.checks += 1;
    let checked = m6::check(g, r, Some(context), t)?;
    let inputs = raw
        .iter()
        .map(|x| m6::input(checked, x))
        .collect::<Result<Vec<_>, _>>()?;
    route(&t.source, checked, &inputs, attempts)
}
fn route(
    source: &str,
    checked: m6::Checked,
    inputs: &[m6::Input],
    attempts: &mut Attempts,
) -> Result<Vec<(Vec<i64>, i64)>, Error> {
    let file = SourceFile::new(source);
    attempts.links += 1;
    let module = Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            SourceCompilationIdentityContextV1::new(
                vec!["lean".into(), "m6".into()],
                vec![checked.root_name().into()],
                vec![],
            )
            .unwrap(),
            SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),
            super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .map_err(|e| Error::Route(format!("FIRST REFUSAL at link: {e:#}")))?;
    // Same finite interpreter route as M2-C. No recursive target, calls, stores or allocation in the emitted body.
    attempts.interpreters += 1;
    let (mut interpreter, entry, environment) = executable_entry(
        &module,
        InterpreterLimits {
            max_call_depth: 8,
            max_steps: 2_000_000,
        },
    );
    let signature = &module.functions[entry].abi_signature;
    assert_eq!(signature.params.len(), 2);
    assert_eq!(signature.params[0].role, AbiParameterRole::HiddenEnvironment);
    assert_eq!(signature.params[0].ownership, ParameterOwnership::Borrowed);
    assert!(signature.params[1..].iter().all(|p| p.ty == LirType::I64
        && p.role == AbiParameterRole::User
        && p.ownership == ParameterOwnership::Trivial));
    assert_eq!(signature.returns.len(), 1);
    println!("M6_SOURCE {source:?}");
    let mut rows = Vec::new();
    for row in inputs {
        let input = row.arguments();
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
        let args = vec![environment.clone(), RuntimeValue::I64(row.abi_value())];
        attempts.invocations += 1;
        let values = interpreter
            .execute_with_p0_s1_profile(entry, &args, profile)
            .map_err(|e| Error::Route(format!("FIRST REFUSAL input {input:?}: {e}")))?;
        let [value] = values.as_slice() else {
            return Err(Error::Route("result arity".into()));
        };
        let value = value.as_i64().map_err(|e| Error::Route(e.to_string()))?;
        assert!((0..=checked.output_max()).contains(&value));
        let receipt = interpreter.p0_s1_receipt().unwrap();
        let state = interpreter.p0_s1_entry_state_for_test();
        assert_eq!(
            (receipt.published_roots, receipt.released_roots, receipt.live_roots),
            (0, 0, 0)
        );
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(receipt.metadata_request_bytes, receipt.metadata_released_bytes);
        assert_eq!(state.2, 0);
        println!(
            "M6_ROW {input:?} {value} cleanup_roots {}/{}/{} backing {}/{} metadata {}/{}",
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots,
            receipt.backing_allocations,
            receipt.backing_deallocations,
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        rows.push((input.to_vec(), value));
    }
    println!("M6_STEPS {}", interpreter.p0_s1_entry_state_for_test().0);
    executable_finish(&mut interpreter, &environment);
    println!("M6_TERMINAL root released after final return cleanup; finish clean");
    Ok(rows)
}
/// Independent mathematical statement: count the unmatched successors, rather than use I64 subtraction.
fn expected(s: &Subject, x: &[i64]) -> i64 {
    match s.kind {
        0 => i64::from(x[0] <= x[1]),
        1 => i64::from(x[0] == x[1]),
        2 => i64::from(x[0] != x[1]),
        3 => (x[1]..x[0]).count() as i64,
        4 => (1..x[0]).count() as i64,
        _ => unreachable!(),
    }
}
fn oracle(text: &str, arity: usize) -> Vec<(Vec<i64>, i64)> {
    let s = text.trim();
    assert!(s.starts_with('[') && s.ends_with(']'));
    assert!(
        s.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c))
    );
    let values = s
        .split(|c: char| !c.is_ascii_digit())
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let count = if arity == 2 { 64 } else { 16 };
    assert_eq!(values.len(), count * (arity + 1));
    let rows = values
        .chunks_exact(arity + 1)
        .map(|row| (row[..arity].to_vec(), row[arity]))
        .collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(
            row.0,
            if arity == 2 {
                vec![(i / 8) as i64, (i % 8) as i64]
            } else {
                vec![i as i64]
            }
        );
    }
    rows
}
fn authentic(s: &Subject) {
    let (g, r) = load(s);
    let t = m6::translate(&g, r, Some(ctx(s))).unwrap();
    let checked = m6::check(&g, r, Some(ctx(s)), &t).unwrap();
    assert_eq!((checked.arity(), checked.domain_max()), (s.arity, 15));
    let mut inputs = Vec::new();
    for a in (0..=15).rev() {
        if s.arity == 2 {
            for b in 0..=15 {
                inputs.push(vec![a.to_string(), b.to_string()]);
            }
        } else {
            inputs.push(vec![a.to_string()]);
        }
    }
    // Warm repeats include both domain endpoints and every important subtraction/comparison direction.
    let repeats = if s.arity == 2 {
        vec![
            vec!["0".into(), "15".into()],
            vec!["15".into(), "0".into()],
            vec!["15".into(), "15".into()],
        ]
    } else {
        vec![vec!["0".into()], vec!["15".into()]]
    };
    let unique = inputs.len();
    inputs.extend(repeats);
    let mut attempts = Attempts::default();
    let actual = receive(&g, r, ctx(s), &t, &inputs, &mut attempts).unwrap();
    for (input, got) in &actual {
        assert_eq!(*got, expected(s, input), "{} {input:?}", s.label);
    }
    let rows = actual[..unique]
        .iter()
        .cloned()
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(rows.len(), unique);
    let eval = oracle(s.eval, s.arity);
    let reduce = oracle(s.reduce, s.arity);
    assert_eq!(eval, reduce);
    for (input, value) in eval.iter().chain(reduce.iter()) {
        assert_eq!(rows[input], *value, "{} Lean oracle {input:?}", s.label);
    }
    assert_eq!(
        attempts,
        Attempts {
            checks: 1,
            links: 1,
            interpreters: 1,
            invocations: inputs.len()
        }
    );
    println!("M6_RECEIPT {} {:?}", s.label, t.receipt);
    println!(
        "M6_PASS {} domain_rows {unique} oracle_rows_each {} repeats {}",
        s.label,
        eval.len(),
        inputs.len() - unique
    );
}
#[test]
fn m6_authentic_le_if() {
    authentic(&LE)
}
#[test]
fn m6_authentic_eq_if() {
    authentic(&EQ)
}
#[test]
fn m6_authentic_ne_if() {
    authentic(&NE)
}
#[test]
fn m6_authentic_sub_fn() {
    authentic(&SUB)
}
#[test]
fn m6_authentic_pred_fn() {
    authentic(&PRED)
}
#[test]
fn m6_authentic_pred_nat() {
    authentic(&PRED_NAT)
}
#[test]
fn m6_authentic_sub_nat() {
    authentic(&SUB_NAT)
}

fn refused(
    g: &NormalizedExportV1,
    r: usize,
    context: FreshModule<'_>,
    t: &Translation,
    input: Vec<Vec<String>>,
    want: Refusal,
) {
    let mut attempts = Attempts::default();
    assert_eq!(
        receive(g, r, context, t, &input, &mut attempts),
        Err(Error::Admission(want))
    );
    assert_eq!(
        attempts,
        Attempts {
            checks: 1,
            ..Attempts::default()
        }
    );
    println!("M6_REFUSAL {want:?} before link/interpreter/invocation");
}
#[test]
fn m6_inputs_refuse_before_link() {
    for s in [&SUB, &PRED] {
        let (g, r) = load(s);
        let t = m6::translate(&g, r, Some(ctx(s))).unwrap();
        for bad in ["16", "9223372036854775808"] {
            for position in 0..s.arity {
                let mut input = vec!["0".into(); s.arity];
                input[position] = bad.into();
                refused(
                    &g,
                    r,
                    ctx(s),
                    &t,
                    vec![vec!["0".into(); s.arity], input],
                    Refusal::OutOfDomain,
                );
            }
        }
        for bad in ["-1", "01", "+1", " 1", ""] {
            let mut input = vec!["0".into(); s.arity];
            input[0] = bad.into();
            refused(&g, r, ctx(s), &t, vec![input], Refusal::InvalidInput);
        }
        refused(&g, r, ctx(s), &t, vec![vec![]], Refusal::Arity);
    }
}
#[test]
fn m6_bool_root_refuses_before_link() {
    let g = normalize(&decode(fixture_bytes!("bleFn.ndjson")).unwrap());
    let r = id(&g, "ArithCmp.bleFn");
    let (positive, pr) = load(&LE);
    let t = m6::translate(&positive, pr, Some(ctx(&LE))).unwrap();
    assert_eq!(m6::translate(&g, r, Some(ctx(&LE))), Err(Refusal::Result));
    refused(&g, r, ctx(&LE), &t, vec![vec!["0".into(), "0".into()]], Refusal::Result);
}
#[test]
fn m6_tampered_core_record_refuses_before_link() {
    for s in [&LE, &EQ, &NE, &SUB, &PRED_NAT] {
        let (mut g, r) = load(s);
        let t = m6::translate(&g, r, Some(ctx(s))).unwrap();
        let n = id(&g, "Nat.rec");
        let mut ds = g.declarations.to_vec();
        let LeanKernelFactsV1::Recursor { is_unsafe, .. } = &mut ds[n].kernel else {
            panic!()
        };
        *is_unsafe = true;
        g.declarations = ds.into();
        assert_eq!(m6::translate(&g, r, Some(ctx(s))), Err(Refusal::CoreRecord));
        refused(&g, r, ctx(s), &t, vec![vec!["0".into(); s.arity]], Refusal::CoreRecord);
    }
}
#[test]
fn m6_target_receipt_and_custody_controls() {
    for s in [&LE, &EQ, &NE, &SUB, &PRED_NAT] {
        let (g, r) = load(s);
        let t = m6::translate(&g, r, Some(ctx(s))).unwrap();
        let input = vec![vec!["0".into(); s.arity]];
        let mut wrong = t.clone();
        wrong.source = match s.kind {
            1 => wrong.source.replace(",1,0}", ",0,1}"),
            _ => wrong.source.replace(",0,", ",1,"),
        };
        assert_ne!(wrong.source, t.source);
        refused(&g, r, ctx(s), &wrong, input.clone(), Refusal::Target);
        let mut wrong = t.clone();
        wrong.receipt.domain[1] += 1;
        refused(&g, r, ctx(s), &wrong, input.clone(), Refusal::Receipt);
        let mut wrong = t.clone();
        wrong.receipt.mappings.pop();
        refused(&g, r, ctx(s), &wrong, input.clone(), Refusal::Receipt);
        let altered = CUSTODY.replace(
            &format!("CUSTODY {} Nat module Init.Prelude", s.root),
            &format!("CUSTODY {} Nat module Foreign", s.root),
        );
        assert_ne!(altered, CUSTODY);
        let mut context = ctx(s);
        context.custody = &altered;
        refused(&g, r, context, &t, input, Refusal::Custody);
    }
}
