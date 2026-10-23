//! F0143 test-only generated-query receiver. Candidate Q0, no production entrance.
use super::*;
use crate::compiler::private_p0_s1::{
    capture_layout, capture_reads, executable_lir as emit, lir_abi, sequence_ownership as seq, transport,
};
use crate::lir::interpreter::{InterpreterLimits, RuntimeValue};
use crate::lir::types::P0S1Profile;
use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
mod integration;
mod template;
mod wire;
use wire::*;

const COMPILER: &str = "b242ac52803d75f771f4845c6d0472937cbd49cd";
const TEMPLATE: &str = "f0143-canonical-gq-l1-diagnostic-1";
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    profile: String,
    compiler: String,
    template: String,
    grammar: String,
    model: String,
    observer: String,
    request: String,
    source: String,
    constants: String,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    invocation: String,
    diagnostic: [i64; 3],
    observation: Value,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    label: String,
    group: String,
    request: String,
    source: String,
    constants: String,
    binding: Binding,
    rows: Vec<Row>,
}
fn fixtures() -> Vec<Fixture> {
    serde_json::from_str(include_str!("gq_vertical_slice_receiver/fixtures/panel.json")).unwrap()
}
#[derive(Default, Debug, PartialEq, Eq)]
struct Counters {
    checks: usize,
    links: usize,
    interpreters: usize,
    invocations: usize,
}
#[derive(Clone, Copy)]
struct Policy {
    source_bytes: usize,
    path_states: usize,
    steps: usize,
    runtime_steps: u64,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            source_bytes: MAX_SOURCE,
            path_states: 16_384,
            steps: 65_536,
            runtime_steps: 5_000_000,
        }
    }
}
struct Admission {
    request: Request,
    quote: template::Quote,
    runtime_quote: u64,
}
fn admit(f: &Fixture, p: Policy, c: &mut Counters) -> Result<Admission> {
    c.checks += 1;
    ensure!(
        p.source_bytes <= MAX_SOURCE && p.path_states <= 16_384 && p.steps <= 65_536 && p.runtime_steps <= 5_000_000,
        "PolicyUnsupported"
    );
    ensure!(f.source.len() <= p.source_bytes, "SourceBytes");
    ensure!(f.constants.len() <= MAX_RECORD, "ConstantsBytes");
    ensure!(f.binding.profile == PROFILE, "ProfileIdentity");
    ensure!(
        f.binding.compiler == COMPILER && f.binding.template == TEMPLATE,
        "TemplateIdentity"
    );
    let r = Request::read(f.request.as_bytes())?;
    ensure!(
        f.binding.grammar == r.grammar_id
            && f.binding.model == r.model_id
            && f.binding.observer == r.observer_id
            && f.binding.request == r.id,
        "RequestIdentity"
    );
    ensure!(
        digest(f.source.as_bytes()) == f.binding.source && digest(f.constants.as_bytes()) == f.binding.constants,
        "ArtifactIdentity"
    );
    ensure!(f.constants.as_bytes() == r.constants(), "ConstantsMismatch");
    // The pinned backend has no general acyclic multi-lane diagnostic join.
    // Never fabricate a loop or repair shared compiler code to bypass that hold.
    ensure!(!matches!(r.nodes[r.root], Node::Inc(_)), "UnsupportedAcyclicDiagnostic");
    let (expected, quote) = template::source(&r);
    // This equality checks every source token, declaration, operand, constant,
    // primitive role and binding. Submitted hashes or friendly names cannot pass it.
    ensure!(f.source == expected, "SourceModelTemplateMismatch");
    ensure!(quote.paths <= p.path_states, "PathStatePreflight");
    ensure!(quote.steps <= p.steps, "StepPreflight");
    ensure!(!f.rows.is_empty() && f.rows.len() <= 128, "InvocationBatch");
    let runtime_quote = 256 + (f.rows.len() as u64) * quote.kernel_steps;
    ensure!(runtime_quote <= p.runtime_steps, "RuntimeStepPreflight");
    for (name, primitive) in [
        ("add_checked", crate::pcg::primitive::PrimitiveId::I64AddChecked),
        ("add_wrapping", crate::pcg::primitive::PrimitiveId::I64AddWrapping),
        ("sub_checked", crate::pcg::primitive::PrimitiveId::I64SubChecked),
        ("<=", crate::pcg::primitive::PrimitiveId::I64Le),
        ("eq", crate::pcg::primitive::PrimitiveId::I64Eq),
    ] {
        ensure!(template::source_primitive(name) == Some(primitive), "PrimitiveIdentity");
    }
    Ok(Admission {
        request: r,
        quote,
        runtime_quote,
    })
}
fn charged_steps(program: &transport::PrivateTransport, report: &seq::PrivateSequenceOwnershipReport) -> usize {
    let mut total = program
        .functions
        .values()
        .map(|f| f.loop_exit_origins.len())
        .sum::<usize>()
        + report.steps.len();
    let mut prefix = 0;
    for boundary in &report.control_boundaries {
        prefix += program.functions[&boundary.definition].blocks[boundary.block as usize]
            .instructions
            .len();
        for exit in report.exit_transfers.iter().filter(|e| {
            e.origin.definition == boundary.definition && e.path == boundary.path && e.origin.block == boundary.block
        }) {
            total +=
                exit.active_loans.len() + exit.path.len() + exit.returned.keys().map(|p| 1 + p.len()).sum::<usize>();
            total += prefix;
            total += report.steps[..prefix]
                .iter()
                .filter(|s| s.definition == boundary.definition && boundary.path.starts_with(&s.path))
                .map(|s| s.ended_loans.len())
                .sum::<usize>();
        }
    }
    assert_eq!(prefix, report.steps.len());
    total
}
fn link(f: &Fixture, a: &Admission, p: Policy, c: &mut Counters) -> Result<crate::lir::module::LirModule> {
    ensure!(
        !f.label.is_empty() && f.label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
        "FixtureLabel"
    );
    let root = std::path::PathBuf::from(std::env::var("GQ_RECEIVER_DIR")?);
    let path = root.join(format!("{}.loom", f.label));
    std::fs::write(&path, &f.source)?;
    // Re-read the exact owned input immediately before invoking the source linker.
    ensure!(std::fs::read(&path)? == f.source.as_bytes(), "SourceCustody");
    let context = SourceCompilationIdentityContextV1::new(
        vec!["f0143".into(), a.request.id.clone()],
        vec!["main".into()],
        vec![],
    )?;
    let target = SelectedTarget::bootstrap_host().with_private_p0_s1_runtime()?;
    c.links += 1;
    let source = Linker::new().link_p0_s1_transport_for_target(path.to_str().unwrap(), context, target)?;
    ensure!(std::fs::read(&path)? == f.source.as_bytes(), "SourceCustody");
    let mut actual = BTreeMap::new();
    for function in source.transport().functions.values() {
        for i in &function.instructions {
            if let transport::PrivateOperation::Core(p) = i.operation {
                *actual.entry(p).or_insert(0) += 1;
            }
        }
    }
    ensure!(
        actual == a.quote.core,
        "ResolvedPrimitiveCensus: actual={actual:?} expected={:?}",
        a.quote.core
    );
    let source = seq::PrivateSequenceOwnershipProgram::analyze(
        source,
        seq::PrivateSequenceAnalysisLimits {
            path_states: p.path_states,
            steps: p.steps,
        },
    )?;
    let report = source.report();
    let charged = charged_steps(source.source().transport(), report);
    let blocks: usize = source
        .source()
        .transport()
        .functions
        .values()
        .map(|f| f.blocks.len())
        .sum();
    ensure!(
        blocks <= a.quote.blocks
            && report.steps.len() <= a.quote.instructions
            && report.path_states <= a.quote.paths
            && charged <= a.quote.steps,
        "PreflightUnderquote"
    );
    println!(
        "GQ_PREFLIGHT label={} nodes={} height={} blocks_quote={} paths={}/{} instructions={}/{} steps={}/{} core={actual:?}",
        f.label,
        a.request.nodes.len(),
        a.request.summaries[a.request.root].h,
        a.quote.blocks,
        report.path_states,
        a.quote.paths,
        report.steps.len(),
        a.quote.instructions,
        charged,
        a.quote.steps
    );
    let source = capture_layout::PrivateCaptureLayoutProgram::plan(source)?;
    let source = capture_reads::PrivateCaptureReadProgram::bind(source)?;
    let source = lir_abi::PrivateLirAbiProgram::materialize(source)?;
    let module = emit::lower(source)?;
    Ok(module)
}
fn receive(f: &Fixture, p: Policy, c: &mut Counters) -> Result<Vec<(Diagnostic, Value)>> {
    let admission = admit(f, p, c)?;
    // Check every invocation in the finite submitted batch before link/effects.
    ensure!(f.rows.len() <= 128, "InvocationBatch");
    let invocations = f
        .rows
        .iter()
        .map(|row| admission.request.invocation(row.invocation.as_bytes()))
        .collect::<Result<Vec<_>>>()?;
    let module = link(f, &admission, p, c)?;
    c.interpreters += 1;
    let (mut interpreter, entry, environment) = executable_entry(
        &module,
        InterpreterLimits {
            max_call_depth: 64,
            max_steps: admission.runtime_quote,
        },
    );
    let execute = (|| -> Result<Vec<(Diagnostic, Value)>> {
        let parameter = matches!(admission.request.scope, Scope::Parameter);
        ensure!(
            module.functions[entry].abi_signature.params.len() == if parameter { 3 } else { 2 },
            "EntryABI"
        );
        ensure!(module.functions[entry].abi_signature.returns.len() == 3, "TripleABI");
        ensure!(
            module.functions[entry]
                .abi_signature
                .params
                .iter()
                .skip(1)
                .all(|p| p.ty == crate::lir::types::LirType::I64)
                && module.functions[entry]
                    .abi_signature
                    .returns
                    .iter()
                    .all(|p| p.ty == crate::lir::types::LirType::I64),
            "EntryScalarTypes"
        );
        ensure!(
            interpreter.p0_s1_entry_state_for_test().0 <= 256,
            "InitializationStepQuote"
        );
        let mut loops = 0;
        for (_, function) in module.functions.iter() {
            if function.abi_signature.params.len() == 6 {
                loops += 1;
                ensure!(
                    function.abi_signature.returns.len() == 3
                        && function
                            .abi_signature
                            .params
                            .iter()
                            .skip(1)
                            .all(|p| p.ty == crate::lir::types::LirType::I64)
                        && function
                            .abi_signature
                            .returns
                            .iter()
                            .all(|p| p.ty == crate::lir::types::LirType::I64),
                    "FiveLaneLoopABI"
                );
            }
        }
        let simple = admission.request.summaries[admission.request.root].n == 0
            || matches!(admission.request.nodes[admission.request.root], Node::Inc(_));
        ensure!(loops == usize::from(!simple), "LoopPopulation");
        let mut answers = Vec::new();
        for (number, (x, k)) in invocations.into_iter().enumerate() {
            let profile = executable_fund_setup(
                &interpreter,
                entry,
                P0S1Profile {
                    root_records: 1,
                    setup_request_bytes: P0S1Profile::setup_request(1)?,
                    payload_request_bytes: 0,
                    initialization_words: 0,
                    terminal_records: 1,
                },
            );
            let mut args = vec![environment.clone(), RuntimeValue::I64(x)];
            if parameter {
                args.push(RuntimeValue::I64(k));
            }
            let before = interpreter.p0_s1_entry_state_for_test().0;
            ensure!(
                before + admission.quote.kernel_steps <= admission.runtime_quote,
                "RuntimeRemainingAllowance"
            );
            c.invocations += 1;
            let values = interpreter.execute_with_p0_s1_profile(entry, &args, profile);
            // Preserve the first runtime error; cleanup is checked before any observation is returned.
            let values = values.map_err(|e| anyhow::anyhow!("InfrastructureRuntime: {e}"))?;
            let scalar = values
                .iter()
                .map(|v| v.as_i64().map_err(|e| anyhow::anyhow!("InvalidResultType: {e}")))
                .collect::<Result<Vec<_>>>()?;
            let after = interpreter.p0_s1_entry_state_for_test().0;
            ensure!(
                after >= before && after - before <= admission.quote.kernel_steps,
                "RuntimeUnderquote"
            );
            let diagnostic = decode(&scalar, k, admission.request.checked)?;
            let receipt = interpreter
                .p0_s1_receipt()
                .ok_or_else(|| anyhow::anyhow!("LifecycleReceipt"))?;
            ensure!(
                interpreter.p0_s1_entry_state_for_test().2 == 0
                    && (receipt.published_roots, receipt.released_roots, receipt.live_roots) == (0, 0, 0),
                "LifecycleRoots"
            );
            ensure!(
                receipt.backing_allocations == receipt.backing_deallocations
                    && receipt.metadata_request_bytes == receipt.metadata_released_bytes,
                "LifecycleBalance"
            );
            let observation = admission.request.observer.observe(&diagnostic);
            println!(
                "GQ_ROW {}",
                json!({"label":f.label,"row":number,"x":x,"k":k,"result":scalar,"observation":observation,"runtime_steps":after-before,"runtime_before":before,"runtime_after":after,"runtime_kernel_quote":admission.quote.kernel_steps,"runtime_batch_quote":admission.runtime_quote})
            );
            answers.push((diagnostic, observation));
        }
        Ok(answers)
    })();
    executable_finish(&mut interpreter, &environment);
    println!("GQ_FINISH label={} cleanup=PASS counters={c:?}", f.label);
    execute
}
fn assert_panel(group: &str) {
    let mut count = 0;
    let mut invocations = 0;
    for f in fixtures().into_iter().filter(|f| f.group == group) {
        let mut c = Counters::default();
        let got =
            receive(&f, Policy::default(), &mut c).unwrap_or_else(|e| panic!("{}: {e:#}; counters={c:?}", f.label));
        assert_eq!(got.len(), f.rows.len());
        for (actual, row) in got.iter().zip(&f.rows) {
            let request = Request::read(f.request.as_bytes()).unwrap();
            let (_, k) = request.invocation(row.invocation.as_bytes()).unwrap();
            assert_eq!(
                actual.0,
                decode(&row.diagnostic, k, request.checked).unwrap(),
                "{}",
                f.label
            );
            assert_eq!(actual.1, row.observation, "{}", f.label);
        }
        assert_eq!(
            c,
            Counters {
                checks: 1,
                links: 1,
                interpreters: 1,
                invocations: f.rows.len()
            }
        );
        count += 1;
        invocations += got.len();
    }
    assert!(count > 0);
    println!("GQ_PANEL group={group} programs={count} invocations={invocations}");
}

#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_receiver_worked_checked_and_wrapping() {
    assert_panel("worked");
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_receiver_synthetic_dispatchers() {
    assert_panel("synthetic");
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_receiver_acyclic_and_boundary_panel() {
    assert_panel("boundary");
}

fn refused(f: &Fixture, p: Policy, want: &str) {
    let mut c = Counters::default();
    let error = receive(f, p, &mut c).unwrap_err().to_string();
    assert!(error.contains(want), "wanted {want}, got {error}");
    assert_eq!(
        c,
        Counters {
            checks: 1,
            ..Default::default()
        }
    );
    println!("GQ_REFUSED reason={want} label={} counters={c:?}", f.label);
}
#[test]
fn gq_receiver_prelink_identity_and_limit_controls() {
    let all = fixtures();
    let checked = all.iter().find(|f| f.label == "worked_checked").unwrap();
    let wrapping = all.iter().find(|f| f.label == "worked_wrapping").unwrap();
    assert_eq!(
        template::source_primitive("<="),
        Some(crate::pcg::primitive::PrimitiveId::I64Le)
    );
    assert!(template::source_primitive("lte").is_none());
    let mut bad_spelling = checked.clone();
    bad_spelling.source = bad_spelling.source.replacen("<=", "lte", 1);
    bad_spelling.binding.source = digest(bad_spelling.source.as_bytes());
    refused(&bad_spelling, Policy::default(), "SourceModelTemplateMismatch");
    for original in [checked, wrapping] {
        let mut x = original.clone();
        let mut request: Value = serde_json::from_str(&x.request).unwrap();
        request[2] = json!(["gq-grammar", "1", "0", [["inc", i64::MIN.to_string()]]]);
        x.request = String::from_utf8(canonical(&request)).unwrap();
        let r = Request::read(x.request.as_bytes()).unwrap();
        x.binding.grammar = r.grammar_id.clone();
        x.binding.model = r.model_id.clone();
        x.binding.observer = r.observer_id.clone();
        x.binding.request = r.id.clone();
        x.constants = String::from_utf8(r.constants()).unwrap();
        x.source = template::source(&r).0;
        x.binding.constants = digest(x.constants.as_bytes());
        x.binding.source = digest(x.source.as_bytes());
        x.rows.truncate(1);
        x.rows[0].invocation = String::from_utf8(canonical(&json!([
            "gq-invocation",
            "1",
            r.id,
            i64::MIN.to_string(),
            ["k", "1"]
        ])))
        .unwrap();
        refused(&x, Policy::default(), "UnsupportedAcyclicDiagnostic");
    }
    let mut x = checked.clone();
    x.source = wrapping.source.clone();
    x.binding.source = digest(x.source.as_bytes());
    refused(&x, Policy::default(), "SourceModelTemplateMismatch");
    let mut x = checked.clone();
    x.constants = x.constants.replacen("\"4\"", "\"5\"", 1);
    x.binding.constants = digest(x.constants.as_bytes());
    refused(&x, Policy::default(), "ConstantsMismatch");
    let mut x = checked.clone();
    x.binding.grammar = "0".repeat(64);
    refused(&x, Policy::default(), "RequestIdentity");
    let mut x = checked.clone();
    x.binding.profile = "0".repeat(64);
    refused(&x, Policy::default(), "ProfileIdentity");
    let mut x = checked.clone();
    x.source = x.source.replacen("add_checked", "add_saturating", 1);
    x.binding.source = digest(x.source.as_bytes());
    refused(&x, Policy::default(), "SourceModelTemplateMismatch");
    let mut x = checked.clone();
    x.source.push_str("fn{add_checked,{a},0}\n");
    x.binding.source = digest(x.source.as_bytes());
    refused(&x, Policy::default(), "SourceModelTemplateMismatch");
    let mut x = checked.clone();
    x.source = x.source.replacen("{1,", "{2,", 1);
    x.binding.source = digest(x.source.as_bytes());
    refused(&x, Policy::default(), "SourceModelTemplateMismatch");
    let mut c = Counters::default();
    let a = admit(checked, Policy::default(), &mut c).unwrap();
    refused(
        checked,
        Policy {
            source_bytes: checked.source.len() - 1,
            ..Default::default()
        },
        "SourceBytes",
    );
    refused(
        checked,
        Policy {
            path_states: a.quote.paths - 1,
            ..Default::default()
        },
        "PathStatePreflight",
    );
    refused(
        checked,
        Policy {
            steps: a.quote.steps - 1,
            ..Default::default()
        },
        "StepPreflight",
    );
    refused(
        checked,
        Policy {
            runtime_steps: a.runtime_quote - 1,
            ..Default::default()
        },
        "RuntimeStepPreflight",
    );
    let over = all.iter().find(|f| f.group == "overlimit").unwrap();
    refused(over, Policy::default(), "StepPreflight");
    let mut x = checked.clone();
    let mut inv: Value = serde_json::from_str(&x.rows[0].invocation).unwrap();
    inv[4] = json!(["k", "8"]);
    x.rows[0].invocation = String::from_utf8(canonical(&inv)).unwrap();
    refused(&x, Policy::default(), "PrefixDomain");
    let mut x = checked.clone();
    let mut inv: Value = serde_json::from_str(&x.rows[0].invocation).unwrap();
    inv[2] = json!("0".repeat(64));
    x.rows[0].invocation = String::from_utf8(canonical(&inv)).unwrap();
    refused(&x, Policy::default(), "InvocationIdentity");
}

#[test]
fn gq_receiver_wire_normalization_and_result_controls() {
    assert_eq!(
        digest(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        digest(include_str!("gq_vertical_slice_receiver/fixtures/profile.record").as_bytes()),
        PROFILE
    );
    let fixture = fixtures().into_iter().find(|f| f.label == "worked_checked").unwrap();
    let base: Value = serde_json::from_str(&fixture.request).unwrap();
    let expect = |v: Value, want: &str| {
        let e = Request::read(&canonical(&v)).err().unwrap().to_string();
        assert!(e.contains(want), "{e}");
    };
    let mut x = base.clone();
    x[2][3][0][1] = json!("04");
    expect(x, "CanonicalInteger");
    let mut x = base.clone();
    x[2][3][0][1] = json!("-0");
    expect(x, "CanonicalInteger");
    let mut x = base.clone();
    x[2][3][2] = json!(["concat", "2", "1"]);
    expect(x, "BackwardReference");
    let mut x = base.clone();
    x[2][3] = json!([["inc", "1"], ["inc", "2"]]);
    x[2][2] = json!("1");
    expect(x, "UnreachableDeclaration");
    let mut x = base.clone();
    x[2][3] = json!([
        ["inc", "1"],
        ["repeat", "0", "9223372036854775807"],
        ["concat", "1", "0"],
        ["repeat", "2", "0"]
    ]);
    x[2][2] = json!("3");
    expect(x, "Length");
    let mut x = base.clone();
    x[2][3] = json!([["inc", "9223372036854775808"], ["repeat", "0", "0"]]);
    x[2][2] = json!("1");
    assert!(Request::read(&canonical(&x)).is_err());
    let mut x = base.clone();
    x[4][3] = json!(["peak"]);
    expect(x, "UnsupportedObserver");
    let mut x = base.clone();
    x[4][3] = json!(["project", "left", ["first-failure"]]);
    expect(x, "ObserverProjection");
    let mut x = base.clone();
    x[3][5][1] = json!(["exact", "trial"]);
    x[3][6][1] = json!([]);
    expect(x, "UnsupportedModel");
    assert!(Request::read(fixture.request.trim_end().as_bytes()).is_err());
    assert!(parse(b"[\"a\",true]\n", MAX_RECORD).is_err());
    assert!(parse(b"[\"\\u0061\"]\n", MAX_RECORD).is_err());
    assert!(parse(&vec![b'['; MAX_RECORD + 1], MAX_RECORD).is_err());
    for bad in [[0, 3, 1], [1, 0, 0], [1, 8, 0], [3, 0, 0], [2, 0, 1]] {
        assert!(decode(&bad, 7, true).is_err());
    }
    assert!(decode(&[1, 1, 0], 7, false).is_err());
    assert!(
        decode(&[2, 0, 0], 7, true)
            .unwrap_err()
            .to_string()
            .contains("Infrastructure")
    );
    for f in fixtures().into_iter().filter(|f| f.group != "overlimit") {
        let r = Request::read(f.request.as_bytes()).unwrap();
        assert_eq!(r.constants(), f.constants.as_bytes());
    }
    println!("GQ_WIRE canonical records, retained zero-repeat validation, normalization and diagnostic controls PASS");
}

#[test]
fn gq_receiver_q0_observer_projection_controls() {
    let records: Value =
        serde_json::from_str(include_str!("gq_vertical_slice_receiver/fixtures/observers.json")).unwrap();
    let all = records.as_array().unwrap();
    assert_eq!(all.len(), 11);
    let fixture = fixtures().into_iter().find(|f| f.label == "worked_checked").unwrap();
    let base: Value = serde_json::from_str(&fixture.request).unwrap();
    let mut ids = std::collections::BTreeSet::new();
    for record in all {
        let body = &record["body"];
        let id = digest(&canonical(body));
        assert_eq!(id, record["id"].as_str().unwrap());
        assert!(ids.insert(id));
        let mut v = base.clone();
        v[4] = body.clone();
        let request = Request::read(&canonical(&v)).unwrap();
        let label = record["label_not_in_identity"].as_str().unwrap();
        let (success, failure) = if label.starts_with("final-") || label.starts_with("project-final-") {
            (json!(["some", "17"]), json!(["none"]))
        } else if label.starts_with("any-") {
            (json!(["bool", "0"]), json!(["bool", "1"]))
        } else if label.starts_with("first-") {
            (json!(["none"]), json!(["some", ["2", "7"]]))
        } else {
            assert!(label.starts_with("diagnostic-"));
            (
                json!(["product", ["some", "17"], ["none"]]),
                json!(["product", ["none"], ["some", ["2", "7"]]]),
            )
        };
        assert_eq!(request.observer.observe(&Diagnostic::Complete(17)), success, "{label}");
        assert_eq!(request.observer.observe(&Diagnostic::Failed(2, 7)), failure, "{label}");
    }
    println!("GQ_OBSERVERS exact_records=11 comparisons=22 distinct_ids=11 PASS");
}
