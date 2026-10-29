// SOURCE: B0 bounded author controls; S/D require independent account acceptance.
fn b0_sum(rows: &[(&str, u64, u64, u64)]) -> Option<u64> {
    rows.iter()
        .try_fold(0u64, |sum, row| sum.checked_add(row.1.checked_mul(row.2)?))
}

#[test]
fn pb9_layout_and_peak_plan() {
    use super::retained::*;
    use std::mem::{align_of, size_of};
    let mut layouts = source::b0_layouts();
    layouts.extend(super::metadata::b0_layouts());
    macro_rules! layout {
        ($name:literal, $ty:ty) => {
            layouts.push(($name, size_of::<$ty>(), align_of::<$ty>()));
        };
    }
    layout!("u8", u8);
    layout!("u32", u32);
    layout!("u64", u64);
    layout!("usize", usize);
    layout!("Account", Account);
    layout!("G3Limits", G3Limits);
    layout!("RetentionCensus", RetentionCensus<'static>);
    layout!("RetainedSource", RetainedSource<'static>);
    layout!("DeclarationReference", DeclarationReference);
    layout!("MetadataRow", MetadataRow);
    layout!("DeclarationRow", DeclarationRow);
    layout!("MetadataView", MetadataView<'static>);
    layout!("RetainedDependencies", RetainedDependencies);
    layout!("RetentionReceipt", RetentionReceipt);
    layout!("Json", crate::json::Json);
    layout!("JsonObjectPair", (String, crate::json::Json));
    layout!("String", String);
    layout!("VecU32", Vec<u32>);
    for (name, bytes, alignment) in &layouts {
        assert!(*bytes > 0 && alignment.is_power_of_two());
        println!("PB9_LAYOUT\t{name}\t{bytes}\t{alignment}");
        assert_eq!((u64::MAX).checked_mul(*bytes as u64).is_none(), *bytes > 1);
    }
    // SOURCE: Native target layouts, never a guessed ExprRec size.
    let input = include_bytes!("../../tests/fixtures/pb9_t0.ndjson");
    let mut a = open(ample());
    let baseline = a.live();
    let source = source::admit(input, &wide(), &mut a).unwrap();
    let rows = source::b0_arena_rows(&source);
    let arenas = b0_sum(&rows).unwrap();
    assert_eq!(source.footprint(), input.len() as u64 + arenas);
    assert!(rows.iter().all(|r| r.3 >= r.1));
    for (name, count, width, capacity) in rows {
        println!("PB9_ARENA\t{name}\t{count}\t{width}\t{capacity}");
    }
    source.release(&mut a);
    assert_eq!(a.live(), baseline);
    let input = pb9_input(r#"{"a":[true,0,{"b":"x"}]}"#);
    let mut a = open(ample());
    let baseline = a.live();
    let limits = wide();
    let s = source::admit_retained(&input, &limits, &mut a).unwrap();
    let source_live = s.footprint();
    let c = s.census(&mut a).unwrap();
    let census_live = a.live() - baseline - source_live;
    let q = s.named_dependencies(1, &mut a).unwrap();
    let expression_count = s.expressions().len() as u64;
    let q_live = 4 * expression_count;
    let receipt = s.receipt(&c, &mut a).unwrap();
    let p = receipt.bytes().len() as u64;
    assert_eq!(
        p,
        358 + c.metadata().len() as u64 * 16
            + c.references().len() as u64 * 22
            + c.declarations().len() as u64 * 17
    );
    s.check_receipt(receipt.bytes(), &mut a).unwrap();
    let longest = input
        .split(|b| *b == b'\n')
        .map(|l| l.len() as u64)
        .max()
        .unwrap();
    let width = |name| layouts.iter().find(|r| r.0 == name).unwrap().1 as u64;
    let workspace = limits.json_nesting.min(65) * width("metadata.Frame")
        + (longest / 3 + 1) * width("metadata.Key")
        + longest;
    let phases = [
        source_live + workspace,
        source_live + census_live + 5 * expression_count,
        source_live + census_live + q_live + p,
        source_live + 2 * census_live + q_live + 3 * p,
    ];
    assert_eq!(
        a.live_peak(),
        baseline + phases.into_iter().max().unwrap(),
        "all concurrent logical owners, including receipt borrow, checker census and expected receipt"
    );
    println!(
        "PB9_PEAK\t{baseline}\t{source_live}\t{workspace}\t{census_live}\t{q_live}\t{p}\t{}",
        a.live_peak()
    );
    receipt.release(&mut a);
    q.release(&mut a);
    c.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), baseline);
}

fn b0_cycle(input: &[u8], limits: Limits, shape: G3Limits) -> (Result<(), G3Error>, Account) {
    let mut a = open(limits);
    let s = match source::admit_retained(input, &shape, &mut a) {
        Ok(v) => v,
        Err(e) => return (Err(e), a),
    };
    let c = match s.census(&mut a) {
        Ok(v) => v,
        Err(e) => {
            s.release(&mut a);
            return (Err(e), a);
        }
    };
    let receipt = match s.receipt(&c, &mut a) {
        Ok(v) => v,
        Err(e) => {
            c.release(&mut a);
            s.release(&mut a);
            return (Err(e), a);
        }
    };
    let result = s.check_receipt(receipt.bytes(), &mut a);
    receipt.release(&mut a);
    c.release(&mut a);
    s.release(&mut a);
    (result, a)
}

#[test]
fn pb9_b0_t0_metadata_exact_one_short_and_sticky_cleanup() {
    let metadata = pb9_input(r#"{"a":1,"b":{"c":"x"}}"#);
    for input in [
        include_bytes!("../../tests/fixtures/pb9_t0.ndjson").as_slice(),
        metadata.as_slice(),
    ] {
        let (result, measured) = b0_cycle(input, ample(), wide());
        result.unwrap();
        for counter in [
            CounterId::Read,
            CounterId::Output,
            CounterId::Allowance,
            CounterId::Live,
        ] {
            let exact = if counter == CounterId::Live {
                measured.live_peak()
            } else {
                measured.spent(counter)
            };
            assert!(exact > 27);
            for short in [false, true] {
                let ceiling = exact - u64::from(short);
                let limits = with(ample(), |l| match counter {
                    CounterId::Read => l.read = ceiling,
                    CounterId::Output => l.output = ceiling,
                    CounterId::Allowance => l.allowance = ceiling,
                    CounterId::Live => l.live = ceiling,
                    _ => unreachable!(),
                });
                let (result, mut a) = b0_cycle(input, limits, wide());
                assert_eq!(result.is_ok(), !short, "{counter:?}");
                assert_eq!(
                    a.live(),
                    27,
                    "all owned values destroyed before account release"
                );
                if short {
                    let first = a.refusal().expect("first refusal");
                    assert_eq!(
                        a.charge(
                            Event::G3ReceiptSize,
                            master_graph_types::composition::Debit::work(1)
                        ),
                        Err(first)
                    );
                    assert_eq!(a.refusal(), Some(first));
                }
            }
        }
        let (result, a) = b0_cycle(input, ample(), with(wide(), |l| l.receipt_rows = 0));
        assert!(result.is_err());
        assert_eq!(a.live(), 27);
    }
}

#[test]
fn pb9_b0_single_metadata_oracle_is_separate_from_full_g2() {
    let input = pb9_input(r#"{"a":[true,0,{"b":"x"}]}"#);
    let mut a = open(ample());
    let s = source::admit_retained(&input, &wide(), &mut a).unwrap();
    let view = s.metadata(1, &mut a).unwrap().unwrap();
    assert!(view.raw_object.len() <= input.len());
    // SOURCE: Only this one bounded metadata object gets an unmetered G2 JSON DOM.
    let one = crate::json::parse(std::str::from_utf8(view.raw_object).unwrap()).unwrap();
    assert!(matches!(one, crate::json::Json::Obj(_)));
    drop(one);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
}

#[test]
#[ignore = "B0 exact source/whole-live-set account must be independently accepted before S execution"]
fn pb9_b0_s_metadata_query_receipt_smoke() {
    let path = std::env::var_os("LOOM_PB9_S").expect("required exact S capture");
    let bytes = std::fs::read(path).expect("required S input");
    assert_eq!(bytes.len(), 78_619_775);
    let mut a = open(ample());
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
        (c.counts().declared_constants, c.metadata().len()),
        (18_341, 1_916)
    );
    let mut members = 0;
    let mut max_object = 0;
    let mut max_oracle_payload = 0;
    for row in c.metadata() {
        let view = s.metadata(row.expression, &mut a).unwrap().unwrap();
        assert_eq!(view.source, s.source_anchor());
        assert_eq!(view.child, row.child);
        assert_eq!(view.range, row.range);
        max_object = max_object.max(view.raw_object.len());
        // SOURCE: One separate, unmetered legacy G2 metadata object at a time.
        // Caller account/physical funding is a B0/B1 gate, not a G3 debit claim.
        let oracle = crate::json::parse(std::str::from_utf8(view.raw_object).unwrap()).unwrap();
        let crate::json::Json::Obj(entries) = &oracle else {
            panic!("metadata object");
        };
        let mut payload = entries.capacity() * std::mem::size_of::<(String, crate::json::Json)>();
        for (key, value) in entries {
            let crate::json::Json::Str(text) = value else {
                panic!("metadata string");
            };
            members += 1;
            payload += key.capacity() + text.capacity();
        }
        max_oracle_payload = max_oracle_payload.max(payload);
        println!(
            "PB9_METADATA\t{}\t{}\t{}\t{}",
            row.expression,
            row.child,
            row.range.start(),
            row.range.len()
        );
        drop(oracle);
    }
    assert_eq!(members, 1_930);
    let row = c.metadata().first().unwrap();
    let query = s.named_dependencies(row.expression, &mut a).unwrap();
    let receipt = s.receipt(&c, &mut a).unwrap();
    s.check_receipt(receipt.bytes(), &mut a).unwrap();
    println!(
        "PB9_SMOKE\t{}\t{}\t{}\t{}",
        s.footprint(),
        query.names().len(),
        receipt.bytes().len(),
        a.live_peak()
    );
    println!("PB9_ORACLE\t{members}\t{max_object}\t{max_oracle_payload}");
    for id in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
        CounterId::Candidates,
    ] {
        println!("PB9_COUNTER\t{id:?}\t{}", a.spent(id));
    }
    receipt.release(&mut a);
    query.release(&mut a);
    c.release(&mut a);
    s.release(&mut a);
    assert_eq!(a.live(), 27);
    println!("PB9_CLEANUP\t{}", a.live());
}
