//! PROPOSED: P3S own transport controls. NOT RUN until exact-image native execution is recorded.
#![cfg(windows)]
use lean_transpiler::{
    g3,
    pa::{
        self, CorpusLocator, PaError, PaLimits, PaStoreError, PaStorePolicy, RetentionState,
        census::{collect_census, encode_census_rows},
        format::{self, Manifest, Section},
        retention::{release_retained, retain_pa},
        store::{read_package, write_package},
    },
};
use master_graph_types::composition::{
    meter::{Account, CounterId, Debit, Event, Limits, REFUSAL_BYTES},
    wire,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
const RAW: &[u8] = include_bytes!("fixtures/monoid_a.ndjson");
const OPAQUE_CORE: &[u8] = b"opaque-core";
const OPAQUE_RECEIPT: &[u8] = b"opaque-receipt";
fn budget() -> Limits {
    let n = u64::MAX / 4;
    Limits {
        work: n,
        read: n,
        compare: n,
        output: n,
        hashed: n,
        allowance: n,
        live: n,
        candidates: n,
        max_depth: u32::MAX,
        max_term_nodes: u32::MAX,
        max_proof_nodes: u32::MAX,
        max_search_states: u32::MAX,
        max_counter_carrier: u32::MAX,
        max_counter_candidates: u32::MAX,
    }
}
fn limits(bytes: u64) -> PaLimits {
    PaLimits {
        manifest_bytes: 4096,
        package_bytes: bytes,
        members: 6,
        raw_bytes: 658119,
        records: 11756,
        index_entries: 12200,
        census_rows: 6810,
        name_bytes: 256,
        name_segments: 32,
        query_nodes: 1024,
        dependency_edges: 1024,
        query_output_bytes: 1000000,
        cache_bytes: 1000000,
    }
}
fn g3_limits() -> g3::G3Limits {
    let n = u64::MAX / 4;
    g3::G3Limits {
        input_bytes: 658119,
        line_bytes: 1378,
        json_nesting: n,
        table_entries: n,
        declarations: n,
        group_edges: n,
        expression_depth: n,
        delta_depth: n,
        telescope_fields: n,
        substitution_entries: n,
        receiver_path: n,
        generated_nodes: n,
        generated_depth: n,
        reduction_steps: n,
        memo_entries: n,
        memo_key_bytes: n,
        memo_result_bytes: n,
        dependency_edges: n,
        receipt_rows: n,
        receipt_bytes: n,
    }
}
fn digest(b: &[u8]) -> [u8; 32] {
    let mut a = Account::open(budget()).unwrap();
    wire::hash_input(&mut a, Event::PaPackageRead, b).unwrap()
}
struct Archive {
    manifest: Vec<u8>,
    census: Vec<u8>,
    selected: Vec<u8>,
    policy: PaStorePolicy,
    six: bool,
}
impl Archive {
    fn new(tag: &str, capacity: u64) -> Self {
        Self::with_optional_members(tag, capacity, false)
    }
    fn with_optional_members(tag: &str, capacity: u64, six: bool) -> Self {
        let l = limits(capacity);
        let mut a = Account::open(budget()).unwrap();
        let r = retain_pa(RAW, &l, &g3_limits(), &mut a).unwrap();
        let c = collect_census(&r, &[], None, &mut a).unwrap();
        let mut census = vec![0; c.encoded_len().unwrap()];
        encode_census_rows(&c, &mut census, &mut a).unwrap();
        c.release(&mut a);
        release_retained(r, &mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        let mut selected = Vec::new();
        selected.extend_from_slice(&1_u64.to_le_bytes());
        selected.push(0);
        selected.extend_from_slice(&6_u64.to_le_bytes());
        selected.extend_from_slice(b"Monoid");
        let sections = [
            Some(Section {
                name: format::MEMBERS[0],
                bytes: RAW.len() as u64,
                sha256: digest(RAW),
            }),
            Some(Section {
                name: format::MEMBERS[1],
                bytes: census.len() as u64,
                sha256: digest(&census),
            }),
            Some(Section {
                name: format::MEMBERS[2],
                bytes: selected.len() as u64,
                sha256: digest(&selected),
            }),
            Some(Section {
                name: format::MEMBERS[3],
                bytes: 0,
                sha256: digest(&[]),
            }),
            six.then(|| Section {
                name: format::MEMBERS[4],
                bytes: OPAQUE_CORE.len() as u64,
                sha256: digest(OPAQUE_CORE),
            }),
            six.then(|| Section {
                name: format::MEMBERS[5],
                bytes: OPAQUE_RECEIPT.len() as u64,
                sha256: digest(OPAQUE_RECEIPT),
            }),
        ];
        let m = Manifest {
            corpus: CorpusLocator::PA,
            state: if six {
                RetentionState::ReplayRequired
            } else {
                RetentionState::RetainedUnadmitted
            },
            provenance: [
                Some("caller annotation"),
                None,
                None,
                Some(tag),
                Some(""),
                None,
            ],
            selected_name: &selected,
            limits: l,
            sections,
        };
        let mut manifest = vec![0; 4096];
        let n = format::encode_manifest(&m, &l, &mut manifest, &mut a).unwrap();
        manifest.truncate(n);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        let policy = PaStorePolicy {
            limits: l,
            manifest_sha256: digest(&manifest),
        };
        Self {
            manifest,
            census,
            selected,
            policy,
            six,
        }
    }
    fn members(&self) -> [Option<&[u8]>; 6] {
        [
            Some(RAW),
            Some(&self.census),
            Some(&self.selected),
            Some(&[]),
            if self.six { Some(OPAQUE_CORE) } else { None },
            if self.six { Some(OPAQUE_RECEIPT) } else { None },
        ]
    }
    fn total(&self) -> u64 {
        self.manifest.len() as u64
            + RAW.len() as u64
            + self.census.len() as u64
            + self.selected.len() as u64
            + if self.six {
                (OPAQUE_CORE.len() + OPAQUE_RECEIPT.len()) as u64
            } else {
                0
            }
    }
    fn write(&self, root: &Path, a: &mut Account) -> Result<pa::PaStoreCommit, PaStoreError> {
        write_package(root, &self.manifest, &self.members(), &self.policy, a)
    }
    fn check(&self, root: &Path) {
        let mut a = Account::open(budget()).unwrap();
        let package = read_package(root, &self.policy, &mut a).unwrap();
        assert_eq!(package.manifest_bytes(), self.manifest);
        let count = if self.six { 6 } else { 4 };
        assert_eq!(package.member_count(), count);
        for (i, b) in self.members().iter().take(count).enumerate() {
            assert_eq!(package.member_bytes(i), *b);
        }
        package.release(&mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
    }
}
fn root(name: &str) -> PathBuf {
    let base = PathBuf::from(
        std::env::var_os("PA_STORE_TEST_ROOT").expect("explicit isolated scratch root required"),
    );
    assert!(base.is_absolute());
    fs::create_dir_all(&base).unwrap();
    let p = base.join(format!("{}_{}", std::process::id(), name));
    assert!(!p.exists());
    p
}
fn install(x: &Archive, p: &Path) {
    let mut a = Account::open(budget()).unwrap();
    x.write(p, &mut a).unwrap().release(&mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}
#[test]
fn pa_store_inventory_and_atomic_manifest() {
    let old = Archive::new("A", 2_000_000);
    let new = Archive::new("B", 2_000_000);
    let measured = root("measure0");
    let subject = root("subject0");
    install(&old, &measured);
    install(&old, &subject);
    old.check(&subject);
    let mut full = Account::open(budget()).unwrap();
    new.write(&measured, &mut full).unwrap().release(&mut full);
    new.check(&measured);
    let before = fs::read(subject.join("COMMIT")).unwrap();
    let mut l = budget();
    l.read = full.spent(CounterId::Read) - 1;
    let mut short = Account::open(l).unwrap();
    let result = new.write(&subject, &mut short);
    let first = short
        .refusal()
        .expect("one short reaches final precommit debit");
    assert!(matches!(result,Err(PaStoreError::Pa(PaError::Refused(r))) if r==first));
    assert_eq!(first.counter(), CounterId::Read.code());
    assert_eq!(
        short.charge(Event::PaPackageWrite, Debit::work(1)),
        Err(first)
    );
    assert_eq!(short.live(), REFUSAL_BYTES as u64);
    assert_eq!(fs::read(subject.join("COMMIT")).unwrap(), before);
    assert!(subject.join("slot1/manifest.bin").is_file());
    assert!(subject.join("COMMIT.next").is_file());
    old.check(&subject);
    install(&new, &subject);
    new.check(&subject);
    assert!(read_package(&subject, &old.policy, &mut Account::open(budget()).unwrap()).is_err());
}
fn refuse(p: &Path, policy: &PaStorePolicy) {
    let mut a = Account::open(budget()).unwrap();
    assert!(read_package(p, policy, &mut a).is_err());
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}
fn change(p: &Path, at: usize) {
    let mut b = fs::read(p).unwrap();
    b[at] ^= 1;
    fs::write(p, b).unwrap();
}
#[test]
fn pa_refuses_tampered_source_manifest_census_and_inventory() {
    let x = Archive::new("caller-source-A", 2_000_000);
    for case in 0..15 {
        let p = root(&format!("corrupt_{case}"));
        install(&x, &p);
        let slot = p.join("slot0");
        let mut policy = x.policy;
        match case {
            0 => change(&slot.join("source.ndjson"), 0),
            1 => change(&slot.join("census.bin"), 416 + 24),
            2 => change(&slot.join("manifest.bin"), 0),
            3 => {
                let at = x
                    .manifest
                    .windows(15)
                    .position(|s| s == b"caller-source-A")
                    .unwrap();
                change(&slot.join("manifest.bin"), at);
            }
            4 => change(&slot.join("selection.bin"), 17),
            5 => fs::write(slot.join("answers.bin"), [1]).unwrap(),
            6 => fs::remove_file(slot.join("census.bin")).unwrap(),
            7 => fs::write(slot.join("extra.bin"), []).unwrap(),
            8 => fs::rename(slot.join("census.bin"), slot.join("Census.bin")).unwrap(),
            9 => {
                let mut b = fs::read(slot.join("census.bin")).unwrap();
                b.push(0);
                fs::write(slot.join("census.bin"), b).unwrap();
            }
            10 => {
                let other = root("hardlink");
                fs::hard_link(slot.join("census.bin"), other).unwrap();
            }
            11 => {
                fs::write(slot.join("census.bin:extra"), b"named stream").unwrap();
            }
            12 => {
                // Changed pin still cannot authorize a traversal name in the format schema.
                let mut b = x.manifest.clone();
                let at = b.windows(10).position(|s| s == b"census.bin").unwrap();
                b[at..at + 10].copy_from_slice(b"../bad.bin");
                policy.manifest_sha256 = digest(&b);
                fs::write(slot.join("manifest.bin"), &b).unwrap();
                let mut c = fs::read(p.join("COMMIT")).unwrap();
                c[24..56].copy_from_slice(&policy.manifest_sha256);
                fs::write(p.join("COMMIT"), c).unwrap();
            }
            13 => {
                change(&p.join("COMMIT"), 16);
            }
            14 => {
                let target = root("junction");
                fs::rename(&slot, &target).unwrap();
                let out = std::process::Command::new("powershell.exe")
                    .args(["-NoProfile", "-NonInteractive", "-Command",
                        "$ErrorActionPreference='Stop'; New-Item -ItemType Junction -Path $env:PA_STORE_LINK -Target $env:PA_STORE_TARGET | Out-Null"])
                    .env("PA_STORE_LINK", &slot).env("PA_STORE_TARGET", &target)
                    .output().unwrap();
                assert!(
                    out.status.success(),
                    "required junction fixture unavailable"
                );
            }
            _ => unreachable!(),
        }
        refuse(&p, &policy);
    }
    // A duplicate descriptor is refused even with the attacker's replacement manifest pin.
    let p = root("duplicate");
    install(&x, &p);
    let mut b = x.manifest.clone();
    let at = b.windows(10).position(|s| s == b"census.bin").unwrap();
    b[at - 8..at].copy_from_slice(&13_u64.to_le_bytes());
    b.splice(at..at + 10, b"source.ndjson".iter().copied());
    let mut policy = x.policy;
    policy.manifest_sha256 = digest(&b);
    fs::write(p.join("slot0/manifest.bin"), &b).unwrap();
    let mut c = fs::read(p.join("COMMIT")).unwrap();
    c[16..24].copy_from_slice(&(b.len() as u64).to_le_bytes());
    c[24..56].copy_from_slice(&policy.manifest_sha256);
    c[56..64].copy_from_slice(&(x.total() + 3).to_le_bytes());
    fs::write(p.join("COMMIT"), c).unwrap();
    refuse(&p, &policy);
}
#[test]
fn pa_io_and_rebuild_overlap_is_funded() {
    // Transport-only: P3R semantic rebuild and its additional overlap remain NOT RUN/unimplemented.
    let draft = Archive::new("A", 2_000_000);
    let total = draft.total();
    let exact = Archive::new("A", total);
    assert_eq!(exact.total(), total);
    let p = root("exactbytes");
    install(&exact, &p);
    exact.check(&p);
    let mut short_policy = exact.policy;
    short_policy.limits.package_bytes = total - 1;
    let denied = root("shortbytes");
    let mut a = Account::open(budget()).unwrap();
    assert!(
        matches!(write_package(&denied, &exact.manifest, &exact.members(), &short_policy, &mut a),Err(PaStoreError::Pa(PaError::Refused(r)))
        if r.counter()==master_graph_types::composition::meter::ExternalBound::PaPackageBytes.code())
    );
    assert!(!denied.exists());
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    // All partial grants unwind, including simultaneous prior archive/input/IO/staging metadata.
    let x = Archive::new("A", 2_000_000);
    let p = root("meteredread");
    install(&x, &p);
    let mut measured = Account::open(budget()).unwrap();
    read_package(&p, &x.policy, &mut measured)
        .unwrap()
        .release(&mut measured);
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
        for short in [false, true] {
            let mut l = budget();
            let n = exact - u64::from(short);
            match counter {
                CounterId::Read => l.read = n,
                CounterId::Output => l.output = n,
                CounterId::Allowance => l.allowance = n,
                CounterId::Live => l.live = n,
                _ => unreachable!(),
            }
            let mut a = Account::open(l).unwrap();
            let result = read_package(&p, &x.policy, &mut a);
            assert_eq!(result.is_err(), short);
            if let Ok(owner) = result {
                owner.release(&mut a);
            }
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(first.counter(), counter.code());
                assert_eq!(a.charge(Event::PaPackageWrite, Debit::work(1)), Err(first));
            }
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
        }
    }
    // Read-only inactive payload forces an actual bounded permission failure before active commit.
    let y = Archive::new("B", 2_000_000);
    install(&y, &p);
    let file = p.join("slot0/source.ndjson");
    let mut perm = fs::metadata(&file).unwrap().permissions();
    perm.set_readonly(true);
    fs::set_permissions(&file, perm).unwrap();
    let before = fs::read(p.join("COMMIT")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    assert!(x.write(&p, &mut a).is_err());
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    assert_eq!(fs::read(p.join("COMMIT")).unwrap(), before);
    let mut perm = fs::metadata(&file).unwrap().permissions();
    perm.set_readonly(false);
    fs::set_permissions(file, perm).unwrap();
    y.check(&p);
    // A real reader pin denies final replacement: the old commit and active slot remain usable.
    use std::os::windows::fs::OpenOptionsExt;
    let pinned = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(p.join("COMMIT"))
        .unwrap();
    let before = fs::read(p.join("COMMIT")).unwrap();
    let mut a = Account::open(budget()).unwrap();
    assert!(matches!(
        x.write(&p, &mut a),
        Err(PaStoreError::Io { operation: 11, .. })
    ));
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    assert_eq!(fs::read(p.join("COMMIT")).unwrap(), before);
    drop(pinned);
    y.check(&p);
}

#[test]
fn pa_store_contract_total_excludes_commit() {
    // SOURCE: Contract v1 line48 and format::package_size define T as manifest+payloads.
    // Fixed-width limit fields keep the frame length unchanged at the exact ceiling.
    // Optional nonempty core/receipt payloads are opaque transport fixtures, not checked evidence.
    for six in [false, true] {
        let draft = Archive::with_optional_members("boundary", 2_000_000, six);
        let payload_bytes: u64 = draft
            .members()
            .iter()
            .flatten()
            .map(|b| b.len() as u64)
            .sum();
        let t = draft.manifest.len() as u64 + payload_bytes;
        let exact = Archive::with_optional_members("boundary", t, six);
        assert_eq!(exact.manifest.len(), draft.manifest.len());
        assert_eq!(exact.total(), t);
        let path = root(if six { "contract6" } else { "contract4" });
        let mut a = Account::open(budget()).unwrap();
        let receipt = exact.write(&path, &mut a).unwrap();
        assert_eq!(receipt.package_bytes, t);
        receipt.release(&mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        let commit = fs::read(path.join("COMMIT")).unwrap();
        assert_eq!(commit.len(), 64);
        assert_eq!(u64::from_le_bytes(commit[56..64].try_into().unwrap()), t);
        let package = read_package(&path, &exact.policy, &mut a).unwrap();
        assert_eq!(package.member_count(), if six { 6 } else { 4 });
        assert_eq!(
            package.footprint(),
            std::mem::size_of::<pa::StoredPaPackage>() as u64 + t
        );
        assert_eq!(a.live(), REFUSAL_BYTES as u64 + package.footprint());
        assert_eq!(package.manifest_bytes(), exact.manifest);
        for (i, b) in exact.members().iter().flatten().enumerate() {
            assert_eq!(package.member_bytes(i), Some(*b));
        }
        package.release(&mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        // T-1 is an explicit caller budget cut; it must refuse before context/FS effects.
        // The helper never unwraps encoding of a manifest already beyond its own ceiling.
        let mut short_manifest = exact.manifest.clone();
        let mut short_census = exact.census.clone();
        let mut short = exact.policy;
        short.limits.package_bytes = t - 1;
        // Fixed v1 framing: manifest limits start after 8+2+2+1+32+32+8+8 bytes;
        // census limits start after 8+32+32+8+8. PackageBytes is their second U64.
        let manifest_package = 8 + 2 + 2 + 1 + 32 + 32 + 8 + 8 + 8;
        let census_package = 8 + 32 + 32 + 8 + 8 + 8;
        short_manifest[manifest_package..manifest_package + 8]
            .copy_from_slice(&(t - 1).to_le_bytes());
        short_census[census_package..census_package + 8].copy_from_slice(&(t - 1).to_le_bytes());
        let old_census_hash = digest(&exact.census);
        let sites: Vec<usize> = short_manifest
            .windows(32)
            .enumerate()
            .filter_map(|(i, b)| (b == old_census_hash).then_some(i))
            .collect();
        assert_eq!(sites.len(), 1);
        short_manifest[sites[0]..sites[0] + 32].copy_from_slice(&digest(&short_census));
        short.manifest_sha256 = digest(&short_manifest);
        assert_eq!(
            u64::from_le_bytes(
                short_manifest[manifest_package..manifest_package + 8]
                    .try_into()
                    .unwrap()
            ),
            short.limits.package_bytes
        );
        assert_eq!(
            u64::from_le_bytes(
                short_census[census_package..census_package + 8]
                    .try_into()
                    .unwrap()
            ),
            short.limits.package_bytes
        );
        let mut short_members = exact.members();
        short_members[1] = Some(&short_census);
        let mut denied = Account::open(budget()).unwrap();
        let result = write_package(&path, &short_manifest, &short_members, &short, &mut denied);
        let first = denied.refusal().unwrap();
        assert!(matches!(result, Err(PaStoreError::Pa(PaError::Refused(r))) if r == first));
        assert_eq!(
            first.counter(),
            master_graph_types::composition::meter::ExternalBound::PaPackageBytes.code()
        );
        assert_eq!(first.denied(), t);
        assert_eq!(first.ceiling(), t - 1);
        assert_eq!(
            first
                .event(&master_graph_types::composition::meter::EVENT_REGISTRY_ID)
                .unwrap(),
            Event::PaPackageRead
        );
        assert_eq!(
            denied.charge(Event::PaPackageWrite, Debit::work(1)),
            Err(first)
        );
        assert_eq!(denied.live(), REFUSAL_BYTES as u64);
        assert_eq!(fs::read(path.join("COMMIT")).unwrap(), commit);
        assert!(!path.join("slot1").exists());
        assert!(!path.join("COMMIT.next").exists());
        assert!(!path.join("writer.lock").exists());
        exact.check(&path);
    }
}
