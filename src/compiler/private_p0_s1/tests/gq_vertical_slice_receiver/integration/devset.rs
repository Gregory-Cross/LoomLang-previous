//! F0147: frozen external data, unchanged R3 receiver calls, all outcomes retained.
//! This adapter binds inputs and reports observations; it grants no acceptance.
use super::*;

struct Inputs {
    files: BTreeMap<String, Vec<u8>>,
}
impl Inputs {
    fn open() -> Self {
        let root = PathBuf::from(std::env::var("GQ_DEVSET_INPUT_DIR").unwrap());
        let binding = std::fs::read(root.join("INPUT_BINDINGS.json")).unwrap();
        let pin: Value = serde_json::from_str(include_str!("devset_binding.json")).unwrap();
        assert_eq!(digest(&binding), pin["sha256"].as_str().unwrap());
        let manifest: Value = serde_json::from_slice(&binding).unwrap();
        let mut files = BTreeMap::new();
        for (rel, identity) in manifest["files"].as_object().unwrap() {
            assert!(!rel.contains('\\') && !rel.split('/').any(|x| x == ".." || x.is_empty()));
            let path = root.join(rel);
            let st = std::fs::symlink_metadata(&path).unwrap();
            assert!(st.is_file() && !st.file_type().is_symlink());
            assert_eq!(st.len(), identity["bytes"].as_u64().unwrap());
            let raw = std::fs::read(path).unwrap();
            assert_eq!(digest(&raw), identity["sha256"].as_str().unwrap());
            files.insert(rel.clone(), raw);
        }
        Self { files }
    }
    fn raw(&self, name: &str) -> Vec<u8> {
        self.files[name].clone()
    }
    fn json(&self, name: &str) -> Value {
        serde_json::from_slice(&self.files[name]).unwrap()
    }
    fn evidence(&self, entry: Value, module: &str, checker: &str) -> Evidence {
        Evidence {
            manifest: self.raw("E/EVIDENCE_MANIFEST.json"),
            entry,
            module: self.raw(&format!("E/lean/{module}.lean")),
            run: self.raw("E/evidence/runs/final/RUN.json"),
            checker: self.raw(&format!("E/lean/{checker}.lean")),
        }
    }
    fn submission(&self, panel: &Value) -> Submission {
        let prefix = panel["emission_path"].as_str().unwrap();
        let get = |name| self.raw(&format!("{prefix}/{name}"));
        let emission_bytes = get("emission.json");
        let emission: Value = serde_json::from_slice(&emission_bytes).unwrap();
        let entry = panel["evidence_entry"].clone();
        let evidence = if entry["outcome"] == "ADMITTED" {
            // Select the full, unmodified v4 evidence entry, not its separate
            // classification row. Do not fill fields absent from that entry.
            let manifest = self.json("E/EVIDENCE_MANIFEST.json");
            let matching: Vec<_> = manifest["devset"]["cases"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["request"]["request_id"] == panel["request_id"])
                .collect();
            assert_eq!(matching.len(), 1);
            let evidence_entry = (*matching[0]).clone();
            let module = evidence_entry["instance_module"]["path"]
                .as_str()
                .unwrap()
                .strip_prefix("lean/")
                .unwrap()
                .strip_suffix(".lean")
                .unwrap()
                .to_string();
            let checker = if module.starts_with("DevA2_") {
                "ASigmaChecker2"
            } else {
                "ASigmaChecker"
            };
            Some(self.evidence(evidence_entry, &module, checker))
        } else {
            None
        };
        let implementation_binding = self.json("G/IMPLEMENTATION_BINDING.json");
        Submission {
            case: SliceCase {
                case: format!(
                    "{}_{}",
                    panel["grammar"].as_str().unwrap(),
                    panel["attempt"].as_str().unwrap()
                ),
                kind: panel["model"].as_str().unwrap().into(),
                realization_interval: [String::new(), String::new()],
                rows: Vec::new(),
            },
            request: get("request.json"),
            source: String::from_utf8(get("program.loom")).unwrap(),
            constants: get("constants.json"),
            association: get("request-association.json"),
            constructor: serde_json::from_slice(&get("constructor.json")).unwrap(),
            implementation: implementation_binding["implementation_id"].as_str().unwrap().into(),
            implementation_binding,
            target: association::target(&emission),
            emission,
            emission_bytes,
            compiler: COMPILER.into(),
            evidence,
        }
    }
}
fn counters(c: &Seen) -> Value {
    json!({"checks":c.checks,"links":c.links,"interpreters":c.interpreters,"initializations":c.initializations,"invocations":c.invocations,"cleanup":c.cleanup,"terminal":c.terminal})
}
fn finish(trace: &mut Vec<Value>, reason: &str) {
    for name in [
        "request",
        "constants",
        "canonical-source",
        "source-route",
        "target-association",
        "evidence",
        "domain/source-account/funding",
        "link",
        "LIR-account",
        "initialization",
        "invocation",
        "decode",
        "cleanup",
        "terminal",
        "publication",
    ] {
        if !trace.iter().any(|s| s["stage"] == name) {
            trace.push(json!({"stage":name,"outcome":"NOT RUN","reason":reason}));
        }
    }
}
fn refused_event(error: anyhow::Error, trace: &mut Vec<Value>, c: &Seen) -> Value {
    let boundary = trace
        .iter()
        .rev()
        .find(|v| v["outcome"].as_str().unwrap().starts_with("REFUSED"))
        .map(|v| v["stage"].clone())
        .unwrap_or_else(|| json!("domain/source-account/funding"));
    let typed = error.downcast_ref::<Refusal>().map(|r| format!("{r:?}"));
    let reason = error.to_string();
    finish(trace, &format!("prior refusal: {reason}"));
    json!({"status":"REFUSED","boundary":boundary,"reason":reason,"refusal_enum":typed,"wire_error":typed.is_none(),"stages":trace,"counters":counters(c),"triple":null,"observation":null,"H_comparison":"NOT RUN: receiver refused","B_comparison":"NOT RUN: receiver refused"})
}
fn annotation(value: &Value) -> Value {
    match value[0].as_str() {
        Some("bool") => json!(["bool01", value[1]]),
        Some("product") => json!(["pair", annotation(&value[1]), annotation(&value[2])]),
        Some("some") if value[1].is_array() => json!(["some", ["pair", value[1][0], value[1][1]]]),
        _ => value.clone(),
    }
}
fn one(s: &Submission, execute: bool) -> Value {
    let mut c = Seen::default();
    let mut trace = Vec::new();
    let f = Funding::ample(1);
    let a = match prelink_traced(s, &f, &mut c, &mut trace) {
        Ok(a) => a,
        Err(e) => return refused_event(e, &mut trace, &c),
    };
    trace.push(json!({"stage":"domain/source-account/funding","outcome":"PASS"}));
    if !execute {
        return json!({"status":"UNEXPECTED_ADMISSION","boundary":"prelink","reason":"E predicted refusal; execution prohibited","stages":trace,"counters":counters(&c)});
    }
    let m = match stage(&mut trace, "link", linked(s, &a, &mut c)) {
        Ok(m) => m,
        Err(e) => return refused_event(e, &mut trace, &c),
    };
    let b = match stage(&mut trace, "LIR-account", bound(&m, &a)) {
        Ok(b) => b,
        Err(e) => return refused_event(e, &mut trace, &c),
    };
    let funded = Funding {
        init: b.init,
        each: vec![b.each],
        total: b.total,
        ..f
    };
    let report = execution(&m, &a, &funded, &b, &mut c, Control::default());
    if let Some(primary) = report.primary {
        return json!({"status":"REFUSED","boundary":"execution/lifecycle","reason":primary.to_string(),"secondary":format!("{:?}",report.secondary),"stages":trace,"counters":counters(&c),"triple":null,"observation":null,"H_comparison":"NOT RUN: receiver refused","B_comparison":"NOT RUN: receiver refused"});
    }
    assert!(report.secondary.is_empty());
    assert_eq!(report.answers.len(), 1);
    let triple = match report.answers[0] {
        Diagnostic::Complete(x) => json!(["0", x.to_string(), "0"]),
        Diagnostic::Failed(j, x) => json!(["1", j.to_string(), x.to_string()]),
    };
    json!({"status":"RESULT","boundary":"publication","triple":triple,"observation":annotation(&a.request.observer.observe(&report.answers[0])),"stages":trace,"counters":counters(&c),"actual_steps":report.actual})
}
fn with_invocation(s: &Submission, raw: &str) -> Submission {
    let mut s = s.clone();
    // This legacy fixture field is unused by admission and execution. Expected
    // diagnostics remain separate and never enter the receiver decision.
    s.case.rows = vec![SliceRow {
        invocation: raw.into(),
        diagnostic: [0, 0, 0],
    }];
    s
}
fn emit(kind: &str, event: Value) {
    println!("GQ_R4_{kind} {event}");
}

#[test]
#[ignore = "needs GQ_DEVSET_INPUT_DIR, GQ_INPUT_DIR and GQ_RECEIVER_DIR: frozen H nonauthor panel and unchanged R3 inputs"]
fn gq_r4_nonauthor_devset_and_g64_comparisons() {
    let inputs = Inputs::open();
    let panel: Vec<Value> = std::str::from_utf8(&inputs.files["PANEL.jsonl"])
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(panel.len(), 872);
    let mut requests = 0;
    let mut invocations = 0;
    let mut admitted_rows = 0;
    for p in &panel {
        let s = inputs.submission(p);
        assert_eq!(digest(&s.request), p["request_id"].as_str().unwrap());
        let admitted = p["evidence_entry"]["outcome"] == "ADMITTED";
        let rows = p["rows"].as_array().unwrap();
        let shared = if admitted {
            None
        } else {
            let result = one(&with_invocation(&s, rows[0]["invocation"].as_str().unwrap()), false);
            assert_eq!(result["counters"]["links"], 0);
            assert_eq!(result["counters"]["invocations"], 0);
            Some(result)
        };
        let mut first = None;
        for row in rows {
            let mut result = shared
                .clone()
                .unwrap_or_else(|| one(&with_invocation(&s, row["invocation"].as_str().unwrap()), true));
            if result["status"] == "RESULT" {
                let observed = json!({"triple":result["triple"],"observation":result["observation"]});
                result["H_comparison"] = json!(if observed == row["H"] { "MATCH" } else { "MISMATCH" });
                result["B_comparison"] = json!({"explicit":if observed==row["B"]["explicit"] {"MATCH"} else {"MISMATCH"},"compressed":if observed==row["B"]["compressed"] {"MATCH"} else {"MISMATCH"}});
            }
            let expected_reason = p["evidence_entry"]["reason"].as_str().unwrap();
            let predicted_match = match expected_reason {
                "parse/scope" => result["boundary"] == "request" && result["reason"] == "ObserverScope",
                "parse/observer" => result["boundary"] == "request" && result["reason"] == "UnsupportedObserver",
                _ => false,
            };
            result["request_id"] = p["request_id"].clone();
            result["invocation_id"] = row["invocation_id"].clone();
            result["grammar"] = p["grammar"].clone();
            result["model"] = p["model"].clone();
            result["observer_id"] = p["observer_id"].clone();
            result["E_classification"] = p["evidence_entry"].clone();
            result["E_prediction_confirmed"] = if admitted { Value::Null } else { json!(predicted_match) };
            result["shared_request_prelink"] = json!(!admitted);
            result["H_expected"] = row["H"].clone();
            result["B_expected"] = row["B"].clone();
            if first.is_none() {
                first = Some(result.clone());
            }
            emit("ROW", result);
            invocations += 1;
            admitted_rows += usize::from(admitted);
        }
        emit(
            "REQUEST",
            json!({"request_id":p["request_id"],"grammar":p["grammar"],"model":p["model"],"observer_id":p["observer_id"],"rows":rows.len(),"E_classification":p["evidence_entry"],"actual":first.unwrap()}),
        );
        requests += 1;
    }
    assert_eq!(requests, 872);
    assert_eq!(invocations, 19640);
    assert_eq!(admitted_rows, 4440);
    emit(
        "TOTAL",
        json!({"requests":requests,"rows":invocations,"E_admitted_rows":admitted_rows,"E_other_rows":invocations-admitted_rows}),
    );

    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap());
    let mut case = cases().into_iter().find(|c| c.kind == "checked").unwrap();
    case.case = "g64_checked-i64".into();
    let request = load(&root, "emitted/g64_checked-i64.request.json").unwrap();
    let inv = String::from_utf8(canonical(&json!([
        "gq-invocation",
        "1",
        digest(&request),
        "0",
        ["k", "0"]
    ])))
    .unwrap();
    case.rows = vec![SliceRow {
        invocation: inv,
        diagnostic: [0, 0, 0],
    }];
    let mut base = submission(case).unwrap();
    let manifest = inputs.json("E/EVIDENCE_MANIFEST.json");
    let entries: Vec<_> = manifest["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["case"] == "g64_checked-i64")
        .collect();
    assert_eq!(entries.len(), 1);
    base.evidence = Some(inputs.evidence(entries[0].clone(), "Gen_g64_checked_i64", "ASigmaChecker"));
    base.target = entries[0]["target"].clone();
    let baseline = one(&base, true);
    let base_ok = baseline["status"] == "RESULT" && baseline["triple"] == json!(["0", "0", "0"]);
    emit(
        "G64_BASE",
        json!({"result":baseline,"baseline_ok":base_ok,"exact_v4_entry":true}),
    );
    let index: Value = serde_json::from_slice(&load(&root, "H_SUITE/MUTANT_INDEX.json").unwrap()).unwrap();
    let mut count = 0;
    for mutant in index["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["base_case"] == "g64_checked-i64")
    {
        let id = mutant["mutant_id"].as_str().unwrap();
        let mut s = base.clone();
        let get = |ext| load(&root, &format!("mutant-workspaces/{id}/g64_checked-i64.{ext}")).unwrap();
        s.request = get("request.json");
        s.source = String::from_utf8(get("loom")).unwrap();
        s.constants = get("constants.json");
        s.emission_bytes = get("emission.json");
        s.emission = serde_json::from_slice(&s.emission_bytes).unwrap();
        s.association = get("request-association.json");
        s.constructor = serde_json::from_slice(&get("constructor.json")).unwrap();
        if let Some(path) = mutant["witness_file"]["path"].as_str() {
            s.case.rows[0].invocation = String::from_utf8(load(&root, &format!("H_SUITE/{path}")).unwrap()).unwrap();
        }
        // A failed unchanged baseline makes the paired comparison inconclusive.
        // Still retain the mutant's actual prelink outcome; never force entry.
        let result = one(&s, false);
        let disposition = if !base_ok {
            "INCONCLUSIVE: unchanged baseline refused"
        } else if result["status"] == "REFUSED" {
            "DETECTED"
        } else {
            "SURVIVOR: admission passed; semantic comparison NOT RUN"
        };
        emit(
            "G64_MUTANT",
            json!({"mutant_id":id,"class":mutant["class"],"equivalent_control":mutant["equivalent_control"],"disposition":disposition,"actual":result,"baseline":baseline,"suite_rule":"unavailable or failing unchanged baseline makes comparison INCONCLUSIVE"}),
        );
        count += 1;
    }
    assert_eq!(count, 12);
}
