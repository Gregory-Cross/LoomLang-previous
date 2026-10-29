//! G2 owning tests for the lean4export NDJSON 3.1.0 decoder.
//!
//! SOURCE: The committed full P-A fixture is `fixtures/monoid_a.ndjson`: 658,119 bytes,
//! 11,756 records and 444 expanded declarations, with FULL_SHA256 pinned below.
//! `fixtures/monoid_a_prefix679.ndjson` remains the separate 679-line prefix control.
//! SOURCE: Captured Lean/export metadata is data, not a measured installed producer or Mathlib checkout.
//! PROPOSED: `full_capture_is_pinned_and_mandatory` always includes the full fixture and never skips.
//! The legacy environment-selected `full_capture_when_available` remains an optional extra control.

use lean_transpiler::json::JsonErrorKind;
use lean_transpiler::ndjson::{self, DecodeErrorKind, ExportFile, Table};
use lean_transpiler::normalized::{
    self, ExportGap, LeanDeclarationKind, LeanExecutionStatusV1, LeanExprRef, LeanKernelFactsV1,
    LeanNameRef, LeanQualifiedName, LeanTransparencyV1, NormalizeBudget, NormalizeError, Provided,
};

const SLICE: &[u8] = include_bytes!("fixtures/monoid_a_prefix679.ndjson");
const SLICE_SHA256: &str = "1602e1bada3285daa5c64d3949c7fe11301bcd01147ccd01a36a64f8ff76e5e1";
const FULL_SHA256: &str = "a1dc829d0410acbd99e6bbf0fc9e07f797674eebdbc8e0ffecf4544ac2f3ceec";
const FULL_ENV: &str = "LOOM_LEAN_MONOID_A";

/// Std-only SHA-256, checked by `sha256_matches_known_vectors`.
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn decode_err(input: &[u8]) -> ndjson::DecodeError {
    ndjson::decode(input).expect_err("input must be rejected")
}

fn name(text: &str) -> LeanQualifiedName {
    LeanQualifiedName::from_dotted(text)
}

fn names(texts: &[&str]) -> Vec<LeanQualifiedName> {
    texts.iter().map(|t| name(t)).collect()
}

fn slice_lines() -> Vec<&'static [u8]> {
    let mut lines: Vec<&[u8]> = SLICE.split(|&b| b == b'\n').collect();
    assert_eq!(lines.pop(), Some(&b""[..]), "fixture ends with a newline");
    lines
}

fn join(lines: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in lines {
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    out
}

fn with_extra_line(extra: &str) -> Vec<u8> {
    let mut input = SLICE.to_vec();
    input.extend_from_slice(extra.as_bytes());
    input.push(b'\n');
    input
}

fn round_trip(input: &[u8]) -> ExportFile {
    let decoded = ndjson::decode(input).expect("fixture decodes");
    let encoded = decoded.encode();
    assert!(
        encoded == input,
        "re-encoding must reproduce the input bytes"
    );
    assert_eq!(
        ndjson::decode(&encoded).expect("re-encoded decodes"),
        decoded
    );
    decoded
}

#[test]
fn sha256_matches_known_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn fixture_slice_bytes_are_pinned() {
    assert_eq!(SLICE.len(), 38_348);
    assert_eq!(
        sha256_hex(SLICE),
        SLICE_SHA256,
        "fixture bytes changed (line-ending conversion or edit)"
    );
}

#[test]
fn slice_decodes_round_trips_and_counts() {
    let export = round_trip(SLICE);
    assert_eq!(export.meta.exporter_name, "lean4export");
    assert_eq!(export.meta.exporter_version, "3.1.0");
    assert_eq!(export.meta.format_version, ndjson::FORMAT_VERSION);
    assert_eq!(export.meta.lean_version, "4.34.0");
    assert_eq!(
        export.meta.lean_githash,
        "293d5d0c0c3f3dded4688b3ccd6a33939ac5102b"
    );
    let census = export.census();
    assert_eq!(census.lines, 679);
    assert_eq!(census.name_records, 95);
    assert_eq!(census.level_records, 14);
    assert_eq!(census.expr_records, 548);
    assert_eq!(census.defs, 10);
    assert_eq!(census.thms, 3);
    assert_eq!(census.inductive_blocks, 8);
    assert_eq!(census.inductive_types, 8);
    assert_eq!(census.constructors, 9);
    assert_eq!(census.recursors, 8);
    assert_eq!(census.declarations, 38);
    assert_eq!((census.axioms, census.opaques, census.quots), (0, 0, 0));
    assert!(export.unresolved_constants().is_empty());
}

#[test]
fn slice_normalizes_semigroup_with_explicit_gaps() {
    let export = ndjson::decode(SLICE).expect("fixture decodes");
    let normalized = normalized::normalize(&export);
    assert_eq!(normalized.declarations.len(), 38);
    let numeric = (0..normalized.names.len())
        .map(|i| normalized.names.qualified(LeanNameRef(i as u32)))
        .filter(|n| {
            n.segments
                .iter()
                .any(|s| matches!(s, normalized::LeanNameSegmentV1::Numeric(_)))
        })
        .count();
    assert_eq!(numeric, 13, "numeric name segments are kept exactly");

    let artifact = &normalized.source_artifact;
    assert_eq!(&*artifact.lean_version, "4.34.0");
    assert_eq!(
        artifact.module_name,
        Provided::Absent(ExportGap::ModuleNotExported)
    );
    assert_eq!(
        artifact.package_name,
        Provided::Absent(ExportGap::PackageNotExported)
    );

    let semigroup = normalized
        .declaration(&name("Semigroup"))
        .expect("Semigroup");
    assert_eq!(semigroup.declaration_kind, LeanDeclarationKind::Inductive);
    assert_eq!(semigroup.universe_parameters.len(), 1);
    assert_eq!(semigroup.universe_parameters[0].name, name("u_2"));
    // F3: the unsplit telescope is an explicit absence, not an empty binder list.
    assert_eq!(
        semigroup.binders,
        Provided::Absent(ExportGap::TelescopePolicyUndecided)
    );
    assert!(matches!(
        normalized.exprs[semigroup.declared_type.0 as usize],
        normalized::LeanExprV1::Pi { .. }
    ));
    assert!(semigroup.body.is_none());
    assert!(semigroup.direct_dependencies.is_empty());
    let group = semigroup.declaration_group.as_ref().expect("group");
    assert_eq!(group.members.to_vec(), names(&["Semigroup"]));
    assert_eq!(group.ordinal, Some(0));
    assert_eq!(
        semigroup.attributes,
        Provided::Absent(ExportGap::AttributesNotExported)
    );
    assert_eq!(
        semigroup.instance_metadata,
        Provided::Absent(ExportGap::InstanceMetadataNotExported)
    );
    assert_eq!(
        semigroup.normalized_fingerprint,
        Provided::Absent(ExportGap::FingerprintContractUndecided)
    );
    assert_eq!(
        semigroup.kernel,
        LeanKernelFactsV1::InductiveType {
            num_params: 1,
            num_indices: 0,
            constructors: names(&["Semigroup.mk"]).into(),
            num_nested: 0,
            is_recursive: false,
            is_reflexive: false,
            is_unsafe: false,
        }
    );

    let mk = normalized.declaration(&name("Semigroup.mk")).expect("mk");
    assert_eq!(mk.declaration_kind, LeanDeclarationKind::Constructor);
    assert_eq!(
        mk.direct_dependencies.to_vec(),
        names(&["Eq", "HMul.hMul", "Mul", "Semigroup", "instHMul"])
    );
    assert_eq!(
        mk.kernel,
        LeanKernelFactsV1::Constructor {
            inductive: name("Semigroup"),
            index: 0,
            num_params: 1,
            num_fields: 2,
            is_unsafe: false,
        }
    );

    let to_mul = normalized
        .declaration(&name("Semigroup.toMul"))
        .expect("toMul");
    assert_eq!(to_mul.declaration_kind, LeanDeclarationKind::Definition);
    assert!(to_mul.body.is_some());
    assert_eq!(
        to_mul.direct_dependencies.to_vec(),
        names(&["Mul", "Semigroup"])
    );
    assert_eq!(
        to_mul.kernel,
        LeanKernelFactsV1::Definition {
            hints: ndjson::ReducibilityHints::Abbrev,
            safety: ndjson::DefSafety::Safe,
        }
    );
    // "safe" in the kernel record does not rule out noncomputable or meta.
    assert_eq!(
        to_mul.execution_status,
        Provided::Absent(ExportGap::ExecutionQualifiersNotExported)
    );
    assert_eq!(
        to_mul.transparency,
        Provided::Absent(ExportGap::ReducibilityStatusNotExported)
    );

    let assoc = normalized
        .declaration(&name("Semigroup.mul_assoc"))
        .expect("mul_assoc");
    assert_eq!(assoc.declaration_kind, LeanDeclarationKind::Theorem);
    assert_eq!(
        assoc.direct_dependencies.to_vec(),
        names(&[
            "Eq",
            "HMul.hMul",
            "Semigroup",
            "Semigroup.toMul",
            "instHMul"
        ])
    );
    for laws in ["MulOneClass", "MulOneClass.one_mul", "MulOneClass.mul_one"] {
        assert!(normalized.declaration(&name(laws)).is_some(), "{laws}");
    }
}

#[test]
fn full_capture_when_available() {
    let Some(path) = std::env::var_os(FULL_ENV) else {
        eprintln!("SKIPPED: set {FULL_ENV} to the monoid-A.ndjson capture (SHA-256 {FULL_SHA256})");
        return;
    };
    let bytes = std::fs::read(&path).expect("read the capture named by LOOM_LEAN_MONOID_A");
    check_full_capture(&bytes);
}

// PROPOSED: B05 owns the committed full fixture with no optional path/environment fallback.
#[test]
fn full_capture_is_pinned_and_mandatory() {
    let bytes = include_bytes!("fixtures/monoid_a.ndjson");
    assert_eq!(bytes.len(), 658_119);
    check_full_capture(bytes);
}

fn check_full_capture(bytes: &[u8]) {
    assert_eq!(
        sha256_hex(bytes),
        FULL_SHA256,
        "LOOM_LEAN_MONOID_A names a different file"
    );
    let export = round_trip(bytes);
    let census = export.census();
    assert_eq!(census.lines, 11_756);
    assert_eq!(census.name_records, 1_919);
    assert_eq!(census.level_records, 24);
    assert_eq!(census.expr_records, 9_484);
    assert_eq!(census.declarations, 444);
    assert_eq!(census.defs, 210);
    assert_eq!(census.thms, 68);
    assert_eq!(census.inductive_blocks, 50);
    assert_eq!(
        (
            census.inductive_types,
            census.constructors,
            census.recursors
        ),
        (50, 64, 52)
    );
    assert!(export.unresolved_constants().is_empty());
    let normalized = normalized::normalize(&export);
    assert_eq!(normalized.declarations.len(), 444);
    for member in [
        "Monoid",
        "Monoid.npow_zero",
        "Monoid.npow_succ",
        "Monoid.toSemigroup",
        "Monoid.toMulOneClass",
    ] {
        assert!(normalized.declaration(&name(member)).is_some(), "{member}");
    }
    let parent = normalized
        .declaration(&name("Monoid.toSemigroup"))
        .expect("toSemigroup");
    // The parent map is a plain kernel definition: structure info is not exported.
    assert_eq!(parent.declaration_kind, LeanDeclarationKind::Definition);
    // F2 witness (Codex F): `Nat.brecOn` reaches `PProd` only through a projection.
    let brec_on = normalized
        .declaration(&name("Nat.brecOn"))
        .expect("Nat.brecOn");
    assert!(
        brec_on.direct_dependencies.contains(&name("PProd")),
        "projection structure is a dependency"
    );
    eprintln!("CHECKED: full capture {FULL_SHA256}");
}

#[test]
fn rejects_wrong_format_version() {
    let text = String::from_utf8(SLICE.to_vec()).unwrap();
    let wrong = text.replacen(
        "\"format\":{\"version\":\"3.1.0\"}",
        "\"format\":{\"version\":\"3.0.0\"}",
        1,
    );
    assert_ne!(wrong, text);
    let err = decode_err(wrong.as_bytes());
    assert_eq!(err.line, 1);
    assert_eq!(
        err.kind,
        DecodeErrorKind::UnsupportedFormatVersion("3.0.0".to_owned())
    );
}

#[test]
fn rejects_unknown_records_tags_and_fields() {
    let err = decode_err(&with_extra_line(r#"{"bogus":{}}"#));
    assert_eq!(
        (err.line, err.kind),
        (680, DecodeErrorKind::UnknownRecord("bogus".to_owned()))
    );

    let err = decode_err(&with_extra_line(r#"{"ie":548,"weird":0}"#));
    assert_eq!(err.line, 680);
    assert!(
        matches!(&err.kind, DecodeErrorKind::UnknownTag { record: "expr", value, .. } if value == "weird")
    );

    let mut lines = slice_lines();
    let at = lines
        .iter()
        .position(|l| l.windows(22).any(|w| w == br#""binderInfo":"default""#))
        .expect("a binder line");
    let changed = String::from_utf8(lines[at].to_vec()).unwrap().replacen(
        r#""binderInfo":"default""#,
        r#""binderInfo":"weird""#,
        1,
    );
    lines[at] = changed.as_bytes();
    let err = decode_err(&join(&lines));
    assert_eq!(err.line, at + 1);
    assert!(matches!(
        &err.kind,
        DecodeErrorKind::UnknownTag { field: "binderInfo", value, .. } if value == "weird"
    ));

    let mut lines = slice_lines();
    let at = lines
        .iter()
        .position(|l| l.starts_with(br#"{"def":"#))
        .expect("a def line");
    let changed = String::from_utf8(lines[at].to_vec()).unwrap().replacen(
        r#""safety":"#,
        r#""extra":1,"safety":"#,
        1,
    );
    lines[at] = changed.as_bytes();
    let err = decode_err(&join(&lines));
    assert_eq!(err.line, at + 1);
    assert!(matches!(
        err.kind,
        DecodeErrorKind::UnexpectedKeys { record: "def", .. }
    ));
}

#[test]
fn rejects_out_of_range_and_forward_references() {
    let err = decode_err(&with_extra_line(r#"{"app":{"arg":0,"fn":9999},"ie":548}"#));
    assert_eq!(
        (err.line, err.kind),
        (
            680,
            DecodeErrorKind::DanglingReference {
                table: Table::Expr,
                index: 9999
            }
        )
    );
    // A node may not refer to itself or later lines.
    let err = decode_err(&with_extra_line(r#"{"app":{"arg":548,"fn":0},"ie":548}"#));
    assert_eq!(
        err.kind,
        DecodeErrorKind::DanglingReference {
            table: Table::Expr,
            index: 548
        }
    );
    let err = decode_err(&with_extra_line(r#"{"in":96,"str":{"pre":500,"str":"x"}}"#));
    assert_eq!(
        err.kind,
        DecodeErrorKind::DanglingReference {
            table: Table::Name,
            index: 500
        }
    );
    let err = decode_err(&with_extra_line(r#"{"il":15,"succ":99}"#));
    assert_eq!(
        err.kind,
        DecodeErrorKind::DanglingReference {
            table: Table::Level,
            index: 99
        }
    );
}

#[test]
fn rejects_duplicate_indices_and_declarations() {
    let err = decode_err(&with_extra_line(r#"{"in":95,"str":{"pre":0,"str":"dup"}}"#));
    assert_eq!(
        (err.line, err.kind),
        (
            680,
            DecodeErrorKind::NonConsecutiveIndex {
                table: Table::Name,
                expected: 96,
                found: 95
            }
        )
    );
    let err = decode_err(&with_extra_line(r#"{"ie":0,"sort":0}"#));
    assert_eq!(
        err.kind,
        DecodeErrorKind::NonConsecutiveIndex {
            table: Table::Expr,
            expected: 548,
            found: 0
        }
    );
    let lines = slice_lines();
    let def_line = lines
        .iter()
        .find(|l| l.starts_with(br#"{"def":"#))
        .expect("a def line");
    let err = decode_err(&with_extra_line(std::str::from_utf8(def_line).unwrap()));
    assert_eq!(err.line, 680);
    assert!(matches!(err.kind, DecodeErrorKind::DuplicateDeclaration(_)));
}

#[test]
fn rejects_truncated_input() {
    let err = decode_err(&SLICE[..SLICE.len() - 10]);
    assert_eq!(
        (err.line, err.kind),
        (679, DecodeErrorKind::MissingFinalNewline)
    );
    // A line cut short inside the file.
    let mut lines = slice_lines();
    let original: &'static [u8] = lines[99];
    lines[99] = &original[..original.len() / 2];
    let err = decode_err(&join(&lines));
    assert_eq!(err.line, 100);
    assert!(matches!(err.kind, DecodeErrorKind::Json(_)));
    assert_eq!(decode_err(b"").kind, DecodeErrorKind::EmptyInput);
    let mut blank = SLICE.to_vec();
    blank.push(b'\n');
    assert_eq!(
        (decode_err(&blank).line, decode_err(&blank).kind),
        (680, DecodeErrorKind::EmptyLine)
    );
}

#[test]
fn rejects_crlf_bom_and_utf16() {
    let crlf: Vec<u8> = SLICE
        .iter()
        .flat_map(|&b| {
            if b == b'\n' {
                vec![b'\r', b'\n']
            } else {
                vec![b]
            }
        })
        .collect();
    assert_eq!(
        (decode_err(&crlf).line, decode_err(&crlf).kind),
        (1, DecodeErrorKind::CarriageReturn)
    );

    let text = std::str::from_utf8(SLICE).unwrap();
    let mut utf16_bom = vec![0xFF, 0xFE];
    utf16_bom.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(
        decode_err(&utf16_bom).kind,
        DecodeErrorKind::Utf16ByteOrderMark
    );
    let utf16_plain: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    assert_eq!(decode_err(&utf16_plain).kind, DecodeErrorKind::NulByte);

    let mut utf8_bom = vec![0xEF, 0xBB, 0xBF];
    utf8_bom.extend_from_slice(SLICE);
    assert_eq!(
        decode_err(&utf8_bom).kind,
        DecodeErrorKind::Utf8ByteOrderMark
    );

    let mut invalid = SLICE.to_vec();
    invalid.extend_from_slice(b"{\"in\":96,\"str\":{\"pre\":0,\"str\":\"\xC3\"}}\n");
    assert_eq!(
        (decode_err(&invalid).line, decode_err(&invalid).kind),
        (680, DecodeErrorKind::InvalidUtf8)
    );
}

#[test]
fn rejects_meta_problems() {
    let lines = slice_lines();
    let err = decode_err(&join(&lines[1..]));
    assert_eq!((err.line, err.kind), (1, DecodeErrorKind::MissingMeta));
    let err = decode_err(&with_extra_line(std::str::from_utf8(lines[0]).unwrap()));
    assert_eq!((err.line, err.kind), (680, DecodeErrorKind::UnexpectedMeta));
    let err = decode_err(&with_extra_line("{\"in\":96 x}"));
    assert_eq!(err.line, 680);
    assert!(matches!(
        err.kind,
        DecodeErrorKind::Json(JsonErrorKind::UnexpectedByte(b'x'))
    ));
}

/// Shapes the first capture does not contain, written in the producer's canonical form:
/// numeric name segments, `imax`, `natVal`, `strVal` with an escaped quote, `letE`, `proj`,
/// `mdata`, `axiom`, `opaque`, `quot` and a `regular` hint with `partial` safety.
const SYNTHETIC: &str = r#"{"meta":{"exporter":{"name":"lean4export","version":"3.1.0"},"format":{"version":"3.1.0"},"lean":{"githash":"0000000000000000000000000000000000000000","version":"4.34.0"}}}
{"in":1,"str":{"pre":0,"str":"A"}}
{"in":2,"num":{"i":7,"pre":1}}
{"il":1,"param":1}
{"il":2,"imax":[0,1]}
{"ie":0,"sort":2}
{"ie":1,"natVal":"12345678901234567890123"}
{"ie":2,"strVal":"x\"y é"}
{"bvar":0,"ie":3}
{"ie":4,"letE":{"body":3,"name":2,"nondep":false,"type":0,"value":1}}
{"ie":5,"proj":{"idx":0,"struct":3,"typeName":1}}
{"ie":6,"mdata":{"data":{"k":"v"},"expr":3}}
{"axiom":{"isUnsafe":false,"levelParams":[1],"name":1,"type":0}}
{"opaque":{"all":[2],"isUnsafe":true,"levelParams":[],"name":2,"type":0,"value":1}}
{"in":3,"str":{"pre":1,"str":"q"}}
{"quot":{"kind":"lift","levelParams":[1],"name":3,"type":0}}
{"in":4,"str":{"pre":0,"str":"d"}}
{"def":{"all":[4],"hints":{"regular":3},"levelParams":[],"name":4,"safety":"partial","type":0,"value":4}}
"#;

#[test]
fn synthetic_shapes_decode_round_trip_and_normalize() {
    let export = round_trip(SYNTHETIC.as_bytes());
    let census = export.census();
    assert_eq!(
        (census.axioms, census.opaques, census.quots, census.defs),
        (1, 1, 1, 1)
    );
    assert_eq!(census.expr_kinds.get("mdata"), Some(&1));
    assert_eq!(
        export.render_name(ndjson::NameIdx(2)),
        "A.7",
        "diagnostic rendering of a numeric segment"
    );
    let normalized = normalized::normalize(&export);
    let opaque = &normalized.declarations[1];
    assert_eq!(opaque.declaration_kind, LeanDeclarationKind::Opaque);
    assert_eq!(
        opaque.transparency,
        Provided::Present(LeanTransparencyV1::Opaque)
    );
    assert_eq!(
        opaque.execution_status,
        Provided::Present(LeanExecutionStatusV1::Unsafe)
    );
    let quot = &normalized.declarations[2];
    assert_eq!(
        quot.declaration_kind,
        LeanDeclarationKind::QuotientPrimitive
    );
    let def = normalized.declaration(&name("d")).expect("d");
    assert_eq!(
        def.execution_status,
        Provided::Present(LeanExecutionStatusV1::Partial)
    );
    assert_eq!(
        normalized.exprs[1],
        normalized::LeanExprV1::Literal(normalized::LeanLiteralV1::Natural(
            "12345678901234567890123".into()
        ))
    );
    assert!(matches!(
        normalized.exprs[6],
        normalized::LeanExprV1::Metadata {
            value: LeanExprRef(3),
            ..
        }
    ));

    let bad_nat = SYNTHETIC.replacen("12345678901234567890123", "12a", 1);
    assert_eq!(
        decode_err(bad_nat.as_bytes()).kind,
        DecodeErrorKind::InvalidNatLiteral
    );
    let bad_quot = SYNTHETIC.replacen("\"kind\":\"lift\"", "\"kind\":\"other\"", 1);
    assert!(matches!(
        decode_err(bad_quot.as_bytes()).kind,
        DecodeErrorKind::UnknownTag {
            record: "quot",
            field: "kind",
            ..
        }
    ));
}

// R1 regression controls for Codex F's findings F1-F5 (2026-10-07 review). Operands follow the
// review's retained counterexamples.

const META: &str = r#"{"meta":{"exporter":{"name":"lean4export","version":"3.1.0"},"format":{"version":"3.1.0"},"lean":{"githash":"293d5d0c0c3f3dded4688b3ccd6a33939ac5102b","version":"4.34.0"}}}"#;

fn export_text(lines: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in std::iter::once(META).chain(lines.iter().copied()) {
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
    }
    out
}

/// The shared opening of the review's `mdata-*` and `projection-*` operands: names `N`, `D`,
/// expression 0 = `Sort 0`, expression 1 = `const N`.
const N_D_PREFIX: [&str; 4] = [
    r#"{"in":1,"str":{"pre":0,"str":"N"}}"#,
    r#"{"in":2,"str":{"pre":0,"str":"D"}}"#,
    r#"{"ie":0,"sort":0}"#,
    r#"{"const":{"name":1,"us":[]},"ie":1}"#,
];

fn with_prefix(rest: &[&str]) -> Vec<u8> {
    let lines: Vec<&str> = N_D_PREFIX
        .iter()
        .copied()
        .chain(rest.iter().copied())
        .collect();
    export_text(&lines)
}

const AXIOM_N: &str = r#"{"axiom":{"isUnsafe":false,"levelParams":[],"name":1,"type":0}}"#;
const DEF_D_VALUE_2: &str = r#"{"def":{"all":[2],"hints":"opaque","levelParams":[],"name":2,"safety":"safe","type":0,"value":2}}"#;

#[test]
fn f1_mdata_shape_and_reference_are_checked() {
    let cases = [
        (
            r#"{"ie":2,"mdata":null}"#,
            DecodeErrorKind::WrongType {
                record: "expr.mdata",
                field: "(record)",
            },
        ),
        (
            r#"{"ie":2,"mdata":{"data":{}}}"#,
            DecodeErrorKind::UnexpectedKeys {
                record: "expr.mdata",
                found: vec!["data".to_owned()],
            },
        ),
        (
            r#"{"ie":2,"mdata":{"data":{},"expr":1,"newCoreField":7}}"#,
            DecodeErrorKind::UnexpectedKeys {
                record: "expr.mdata",
                found: vec![
                    "data".to_owned(),
                    "expr".to_owned(),
                    "newCoreField".to_owned(),
                ],
            },
        ),
        (
            r#"{"ie":2,"mdata":{"data":[],"expr":1}}"#,
            DecodeErrorKind::WrongType {
                record: "expr.mdata",
                field: "data",
            },
        ),
        (
            r#"{"ie":2,"mdata":{"data":{},"expr":2}}"#,
            DecodeErrorKind::DanglingReference {
                table: Table::Expr,
                index: 2,
            },
        ),
        (
            r#"{"ie":2,"mdata":{"data":{},"expr":3}}"#,
            DecodeErrorKind::DanglingReference {
                table: Table::Expr,
                index: 3,
            },
        ),
        (
            r#"{"ie":2,"mdata":{"data":{},"expr":18446744073709551615}}"#,
            DecodeErrorKind::DanglingReference {
                table: Table::Expr,
                index: u64::MAX,
            },
        ),
    ];
    for (line, expected) in cases {
        let err = decode_err(&with_prefix(&[line]));
        assert_eq!((err.line, err.kind), (6, expected), "{line}");
    }
}

#[test]
fn f1_mdata_child_is_a_dependency() {
    let input = with_prefix(&[
        r#"{"ie":2,"mdata":{"data":{"k":"v"},"expr":1}}"#,
        AXIOM_N,
        DEF_D_VALUE_2,
    ]);
    let export = round_trip(&input);
    assert!(matches!(
        &export.exprs[2],
        ndjson::ExprNode::MData {
            expr: ndjson::ExprIdx(1),
            ..
        }
    ));
    let normalized = normalized::normalize(&export);
    let d = normalized.declaration(&name("D")).expect("D");
    assert_eq!(d.direct_dependencies.to_vec(), names(&["N"]));
}

#[test]
fn f2_projection_structure_is_a_dependency() {
    let input = with_prefix(&[
        r#"{"ie":2,"proj":{"idx":0,"struct":0,"typeName":1}}"#,
        AXIOM_N,
        DEF_D_VALUE_2,
    ]);
    let normalized = normalized::normalize(&round_trip(&input));
    let d = normalized.declaration(&name("D")).expect("D");
    assert_eq!(d.direct_dependencies.to_vec(), names(&["N"]));
    // Self-exclusion applies to projection names as to constants.
    let input = with_prefix(&[
        r#"{"ie":2,"proj":{"idx":0,"struct":0,"typeName":2}}"#,
        AXIOM_N,
        DEF_D_VALUE_2,
    ]);
    let normalized = normalized::normalize(&round_trip(&input));
    let d = normalized.declaration(&name("D")).expect("D");
    assert!(d.direct_dependencies.is_empty());
}

#[test]
fn f4_duplicate_structured_name_is_rejected() {
    let d1 = r#"{"in":1,"str":{"pre":0,"str":"D"}}"#;
    let d2 = r#"{"in":2,"str":{"pre":0,"str":"D"}}"#;
    let duplicate = DecodeErrorKind::DuplicateName {
        first: ndjson::NameIdx(1),
    };
    // The review's operand: two axioms named `D` through two name indices.
    let err = decode_err(&export_text(&[
        d1,
        d2,
        r#"{"ie":0,"sort":0}"#,
        r#"{"axiom":{"isUnsafe":false,"levelParams":[],"name":1,"type":0}}"#,
        r#"{"axiom":{"isUnsafe":false,"levelParams":[],"name":2,"type":0}}"#,
    ]));
    assert_eq!((err.line, err.kind), (3, duplicate.clone()));
    // The alias is refused even when only an expression would use it.
    let err = decode_err(&export_text(&[
        d1,
        d2,
        r#"{"const":{"name":2,"us":[]},"ie":0}"#,
    ]));
    assert_eq!((err.line, err.kind), (3, duplicate));
    // Numeric and string segments stay distinct: `A.7` (numeric) and `A."7"` (string).
    let export = round_trip(&export_text(&[
        r#"{"in":1,"str":{"pre":0,"str":"A"}}"#,
        r#"{"in":2,"num":{"i":7,"pre":1}}"#,
        r#"{"in":3,"str":{"pre":1,"str":"7"}}"#,
    ]));
    let a = ndjson::NameSegment::Str("A".to_owned());
    assert_eq!(
        export.find_name(&[a.clone(), ndjson::NameSegment::Num(7)]),
        Some(ndjson::NameIdx(2))
    );
    assert_eq!(
        export.find_name(&[a, ndjson::NameSegment::Str("7".to_owned())]),
        Some(ndjson::NameIdx(3))
    );
    assert_eq!(
        export.find_name(&[ndjson::NameSegment::Str("B".to_owned())]),
        None
    );
}

/// The review's shared-`let` family: `E0 = const N`, `Ei = let D : Sort 0 := N in E(i-1)`, and
/// definition `Di := Ei`; every definition depends on `N` alone.
fn let_chain(n: usize) -> Vec<u8> {
    let mut lines: Vec<String> = N_D_PREFIX.iter().map(|l| (*l).to_owned()).collect();
    lines.push(AXIOM_N.to_owned());
    for i in 0..n {
        let name = 3 + i;
        let ie = 2 + i;
        let body = ie - 1;
        lines.push(format!(r#"{{"in":{name},"str":{{"pre":0,"str":"D{i}"}}}}"#));
        lines.push(format!(
            r#"{{"ie":{ie},"letE":{{"body":{body},"name":2,"nondep":true,"type":0,"value":1}}}}"#
        ));
        lines.push(format!(
            r#"{{"def":{{"all":[{name}],"hints":"opaque","levelParams":[],"name":{name},"safety":"safe","type":0,"value":{ie}}}}}"#
        ));
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    export_text(&refs)
}

#[test]
fn f5_shared_let_chain_work_is_linear() {
    let mut totals = Vec::new();
    for n in [128usize, 256, 512] {
        let input = let_chain(n);
        let lines = input.iter().filter(|&&b| b == b'\n').count() as u64;
        let export = round_trip(&input);
        let normalized = normalized::normalize(&export);
        for i in [0, n / 2, n - 1] {
            let d = normalized.declaration(&name(&format!("D{i}"))).expect("Di");
            assert_eq!(d.direct_dependencies.to_vec(), names(&["N"]), "n={n} i={i}");
        }
        let work = normalized.work;
        assert_eq!(work.expr_summaries, export.exprs.len() as u64);
        assert!(
            work.total() <= 4 * lines,
            "n={n}: {work:?} for {lines} lines"
        );
        totals.push(work.total());
    }
    // Quadrupling the input at most roughly quadruples the work (R0 grew about 16x here).
    assert!(totals[2] <= 5 * totals[0], "{totals:?}");
}

#[test]
fn f5_deep_name_chain_is_stored_linearly_and_budgeted() {
    let depth = 2048usize;
    let mut lines: Vec<String> = (1..=depth)
        .map(|i| format!(r#"{{"in":{i},"str":{{"pre":{},"str":"s{i}"}}}}"#, i - 1))
        .collect();
    lines.push(r#"{"ie":0,"sort":0}"#.to_owned());
    lines.push(format!(
        r#"{{"axiom":{{"isUnsafe":false,"levelParams":[],"name":{depth},"type":0}}}}"#
    ));
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let export = round_trip(&export_text(&refs));
    let normalized = normalized::normalize(&export);
    assert_eq!(normalized.names.len(), depth + 1);
    assert_eq!(
        normalized.declarations[0].qualified_name.segments.len(),
        depth
    );
    // Only the one declaration-level name is materialized (R0 copied about depth^2/2 segments).
    assert_eq!(normalized.work.name_segments, depth as u64);
    assert_eq!(
        normalized::normalize_within(&export, NormalizeBudget { max_work: 100 }).unwrap_err(),
        NormalizeError::WorkLimit { limit: 100 }
    );
    let exact = NormalizeBudget {
        max_work: normalized.work.total(),
    };
    assert_eq!(
        normalized::normalize_within(&export, exact).unwrap(),
        normalized
    );
}

/// Regression control for the scale probe's R9 finding (2026-10-08): lean4export writes a tab in a
/// string as `\u0009` (Lean's `Json.escape`), so an export holding one must re-encode byte-equal.
#[test]
fn strval_tab_round_trips_in_lean_form() {
    let lean = with_extra_line(r#"{"ie":548,"strVal":":\u0009"}"#);
    let export = round_trip(&lean);
    assert_eq!(
        export.exprs[548],
        ndjson::ExprNode::StrVal(":\t".to_owned())
    );
    // The short spelling decodes to the same export and is rewritten to Lean's form.
    let short = ndjson::decode(&with_extra_line(r#"{"ie":548,"strVal":":\t"}"#))
        .expect("short spelling decodes");
    assert_eq!(short, export);
    assert!(
        short.encode() == lean,
        "the short spelling is re-encoded in Lean's form"
    );
}

include!("support/pb9_ndjson.rs");
