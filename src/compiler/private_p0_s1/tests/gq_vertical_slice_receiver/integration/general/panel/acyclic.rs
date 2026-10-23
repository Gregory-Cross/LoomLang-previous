//! R7 author-only preservation replay and the frozen Empty/Inc exclusion.
use super::*;

fn no_downstream(c: &Seen) {
    assert_eq!(
        (
            c.links,
            c.interpreters,
            c.initializations,
            c.invocations,
            c.cleanup,
            c.terminal
        ),
        (0, 0, 0, 0, 0, 0)
    );
}
fn excluded(s: &Submission, slice: bool) -> (anyhow::Error, Vec<Value>, Seen) {
    let mut seen = Seen::default();
    let mut trace = Vec::new();
    let result = if slice {
        super::super::super::prelink_traced(s, &Funding::ample(1), &mut seen, &mut trace)
    } else {
        prelink(s, &Funding::ample(1), &mut seen, &mut trace)
    };
    let error = result.err().expect("acyclic target admitted");
    assert_eq!(
        error.downcast_ref::<Refusal>(),
        Some(&Refusal::UnsupportedAcyclicDiagnostic)
    );
    let last = trace.last().unwrap();
    assert_eq!(last["stage"], "source-route");
    assert_eq!(last["outcome"], "REFUSED UnsupportedAcyclicDiagnostic");
    assert!(
        !trace
            .iter()
            .any(|v| v["stage"] == "invocation/domain" || v["stage"] == "link")
    );
    no_downstream(&seen);
    (error, trace, seen)
}

#[test]
#[ignore = "frozen v5/H inputs, existing interpreter replay and both shared slots; author evidence only"]
fn gq_r7_acyclic_exclusion_and_preservation() {
    let inputs = Inputs::open();
    let panel = std::str::from_utf8(&inputs.files["PANEL.jsonl"])
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(panel.len(), 872);
    let (mut acyclic_requests, mut acyclic_rows, mut admitted) = (0, 0, 0);
    let mut concat_control = None;
    for p in &panel {
        let base = inputs.submission(p);
        let mut acyclic = false;
        if p["evidence_entry"]["outcome"] == "ADMITTED" {
            admitted += 1;
            let rev = revision(&base).unwrap();
            let (r, model) = normalized(&base, rev).unwrap();
            acyclic = matches!(r.nodes[r.root], Node::Empty | Node::Inc(_));
            if acyclic {
                assert_eq!(p["grammar"], "h04_empty_max_count");
                assert!(matches!(r.nodes[r.root], Node::Empty));
                acyclic_requests += 1;
                for row in p["rows"].as_array().unwrap() {
                    let s = with_row(&base, row);
                    let (error, mut trace, seen) = excluded(&s, false);
                    println!(
                        "GQ_R7_TEMPLATE {}",
                        json!({"request_id":p["request_id"],"invocation_id":row["invocation_id"],
                        "normalized_root":"empty","raw_code":"UnsupportedAcyclicDiagnostic",
                        "boundary":"source-route","counters":counts(&seen),
                        "semantic_mapping":"PROPOSED UNSUPPORTED_TEMPLATE_ACYCLIC; independent lock review pending"})
                    );
                    record(p, row, refusal(error, &mut trace, &seen));
                    acyclic_rows += 1;
                }
            } else {
                assert!(matches!(r.nodes[r.root], Node::Cat(..)));
                if concat_control.is_none() && matches!(model, Model::Checked) && rev == 1 {
                    concat_control = Some(with_row(&base, &p["rows"][0]));
                }
            }
        }
        if !acyclic {
            // Existing loader, domain, funding, source/LIR accounts, interpreter,
            // decoder, cleanup and publication helpers are called unchanged.
            run_request(p, &base);
        }
        emit(
            "REQUEST",
            json!({"request_id":p["request_id"],"grammar":p["grammar"],"model":p["model"],
            "observer_id":p["observer_id"],"E_classification":p["evidence_entry"],
            "rows":p["rows"].as_array().unwrap().len()}),
        );
    }
    assert_eq!((admitted, acyclic_requests, acyclic_rows), (80, 4, 40));

    let concat = concat_control.expect("checked Concat anchor missing");
    let mut seen = Seen::default();
    let mut trace = Vec::new();
    prelink(&concat, &Funding::ample(1), &mut seen, &mut trace).expect("Concat route changed");
    no_downstream(&seen);
    assert!(
        trace
            .iter()
            .any(|v| v["stage"] == "source-route" && v["outcome"] == "PASS")
    );
    println!(
        "GQ_R7_SHAPE_CONTROL {}",
        json!({"shape":"concat","route":"general",
        "status":"ADMITTED_BEFORE_LINK","request_id":digest(&concat.request),"counters":counts(&seen)})
    );

    // A canonical Inc request/source/constants triple reaches the guard before
    // target/certificate/invocation checks. No Inc certificate is fabricated.
    let mut inc = concat.clone();
    let mut request = parse(&inc.request, MAX_RECORD).unwrap();
    request[2][2] = json!("0");
    request[2][3] = json!([["inc", "1"]]);
    inc.request = canonical(&request);
    let (r, model, _) = original(&inc).unwrap();
    assert!(matches!(r.nodes[r.root], Node::Inc(1)));
    inc.constants = constants(&r, model);
    inc.source = canonical::render(&r, model).unwrap();
    inc.case.rows[0].invocation = String::from_utf8(canonical(&json!([
        "gq-invocation",
        "1",
        digest(&inc.request),
        "0",
        ["k", "0"]
    ])))
    .unwrap();
    for (slice, name) in [(false, "general"), (true, "unchanged-slice")] {
        let (error, trace, seen) = excluded(&inc, slice);
        println!(
            "GQ_R7_SHAPE_CONTROL {}",
            json!({"shape":"inc","route":name,
            "status":"REFUSED","reason":error.to_string(),"boundary":"source-route",
            "counters":counts(&seen),"trace":trace,
            "target_evidence_invocation":"NOT RUN: exact request/source-template guard"})
        );
    }
    // Preserve the previously conclusive Concat baseline/mutation comparisons.
    g64(&inputs);
    println!(
        "GQ_R7_SUMMARY {}",
        json!({"requests":872,"rows":19640,
        "formal_admitted_requests":admitted,"acyclic_requests":acyclic_requests,
        "acyclic_rows":acyclic_rows,"shape_controls":3,"protocol_capture":"NOT RUN: author plain replay only"})
    );
}
