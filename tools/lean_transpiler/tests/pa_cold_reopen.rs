//! PROPOSED: P3R owning D01-D04 and P4C E05. NOT RUN unless the exact-image native receipt says so.
#![cfg(windows)]
use lean_transpiler::{
    g3,
    pa::{
        CorpusLocator, FieldObservation, PaError, PaLimits, PaReopenPolicy, PaStoreError,
        PaStorePolicy, PresentValue, RetentionState, SidecarObservation,
        census::{collect_census, encode_census_rows},
        format::{self, Manifest, Section},
        query::{ConstituentAnswer, NameLookup, open_session},
        replay::{
            FixedProbe, checked_cores, encode_core_objects, fixed_probes, replay_checked_cores,
        },
        retention::{release_retained, retain_pa},
        store::{read_package, reopen_retained, write_package},
    },
};
use master_graph_types::composition::{
    meter::{Account, CounterId, Debit, Event, ExternalBound, Limits, REFUSAL_BYTES},
    wire,
};
use std::{
    fs,
    io::Write,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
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
fn gwords(g: &g3::G3Limits) -> [u64; 20] {
    [
        g.input_bytes,
        g.line_bytes,
        g.json_nesting,
        g.table_entries,
        g.declarations,
        g.group_edges,
        g.expression_depth,
        g.delta_depth,
        g.telescope_fields,
        g.substitution_entries,
        g.receiver_path,
        g.generated_nodes,
        g.generated_depth,
        g.reduction_steps,
        g.memo_entries,
        g.memo_key_bytes,
        g.memo_result_bytes,
        g.dependency_edges,
        g.receipt_rows,
        g.receipt_bytes,
    ]
}
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/monoid_a.ndjson")
}
fn root(tag: &str) -> PathBuf {
    let base =
        PathBuf::from(std::env::var_os("PA_COLD_TEST_ROOT").expect("explicit own test root"));
    assert!(base.is_absolute());
    let p = base.join(format!("{tag}-{}", std::process::id()));
    assert!(!p.exists());
    fs::create_dir_all(&p).unwrap();
    p
}
fn digest(b: &[u8]) -> [u8; 32] {
    wire::hash_input(
        &mut Account::open(budget()).unwrap(),
        Event::PaPackageRead,
        b,
    )
    .unwrap()
}
fn annotation() -> SidecarObservation {
    SidecarObservation {
        key: g3::census::RowKey::Artifact(g3::census::ArtifactField::ModuleName),
        observation: FieldObservation::Present(PresentValue::Empty),
    }
}
struct Archive {
    raw: Vec<u8>,
    census: Vec<u8>,
    selection: Vec<u8>,
    answers: Vec<u8>,
    six: bool,
    core: Vec<u8>,
    receipt: Vec<u8>,
}
impl Archive {
    fn new(six: bool) -> Self {
        Self::with_annotation(six, false)
    }
    fn with_annotation(six: bool, annotated: bool) -> Self {
        // SOURCE: Only the parent reads a filesystem fixture. No fixture bytes are embedded in this binary.
        let raw = fs::read(fixture()).unwrap();
        let mut a = Account::open(budget()).unwrap();
        let l = limits();
        let g = gl();
        let sidecar = [annotation()];
        let sidecars = if annotated { &sidecar[..] } else { &[] };
        let provenance = annotated.then_some([7; 32]);
        let r = retain_pa(&raw, &l, &g, &mut a).unwrap();
        let c = collect_census(&r, sidecars, provenance, &mut a).unwrap();
        let mut census = vec![0; c.encoded_len().unwrap()];
        encode_census_rows(&c, &mut census, &mut a).unwrap();
        let mut selection = Vec::new();
        selection.extend_from_slice(&1u64.to_le_bytes());
        selection.push(0);
        selection.extend_from_slice(&6u64.to_le_bytes());
        selection.extend_from_slice(b"Monoid");
        let q = fixed_probes(&r, &c, &selection, &mut a).unwrap();
        for kind in FixedProbe::ALL {
            let value = q.probe(kind);
            assert_eq!(value.kind, kind);
            assert!(!value.value.is_empty());
            assert!(!value.context.is_empty());
        }
        let answers = q.bytes().to_vec();
        q.release(&mut a);
        c.release(&mut a);
        release_retained(r, &mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        Self {
            raw,
            census,
            selection,
            answers,
            six,
            core: b"opaque-unadmitted-core".to_vec(),
            receipt: b"opaque-unadmitted-receipt".to_vec(),
        }
    }
    /// SOURCE: Six members whose core and receipt are a fresh checked import's exact bytes.
    fn with_checked_cores() -> Self {
        let mut x = Self::new(true);
        let mut a = Account::open(budget()).unwrap();
        let r = retain_pa(&x.raw, &limits(), &gl(), &mut a).unwrap();
        let cores = checked_cores(&r, &mut a).unwrap();
        let encoded = encode_core_objects(&cores, &limits(), &mut a).unwrap();
        x.core = encoded.bytes().to_vec();
        x.receipt = cores.checked().receipt().bytes().to_vec();
        encoded.release(&mut a);
        cores.release(&mut a);
        release_retained(r, &mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        x
    }
    fn members(&self) -> [Option<&[u8]>; 6] {
        [
            Some(&self.raw),
            Some(&self.census),
            Some(&self.selection),
            Some(&self.answers),
            self.six.then_some(&self.core[..]),
            self.six.then_some(&self.receipt[..]),
        ]
    }
    fn publish(&self, p: &Path) -> PaStorePolicy {
        let members = self.members();
        let mut sections = [None; 6];
        for i in 0..6 {
            if let Some(b) = members[i] {
                sections[i] = Some(Section {
                    name: format::MEMBERS[i],
                    bytes: b.len() as u64,
                    sha256: digest(b),
                });
            }
        }
        let m = Manifest {
            corpus: CorpusLocator::PA,
            state: if self.six {
                RetentionState::ReplayRequired
            } else {
                RetentionState::RetainedUnadmitted
            },
            provenance: [None; 6],
            selected_name: &self.selection,
            limits: limits(),
            sections,
        };
        let mut bytes = vec![0; 4096];
        let mut a = Account::open(budget()).unwrap();
        let n = format::encode_manifest(&m, &limits(), &mut bytes, &mut a).unwrap();
        bytes.truncate(n);
        let policy = PaStorePolicy {
            limits: limits(),
            manifest_sha256: digest(&bytes),
        };
        write_package(p, &bytes, &members, &policy, &mut a)
            .unwrap()
            .release(&mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        policy
    }
}
fn policy(p: PaStorePolicy) -> PaReopenPolicy<'static> {
    PaReopenPolicy {
        store: p,
        g3_limits: gl(),
        sidecars: &[],
        sidecar_provenance: None,
    }
}
fn hex(b: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        s.push(H[(x >> 4) as usize] as char);
        s.push(H[(x & 15) as usize] as char);
    }
    s
}
fn unhex(s: &str) -> Vec<u8> {
    assert!(s.len() % 2 == 0);
    s.as_bytes()
        .chunks_exact(2)
        .map(|c| {
            fn n(b: u8) -> u8 {
                match b {
                    b'0'..=b'9' => b - b'0',
                    b'a'..=b'f' => b - b'a' + 10,
                    _ => panic!("bad hex"),
                }
            }
            (n(c[0]) << 4) | n(c[1])
        })
        .collect()
}
fn encode_policy(p: &PaStorePolicy, annotated: bool) -> String {
    let mut s = String::from("1,");
    s.push_str(&hex(&p.manifest_sha256));
    for (_, x) in p.limits.bounds() {
        s.push(',');
        s.push_str(&x.to_string());
    }
    for x in gwords(&gl()) {
        s.push(',');
        s.push_str(&x.to_string());
    }
    let b = budget();
    for x in [
        b.work,
        b.read,
        b.compare,
        b.output,
        b.hashed,
        b.allowance,
        b.live,
        b.candidates,
        b.max_depth as u64,
        b.max_term_nodes as u64,
        b.max_proof_nodes as u64,
        b.max_search_states as u64,
        b.max_counter_carrier as u64,
        b.max_counter_candidates as u64,
        u64::from(annotated),
        u64::from(annotated),
    ] {
        s.push(',');
        s.push_str(&x.to_string());
    }
    if annotated {
        s.push(',');
        s.push_str(&hex(&[7; 32]));
    }
    s
}
fn decode_policy(s: &str) -> PaStorePolicyAndG3 {
    let mut xs = s.split(',');
    assert_eq!(xs.next(), Some("1"));
    let h = unhex(xs.next().unwrap());
    let manifest_sha256 = h.as_slice().try_into().unwrap();
    let mut next = || xs.next().unwrap().parse::<u64>().unwrap();
    let l = PaLimits {
        manifest_bytes: next(),
        package_bytes: next(),
        members: next(),
        raw_bytes: next(),
        records: next(),
        index_entries: next(),
        census_rows: next(),
        name_bytes: next(),
        name_segments: next(),
        query_nodes: next(),
        dependency_edges: next(),
        query_output_bytes: next(),
        cache_bytes: next(),
    };
    let g = g3::G3Limits {
        input_bytes: next(),
        line_bytes: next(),
        json_nesting: next(),
        table_entries: next(),
        declarations: next(),
        group_edges: next(),
        expression_depth: next(),
        delta_depth: next(),
        telescope_fields: next(),
        substitution_entries: next(),
        receiver_path: next(),
        generated_nodes: next(),
        generated_depth: next(),
        reduction_steps: next(),
        memo_entries: next(),
        memo_key_bytes: next(),
        memo_result_bytes: next(),
        dependency_edges: next(),
        receipt_rows: next(),
        receipt_bytes: next(),
    };
    let b = Limits {
        work: next(),
        read: next(),
        compare: next(),
        output: next(),
        hashed: next(),
        allowance: next(),
        live: next(),
        candidates: next(),
        max_depth: u32::try_from(next()).unwrap(),
        max_term_nodes: u32::try_from(next()).unwrap(),
        max_proof_nodes: u32::try_from(next()).unwrap(),
        max_search_states: u32::try_from(next()).unwrap(),
        max_counter_carrier: u32::try_from(next()).unwrap(),
        max_counter_candidates: u32::try_from(next()).unwrap(),
    };
    let count = next();
    let present = next();
    assert!(count <= 1 && present == count);
    let provenance = if present == 1 {
        let bytes = unhex(xs.next().unwrap());
        Some(bytes.as_slice().try_into().unwrap())
    } else {
        None
    };
    assert!(xs.next().is_none());
    PaStorePolicyAndG3 {
        p: PaStorePolicy {
            limits: l,
            manifest_sha256,
        },
        g,
        b,
        annotated: count == 1,
        provenance,
    }
}
struct PaStorePolicyAndG3 {
    p: PaStorePolicy,
    g: g3::G3Limits,
    b: Limits,
    annotated: bool,
    provenance: Option<[u8; 32]>,
}
fn child(package: &Path, p: &PaStorePolicy, work: &Path) -> std::process::Output {
    child_annotations(package, p, work, false)
}
fn child_annotations(
    package: &Path,
    p: &PaStorePolicy,
    work: &Path,
    annotated: bool,
) -> std::process::Output {
    // SOURCE: Exclusive original-fixture handle denies child reads without changing source bytes.
    let _denied = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(fixture())
        .unwrap();
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args([
        "pa_child_entry",
        "--exact",
        "--test-threads=1",
        "--nocapture",
        "--ignored",
    ])
    .env_clear()
    .env("PA_COLD_PACKAGE", package)
    .env("PA_COLD_POLICY", encode_policy(p, annotated))
    .current_dir(work);
    if let Some(system) = std::env::var_os("SystemRoot") {
        cmd.env("SystemRoot", system);
    }
    cmd.output().unwrap()
}
fn value(output: &std::process::Output) -> Vec<u8> {
    assert!(
        output.status.success(),
        "cold child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout.clone()).unwrap();
    let marker = "PA-COLD-V1 ";
    let start = text.find(marker).expect("full child value") + marker.len();
    let end = text[start..].find('\n').unwrap() + start;
    unhex(text[start..end].trim_end_matches('\r'))
}
#[test]
#[ignore = "child process only: D01/D02 supply package and explicit policy"]
fn pa_child_entry() {
    let package = std::env::var_os("PA_COLD_PACKAGE").expect("child package required");
    assert!(
        fs::read(fixture()).is_err(),
        "original fixture was not denied"
    );
    for key in [
        "CARGO_HOME",
        "RUSTUP_HOME",
        "LEAN_PATH",
        "LEAN_HOME",
        "USERPROFILE",
        "HOME",
        "HTTP_PROXY",
        "HTTPS_PROXY",
    ] {
        assert!(std::env::var_os(key).is_none());
    }
    assert_eq!(
        fs::read_dir(std::env::current_dir().unwrap())
            .unwrap()
            .count(),
        0
    );
    let encoded = std::env::var("PA_COLD_POLICY").unwrap();
    let d = decode_policy(&encoded);
    let sidecar = [annotation()];
    let sidecars = if d.annotated { &sidecar[..] } else { &[] };
    let p = PaReopenPolicy {
        store: d.p,
        g3_limits: d.g,
        sidecars,
        sidecar_provenance: d.provenance,
    };
    let mut a = Account::open(d.b).unwrap();
    let result = reopen_retained(Path::new(&package), &p, &mut a);
    match result {
        Ok(r) => {
            assert_eq!(r.retained().state(), RetentionState::RetainedUnadmitted);
            assert_eq!(r.retained().declarations().len(), 444);
            assert_eq!(r.retained().wire_lines().len(), 11756);
            assert_eq!(r.census().rows().len(), 6801 + usize::from(d.annotated));
            assert_eq!(a.live(), REFUSAL_BYTES as u64 + r.footprint());
            let bytes = r.answers().bytes().to_vec();
            r.release(&mut a);
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
            let out = hex(&bytes);
            let mut stdout = std::io::stdout().lock();
            writeln!(stdout, "PA-COLD-V1 {out}").unwrap();
        }
        Err(e) => {
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
            eprintln!("PA-COLD-ERROR {e:?}");
            panic!("reopen refused after cleanup");
        }
    }
}
#[test]
fn pa_fresh_process_reproduces_complete_fixed_probes() {
    for (six, annotated) in [(false, false), (true, false), (false, true)] {
        let x = Archive::with_annotation(six, annotated);
        let base = root(if annotated {
            "D01annotations"
        } else if six {
            "D01six"
        } else {
            "D01four"
        });
        let package = base.join("package");
        let p = x.publish(&package);
        let work = base.join("empty");
        fs::create_dir(&work).unwrap();
        let found = value(&child_annotations(&package, &p, &work, annotated));
        assert!(found == x.answers, "full fixed values differ");
        if annotated {
            let denied = child(&package, &p, &work);
            assert!(
                !denied.status.success(),
                "missing explicit annotation policy was accepted"
            );
            assert!(
                String::from_utf8_lossy(&denied.stderr).contains("PA-COLD-ERROR Pa(OutputLength)")
            );
        }
        // SOURCE: Hashes/counts are not the comparison oracle.
        let mut altered = found.clone();
        let n = altered.len();
        altered[n / 2] ^= 1;
        assert!(altered != x.answers);
    }
}
#[test]
fn pa_cold_has_no_original_fixture_or_cache_fallback() {
    let x = Archive::new(false);
    let base = root("D02");
    let package = base.join("package");
    let p = x.publish(&package);
    let work = base.join("empty");
    fs::create_dir(&work).unwrap();
    assert!(value(&child(&package, &p, &work)) == x.answers);
    let commit = fs::read(package.join("COMMIT")).unwrap();
    let slot = u64::from_le_bytes(commit[8..16].try_into().unwrap());
    assert!(slot < 2);
    fs::remove_file(package.join(format!("slot{slot}/source.ndjson"))).unwrap();
    let denied = child(&package, &p, &work);
    assert!(!denied.status.success());
    assert!(String::from_utf8_lossy(&denied.stderr).contains("PA-COLD-ERROR"));
    assert!(!String::from_utf8_lossy(&denied.stdout).contains("PA-COLD-V1 "));
}
fn refuses(package: &Path, p: &PaReopenPolicy<'_>) -> PaStoreError {
    let mut a = Account::open(budget()).unwrap();
    let e = reopen_retained(package, p, &mut a).unwrap_err();
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    e
}
fn frame_payload(bytes: &[u8], probe: usize) -> (usize, usize) {
    let word = |i: usize| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap()) as usize;
    let profile = word(16);
    let selection = word(24 + profile);
    let census = word(32 + profile + selection);
    let mut at = 40 + profile + selection + census;
    for i in 0..5 {
        assert_eq!(word(at), i);
        let len = word(at + 16);
        if i == probe {
            return (at + 24, len);
        }
        at += 24 + len;
    }
    panic!("unknown probe")
}
#[test]
fn pa_cold_refuses_complete_corruption() {
    for case in 0..15 {
        let mut x = Archive::new(false);
        match case {
            0 => {
                let i = x.answers.len() / 2;
                x.answers[i] ^= 1;
            }
            1 => x.answers[8..16].copy_from_slice(&2u64.to_le_bytes()),
            2 => {
                x.answers.pop();
            }
            3 => x.answers.push(0),
            4 => {
                let n = x.selection.len();
                x.selection[n - 1] = b'X';
            }
            5 => {
                let row = x.census[416..]
                    .chunks_exact_mut(80)
                    .find(|r| u64::from_le_bytes(r[56..64].try_into().unwrap()) == 0)
                    .unwrap();
                let reason = u64::from_le_bytes(row[64..72].try_into().unwrap());
                assert!((1..=11).contains(&reason));
                row[64..72].copy_from_slice(&(if reason == 1 { 2u64 } else { 1u64 }).to_le_bytes());
            }
            6 | 7 => {}
            8..=12 => {
                let (start, len) = frame_payload(&x.answers, case - 8);
                assert!(len > 0);
                x.answers[start + len - 1] ^= 1;
            }
            13 => {
                let (start, _) = frame_payload(&x.answers, 0);
                let i = start - 16;
                x.answers[i] ^= 1;
            }
            14 => {
                let (start, _) = frame_payload(&x.answers, 0);
                x.answers[start - 24] = 99;
            }
            _ => unreachable!(),
        }
        let base = root(&format!("D03-{case}"));
        let package = base.join("package");
        let p = x.publish(&package);
        let mut rp = policy(p);
        if case == 6 {
            rp.g3_limits.receipt_bytes -= 1;
        }
        if case == 7 {
            rp.sidecar_provenance = Some([1; 32]);
        }
        assert_eq!(
            refuses(&package, &rp),
            PaStoreError::Pa(PaError::Inventory),
            "semantic corruption did not reach complete comparison"
        );
        // SOURCE: Recomputed transport hashes/pins did not confer semantic replay authority.
    }
    let x = Archive::new(false);
    let base = root("D03pin");
    let package = base.join("package");
    let mut p = x.publish(&package);
    p.manifest_sha256[0] ^= 1;
    assert!(matches!(
        refuses(&package, &policy(p)),
        PaStoreError::Integrity
    ));

    // SOURCE: A changed raw member cannot be coherently re-pinned as the fixed P-A corpus.
    // Test the transport refusal and the direct fresh raw owner's independent corpus check separately.
    let x = Archive::new(false);
    let base = root("D03raw");
    let package = base.join("package");
    let p = x.publish(&package);
    let mut raw = x.raw.clone();
    let marker = b"\"githash\":\"";
    let i = raw.windows(marker.len()).position(|w| w == marker).unwrap() + marker.len();
    raw[i] = if raw[i] == b'2' { b'3' } else { b'2' };
    fs::write(package.join("slot0/source.ndjson"), &raw).unwrap();
    assert_eq!(refuses(&package, &policy(p)), PaStoreError::Integrity);
    let mut a = Account::open(budget()).unwrap();
    assert!(matches!(
        retain_pa(&raw, &limits(), &gl(), &mut a),
        Err(PaError::Corpus)
    ));
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}
fn cut(l: &mut Limits, c: CounterId, n: u64) {
    match c {
        CounterId::Work => l.work = n,
        CounterId::Read => l.read = n,
        CounterId::Compare => l.compare = n,
        CounterId::Output => l.output = n,
        CounterId::Hashed => l.hashed = n,
        CounterId::Allowance => l.allowance = n,
        CounterId::Live => l.live = n,
        _ => unreachable!(),
    }
}
#[test]
fn pa_cold_rebuild_overlap_first_status_cleanup() {
    let x = Archive::new(false);
    let base = root("D04");
    let package = base.join("package");
    let p = x.publish(&package);
    let rp = policy(p);
    let before = fs::read(package.join("COMMIT")).unwrap();
    let mut measured = Account::open(budget()).unwrap();
    let r = reopen_retained(&package, &rp, &mut measured).unwrap();
    assert_eq!(measured.live(), REFUSAL_BYTES as u64 + r.footprint());
    r.release(&mut measured);
    assert_eq!(measured.live(), REFUSAL_BYTES as u64);
    for counter in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
    ] {
        let exact = if counter == CounterId::Live {
            measured.live_peak()
        } else {
            measured.spent(counter)
        };
        assert!(exact > 1);
        for short in [false, true] {
            let mut l = budget();
            cut(&mut l, counter, exact - u64::from(short));
            let mut a = Account::open(l).unwrap();
            let result = reopen_retained(&package, &rp, &mut a);
            assert_eq!(result.is_err(), short);
            if let Ok(r) = result {
                r.release(&mut a);
            }
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(first.counter(), counter.code());
                assert_eq!(a.charge(Event::PaQueryWrite, Debit::work(1)), Err(first));
            }
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
            assert!(fs::read(package.join("COMMIT")).unwrap() == before);
        }
    }
    // SOURCE: Target a new query read after real raw/census reconstruction, rather than a prior transport mismatch.
    let mut low = limits();
    low.query_nodes = 1;
    let mut a = Account::open(budget()).unwrap();
    let r = retain_pa(&x.raw, &low, &gl(), &mut a).unwrap();
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let live = a.live();
    let e = fixed_probes(&r, &c, &x.selection, &mut a).unwrap_err();
    let PaError::Refused(first) = e else {
        panic!("wrong new-query failure")
    };
    assert_eq!(first.counter(), ExternalBound::PaQueryNodes.code());
    assert_eq!(first.denied(), 2);
    assert_eq!(first.ceiling(), 1);
    assert_eq!(a.live(), live);
    assert_eq!(a.refusal(), Some(first));
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    for short in [false, true] {
        let mut l = limits();
        l.query_output_bytes = x.answers.len() as u64 - u64::from(short);
        let mut a = Account::open(budget()).unwrap();
        let r = retain_pa(&x.raw, &l, &gl(), &mut a).unwrap();
        let c = collect_census(&r, &[], None, &mut a).unwrap();
        let live = a.live();
        let q = fixed_probes(&r, &c, &x.selection, &mut a);
        assert_eq!(q.is_err(), short);
        if let Ok(q) = q {
            q.release(&mut a);
        } else {
            let first = a.refusal().unwrap();
            assert_eq!(first.counter(), ExternalBound::PaQueryOutputBytes.code());
            assert_eq!(first.event_code(), Event::PaQueryWrite.code());
        }
        assert_eq!(a.live(), live);
        c.release(&mut a);
        release_retained(r, &mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
    }
}
/// Complete typed-name frame: u64 count, then tag0/u64 length/UTF8.
fn name_frame(segments: &[&[u8]]) -> Vec<u8> {
    let mut f = (segments.len() as u64).to_le_bytes().to_vec();
    for s in segments {
        f.push(0);
        f.extend_from_slice(&(s.len() as u64).to_le_bytes());
        f.extend_from_slice(s);
    }
    f
}
#[test]
fn pa_cold_rechecks_cores_and_all_four_query_families() {
    let x = Archive::with_checked_cores();
    let base = root("E05");
    let package = base.join("package");
    let p = x.publish(&package);
    let rp = policy(p);
    // SOURCE: The reopened archive is the only source here; the original bytes build the reference.
    let mut a = Account::open(budget()).unwrap();
    let cold = reopen_retained(&package, &rp, &mut a).unwrap();
    assert!(
        cold.answers().bytes() == x.answers,
        "D01 retained probe equivalence"
    );
    let stored = read_package(&package, &p, &mut a).unwrap();
    assert_eq!(stored.member_count(), 6);
    let (core, receipt) = (
        stored.member_bytes(4).unwrap(),
        stored.member_bytes(5).unwrap(),
    );
    assert!(core == x.core && receipt == x.receipt);
    // SOURCE (g3/receipt.rs): the receipt's own framing; section 5 is 20 limit words, then the
    // eight account-observation words, then the disposition byte.
    let layout = g3::receipt::layout(receipt).unwrap();
    let history = layout.observations + 8 * 20..layout.observations + 8 * 28;
    assert_eq!(history.end + 1, receipt.len());
    // Stored bytes are only compared with a fresh checked import: any changed core byte, any
    // changed receipt byte outside the account history, or changed framing refuses. Cases 8-10
    // pin the excluded range's edges: the first limit byte, the disposition byte just after the
    // history, and the last limit byte just before it (C459-F01).
    for case in 0..11 {
        let (mut c, mut r) = (core.to_vec(), receipt.to_vec());
        match case {
            0 => {
                let middle = c.len() / 2;
                c[middle] ^= 1;
            }
            1 => {
                let middle = r.len() / 2;
                r[middle] ^= 1;
            }
            2 => {
                r.pop();
            }
            3 => c.push(0),
            // A census row, an evidence field, a helper path and an output reference.
            4 => r[layout.rows + 1] ^= 1,
            5 => r[layout.evidence + 4] ^= 1,
            6 => r[layout.paths + 4] ^= 1,
            7 => r[layout.outputs + 4] ^= 1,
            // A request limit, the disposition and the last limit byte.
            8 => r[layout.observations] ^= 1,
            9 => r[history.end] ^= 1,
            _ => r[history.start - 1] ^= 1,
        }
        let live = a.live();
        assert_eq!(
            replay_checked_cores(cold.retained(), &c, &r, &mut a).unwrap_err(),
            PaError::Inventory
        );
        assert_eq!(a.live(), live);
    }
    // The stored receipt came from another account history: equal data still passes, the fresh
    // receipt differs from it in the eight account words only, and a change to any one of the
    // 64 history bytes still passes (C459-F01).
    let cores = replay_checked_cores(cold.retained(), core, receipt, &mut a).unwrap();
    let fresh = cores.checked().receipt().bytes();
    assert_eq!(fresh.len(), receipt.len());
    assert!(fresh[history.clone()] != receipt[history.clone()]);
    assert!(fresh[..history.start] == receipt[..history.start]);
    assert!(fresh[history.end..] == receipt[history.end..]);
    assert_eq!(history.len(), 64);
    for at in history.clone() {
        let mut other = receipt.to_vec();
        other[at] ^= 1;
        replay_checked_cores(cold.retained(), core, &other, &mut a)
            .unwrap()
            .release(&mut a);
    }
    let q = open_session(cold.retained(), cold.census(), &mut a).unwrap();

    let mut b = Account::open(budget()).unwrap();
    let r0 = retain_pa(&x.raw, &limits(), &gl(), &mut b).unwrap();
    let c0 = collect_census(&r0, &[], None, &mut b).unwrap();
    let q0 = open_session(&r0, &c0, &mut b).unwrap();
    let k0 = checked_cores(&r0, &mut b).unwrap();
    let found = |l: NameLookup| match l {
        NameLookup::Found(n) => n,
        other => panic!("not found: {other:?}"),
    };
    // All four query families, cold and from the original bytes: complete equal typed values;
    // only the per-process receiver differs.
    let paths: [&[&[u8]]; 4] = [
        &[b"Semigroup"],
        &[b"Monoid"],
        &[b"Monoid", b"mk"],
        &[b"Monoid", b"toSemigroup"],
    ];
    for path in paths {
        let n = found(q.resolve(&name_frame(path), &mut a).unwrap());
        assert_eq!(n, found(q0.resolve(&name_frame(path), &mut b).unwrap()));
        // Every answer carries its own session's key; only the receiver is normalized, then the
        // complete typed values are compared.
        let d = q.declaration(n, &mut a).unwrap();
        let mut d0 = q0.declaration(n, &mut b).unwrap();
        assert_eq!((d.key, d0.key), (q.key(), q0.key()));
        assert_ne!(d.key.receiver, d0.key.receiver);
        d0.key.receiver = d.key.receiver;
        assert_eq!(d, d0);
        let d0 = q0.declaration(n, &mut b).unwrap();

        let deps = q.dependencies(&d, &mut a).unwrap();
        let mut deps0 = q0.dependencies(&d0, &mut b).unwrap();
        assert_eq!(
            (deps.key, deps0.key, deps.root, deps0.root),
            (q.key(), q0.key(), n, n)
        );
        deps0.key.receiver = deps.key.receiver;
        assert_eq!(deps, deps0, "complete dependency answers");
        deps.release(&mut a);
        deps0.release(&mut b);

        let gaps = q.unsupported_fields(&d, &mut a).unwrap();
        let mut gaps0 = q0.unsupported_fields(&d0, &mut b).unwrap();
        assert_eq!(
            (gaps.key, gaps0.key, gaps.name, gaps0.name),
            (q.key(), q0.key(), n, n)
        );
        gaps0.key.receiver = gaps.key.receiver;
        assert_eq!(gaps, gaps0, "complete unsupported answers");
        gaps.release(&mut a);
        gaps0.release(&mut b);

        let k = q.constituents(&d, &cores, &mut a).unwrap();
        let mut kk = q0.constituents(&d0, &k0, &mut b).unwrap();
        match (&k, &mut kk) {
            (ConstituentAnswer::Core(k), ConstituentAnswer::Core(kk)) => {
                assert_eq!((k.key, kk.key, k.name, kk.name), (q.key(), q0.key(), n, n));
                kk.key.receiver = k.key.receiver;
                assert!(
                    path.len() == 1,
                    "only the selected classes have checked cores"
                );
            }
            (ConstituentAnswer::Unsupported(_), ConstituentAnswer::Unsupported(_)) => {
                assert!(path.len() == 2);
            }
            _ => panic!("cold and original constituent answers differ"),
        }
        assert_eq!(k, kk, "complete constituent answers");
        k.release(&mut a);
        kk.release(&mut b);
    }
    k0.release(&mut b);
    q0.close(&mut b);
    c0.release(&mut b);
    release_retained(r0, &mut b);
    assert_eq!(b.live(), REFUSAL_BYTES as u64);
    q.close(&mut a);
    cores.release(&mut a);
    stored.release(&mut a);
    cold.release(&mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}
