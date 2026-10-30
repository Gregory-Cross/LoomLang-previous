//! PROPOSED: P4Q own controls E01 (declaration/dependency/unsupported portions), E02, E04 and the
//! fixed-probe delegation control. NOT RUN unless the exact-image native receipt says so.
//! E01's constituent portion is explicitly incomplete until P4C: constituents() answers
//! ConstituentsPendingP4C and nothing here fabricates a checked core.
use lean_transpiler::{
    g3,
    pa::{
        FieldObservation, PaError, PaLimits, RetainedDeclarationKind,
        census::collect_census,
        query::{NameLookup, Unsupported, open_session},
        replay::{FixedProbe, fixed_probes},
        retention::{release_retained, retain_pa},
    },
};
use master_graph_types::composition::meter::{Account, ExternalBound, Limits, REFUSAL_BYTES};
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

#[test]
fn pa_decl_dependency_and_unsupported_answers() {
    let raw = fs::read(fixture("monoid_a.ndjson")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    let r = retain_pa(&raw, &limits(), &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let before = a.live();
    let q = open_session(&r, &c, &mut a).unwrap();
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
        .filter(|row| {
            matches!(row.key, g3::census::RowKey::DeclarationMetadata { name, .. } if name == m)
                && !matches!(row.observation, FieldObservation::Present(_))
        })
        .copied()
        .collect();
    assert_eq!(
        gaps.rows, expected,
        "every non-present field, in census order"
    );
    gaps.release(&mut a);
    assert_eq!(
        q.constituents(&d, &mut a).unwrap(),
        Unsupported::ConstituentsPendingP4C
    );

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

    assert_eq!(
        q.resolve(&frame(&[b"NoSuchDeclarationName"]), &mut a)
            .unwrap(),
        NameLookup::Unsupported(Unsupported::NotInSource)
    );
    names.release(&mut b);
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
    for x in cases {
        let live = a.live();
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
    other.close(&mut a);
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
