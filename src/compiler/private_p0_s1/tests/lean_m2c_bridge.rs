//! Test-only M2-C receiving adapter. Oracles never enter translation or execution.
use super::*;
use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
use crate::lir::types::P0S1Profile;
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
const EVAL: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2c/eval-clampSq.stdout");
const REDUCE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2c/reduce-clampSq.stdout");
fn route(source: &str, inputs: &[i64], a: &mut Attempts) -> Result<Vec<(i64, i64)>, BridgeError> {
    let file = SourceFile::new(source);
    let identity = SourceCompilationIdentityContextV1::new(
        vec!["lean".into(), "m2c".into()],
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
    println!("M2C_SOURCE {source:?}");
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
        let values = result
            .map_err(|e| BridgeError::Route(format!("FIRST AUTHENTIC ROUTE REFUSAL n={n}: {e}")))?;
        let [value] = values.as_slice() else {
            return Err(BridgeError::Route("result arity".into()));
        };
        let value = value
            .as_i64()
            .map_err(|e| BridgeError::Route(e.to_string()))?;
        assert!((0..=9_802).contains(&value));
        println!(
            "M2C_ROW input={n} value={value} setup={} receipt={receipt:?}",
            profile.setup_request_bytes
        );
        rows.push((n, value));
    }
    println!("M2C_STEPS {}", interpreter.p0_s1_entry_state_for_test().0);
    executable_finish(&mut interpreter, &environment);
    println!("M2C_TERMINAL caller root released after receipt checks; finish clean");
    Ok(rows)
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
#[test]
fn m2c_handwritten_route_smoke_256() {
    let source = "fn{m2_fn0,{m2_arg0},if{<{m2_arg0,100},add{mul{m2_arg0,m2_arg0},1},m2_arg0}}\n";
    let inputs = (0..256).collect::<Vec<i64>>();
    let mut a = Attempts::default();
    let actual = route(source, &inputs, &mut a).unwrap();
    assert_eq!(actual, oracle(EVAL, 256));
    assert_eq!(actual, oracle(REDUCE, 256));
    assert_eq!((a.link, a.invoke), (1, 256));
    println!("M2C_SMOKE 256/256 against both oracles; one interpreter, per-invocation funding");
}

use lean_transpiler::{
    m2c::{self, FreshModule, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};
const CAPTURE: &[u8] =
    include_bytes!("../../../../tools/lean_transpiler/tests/fixtures/m2c/clamp_sq.ndjson");
const MODULE: &str =
    include_str!("../../../../tools/lean_transpiler/tests/fixtures/m2c/MilestoneBC.lean");
fn fresh(source: &str) -> FreshModule<'_> {
    FreshModule {
        source,
        lean_binary_sha256: lean_transpiler::m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: lean_transpiler::m2::EXPORTER_BINARY_SHA256,
    }
}
fn subject() -> (NormalizedExportV1, usize) {
    let raw = decode(CAPTURE).unwrap();
    assert!(raw.unresolved_constants().is_empty());
    let g = normalize_within(
        &raw,
        NormalizeBudget {
            max_work: 1_000_000,
        },
    )
    .unwrap();
    let r = id(&g, "LeanLoomM2.clampSq");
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

fn execute(
    g: &NormalizedExportV1,
    r: usize,
    source: &str,
    t: &Translation,
    inputs: &[String],
    a: &mut Attempts,
) -> Result<Vec<(i64, i64)>, BridgeError> {
    a.check += 1;
    let checked = m2c::check(g, r, Some(fresh(source)), t)?;
    let inputs = inputs
        .iter()
        .map(|n| m2c::input(checked, n))
        .collect::<Result<Vec<_>, _>>()?;
    route(&t.source, &inputs, a)
}
#[test]
fn m2c_authentic_clamp_sq_256() {
    let (g, r) = subject();
    let t = m2c::translate(&g, r, Some(fresh(MODULE))).unwrap();
    assert_eq!(
        t.source,
        "fn{m2_fn0,{m2_arg0},if{<{m2_arg0,100},add{mul{m2_arg0,m2_arg0},1},m2_arg0}}\n"
    );
    let checked = m2c::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    assert_eq!((checked.input_max(), checked.output_max()), (255, 9_802));
    let inputs = (0..256)
        .map(|i| ((i * 73 + 19) % 256).to_string())
        .collect::<Vec<_>>();
    let mut a = Attempts::default();
    let actual = execute(&g, r, MODULE, &t, &inputs, &mut a).unwrap();
    let eval = oracle(EVAL, 256);
    let reduce = oracle(REDUCE, 256);
    assert_eq!(eval, reduce);
    let mut seen = [false; 256];
    for (n, value) in actual {
        let i = n as usize;
        assert!(!seen[i]);
        seen[i] = true;
        assert_eq!(value, eval[i].1, "#eval n={n}");
        assert_eq!(value, reduce[i].1, "#reduce n={n}");
    }
    assert!(seen.into_iter().all(|x| x));
    assert_eq!((a.check, a.link, a.invoke), (1, 1, 256));
    for entry in &t.receipt.core {
        println!(
            "M2C_CORE {:?} {}",
            entry.name,
            entry
                .record_sha256
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
    }
    println!("M2C_RECEIPT {:?}", t.receipt);
    println!(
        "M2C_ORACLE 256/256 against both #eval and #reduce; one interpreter, funding each invocation"
    );
}
fn refusal(g: &NormalizedExportV1, r: usize, source: &str, e: Refusal, label: &str) {
    let (valid, vr) = subject();
    assert_eq!(vr, r);
    let t = m2c::translate(&valid, vr, Some(fresh(MODULE))).unwrap();
    assert_eq!(
        m2c::translate(g, r, Some(fresh(source))),
        Err(e),
        "translate {label}"
    );
    assert_eq!(
        m2c::check(g, r, Some(fresh(source)), &t),
        Err(e),
        "check {label}"
    );
    let mut a = Attempts::default();
    assert_eq!(
        execute(g, r, source, &t, &["0".into()], &mut a),
        Err(BridgeError::Admission(e)),
        "execute {label}"
    );
    assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
    assert_eq!(e.to_string(), format!("M2C::{e:?}"));
    println!("M2C_REFUSAL {label}: {e}, attempts={a:?}");
}
fn root_parts(g: &NormalizedExportV1, r: usize) -> (LeanExprRef, Vec<LeanExprRef>) {
    spine(g, body(g, g.declarations[r].body.unwrap()))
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
    let new = apply(g, h, args);
    let mut lambda = g.exprs[g.declarations[r].body.unwrap().0 as usize].clone();
    let LeanExprV1::Lambda { body, .. } = &mut lambda else {
        panic!()
    };
    *body = new;
    g.declarations[r].body = Some(append(g, lambda));
}
fn changed_head(dotted: &str, e: Refusal) {
    let (mut g, r) = subject();
    let (h, _) = root_parts(&g, r);
    replace_constant(&mut g, h, dotted);
    refusal(&g, r, MODULE, e, dotted);
}
fn changed_decision(dotted: &str) {
    let (mut g, r) = subject();
    let (_, a) = root_parts(&g, r);
    let (dh, _) = spine(&g, a[2]);
    replace_constant(&mut g, dh, dotted);
    refusal(&g, r, MODULE, Refusal::Decision, dotted);
}
// These are constructed normalized-AST countermodels, not fresh authentic captures.
#[test]
fn m2c_refuses_dite_before_link() {
    changed_head("dite", Refusal::DependentConditional)
}
#[test]
fn m2c_refuses_nat_dec_eq_before_link() {
    changed_decision("Nat.decEq")
}
#[test]
fn m2c_refuses_nat_dec_le_directly_before_link() {
    changed_decision("Nat.decLe")
}
#[test]
fn m2c_refuses_decidable_and_before_link() {
    changed_decision("instDecidableAnd")
}
#[test]
fn m2c_refuses_decidable_or_before_link() {
    changed_decision("instDecidableOr")
}
#[test]
fn m2c_refuses_decidable_not_before_link() {
    changed_decision("instDecidableNot")
}
#[test]
fn m2c_refuses_bool_cond_before_link() {
    changed_head("cond", Refusal::BoolCondition)
}
#[test]
fn m2c_refuses_non_nat_comparison_before_link() {
    let (mut g, r) = subject();
    let (h, mut a) = root_parts(&g, r);
    let (ph, mut pa) = spine(&g, a[1]);
    let new = append(
        &mut g,
        LeanExprV1::Const {
            declaration: LeanNameRef(0),
            universe_arguments: Box::new([]),
        },
    );
    // Reuse an existing record and name entry; only the comparison type changes.
    let bool_ref = g
        .exprs
        .iter()
        .find_map(|x| match x {
            LeanExprV1::Const { declaration, .. }
                if g.names.qualified(*declaration) == LeanQualifiedName::from_dotted("Bool") =>
            {
                Some(*declaration)
            }
            _ => None,
        })
        .unwrap();
    if let LeanExprV1::Const { declaration, .. } = &mut g.exprs[new.0 as usize] {
        *declaration = bool_ref;
    }
    pa[0] = new;
    a[1] = apply(&mut g, ph, &pa);
    set_root(&mut g, r, h, &a);
    refusal(
        &g,
        r,
        MODULE,
        Refusal::NonNatComparison,
        "LT.lt Bool while root remains Nat -> Nat",
    );
}
#[test]
fn m2c_refuses_computational_proof_before_link() {
    let (mut g, r) = subject();
    let (h, mut a) = root_parts(&g, r);
    let mut proof = g.exprs[g.declarations[r].body.unwrap().0 as usize].clone();
    if let LeanExprV1::Lambda { binder, body } = &mut proof {
        binder.binder_type = a[1];
        *body = a[4];
    }
    // fun (h : n < 100) => h in a computational branch: local #0 now means proof.
    a[3] = append(&mut g, proof);
    set_root(&mut g, r, h, &a);
    refusal(
        &g,
        r,
        MODULE,
        Refusal::ProofUse,
        "computational proof lambda",
    );
}
#[test]
fn m2c_refuses_out_of_domain_before_link() {
    let (g, r) = subject();
    let t = m2c::translate(&g, r, Some(fresh(MODULE))).unwrap();
    let checked = m2c::check(&g, r, Some(fresh(MODULE)), &t).unwrap();
    for n in ["256", "999999999999999999999999999"] {
        let mut a = Attempts::default();
        assert_eq!(
            execute(&g, r, MODULE, &t, &[n.into()], &mut a),
            Err(BridgeError::Admission(Refusal::OutOfDomain))
        );
        assert_eq!((a.check, a.link, a.invoke), (1, 0, 0));
        println!("M2C_REFUSAL input={n}: M2C::OutOfDomain, attempts={a:?}");
    }
    assert_eq!(m2c::input_i64(checked, -1), Err(Refusal::OutOfDomain));
    for n in ["-1", "01", ""] {
        assert_eq!(m2c::input(checked, n), Err(Refusal::InvalidInput));
    }
}
#[test]
fn m2c_refuses_source_mismatch_before_link() {
    let (g, r) = subject();
    refusal(
        &g,
        r,
        &format!("{MODULE}\n-- drift"),
        Refusal::FreshSource,
        "fresh module drift",
    );
}
#[test]
fn m2c_refuses_mismatched_decision_operands_before_link() {
    let (mut g, r) = subject();
    let (h, mut a) = root_parts(&g, r);
    let (dh, da) = spine(&g, a[2]);
    a[2] = apply(&mut g, dh, &[da[1], da[0]]);
    set_root(&mut g, r, h, &a);
    refusal(
        &g,
        r,
        MODULE,
        Refusal::Decision,
        "decision operands swapped",
    );
}
#[test]
fn m2c_checker_rejects_target_receipt_core_and_tool_tampering() {
    let (g, r) = subject();
    let t = m2c::translate(&g, r, Some(fresh(MODULE))).unwrap();
    for source in [
        t.source.replace("<{", "lt{"),
        t.source.replace("100", "101"),
        t.source.replace(
            "add{mul{m2_arg0,m2_arg0},1},m2_arg0",
            "m2_arg0,add{mul{m2_arg0,m2_arg0},1}",
        ),
        format!("{}\n", t.source),
    ] {
        let mut bad = t.clone();
        bad.source = source;
        assert_eq!(
            m2c::check(&g, r, Some(fresh(MODULE)), &bad),
            Err(Refusal::Target)
        );
    }
    let mut bad = t.clone();
    bad.receipt.mappings[0].end += 1;
    assert_eq!(
        m2c::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut bad = t.clone();
    bad.receipt.core[0].record_sha256[0] ^= 1;
    assert_eq!(
        m2c::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut bad = t.clone();
    bad.receipt.trust_choice.push('!');
    assert_eq!(
        m2c::check(&g, r, Some(fresh(MODULE)), &bad),
        Err(Refusal::Receipt)
    );
    let mut context = fresh(MODULE);
    context.lean_binary_sha256 = "changed";
    assert_eq!(
        m2c::check(&g, r, Some(context), &t),
        Err(Refusal::Toolchain)
    );
    let mut context = fresh(MODULE);
    context.exporter_binary_sha256 = "changed";
    assert_eq!(
        m2c::check(&g, r, Some(context), &t),
        Err(Refusal::Toolchain)
    );
    assert_eq!(
        m2c::check(&g, r, None, &t),
        Err(Refusal::UnknownExecutionContext)
    );
    // Every actual table entry is protected by record equality, not its name.
    for entry in &t.receipt.core {
        let mut changed = g.clone();
        let at = changed
            .declarations
            .iter()
            .position(|d| d.qualified_name == entry.name)
            .unwrap();
        changed.declarations[at].attributes = Provided::Present(
            vec![LeanAttributeV1 {
                name: LeanQualifiedName::from_dotted("m2c.changed"),
            }]
            .into(),
        );
        assert_eq!(
            m2c::check(&changed, r, Some(fresh(MODULE)), &t),
            Err(Refusal::CoreRecord),
            "record {:?}",
            entry.name
        );
    }
    println!(
        "M2C_TAMPER target, receipt, all {} core records, tools and missing context rejected",
        t.receipt.core.len()
    );
}
