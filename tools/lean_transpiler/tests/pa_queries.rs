//! PROPOSED: P4Q/P4C own controls E01 (complete), E02, E03, E04 (with the P4C checked-core
//! overlap), E06 and the fixed-probe delegation control. NOT RUN unless the exact-image native
//! receipt says so. Constituents come only from checked_cores, a fresh g3::import.
use lean_transpiler::{
    g3,
    pa::{
        FieldObservation, PaError, PaLimits, RetainedDeclarationKind,
        census::collect_census,
        query::{ConstituentAnswer, NameLookup, Unsupported, open_session},
        replay::{FixedProbe, checked_cores, fixed_probes},
        retention::{release_retained, retain_pa},
    },
};
use master_graph_types::composition::{
    AnchorKind,
    meter::{Account, CounterId, ExternalBound, Limits, REFUSAL_BYTES},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const BIG: u64 = u64::MAX / 8;
fn budget() -> Limits {
    Limits {
        work: BIG,
        read: BIG,
        compare: BIG,
        output: BIG,
        hashed: BIG,
        allowance: BIG,
        live: BIG,
        candidates: BIG,
        max_depth: u32::MAX,
        max_term_nodes: u32::MAX,
        max_proof_nodes: u32::MAX,
        max_search_states: u32::MAX,
        max_counter_carrier: u32::MAX,
        max_counter_candidates: u32::MAX,
    }
}
fn limits() -> PaLimits {
    PaLimits {
        manifest_bytes: 4096,
        package_bytes: 64_000_000,
        members: 6,
        raw_bytes: 658119,
        records: 11756,
        index_entries: 12200,
        census_rows: 7000,
        name_bytes: 256,
        name_segments: 32,
        query_nodes: 1_000_000,
        dependency_edges: 10000,
        query_output_bytes: 64_000_000,
        cache_bytes: 0,
    }
}
fn gl() -> g3::G3Limits {
    g3::G3Limits {
        input_bytes: 658119,
        line_bytes: 1378,
        json_nesting: BIG,
        table_entries: BIG,
        declarations: BIG,
        group_edges: BIG,
        expression_depth: BIG,
        delta_depth: BIG,
        telescope_fields: BIG,
        substitution_entries: BIG,
        receiver_path: BIG,
        generated_nodes: BIG,
        generated_depth: BIG,
        reduction_steps: BIG,
        memo_entries: BIG,
        memo_key_bytes: BIG,
        memo_result_bytes: BIG,
        dependency_edges: BIG,
        receipt_rows: BIG,
        receipt_bytes: BIG,
    }
}
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}
/// Complete typed-name frame: u64 count, then tag0/u64 length/UTF8 or tag1/u64 numeral.
fn frame(segments: &[&[u8]]) -> Vec<u8> {
    let mut f = (segments.len() as u64).to_le_bytes().to_vec();
    for s in segments {
        f.push(0);
        f.extend_from_slice(&(s.len() as u64).to_le_bytes());
        f.extend_from_slice(s);
    }
    f
}
fn found(l: NameLookup) -> u32 {
    match l {
        NameLookup::Found(n) => n,
        other => panic!("not found: {other:?}"),
    }
}
fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap())
}
fn tag(k: RetainedDeclarationKind) -> u64 {
    match k {
        RetainedDeclarationKind::Axiom => 0,
        RetainedDeclarationKind::Definition => 1,
        RetainedDeclarationKind::Theorem => 2,
        RetainedDeclarationKind::Opaque => 3,
        RetainedDeclarationKind::Quotient => 4,
        RetainedDeclarationKind::Inductive => 5,
        RetainedDeclarationKind::Constructor => 6,
        RetainedDeclarationKind::Recursor => 7,
    }
}

/// SOURCE (C454 FINITE_VALIDATION_FIXTURES): Monoid.mk's 20 direct dependencies and 83-name
/// closure; Lean.Syntax.rec_2's 17 direct dependencies and 19-name closure through the
/// 1723 -> 1734 -> 1735 -> 1723 recursor cycle; Monoid's empty direct set and 3-name group.
const MK_DIRECT: [u32; 20] = [
    1, 16, 29, 32, 52, 56, 76, 78, 96, 140, 146, 175, 835, 841, 846, 1736, 1739, 1755, 1757, 1906,
];
const MK_CLOSURE: [u32; 83] = [
    1, 16, 20, 21, 26, 29, 31, 32, 52, 56, 57, 58, 60, 64, 73, 76, 77, 78, 96, 100, 101, 102, 105,
    109, 110, 136, 137, 140, 141, 142, 145, 146, 160, 161, 164, 165, 169, 170, 171, 175, 176, 223,
    224, 241, 296, 297, 298, 299, 360, 361, 387, 392, 393, 403, 404, 831, 832, 835, 836, 837, 840,
    841, 846, 1656, 1682, 1685, 1695, 1696, 1697, 1704, 1705, 1715, 1716, 1736, 1738, 1739, 1748,
    1753, 1754, 1755, 1757, 1906, 1907,
];
const REC2_DIRECT: [u32; 17] = [
    100, 101, 102, 109, 110, 1656, 1673, 1682, 1695, 1704, 1705, 1706, 1714, 1715, 1716, 1717, 1734,
];
const REC2_CLOSURE: [u32; 19] = [
    100, 101, 102, 109, 110, 1656, 1673, 1682, 1695, 1704, 1705, 1706, 1714, 1715, 1716, 1717,
    1723, 1734, 1735,
];
const MONOID_GROUP: [u32; 3] = [1755, 1907, 1911];

/// A structured-name segment as normalized.rs orders it: strings (by bytes) before numerals.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Seg {
    Str(Vec<u8>),
    Num(u64),
}
fn path(s: &g3::source::CheckedSource<'_>, mut n: u32) -> Vec<Seg> {
    let mut out = Vec::new();
    loop {
        match s.names()[n as usize] {
            g3::source::NameRec::Anonymous => break,
            g3::source::NameRec::Str { pre, text } => {
                out.push(Seg::Str(s.text(text).to_vec()));
                n = pre;
            }
            g3::source::NameRec::Num { pre, value } => {
                out.push(Seg::Num(value));
                n = pre;
            }
        }
    }
    out.reverse();
    out
}
fn index_sorted(v: &[u32]) -> Vec<u32> {
    let mut w = v.to_vec();
    w.sort_unstable();
    w
}

/// SOURCE (g3/profile.rs CLASSES): Monoid's retained constructor fields toNPow, npow_zero and
/// npow_succ are its fields 5, 6 and 7.
const MONOID_RETAINED_FIELDS: [u32; 3] = [5, 6, 7];

#[test]
fn pa_decl_dependency_constituent_and_unsupported_answers() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    let r = retain_pa(&raw, &limits(), &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let before = a.live();
    let q = open_session(&r, &c, &mut a).unwrap();
    let cores = checked_cores(&r, &mut a).unwrap();
    let mut b = Account::open(budget()).unwrap();
    let names = g3::source::admit(&raw, &gl(), &mut b).unwrap();

    // Monoid: the exact empty direct set, its 3-name group kept separate, a one-name closure.
    let m = found(q.resolve(&frame(&[b"Monoid"]), &mut a).unwrap());
    assert_eq!(m, 1755);
    let d = q.declaration(m, &mut a).unwrap();
    assert_eq!(d.key, q.key());
    assert_eq!(d.name, m);
    assert_eq!(d.kind, RetainedDeclarationKind::Inductive);
    let line = r.wire_lines()[(d.wire_line - 1) as usize];
    assert_eq!(d.record, line);
    let rec = &raw[line.start as usize..(line.start + line.len) as usize];
    assert_eq!(*rec.last().unwrap(), b'\n');
    assert_eq!(d.value, None);
    let deps = q.dependencies(&d, &mut a).unwrap();
    assert!(
        deps.direct.is_empty(),
        "Monoid's type names no other constant"
    );
    assert_eq!(deps.group, MONOID_GROUP);
    assert_eq!(deps.edges, 3);
    let closure = q.closure(&d, &mut a).unwrap();
    assert_eq!(closure.declared, [m]);
    assert!(closure.external.is_empty());
    assert_eq!(closure.edges, 0);
    closure.release(&mut a);
    deps.release(&mut a);

    let gaps = q.unsupported_fields(&d, &mut a).unwrap();
    let expected: Vec<_> = c
        .rows()
        .iter()
        .filter(|row| match row.key {
            g3::census::RowKey::DeclarationMetadata { name, .. } => {
                name == m && !matches!(row.observation, FieldObservation::Present(_))
            }
            g3::census::RowKey::Field { owner, index } => {
                owner == m && MONOID_RETAINED_FIELDS.contains(&index)
            }
            _ => false,
        })
        .copied()
        .collect();
    assert_eq!(
        gaps.rows, expected,
        "every non-present field and every retained NPow field, in census order"
    );
    gaps.release(&mut a);

    // Both selected classes answer their complete checked constituents (G3 output 0 SG, 1 MON).
    let x = cores.checked().extraction();
    let s = found(q.resolve(&frame(&[b"Semigroup"]), &mut a).unwrap());
    let ds = q.declaration(s, &mut a).unwrap();
    for (decl, output, templates) in [(&ds, 0usize, 3usize), (&d, 1, 6)] {
        let ConstituentAnswer::Core(k) = q.constituents(decl, &cores, &mut a).unwrap() else {
            panic!("a selected class has checked constituents")
        };
        assert_eq!(
            (k.key, k.name, k.output),
            (q.key(), decl.name, output as u8)
        );
        assert_eq!(k.structure, x.structure(output).key());
        assert_eq!(k.declaration, x.declaration(output));
        assert_eq!(k.declaration_receipt, x.declaration_receipt(output));
        assert_eq!(k.declaration_receipt.declaration(), k.declaration);
        assert_eq!(k.declaration_receipt.structure(), k.structure);
        assert_eq!(k.templates, x.templates(output));
        assert_eq!(k.templates.len(), templates);
        let e = x.evidence(output);
        assert_eq!(
            (k.class, k.fields, &k.operations, &k.laws),
            (e.class, e.fields, &e.operations, &e.laws)
        );
        assert_eq!(k.paths, x.paths());
        ConstituentAnswer::Core(k).release(&mut a);
    }
    // SOURCE (g3 tests.rs G01/G02): SG's templates are MON's sort, multiplication and associativity.
    assert_eq!(
        x.templates(0),
        [x.templates(1)[0], x.templates(1)[1], x.templates(1)[3]]
    );
    assert_eq!(x.paths().len(), 6, "both helpers' checked paths");

    // Monoid.mk: 20 direct names (self excluded) in structured-name order, 83-name closure.
    let mk = found(q.resolve(&frame(&[b"Monoid", b"mk"]), &mut a).unwrap());
    assert_eq!(mk, 1907);
    let dk = q.declaration(mk, &mut a).unwrap();
    assert_eq!(dk.kind, RetainedDeclarationKind::Constructor);
    let deps = q.dependencies(&dk, &mut a).unwrap();
    assert_eq!(index_sorted(&deps.direct), MK_DIRECT);
    assert!(!deps.direct.contains(&mk));
    assert!(
        deps.direct
            .windows(2)
            .all(|w| path(&names, w[0]) < path(&names, w[1])),
        "direct dependencies are in complete structured-name order"
    );
    assert!(
        deps.group.contains(&m),
        "a constructor's group names its inductive"
    );
    let closure = q.closure(&dk, &mut a).unwrap();
    assert_eq!(closure.declared, MK_CLOSURE);
    assert!(closure.external.is_empty());
    closure.release(&mut a);
    deps.release(&mut a);

    // Nat.rec lists itself in its rules: self is excluded and the order is Nat, Nat.succ, Nat.zero.
    let nr = found(q.resolve(&frame(&[b"Nat", b"rec"]), &mut a).unwrap());
    assert_eq!(nr, 60);
    let dn = q.declaration(nr, &mut a).unwrap();
    assert_eq!(dn.kind, RetainedDeclarationKind::Recursor);
    let deps = q.dependencies(&dn, &mut a).unwrap();
    assert_eq!(deps.direct, [56, 58, 57]);
    deps.release(&mut a);

    // Lean.Syntax.rec_2: a real recursor cycle 1723 -> 1734 -> 1735 -> 1723 terminates.
    let r2 = found(
        q.resolve(&frame(&[b"Lean", b"Syntax", b"rec_2"]), &mut a)
            .unwrap(),
    );
    assert_eq!(r2, 1723);
    let d2 = q.declaration(r2, &mut a).unwrap();
    assert_eq!(d2.wire_line, 10420);
    let deps = q.dependencies(&d2, &mut a).unwrap();
    assert_eq!(index_sorted(&deps.direct), REC2_DIRECT);
    let closure = q.closure(&d2, &mut a).unwrap();
    assert_eq!(closure.declared, REC2_CLOSURE);
    assert!(closure.external.is_empty());
    closure.release(&mut a);
    deps.release(&mut a);

    // A non-class declaration has no checked core: no constituent is fabricated.
    assert_eq!(
        q.constituents(&dk, &cores, &mut a).unwrap(),
        ConstituentAnswer::Unsupported(Unsupported::NotSelectedCore)
    );

    assert_eq!(
        q.resolve(&frame(&[b"NoSuchDeclarationName"]), &mut a)
            .unwrap(),
        NameLookup::Unsupported(Unsupported::NotInSource)
    );
    names.release(&mut b);
    cores.release(&mut a);
    q.close(&mut a);
    assert_eq!(a.live(), before);
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_wrong_source_numeric_name_receiver_and_universe_refuse() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    // SOURCE: Only the complete pinned corpus can be retained, so no other source has a session.
    let prefix = fs::read(fixture("monoid_a_prefix679.ndjson")).unwrap();
    assert!(retain_pa(&prefix, &limits(), &gl(), &mut a).is_err());
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    let r = retain_pa(&raw, &limits(), &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let q = open_session(&r, &c, &mut a).unwrap();
    let other = open_session(&r, &c, &mut a).unwrap();
    assert_ne!(q.key(), other.key());

    let mut numeric = 1u64.to_le_bytes().to_vec();
    numeric.push(1);
    numeric.extend_from_slice(&7u64.to_le_bytes());
    assert_eq!(
        q.resolve(&numeric, &mut a).unwrap(),
        NameLookup::Unsupported(Unsupported::NumericNameSegment)
    );
    let mut bad_tag = 1u64.to_le_bytes().to_vec();
    bad_tag.push(2);
    assert!(q.resolve(&bad_tag, &mut a).is_err());

    let m = found(q.resolve(&frame(&[b"Monoid"]), &mut a).unwrap());
    let s = found(q.resolve(&frame(&[b"Semigroup"]), &mut a).unwrap());
    let d = q.declaration(m, &mut a).unwrap();
    let e = q.declaration(s, &mut a).unwrap();
    // A different receiver cannot reuse the answer.
    assert_eq!(
        other.dependencies(&d, &mut a).unwrap_err(),
        PaError::Context
    );
    // Wrong source identity, limits, index, tag, universe or record placement all refuse.
    let mut cases = Vec::new();
    let mut x = d;
    x.key.corpus.sha256[0] ^= 1;
    cases.push(x);
    let mut x = d;
    x.key.limits.query_nodes -= 1;
    cases.push(x);
    let mut x = d;
    x.name = e.name;
    cases.push(x);
    let mut x = d;
    x.kind = RetainedDeclarationKind::Definition;
    cases.push(x);
    let mut x = d;
    x.level_params.len += 1;
    cases.push(x);
    let mut x = d;
    x.record.len -= 1;
    cases.push(x);
    let mut x = d;
    x.kernel = e.kernel;
    cases.push(x);
    let cores = checked_cores(&r, &mut a).unwrap();
    for x in cases {
        let live = a.live();
        assert_eq!(
            q.constituents(&x, &cores, &mut a).unwrap_err(),
            PaError::Context
        );
        assert_eq!(q.dependencies(&x, &mut a).unwrap_err(), PaError::Context);
        assert_eq!(
            q.unsupported_fields(&x, &mut a).unwrap_err(),
            PaError::Context
        );
        assert_eq!(
            q.encode_query_value(&x, &mut a).unwrap_err(),
            PaError::Context
        );
        assert_eq!(a.live(), live);
    }
    // Checked cores of other G3 limits are not this session's: the answer refuses.
    let mut wide = gl();
    wide.receipt_bytes -= 1;
    let mut b = Account::open(budget()).unwrap();
    let r2 = retain_pa(&raw, &limits(), &wide, &mut b).unwrap();
    let foreign = checked_cores(&r2, &mut b).unwrap();
    let live = a.live();
    assert_eq!(
        q.constituents(&d, &foreign, &mut a).unwrap_err(),
        PaError::Context
    );
    assert_eq!(a.live(), live);
    foreign.release(&mut b);
    release_retained(r2, &mut b);
    assert_eq!(b.live(), REFUSAL_BYTES as u64);
    cores.release(&mut a);
    other.close(&mut a);
    q.close(&mut a);
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_no_fabricated_model_or_complete_monoid() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    let r = retain_pa(&raw, &limits(), &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let q = open_session(&r, &c, &mut a).unwrap();
    let cores = checked_cores(&r, &mut a).unwrap();
    // A Bool occurrence or a dictionary (helper) is not a model: no checked core answers for it.
    match q.resolve(&frame(&[b"Bool"]), &mut a).unwrap() {
        NameLookup::Found(n) => {
            let d = q.declaration(n, &mut a).unwrap();
            assert_eq!(
                q.constituents(&d, &cores, &mut a).unwrap(),
                ConstituentAnswer::Unsupported(Unsupported::NotSelectedCore)
            );
        }
        other => assert_eq!(other, NameLookup::Unsupported(Unsupported::NotDeclared)),
    }
    for helper in [
        &[b"Monoid" as &[u8], b"toSemigroup"],
        &[b"Monoid" as &[u8], b"toMulOneClass"],
    ] {
        let n = found(q.resolve(&frame(helper), &mut a).unwrap());
        let d = q.declaration(n, &mut a).unwrap();
        assert_eq!(
            q.constituents(&d, &cores, &mut a).unwrap(),
            ConstituentAnswer::Unsupported(Unsupported::NotSelectedCore)
        );
    }
    // Monoid's checked core is not a complete Monoid: NPow stays present-unsupported, outside
    // every operation slot and law, and is reported as unsupported.
    let m = found(q.resolve(&frame(&[b"Monoid"]), &mut a).unwrap());
    let d = q.declaration(m, &mut a).unwrap();
    let ConstituentAnswer::Core(k) = q.constituents(&d, &cores, &mut a).unwrap() else {
        panic!("Monoid has checked constituents")
    };
    assert_eq!(k.fields, 8);
    assert_eq!((k.operations.len(), k.laws.len()), (2, 3));
    let retained = |f: u64| MONOID_RETAINED_FIELDS.contains(&(f as u32));
    assert!(!k.operations.iter().any(|s| retained(s.field)));
    assert!(!k.laws.iter().any(|l| retained(l.field)));
    ConstituentAnswer::Core(k).release(&mut a);
    let gaps = q.unsupported_fields(&d, &mut a).unwrap();
    let fields: Vec<u32> = gaps
        .rows
        .iter()
        .filter_map(|row| match row.key {
            g3::census::RowKey::Field { owner, index } if owner == m => {
                assert_eq!(
                    row.disposition,
                    g3::census::Disposition::RetainedUnsupported
                );
                Some(index)
            }
            _ => None,
        })
        .collect();
    assert_eq!(fields, MONOID_RETAINED_FIELDS);
    gaps.release(&mut a);
    // SOURCE: pa::query has no model, inequality or admission entry; the checked core is
    // ForeignExport-anchored G3 output, not an admitted or published structure.
    assert_eq!(cores.checked().anchor().kind, AnchorKind::ForeignExport);
    cores.release(&mut a);
    q.close(&mut a);
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_query_dag_closure_output_and_cache_scope_are_bounded() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    // SOURCE: cache_bytes is 0 throughout: no query result is cached or reused across calls.
    // The positive root is Monoid.mk (nonempty direct set, 83-name closure).
    let measure = |l: PaLimits| {
        let mut a = Account::open(budget()).unwrap();
        let r = retain_pa(&raw, &l, &gl(), &mut a).unwrap();
        let c = collect_census(&r, &[], None, &mut a).unwrap();
        let before = a.live();
        let q = open_session(&r, &c, &mut a).unwrap();
        let mk = found(q.resolve(&frame(&[b"Monoid", b"mk"]), &mut a).unwrap());
        let d = q.declaration(mk, &mut a).unwrap();
        let got = q.closure(&d, &mut a).map(|x| {
            let v = (x.declared.clone(), x.external.clone(), x.nodes, x.edges);
            x.release(&mut a);
            v
        });
        let refusal = a.refusal();
        let enc = q.encode_query_value(&d, &mut a).map(|b| {
            let n = b.bytes().len();
            b.release(&mut a);
            n
        });
        q.close(&mut a);
        assert_eq!(
            a.live(),
            before,
            "no partial closure or output is left live"
        );
        c.release(&mut a);
        release_retained(r, &mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        (got, refusal, enc)
    };
    let (full, _, enc) = measure(limits());
    let (declared, external, nodes, edges) = full.unwrap();
    assert_eq!(declared, MK_CLOSURE);
    assert!(external.is_empty());
    assert!(nodes > 0 && edges > 0);
    let enc = enc.unwrap();
    assert_eq!(enc, 8 + 55 * 8);
    for short in [false, true] {
        let mut l = limits();
        l.query_nodes = nodes - u64::from(short);
        let (got, refusal, _) = measure(l);
        if short {
            assert_eq!(got.unwrap_err(), PaError::Refused(refusal.unwrap()));
            assert_eq!(
                refusal.unwrap().counter(),
                ExternalBound::PaQueryNodes.code()
            );
        } else {
            let (d2, e2, n2, _) = got.unwrap();
            assert_eq!((d2, e2, n2), (declared.clone(), external.clone(), nodes));
        }
        let mut l = limits();
        l.dependency_edges = edges - u64::from(short);
        let (got, refusal, _) = measure(l);
        if short {
            assert!(got.is_err(), "no truncated closure success");
            assert_eq!(
                refusal.unwrap().counter(),
                ExternalBound::PaDependencyEdges.code()
            );
        } else {
            assert_eq!(got.unwrap().0, declared);
        }
        let mut l = limits();
        l.query_output_bytes = enc as u64 - u64::from(short);
        let (_, _, got) = measure(l);
        if short {
            assert!(
                matches!(got, Err(PaError::Refused(f)) if f.counter() == ExternalBound::PaQueryOutputBytes.code())
            );
        } else {
            assert_eq!(got.unwrap(), enc);
        }
    }
}

/// One session, fresh checked cores and Monoid's constituents, all released; the result and the
/// live total before the session, after it, and the account.
fn core_overlap(raw: &[u8], l: Limits) -> (Result<(), PaError>, u64, u64, Account) {
    let mut a = Account::open(l).unwrap();
    let r = retain_pa(raw, &limits(), &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let before = a.live();
    let got = open_session(&r, &c, &mut a).and_then(|q| {
        let inner = checked_cores(&r, &mut a).and_then(|cores| {
            let answered = q
                .declaration(1755, &mut a)
                .and_then(|d| q.constituents(&d, &cores, &mut a))
                .map(|k| {
                    assert!(matches!(k, ConstituentAnswer::Core(_)));
                    k.release(&mut a)
                });
            cores.release(&mut a);
            answered
        });
        q.close(&mut a);
        inner
    });
    let after = a.live();
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    (got, before, after, a)
}

#[test]
fn pa_checked_core_overlap_first_status_cleanup() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    // SOURCE: The P4C overlap is the session's admitted source, G3's whole import and the copied
    // constituents, all live together; the last charges are the constituents' writes.
    let (got, before, after, measured) = core_overlap(&raw, budget());
    got.unwrap();
    assert_eq!(after, before);
    for counter in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Live,
    ] {
        let exact = if counter == CounterId::Live {
            measured.live_peak()
        } else {
            measured.spent(counter)
        };
        for short in [false, true] {
            let mut l = budget();
            let n = exact - u64::from(short);
            match counter {
                CounterId::Work => l.work = n,
                CounterId::Read => l.read = n,
                CounterId::Compare => l.compare = n,
                CounterId::Output => l.output = n,
                _ => l.live = n,
            }
            let (got, before, after, a) = core_overlap(&raw, l);
            assert_eq!(got.is_err(), short);
            assert_eq!(
                after, before,
                "no checked core or partial answer is left live"
            );
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(first.counter(), counter.code());
                assert_eq!(got.unwrap_err(), PaError::Refused(first));
            }
        }
    }
}

#[test]
fn pa_native_lean_publication_stays_unsupported() {
    // SOURCE: The native snapshot and source-fidelity guards admit only SyntheticFixture anchors,
    // and no P-A source names the snapshot or fidelity entrance.
    const SNAPSHOT: &str = include_str!("../../master_graph_types/src/composition/snapshot.rs");
    const RECONSTRUCT: &str =
        include_str!("../../master_graph_types/src/composition/reconstruct.rs");
    assert_eq!(
        SNAPSHOT
            .matches("if anchor.kind != syntax::AnchorKind::SyntheticFixture {")
            .count(),
        1
    );
    assert_eq!(
        RECONSTRUCT
            .matches("if parts.anchor != AnchorKind::SyntheticFixture {")
            .count(),
        1
    );
    for src in [
        include_str!("../src/pa/mod.rs"),
        include_str!("../src/pa/query.rs"),
        include_str!("../src/pa/dependencies.rs"),
        include_str!("../src/pa/replay.rs"),
    ] {
        assert!(!src.contains("snapshot") && !src.contains("check_source_fidelity"));
    }
    // The checked cores are ForeignExport-anchored, so neither guard admits them.
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    let r = retain_pa(&raw, &limits(), &gl(), &mut a).unwrap();
    let cores = checked_cores(&r, &mut a).unwrap();
    assert_eq!(cores.checked().anchor().kind, AnchorKind::ForeignExport);
    for output in 0..2 {
        assert_eq!(
            cores
                .checked()
                .extraction()
                .declaration_receipt(output)
                .anchor(),
            AnchorKind::ForeignExport
        );
    }
    cores.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_fixed_probes_delegate_to_public_queries() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    let r = retain_pa(&raw, &limits(), &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let selection = frame(&[b"Monoid"]);
    let fixed = fixed_probes(&r, &c, &selection, &mut a).unwrap();
    let q = open_session(&r, &c, &mut a).unwrap();
    // SOURCE: Each fixed declaration value is the public declaration answer's complete fields
    // plus its exact retained record; the source group is the public wire group.
    let decls = |kind: FixedProbe| {
        let v = fixed.probe(kind).value;
        let (count, len) = (word(v, 8), word(v, 16) as usize);
        assert_eq!(word(v, 0), kind as u64);
        assert_eq!(v.len(), 24 + len);
        let mut out = Vec::new();
        let mut at = 24;
        for _ in 0..count {
            let w: Vec<u64> = (0..6).map(|i| word(v, at + 8 * i)).collect();
            // The record length is read before `w` moves into `out` (0200's E0382).
            let len = w[5] as usize;
            let rec = &v[at + 48..at + 48 + len];
            out.push((w, rec.to_vec()));
            at += 48 + len;
        }
        assert_eq!(at, v.len());
        out
    };
    for (kind, path) in [
        (FixedProbe::Semigroup, b"Semigroup" as &[u8]),
        (FixedProbe::Monoid, b"Monoid"),
    ] {
        let values = decls(kind);
        assert_eq!(values.len(), 1);
        let (w, rec) = &values[0];
        let n = found(q.resolve(&frame(&[path]), &mut a).unwrap());
        let d = q.declaration(n, &mut a).unwrap();
        assert_eq!(
            w[..5],
            [
                d.name as u64,
                d.wire_line as u64,
                d.block as u64,
                d.member as u64,
                tag(d.kind)
            ]
        );
        assert_eq!(
            &rec[..],
            &raw[d.record.start as usize..(d.record.start + d.record.len) as usize]
        );
    }
    let m = found(q.resolve(&frame(&[b"Monoid"]), &mut a).unwrap());
    let block = q.declaration(m, &mut a).unwrap().block;
    let group = q.wire_group(block, &mut a).unwrap();
    let names: Vec<u32> = decls(FixedProbe::SourceGroup)
        .iter()
        .map(|(w, _)| w[0] as u32)
        .collect();
    assert_eq!(group.names, names);
    group.release(&mut a);
    q.close(&mut a);
    fixed.release(&mut a);
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

/// PROPOSED: P23-F01 own controls; NOT RUN unless bound native receipts say so.
mod p23_entry {
    use super::*;
    use lean_transpiler::pa::{PaCensus, RetainedPaCorpus};
    use master_graph_types::composition::meter::Event;

    const COUNTERS: [CounterId; 8] = [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
        CounterId::Candidates,
    ];

    #[derive(Clone, Copy, Debug)]
    enum Mismatch {
        Pa,
        G3,
    }

    fn snapshot(a: &Account) -> [u64; 8] {
        COUNTERS.map(|id| a.spent(id))
    }

    fn prefix(
        raw: &[u8],
        mismatch: Mismatch,
        a: &mut Account,
    ) -> (RetainedPaCorpus, RetainedPaCorpus, PaCensus) {
        let r1 = retain_pa(raw, &limits(), &gl(), a).unwrap();
        let mut p2 = limits();
        let mut g2 = gl();
        match mismatch {
            Mismatch::Pa => p2.query_nodes += 1,
            Mismatch::G3 => g2.memo_result_bytes -= 1,
        }
        let r2 = retain_pa(raw, &p2, &g2, a).unwrap();
        let c2 = collect_census(&r2, &[], None, a).unwrap();
        assert_eq!(a.refusal(), None);
        (r1, r2, c2)
    }

    fn release(r1: RetainedPaCorpus, r2: RetainedPaCorpus, c2: PaCensus, a: &mut Account) {
        c2.release(a);
        release_retained(r2, a);
        release_retained(r1, a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
    }

    fn measured(raw: &[u8], mismatch: Mismatch) -> ([u64; 8], [u64; 8]) {
        let mut a = Account::open(budget()).unwrap();
        let (r1, r2, c2) = prefix(raw, mismatch, &mut a);
        let before = snapshot(&a);
        assert_eq!(
            open_session(&r1, &c2, &mut a).unwrap_err(),
            PaError::Context
        );
        assert_eq!(a.refusal(), None);
        assert_eq!(a.live(), before[6]);
        let after = snapshot(&a);
        let delta = std::array::from_fn(|i| after[i] - before[i]);
        eprintln!("P23_ENTRY {mismatch:?} prefix={before:?} debit={delta:?}");
        release(r1, r2, c2, &mut a);
        (before, delta)
    }

    fn ceiling(l: &mut Limits, counter: CounterId, n: u64) {
        match counter {
            CounterId::Work => l.work = n,
            CounterId::Read => l.read = n,
            CounterId::Compare => l.compare = n,
            CounterId::Output => l.output = n,
            _ => panic!("unsupported cumulative cut"),
        }
    }

    fn denied_entry(
        raw: &[u8],
        mismatch: Mismatch,
        measured: ([u64; 8], [u64; 8]),
        counter: CounterId,
        remaining: u64,
    ) {
        let (expected_prefix, full) = measured;
        let index = counter.code() as usize;
        let mut l = budget();
        ceiling(&mut l, counter, expected_prefix[index] + remaining);
        let mut a = Account::open(l).unwrap();
        let (r1, r2, c2) = prefix(raw, mismatch, &mut a);
        assert_eq!(
            snapshot(&a),
            expected_prefix,
            "deterministic same-account prefix"
        );
        let error = open_session(&r1, &c2, &mut a).unwrap_err();
        let first = match error {
            PaError::Refused(first) => first,
            other => panic!("P23 missing precharge: expected {counter:?}, got {other:?}"),
        };
        assert_eq!(first.counter(), counter.code());
        assert_eq!(first.event_code(), Event::PaQueryRead.code());
        let reserved_work = 2;
        let accepted = expected_prefix[index]
            + if counter == CounterId::Work {
                reserved_work
            } else {
                0
            };
        let denied = full[index]
            - if counter == CounterId::Work {
                reserved_work
            } else {
                0
            };
        assert_eq!(first.accepted(), accepted);
        assert_eq!(first.denied(), denied);
        assert_eq!(first.ceiling(), expected_prefix[index] + remaining);
        assert_eq!(a.refusal(), Some(first));
        let after = snapshot(&a);
        let mut expected_after = expected_prefix;
        expected_after[0] += reserved_work;
        expected_after[5] += full[5];
        assert_eq!(
            after, expected_after,
            "failed debit is atomic, storage live restored"
        );
        assert_eq!(
            open_session(&r2, &c2, &mut a).unwrap_err(),
            PaError::Refused(first)
        );
        assert_eq!(
            snapshot(&a),
            after,
            "sticky first record; retry changes no counters"
        );
        release(r1, r2, c2, &mut a);
        assert_eq!(a.refusal(), Some(first));
        eprintln!("P23_CUT {mismatch:?} {counter:?} remaining={remaining} first={first:?}");
    }

    #[test]
    fn pa_p23_entry_read_precedes_context() {
        let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
        let m = measured(&raw, Mismatch::Pa);
        denied_entry(&raw, Mismatch::Pa, m, CounterId::Read, 0);
    }

    #[test]
    fn pa_p23_entry_compare_precedes_context() {
        let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
        let m = measured(&raw, Mismatch::Pa);
        denied_entry(&raw, Mismatch::Pa, m, CounterId::Compare, 0);
    }

    #[test]
    fn pa_p23_entry_g3_mismatch_precedes_context() {
        let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
        let m = measured(&raw, Mismatch::G3);
        denied_entry(&raw, Mismatch::G3, m, CounterId::Read, 0);
        denied_entry(&raw, Mismatch::G3, m, CounterId::Compare, 0);
    }

    #[test]
    fn pa_p23_entry_exact_and_one_short_debits() {
        let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
        let m = measured(&raw, Mismatch::Pa);
        assert!(m.1[1] > 528, "complete local entry, beyond policy operands");
        assert_eq!(m.1[2], 528, "all 13 + 20 policy fields, both operands");
        assert!(m.1[3] > 0, "session construction writes are funded");
        assert_eq!(m.1[0], 49, "reserve W2 plus 47 entry operations");
        assert!(m.1[5] > 0);
        assert_eq!(m.1[4], 0);
        assert_eq!(m.1[6], 0);
        assert_eq!(m.1[7], 0);
        for counter in [
            CounterId::Work,
            CounterId::Read,
            CounterId::Compare,
            CounterId::Output,
        ] {
            let i = counter.code() as usize;
            denied_entry(&raw, Mismatch::Pa, m, counter, m.1[i] - 1);
            let mut l = budget();
            ceiling(&mut l, counter, m.0[i] + m.1[i]);
            let mut a = Account::open(l).unwrap();
            let (r1, r2, c2) = prefix(&raw, Mismatch::Pa, &mut a);
            assert_eq!(snapshot(&a), m.0);
            assert_eq!(
                open_session(&r1, &c2, &mut a).unwrap_err(),
                PaError::Context
            );
            assert_eq!(a.refusal(), None);
            assert_eq!(snapshot(&a), std::array::from_fn(|j| m.0[j] + m.1[j]));
            release(r1, r2, c2, &mut a);
        }
        // SOURCE: A live ceiling must also admit the prefix's historical peak.
        // Pad its live baseline lawfully, then leave exactly F or F-1 for SESSION.
        let mut probe = Account::open(budget()).unwrap();
        let (r1, r2, c2) = prefix(&raw, Mismatch::Pa, &mut probe);
        let frame = m.1[5] / 2;
        assert_eq!(m.1[5] % 2, 0);
        let live_cap = probe.live_peak() + frame;
        release(r1, r2, c2, &mut probe);
        for short in [false, true] {
            let mut l = budget();
            l.live = live_cap;
            let mut a = Account::open(l).unwrap();
            let (r1, r2, c2) = prefix(&raw, Mismatch::Pa, &mut a);
            let padding = live_cap - a.live() - frame + u64::from(short);
            a.reserve(Event::PaSessionBorrow, padding).unwrap();
            let before = snapshot(&a);
            let error = open_session(&r1, &c2, &mut a).unwrap_err();
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(error, PaError::Refused(first));
                assert_eq!(first.counter(), CounterId::Live.code());
                assert_eq!(first.event_code(), Event::PaSessionBorrow.code());
                assert_eq!(first.accepted(), before[6]);
                assert_eq!(first.denied(), frame);
                assert_eq!(first.ceiling(), live_cap);
                assert_eq!(snapshot(&a), before, "failed reservation is atomic");
            } else {
                assert_eq!(error, PaError::Context);
                assert_eq!(a.refusal(), None);
                assert_eq!(a.live(), before[6]);
            }
            a.release(padding);
            release(r1, r2, c2, &mut a);
        }
        for short in [false, true] {
            let mut l = budget();
            l.allowance = m.0[5] + m.1[5] - u64::from(short);
            let mut a = Account::open(l).unwrap();
            let (r1, r2, c2) = prefix(&raw, Mismatch::Pa, &mut a);
            assert_eq!(snapshot(&a), m.0);
            let error = open_session(&r1, &c2, &mut a).unwrap_err();
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(error, PaError::Refused(first));
                assert_eq!(first.counter(), CounterId::Allowance.code());
                assert_eq!(first.event_code(), Event::PaSessionBorrow.code());
                assert_eq!(first.accepted(), m.0[5]);
                assert_eq!(first.denied(), m.1[5]);
                assert_eq!(first.ceiling(), l.allowance);
                assert_eq!(snapshot(&a), m.0);
            } else {
                assert_eq!(error, PaError::Context);
                assert_eq!(a.refusal(), None);
                assert_eq!(a.live(), m.0[6]);
            }
            release(r1, r2, c2, &mut a);
        }
    }

    #[test]
    fn pa_p23_entry_generous_mismatch_and_matching_close() {
        let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
        for mismatch in [Mismatch::Pa, Mismatch::G3] {
            let mut a = Account::open(budget()).unwrap();
            let (r1, r2, c2) = prefix(&raw, mismatch, &mut a);
            let before = a.live();
            assert_eq!(
                open_session(&r1, &c2, &mut a).unwrap_err(),
                PaError::Context
            );
            assert_eq!(a.live(), before);
            assert_eq!(a.refusal(), None);
            let q1 = open_session(&r2, &c2, &mut a).unwrap();
            let q2 = open_session(&r2, &c2, &mut a).unwrap();
            assert_eq!(q1.key().corpus, r2.locator());
            assert_eq!(q1.key().limits, *r2.limits());
            assert_eq!(q1.key().g3_limits, *r2.g3_limits());
            assert_eq!(q1.key().census_rows, c2.rows().len() as u64);
            assert_ne!(q1.key().receiver, q2.key().receiver);
            q2.close(&mut a);
            q1.close(&mut a);
            assert_eq!(a.live(), before);
            assert_eq!(a.refusal(), None);
            release(r1, r2, c2, &mut a);
        }
    }

    #[test]
    fn pa_p23_entry_funded_then_source_refusal_cleans_up() {
        let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
        let m = measured(&raw, Mismatch::Pa);
        let mut l = budget();
        l.read = m.0[1] + m.1[1];
        let mut a = Account::open(l).unwrap();
        let (r1, r2, c2) = prefix(&raw, Mismatch::Pa, &mut a);
        assert_eq!(snapshot(&a), m.0);
        let before = a.live();
        let error = open_session(&r2, &c2, &mut a).unwrap_err();
        let first = a.refusal().unwrap();
        assert_eq!(error, PaError::Refused(first));
        assert_eq!(first.counter(), CounterId::Read.code());
        assert_eq!(first.event_code(), Event::SourceAnchorHash.code());
        assert_eq!(first.accepted(), l.read);
        assert_eq!(first.denied(), raw.len() as u64);
        assert_eq!(first.ceiling(), l.read);
        assert_eq!(a.live(), before);
        release(r1, r2, c2, &mut a);
        assert_eq!(a.refusal(), Some(first));
    }
}
