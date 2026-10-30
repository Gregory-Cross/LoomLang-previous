//! PROPOSED qualification only: invented costs/private markers, no study data.
use super::*;
use serde_json::json;

struct Never;
impl Clock for Never {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}
struct Stop(StopSignal);
impl Clock for Stop {
    fn stop(&mut self) -> Option<StopSignal> {
        Some(self.0)
    }
}
fn input() -> Vec<u8> {
    let costs: Vec<Vec<u64>> = (0..6)
        .map(|u| (0..6).map(|v| if u == v { 0 } else { 10 }).collect())
        .collect();
    serde_json::to_vec(&json!({"n":6,"costs":costs})).unwrap()
}
fn missing_row() -> [Option<f64>; 64] {
    let mut row = [Some(1.0); 64];
    for g in features::ORDER {
        for col in g.columns() {
            row[col] = None;
        }
    }
    row
}

#[test]
fn g09_02_closed_cost_schema_retagged_oracle_unknown_duplicate() {
    let good = input();
    assert_eq!(decode(&good).unwrap().n(), 6);
    for key in [
        "oracle",
        "OPT",
        "label",
        "count",
        "DP",
        "generator",
        "family",
        "seed",
        "path",
        "coordinates",
        "hierarchy",
        "row_id",
        "features",
        "status",
    ] {
        let mut value: serde_json::Value = serde_json::from_slice(&good).unwrap();
        value[key] = json!({"availability":"public","value":17});
        let error = decode(&serde_json::to_vec(&value).unwrap()).unwrap_err();
        assert!(matches!(error, Failure::Schema));
        assert_eq!(error.action(), features::Action::GlobalStop);
    }
    let text = String::from_utf8(good).unwrap();
    for extra in [r#""n":6,"#, r#""\u006e":6,"#, r#""costs":[],"#] {
        let duplicate = format!("{{{}{}", extra, &text[1..]);
        assert!(matches!(decode(duplicate.as_bytes()), Err(Failure::Schema)));
    }
    let mut unknown: serde_json::Value = serde_json::from_str(&text).unwrap();
    unknown["status"] = json!("UNKNOWN_STATUS");
    assert!(matches!(
        decode(&serde_json::to_vec(&unknown).unwrap()),
        Err(Failure::Schema)
    ));
}

#[test]
fn g09_02_cost_domain_and_transport_refusals() {
    for n in raw::STUDY_SIZES {
        let c: Vec<Vec<u64>> = (0..n)
            .map(|u| {
                (0..n)
                    .map(|v| if u == v { 0 } else { raw::PRIMARY_COST_CAP })
                    .collect()
            })
            .collect();
        let b = serde_json::to_vec(&json!({"n":n,"costs":c})).unwrap();
        assert!(b.len() <= MAX_INPUT_BYTES);
        assert_eq!(decode(&b).unwrap().n(), n);
    }
    let good: serde_json::Value = serde_json::from_slice(&input()).unwrap();
    for bad in [json!(true), json!(1.0), json!(-1), json!("10"), json!(null)] {
        let mut v = good.clone();
        v["costs"][0][1] = bad;
        assert!(matches!(
            decode(&serde_json::to_vec(&v).unwrap()),
            Err(Failure::Schema)
        ));
    }
    for (u, v, x) in [(0, 0, 1), (0, 1, 0), (0, 1, 11), (0, 1, 1_000_001)] {
        let mut value = good.clone();
        value["costs"][u][v] = json!(x);
        assert_eq!(
            decode(&serde_json::to_vec(&value).unwrap())
                .unwrap_err()
                .action(),
            features::Action::GlobalStop
        );
    }
    let mut wrong = good;
    wrong["n"] = json!(8);
    assert!(matches!(
        decode(&serde_json::to_vec(&wrong).unwrap()),
        Err(Failure::Shape)
    ));
    assert!(matches!(
        decode(&vec![b' '; MAX_INPUT_BYTES + 1]),
        Err(Failure::Schema)
    ));
    assert!(matches!(decode(b"{} {}"), Err(Failure::Schema)));
}

#[test]
fn g09_02_nonfinite_success_and_atomic_optional_groups() {
    let base = missing_row();
    assert!(validate_row(&base, [false; 4]).is_ok());
    for g in features::ORDER {
        let mut partial = base;
        partial[g.columns().start] = Some(2.0);
        assert!(matches!(
            validate_row(&partial, [false; 4]),
            Err(Failure::Shape)
        ));
        let mut absent = base;
        absent[g.missing_column()] = Some(0.0);
        assert!(matches!(
            validate_row(&absent, [false; 4]),
            Err(Failure::Shape)
        ));
    }
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut corrupt = base;
        corrupt[42] = Some(x);
        let failure = validate_row(&corrupt, [false; 4]).unwrap_err();
        assert!(matches!(failure, Failure::NonFinite));
        assert_eq!(failure.action(), features::Action::GlobalStop);
    }
    let mut required = base;
    required[0] = None;
    assert!(matches!(
        validate_row(&required, [false; 4]),
        Err(Failure::Shape)
    ));
    for mask in 0..16 {
        let mut row = base;
        let mut present = [false; 4];
        for (i, g) in features::ORDER.iter().enumerate() {
            present[i] = mask & (1 << i) != 0;
            if present[i] {
                for col in g.columns() {
                    row[col] = Some(2.0);
                }
                row[g.missing_column()] = Some(0.0);
            }
        }
        assert!(validate_row(&row, present).is_ok());
    }
}

#[test]
fn g09_02_numeric_wire_expected_bytes_without_metadata() {
    let row = missing_row();
    let refs = vec![row.as_slice(); 15];
    let actual = encode_rows(6, &refs, [false; 4]).unwrap();
    let mut expected = vec!["1.0"; 64];
    for g in features::ORDER {
        for col in g.columns() {
            expected[col] = "null";
        }
    }
    let one = format!("[{}]", expected.join(","));
    let golden = format!("[{}]\n", vec![one; 15].join(","));
    assert_eq!(actual.as_bytes(), golden.as_bytes());
    let parsed: serde_json::Value = serde_json::from_slice(actual.as_bytes()).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 15);
    assert!(
        parsed
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.as_array().unwrap().len() == 64)
    );
}

#[test]
fn g09_02_registered_producer_and_private_metadata_invariance_capture() {
    catalog().unwrap();
    let cost_bytes = input();
    let (first, report) = produce_with_clock(&cost_bytes, &mut Never).unwrap();
    assert!(report.cleanup_complete);
    assert!(
        report
            .groups
            .iter()
            .all(|g| g.status == features::GroupStatus::Complete)
    );
    for status in [
        features::GroupStatus::Unstarted(features::Cause::RequiredFailure),
        features::GroupStatus::Stopped(features::Cause::NonFinite),
        features::GroupStatus::Missing(features::Cause::NonFinite),
        features::GroupStatus::Missing(features::Cause::EnclosingDeadline),
        features::GroupStatus::Missing(features::Cause::Cancelled),
    ] {
        let mut corrupt = report.clone();
        corrupt.groups[0].status = status;
        let error = available(&corrupt).unwrap_err();
        assert!(matches!(error, Failure::Status));
        assert_eq!(error.action(), features::Action::GlobalStop);
    }
    for status in [
        features::GroupStatus::Missing(features::Cause::Allocation),
        features::GroupStatus::Missing(features::Cause::Limit),
        features::GroupStatus::Missing(features::Cause::FeatureCeiling),
        features::GroupStatus::Unstarted(features::Cause::FeatureCeiling),
    ] {
        let mut expected = report.clone();
        expected.groups[0].status = status;
        assert_eq!(available(&expected).unwrap(), [false, true, true, true]);
    }
    let mut unfinished = report.clone();
    unfinished.cleanup_complete = false;
    assert!(matches!(available(&unfinished), Err(Failure::Catalog)));
    // Invented evaluator records stay test-local. Projection is a closed
    // n/costs reconstruction; the production decoder rejects whole envelopes.
    for secret in [
        json!({"label":[1,0],"OPT":60,"counts":9,"DP":[7,8]}),
        json!({"label":[0,1],"OPT":999,"counts":1,"DP":[0,0],
               "family":"QUAL-FAMILY-B","seed":998,"path":"QUAL/PRIVATE/B",
               "coordinates":[[2,4]],"hierarchy":"QUAL-TREE","row_id":"F7|QUAL"}),
    ] {
        let cost: serde_json::Value = serde_json::from_slice(&cost_bytes).unwrap();
        let envelope = json!({"cost_record":cost,"private":secret});
        assert!(matches!(
            decode(&serde_json::to_vec(&envelope).unwrap()),
            Err(Failure::Schema)
        ));
        let projected = serde_json::to_vec(&envelope["cost_record"]).unwrap();
        assert_eq!(projected, cost_bytes);
        let (again, _) = produce_with_clock(&projected, &mut Never).unwrap();
        assert_eq!(again.as_bytes(), first.as_bytes());
    }
    // Exact native capture is enabled only by the authorized own-test runner.
    if let Some(dir) = std::env::var_os("SRE_G09_CAPTURE_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::write(dir.join("actual_cost_input.json"), &cost_bytes).unwrap();
        std::fs::write(dir.join("actual_numeric_output.json"), first.as_bytes()).unwrap();
    }
}

#[test]
fn g09_02_deadline_and_integrity_actions_no_numeric_publication() {
    for stop in [StopSignal::Deadline, StopSignal::Cancelled] {
        let failure = produce_with_clock(&input(), &mut Stop(stop)).unwrap_err();
        assert!(matches!(failure,Failure::Enclosing(s) if s==stop));
        assert_eq!(failure.action(), features::Action::RecordUnavailable);
        let invalid = produce_with_clock(
            br#"{"n":6,"costs":[],"status":"success","oracle":{"availability":"public"}}"#,
            &mut Stop(stop),
        )
        .unwrap_err();
        assert!(matches!(invalid, Failure::Schema));
        assert_eq!(invalid.action(), features::Action::GlobalStop);
    }
    assert_eq!(
        Failure::Allocation.action(),
        features::Action::RecordUnavailable
    );
    assert_eq!(Failure::NonFinite.action(), features::Action::GlobalStop);
}

#[test]
fn g09_02_r1_object_root_whitespace_and_sequence_schema_precedence() {
    let sequence: &[u8] = br#"[6,[[0,10,10,10,10,10],[10,0,10,10,10,10],[10,10,0,10,10,10],[10,10,10,0,10,10],[10,10,10,10,0,10],[10,10,10,10,10,0]]]"#;
    let object = input();
    let mut spaced_object = b" \t\r\n".to_vec();
    spaced_object.extend_from_slice(&object);
    assert_eq!(decode(&spaced_object).unwrap().n(), 6);
    let mut spaced_array = b" \t\r\n".to_vec();
    spaced_array.extend_from_slice(sequence);
    for candidate in [sequence.to_vec(), spaced_array] {
        let error = decode(&candidate).unwrap_err();
        assert!(matches!(error, Failure::Schema));
        assert_eq!(error.action(), features::Action::GlobalStop);
        for stop in [StopSignal::Deadline, StopSignal::Cancelled] {
            let error = produce_with_clock(&candidate, &mut Stop(stop)).unwrap_err();
            assert!(matches!(error, Failure::Schema));
            assert_eq!(error.action(), features::Action::GlobalStop);
        }
    }
    for stop in [StopSignal::Deadline, StopSignal::Cancelled] {
        let error = produce_with_clock(&spaced_object, &mut Stop(stop)).unwrap_err();
        assert!(matches!(error, Failure::Enclosing(s) if s == stop));
        assert_eq!(error.action(), features::Action::RecordUnavailable);
    }
}
