use super::*;
fn caps() -> Caps {
    Caps {
        file: 2_000_000,
        total: 20_000_000,
        nodes: 100_000,
        depth: 100,
    }
}
fn context() -> Context {
    Context {
        digest: digest(b"tiny-source"),
        length: 11,
        g3: [1_000_000; 20],
        checker: Limits {
            work: 1 << 50,
            read: 1 << 50,
            compare: 1 << 50,
            output: 1 << 50,
            hashed: 1 << 50,
            allowance: 1 << 50,
            live: 1 << 50,
            candidates: 0,
            max_depth: 1000,
            max_term_nodes: 10000,
            max_proof_nodes: 0,
            max_search_states: 0,
            max_counter_carrier: 0,
            max_counter_candidates: 0,
        },
    }
}
fn u32b(b: &mut Vec<u8>, v: u32) {
    b.extend(v.to_le_bytes())
}
fn u64b(b: &mut Vec<u8>, v: u64) {
    b.extend(v.to_le_bytes())
}
fn r(k: Key, b: &mut Vec<u8>) {
    k.append(b)
}
fn sort_template(successors: u32) -> Vec<u8> {
    let mut b = Vec::new();
    u32b(&mut b, 1);
    for _ in 1..successors {
        b.push(1)
    }
    b.push(2);
    u32b(&mut b, 0);
    frame(0x0101, &b)
}
fn one_sort(t: Key) -> Vec<u8> {
    let mut b = Vec::new();
    u32b(&mut b, 1);
    u64b(&mut b, 1);
    r(t, &mut b);
    u64b(&mut b, 1);
    b.push(2);
    u32b(&mut b, 0);
    u64b(&mut b, 0);
    u64b(&mut b, 0);
    frame(0x0104, &b)
}
fn declared(structure: Key, name: &[u8]) -> Vec<u8> {
    let x = context();
    let mut b = vec![0];
    b.extend(x.digest);
    u64b(&mut b, x.length);
    u64b(&mut b, 1);
    b.push(0);
    u64b(&mut b, name.len() as u64);
    b.extend(name);
    r(structure, &mut b);
    frame(0x0106, &b)
}
fn members() -> Vec<Vec<u8>> {
    let mut v = (1..=6).map(sort_template).collect::<Vec<_>>();
    let a = one_sort(key(&v[0]).unwrap());
    let b = one_sort(key(&v[1]).unwrap());
    let d = declared(key(&a).unwrap(), b"Semigroup");
    let e = declared(key(&b).unwrap(), b"Monoid");
    v.extend([a, b, d, e]);
    v
}
fn native_pair(source: &[Vec<u8>]) -> (Vec<u8>, Vec<u8>) {
    use master_graph_types::composition::snapshot_candidate::{SourceObject, prepare_candidate};
    let mut a = Account::open(context().checker).unwrap();
    let staged = source.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let owned = prepare_candidate(
        &staged,
        &[SourceObject {
            bytes: b"tiny-source",
        }],
        &mut a,
    )
    .unwrap();
    let artifact = owned.value().artifact(&mut a).unwrap().to_vec();
    let publication = owned.value().publication(&mut a).unwrap().to_vec();
    owned.release(&mut a);
    assert_eq!(a.live(), 27);
    (artifact, publication)
}
#[test]
fn independent_pair_matches_native_writer_and_reconstructs_members() {
    let source = members();
    let (a, p) = native_pair(&source);
    let c = context();
    let model = content::model(&source, caps(), &c).unwrap();
    let original = content::pair(&a, &p, &source, caps(), &c).unwrap();
    assert_eq!(original, b"tiny-source");
    assert!(content::reconstruct(&source, &model, original, &c).unwrap() > 27);
    assert_eq!(model.bytes.len(), 10);
    assert_eq!(model.templates.len(), 6);
    assert_eq!(model.structures.len(), 2);
}
#[test]
fn independent_pair_rejects_complete_byte_and_order_corruption() {
    let source = members();
    let (a, p) = native_pair(&source);
    let c = context();
    let mut tail = a.clone();
    tail.push(0);
    assert!(content::pair(&tail, &p, &source, caps(), &c).is_err());
    let mut root = p.clone();
    *root.last_mut().unwrap() ^= 1;
    assert!(matches!(
        content::pair(&a, &root, &source, caps(), &c),
        Err(Error::Mismatch("complete publication/root bytes"))
    ));
    let first = 63;
    let n = u64::from_le_bytes(a[first..first + 8].try_into().unwrap()) as usize;
    let second = first + 8 + n;
    let m = u64::from_le_bytes(a[second..second + 8].try_into().unwrap()) as usize;
    let mut swapped = a[..first].to_vec();
    swapped.extend(&a[second..second + 8 + m]);
    swapped.extend(&a[first..second]);
    swapped.extend(&a[second + 8 + m..]);
    assert!(matches!(
        content::pair(&swapped, &p, &source, caps(), &c),
        Err(Error::Format("artifact strict typed-key order"))
    ));
}
#[test]
fn independent_bounds_counts_depth_and_template_eof_are_enforced() {
    let source = members();
    let (mut a, p) = native_pair(&source);
    a[55..63].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(matches!(
        content::pair(&a, &p, &source, caps(), &context()),
        Err(Error::Format("impossible count"))
    ));
    let mut body = Vec::new();
    u32b(&mut body, 0);
    body.extend([1; 20]);
    body.push(0);
    let b = frame(0x0101, &body);
    let mut limit = caps();
    limit.depth = 4;
    assert!(matches!(
        content::template(&b, limit),
        Err(Error::Bound("universe depth"))
    ));
    let mut zero = caps();
    zero.nodes = 0;
    assert!(matches!(
        content::template(&sort_template(1), zero),
        Err(Error::Bound("node budget"))
    ));
    let mut trailing = sort_template(1);
    trailing.push(0);
    assert!(matches!(
        content::template(&trailing, caps()),
        Err(Error::Format("trailing bytes"))
    ));
}
fn law() -> Vec<u8> {
    let mut b = Vec::new();
    u32b(&mut b, 1);
    u64b(&mut b, 1);
    b.push(2);
    u32b(&mut b, 0);
    u64b(&mut b, 1);
    u64b(&mut b, 2);
    u32b(&mut b, 0);
    u32b(&mut b, 0);
    u32b(&mut b, 0);
    b.push(1);
    u64b(&mut b, 1);
    u32b(&mut b, 0);
    b.push(0);
    u32b(&mut b, 0);
    b.push(1);
    u32b(&mut b, 0);
    u64b(&mut b, 2);
    for _ in 0..2 {
        b.push(0);
        u32b(&mut b, 0)
    }
    frame(0x0103, &b)
}
#[test]
fn independent_term_roles_and_all_occurrence_keys_are_checked() {
    let t = content::template(&law(), caps()).unwrap();
    assert_eq!(t.variables, 1);
    assert_eq!(t.signatures[0].args, [0, 0]);
    let mut bad = law();
    let n = bad.len();
    bad[n - 4..].copy_from_slice(&1u32.to_le_bytes());
    assert!(matches!(
        content::template(&bad, caps()),
        Err(Error::Format("term variable"))
    ));
    let source = members();
    let model = content::model(&source, caps(), &context()).unwrap();
    let mut keys = Vec::new();
    for (&owner, s) in &model.structures {
        assert_eq!(s.populations, [1, 0, 0]);
        let o = &s.occurrences[0];
        assert_eq!((o.kind, o.slot), (0, 0));
        let mut a = Account::open(context().checker).unwrap();
        let actual = master_graph_types::composition::wire::occurrence_key(
            &mut a,
            master_graph_types::composition::Event::SnapshotHash,
            master_graph_types::composition::Key {
                domain: Domain::Structure,
                digest: owner.hash,
            },
            master_graph_types::composition::OccurrenceKind::Sort,
            0,
        )
        .unwrap();
        assert_eq!(o.key.hash, actual.digest);
        keys.push(o.key);
    }
    assert_ne!(keys[0], keys[1]);
}

struct EncodedReceipt {
    bytes: Vec<u8>,
    counts: Vec<usize>,
    row_tag: usize,
    binder_mode: usize,
    observation: usize,
}
fn receipt_fixture() -> EncodedReceipt {
    let ctx = context();
    let mut b = b"LOOM-G3-RECEIPT\0".to_vec();
    u32b(&mut b, 1);
    b.extend((PROFILE.len() as u16).to_le_bytes());
    b.extend(PROFILE);
    b.extend(master_graph_types::composition::EVENT_REGISTRY_ID);
    b.extend(ctx.digest);
    u64b(&mut b, ctx.length);
    let mut counts = vec![b.len()];
    u32b(&mut b, 2);
    for (i, name) in [b"Semigroup".as_slice(), b"Monoid".as_slice()]
        .iter()
        .enumerate()
    {
        u32b(&mut b, (i + 1) as u32);
        b.push((i + 1) as u8);
        u32b(&mut b, 1);
        b.push(1);
        u32b(&mut b, name.len() as u32);
        b.extend(*name)
    }
    counts.push(b.len());
    u32b(&mut b, 3);
    let row_tag = b.len();
    for i in 1..=2 {
        b.push(1);
        for v in [1, i, 0, 0] {
            u32b(&mut b, v)
        }
        b.extend([1, 1, 0]);
    }
    b.push(6);
    for v in [1, 2, u32::MAX, u32::MAX] {
        u32b(&mut b, v)
    }
    b.extend([7, 2, 11]);
    u64b(&mut b, 0);
    u64b(&mut b, 0);
    counts.push(b.len());
    u32b(&mut b, 2);
    let mut binder_mode = 0;
    for class in 1..=2 {
        u32b(&mut b, class);
        u64b(&mut b, 0);
        u32b(&mut b, 0);
        u32b(&mut b, 0);
        u32b(&mut b, 1);
        u32b(&mut b, 0);
        binder_mode = b.len();
        b.push(2);
    }
    counts.push(b.len());
    u32b(&mut b, 2);
    for tag in [1, 2] {
        u32b(&mut b, 9);
        u64b(&mut b, 1);
        b.push(tag);
        u64b(&mut b, 2);
        u32b(&mut b, 0);
    }
    counts.push(b.len());
    u32b(&mut b, 2);
    for i in 1..=2 {
        r(
            Key {
                domain: 0x0106,
                hash: [i; 32],
            },
            &mut b,
        );
        r(
            Key {
                domain: 0x0104,
                hash: [i + 2; 32],
            },
            &mut b,
        );
        for n in [1, 0, 0] {
            u64b(&mut b, n)
        }
        u32b(&mut b, 1);
        r(
            Key {
                domain: 0x0101,
                hash: [5; 32],
            },
            &mut b,
        )
    }
    let observation = b.len();
    for v in ctx.g3 {
        u64b(&mut b, v)
    }
    for v in [12, 34, 56, 78, 90, 112, 27, 99] {
        u64b(&mut b, v)
    }
    b.push(1);
    EncodedReceipt {
        bytes: b,
        counts,
        row_tag,
        binder_mode,
        observation,
    }
}
#[test]
fn independent_receipt_reads_all_six_sections_and_separates_observations() {
    let fixture = receipt_fixture();
    let c = context();
    let a = receipt::read(&fixture.bytes, caps(), &c).unwrap();
    assert_eq!((a.rows, a.roles), (3, 1));
    assert_eq!(a.outputs.len(), 2);
    assert_eq!(a.observations, [12, 34, 56, 78, 90, 112, 27, 99]);
    let mut different = fixture.bytes.clone();
    let at = fixture.observation + 160;
    different[at..at + 8].copy_from_slice(&999u64.to_le_bytes());
    let b = receipt::read(&different, caps(), &c).unwrap();
    assert_eq!(a.stable, b.stable);
    assert_ne!(a.observations, b.observations);
    assert_ne!(digest(&fixture.bytes), digest(&different));
}
#[test]
fn independent_receipt_refuses_every_truncation_and_all_count_overflows() {
    let f = receipt_fixture();
    let c = context();
    for end in 0..f.bytes.len() {
        assert!(
            receipt::read(&f.bytes[..end], caps(), &c).is_err(),
            "truncation at{end}"
        )
    }
    for at in f.counts {
        let mut bad = f.bytes.clone();
        bad[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(receipt::read(&bad, caps(), &c).is_err(), "count at{at}")
    }
    let mut extra = f.bytes.clone();
    extra.push(0);
    assert!(matches!(
        receipt::read(&extra, caps(), &c),
        Err(Error::Format("trailing bytes"))
    ));
}
#[test]
fn independent_receipt_refuses_unknown_tags_wrong_context_and_invalid_state() {
    let f = receipt_fixture();
    let mut bad = f.bytes.clone();
    bad[f.row_tag] = 99;
    assert!(matches!(
        receipt::read(&bad, caps(), &context()),
        Err(Error::Format("census key tag"))
    ));
    let mut bad = f.bytes.clone();
    bad[f.binder_mode] = 5;
    assert!(matches!(
        receipt::read(&bad, caps(), &context()),
        Err(Error::Format("binder role/mode"))
    ));
    let mut bad = f.bytes.clone();
    let n = bad.len();
    bad[n - 9..n - 1].copy_from_slice(&0u64.to_le_bytes());
    assert!(matches!(
        receipt::read(&bad, caps(), &context()),
        Err(Error::Format("receipt live/peak"))
    ));
    let mut c = context();
    c.digest[0] ^= 1;
    assert!(matches!(
        receipt::read(&f.bytes, caps(), &c),
        Err(Error::Mismatch("receipt source context"))
    ));
}
#[test]
fn independent_tiny_receipt_cannot_claim_the_full_core1_census() {
    let source = members();
    let model = content::model(&source, caps(), &context()).unwrap();
    let f = receipt_fixture();
    let c = context();
    let receipt = receipt::read(&f.bytes, caps(), &c).unwrap();
    assert!(matches!(
        receipt::crosscheck(&receipt, &model),
        Err(Error::Mismatch("CORE-1 declaration census populations"))
    ));
}
#[test]
fn independent_file_and_aggregate_limits_precede_allocation() {
    let root = std::env::var_os("LOOM_FOREIGN_COMPARE_TEST_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&root).unwrap();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = root.join(format!("compare-small-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("tiny"), b"1234").unwrap();
    let mut c = caps();
    c.file = 3;
    let mut reader = Files {
        caps: c,
        remaining: 100,
    };
    assert!(matches!(
        reader.read(&dir, "tiny"),
        Err(Error::Bound("file/aggregate bytes"))
    ));
    c.file = 4;
    let mut reader = Files {
        caps: c,
        remaining: 7,
    };
    assert_eq!(reader.read(&dir, "tiny").unwrap(), b"1234");
    assert!(matches!(
        reader.read(&dir, "tiny"),
        Err(Error::Bound("file/aggregate bytes"))
    ));
    std::fs::remove_file(dir.join("tiny")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn independent_hash_profile_and_explicit_request_contract() {
    assert_eq!(
        digest(b"abc"),
        [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
            0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
            0xf2, 0x00, 0x15, 0xad
        ]
    );
    assert_eq!(profile(), master_graph_types::composition::wire::PROFILE);
    assert_eq!(crate::digest(&"0f".repeat(32)).unwrap(), [15; 32]);
    assert_eq!(crate::digest(&"FF".repeat(32)).unwrap(), [255; 32]);
    assert!(crate::digest(&"+f".repeat(32)).is_err());
    assert!(crate::digest(&"é".repeat(32)).is_err());
    assert!(crate::numbers::<1>("+1").is_err());
    assert!(crate::numbers::<1>("18446744073709551616").is_err());
    assert!(crate::run(&[]).is_err());
    let mut a = vec![String::new(); 11];
    a[4] = "wrong".into();
    assert!(
        crate::run(&a)
            .unwrap_err()
            .to_string()
            .contains("fixed CORE-1")
    );
}
