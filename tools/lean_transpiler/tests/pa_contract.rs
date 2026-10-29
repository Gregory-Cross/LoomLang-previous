//! PROPOSED: PA-1a author controls through the actual public library. No test-only source tree.
use lean_transpiler::pa::format::{
    MEMBERS, Manifest, Section, encode_manifest, parse_manifest, validate_section_inventory,
};
use lean_transpiler::pa::{CorpusLocator, PaError, PaLimits, PaQueryKind, RetentionState};
use master_graph_types::composition::meter::{
    Account, CounterId, Debit, Event, ExternalBound, Limits, REFUSAL_BYTES,
};

fn ample() -> Limits {
    Limits {
        work: u64::MAX / 4,
        read: u64::MAX / 4,
        compare: u64::MAX / 4,
        output: u64::MAX / 4,
        hashed: u64::MAX / 4,
        allowance: u64::MAX / 4,
        live: u64::MAX / 4,
        candidates: u64::MAX / 4,
        max_depth: u32::MAX,
        max_term_nodes: u32::MAX,
        max_proof_nodes: u32::MAX,
        max_search_states: u32::MAX,
        max_counter_carrier: u32::MAX,
        max_counter_candidates: u32::MAX,
    }
}
fn account() -> Account {
    Account::open(ample()).unwrap()
}
fn profile() -> PaLimits {
    // PROPOSED: This synthetic descriptor's grants only; no capacity-qualified production default.
    PaLimits {
        manifest_bytes: 4096,
        package_bytes: 1_000_000,
        members: 6,
        raw_bytes: 658_119,
        records: 11_756,
        index_entries: 11_757,
        census_rows: 6_801,
        name_bytes: 128,
        name_segments: 4,
        query_nodes: 101,
        dependency_edges: 102,
        query_output_bytes: 1024,
        cache_bytes: 1025,
    }
}
fn manifest<'a>(name: &'a [u8]) -> Manifest<'a> {
    Manifest {
        corpus: CorpusLocator::PA,
        state: RetentionState::RetainedUnadmitted,
        provenance: [
            Some("lean4export 3.1.0"),
            Some("4.34.0"),
            None,
            None,
            Some(""),
            None,
        ],
        selected_name: name,
        limits: profile(),
        sections: [
            Some(Section {
                name: MEMBERS[0],
                bytes: 658_119,
                sha256: CorpusLocator::PA.sha256,
            }),
            Some(Section {
                name: MEMBERS[1],
                bytes: 100,
                sha256: [2; 32],
            }),
            Some(Section {
                name: MEMBERS[2],
                bytes: 10,
                sha256: [3; 32],
            }),
            Some(Section {
                name: MEMBERS[3],
                bytes: 20,
                sha256: [4; 32],
            }),
            None,
            None,
        ],
    }
}
fn typed_name() -> Vec<u8> {
    let mut n = 2_u64.to_le_bytes().to_vec();
    n.push(0);
    n.extend_from_slice(&3_u64.to_le_bytes());
    n.extend_from_slice(b"007");
    n.push(1);
    n.extend_from_slice(&7_u64.to_le_bytes());
    n
}
fn encoded(m: &Manifest<'_>) -> Vec<u8> {
    let mut out = vec![0; 4096];
    let mut a = account();
    let n = encode_manifest(m, &m.limits, &mut out, &mut a).unwrap();
    out.truncate(n);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    out
}
// PROPOSED: Independent logical write derivation, not a successful meter replay.
fn complete_encoder_output(m: &Manifest<'_>) -> u64 {
    use std::mem::size_of;
    let members = m.sections.iter().flatten().count() as u64;
    let provenance = m.provenance.iter().flatten().count() as u64;
    let wire = 8
        + 2
        + 2
        + 1
        + 32
        + 32
        + 8
        + 8
        + 13 * 8
        + 6
        + 8
        + 1
        + m.selected_name.len() as u64
        + m.provenance
            .iter()
            .flatten()
            .map(|s| 8 + s.len() as u64)
            .sum::<u64>()
        + m.sections
            .iter()
            .flatten()
            .map(|s| 8 + s.name.len() as u64 + 8 + 32)
            .sum::<u64>();
    let inventory = (7 + members) * size_of::<Section>() as u64;
    let writer = (size_of::<&mut [u8]>() + size_of::<usize>()) as u64;
    let encoding_temporaries = 6 + 8 * (2 + 13 + 1 + provenance + 2 * members);
    inventory + writer + encoding_temporaries + wire
}

fn parse_error(bytes: &[u8], limits: &PaLimits) -> PaError {
    let mut a = account();
    let e = parse_manifest(bytes, limits, &mut a).unwrap_err();
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    e
}
fn encode_error(m: &Manifest<'_>) -> PaError {
    let mut a = account();
    let mut out = [0x55; 4096];
    let e = encode_manifest(m, &m.limits, &mut out, &mut a).unwrap_err();
    assert_eq!(out, [0x55; 4096]);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    e
}

#[test]
fn pa_manifest_roundtrip_and_explicit_absence() {
    let raw = include_bytes!("fixtures/monoid_a.ndjson");
    assert_eq!(raw.len(), 658_119);
    assert_eq!(raw.iter().filter(|&&b| b == b'\n').count(), 11_756);
    let name = typed_name();
    let mut m = manifest(&name);
    assert_eq!(name[8], 0);
    assert_eq!(name[20], 1);
    assert_eq!(
        [
            PaQueryKind::Declaration as u8,
            PaQueryKind::Dependencies as u8,
            PaQueryKind::Constituents as u8,
            PaQueryKind::UnsupportedFields as u8
        ],
        [0, 1, 2, 3]
    );
    for state in [
        RetentionState::RetainedUnadmitted,
        RetentionState::RetainedUnsupported,
        RetentionState::ReplayRequired,
    ] {
        m.state = state;
        m.sections[4] = if state == RetentionState::ReplayRequired {
            Some(Section {
                name: MEMBERS[4],
                bytes: 4,
                sha256: [5; 32],
            })
        } else {
            None
        };
        m.sections[5] = if state == RetentionState::ReplayRequired {
            Some(Section {
                name: MEMBERS[5],
                bytes: 5,
                sha256: [6; 32],
            })
        } else {
            None
        };
        let v = encoded(&m);
        let mut a = account();
        let before = a.live();
        let parsed = parse_manifest(&v, &m.limits, &mut a).unwrap();
        assert_eq!(parsed.value(), &m);
        assert_ne!(parsed.value().provenance[3], parsed.value().provenance[4]);
        assert_eq!(parsed.value().selected_name, name);
        assert!(a.live() > before + v.len() as u64);
        let mut again = vec![0; v.len()];
        let n = encode_manifest(parsed.value(), &m.limits, &mut again, &mut a).unwrap();
        assert_eq!(n, v.len());
        assert_eq!(again, v);
        parsed.release(&mut a);
        assert_eq!(a.live(), before);
        let items: Vec<_> = m.sections.iter().flatten().copied().collect();
        validate_section_inventory(&items, &m.corpus, &m.limits, &mut a).unwrap();
        assert_eq!(a.live(), before);
    }
}

// SOURCE: Locate fields from the documented wire offsets, independently of production Reader.
fn section_positions(v: &[u8]) -> (usize, Vec<(usize, usize, usize)>) {
    let read = |at: usize| u64::from_le_bytes(v[at..at + 8].try_into().unwrap()) as usize;
    let mut at = 197;
    for _ in 0..6 {
        let flag = v[at];
        at += 1;
        if flag == 1 {
            let n = read(at);
            at += 8 + n;
        }
    }
    let n = read(at);
    at += 8 + n;
    let count_at = at;
    let count = v[at];
    at += 1;
    let mut result = Vec::new();
    for _ in 0..count {
        let start = at;
        let n = read(at);
        at += 8;
        let text = at;
        at += n;
        result.push((start, text, at));
        at += 8 + 32;
    }
    (count_at, result)
}
#[test]
fn pa_rejects_unknown_version_duplicate_member_and_escape() {
    let name = typed_name();
    let mut m = manifest(&name);
    let v = encoded(&m);
    for prefix in 0..v.len() {
        assert!(parse_manifest(&v[..prefix], &m.limits, &mut account()).is_err());
    }
    for (offset, error) in [
        (0, PaError::Schema),
        (8, PaError::Schema),
        (10, PaError::Schema),
        (12, PaError::Tag),
        (13, PaError::Registry),
        (45, PaError::Corpus),
        (93, PaError::Context),
        (197, PaError::Tag),
    ] {
        let mut bad = v.clone();
        bad[offset] ^= 0x40;
        assert_eq!(parse_error(&bad, &m.limits), error);
    }
    let mut trailing = v.clone();
    trailing.push(0);
    assert_eq!(parse_error(&trailing, &m.limits), PaError::Trailing);
    let mut huge = v.clone();
    huge[198..206].copy_from_slice(&u64::MAX.to_le_bytes());
    assert_eq!(parse_error(&huge, &m.limits), PaError::Overflow);
    let mut invalid_utf8 = v.clone();
    invalid_utf8[206] = 0xff;
    assert_eq!(parse_error(&invalid_utf8, &m.limits), PaError::Utf8);
    let (count, positions) = section_positions(&v);
    let mut wrong_count = v.clone();
    wrong_count[count] = 3;
    assert_eq!(parse_error(&wrong_count, &m.limits), PaError::Inventory);
    let (length, text, end) = positions[1];
    for path in [
        "source.ndjson",
        "../census.bin",
        "C:\\census.bin",
        "CENSUS.BIN",
        "census.bin:stream",
        "sub/census.bin",
        "unknown.bin",
    ] {
        let mut bad = v.clone();
        bad.splice(text..end, path.bytes());
        bad[length..length + 8].copy_from_slice(&(path.len() as u64).to_le_bytes());
        let expected = if path == "source.ndjson" {
            PaError::DuplicateMember
        } else {
            PaError::MemberName
        };
        assert_eq!(parse_error(&bad, &m.limits), expected);
    }
    m.sections[1].as_mut().unwrap().name = MEMBERS[0];
    assert_eq!(encode_error(&m), PaError::DuplicateMember);
    m.sections[1].as_mut().unwrap().name = "../census.bin";
    assert_eq!(encode_error(&m), PaError::MemberName);
    m.sections[1].as_mut().unwrap().name = MEMBERS[1];
    m.sections[1].as_mut().unwrap().bytes = u64::MAX;
    assert_eq!(encode_error(&m), PaError::Overflow);
    m.sections[1].as_mut().unwrap().bytes = 100;
    m.state = RetentionState::ReplayRequired;
    assert_eq!(encode_error(&m), PaError::Inventory);
    m.state = RetentionState::RetainedUnadmitted;
    m.corpus.bytes = 38_348;
    assert_eq!(encode_error(&m), PaError::Corpus);
    m.corpus = CorpusLocator::PA;
    let mut bad_name = name.clone();
    bad_name[8] = 2;
    m.selected_name = &bad_name;
    assert_eq!(encode_error(&m), PaError::Tag);
}

fn ceiling(l: &mut Limits, c: CounterId, n: u64) {
    match c {
        CounterId::Work => l.work = n,
        CounterId::Read => l.read = n,
        CounterId::Compare => l.compare = n,
        CounterId::Output => l.output = n,
        CounterId::Hashed => l.hashed = n,
        CounterId::Allowance => l.allowance = n,
        CounterId::Live => l.live = n,
        CounterId::Candidates => l.candidates = n,
        _ => panic!("counter"),
    }
}
fn debit(c: CounterId) -> Debit {
    let mut d = Debit::NONE;
    match c {
        CounterId::Work => d.work = 1,
        CounterId::Read => d.read = 1,
        CounterId::Compare => d.compare = 1,
        CounterId::Output => d.output = 1,
        CounterId::Hashed => d.hashed = 1,
        CounterId::Allowance => d.allowance = 1,
        CounterId::Live => d.live = 1,
        CounterId::Candidates => d.candidates = 1,
        _ => panic!("counter"),
    };
    d
}
#[test]
fn pa_first_refusal_exact_and_one_short() {
    let counters = [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
        CounterId::Candidates,
    ];
    let events: Vec<_> = Event::ALL
        .into_iter()
        .filter(|e| e.stage().generation() == 4)
        .collect();
    assert_eq!(events.len(), 16);
    assert_eq!(profile().bounds().len(), 13);
    // SOURCE: The exhaustive-match caller repair preserves each old field and grants no P-A work.
    let g3 = lean_transpiler::g3::G3Limits {
        input_bytes: 1,
        line_bytes: 2,
        json_nesting: 3,
        table_entries: 4,
        declarations: 5,
        group_edges: 6,
        expression_depth: 7,
        delta_depth: 8,
        telescope_fields: 9,
        substitution_entries: 10,
        receiver_path: 11,
        generated_nodes: 12,
        generated_depth: 13,
        reduction_steps: 14,
        memo_entries: 15,
        memo_key_bytes: 16,
        memo_result_bytes: 17,
        dependency_edges: 18,
        receipt_rows: 19,
        receipt_bytes: 20,
    };
    for (i, b) in ExternalBound::ALL.into_iter().take(20).enumerate() {
        assert_eq!(g3.ceiling(b), i as u64 + 1);
    }
    for (b, _) in profile().bounds() {
        assert_eq!(g3.ceiling(b), 0);
        let mut a = account();
        let r = a
            .charge_external(
                Event::PaManifestRead,
                Debit::work(1),
                &[(b, 1, g3.ceiling(b))],
            )
            .unwrap_err();
        assert_eq!((r.counter(), r.denied(), r.ceiling()), (b.code(), 1, 0));
    }
    for event in events {
        for c in counters {
            let base = account().spent(c);
            let mut exact = ample();
            ceiling(&mut exact, c, base + 1);
            let mut a = Account::open(exact).unwrap();
            a.charge(event, debit(c)).unwrap();
            if c == CounterId::Live {
                a.release(1);
            }
            let mut short = ample();
            ceiling(&mut short, c, base);
            let mut a = Account::open(short).unwrap();
            let before = counters.map(|c| a.spent(c));
            let r = a.charge(event, debit(c)).unwrap_err();
            assert_eq!(
                (r.counter(), r.accepted(), r.denied(), r.ceiling()),
                (c.code(), base, 1, base)
            );
            assert_eq!(r.event(a.event_registry()), Ok(event));
            assert_eq!(counters.map(|c| a.spent(c)), before);
            assert_eq!(a.charge(Event::PaManifestRead, Debit::work(2)), Err(r));
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
        }
        for (b, _) in profile().bounds() {
            let mut a = account();
            a.charge_external(event, Debit::work(1), &[(b, 7, 7)])
                .unwrap();
            let before = a.spent(CounterId::Work);
            let r = a
                .charge_external(event, Debit::work(1), &[(b, 7, 6)])
                .unwrap_err();
            assert_eq!(
                (r.counter(), r.accepted(), r.denied(), r.ceiling()),
                (b.code(), 0, 7, 6)
            );
            assert_eq!(a.spent(CounterId::Work), before);
            assert_eq!(a.refusal(), Some(r));
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
        }
    }
    let name = typed_name();
    let m = manifest(&name);
    let v = encoded(&m);
    // SOURCE: Exercise the real codec's shape wiring, beyond direct Account table controls.
    for expected in [
        ExternalBound::PaManifestBytes,
        ExternalBound::PaMembers,
        ExternalBound::PaRawBytes,
        ExternalBound::PaPackageBytes,
        ExternalBound::PaNameBytes,
        ExternalBound::PaNameSegments,
    ] {
        let mut limited = manifest(&name);
        match expected {
            ExternalBound::PaManifestBytes => limited.limits.manifest_bytes = v.len() as u64 - 1,
            ExternalBound::PaMembers => limited.limits.members = 3,
            ExternalBound::PaRawBytes => limited.limits.raw_bytes = 658_118,
            ExternalBound::PaPackageBytes => limited.limits.package_bytes = 658_119 + 100 + 10 + 20,
            ExternalBound::PaNameBytes => limited.limits.name_bytes = name.len() as u64 - 1,
            ExternalBound::PaNameSegments => limited.limits.name_segments = 1,
            _ => unreachable!(),
        }
        let PaError::Refused(r) = encode_error(&limited) else {
            panic!("shape refusal")
        };
        assert_eq!(r.counter(), expected.code());
        if expected == ExternalBound::PaPackageBytes {
            assert_eq!(r.denied(), limited.limits.package_bytes + v.len() as u64);
        }
    }
    let mut no_descriptor = ample();
    no_descriptor.output = 0;
    let mut no_descriptor = Account::open(no_descriptor).unwrap();
    let PaError::Refused(r) = parse_manifest(&v, &m.limits, &mut no_descriptor).unwrap_err() else {
        panic!("descriptor grant")
    };
    assert_eq!(r.counter(), CounterId::Output.code());
    assert_eq!(
        r.event(no_descriptor.event_registry()),
        Ok(Event::PaManifestWrite)
    );
    assert_eq!(no_descriptor.spent(CounterId::Read), 0);
    assert_eq!(no_descriptor.live(), REFUSAL_BYTES as u64);
    let mut observed = account();
    let p = parse_manifest(&v, &m.limits, &mut observed).unwrap();
    p.release(&mut observed);
    // PROPOSED: Replay-derived cuts are regression controls, not independent account-price evidence.
    for c in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Allowance,
        CounterId::Live,
    ] {
        let needed = if c == CounterId::Live {
            observed.live_peak()
        } else {
            observed.spent(c)
        };
        let mut l = ample();
        ceiling(&mut l, c, needed);
        let mut a = Account::open(l).unwrap();
        parse_manifest(&v, &m.limits, &mut a)
            .unwrap()
            .release(&mut a);
        let mut l = ample();
        ceiling(&mut l, c, needed - 1);
        let mut a = Account::open(l).unwrap();
        let PaError::Refused(r) = parse_manifest(&v, &m.limits, &mut a).unwrap_err() else {
            panic!("resource")
        };
        assert_eq!(a.refusal(), Some(r));
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        assert_eq!(a.charge(Event::PaManifestWrite, Debit::work(1)), Err(r));
    }
    let mut l = ample();
    l.output = complete_encoder_output(&m) - 1;
    let mut a = Account::open(l).unwrap();
    let mut out = [0x55; 4096];
    assert!(matches!(
        encode_manifest(&m, &m.limits, &mut out, &mut a),
        Err(PaError::Refused(_))
    ));
    assert_eq!(out, [0x55; 4096]);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    l.output = complete_encoder_output(&m);
    let mut a = Account::open(l).unwrap();
    assert_eq!(
        encode_manifest(&m, &m.limits, &mut out, &mut a),
        Ok(v.len())
    );
    let mut too_small = vec![0x55; v.len() - 1];
    let mut a = account();
    assert_eq!(
        encode_manifest(&m, &m.limits, &mut too_small, &mut a),
        Err(PaError::OutputLength)
    );
    assert!(too_small.iter().all(|&b| b == 0x55));
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    let mut short = m.limits;
    short.manifest_bytes = v.len() as u64 - 1;
    assert!(
        matches!(parse_error(&v,&short),PaError::Refused(r) if r.counter()==ExternalBound::PaManifestBytes.code())
    );
}

#[test]
fn pa_encoder_workspace_precharge_precedes_inventory_effect() {
    use std::mem::size_of;
    let name = typed_name();
    let mut m = manifest(&name);
    // PROPOSED: R0 reaches Inventory after constructing workspace with O=0.
    // The revision must deny the initial workspace write before that validation result.
    m.state = RetentionState::ReplayRequired;
    let mut limited = ample();
    limited.output = 0;
    let mut a = Account::open(limited).unwrap();
    let mut out = [0x55; 4096];
    let PaError::Refused(r) = encode_manifest(&m, &m.limits, &mut out, &mut a).unwrap_err() else {
        panic!("workspace denial must precede malformed inventory")
    };
    assert_eq!(r.counter(), CounterId::Output.code());
    assert_eq!(r.event(a.event_registry()), Ok(Event::PaManifestWrite));
    assert_eq!(r.accepted(), 0);
    assert_eq!(r.denied(), (7 * size_of::<Section>()) as u64);
    assert_eq!(a.spent(CounterId::Output), 0);
    assert!(a.spent(CounterId::Allowance) > 0);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    assert_eq!(out, [0x55; 4096]);
    assert_eq!(a.charge(Event::PaManifestWrite, Debit::work(1)), Err(r));
    assert_eq!(a.refusal(), Some(r));

    m.state = RetentionState::RetainedUnadmitted;
    for members in [4, 6] {
        m.state = if members == 6 {
            RetentionState::ReplayRequired
        } else {
            RetentionState::RetainedUnadmitted
        };
        for i in 4..6 {
            m.sections[i] = if members == 6 {
                Some(Section {
                    name: MEMBERS[i],
                    bytes: 7,
                    sha256: [i as u8; 32],
                })
            } else {
                None
            };
        }
        for provenance in [[None; 6], [Some(""); 6]] {
            m.provenance = provenance;
            let needed = complete_encoder_output(&m);
            let inventory = ((7 + members) * size_of::<Section>()) as u64;
            let mut limited = ample();
            limited.output = needed - 1;
            let mut a = Account::open(limited).unwrap();
            let mut out = [0x55; 4096];
            let PaError::Refused(r) = encode_manifest(&m, &m.limits, &mut out, &mut a).unwrap_err()
            else {
                panic!("one-short complete write")
            };
            assert_eq!(r.counter(), CounterId::Output.code());
            assert_eq!(a.spent(CounterId::Output), inventory);
            assert_eq!(r.accepted(), inventory);
            assert_eq!(r.denied(), needed - inventory);
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
            assert_eq!(out, [0x55; 4096]);
            assert_eq!(a.refusal(), Some(r));
            limited.output = needed;
            let mut a = Account::open(limited).unwrap();
            encode_manifest(&m, &m.limits, &mut out, &mut a).unwrap();
            assert_eq!(a.spent(CounterId::Output), needed);
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
        }
    }
    let mut invalid = manifest(&name);
    invalid.sections[1] = None;
    let mut a = account();
    let mut out = [0x55; 4096];
    assert_eq!(
        encode_manifest(&invalid, &invalid.limits, &mut out, &mut a),
        Err(PaError::Inventory)
    );
    assert_eq!(
        a.spent(CounterId::Output),
        (8 * size_of::<Section>()) as u64
    );
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    assert_eq!(out, [0x55; 4096]);
}
