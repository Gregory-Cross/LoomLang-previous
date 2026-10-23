//! Frozen external challenges run through the same receiver functions as positives.
use super::*;
fn emit(label: &str, value: Value) {
    println!("GQ_R2_{label} {value}");
}
fn finish_trace(trace: &mut Vec<Value>, failure: &str) {
    for name in [
        "request",
        "constants",
        "canonical-source",
        "source-route",
        "target-association",
        "evidence",
        "domain",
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
            trace.push(json!({"stage":name,"outcome":"NOT RUN","reason":format!("prior refusal: {failure}")}));
        }
    }
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_r2_canonical_and_association_controls() {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap());
    let good = submission(cases()[0].clone()).unwrap();
    for name in [
        "increment_literal",
        "skip_displacement",
        "failure_original_index",
        "dispatch_boundary",
    ] {
        let mut bad = good.clone();
        bad.source = String::from_utf8(load(&root, &format!("C_REVIEW/{name}.mutant.loom")).unwrap()).unwrap();
        refused(&bad, &Funding::ample(bad.case.rows.len()), Refusal::CanonicalSource);
        emit(
            "C_MUTANT",
            json!({"name":name,"source":digest(bad.source.as_bytes()),"first_failure":"CanonicalSource","links":0}),
        );
    }
    for field in [
        "profile_id",
        "interpretation_id",
        "corpus_id",
        "source_format",
        "implementation_id",
        "implementation_association_id",
        "request_association_id",
    ] {
        let mut bad = good.clone();
        bad.emission[field] = json!("obsolete-or-other");
        refused(&bad, &Funding::ample(bad.case.rows.len()), Refusal::TargetAssociation);
        emit("ASSOCIATION", json!({"field":field,"outcome":"TargetAssociation"}));
    }
    let mut bad = good.clone();
    let mut old = parse(&bad.association, MAX_RECORD).unwrap();
    old[4][1] = json!("52f099dd0d7ecca87b6c5646264894aef139bae3e676335182e25875eb2ad560");
    bad.association = canonical(&old);
    refused(&bad, &Funding::ample(bad.case.rows.len()), Refusal::TargetAssociation);
    emit(
        "IDENTITIES",
        json!({"checker":canonical::identity(),"template":trust()["G_EMITTER/emitter.py"],"profile":PROFILE,"interpretation":association::INTERPRETATION,"corpus":association::CORPUS,"compiler":COMPILER}),
    );
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_r2_frozen_h_baselines() {
    let frozen: Vec<SliceCase> = serde_json::from_str(include_str!("../fixtures/frozen_panel.json")).unwrap();
    let mut previous = String::new();
    let mut module = None;
    let mut count = 0;
    for case in frozen {
        let s = submission(case).unwrap();
        let f = Funding::ample(s.case.rows.len());
        let mut seen = Seen::default();
        let checked = prelink(&s, &f, &mut seen).unwrap();
        if previous != s.case.case {
            module = Some(linked(&s, &checked, &mut seen).unwrap());
            previous = s.case.case.clone();
        }
        let m = module.as_ref().unwrap();
        let b = bound(m, &checked).unwrap();
        let funded = Funding {
            init: b.init,
            each: vec![b.each; s.case.rows.len()],
            total: b.total,
            ..f
        };
        let report = execution(m, &checked, &funded, &b, &mut seen, Control::default());
        assert_eq!(report.primary, None, "{report:?}");
        assert!(report.secondary.is_empty());
        assert_eq!(report.answers.len(), s.case.rows.len());
        for (i, (answer, row)) in report.answers.iter().zip(&s.case.rows).enumerate() {
            assert_eq!(
                *answer,
                decode(
                    &row.diagnostic,
                    checked.invocations[i].original_k,
                    checked.model != Model::Wrapping
                )
                .unwrap()
            );
            emit(
                "FROZEN_ROW",
                json!({"case":s.case.case,"invocation":checked.invocations[i].invocation_id,"triple":row.diagnostic,"B_and_H_prebound":true}),
            );
        }
        count += report.answers.len();
    }
    assert_eq!(count, 2417);
    let outside: Vec<Value> = serde_json::from_str(include_str!("../fixtures/frozen_refusals.json")).unwrap();
    for row in &outside {
        let mut case = cases().into_iter().find(|c| c.case == row["case"]).unwrap();
        case.rows = vec![SliceRow {
            invocation: row["invocation"].as_str().unwrap().into(),
            diagnostic: [0, 0, 0],
        }];
        let s = submission(case).unwrap();
        refused(&s, &Funding::ample(1), Refusal::UnsupportedDomain);
        emit(
            "FROZEN_REFUSAL",
            json!({"case":row["case"],"invocation":digest(row["invocation"].as_str().unwrap().as_bytes()),"reason":"UnsupportedDomain","B_expected":row["B_explicit"],"H_expected":row["H_expected"]}),
        );
    }
    assert_eq!(outside.len(), 118);
    emit(
        "FROZEN_TOTAL",
        json!({"executed":count,"UnsupportedDomain":outside.len(),"g64_missing_evidence":429,"twenty_grammar_panel":"NOT RUN; later card"}),
    );
}
fn bundle(base: &Submission, id: &str) -> Submission {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap());
    let mut s = base.clone();
    let get = |ext| load(&root, &format!("mutant-workspaces/{id}/{}.{ext}", base.case.case)).unwrap();
    s.request = get("request.json");
    s.source = String::from_utf8(get("loom")).unwrap();
    s.constants = get("constants.json");
    s.emission_bytes = get("emission.json");
    s.emission = serde_json::from_slice(&s.emission_bytes).unwrap();
    s.association = get("request-association.json");
    s.constructor = serde_json::from_slice(&get("constructor.json")).unwrap();
    // Target remains receiver selected; no mutant is allowed to select another target.
    s
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_r2_h_mutation_suite() {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap());
    let index: Value = serde_json::from_slice(&load(&root, "H_SUITE/MUTANT_INDEX.json").unwrap()).unwrap();
    let mut bases = BTreeMap::new();
    let mut baseline_ok = BTreeMap::new();
    let mut selected = cases();
    let mut g64 = selected.iter().find(|c| c.kind == "checked").unwrap().clone();
    g64.case = "g64_checked-i64".into();
    let request = load(&root, "emitted/g64_checked-i64.request.json").unwrap();
    g64.rows = vec![SliceRow {
        invocation: String::from_utf8(canonical(&json!([
            "gq-invocation",
            "1",
            digest(&request),
            "0",
            ["k", "0"]
        ])))
        .unwrap(),
        diagnostic: [0, 0, 0],
    }];
    selected.push(g64);
    for case in selected {
        let s = submission(case).unwrap();
        let mut seen = Seen::default();
        let mut trace = Vec::new();
        let result = prelink_traced(&s, &Funding::ample(s.case.rows.len()), &mut seen, &mut trace);
        let ok = result.is_ok();
        let failure = result.err().map(|e| e.to_string());
        if s.case.case == "g64_checked-i64" {
            assert_eq!(failure.as_deref(), Some("MissingEvidence"));
        } else {
            assert!(ok, "{failure:?}");
        }
        emit(
            "MUTATION_BASE",
            json!({"case":s.case.case,"prelink_pass":ok,"failure":failure,"stages":trace,"native_baseline":"seven cases executed separately in exact same test subject; g64 unavailable"}),
        );
        baseline_ok.insert(s.case.case.clone(), ok);
        bases.insert(s.case.case.clone(), s);
    }
    let mut count = 0;
    let mut detected = 0;
    let mut inconclusive = 0;
    let mut survivors = 0;
    for m in index["mutants"].as_array().unwrap() {
        let id = m["mutant_id"].as_str().unwrap();
        let name = m["base_case"].as_str().unwrap();
        let mut s = bundle(&bases[name], id);
        if let Some(path) = m["witness_file"]["path"].as_str() {
            s.case.rows = vec![SliceRow {
                invocation: String::from_utf8(load(&root, &format!("H_SUITE/{path}")).unwrap()).unwrap(),
                diagnostic: [0, 0, 0],
            }];
        }
        let mut seen = Seen::default();
        let mut trace = Vec::new();
        let result = prelink_traced(&s, &Funding::ample(s.case.rows.len()), &mut seen, &mut trace);
        let failure = result.as_ref().err().map(|e| e.to_string());
        let disposition = if !baseline_ok[name] {
            inconclusive += 1;
            "INCONCLUSIVE: base lacks evidence"
        } else if result.is_err() {
            detected += 1;
            "DETECTED"
        } else {
            survivors += 1;
            "SURVIVOR"
        };
        if let Some(reason) = &failure {
            finish_trace(&mut trace, reason);
        }
        // Never link a rejected mutant to manufacture a semantic counterexample.
        assert_eq!(seen.links, 0);
        assert_eq!(seen.invocations, 0);
        emit(
            "MUTANT",
            json!({"id":id,"case":name,"class":m["class"],"equivalent":m["equivalent_control"],"source":digest(s.source.as_bytes()),"constants":digest(&s.constants),"association":digest(&s.association),"stages":trace,"first_failure":failure,"disposition":disposition,"semantic_oracle_comparison":"NOT RUN: admission refused, or evidence unavailable","counters":format!("{seen:?}")}),
        );
        count += 1;
    }
    assert_eq!(count, 90);
    assert_eq!(detected + inconclusive + survivors, 90);
    emit(
        "MUTATION_TOTAL",
        json!({"all":count,"detected":detected,"inconclusive":inconclusive,"survivors":survivors}),
    );
    assert_eq!(survivors, 0);
    assert_eq!(inconclusive, 12);
    assert_eq!(detected, 78);
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_r2_decoder_status_cleanup_and_publication() {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR").unwrap());
    let controls: Value = serde_json::from_slice(&load(&root, "H_SUITE/DECODER_CONTROLS.json").unwrap()).unwrap();
    let mut s = submission(cases()[0].clone()).unwrap();
    let r = request(&s).unwrap().0;
    s.case.rows = vec![SliceRow {
        invocation: String::from_utf8(canonical(&json!([
            "gq-invocation",
            "1",
            r.id,
            (i64::MAX - 4).to_string(),
            ["k", "3"]
        ])))
        .unwrap(),
        diagnostic: [1, 3, i64::MAX - 3],
    }];
    let f = Funding::ample(1);
    let mut seen = Seen::default();
    let checked = prelink(&s, &f, &mut seen).unwrap();
    let m = linked(&s, &checked, &mut seen).unwrap();
    let b = bound(&m, &checked).unwrap();
    for c in controls["controls"].as_array().unwrap() {
        let values = &c["input_triple"];
        let triple = [
            integer(&values[0]).unwrap(),
            integer(&values[1][0]).unwrap(),
            integer(&values[1][1]).unwrap(),
        ];
        let k = integer(&c["original_K"]).unwrap();
        let actual = decode_report(&triple, k, true);
        let status = match actual {
            Ok(Diagnostic::Failed(..)) => "Failed",
            Ok(_) => "Complete",
            Err(ref e) => {
                if e.downcast_ref::<Refusal>() == Some(&Refusal::InvalidResult) {
                    "InvalidResult"
                } else {
                    "Infrastructure"
                }
            }
        };
        assert_eq!(status, c["correct_decoder"].as_str().unwrap());
        emit(
            "DECODER",
            json!({"id":c["control_id"],"triple":triple,"original_K":k,"status":status,"unchanged_receiver_code":true}),
        );
    }
    for (label, triple, want, cleanup) in [
        ("sentinel", [2, 0, 0], Refusal::Infrastructure, false),
        ("sentinel_cleanup", [2, 0, 0], Refusal::Infrastructure, true),
        ("malformed", [0, 0, 1], Refusal::InvalidResult, true),
        ("out_of_K", [1, 4, 0], Refusal::InvalidResult, false),
    ] {
        let mut c = seen.clone();
        let report = execution(
            &m,
            &checked,
            &f,
            &b,
            &mut c,
            Control {
                returned: Some(triple),
                bad_cleanup: cleanup,
                ..Default::default()
            },
        );
        assert_eq!(report.primary, Some(want));
        assert!(report.answers.is_empty());
        assert_eq!(c.cleanup, 1 + usize::from(cleanup));
        assert_eq!(c.terminal, 1);
        if cleanup {
            assert_eq!(report.secondary, vec![Refusal::Cleanup]);
        }
        emit(
            "STATUS",
            json!({"label":label,"primary":format!("{want:?}"),"secondary":format!("{:?}",report.secondary),"publication":report.answers.len(),"cleanup":c.cleanup,"terminal":c.terminal,"injected_decoder_data_after_actual_valid_execution":true}),
        );
    }
    let actual = execution(&m, &checked, &f, &b, &mut seen, Control::default());
    assert_eq!(actual.primary, None);
    assert_eq!(actual.answers, vec![Diagnostic::Failed(3, i64::MAX - 3)]);
    emit(
        "ORIGINAL_K",
        json!({"original_K":3,"failure_index":3,"known_final_k":1,"actual_unchanged_source":true,"context":checked.invocations[0].identity()}),
    );
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_r2_bound_zero_increment_controls() {
    let controls: Vec<Value> = serde_json::from_str(include_str!("../fixtures/zero_increment.json")).unwrap();
    for control in controls {
        let mut s = submission(cases()[0].clone()).unwrap();
        s.request = canonical(&control["request"]);
        s.source = control["source"].as_str().unwrap().into();
        let (r, model) = request(&s).unwrap();
        s.constants = constants(&r, model);
        canonical::check(&s, &r, model).unwrap();
        s.case.rows = vec![SliceRow {
            invocation: control["invocation"].as_str().unwrap().into(),
            diagnostic: [0, 0, 0],
        }];
        refused(&s, &Funding::ample(1), Refusal::UnsupportedAcyclicDiagnostic);
        emit(
            "ZERO_INCREMENT",
            json!({"request":r.id,"source":digest(s.source.as_bytes()),"invocation":digest(s.case.rows[0].invocation.as_bytes()),"B_expected":control["B_expected"],"H_expected":control["H_expected"],"canonical_source":"PASS","receiver":"UnsupportedAcyclicDiagnostic before link","native_modeled_failure":"NOT RUN; no applicable E entry or admitted acyclic route"}),
        );
    }
}
