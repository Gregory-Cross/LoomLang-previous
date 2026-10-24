//! H's frozen selection, through the unchanged general receiver API.
//! Grading/schema code is a separately pinned test-only Python adapter.
use super::*;
mod r5;
use std::io::{Read, Seek, Write};

struct Capture {
    input: PathBuf,
    output: PathBuf,
    binding: Value,
    raw: std::fs::File,
}
impl Capture {
    fn bytes(&self, name: &str) -> Vec<u8> {
        assert!(!name.contains('\\') && !name.split('/').any(|p| p == ".." || p.is_empty()));
        let b = std::fs::read(self.input.join(name)).unwrap();
        let pin = &self.binding["files"][name];
        assert_eq!(b.len() as u64, pin["bytes"].as_u64().unwrap());
        assert_eq!(digest(&b), pin["sha256"].as_str().unwrap());
        b
    }
    fn table(&self, name: &str) -> Vec<Value> {
        let bytes = self.bytes(name);
        let prepared = std::fs::read(self.output.join("capture-tables").join(name)).unwrap();
        let rows: Vec<Value> = serde_json::from_slice(&prepared).unwrap();
        let file_sha = digest(&bytes);
        fn no_numbers(value: &Value) {
            match value {
                Value::Number(_) => panic!("expected numeric values must be exact decimal strings"),
                Value::Array(values) => values.iter().for_each(no_numbers),
                Value::Object(values) => values.values().for_each(no_numbers),
                _ => {}
            }
        }
        for row in &rows {
            no_numbers(row);
            let reference = &row["_expected_ref"];
            assert_eq!(reference["file"].as_str(), Some(name));
            assert_eq!(reference["file_sha256"].as_str(), Some(file_sha.as_str()));
            let start: usize = reference["offset"].as_str().unwrap().parse().unwrap();
            let count: usize = reference["bytes"].as_str().unwrap().parse().unwrap();
            let end = start.checked_add(count).unwrap();
            let line = bytes.get(start..end).unwrap();
            assert!(start == 0 || bytes[start - 1] == b'\n');
            assert!(line.ends_with(b"\n") && line.iter().filter(|&&b| b == b'\n').count() == 1);
            assert_eq!(digest(line), reference["sha256"].as_str().unwrap());
            assert_eq!(row["_line_sha256"], reference["sha256"]);
        }
        rows
    }
    fn record(&mut self, kind: &str, expected: &Value, hashes: &Value, actual: Value) -> Value {
        let id_field = match kind {
            "request" => "request_id",
            "invocation" => "invocation_id",
            "baseline" => "baseline_id",
            "mutation" => "mutant_id",
            "decoder" | "decoder-source" => "control_id",
            _ => panic!("unknown capture kind"),
        };
        let v = json!({"kind":kind,"expected_sha256":expected["_line_sha256"],"id":expected[id_field],
            "expected_ref":expected["_expected_ref"],"invocation":expected.get("_invocation"),
            "actual_input_hashes":hashes,"actual":actual});
        let mut bytes = serde_json::to_vec(&v).unwrap();
        bytes.push(b'\n');
        self.raw.write_all(&bytes).unwrap();
        self.raw.flush().unwrap();
        v
    }
    fn begin(&self, kind: &str, expected: &Value) {
        let key = match kind {
            "request" => "request_id",
            "invocation" => "invocation_id",
            "baseline" => "baseline_id",
            "mutation" => "mutant_id",
            "decoder" | "decoder-source" => "control_id",
            _ => panic!("unknown kind"),
        };
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(self.output.join("raw/order.jsonl"))
            .unwrap();
        let mut b =
            serde_json::to_vec(&json!({"kind":kind,"id":expected[key],"phase":"BEGIN_BEFORE_RECEIVER_CALL"})).unwrap();
        b.push(b'\n');
        f.write_all(&b).unwrap();
        f.flush().unwrap();
    }
    fn buffer(&self, s: &Submission) {
        let path = self
            .output
            .join("raw/buffers")
            .join(format!("{}.loom", digest(s.source.as_bytes())));
        if path.exists() {
            assert_eq!(std::fs::read(path).unwrap(), s.source.as_bytes());
        } else {
            std::fs::write(path, s.source.as_bytes()).unwrap();
        }
    }
}
fn input_hashes(s: &Submission, constructor: &[u8]) -> Value {
    json!({"request.json":digest(&s.request),"constants.json":digest(&s.constants),
        "program.loom":digest(s.source.as_bytes()),"emission.json":digest(&s.emission_bytes),
        "request-association.json":digest(&s.association),"constructor.json":digest(constructor)})
}
fn base_submission(inputs: &Inputs, name: &str) -> Submission {
    let mut c = cases().into_iter().next().unwrap();
    c.case = name.into();
    c.rows.clear();
    let mut s = submission(c).unwrap();
    let entry = inputs.manifest["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["case"] == name)
        .unwrap()
        .clone();
    s.target = entry["target"].clone();
    s.evidence = Some(inputs.evidence(entry));
    s
}
fn row_submission(s: &Submission, e: &Value) -> Submission {
    with_row(s, &json!({"invocation":e["_invocation"]}))
}
fn refuse(e: anyhow::Error, trace: &mut Vec<Value>, c: &Seen) -> Value {
    refusal(e, trace, c)
}
// Singleton diagnostic path retained for the R2 lifecycle controls.
// Shared link/account observations are retained separately; their counters are not row counters.
fn runtime_record(
    base: &Submission,
    checked: &Checked,
    bound: u64,
    report: &Report,
    c: &Seen,
    trace: Vec<Value>,
) -> Value {
    assert_eq!(checked.invocations.len(), 1);
    let code = report.primary.map(|p| p.to_string());
    let failures: Vec<String> = report
        .primary
        .iter()
        .chain(report.secondary.iter())
        .map(|p| p.to_string())
        .collect();
    let success = report.primary.is_none() && report.secondary.is_empty() && report.answers.len() == 1;
    let cleanup = if failures.iter().any(|p| p == "Cleanup") {
        "FAIL"
    } else if c.cleanup > 0 {
        "PASS"
    } else {
        "NOT_RUN"
    };
    let terminal = if failures.iter().any(|p| p == "Terminal") {
        "FAIL"
    } else if c.terminal > 0 {
        "PASS"
    } else {
        "NOT_RUN"
    };
    // The legacy Report deliberately does not expose every internal Infrastructure site.
    // Keep that ambiguity explicit and fail finalization rather than inventing a stage.
    let boundary = match code.as_deref() {
        None if success => "publication",
        Some("InitFunding" | "LinkedShape") => "initialization",
        Some("InvocationFunding" | "RuntimeMeter") => "invocation",
        Some("InvalidResult") => "decode",
        Some("Cleanup") => "cleanup",
        Some("Terminal") => "terminal",
        _ => "execution-stage-unavailable",
    };
    let after_decode = success || matches!(code.as_deref(), Some("Cleanup" | "Terminal"));
    let mut stages = trace;
    if c.initializations > 0 {
        stages.push(
            json!({"stage":"initialization","outcome":if c.invocations>0 || after_decode || code.as_deref()==Some("InvocationFunding") {"PASS"} else {"UNRESOLVED"}}),
        );
    }
    if c.invocations > 0 {
        stages.push(json!({"stage":"invocation","outcome":if after_decode || code.as_deref()==Some("InvalidResult") {"PASS"} else {"UNRESOLVED"}}));
    }
    if after_decode {
        stages.push(json!({"stage":"decode","outcome":"PASS"}));
    }
    for (stage, status) in [("cleanup", cleanup), ("terminal", terminal)] {
        if status != "NOT_RUN" {
            stages.push(json!({"stage":stage,"outcome":if status=="PASS" {"PASS"} else {"INFRASTRUCTURE_FAILURE"}}));
        }
    }
    if success {
        stages.push(json!({"stage":"publication","outcome":"PASS"}));
    }
    let mut r = json!({"status":if success {"RESULT"} else {"INFRASTRUCTURE_FAILURE"},"reason":code,
        "boundary":boundary,"secondary":report.secondary.iter().map(|p|p.to_string()).collect::<Vec<_>>(),
        "counters":counts(c),"counter_scope":"this single invocation execution only; shared counters in batch_ref",
        "stages":stages,"original_K":checked.invocations[0].original_k,"context":checked.invocations[0].identity(),
        "invocation_id":checked.invocations[0].invocation_id,"compiled_source_sha256":digest(base.source.as_bytes()),
        "actual_steps":report.actual,"bound":bound,"publication_calls":usize::from(success),
        "linked":true,"executed":c.invocations>0,"published":success,"cleanup":cleanup,"terminal":terminal});
    if success {
        r["triple"] = diagnostic(&report.answers[0]);
        r["observation"] = annotation(&checked.request.observer.observe(&report.answers[0]));
    }
    r
}

// Each row is admitted in frozen order. Execution is shared only within a
// contiguous bounded batch. The unchanged receiver's emitted rows are the
// evidence for row completion; its Report still owns atomic publication.
type Pending = (Value, Checked, Seen, Vec<Value>);

fn batch_closing_failures(report: &Report, completed: usize, count: usize) -> Vec<Refusal> {
    // Before the last ROW event, primary belongs to a row or initialization.
    // Closing runs afterward and appends to secondary in actual attempt order.
    if completed < count {
        report.secondary.clone()
    } else {
        report.primary.iter().chain(report.secondary.iter()).copied().collect()
    }
}

fn pending_checked(pending: &mut [Pending]) -> Checked {
    let template = &pending[0].1;
    let (request, model, quote, source_id) = (
        template.request.clone(),
        template.model,
        template.quote.clone(),
        template.source_id.clone(),
    );
    Checked {
        request,
        model,
        quote,
        source_id,
        invocations: pending
            .iter_mut()
            .map(|p| {
                assert_eq!(p.1.invocations.len(), 1);
                p.1.invocations.remove(0)
            })
            .collect(),
    }
}

fn batch_capture(
    cap: &mut Capture,
    kind: &str,
    base: &Submission,
    module: &crate::lir::module::LirModule,
    pending: &mut Vec<Pending>,
    hashes: &Value,
    shared_trace: &[Value],
    control: Control,
    short_funding: Option<usize>,
) -> (Vec<Value>, bool) {
    assert!(!pending.is_empty());
    let checked = pending_checked(pending);
    let b = runtime::bound(module, &checked).unwrap();
    let mut funding = Funding {
        init: b.init,
        each: vec![b.each; pending.len()],
        total: b.total,
        ..Funding::ample(pending.len())
    };
    if let Some(row) = short_funding {
        funding.each[row] = 0;
    }
    let trace_path = PathBuf::from(std::env::var("GQ_N05_RECEIVER_TRACE").unwrap());
    std::io::stdout().flush().unwrap();
    let start = std::fs::metadata(&trace_path).unwrap().len();
    let mut c = Seen::default();
    let report = execution(module, &checked, &funding, &b, &mut c, control);
    std::io::stdout().flush().unwrap();
    let end = std::fs::metadata(&trace_path).unwrap().len();
    assert!(end >= start);
    let mut f = std::fs::File::open(&trace_path).unwrap();
    f.seek(std::io::SeekFrom::Start(start)).unwrap();
    let mut raw = Vec::new();
    f.take(end - start).read_to_end(&mut raw).unwrap();
    assert_eq!(raw.len() as u64, end - start);
    batch_ledger(
        cap,
        kind,
        base,
        pending,
        hashes,
        shared_trace,
        BatchObserved {
            checked: &checked,
            report: &report,
            c: &c,
            each: b.each,
            total: b.total,
            raw,
            start,
            end,
            synthetic: false,
        },
    )
}

struct BatchObserved<'a> {
    checked: &'a Checked,
    report: &'a Report,
    c: &'a Seen,
    each: u64,
    total: u64,
    raw: Vec<u8>,
    start: u64,
    end: u64,
    synthetic: bool,
}

fn batch_ledger(
    cap: &mut Capture,
    kind: &str,
    base: &Submission,
    pending: &mut Vec<Pending>,
    hashes: &Value,
    shared_trace: &[Value],
    observed: BatchObserved<'_>,
) -> (Vec<Value>, bool) {
    let BatchObserved {
        checked,
        report,
        c,
        each,
        total,
        raw,
        start,
        end,
        synthetic,
    } = observed;
    let evidence_kind = if synthetic {
        "SYNTHETIC_ONLY_POST_DECODE_RECEIPT_FIXTURE"
    } else {
        "SOURCE_NATIVE_RECEIVER"
    };
    let mut emitted = Vec::<Value>::new();
    let mut finishes = Vec::<Value>::new();
    for line in std::str::from_utf8(&raw).unwrap().lines() {
        if let Some(body) = line.strip_prefix("GQ_SLICE_ROW ") {
            emitted.push(serde_json::from_str(body).unwrap());
        }
        if let Some(body) = line.strip_prefix("GQ_SLICE_FINISH ") {
            finishes.push(serde_json::from_str(body).unwrap());
        }
    }
    let count = checked.invocations.len();
    let completed = emitted.len();
    assert!(completed <= count && c.invocations <= count);
    assert!(c.invocations == completed || c.invocations == completed + 1);
    for (i, row) in emitted.iter().enumerate() {
        let context = &checked.invocations[i];
        assert_eq!(row["row"], i);
        assert_eq!(row["request"], checked.request.id);
        assert_eq!(row["invocation"], context.invocation_id);
        assert_eq!(row["context"], context.identity());
        assert_eq!(row["x"], context.initial_x);
        assert_eq!(row["k"], context.original_k);
        assert_eq!(row["bound"], each);
        let before = row["before"].as_u64().unwrap();
        let after = row["after"].as_u64().unwrap();
        assert!(after >= before && after - before <= each);
        assert_eq!(row["delta"], after - before);
        if i > 0 {
            assert_eq!(row["before"], emitted[i - 1]["after"]);
        }
    }
    if c.initializations > 0 {
        assert_eq!(finishes.len(), 1);
        let finish = &finishes[0];
        assert_eq!(finish["request"], checked.request.id);
        assert_eq!(finish["primary"], format!("{:?}", report.primary));
        assert_eq!(finish["secondary"], format!("{:?}", report.secondary));
        assert_eq!(finish["published_observations"], report.answers.len());
        assert_eq!(finish["actual"], report.actual);
        assert_eq!(finish["bound"], total);
        assert_eq!(finish["counters"], format!("{c:?}"));
    } else {
        assert!(finishes.is_empty() && emitted.is_empty());
    }
    let success = report.primary.is_none() && report.secondary.is_empty();
    if success {
        assert_eq!(completed, count);
        assert_eq!(report.answers.len(), count);
    } else {
        assert!(report.answers.is_empty());
    }
    let name = format!(
        "raw/batches/{}-{}-execution",
        kind,
        pending[0].0["_line_sha256"].as_str().unwrap()
    );
    let trace_ref = format!("{name}.stdout.log");
    let batch_ref = format!("{name}.json");
    std::fs::create_dir_all(cap.output.join("raw/batches")).unwrap();
    std::fs::write(cap.output.join(&trace_ref), &raw).unwrap();
    let closing_failures = batch_closing_failures(&report, completed, count);
    let closing = |failure: Refusal, calls: usize| {
        if closing_failures.contains(&failure) {
            "FAIL"
        } else if calls > 0 {
            "PASS"
        } else {
            "NOT_RUN"
        }
    };
    let cleanup = closing(Refusal::Cleanup, c.cleanup);
    let terminal = closing(Refusal::Terminal, c.terminal);
    let mut shared = c.clone();
    shared.invocations = 0;
    let mut records = Vec::new();
    for (i, (e, a, mut own, mut stages)) in pending.drain(..).enumerate() {
        stages.extend_from_slice(shared_trace);
        stages.push(json!({"stage":"LIR-account","outcome":"PASS","scope":"shared batch"}));
        let complete = i < completed;
        let fault = !success && completed < count && i == completed;
        let attempted = i < c.invocations;
        let reached = complete || fault;
        // Cleanup before ROW follows successful execution and decode.
        let receipt_failed = fault && attempted && report.primary == Some(Refusal::Cleanup);
        own.invocations = usize::from(attempted);
        // A completed prefix has no copy of the later invocation's failure.
        // A shared closing failure applies to completed rows in actual order.
        let primary = if fault {
            report.primary
        } else if complete && !success {
            closing_failures.first().copied()
        } else {
            None
        };
        let secondary: Vec<String> = if fault {
            report.secondary.iter().map(|r| r.to_string()).collect()
        } else if complete {
            closing_failures.iter().skip(1).map(|r| r.to_string()).collect()
        } else {
            vec![]
        };
        let code = primary.map(|r| r.to_string());
        let boundary = match code.as_deref() {
            None => "publication",
            Some("InitFunding" | "LinkedShape") => "initialization",
            Some("InvocationFunding" | "RuntimeMeter") => "invocation",
            Some("InvalidResult") => "decode",
            Some("Cleanup") => "cleanup",
            Some("Terminal") => "terminal",
            _ => "execution-stage-unavailable",
        };
        if reached && c.initializations > 0 {
            stages.push(json!({"stage":"initialization","scope":"shared batch",
                "outcome":if attempted || complete || primary==Some(Refusal::InvocationFunding) {"PASS"} else {"UNRESOLVED"}}));
        }
        if attempted {
            stages.push(json!({"stage":"invocation","outcome":if complete || primary==Some(Refusal::InvalidResult) || receipt_failed {"PASS"} else {"UNRESOLVED"}}));
        }
        if complete || receipt_failed {
            stages.push(json!({"stage":"decode","outcome":"PASS"}));
        }
        if fault && primary == Some(Refusal::Cleanup) {
            stages.push(json!({"stage":"cleanup","scope":"this row receipt before ROW event","outcome":"INFRASTRUCTURE_FAILURE"}));
        }
        if reached {
            for (stage, status) in [("cleanup", cleanup), ("terminal", terminal)] {
                if status != "NOT_RUN" {
                    stages.push(json!({"stage":stage,"scope":"shared batch closing",
                    "outcome":if status=="PASS" {"PASS"} else {"INFRASTRUCTURE_FAILURE"}}));
                }
            }
        }
        if success {
            stages.push(json!({"stage":"publication","outcome":"PASS"}));
        }
        let status = if success {
            "RESULT"
        } else if !reached {
            "NOT_RUN"
        } else if primary.is_some() {
            "INFRASTRUCTURE_FAILURE"
        } else {
            "BLOCKED_PUBLICATION"
        };
        let mut actual = json!({"evidence_kind":evidence_kind,"status":status,"reason":code,"boundary":boundary,"secondary":secondary,
            "primary_scope":if fault {"this row"} else {"shared closing or no own failure"},
            "batch_ref":batch_ref,"batch_row":i,"batch_primary":report.primary.map(|r|r.to_string()),
            "batch_secondary":report.secondary.iter().map(|r|r.to_string()).collect::<Vec<_>>(),
            "counters":counts(&own),"counter_scope":"this row admission and invocation only; shared lifecycle in batch_ref",
            "stages":stages,"admission_complete":true,"original_K":checked.invocations[i].original_k,
            "context":checked.invocations[i].identity(),"invocation_id":checked.invocations[i].invocation_id,
            "compiled_source_sha256":digest(base.source.as_bytes()),"bound":each,
            "linked":reached,"executed":attempted,"published":success,"publication_calls":usize::from(success),
            "cleanup":if fault && primary==Some(Refusal::Cleanup) {"FAIL"} else if reached {cleanup} else {"NOT_RUN"},
            "terminal":if reached {terminal} else {"NOT_RUN"},
            "shared_closing":if reached {json!({"cleanup":cleanup,"terminal":terminal,"failures":closing_failures.iter().map(|r|r.to_string()).collect::<Vec<_>>()})} else {Value::Null},
            "closing_scope":if reached {"shared batch; actual attempts counted once in batch_ref"} else {"not reached"},
            "not_run_reason":if success {""} else {"unchanged receiver stopped and withheld atomic batch publication"}});
        if complete {
            actual["receiver_row"] = emitted[i].clone();
            actual["actual_steps"] = emitted[i]["delta"].clone();
            if success {
                let lanes: Vec<i64> = emitted[i]["result"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_i64().unwrap())
                    .collect();
                let decoded =
                    decode_report(&lanes, checked.invocations[i].original_k, a.model != Model::Wrapping).unwrap();
                assert_eq!(diagnostic(&decoded), diagnostic(&report.answers[i]));
                actual["triple"] = diagnostic(&report.answers[i]);
                actual["observation"] = annotation(&a.request.observer.observe(&report.answers[i]));
            }
        }
        records.push(cap.record(kind, &e, hashes, actual));
    }
    let aggregate = json!({"claim":evidence_kind,"counter_scope":"shared lifecycle counted once; invocations in row records",
        "shared_counters":counts(&shared),"receiver_counters":counts(&c),
        "primary":report.primary.map(|r|r.to_string()),"secondary":report.secondary.iter().map(|r|r.to_string()).collect::<Vec<_>>(),
        "actual_steps":report.actual,"bound":total,"scheduled_rows":count,"completed_rows":completed,
        "published_observations":report.answers.len(),"receiver_trace":{"path":trace_ref,"bytes":raw.len(),"sha256":digest(&raw),"stdout_start":start,"stdout_end":end},
        "rows":records.iter().map(|e|json!({"kind":e["kind"],"id":e["id"],"expected_sha256":e["expected_sha256"]})).collect::<Vec<_>>()});
    std::fs::write(
        cap.output.join(&batch_ref),
        serde_json::to_vec_pretty(&aggregate).unwrap(),
    )
    .unwrap();
    (records, !success)
}

fn run_rows(cap: &mut Capture, kind: &str, base: &Submission, rows: &[Value], hashes: &Value) -> Vec<Value> {
    let mut records = Vec::new();
    let mut pending = Vec::new();
    let mut module = None;
    let mut shared = Seen::default();
    let mut shared_trace = Vec::new();
    let mut capacity = 1;
    let mut blocked = false;
    let batch_path = format!(
        "raw/batches/{}-{}.json",
        kind,
        rows[0]["_line_sha256"].as_str().unwrap()
    );
    std::fs::create_dir_all(cap.output.join("raw/batches")).unwrap();
    for e in rows {
        if blocked {
            records.push(cap.record(kind,e,hashes,json!({"status":"NOT_RUN","not_run_reason":"prior batch incident; later row not admitted or executed",
                "batch_ref":batch_path,"counters":counts(&Seen::default()),"stages":[],"linked":false,"executed":false,"published":false,"cleanup":"NOT_RUN","terminal":"NOT_RUN"})));
            continue;
        }
        cap.begin(kind, e);
        let mut own = Seen::default();
        let mut trace = Vec::new();
        let checked = match prelink(&row_submission(base, e), &Funding::ample(1), &mut own, &mut trace) {
            Ok(a) => a,
            Err(error) => {
                if !pending.is_empty() {
                    let (part, incident) = batch_capture(
                        cap,
                        kind,
                        base,
                        module.as_ref().unwrap(),
                        &mut pending,
                        hashes,
                        &shared_trace,
                        Control::default(),
                        None,
                    );
                    records.extend(part);
                    blocked = incident;
                }
                records.push(cap.record(kind, e, hashes, refuse(error, &mut trace, &own)));
                continue;
            }
        };
        if module.is_none() {
            cap.buffer(base);
            match stage(&mut shared_trace, "link", r5::linked(base, &checked, &mut shared)) {
                Ok(m) => module = Some(m),
                Err(error) => {
                    trace.extend(shared_trace.clone());
                    let mut r = refuse(error, &mut trace, &own);
                    r["batch_ref"] = json!(batch_path);
                    r["linked"] = json!(shared.links > 0);
                    records.push(cap.record(kind, e, hashes, r));
                    blocked = true;
                    continue;
                }
            }
            let single = match stage(
                &mut shared_trace,
                "LIR-account",
                runtime::bound(module.as_ref().unwrap(), &checked),
            ) {
                Ok(b) => b,
                Err(error) => {
                    trace.extend(shared_trace.clone());
                    let mut r = refuse(error, &mut trace, &own);
                    r["batch_ref"] = json!(batch_path);
                    r["linked"] = json!(true);
                    records.push(cap.record(kind, e, hashes, r));
                    blocked = true;
                    continue;
                }
            };
            capacity = ((5_000_000 - single.init) / single.each.max(1)).min(128) as usize;
            assert!(capacity > 0);
        }
        pending.push((e.clone(), checked, own, trace));
        if pending.len() == capacity {
            let (part, incident) = batch_capture(
                cap,
                kind,
                base,
                module.as_ref().unwrap(),
                &mut pending,
                hashes,
                &shared_trace,
                Control::default(),
                None,
            );
            records.extend(part);
            blocked = incident;
        }
    }
    if !pending.is_empty() {
        let (part, incident) = batch_capture(
            cap,
            kind,
            base,
            module.as_ref().unwrap(),
            &mut pending,
            hashes,
            &shared_trace,
            Control::default(),
            None,
        );
        records.extend(part);
        blocked = incident;
    }
    std::fs::write(
        cap.output.join(batch_path),
        serde_json::to_vec_pretty(&json!({"claim":"SOURCE","counter_scope":"shared link only",
        "shared_counters":counts(&shared),"shared_stages":shared_trace,"scheduled_rows":rows.len(),"blocked":blocked}))
        .unwrap(),
    )
    .unwrap();
    records
}

fn capture_batch_regression(cap: &Capture, inputs: &Inputs) {
    // Synthetic Report routing only: a later row's receipt failure cannot
    // become a shared-closing failure for a completed prefix.
    let receipt_failure = Report {
        primary: Some(Refusal::Cleanup),
        secondary: vec![],
        answers: vec![],
        actual: 0,
    };
    assert!(batch_closing_failures(&receipt_failure, 1, 3).is_empty());
    let with_closing = Report {
        primary: Some(Refusal::Cleanup),
        secondary: vec![Refusal::Terminal, Refusal::Cleanup],
        answers: vec![],
        actual: 0,
    };
    assert_eq!(
        batch_closing_failures(&with_closing, 1, 3),
        vec![Refusal::Terminal, Refusal::Cleanup]
    );
    assert_eq!(
        batch_closing_failures(&with_closing, 3, 3),
        vec![Refusal::Cleanup, Refusal::Terminal, Refusal::Cleanup]
    );
    let rows = cap.table("EXPECTED_BASELINES.jsonl");
    let first = rows.iter().find(|e| e["expected_rule"] == "EXECUTE_EXACT").unwrap();
    let mut selected: Vec<Value> = rows
        .iter()
        .filter(|e| e["base_case"] == first["base_case"] && e["expected_rule"] == "EXECUTE_EXACT")
        .take(3)
        .cloned()
        .collect();
    assert_eq!(selected.len(), 3);
    for e in &mut selected {
        e["_invocation"] = json!(String::from_utf8(canonical(&e["invocation"])).unwrap());
    }
    let base = base_submission(inputs, first["base_case"].as_str().unwrap());
    for (name, control, short) in [
        (
            "first",
            Control {
                meter_stop: true,
                bad_cleanup: true,
                early_terminal: true,
                ..Control::default()
            },
            None,
        ),
        ("middle", Control::default(), Some(1)),
        (
            "middle-decode",
            Control {
                returned: Some([3, 0, 0]),
                returned_row: Some(1),
                ..Control::default()
            },
            None,
        ),
        (
            "close",
            Control {
                bad_cleanup: true,
                early_terminal: true,
                ..Control::default()
            },
            None,
        ),
        ("success", Control::default(), None),
    ] {
        let root = cap.output.join("batch-regression").join(name);
        std::fs::create_dir_all(root.join("raw/buffers")).unwrap();
        let raw = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join("raw/records.jsonl"))
            .unwrap();
        let mut synthetic = Capture {
            input: cap.input.clone(),
            output: root,
            binding: cap.binding.clone(),
            raw,
        };
        let mut pending = Vec::new();
        for e in &selected {
            synthetic.begin("baseline", e);
            let mut own = Seen::default();
            let mut trace = Vec::new();
            let a = prelink(&row_submission(&base, e), &Funding::ample(1), &mut own, &mut trace).unwrap();
            pending.push((e.clone(), a, own, trace));
        }
        let mut link_seen = Seen::default();
        let mut link_trace = Vec::new();
        let module = stage(
            &mut link_trace,
            "link",
            r5::linked(&base, &pending[0].1, &mut link_seen),
        )
        .unwrap();
        std::fs::write(
            synthetic.output.join("raw/link.json"),
            serde_json::to_vec_pretty(&json!({"shared_counters":counts(&link_seen),"shared_stages":link_trace}))
                .unwrap(),
        )
        .unwrap();
        let (records, incident) = batch_capture(
            &mut synthetic,
            "baseline",
            &base,
            &module,
            &mut pending,
            &Value::Null,
            &link_trace,
            control,
            short,
        );
        let a: Vec<&Value> = records.iter().map(|e| &e["actual"]).collect();
        assert_eq!(incident, name != "success");
        match name {
            "first" => {
                assert_eq!(a[0]["reason"], "RuntimeMeter");
                assert_eq!(a[0]["cleanup"], "FAIL");
                assert_eq!(a[0]["terminal"], "FAIL");
                assert_eq!(a[1]["status"], "NOT_RUN");
                assert_eq!(a[2]["status"], "NOT_RUN");
            }
            "middle" => {
                assert_eq!(a[0]["status"], "BLOCKED_PUBLICATION");
                assert_eq!(a[0]["executed"], true);
                assert!(a[0]["reason"].is_null());
                assert_eq!(a[1]["reason"], "InvocationFunding");
                assert_eq!(a[1]["executed"], false);
                assert_eq!(a[2]["status"], "NOT_RUN");
            }
            "middle-decode" => {
                assert_eq!(a[0]["status"], "BLOCKED_PUBLICATION");
                assert_eq!(a[0]["executed"], true);
                assert!(a[0]["reason"].is_null());
                assert_eq!(a[1]["reason"], "InvalidResult");
                assert_eq!(a[1]["boundary"], "decode");
                assert_eq!(a[1]["executed"], true);
                assert_eq!(a[1]["counters"]["invocations"], 1);
                assert_eq!(a[2]["status"], "NOT_RUN");
                assert_eq!(a[2]["executed"], false);
                assert!(a[2]["shared_closing"].is_null());
                let batch: Value = serde_json::from_slice(
                    &std::fs::read(synthetic.output.join(a[0]["batch_ref"].as_str().unwrap())).unwrap(),
                )
                .unwrap();
                assert_eq!(batch["completed_rows"], 1);
                assert_eq!(batch["receiver_counters"]["invocations"], 2);
                assert_eq!(batch["receiver_counters"]["cleanup"], 1);
                assert_eq!(batch["receiver_counters"]["terminal"], 1);
                assert_eq!(batch["published_observations"], 0);
                assert_eq!(batch["primary"], "InvalidResult");
                assert_eq!(batch["secondary"], json!([]));
            }
            "close" => {
                for row in &a {
                    assert_eq!(row["reason"], "Terminal");
                    assert_eq!(row["executed"], true);
                    assert_eq!(row["cleanup"], "FAIL");
                    assert_eq!(row["terminal"], "FAIL");
                }
            }
            _ => {
                for row in &a {
                    assert_eq!(row["status"], "RESULT");
                    assert_eq!(row["counters"]["invocations"], 1);
                    assert_eq!(row["counters"]["initializations"], 0);
                }
            }
        }
        if incident {
            for row in &a {
                assert_eq!(row["published"], false);
            }
        }
        if name == "success" {
            for with_closing in [false, true] {
                capture_receipt_fixture(
                    cap,
                    &base,
                    &selected,
                    &module,
                    &link_trace,
                    &a[0]["receiver_row"],
                    with_closing,
                );
            }
        }
    }
}

// Report-only fixtures: the unchanged receiver has no row-receipt injection.
// Run the exact batch ledger on a completed native prefix plus a simulated
// post-decode receipt fault and an unexecuted suffix. Never protocol evidence.
fn capture_receipt_fixture(
    cap: &Capture,
    base: &Submission,
    selected: &[Value],
    module: &crate::lir::module::LirModule,
    link_trace: &[Value],
    prefix: &Value,
    with_closing: bool,
) {
    let name = if with_closing { "receipt-close" } else { "receipt" };
    let root = cap.output.join("batch-regression").join(name);
    std::fs::create_dir_all(root.join("raw/buffers")).unwrap();
    let raw_file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("raw/records.jsonl"))
        .unwrap();
    let mut fixture = Capture {
        input: cap.input.clone(),
        output: root,
        binding: cap.binding.clone(),
        raw: raw_file,
    };
    let mut pending = Vec::new();
    for e in selected {
        fixture.begin("baseline", e);
        let mut own = Seen::default();
        let mut trace = Vec::new();
        let a = prelink(&row_submission(base, e), &Funding::ample(1), &mut own, &mut trace).unwrap();
        pending.push((e.clone(), a, own, trace));
    }
    let checked = pending_checked(&mut pending);
    let b = runtime::bound(module, &checked).unwrap();
    let report = Report {
        primary: Some(Refusal::Cleanup),
        secondary: if with_closing {
            vec![Refusal::Terminal, Refusal::Cleanup]
        } else {
            vec![]
        },
        answers: vec![],
        actual: prefix["after"].as_u64().unwrap(),
    };
    let c = Seen {
        interpreters: 1,
        initializations: 1,
        invocations: 2,
        cleanup: 1,
        terminal: 1,
        ..Seen::default()
    };
    let finish = json!({"request":checked.request.id,"primary":format!("{:?}",report.primary),
        "secondary":format!("{:?}",report.secondary),"published_observations":0,
        "actual":report.actual,"bound":b.total,"counters":format!("{c:?}")});
    let raw = format!("GQ_SLICE_ROW {}\nGQ_SLICE_FINISH {}\n", prefix, finish).into_bytes();
    std::fs::write(fixture.output.join("FIXTURE.json"),serde_json::to_vec_pretty(&json!({
        "claim":"SYNTHETIC_ONLY_POST_DECODE_RECEIPT_FIXTURE",
        "description":"simulated Report/counters and FINISH; native successful prefix copied; no native receipt fault induced",
        "prefix_source":"../success/raw/records.jsonl","secondary":report.secondary.iter().map(|r|r.to_string()).collect::<Vec<_>>()
    })).unwrap()).unwrap();
    let end = raw.len() as u64;
    let (records, incident) = batch_ledger(
        &mut fixture,
        "baseline",
        base,
        &mut pending,
        &Value::Null,
        link_trace,
        BatchObserved {
            checked: &checked,
            report: &report,
            c: &c,
            each: b.each,
            total: b.total,
            raw,
            start: 0,
            end,
            synthetic: true,
        },
    );
    assert!(incident);
    assert_eq!(records.len(), 3);
    for row in &records {
        assert_eq!(row["actual"]["published"], false);
    }
    let fault = &records[1]["actual"];
    assert_eq!(fault["reason"], "Cleanup");
    assert_eq!(
        fault["secondary"],
        json!(report.secondary.iter().map(|r| r.to_string()).collect::<Vec<_>>())
    );
    assert_eq!(fault["executed"], true);
    assert_eq!(fault["cleanup"], "FAIL");
    for stage in ["invocation", "decode"] {
        assert!(
            fault["stages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["stage"] == stage && x["outcome"] == "PASS")
        );
    }
    assert_eq!(records[2]["actual"]["status"], "NOT_RUN");
    assert_eq!(records[2]["actual"]["counters"]["invocations"], 0);
}

fn run_rows_control(
    cap: &mut Capture,
    kind: &str,
    base: &Submission,
    rows: &[Value],
    hashes: &Value,
    control: Control,
) -> Vec<Value> {
    let mut records = Vec::new();
    let mut module = None;
    let mut shared = Seen::default();
    let mut shared_trace = Vec::new();
    let mut blocked: Option<String> = None;
    let batch_path = format!(
        "raw/batches/{}-{}.json",
        kind,
        rows[0]["_line_sha256"].as_str().unwrap()
    );
    let destination = cap.output.join(&batch_path);
    std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
    for e in rows {
        if let Some(cause) = &blocked {
            records.push(cap.record(
                kind,
                e,
                hashes,
                json!({"status":"NOT_RUN","not_run_reason":cause,
                "batch_ref":batch_path,"counters":counts(&Seen::default()),"stages":[],
                "linked":false,"executed":false,"published":false,"cleanup":"NOT_RUN","terminal":"NOT_RUN"}),
            ));
            continue;
        }
        cap.begin(kind, e);
        let s = row_submission(base, e);
        let mut admission = Seen::default();
        let mut trace = Vec::new();
        let checked = match prelink(&s, &Funding::ample(1), &mut admission, &mut trace) {
            Ok(a) => a,
            Err(error) => {
                records.push(cap.record(kind, e, hashes, refuse(error, &mut trace, &admission)));
                continue;
            }
        };
        if module.is_none() {
            cap.buffer(base);
            match stage(&mut shared_trace, "link", r5::linked(base, &checked, &mut shared)) {
                Ok(m) => module = Some(m),
                Err(error) => {
                    trace.extend(shared_trace.clone());
                    let mut r = refuse(error, &mut trace, &admission);
                    r["batch_ref"] = json!(batch_path);
                    r["linked"] = json!(shared.links > 0);
                    blocked = Some(format!("prior row {} failed at link", e["_line_sha256"]));
                    records.push(cap.record(kind, e, hashes, r));
                    continue;
                }
            }
        }
        trace.extend(shared_trace.clone());
        let b = match stage(
            &mut trace,
            "LIR-account",
            runtime::bound(module.as_ref().unwrap(), &checked),
        ) {
            Ok(b) => b,
            Err(error) => {
                let mut r = refuse(error, &mut trace, &admission);
                r["batch_ref"] = json!(batch_path);
                r["linked"] = json!(true);
                blocked = Some(format!("prior row {} failed at LIR account", e["_line_sha256"]));
                records.push(cap.record(kind, e, hashes, r));
                continue;
            }
        };
        // Preserve the original caller capacity predicate; each execution uses one row.
        let capacity = ((5_000_000 - b.init) / b.each.max(1)).min(128) as usize;
        assert!(capacity > 0);
        let funding = Funding {
            init: b.init,
            each: vec![b.each],
            total: b.total,
            ..Funding::ample(1)
        };
        let mut c = Seen::default();
        let report = execution(module.as_ref().unwrap(), &checked, &funding, &b, &mut c, control);
        let mut actual = runtime_record(base, &checked, b.total, &report, &c, trace);
        actual["batch_ref"] = json!(batch_path);
        if actual["status"] != "RESULT" {
            blocked = Some(format!(
                "prior row {} has execution/lifecycle incident; no later row attempted",
                e["_line_sha256"]
            ));
        }
        records.push(cap.record(kind, e, hashes, actual));
    }
    std::fs::write(
        destination,
        serde_json::to_vec_pretty(&json!({"claim":"SOURCE","counter_scope":"shared batch only",
        "shared_counters":counts(&shared),"shared_stages":shared_trace,"scheduled_rows":rows.len(),"blocked":blocked}))
        .unwrap(),
    )
    .unwrap();
    records
}

fn capture_lifecycle_regression(cap: &Capture, inputs: &Inputs) {
    let rows = cap.table("EXPECTED_BASELINES.jsonl");
    let first = rows.iter().find(|e| e["expected_rule"] == "EXECUTE_EXACT").unwrap();
    let mut selected: Vec<Value> = rows
        .iter()
        .filter(|e| e["base_case"] == first["base_case"] && e["expected_rule"] == "EXECUTE_EXACT")
        .take(3)
        .cloned()
        .collect();
    assert_eq!(selected.len(), 3);
    for e in &mut selected {
        e["_invocation"] = json!(String::from_utf8(canonical(&e["invocation"])).unwrap());
    }
    let base = base_submission(inputs, first["base_case"].as_str().unwrap());
    let root = cap.output.join("lifecycle-regression");
    std::fs::create_dir_all(root.join("raw/buffers")).unwrap();
    let raw = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("raw/records.jsonl"))
        .unwrap();
    let mut synthetic = Capture {
        input: cap.input.clone(),
        output: root,
        binding: cap.binding.clone(),
        raw,
    };
    let result = run_rows_control(
        &mut synthetic,
        "baseline",
        &base,
        &selected,
        &Value::Null,
        Control {
            meter_stop: true,
            bad_cleanup: true,
            early_terminal: true,
            ..Control::default()
        },
    );
    assert_eq!(result[0]["actual"]["reason"], "RuntimeMeter");
    assert_eq!(result[0]["actual"]["cleanup"], "FAIL");
    assert_eq!(result[0]["actual"]["terminal"], "FAIL");
    assert_eq!(result[0]["actual"]["counters"]["invocations"], 1);
    for row in &result[1..] {
        assert_eq!(row["actual"]["status"], "NOT_RUN");
        assert_eq!(row["actual"]["executed"], false);
    }
    // Report fixtures exercise the same ledger adapter without claiming native events.
    let submitted = row_submission(&base, &selected[0]);
    let checked = prelink(&submitted, &Funding::ample(1), &mut Seen::default(), &mut Vec::new()).unwrap();
    let mut fixtures = Vec::new();
    for (label, primary, initialized, executed, cleanup, terminal) in [
        ("init-funding", Refusal::InitFunding, 0, 0, 0, 0),
        ("invocation-funding", Refusal::InvocationFunding, 1, 0, 1, 1),
        ("decode", Refusal::InvalidResult, 1, 1, 1, 1),
        ("cleanup", Refusal::Cleanup, 1, 1, 1, 1),
        ("terminal", Refusal::Terminal, 1, 1, 1, 1),
        ("unknown-infrastructure", Refusal::Infrastructure, 1, 1, 1, 1),
    ] {
        let mut seen = Seen::default();
        seen.initializations = initialized;
        seen.invocations = executed;
        seen.cleanup = cleanup;
        seen.terminal = terminal;
        let report = Report {
            primary: Some(primary),
            secondary: vec![],
            answers: vec![],
            actual: 0,
        };
        fixtures.push(
            json!({"claim":"SYNTHETIC_ONLY Report fixture; no corresponding native execution", "case":label,
            "actual":runtime_record(&base,&checked,0,&report,&seen,Vec::new())}),
        );
    }
    std::fs::write(
        synthetic.output.join("raw/synthetic-reports.json"),
        serde_json::to_vec_pretty(&fixtures).unwrap(),
    )
    .unwrap();
}

fn capture_integer_regression(output: &std::path::Path) {
    let root = output.join("integer-regression");
    let name = "INTEGER_REGRESSION.jsonl";
    let bytes = std::fs::read(root.join("input").join(name)).unwrap();
    let raw = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("raw.jsonl"))
        .unwrap();
    let mut capture = Capture {
        input: root.join("input"),
        output: root,
        binding: json!({"files":{"INTEGER_REGRESSION.jsonl":{"bytes":bytes.len(),"sha256":digest(&bytes)}}}),
        raw,
    };
    let rows = capture.table(name);
    assert_eq!(rows.len(), 2);
    for (row, wanted) in rows.iter().zip([-(1_i128 << 63) - 1, 1_i128 << 64]) {
        let digits = row["semantic"].as_str().unwrap();
        assert_eq!(digits.parse::<i128>().unwrap(), wanted);
        assert_eq!(digits, wanted.to_string());
        capture.record("request", row, &Value::Null, json!({"decimal":digits}));
    }
}

#[test]
#[ignore = "frozen H protocol and v5 inputs, Python schema adapter, both shared slots; author or independently locked run only"]
fn gq_r8_frozen_n05_protocol_capture() {
    let image = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let binding: Value = serde_json::from_str(include_str!("n05_binding.json")).unwrap();
    let adapter = image.join("tools/codex/gq_n05.py");
    assert_eq!(
        digest(&std::fs::read(&adapter).unwrap()),
        binding["adapter_sha256"].as_str().unwrap()
    );
    let input = PathBuf::from(std::env::var("GQ_N05_INPUT_DIR").unwrap());
    let output = PathBuf::from(std::env::var("GQ_N05_OUTPUT_DIR").unwrap());
    let python = std::env::var("GQ_N05_PYTHON").unwrap();
    #[allow(unexpected_cfgs)]
    const M2: bool = cfg!(loom_c4_m2_link);
    let config = if M2 { "loom_c4_m2_link" } else { "plain" };
    let call = |mode: &str| {
        std::process::Command::new(&python)
            .args(["-B", "-X", "utf8"])
            .arg(&adapter)
            .arg(mode)
            .arg(&input)
            .arg(&output)
            .arg(&image)
            .arg(config)
            .env("GQ_N05_CURRENT_EXECUTABLE", std::env::current_exe().unwrap())
            .status()
            .unwrap()
    };
    assert!(call("preflight").success());
    capture_integer_regression(&output);
    assert!(
        call("capture-regression").success(),
        "exact integer capture/finalization regression"
    );
    let raw = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join("raw/records.jsonl"))
        .unwrap();
    let mut cap = Capture {
        input: input.clone(),
        output: output.clone(),
        binding,
        raw,
    };
    let inputs = Inputs::open();
    r5::identities(&cap, &inputs);
    capture_lifecycle_regression(&cap, &inputs);
    capture_batch_regression(&cap, &inputs);
    assert!(
        call("row-regression").success(),
        "ordered per-row lifecycle regressions"
    );
    let old: Vec<Value> = std::str::from_utf8(&inputs.files["PANEL.jsonl"])
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let requests = cap.table("EXPECTED_REQUESTS.jsonl");
    let invocations = cap.table("EXPECTED_INVOCATIONS.jsonl");
    for req in requests {
        let p = old.iter().find(|p| p["request_id"] == req["request_id"]).unwrap();
        let base = inputs.submission(p);
        let constructor = &inputs.files[&format!("{}/constructor.json", p["emission_path"].as_str().unwrap())];
        let hashes = input_hashes(&base, constructor);
        let mut rows: Vec<Value> = invocations
            .iter()
            .filter(|e| e["request_id"] == req["request_id"])
            .cloned()
            .collect();
        for e in &mut rows {
            let row = p["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["invocation_id"] == e["invocation_id"])
                .unwrap();
            assert_eq!(
                digest(row["invocation"].as_str().unwrap().as_bytes()),
                e["invocation_id"].as_str().unwrap()
            );
            e["_invocation"] = row["invocation"].clone();
        }
        let canary = rows
            .iter()
            .find(|r| r["expected_rule"] == "EXECUTE_EXACT")
            .unwrap_or(&rows[0]);
        let s = row_submission(&base, canary);
        let mut c = Seen::default();
        let mut t = Vec::new();
        cap.begin("request", &req);
        let actual = match prelink(&s, &Funding::ample(1), &mut c, &mut t) {
            Ok(_) => {
                json!({"status":"ADMITTED","stages":t,"counters":counts(&c),"canary_invocation":canary["_invocation"]})
            }
            Err(e) => refuse(e, &mut t, &c),
        };
        cap.record("request", &req, &hashes, actual);
        run_rows(&mut cap, "invocation", &base, &rows, &hashes);
    }
    let baselines = cap.table("EXPECTED_BASELINES.jsonl");
    let mut begin = 0;
    while begin < baselines.len() {
        let name = baselines[begin]["base_case"].as_str().unwrap().to_owned();
        let mut end = begin + 1;
        while end < baselines.len() && baselines[end]["base_case"] == name {
            end += 1;
        }
        let base = base_submission(&inputs, &name);
        let constructor = load(
            &PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap()),
            &format!("emitted/{name}.constructor.json"),
        )
        .unwrap();
        let hashes = input_hashes(&base, &constructor);
        let mut rows: Vec<Value> = baselines[begin..end].to_vec();
        for e in &mut rows {
            e["_invocation"] = json!(String::from_utf8(canonical(&e["invocation"])).unwrap());
        }
        run_rows(&mut cap, "baseline", &base, &rows, &hashes);
        begin = end;
    }
    for mut e in cap.table("EXPECTED_MUTATIONS.jsonl") {
        let mut base = base_submission(&inputs, e["base_case"].as_str().unwrap());
        let mut bytes = std::collections::BTreeMap::new();
        let id = e["mutant_id"].as_str().unwrap();
        assert!(id.bytes().all(|b| b.is_ascii_alphanumeric()));
        let dir = cap.output.join("raw/mutants").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, pin) in e["effective_files"].as_object().unwrap() {
            let raw = cap.bytes(&format!("mutation-inputs/{}", pin["path"].as_str().unwrap()));
            assert_eq!(digest(&raw), pin["sha256"].as_str().unwrap());
            assert_eq!(raw.len() as u64, pin["bytes"].as_str().unwrap().parse::<u64>().unwrap());
            std::fs::write(dir.join(name), &raw).unwrap();
            bytes.insert(name.clone(), raw);
        }
        base.request = bytes["request.json"].clone();
        base.constants = bytes["constants.json"].clone();
        base.source = String::from_utf8(bytes["loom"].clone()).unwrap();
        base.emission_bytes = bytes["emission.json"].clone();
        base.emission = serde_json::from_slice(&base.emission_bytes).unwrap();
        base.association = bytes["request-association.json"].clone();
        base.constructor = serde_json::from_slice(&bytes["constructor.json"]).unwrap();
        let hashes = input_hashes(&base, &bytes["constructor.json"]);
        e["_invocation"] = json!(String::from_utf8(canonical(&e["mutant_invocation"])).unwrap());
        run_rows(&mut cap, "mutation", &base, &[e], &hashes);
    }
    let decoders = cap.table("EXPECTED_DECODERS.jsonl");
    for e in decoders {
        cap.begin("decoder", &e);
        let base = base_submission(&inputs, e["base_case"].as_str().unwrap());
        let constructor = load(
            &PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap()),
            &format!("emitted/{}.constructor.json", base.case.case),
        )
        .unwrap();
        let hashes = input_hashes(&base, &constructor);
        let positive = cap
            .table("EXPECTED_DECODERS.jsonl")
            .into_iter()
            .find(|d| d["correct_decoder"] == "Failed")
            .unwrap();
        let witness = baselines
            .iter()
            .find(|b| {
                b["base_case"] == e["base_case"]
                    && b["expected_triple"] == positive["input_triple"]
                    && b["invocation"][4][1] == positive["original_K"]
            })
            .unwrap();
        let mut invocation = witness["invocation"].clone();
        invocation[4][1] = e["original_K"].clone();
        let mut row = e.clone();
        row["_invocation"] = json!(String::from_utf8(canonical(&invocation)).unwrap());
        let s = row_submission(&base, &row);
        let mut c = Seen::default();
        let mut t = Vec::new();
        match prelink(&s, &Funding::ample(1), &mut c, &mut t) {
            Err(error) => {
                cap.record("decoder", &e, &hashes, refuse(error, &mut t, &c));
            }
            Ok(checked) => {
                let k = checked.invocations[0].original_k;
                if e["correct_decoder"] == "Failed" {
                    let result = run_rows(&mut cap, "decoder-source", &base, &[row], &hashes);
                    cap.record("decoder",&e,&hashes,json!({"context_K":k,"context":checked.invocations[0].identity(),"injected":false,"native":result[0]["actual"]}));
                } else {
                    let v = &e["input_triple"];
                    let lanes = [
                        integer(&v[0]).unwrap(),
                        integer(&v[1][0]).unwrap(),
                        integer(&v[1][1]).unwrap(),
                    ];
                    let actual = match decode_report(&lanes, k, checked.model != Model::Wrapping) {
                        Ok(Diagnostic::Failed(..)) => "Failed",
                        Ok(_) => "OTHER",
                        Err(ref error) if error.downcast_ref::<Refusal>() == Some(&Refusal::InvalidResult) => {
                            "InvalidResult"
                        }
                        Err(_) => "OTHER",
                    };
                    cap.record("decoder",&e,&hashes,json!({"context_K":k,"context":checked.invocations[0].identity(),"injected":true,"actual_decoder_result":actual,"stages":t,"counters":counts(&c),"input_triple":v}));
                }
            }
        }
    }
    drop(cap);
    assert!(
        call("finalize").success(),
        "schema/coverage/self-check failure; preserve all raw records"
    );
}
