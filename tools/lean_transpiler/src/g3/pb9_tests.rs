// Included in g3::tests. These are F's new bounded author selections.
fn pb9_input(data: &str) -> Vec<u8> {
    tiny(&[
        r#"{"ie":0,"sort":0}"#,
        &format!(r#"{{"ie":1,"mdata":{{"data":{data},"expr":0}}}}"#),
    ])
}
fn pb9_refuses(input: &[u8]) {
    let mut a = open(ample());
    assert!(source::admit_retained(input, &wide(), &mut a).is_err());
    assert_eq!(a.live(), 27);
}

#[test]
fn pb9_retained_mdata_child_and_raw_object() {
    // Exact real S/D payload shape, reindexed into a labeled synthetic envelope.
    let data = r#"{ "borrowed" : "Lean.DataValue.ofBool true" }"#;
    let input = pb9_input(data);
    let original = input.clone();
    let mut a = open(ample());
    let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
    let m = s.metadata(1, &mut a).unwrap().unwrap();
    assert_eq!(m.child, 0);
    assert_eq!(m.raw_object, data.as_bytes());
    assert_eq!(m.range.len() as usize, data.len());
    assert_eq!(
        &input[m.range.start() as usize..m.range.start() as usize + data.len()],
        m.raw_object
    );
    let g2 = ndjson::decode(&input).unwrap();
    let ExprNode::MData { expr, data: json } = &g2.exprs[1] else {
        panic!("G2 metadata")
    };
    assert_eq!(expr.0, m.child);
    assert_eq!(
        *json,
        crate::json::parse(std::str::from_utf8(m.raw_object).unwrap()).unwrap()
    );
    assert_eq!(a.live(), 27 + s.footprint());
    s.release(&mut a);
    assert_eq!(a.live(), 27);
    assert_eq!(input, original);
}

#[test]
fn pb9_core1_still_refuses_mdata() {
    let input = pb9_input(r#"{"borrowed":"Lean.DataValue.ofBool true"}"#);
    for import in [false, true] {
        let mut a = open(ample());
        let error = if import {
            super::import(&input, &wide(), &mut a)
                .map(|_| ())
                .unwrap_err()
        } else {
            source::admit(&input, &wide(), &mut a)
                .map(|s| s.release(&mut a))
                .unwrap_err()
        };
        assert!(matches!(
            error,
            G3Error::Input {
                fault: InputFault::UnsupportedExpression,
                ..
            }
        ));
        assert_eq!(a.live(), 27);
    }
}

#[test]
fn pb9_mdata_key_order_and_exact_outer_fields() {
    for body in [r#"{"data":{},"expr":0}"#, r#"{"expr":0,"data":{}}"#] {
        for record in [
            format!(r#"{{"ie":1,"mdata":{body}}}"#),
            format!(r#"{{"mdata":{body},"ie":1}}"#),
        ] {
            let input = tiny(&[r#"{"ie":0,"sort":0}"#, &record]);
            let mut a = open(ample());
            source::admit_retained(&input, &wide(), &mut a)
                .unwrap()
                .release(&mut a);
            assert_eq!(a.live(), 27);
        }
    }
    for body in [
        r#"{"data":{}}"#,
        r#"{"expr":0}"#,
        r#"{"data":{},"expr":0,"x":0}"#,
        r#"{"data":{},"data":{},"expr":0}"#,
        r#"{"data":{},"expr":0,"expr":0}"#,
        r#"{"data":[],"expr":0}"#,
        r#"{"data":1,"expr":0}"#,
        r#"{"\u0064ata":{},"expr":0}"#,
    ] {
        pb9_refuses(&tiny(&[
            r#"{"ie":0,"sort":0}"#,
            &format!(r#"{{"ie":1,"mdata":{body}}}"#),
        ]));
    }
}

#[test]
fn pb9_mdata_reference_indices() {
    for expr in ["1", "2", "4294967296", "18446744073709551615", "-1", "null"] {
        pb9_refuses(&tiny(&[
            r#"{"ie":0,"sort":0}"#,
            &format!(r#"{{"ie":1,"mdata":{{"data":{{}},"expr":{expr}}}}}"#),
        ]));
    }
    pb9_refuses(&tiny(&[r#"{"ie":0,"mdata":{"data":{},"expr":0}}"#]));
    pb9_refuses(&tiny(&[
        r#"{"ie":0,"sort":0}"#,
        r#"{"ie":2,"mdata":{"data":{},"expr":0}}"#,
    ]));
    let mut a = open(ample());
    source::admit_retained(&pb9_input("{}"), &wide(), &mut a)
        .unwrap()
        .release(&mut a);
    assert_eq!(a.live(), 27);
}

#[test]
fn pb9_mdata_payload_json_subset() {
    for data in [
        r#"{"a":null,"b":[true,false,0,18446744073709551615,{"s":"x"}]}"#,
        r#"{}"#,
        r#"{"a":{"a":1},"b":{"a":2}}"#,
    ] {
        let input = pb9_input(data);
        let mut a = open(ample());
        let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
        assert_eq!(
            s.metadata(1, &mut a).unwrap().unwrap().raw_object,
            data.as_bytes()
        );
        assert!(ndjson::decode(&input).is_ok());
        s.release(&mut a);
        assert_eq!(a.live(), 27);
    }
    for data in [
        r#"{"x":-1}"#,
        r#"{"x":1.5}"#,
        r#"{"x":1e2}"#,
        r#"{"x":18446744073709551616}"#,
        r#"{"x":01}"#,
        r#"{"x":NaN}"#,
        r#"{"x":[1,]}"#,
        r#"{"x":1,}"#,
        r#"{"x":true false}"#,
        r#"{}{}"#,
    ] {
        let input = pb9_input(data);
        assert!(ndjson::decode(&input).is_err());
        pb9_refuses(&input);
    }
}

#[test]
fn pb9_mdata_escaped_keys_and_values() {
    for data in [
        r#"{"\u0061":"\ud83d\ude00","b":"\"\\\/\b\f\n\r\t"}"#,
        r#"{"é":"λ","parent":{"é":true}}"#,
        r#"{"a":1,"nested":{"a":2},"after":3}"#,
    ] {
        let input = pb9_input(data);
        let mut a = open(ample());
        let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
        let m = s.metadata(1, &mut a).unwrap().unwrap();
        assert_eq!(m.raw_object, data.as_bytes());
        assert!(ndjson::decode(&input).is_ok());
        s.release(&mut a);
        assert_eq!(a.live(), 27);
    }
    for data in [
        r#"{"a":1,"\u0061":2}"#,
        r#"{"":1,"":2}"#,
        r#"{"x":"\ud800"}"#,
        r#"{"x":"\udc00"}"#,
        r#"{"x":"\ud800\u0000"}"#,
        r#"{"x":"\q"}"#,
        r#"{"x":"\u12xz"}"#,
    ] {
        pb9_refuses(&pb9_input(data));
    }
}

#[test]
fn pb9_mdata_nesting_exact_and_one_short() {
    let data = format!("{{\"x\":{}0{}}}", "[".repeat(61), "]".repeat(61));
    let input = pb9_input(&data);
    assert!(ndjson::decode(&input).is_ok());
    let mut a = open(ample());
    let l = with(wide(), |l| l.json_nesting = 64);
    source::admit_retained(&input, &l, &mut a)
        .unwrap()
        .release(&mut a);
    assert_eq!(a.live(), 27);
    let mut a = open(ample());
    let err =
        source::admit_retained(&input, &with(l, |l| l.json_nesting = 63), &mut a).unwrap_err();
    assert!(matches!(err, G3Error::Resource(_)));
    assert_eq!(a.live(), 27);
    let data = format!("{{\"x\":{}0{}}}", "[".repeat(62), "]".repeat(62));
    let input = pb9_input(&data);
    assert!(ndjson::decode(&input).is_err());
    pb9_refuses(&input);
}

#[test]
fn pb9_mdata_pre_effect_read_compare_write_pairs() {
    use super::metadata::{self, Effect};
    let input = pb9_input(r#"{"a":1,"b":{"a":2},"c":3}"#);
    metadata::begin_trace();
    let mut a = open(ample());
    let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
    s.release(&mut a);
    let normal = metadata::take_trace();
    assert_eq!(a.live(), 27);
    for kind in [
        Effect::Reserve,
        Effect::Write,
        Effect::Copy,
        Effect::Compare,
    ] {
        let at = normal
            .iter()
            .position(|r| r.kind == kind && r.before && r.cost > 0)
            .unwrap();
        let target = normal[at];
        for short in [true, false] {
            let ceiling = target.used + target.cost - u64::from(short);
            let limits = with(ample(), |l| match kind {
                Effect::Reserve => l.allowance = ceiling,
                Effect::Write => l.output = ceiling,
                Effect::Copy => l.read = ceiling,
                Effect::Compare => l.compare = ceiling,
            });
            metadata::begin_trace();
            let mut a = open(limits);
            let result = source::admit_retained(&input, &wide(), &mut a);
            if let Ok(s) = result {
                s.release(&mut a);
            }
            let trace = metadata::take_trace();
            assert_eq!(a.live(), 27);
            assert_eq!(
                &trace[..at],
                &normal[..at],
                "preceding actual effects {kind:?}"
            );
            assert_eq!(trace[at], target);
            if short {
                assert_eq!(trace.len(), at + 1, "no target effect after refused charge");
            } else {
                assert_eq!(
                    trace[at + 1],
                    normal[at + 1],
                    "target effect after exact grant"
                );
            }
        }
    }
}

#[test]
fn pb9_mdata_count_fill_and_cleanup() {
    let input = pb9_input(r#"{"a":1,"b":[2,{"a":3}]}"#);
    let mut a = open(ample());
    let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
    assert_eq!(s.expressions().len(), 2);
    let output = a.spent(CounterId::Output);
    let allowance = a.spent(CounterId::Allowance);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
    for (counter, limit) in [
        (CounterId::Output, output - 1),
        (CounterId::Allowance, allowance - 1),
    ] {
        let mut a = open(with(ample(), |l| {
            if counter == CounterId::Output {
                l.output = limit
            } else {
                l.allowance = limit
            }
        }));
        assert!(source::admit_retained(&input, &wide(), &mut a).is_err());
        assert_eq!(a.live(), 27);
    }
    for limit in [0, 1, 2] {
        let mut a = open(ample());
        let l = with(wide(), |l| l.table_entries = limit);
        let result = source::admit_retained(&input, &l, &mut a);
        if let Ok(s) = result {
            s.release(&mut a);
        }
        assert_eq!(a.live(), 27);
    }
}

#[test]
fn pb9_retained_mdata_child_dependency() {
    let input = tiny(&[
        r#"{"in":1,"str":{"pre":0,"str":"f"}}"#,
        r#"{"ie":0,"const":{"name":1,"us":[]}}"#,
        r#"{"ie":1,"mdata":{"data":{"k":"v"},"expr":0}}"#,
    ]);
    let mut a = open(ample());
    let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
    let deps = s.named_dependencies(1, &mut a).unwrap();
    assert_eq!(deps.names(), &[1]);
    deps.release(&mut a);
    let c = s.census(&mut a).unwrap();
    assert_eq!(c.metadata()[0].child, 0);
    assert_eq!(c.references()[0].target, 1);
    assert_eq!(
        c.reference_disposition(&mut a).unwrap(),
        super::retained::CapturedReferenceDisposition::MissingReferences { occurrences: 1 }
    );
    assert!(!c.references()[0].declared_in_capture);
    assert_eq!(
        c.environment_completeness(),
        super::retained::EnvironmentCompleteness::Unassessed
    );
    c.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
    let mut b = open(ample());
    let t =
        source::admit_retained(&input, &with(wide(), |l| l.dependency_edges = 0), &mut b).unwrap();
    let live = b.live();
    assert!(t.named_dependencies(1, &mut b).is_err());
    assert_eq!(b.live(), live);
    t.release(&mut b);
    assert_eq!(b.live(), 27);
}

#[test]
fn pb9_retained_scope_digest_and_receipt() {
    let input = pb9_input(r#"{"k":1}"#);
    let changed = pb9_input(r#"{"k":2}"#);
    let mut a = open(ample());
    let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
    let c = s.census(&mut a).unwrap();
    let receipt = s.receipt(&c, &mut a).unwrap();
    assert!(receipt.bytes().starts_with(b"LOOM-G3-SOURCE-RETENTION-1\0"));
    assert!(!receipt.bytes().starts_with(b"LOOM-G3-RECEIPT-1"));
    s.check_receipt(receipt.bytes(), &mut a).unwrap();
    let mut bad = receipt.bytes().to_vec();
    bad[0] ^= 1;
    assert!(s.check_receipt(&bad, &mut a).is_err());
    let t = source::admit_retained(&changed, &wide(), &mut a).unwrap();
    assert_ne!(s.source_anchor(), t.source_anchor());
    assert!(t.check_receipt(receipt.bytes(), &mut a).is_err());
    t.release(&mut a);
    let t = source::admit_retained(&input, &with(wide(), |l| l.delta_depth -= 1), &mut a).unwrap();
    assert!(t.check_receipt(receipt.bytes(), &mut a).is_err());
    t.release(&mut a);
    let mut range_bad = receipt.bytes().to_vec();
    let last = range_bad.len() - 1;
    range_bad[last] ^= 1;
    assert!(s.check_receipt(&range_bad, &mut a).is_err());
    c.release(&mut a);
    receipt.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
}

#[test]
fn pb9_unknown_versions_keys_and_tags() {
    let input = pb9_input("{}");
    pb9_refuses(
        &String::from_utf8(input.clone())
            .unwrap()
            .replace("3.1.0", "3.1.1")
            .into_bytes(),
    );
    for line in [
        r#"{"ie":0,"unknown":0}"#,
        r#"{"sidecar":{"module":"x"}}"#,
        r#"{"ie":0,"sort":0,"extra":1}"#,
    ] {
        pb9_refuses(&tiny(&[line]));
    }
    let tags = tiny(&[
        r#"{"ie":0,"sort":0}"#,
        r#"{"ie":1,"lam":{"name":0,"type":0,"body":0,"binderInfo":"future"}}"#,
    ]);
    let mut a = open(ample());
    let err = source::admit_retained(&tags, &wide(), &mut a).unwrap_err();
    assert!(matches!(
        err,
        G3Error::Input {
            fault: InputFault::UnknownTag,
            ..
        }
    ));
    assert_eq!(a.live(), 27);
}

#[test]
fn pb9_authentic_t0_retention() {
    let input = include_bytes!("../../tests/fixtures/pb9_t0.ndjson");
    let mut a = open(ample());
    let s = source::admit_retained(input, &wide(), &mut a).unwrap();
    assert_eq!(
        s.source_anchor().digest,
        [
            24, 176, 67, 241, 69, 10, 209, 38, 94, 100, 156, 172, 74, 247, 124, 31, 123, 130, 10,
            228, 95, 24, 219, 140, 22, 24, 191, 10, 110, 120, 254, 173
        ]
    );
    let c = s.census(&mut a).unwrap();
    assert_eq!(
        (
            input.len(),
            c.counts().names,
            c.counts().levels,
            c.counts().expressions,
            c.counts().declaration_records,
            c.counts().declared_constants,
            c.counts().metadata_expressions
        ),
        (31337, 69, 9, 432, 20, 34, 0)
    );
    assert_eq!(c.declarations().len(), 34);
    assert_eq!(c.counts().declaration_kinds.iter().sum::<u64>(), 34);
    let roles = c
        .references()
        .iter()
        .map(|r| r.role as u8)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(roles.len(), 6);
    assert!(c.references().iter().all(|r| r.declared_in_capture));
    c.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
}

#[test]
#[ignore = "requires separately reviewed S whole-live-set account and custody-bound external capture"]
fn pb9_authentic_t0_and_s_custody() {
    let path = std::env::var_os("LOOM_PB9_S").expect("required S capture; never skip");
    let bytes = std::fs::read(path).expect("required S input");
    assert_eq!(bytes.len(), 78_619_775);
    let mut a = open(ample());
    let binding = master_graph_types::composition::SourceAnchor::of(
        master_graph_types::composition::AnchorKind::ForeignExport,
        &bytes,
        &mut a,
    )
    .unwrap();
    assert_eq!(
        binding.digest,
        [
            190, 30, 35, 210, 92, 81, 234, 255, 254, 171, 228, 231, 6, 136, 40, 97, 154, 174, 7,
            152, 153, 201, 180, 197, 189, 203, 97, 76, 82, 93, 99, 165
        ]
    );
    let s = source::admit_retained(&bytes, &wide(), &mut a).unwrap();
    assert_eq!(
        s.source_anchor().digest,
        [
            190, 30, 35, 210, 92, 81, 234, 255, 254, 171, 228, 231, 6, 136, 40, 97, 154, 174, 7,
            152, 153, 201, 180, 197, 189, 203, 97, 76, 82, 93, 99, 165
        ]
    );
    let c = s.census(&mut a).unwrap();
    assert_eq!(
        (
            c.counts().declared_constants,
            c.counts().metadata_expressions
        ),
        (18341, 1916)
    );
    let mut members = 0;
    for row in c.metadata() {
        let view = s.metadata(row.expression, &mut a).unwrap().unwrap();
        let crate::json::Json::Obj(entries) =
            crate::json::parse(std::str::from_utf8(view.raw_object).unwrap()).unwrap()
        else {
            panic!("object")
        };
        for (_, value) in entries {
            assert!(matches!(value, crate::json::Json::Str(_)));
            members += 1;
        }
    }
    assert_eq!(members, 1930);
    c.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
}

#[test]
#[ignore = "requires independently accepted D whole-live-set account after T0/S"]
fn pb9_authentic_d_reference_audit() {
    let path = std::env::var_os("LOOM_PB9_D").expect("required D capture; never skip");
    let bytes = std::fs::read(path).expect("required D input");
    assert_eq!(bytes.len(), 1_867_032_769);
    let mut a = open(ample());
    let binding = master_graph_types::composition::SourceAnchor::of(
        master_graph_types::composition::AnchorKind::ForeignExport,
        &bytes,
        &mut a,
    )
    .unwrap();
    assert_eq!(
        binding.digest,
        [
            171, 77, 68, 69, 201, 88, 43, 130, 135, 63, 93, 246, 138, 87, 28, 139, 181, 44, 241,
            234, 17, 146, 120, 232, 96, 250, 64, 127, 161, 166, 225, 186
        ]
    );
    let s = source::admit_retained(&bytes, &wide(), &mut a).unwrap();
    assert_eq!(
        s.source_anchor().digest,
        [
            171, 77, 68, 69, 201, 88, 43, 130, 135, 63, 93, 246, 138, 87, 28, 139, 181, 44, 241,
            234, 17, 146, 120, 232, 96, 250, 64, 127, 161, 166, 225, 186
        ]
    );
    let c = s.census(&mut a).unwrap();
    assert_eq!(
        (
            c.counts().declared_constants,
            c.counts().metadata_expressions
        ),
        (340257, 22862)
    );
    let mut names = std::collections::BTreeSet::new();
    let mut occurrences = 0;
    for r in c.references() {
        if !r.declared_in_capture && r.role == super::retained::ReferenceRole::AllGroup {
            names.insert(r.target);
            occurrences += 1;
        }
    }
    assert_eq!((names.len(), occurrences), (210, 279));
    c.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
}

#[test]
fn pb9_r01_census_receiver_rows() {
    // B336-R01: the authentic T0 has84 references and34 declarations,118 rows.
    let input = include_bytes!("../../tests/fixtures/pb9_t0.ndjson");
    for limit in [0, 117, 118] {
        let mut a = open(ample());
        let wide_source = source::admit_retained(input, &wide(), &mut a).unwrap();
        let receiver =
            source::admit_retained(input, &with(wide(), |l| l.receipt_rows = limit), &mut a)
                .unwrap();
        let c = wide_source.census(&mut a).unwrap();
        assert_eq!(
            (
                c.references().len(),
                c.metadata().len(),
                c.declarations().len()
            ),
            (84, 0, 34)
        );
        assert_eq!(wide_source.source_anchor(), receiver.source_anchor());
        let before = (
            a.spent(CounterId::Output),
            a.spent(CounterId::Allowance),
            a.live(),
        );
        let result = receiver.receipt(&c, &mut a);
        if limit < 118 {
            match result {
                Err(G3Error::Resource(r)) => {
                    assert_eq!(r.ceiling(), limit);
                    assert_eq!(r.denied(), if limit == 0 { 84 } else { 118 });
                    assert_eq!(r.accepted(), 0);
                }
                Ok(receipt) => {
                    // Keep the expected R0 negative's consuming cleanup visible.
                    let bytes = receipt.bytes().len();
                    receipt.release(&mut a);
                    c.release(&mut a);
                    receiver.release(&mut a);
                    wide_source.release(&mut a);
                    assert_eq!(a.live(), 27);
                    panic!(
                        "B336-R01: wider census bypassed receiver row limit {limit}; emitted {bytes} bytes"
                    );
                }
                Err(other) => panic!("B336-R01: wrong refusal {other:?}"),
            }
            assert_eq!(
                (
                    a.spent(CounterId::Output),
                    a.spent(CounterId::Allowance),
                    a.live()
                ),
                before
            );
        } else {
            let receipt = result.unwrap();
            assert_eq!(receipt.bytes().len(), 2784);
            receiver.check_receipt(receipt.bytes(), &mut a).unwrap();
            receipt.release(&mut a);
            assert_eq!(a.live(), before.2);
        }
        c.release(&mut a);
        receiver.release(&mut a);
        wide_source.release(&mut a);
        assert_eq!(a.live(), 27);
    }
    // A different original source must still refuse before output allocation.
    let mut a = open(ample());
    let wide_source = source::admit_retained(input, &wide(), &mut a).unwrap();
    let c = wide_source.census(&mut a).unwrap();
    let different_input = pb9_input("{}");
    let different = source::admit_retained(&different_input, &wide(), &mut a).unwrap();
    let before = (
        a.spent(CounterId::Output),
        a.spent(CounterId::Allowance),
        a.live(),
    );
    assert!(matches!(
        different.receipt(&c, &mut a),
        Err(G3Error::SourceAnchorMismatch)
    ));
    assert_eq!(
        (
            a.spent(CounterId::Output),
            a.spent(CounterId::Allowance),
            a.live()
        ),
        before
    );
    different.release(&mut a);
    c.release(&mut a);
    wide_source.release(&mut a);
    assert_eq!(a.live(), 27);
}
