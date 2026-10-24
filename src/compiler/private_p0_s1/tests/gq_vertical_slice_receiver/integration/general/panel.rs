//! Frozen provider panel; every invocation and failed stage stays in the ledger.
use super::*;
struct Inputs {
    files: BTreeMap<String, Vec<u8>>,
    manifest: Value,
}
impl Inputs {
    fn open() -> Self {
        let root = PathBuf::from(std::env::var("GQ_GENERAL_INPUT_DIR").unwrap());
        let raw = std::fs::read(root.join("INPUT_BINDINGS.json")).unwrap();
        let pin: Value = serde_json::from_str(include_str!("input_binding.json")).unwrap();
        assert_eq!(digest(&raw), pin["sha256"].as_str().unwrap());
        let binding: Value = serde_json::from_slice(&raw).unwrap();
        let mut files = BTreeMap::new();
        for (rel, pin) in binding["files"].as_object().unwrap() {
            assert!(!rel.contains('\\') && !rel.split('/').any(|p| p == ".." || p.is_empty()));
            let path = root.join(rel);
            let st = std::fs::symlink_metadata(&path).unwrap();
            assert!(st.is_file() && !st.file_type().is_symlink());
            assert_eq!(st.len(), pin["bytes"].as_u64().unwrap());
            let raw = std::fs::read(path).unwrap();
            assert_eq!(digest(&raw), pin["sha256"].as_str().unwrap());
            files.insert(rel.clone(), raw);
        }
        let manifest = serde_json::from_slice(&files["E/EVIDENCE_MANIFEST.json"]).unwrap();
        Self { files, manifest }
    }
    fn raw(&self, p: &str) -> Vec<u8> {
        self.files[p].clone()
    }
    fn json(&self, p: &str) -> Value {
        serde_json::from_slice(&self.files[p]).unwrap()
    }
    fn evidence(&self, entry: Value) -> Evidence {
        let reg = registry();
        let run = reg["runs"][entry["run_evidence"]["run_json_sha256"].as_str().unwrap()]["path"]
            .as_str()
            .unwrap()
            .to_string();
        let module = entry["instance_module"]["path"].as_str().unwrap();
        let checker = entry["checker"]["module"].as_str().unwrap();
        Evidence {
            manifest: self.raw("E/EVIDENCE_MANIFEST.json"),
            module: self.raw(&format!("E/{module}")),
            run: self.raw(&run),
            checker: self.raw(&format!("E/{checker}")),
            entry,
        }
    }
    fn submission(&self, p: &Value) -> Submission {
        let prefix = p["emission_path"].as_str().unwrap();
        let get = |name| self.raw(&format!("{prefix}/{name}"));
        let emission_bytes = get("emission.json");
        let emission: Value = serde_json::from_slice(&emission_bytes).unwrap();
        let implementation_binding = self.json("G/IMPLEMENTATION_BINDING.json");
        let entries = self.manifest["devset"]["cases"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["request"]["request_id"] == p["request_id"])
            .collect::<Vec<_>>();
        assert!(entries.len() <= 1);
        let evidence = entries.first().map(|e| self.evidence((**e).clone()));
        Submission {
            case: SliceCase {
                case: format!("{}_{}", p["grammar"].as_str().unwrap(), p["attempt"].as_str().unwrap()),
                kind: p["model"].as_str().unwrap().into(),
                realization_interval: [String::new(), String::new()],
                rows: vec![],
            },
            request: get("request.json"),
            source: String::from_utf8(get("program.loom")).unwrap(),
            constants: get("constants.json"),
            emission,
            emission_bytes,
            association: get("request-association.json"),
            constructor: serde_json::from_slice(&get("constructor.json")).unwrap(),
            target: association::target(&serde_json::from_slice(&get("emission.json")).unwrap()),
            compiler: COMPILER.into(),
            implementation: implementation_binding["implementation_id"].as_str().unwrap().into(),
            implementation_binding,
            evidence,
        }
    }
}
fn counts(c: &Seen) -> Value {
    json!({"checks":c.checks,"links":c.links,"interpreters":c.interpreters,"initializations":c.initializations,"invocations":c.invocations,"cleanup":c.cleanup,"terminal":c.terminal})
}
fn emit(kind: &str, value: Value) {
    println!("GQ_R5_{kind} {value}");
}
fn finish(trace: &mut Vec<Value>, reason: &str) {
    for name in [
        "request",
        "evidence-revision",
        "normalization/constants",
        "canonical-source",
        "target-association",
        "evidence",
        "invocation/domain",
        "source-account",
        "link",
        "LIR-account",
        "initialization",
        "invocation",
        "decode",
        "cleanup",
        "terminal",
        "publication",
    ] {
        if !trace.iter().any(|v| v["stage"] == name) {
            trace.push(json!({"stage":name,"outcome":"NOT RUN","reason":reason}));
        }
    }
}
fn refusal(error: anyhow::Error, trace: &mut Vec<Value>, seen: &Seen) -> Value {
    let typed = if let Some(e) = error.downcast_ref::<Refusal>() {
        e.to_string()
    } else if let Some(e) = error.downcast_ref::<ParseRefusal>() {
        e.to_string()
    } else {
        Refusal::Infrastructure.to_string()
    };
    let boundary = trace
        .iter()
        .rev()
        .find(|s| s["outcome"].as_str().unwrap().starts_with("REFUSED"))
        .map(|s| s["stage"].clone())
        .unwrap_or_else(|| json!("infrastructure"));
    finish(trace, &format!("prior refusal: {typed}"));
    json!({"status":"REFUSED","reason":typed,"raw_cause":error.to_string(),"boundary":boundary,"stages":trace,"counters":counts(seen),"triple":null,"observation":null,"H_comparison":"NOT RUN: refusal","B_comparison":"NOT RUN: refusal"})
}
fn with_row(base: &Submission, row: &Value) -> Submission {
    let mut s = base.clone();
    s.case.rows = vec![SliceRow {
        invocation: row["invocation"].as_str().unwrap().into(),
        diagnostic: [0, 0, 0],
    }];
    s
}
fn rejoin_entry(s: &mut Submission) {
    let e = s.evidence.as_mut().unwrap();
    let mut m: Value = serde_json::from_slice(&e.manifest).unwrap();
    let rid = e.entry["request"]["request_id"].clone();
    for list in [m["cases"].as_array_mut().unwrap()] {
        for x in list {
            if x["request"]["request_id"] == rid {
                *x = e.entry.clone();
            }
        }
    }
    if let Some(list) = m["devset"]["cases"].as_array_mut() {
        for x in list {
            if x["request"]["request_id"] == rid {
                *x = e.entry.clone();
            }
        }
    }
    e.manifest = serde_json::to_vec(&m).unwrap();
}
fn annotation(value: &Value) -> Value {
    match value[0].as_str() {
        Some("bool") => json!(["bool01", value[1]]),
        Some("product") => json!(["pair", annotation(&value[1]), annotation(&value[2])]),
        Some("some") if value[1].is_array() => json!(["some", ["pair", value[1][0], value[1][1]]]),
        _ => value.clone(),
    }
}
fn diagnostic(answer: &Diagnostic) -> Value {
    match answer {
        Diagnostic::Complete(x) => json!(["0", x.to_string(), "0"]),
        Diagnostic::Failed(j, x) => json!(["1", j.to_string(), x.to_string()]),
    }
}
fn record(p: &Value, row: &Value, mut result: Value) {
    if result["status"] == "RESULT" {
        let value = json!({"triple":result["triple"],"observation":result["observation"]});
        result["H_comparison"] = json!(if value == row["H"] { "MATCH" } else { "MISMATCH" });
        result["B_comparison"] = json!({"explicit":if value==row["B"]["explicit"]{"MATCH"}else{"MISMATCH"},"compressed":if value==row["B"]["compressed"]{"MATCH"}else{"MISMATCH"}});
    }
    for key in ["grammar", "model", "observer_id", "request_id"] {
        result[key] = p[key].clone();
    }
    result["invocation_id"] = row["invocation_id"].clone();
    result["E_classification"] = p["evidence_entry"].clone();
    result["H_expected"] = row["H"].clone();
    result["B_expected"] = row["B"].clone();
    emit("ROW", result);
}
fn run_request(p: &Value, base: &Submission) {
    let rows = p["rows"].as_array().unwrap();
    let admitted = p["evidence_entry"]["outcome"] == "ADMITTED";
    let mut good: Vec<(Value, Checked)> = Vec::new();
    for row in rows {
        let s = with_row(base, row);
        let mut seen = Seen::default();
        let mut trace = Vec::new();
        match prelink(&s, &Funding::ample(1), &mut seen, &mut trace) {
            Err(e) => record(p, row, refusal(e, &mut trace, &seen)),
            Ok(a) => {
                assert!(admitted, "E-refused input passed general admission");
                good.push((row.clone(), a));
            }
        }
    }
    if good.is_empty() {
        return;
    }
    let mut seen = Seen::default();
    let mut trace = Vec::new();
    let module = match stage(&mut trace, "link", linked(base, &good[0].1, &mut seen)) {
        Ok(m) => m,
        Err(e) => {
            let failure = refusal(e, &mut trace, &seen);
            for (row, _) in good {
                record(p, &row, failure.clone());
            }
            return;
        }
    };
    let single = match stage(&mut trace, "LIR-account", runtime::bound(&module, &good[0].1)) {
        Ok(b) => b,
        Err(e) => {
            let failure = refusal(e, &mut trace, &seen);
            for (row, _) in good {
                record(p, &row, failure.clone());
            }
            return;
        }
    };
    let capacity = ((5_000_000 - single.init) / single.each.max(1)).min(128) as usize;
    assert!(capacity > 0);
    let template = &good[0].1;
    let (request, model, quote, source_id) = (
        template.request.clone(),
        template.model,
        template.quote.clone(),
        template.source_id.clone(),
    );
    let mut pending = good.into_iter();
    let mut batch = 0;
    loop {
        let selected = pending.by_ref().take(capacity).collect::<Vec<_>>();
        if selected.is_empty() {
            break;
        }
        let mut rows = Vec::new();
        let mut contexts = Vec::new();
        for (row, mut a) in selected {
            rows.push(row);
            assert_eq!(a.invocations.len(), 1);
            contexts.push(a.invocations.remove(0));
        }
        let checked = Checked {
            request: request.clone(),
            model,
            quote: quote.clone(),
            source_id: source_id.clone(),
            invocations: contexts,
        };
        let bound = runtime::bound(&module, &checked).unwrap();
        let funding = Funding {
            init: bound.init,
            each: vec![bound.each; rows.len()],
            total: bound.total,
            ..Funding::ample(rows.len())
        };
        let report = execution(&module, &checked, &funding, &bound, &mut seen, Control::default());
        for (i, row) in rows.iter().enumerate() {
            let result = if let Some(reason) = report.primary {
                json!({"status":"REFUSED","reason":reason.to_string(),"boundary":"execution/lifecycle","secondary":format!("{:?}",report.secondary),"H_comparison":"NOT RUN: no published source result","B_comparison":"NOT RUN: no published source result","counters":counts(&seen),"batch":batch})
            } else {
                assert!(report.secondary.is_empty());
                assert_eq!(report.answers.len(), rows.len());
                json!({"status":"RESULT","boundary":"publication","triple":diagnostic(&report.answers[i]),"observation":annotation(&checked.request.observer.observe(&report.answers[i])),"original_K":checked.invocations[i].original_k,"context":checked.invocations[i].identity(),"actual_steps":report.actual,"bound":bound.total,"counters":counts(&seen),"batch":batch})
            };
            record(p, row, result);
        }
        emit(
            "BATCH",
            json!({"request_id":p["request_id"],"batch":batch,"rows":rows.len(),"primary":format!("{:?}",report.primary),"secondary":format!("{:?}",report.secondary),"counters":counts(&seen),"actual":report.actual,"bound":bound.total}),
        );
        batch += 1;
    }
}

#[test]
#[ignore = "needs GQ_GENERAL_INPUT_DIR, GQ_INPUT_DIR and GQ_RECEIVER_DIR: frozen general v5 evidence and H panel"]
fn gq_r5_general_evidence_nonauthor_panel() {
    let inputs = Inputs::open();
    let panel = std::str::from_utf8(&inputs.files["PANEL.jsonl"])
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(panel.len(), 872);
    let old = super::super::submission(cases()[0].clone()).unwrap();
    let mut old_seen = Seen::default();
    super::super::prelink(&old, &Funding::ample(old.case.rows.len()), &mut old_seen)
        .expect("unchanged R3 positive admission");
    emit(
        "PRESERVATION",
        json!({"old_R3_admission":"PASS","old_trust_pins":"unchanged","links":old_seen.links}),
    );
    let mut admitted = 0;
    let mut controls = 0;
    for p in &panel {
        let base = inputs.submission(p);
        if p["evidence_entry"]["outcome"] == "ADMITTED" {
            let rev = revision(&base).unwrap();
            let (r, model) =
                normalized(&base, rev).unwrap_or_else(|e| panic!("{} {} normalization: {e}", p["grammar"], p["model"]));
            canonical::check(&base, &r, model)
                .unwrap_or_else(|e| panic!("{} {} canonical: {e}", p["grammar"], p["model"]));
            evidence(&base, &r, model, rev).unwrap_or_else(|e| panic!("{} {} evidence: {e}", p["grammar"], p["model"]));
            if rev == 2 {
                assert!(normalized(&base, 1).is_err());
            }
            emit(
                "CONTROL",
                json!({"request_id":p["request_id"],"normalization_revision":rev,"exact_constants":true,"canonical_source":true,"literal_request_and_constants":true,"entry_pins_and_kernel_run":true}),
            );
            admitted += 1;
            // Independent barriers: source, constants, request identity, target,
            // module hash, theorem/revision, missing module and run substitution.
            if controls == 0 {
                let row = &p["rows"][0];
                let good = with_row(&base, row);
                let mut extra = good.clone();
                let e = extra.evidence.as_mut().unwrap();
                let mut m: Value = serde_json::from_slice(&e.manifest).unwrap();
                m["unrelated_provenance"] = json!("changed without changing any entry");
                e.manifest = serde_json::to_vec(&m).unwrap();
                prelink(&extra, &Funding::ample(1), &mut Seen::default(), &mut Vec::new())
                    .expect("general path must not pin one whole manifest digest");
                emit(
                    "FORMAT_CONTROL",
                    json!({"changed_unrelated_manifest_bytes":"ADMITTED","all_entry_pins_unchanged":true}),
                );
                for fault in [
                    "source",
                    "constants",
                    "module",
                    "revision",
                    "accepted",
                    "run",
                    "manifest-format",
                    "target",
                    "literal",
                ] {
                    let mut bad = good.clone();
                    match fault {
                        "source" => bad.source.push(' '),
                        "constants" => bad.constants.push(b' '),
                        "module" => bad.evidence.as_mut().unwrap().module.push(b' '),
                        "revision" => bad.evidence.as_mut().unwrap().entry["checker"]["revision"] = json!(3),
                        "accepted" => {
                            bad.evidence.as_mut().unwrap().entry["checker"]["accepted_theorem_line"] =
                                json!("theorem accepted : check2 req consts = true := by decide +kernel")
                        }
                        "run" => bad.evidence.as_mut().unwrap().run.push(b' '),
                        "manifest-format" => {
                            let e = bad.evidence.as_mut().unwrap();
                            let mut m: Value = serde_json::from_slice(&e.manifest).unwrap();
                            m["format"] = json!("unregistered");
                            e.manifest = serde_json::to_vec(&m).unwrap();
                        }
                        "target" => bad.target["profile_id"] = json!("other"),
                        "literal" => {
                            let e = bad.evidence.as_mut().unwrap();
                            let text = String::from_utf8(e.module.clone()).unwrap();
                            e.module = text.replacen(".n 2", ".n 3", 1).into_bytes();
                            e.entry["instance_module"]["sha256"] = json!(digest(&e.module));
                        }
                        _ => unreachable!(),
                    }
                    if matches!(fault, "revision" | "accepted" | "literal") {
                        rejoin_entry(&mut bad);
                    }
                    let mut seen = Seen::default();
                    let mut trace = Vec::new();
                    let error = prelink(&bad, &Funding::ample(1), &mut seen, &mut trace)
                        .err()
                        .expect("negative control admitted");
                    assert_eq!(seen.links, 0);
                    emit(
                        "NEGATIVE",
                        json!({"fault":fault,"actual":refusal(error,&mut trace,&seen)}),
                    );
                    controls += 1;
                }
            }
        }
        run_request(p, &base);
        emit(
            "REQUEST",
            json!({"request_id":p["request_id"],"grammar":p["grammar"],"model":p["model"],"observer_id":p["observer_id"],"E_classification":p["evidence_entry"],"rows":p["rows"].as_array().unwrap().len()}),
        );
    }
    assert_eq!(admitted, 80);
    assert_eq!(controls, 9);
    emit(
        "TOTAL",
        json!({"requests":872,"invocations":19640,"E_admitted_requests":admitted,"negative_controls":controls}),
    );
    g64(&inputs);
}
fn g64(inputs: &Inputs) {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap());
    let panel = inputs.json("G64_PANEL.json");
    let mut case = cases().into_iter().find(|c| c.kind == "checked").unwrap();
    case.case = "g64_checked-i64".into();
    case.rows = vec![];
    let mut base = submission(case).unwrap();
    let entry = inputs.manifest["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["case"] == "g64_checked-i64")
        .unwrap()
        .clone();
    base.evidence = Some(inputs.evidence(entry.clone()));
    base.target = entry["target"].clone();
    // Every distinct supplied witness is first run on the unchanged source and
    // compared with both prebound oracles, not merely a K=0 smoke baseline.
    let fake = json!({"grammar":"g64_checked-i64","model":"checked-i64","observer_id":entry["request"]["observer_id"],"request_id":entry["request"]["request_id"],"evidence_entry":{"outcome":"ADMITTED","reason":"admitted"},"rows":panel["rows"]});
    run_request(&fake, &base);
    let index: Value = serde_json::from_slice(&load(&root, "H_SUITE/MUTANT_INDEX.json").unwrap()).unwrap();
    let mut count = 0;
    for m in index["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["base_case"] == "g64_checked-i64")
    {
        let id = m["mutant_id"].as_str().unwrap();
        let mut s = base.clone();
        let get = |ext| load(&root, &format!("mutant-workspaces/{id}/g64_checked-i64.{ext}")).unwrap();
        s.request = get("request.json");
        s.source = String::from_utf8(get("loom")).unwrap();
        s.constants = get("constants.json");
        s.emission_bytes = get("emission.json");
        s.emission = serde_json::from_slice(&s.emission_bytes).unwrap();
        s.association = get("request-association.json");
        s.constructor = serde_json::from_slice(&get("constructor.json")).unwrap();
        let row = if let Some(path) = m["witness_file"]["path"].as_str() {
            let raw = load(&root, &format!("H_SUITE/{path}")).unwrap();
            json!({"invocation":String::from_utf8(raw).unwrap()})
        } else {
            panel["rows"][0].clone()
        };
        s = with_row(&s, &row);
        let mut seen = Seen::default();
        let mut trace = Vec::new();
        let actual = match prelink(&s, &Funding::ample(1), &mut seen, &mut trace) {
            Ok(_) => json!({"status":"SURVIVOR","boundary":"prelink","counters":counts(&seen)}),
            Err(e) => refusal(e, &mut trace, &seen),
        };
        emit(
            "G64_MUTANT",
            json!({"mutant_id":id,"actual":actual,"baseline_request":entry["request"]["request_id"],"paired_disposition":"Pending exact baseline result joins in report; refusal alone is not yet a detection","H_class":m["class"],"equivalent_control":m["equivalent_control"]}),
        );
        count += 1;
    }
    assert_eq!(count, 12);
}

mod acyclic;

mod n05;
