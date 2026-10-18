//! Test-only receiving adapter. Expected oracle values never enter this adapter.
use super::*;
use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
use crate::lir::types::P0S1Profile;
use lean_transpiler::m1::{Refusal, check, input, input_i64, translate};
use lean_transpiler::{
    m1::{self, FreshModule, Translation},
    ndjson::decode,
    normalized::*,
};

#[path = "../../../../tools/lean_transpiler/src/m1/tests.rs"]
mod grammar_rules;

const CAPTURE: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m1_bump.ndjson");
const MODULE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m1_module.lean");
const EVAL: &str = include_str!("../../../../tools/lean_transpiler/tests/fixtures/m1_eval.txt");
const REDUCE: &str = include_str!("../../../../tools/lean_transpiler/tests/fixtures/m1_reduce.txt");

fn subject() -> (NormalizedExportV1, usize) {
    let raw = decode(CAPTURE).unwrap();
    assert!(raw.unresolved_constants().is_empty());
    let graph = normalize_within(&raw, NormalizeBudget { max_work: 10_000 }).unwrap();
    let roots = graph
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| d.declaration_kind == LeanDeclarationKind::Definition)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(roots.len(), 1);
    (graph, roots[0])
}
#[derive(Debug, Default)]
struct Attempts {
    derivation: usize,
    link: usize,
    invoke: usize,
}
fn execute(
    graph: &NormalizedExportV1,
    root: usize,
    fresh: &str,
    t: &Translation,
    inputs: &[String],
    attempts: &mut Attempts,
    label: &str,
) -> Result<Vec<(i64, i64)>, String> {
    attempts.derivation += 1;
    m1::check(graph, root, Some(FreshModule { source: fresh }), t).map_err(|e| e.to_string())?;
    let inputs = inputs
        .iter()
        .map(|s| m1::input(s))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    let file = SourceFile::new(&t.source);
    // This is the ordinary exact source identity for this generated root, not a
    // retained-family edit, fabricated token or finalized-LIR constructor.
    let identity = SourceCompilationIdentityContextV1::new(
        vec!["lean".into(), "m1".into()],
        vec!["m1_fn0".into()],
        vec![],
    )
    .map_err(|e| format!("identity {e:?}"))?;
    attempts.link += 1;
    let module = Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            identity,
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .map_err(|e| e.to_string())?,
            super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .map_err(|e| format!("link {e:#}"))?;
    let mut interpreter = Interpreter::validate_with_limits(&module, InterpreterLimits::default())
        .map_err(|e| format!("validation {e}"))?;
    let family = module
        .private_p0_s1
        .as_ref()
        .ok_or("missing retained family: STOP")?;
    if family.roots().len() != 1 {
        return Err("unexpected root population: STOP".into());
    }
    let initializer = family.roots()[0];
    let init_quote = interpreter
        .p0_s1_setup_request(initializer, 1)
        .map_err(|e| format!("initialization quote not established: {e:?}"))?;
    let init_profile = executable_fund_setup(
        &interpreter,
        initializer,
        P0S1Profile::single(0).map_err(|e| format!("init profile {e:?}"))?,
    );
    let initialized = interpreter
        .initialize_p0_s1_root(initializer, init_profile)
        .map_err(|e| format!("initialization {e}"))?;
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        return Err("incomplete real initializer result".into());
    };
    let (entry, environment) = (*entry, environment.clone());
    interpreter.p0_s2_prior_initializer_receipt_for_test();
    let init_receipt = interpreter
        .p0_s1_receipt()
        .ok_or("missing actual initialization receipt")?;
    assert_eq!(init_receipt.live_roots, 0);
    assert_eq!(
        init_receipt.metadata_request_bytes,
        init_receipt.metadata_released_bytes
    );
    println!(
        "M1_INITIALIZE label={label} named_setup={init_quote} profile={init_profile:?} receipt={init_receipt:?}"
    );
    let quote = interpreter
        .p0_s1_setup_request(entry, 1)
        .map_err(|e| format!("invocation quote not established: {e:?}"))?;
    let store_quote = P0S1Profile::setup_request(1).map_err(|e| format!("store quote {e:?}"))?;
    let base = P0S1Profile {
        root_records: 1,
        setup_request_bytes: store_quote,
        payload_request_bytes: 0,
        initialization_words: 0,
        terminal_records: 1,
    };
    let profile = executable_fund_setup(&interpreter, entry, base);
    println!(
        "M1_SOURCE label={label} source={:?} receipt={:?}",
        t.source, t.receipt
    );
    println!(
        "M1_QUOTE label={label} named_setup={quote} store_setup={store_quote} profile={profile:?}; named requested storage only, excludes Interpreter baseline/peak/compiler/OS"
    );
    let mut rows = Vec::new();
    for n in inputs {
        attempts.invoke += 1;
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                profile,
            )
            .map_err(|e| format!("invocation {n}: {e}"))?;
        let [value] = values.as_slice() else {
            return Err("result arity".into());
        };
        let value = value.as_i64().map_err(|e| e.to_string())?;
        let receipt = interpreter
            .p0_s1_receipt()
            .ok_or("missing actual invocation receipt")?;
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
        println!("M1_OUTPUT label={label} input={n} value={value} receipt={receipt:?}");
        rows.push((n, value));
    }
    interpreter
        .release_root(&environment)
        .map_err(|e| format!("release root {e}"))?;
    let finish = interpreter.finish().map_err(|e| format!("finish {e:?}"))?;
    println!("M1_FINISH label={label} {finish:?}");
    Ok(rows)
}
fn oracle(text: &str) -> Vec<(i64, i64)> {
    // First complete bracketed list: #eval in the original raw file; #reduce
    // with pp.deepTerms true in its separate complete raw file.
    let text = text.trim_start();
    assert!(text.starts_with('['));
    let end = text.find(']').expect("complete Lean list");
    let list = &text[..=end];
    assert!(
        list.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c))
    );
    let numbers = list
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(numbers.len(), 512);
    let rows = numbers
        .chunks_exact(2)
        .map(|p| (p[0], p[1]))
        .collect::<Vec<_>>();
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.0, i as i64);
    }
    rows
}

#[test]
fn m1_bridge_authentic_256_matches_both_lean_oracles() {
    let (g, r) = subject();
    let t = m1::translate(&g, r, Some(FreshModule { source: MODULE })).unwrap();
    // Translation is frozen before input order and expected values are read.
    let inputs = (0..256)
        .map(|i| ((i * 73 + 19) % 256).to_string())
        .collect::<Vec<_>>();
    let mut attempts = Attempts::default();
    let actual = execute(&g, r, MODULE, &t, &inputs, &mut attempts, "authentic").unwrap();
    let eval = oracle(EVAL);
    let reduce = oracle(REDUCE);
    assert_eq!(eval, reduce);
    assert_eq!(actual.len(), 256);
    let mut seen = [false; 256];
    for (n, value) in actual {
        let index = usize::try_from(n).unwrap();
        assert!(!seen[index]);
        seen[index] = true;
        assert_eq!(value, eval[index].1, "Lean #eval input {n}");
        assert_eq!(value, reduce[index].1, "Lean #reduce input {n}");
    }
    assert!(seen.into_iter().all(|v| v));
    assert_eq!((attempts.link, attempts.invoke), (1, 256));
    println!(
        "M1_ORACLE 256/256 #eval and256/256 full #reduce; one translated artifact,256 runtime inputs"
    );
}

#[test]
fn m1_bridge_double_successor_identity_and_renamed_root_execute() {
    let (g, r) = subject();
    let original = m1::translate(&g, r, Some(FreshModule { source: MODULE })).unwrap();
    let lambda = g.declarations[r].body.unwrap();
    let first = match &g.exprs[lambda.0 as usize] {
        LeanExprV1::Lambda { body, .. } => *body,
        _ => panic!(),
    };
    let (succ, local) = match &g.exprs[first.0 as usize] {
        LeanExprV1::App { function, argument } => (*function, *argument),
        _ => panic!(),
    };
    let mut two = g.clone();
    let at = LeanExprRef(two.exprs.len().try_into().unwrap());
    let mut exprs = two.exprs.to_vec();
    exprs.push(LeanExprV1::App {
        function: succ,
        argument: first,
    });
    two.exprs = exprs.into();
    if let LeanExprV1::Lambda { body, .. } = &mut two.exprs[lambda.0 as usize] {
        *body = at;
    }
    let two_source = "def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ (Nat.succ n)";
    let t = m1::translate(&two, r, Some(FreshModule { source: two_source })).unwrap();
    assert_ne!(t.source, original.source);
    let inputs = ["255".into(), "0".into(), "17".into()];
    let mut a = Attempts::default();
    let actual = execute(&two, r, two_source, &t, &inputs, &mut a, "double").unwrap();
    assert_eq!(actual, [(255, 257), (0, 2), (17, 19)]);
    let mut identity = g.clone();
    if let LeanExprV1::Lambda { body, .. } = &mut identity.exprs[lambda.0 as usize] {
        *body = local;
    }
    let identity_source = "def LeanLoomM1.bump (n : Nat) : Nat := n";
    let t = m1::translate(
        &identity,
        r,
        Some(FreshModule {
            source: identity_source,
        }),
    )
    .unwrap();
    let actual = execute(
        &identity,
        r,
        identity_source,
        &t,
        &inputs,
        &mut a,
        "identity",
    )
    .unwrap();
    assert_eq!(actual, [(255, 255), (0, 0), (17, 17)]);
    let wire = std::str::from_utf8(CAPTURE)
        .unwrap()
        .replace("\"str\":\"bump\"", "\"str\":\"renamed\"");
    let renamed = normalize_within(
        &decode(wire.as_bytes()).unwrap(),
        NormalizeBudget { max_work: 10_000 },
    )
    .unwrap();
    let renamed_source = "def LeanLoomM1.renamed (n : Nat) : Nat := Nat.succ n";
    let t = m1::translate(
        &renamed,
        r,
        Some(FreshModule {
            source: renamed_source,
        }),
    )
    .unwrap();
    assert_eq!(t.source, original.source);
    let actual = execute(&renamed, r, renamed_source, &t, &inputs, &mut a, "renamed").unwrap();
    assert_eq!(actual, [(255, 256), (0, 1), (17, 18)]);
}

#[test]
fn m1_bridge_invalid_input_and_mismatch_refuse_before_link() {
    let (g, r) = subject();
    let t = m1::translate(&g, r, Some(FreshModule { source: MODULE })).unwrap();
    // Same adapter first demonstrates a reached real link and invocation.
    let mut valid = Attempts::default();
    execute(
        &g,
        r,
        MODULE,
        &t,
        &["0".into()],
        &mut valid,
        "pre-effect-control",
    )
    .unwrap();
    assert_eq!((valid.link, valid.invoke), (1, 1));
    for input in ["-1", "256", "99999999999999999999999999", "00", "invalid"] {
        let mut a = Attempts::default();
        let result = execute(&g, r, MODULE, &t, &[input.into()], &mut a, "refused");
        assert!(result.is_err());
        assert_eq!((a.derivation, a.link, a.invoke), (1, 0, 0));
        println!("M1_REFUSAL input={input:?} error={result:?} attempts={a:?}");
    }
    let mut mismatch = t.clone();
    mismatch.source = mismatch.source.replace("add{", "sub{");
    let mut a = Attempts::default();
    assert!(execute(&g, r, MODULE, &mismatch, &["0".into()], &mut a, "mismatch").is_err());
    assert_eq!((a.derivation, a.link, a.invoke), (1, 0, 0));
}

// Each case checks both bridge APIs and the adapter effect boundary. These are
// constructed refusal inputs, not additional authentic Lean captures.
fn assert_c281_n01_refusal_before_link(
    graph: &NormalizedExportV1,
    root: usize,
    fresh: &str,
    expected: Refusal,
    label: &str,
) {
    let (valid_graph, valid_root) = subject();
    assert_eq!(root, valid_root);
    let valid = m1::translate(
        &valid_graph,
        valid_root,
        Some(FreshModule { source: MODULE }),
    )
    .unwrap();
    let mut reached = Attempts::default();
    assert_eq!(
        execute(
            &valid_graph,
            valid_root,
            MODULE,
            &valid,
            &["0".into()],
            &mut reached,
            label,
        ),
        Ok(vec![(0, 1)])
    );
    assert_eq!(
        (reached.derivation, reached.link, reached.invoke),
        (1, 1, 1)
    );
    assert_eq!(
        m1::translate(graph, root, Some(FreshModule { source: fresh })),
        Err(expected)
    );
    assert_eq!(
        m1::check(graph, root, Some(FreshModule { source: fresh }), &valid),
        Err(expected)
    );
    let mut refused = Attempts::default();
    let result = execute(
        graph,
        root,
        fresh,
        &valid,
        &["0".into()],
        &mut refused,
        label,
    );
    assert_eq!(result, Err(expected.to_string()));
    assert_eq!(
        (refused.derivation, refused.link, refused.invoke),
        (1, 0, 0)
    );
    println!(
        "M1_C281_N01 case={label} expected={expected:?} actual={result:?} reached={reached:?} refused={refused:?}"
    );
}

#[test]
fn m1_c281_n01_kernel_unsafe_refuses_declaration_before_link() {
    let (mut graph, root) = subject();
    // Keep execution metadata UNKNOWN: this isolates the kernel-safety guard.
    assert!(matches!(
        graph.declarations[root].execution_status,
        Provided::Absent(_)
    ));
    let LeanKernelFactsV1::Definition { safety, .. } = &mut graph.declarations[root].kernel else {
        panic!("expected definition kernel record");
    };
    assert_eq!(*safety, lean_transpiler::ndjson::DefSafety::Safe);
    *safety = lean_transpiler::ndjson::DefSafety::Unsafe;
    assert_c281_n01_refusal_before_link(
        &graph,
        root,
        MODULE,
        Refusal::Declaration,
        "kernel-unsafe",
    );
}

#[test]
fn m1_c281_n01_partial_refuses_declaration_before_link() {
    let (mut graph, root) = subject();
    // Exercise the distinct Partial kernel fact without relying on status metadata.
    assert!(matches!(
        graph.declarations[root].execution_status,
        Provided::Absent(_)
    ));
    let LeanKernelFactsV1::Definition { safety, .. } = &mut graph.declarations[root].kernel else {
        panic!("expected definition kernel record");
    };
    assert_eq!(*safety, lean_transpiler::ndjson::DefSafety::Safe);
    *safety = lean_transpiler::ndjson::DefSafety::Partial;
    assert_c281_n01_refusal_before_link(&graph, root, MODULE, Refusal::Declaration, "partial");
}

#[test]
fn m1_c281_n01_opaque_refuses_declaration_before_link() {
    let (mut graph, root) = subject();
    graph.declarations[root].declaration_kind = LeanDeclarationKind::Opaque;
    graph.declarations[root].kernel = LeanKernelFactsV1::Opaque { is_unsafe: false };
    assert_c281_n01_refusal_before_link(&graph, root, MODULE, Refusal::Declaration, "opaque");
}

#[test]
fn m1_c281_n01_extern_refuses_fresh_source_before_link() {
    let (graph, root) = subject();
    assert!(matches!(
        graph.declarations[root].attributes,
        Provided::Absent(_)
    ));
    let fresh = r#"@[extern "lean_m1_external"] def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ n"#;
    assert_c281_n01_refusal_before_link(&graph, root, fresh, Refusal::FreshSource, "extern");
}

#[test]
fn m1_c281_n01_implemented_by_refuses_fresh_source_before_link() {
    let (graph, root) = subject();
    assert!(matches!(
        graph.declarations[root].attributes,
        Provided::Absent(_)
    ));
    let fresh = "@[implemented_by Other] def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ n";
    assert_c281_n01_refusal_before_link(
        &graph,
        root,
        fresh,
        Refusal::FreshSource,
        "implemented_by",
    );
}

#[test]
fn m1_c281_n01_third_successor_refuses_grammar_before_link() {
    let (mut graph, root) = subject();
    let lambda = graph.declarations[root].body.unwrap();
    let LeanExprV1::Lambda { body: first, .. } = graph.exprs[lambda.0 as usize] else {
        panic!("expected lambda");
    };
    let LeanExprV1::App { function, .. } = graph.exprs[first.0 as usize] else {
        panic!("expected first successor");
    };
    let mut expressions = graph.exprs.to_vec();
    let second = LeanExprRef(expressions.len().try_into().unwrap());
    expressions.push(LeanExprV1::App {
        function,
        argument: first,
    });
    let third = LeanExprRef(expressions.len().try_into().unwrap());
    expressions.push(LeanExprV1::App {
        function,
        argument: second,
    });
    graph.exprs = expressions.into();
    let LeanExprV1::Lambda { body, .. } = &mut graph.exprs[lambda.0 as usize] else {
        panic!("expected lambda");
    };
    *body = third;
    let fresh = "def LeanLoomM1.bump (n : Nat) : Nat := Nat.succ (Nat.succ (Nat.succ n))";
    assert_c281_n01_refusal_before_link(&graph, root, fresh, Refusal::Grammar, "third-successor");
}
