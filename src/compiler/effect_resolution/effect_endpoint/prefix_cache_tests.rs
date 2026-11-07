use super::*;

const LENGTHS: &[usize] = &[
    0, 1, 7, 8, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 257, 1023, 1024, 1025,
];

fn bytes(length: usize, salt: u8) -> Vec<u8> {
    (0..length)
        .map(|i| (i as u8).wrapping_mul(37).wrapping_add(salt))
        .collect()
}

fn assert_same(
    cache: &CoordinatePrefixCache,
    domain: &[u8],
    head: &[u8],
    shared: &Arc<[u8]>,
    tail: &[u8],
) {
    assert_eq!(
        cache.fingerprint(domain, head, shared, tail),
        stable_fingerprint_parts(domain, &[head, shared, tail]),
        "domain={domain:?}, head_len={}, binding_len={}, tail_len={}",
        head.len(),
        shared.len(),
        tail.len()
    );
}

#[test]
fn prefix_cache_boundary_lengths_and_tails_agree() {
    for &binding_len in LENGTHS {
        let shared: Arc<[u8]> = bytes(binding_len, 19).into();
        let cache = CoordinatePrefixCache::new(Arc::clone(&shared));
        for &head_len in LENGTHS {
            let head = bytes(head_len, 41);
            for &tail_len in LENGTHS {
                let tail = bytes(tail_len, 67);
                assert_same(&cache, b"domain-A", &head, &shared, &tail);
                assert_same(&cache, b"domain-A", &head, &shared, &tail);
                assert_same(&cache, b"domain-A", &head, &shared, &bytes(tail_len, 68));
            }
        }
        let eligible_heads = LENGTHS
            .iter()
            .filter(|&&length| length <= COORDINATE_PREFIX_HEAD_LIMIT)
            .count();
        assert_eq!(cache.entries.lock().unwrap().len(), eligible_heads);
    }
}

#[test]
fn prefix_cache_domain_head_and_allocation_are_not_confused() {
    let shared: Arc<[u8]> = bytes(257, 23).into();
    let equal: Arc<[u8]> = shared.to_vec().into();
    let different: Arc<[u8]> = bytes(257, 24).into();
    assert!(!Arc::ptr_eq(&shared, &equal));
    let cache = CoordinatePrefixCache::new(Arc::clone(&shared));
    assert_same(&cache, b"domain-A", b"head-A", &shared, b"tail-A");
    // Equal domain lengths and equal head lengths catch keys based only on size.
    assert_same(&cache, b"domain-B", b"head-A", &shared, b"tail-B");
    assert_same(&cache, b"domain-A", b"head-B", &shared, b"tail-C");
    assert_same(&cache, b"domain-A", b"head-A", &shared, b"tail-D");
    // Four calls, three distinct keys: the repeated key must hit.
    let count = cache.entries.lock().unwrap().len();
    assert_eq!(count, 3);
    assert_same(&cache, b"domain-A", b"head-A", &equal, b"tail-E");
    assert_same(&cache, b"domain-A", b"head-A", &different, b"tail-F");
    assert_eq!(cache.entries.lock().unwrap().len(), count);
}

#[test]
fn prefix_cache_storage_and_contention_fall_back_without_changing_bytes() {
    assert_eq!(
        (
            COORDINATE_PREFIX_LIMIT,
            COORDINATE_PREFIX_DOMAIN_LIMIT,
            COORDINATE_PREFIX_HEAD_LIMIT
        ),
        (2_048, 64, 256)
    );
    let shared: Arc<[u8]> = bytes(8, 3).into();
    let cache = CoordinatePrefixCache::new(Arc::clone(&shared));
    for n in 0..(COORDINATE_PREFIX_LIMIT + 3) {
        assert_same(&cache, b"D", &n.to_le_bytes(), &shared, b"tail");
    }
    assert_eq!(cache.entries.lock().unwrap().len(), COORDINATE_PREFIX_LIMIT);
    println!(
        "K92_LAYOUT entry={} state={} cache={} reserved_entries={} binding_field={}",
        std::mem::size_of::<CoordinatePrefix>(),
        std::mem::size_of::<CoordinateFingerprintState>(),
        std::mem::size_of::<CoordinatePrefixCache>(),
        cache.entries.lock().unwrap().capacity(),
        std::mem::size_of::<Arc<CoordinatePrefixCache>>()
    );
    let guard = cache.entries.lock().unwrap();
    assert_same(&cache, b"D", b"locked", &shared, b"tail");
    drop(guard);
    assert_same(
        &cache,
        &bytes(COORDINATE_PREFIX_DOMAIN_LIMIT + 1, 4),
        b"head",
        &shared,
        b"tail",
    );
    assert_same(
        &cache,
        b"D",
        &bytes(COORDINATE_PREFIX_HEAD_LIMIT + 1, 4),
        &shared,
        b"tail",
    );
    assert_eq!(cache.entries.lock().unwrap().len(), COORDINATE_PREFIX_LIMIT);
}

#[test]
fn prefix_cache_oversize_keys_store_nothing() {
    let shared: Arc<[u8]> = bytes(8, 3).into();
    let cache = CoordinatePrefixCache::new(Arc::clone(&shared));
    assert_same(
        &cache,
        &bytes(COORDINATE_PREFIX_DOMAIN_LIMIT + 1, 4),
        b"head",
        &shared,
        b"tail",
    );
    assert_same(
        &cache,
        b"D",
        &bytes(COORDINATE_PREFIX_HEAD_LIMIT + 1, 4),
        &shared,
        b"tail",
    );
    assert_eq!(cache.entries.lock().unwrap().len(), 0);
    // A key exactly at both caps is still eligible.
    assert_same(
        &cache,
        &bytes(COORDINATE_PREFIX_DOMAIN_LIMIT, 4),
        &bytes(COORDINATE_PREFIX_HEAD_LIMIT, 4),
        &shared,
        b"tail",
    );
    assert_eq!(cache.entries.lock().unwrap().len(), 1);
}

#[test]
fn prefix_cache_debug_text_does_not_depend_on_history() {
    let shared: Arc<[u8]> = bytes(8, 3).into();
    let cache = CoordinatePrefixCache::new(Arc::clone(&shared));
    assert_eq!(format!("{cache:?}"), "CoordinatePrefixCache");
    assert_same(&cache, b"D", b"head", &shared, b"tail");
    assert_eq!(format!("{cache:?}"), "CoordinatePrefixCache");
    let guard = cache.entries.lock().unwrap();
    assert_eq!(format!("{cache:?}"), "CoordinatePrefixCache");
    drop(guard);
}
