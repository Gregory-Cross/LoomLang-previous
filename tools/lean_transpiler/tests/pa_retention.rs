//! PROPOSED: PA-1b author controls through production library APIs. These are not qualification.
use lean_transpiler::pa::retention::{release_retained, retain_pa};
use lean_transpiler::pa::{
    CorpusLocator, PaError, PaLimits, RetainedDeclarationKind as Kind, RetainedPaCorpus,
};
use lean_transpiler::{
    g3::{
        G3Limits,
        census::{self, Category, RowKey},
        source,
    },
    json::{self, Json},
    ndjson,
};
use master_graph_types::composition::meter::{
    Account, CounterId, Debit, Event, ExternalBound, Limits, REFUSAL_BYTES,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
};

const RAW: &[u8] = include_bytes!("fixtures/monoid_a.ndjson");
const PREFIX: &[u8] = include_bytes!("fixtures/monoid_a_prefix679.ndjson");

// SOURCE: Test-only, thread-local single allocation failure, with no production API/seam.
thread_local! {static FAIL:Cell<i64>=const {Cell::new(-1)};}
struct AllocationControl;
fn fail() -> bool {
    FAIL.try_with(|cell| match cell.get() {
        n if n < 0 => false,
        0 => {
            cell.set(-1);
            true
        }
        n => {
            cell.set(n - 1);
            false
        }
    })
    .unwrap_or(false)
}
unsafe impl GlobalAlloc for AllocationControl {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if fail() {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc(l) }
        }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if fail() {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc_zeroed(l) }
        }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if fail() {
            std::ptr::null_mut()
        } else {
            unsafe { System.realloc(p, l, n) }
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOCATOR: AllocationControl = AllocationControl;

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
fn profile() -> PaLimits {
    // PROPOSED: Synthetic test grants, not a production capacity default.
    PaLimits {
        manifest_bytes: 4096,
        package_bytes: 1_000_000,
        members: 6,
        raw_bytes: 658_119,
        records: 11_756,
        index_entries: 12_200,
        census_rows: 6_801,
        name_bytes: 256,
        name_segments: 32,
        query_nodes: 1024,
        dependency_edges: 1024,
        query_output_bytes: 1_000_000,
        cache_bytes: 1_000_000,
    }
}
fn g3_profile() -> G3Limits {
    let n = u64::MAX / 4;
    G3Limits {
        input_bytes: 658_119,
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
fn account() -> Account {
    Account::open(budget()).unwrap()
}
fn retained(a: &mut Account) -> RetainedPaCorpus {
    retain_pa(RAW, &profile(), &g3_profile(), a).unwrap()
}
fn surplus(a: &mut Account) -> Vec<u32> {
    let s = source::admit(RAW, &g3_profile(), a).unwrap();
    let c = census::derive(&s, &g3_profile(), a).unwrap();
    let names = c
        .rows()
        .iter()
        .filter_map(|r| match r.key {
            RowKey::Declaration {
                category: Category::ArchiveSurplus,
                name,
            } => Some(name),
            _ => None,
        })
        .collect();
    c.release(a);
    s.release(a);
    names
}

#[test]
fn pa_retains_all_444_constants_and_11756_lines() {
    let mut a = account();
    let before = a.live();
    let owned = {
        let input = RAW.to_vec();
        retain_pa(&input, &profile(), &g3_profile(), &mut a).unwrap()
    };
    // SOURCE: The caller's temporary input has been dropped; the returned owner is independent.
    assert_eq!(owned.raw_bytes(), RAW);
    assert_eq!(owned.locator(), CorpusLocator::PA);
    assert_eq!(*owned.limits(), profile());
    assert_eq!(*owned.g3_limits(), g3_profile());
    assert_eq!(owned.wire_lines().len(), 11_756);
    assert_eq!(owned.declarations().len(), 444);
    assert_eq!(a.live(), before + owned.footprint());
    let mut at = 0;
    for line in owned.wire_lines() {
        assert_eq!(line.start as usize, at);
        assert!(line.len > 0);
        at += line.len as usize;
        assert_eq!(owned.raw_bytes()[at - 1], b'\n');
    }
    assert_eq!(at, RAW.len());
    let mut kinds = BTreeMap::new();
    for item in owned.declarations() {
        *kinds.entry(item.kind).or_insert(0) += 1;
        assert!((1..=11_756).contains(&item.wire_line));
        assert!(item.block < 328);
        let line = owned.wire_lines()[item.wire_line as usize - 1];
        let framed = &RAW[line.start as usize..(line.start + line.len) as usize];
        // SOURCE: WireLine retains its LF for exact raw ownership/offsets.
        // The strict JSON parser receives only the record body, not framing.
        assert_eq!(framed.last(), Some(&b'\n'));
        let body = framed.strip_suffix(b"\n").unwrap();
        assert!(!body.ends_with(b"\n"));
        let value = json::parse(std::str::from_utf8(body).unwrap()).unwrap();
        assert!(matches!(value, Json::Obj(_)));
    }
    assert_eq!(
        kinds,
        BTreeMap::from([
            (Kind::Definition, 210),
            (Kind::Theorem, 68),
            (Kind::Inductive, 50),
            (Kind::Constructor, 64),
            (Kind::Recursor, 52)
        ])
    );
    assert!(
        owned
            .declarations()
            .windows(2)
            .all(|w| w[0].name < w[1].name)
    );
    let archived = surplus(&mut a);
    assert_eq!(archived.len(), 28);
    for name in archived {
        assert!(owned.declarations().iter().any(|d| d.name == name));
    }
    release_retained(owned, &mut a);
    assert_eq!(a.live(), before);
}

fn fields(value: &Json, path: &str, out: &mut BTreeSet<String>) {
    match value {
        Json::Obj(members) => {
            for (key, value) in members {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                out.insert(next.clone());
                fields(value, &next, out);
            }
        }
        Json::Arr(values) => {
            for value in values {
                fields(value, &format!("{path}[]"), out)
            }
        }
        _ => {}
    }
}
#[test]
fn pa_wire_fields_roundtrip_and_numeric_names() {
    let mut a = account();
    let owned = retained(&mut a);
    let original = owned.raw_bytes();
    let decoded = ndjson::decode(original).unwrap();
    let canonical = decoded.encode();
    assert_eq!(ndjson::decode(&canonical).unwrap(), decoded);
    assert_eq!(owned.raw_bytes(), RAW);
    let mut paths = BTreeSet::new();
    for line in std::str::from_utf8(original)
        .unwrap()
        .split_terminator('\n')
    {
        fields(&json::parse(line).unwrap(), "", &mut paths);
    }
    assert_eq!(paths.len(), 103);
    assert_eq!(decoded.names.len(), 1920);
    assert_eq!(decoded.levels.len(), 25);
    assert_eq!(decoded.exprs.len(), 9484);
    assert!(
        decoded
            .names
            .iter()
            .any(|n| matches!(n, ndjson::NameNode::Num { .. }))
    );
    // SOURCE: The full typed equality includes numeric/string tags, metadata, all group arrays and fields.
    release_retained(owned, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

fn reject(bytes: &[u8]) {
    let original = bytes.to_vec();
    let mut a = account();
    assert!(retain_pa(bytes, &profile(), &g3_profile(), &mut a).is_err());
    assert_eq!(bytes, original);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}
fn remove_member(value: &mut Json, wanted: &str) -> bool {
    match value {
        Json::Obj(items) => {
            for (key, value) in items {
                if key == wanted {
                    if let Json::Arr(items) = value {
                        if matches!(items.first(), Some(Json::Obj(_))) {
                            items.remove(0);
                            return true;
                        }
                    }
                }
                if remove_member(value, wanted) {
                    return true;
                }
            }
        }
        Json::Arr(items) => {
            for value in items {
                if remove_member(value, wanted) {
                    return true;
                }
            }
        }
        _ => {}
    }
    false
}
#[test]
fn pa_prefix_or_deleted_surplus_cannot_complete_population() {
    reject(PREFIX);
    let mut a = account();
    let owned = retained(&mut a);
    let archived = surplus(&mut a);
    let name = archived[0];
    let line_number = owned
        .declarations()
        .iter()
        .find(|d| d.name == name)
        .unwrap()
        .wire_line;
    let span = owned.wire_lines()[line_number as usize - 1];
    let mut deleted = RAW.to_vec();
    deleted.drain(span.start as usize..(span.start + span.len) as usize);
    reject(&deleted);
    for wanted in ["ctors", "recs"] {
        let mut out = Vec::new();
        let mut removed = false;
        for line in std::str::from_utf8(RAW).unwrap().split_terminator('\n') {
            let mut value = json::parse(line).unwrap();
            if !removed {
                removed = remove_member(&mut value, wanted);
            }
            json::write_canonical(&value, &mut out);
            out.push(b'\n');
        }
        assert!(removed);
        assert_ne!(out, RAW);
        reject(&out);
    }
    let mut changed = RAW.to_vec();
    let needle = b"\"ie\":0";
    let at = changed
        .windows(needle.len())
        .position(|x| x == needle)
        .unwrap();
    changed[at + needle.len() - 1] = b'9';
    reject(&changed);
    release_retained(owned, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

fn cap(l: &mut Limits, c: CounterId, n: u64) {
    match c {
        CounterId::Work => l.work = n,
        CounterId::Read => l.read = n,
        CounterId::Compare => l.compare = n,
        CounterId::Output => l.output = n,
        CounterId::Hashed => l.hashed = n,
        CounterId::Allowance => l.allowance = n,
        CounterId::Live => l.live = n,
        _ => panic!("counter"),
    }
}
#[test]
fn pa_retention_failure_releases_owned_and_borrowed_regions() {
    let mut observed = account();
    let owner = retained(&mut observed);
    release_retained(owner, &mut observed);
    // PROPOSED: Actual entry-point replay cuts are regression controls, not independent price proofs.
    for c in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
    ] {
        let needed = if c == CounterId::Live {
            observed.live_peak()
        } else {
            observed.spent(c)
        };
        let mut exact = budget();
        cap(&mut exact, c, needed);
        let mut a = Account::open(exact).unwrap();
        let owner = retained(&mut a);
        release_retained(owner, &mut a);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        let mut short = budget();
        cap(&mut short, c, needed - 1);
        let mut a = Account::open(short).unwrap();
        let PaError::Refused(r) = retain_pa(RAW, &profile(), &g3_profile(), &mut a).unwrap_err()
        else {
            panic!("first refusal")
        };
        assert_eq!(a.refusal(), Some(r));
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        assert_eq!(a.charge(Event::PaRawRetain, Debit::work(1)), Err(r));
    }
    for expected in [
        ExternalBound::PaRawBytes,
        ExternalBound::PaRecords,
        ExternalBound::PaIndexEntries,
        ExternalBound::InputBytes,
        ExternalBound::LineBytes,
    ] {
        let mut p = profile();
        let mut g = g3_profile();
        match expected {
            ExternalBound::PaRawBytes => p.raw_bytes -= 1,
            ExternalBound::PaRecords => p.records -= 1,
            ExternalBound::PaIndexEntries => p.index_entries -= 1,
            ExternalBound::InputBytes => g.input_bytes -= 1,
            ExternalBound::LineBytes => g.line_bytes -= 1,
            _ => unreachable!(),
        }
        let mut a = account();
        let PaError::Refused(r) = retain_pa(RAW, &p, &g, &mut a).unwrap_err() else {
            panic!("shape")
        };
        assert_eq!(r.counter(), expected.code());
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        assert_eq!(a.refusal(), Some(r));
    }
    let mut failed = 0;
    let mut first_success = None;
    for at in 0..64 {
        let mut a = account();
        FAIL.with(|cell| cell.set(at));
        let result = retain_pa(RAW, &profile(), &g3_profile(), &mut a);
        FAIL.with(|cell| cell.set(-1));
        match result {
            Ok(owner) => {
                release_retained(owner, &mut a);
                first_success = Some(at);
            }
            Err(PaError::AllocationFailed { bytes }) => {
                assert!(bytes > 0);
                failed += 1;
            }
            Err(e) => panic!("unexpected allocation outcome: {e:?}"),
        }
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        assert!(a.refusal().is_none());
        if first_success.is_some() {
            break;
        }
    }
    assert!(failed >= 5);
    assert!(first_success.is_some());
}

// PROPOSED: G3 is measured separately as an unchanged prefix, not used to infer the new prices.
// New retention writes are independently enumerated from layouts and fixture operations below.
fn write_model() -> (u64, u64, u64) {
    use lean_transpiler::pa::{RetainedDeclaration, WireLine};
    use master_graph_types::composition::SourceAnchor;
    use source::DeclRec;
    use std::mem::size_of;
    let mut a = account();
    let s = source::admit(RAW, &g3_profile(), &mut a).unwrap();
    let g3_output = a.spent(CounterId::Output);
    let mut names = Vec::new();
    for decl in s.decls() {
        match decl {
            DeclRec::Axiom { name, .. }
            | DeclRec::Def { name, .. }
            | DeclRec::Thm { name, .. }
            | DeclRec::Opaque { name, .. }
            | DeclRec::Quot { name, .. } => names.push(*name),
            DeclRec::Inductive { types, ctors, recs } => {
                for i in types.start..types.start + types.len {
                    names.push(s.types()[i as usize].name);
                }
                for i in ctors.start..ctors.start + ctors.len {
                    names.push(s.ctors()[i as usize].name);
                }
                for i in recs.start..recs.start + recs.len {
                    names.push(s.recs()[i as usize].name);
                }
            }
        }
    }
    s.release(&mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    let mut comparisons = 0;
    let mut swaps = 0;
    let mut first = None;
    for at in 1..names.len() {
        let mut j = at;
        while j > 0 {
            comparisons += 1;
            if names[j - 1] < names[j] {
                break;
            }
            assert_ne!(names[j - 1], names[j]);
            if first.is_none() {
                first = Some((at, j, names[j - 1], names[j], comparisons));
            }
            names.swap(j - 1, j);
            swaps += 1;
            j -= 1;
        }
    }
    assert_eq!(first, Some((83, 83, 171, 170, 83)));
    assert_eq!((names.len(), comparisons, swaps), (444, 889, 446));
    let raw_vec = size_of::<Vec<u8>>() as u64;
    let line_vec = size_of::<Vec<WireLine>>() as u64;
    let declaration_vec = size_of::<Vec<RetainedDeclaration>>() as u64;
    let index_descriptor = line_vec + declaration_vec + 2 * size_of::<u64>() as u64;
    let constructors = raw_vec + line_vec + declaration_vec;
    let installations =
        raw_vec + line_vec + declaration_vec + 3 * 8 + line_vec + declaration_vec + 2 * 8;
    let row = size_of::<RetainedDeclaration>() as u64;
    let before_sort = g3_output
        + size_of::<RetainedPaCorpus>() as u64
        + RAW.len() as u64
        + size_of::<SourceAnchor>() as u64
        + index_descriptor
        + constructors
        + installations
        + 11_756 * size_of::<WireLine>() as u64
        + 444 * row;
    (before_sort + 446 * 3 * row, before_sort, row)
}

#[test]
fn pa_retention_complete_write_price_includes_descriptors_and_three_swap_copies() {
    let (expected, _, _) = write_model();
    let mut a = account();
    let value = retained(&mut a);
    let actual = a.spent(CounterId::Output);
    release_retained(value, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    assert_eq!(
        actual, expected,
        "retention output includes descriptors and three-copy swap writes"
    );
    let mut limits = budget();
    limits.output = expected - 1;
    let mut a = Account::open(limits).unwrap();
    let PaError::Refused(r) = retain_pa(RAW, &profile(), &g3_profile(), &mut a).unwrap_err() else {
        panic!("complete one-short output")
    };
    assert_eq!(r.counter(), CounterId::Output.code());
    assert_eq!(a.refusal(), Some(r));
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    assert_eq!(a.charge(Event::PaRecordIndexWrite, Debit::work(1)), Err(r));
    limits.output = expected;
    let mut a = Account::open(limits).unwrap();
    let value = retained(&mut a);
    release_retained(value, &mut a);
    assert_eq!(a.spent(CounterId::Output), expected);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_first_reversed_pair_refuses_before_three_copy_swap() {
    let (_, before_sort, width) = write_model();
    let original = RAW.to_vec();
    for short in [3 * width - 1, 2 * width] {
        let mut limits = budget();
        limits.output = before_sort + short;
        let mut a = Account::open(limits).unwrap();
        let PaError::Refused(r) = retain_pa(RAW, &profile(), &g3_profile(), &mut a).unwrap_err()
        else {
            panic!("first reversed pair complete copy grant")
        };
        assert_eq!(r.counter(), CounterId::Output.code());
        assert_eq!(r.event(a.event_registry()), Ok(Event::PaRecordIndexWrite));
        assert_eq!(
            r.accepted(),
            before_sort,
            "first reversed pair pre-effect accepted prefix"
        );
        assert_eq!(
            r.denied(),
            3 * width,
            "first reversed pair complete copy grant"
        );
        assert_eq!(a.spent(CounterId::Output), before_sort);
        assert_eq!(a.refusal(), Some(r));
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        assert_eq!(a.charge(Event::PaRecordIndexWrite, Debit::work(1)), Err(r));
        assert_eq!(RAW, original.as_slice());
    }
}

#[test]
fn pa_index_descriptor_refuses_before_initialization() {
    use lean_transpiler::pa::{RetainedDeclaration, WireLine};
    use std::mem::size_of;
    let (_, before_sort, width) = write_model();
    let line_vec = size_of::<Vec<WireLine>>() as u64;
    let declaration_vec = size_of::<Vec<RetainedDeclaration>>() as u64;
    let descriptor = line_vec + declaration_vec + 2 * size_of::<u64>() as u64;
    let later = descriptor
        + 2 * line_vec
        + 8
        + 11_756 * size_of::<WireLine>() as u64
        + 2 * declaration_vec
        + 8
        + 444 * width;
    let before_index = before_sort - later;
    for available in [0, descriptor - 1] {
        let mut limits = budget();
        limits.output = before_index + available;
        let mut a = Account::open(limits).unwrap();
        let PaError::Refused(r) = retain_pa(RAW, &profile(), &g3_profile(), &mut a).unwrap_err()
        else {
            panic!("index descriptor complete pre-effect grant")
        };
        assert_eq!(r.counter(), CounterId::Output.code());
        assert_eq!(r.event(a.event_registry()), Ok(Event::PaRecordIndexWrite));
        assert_eq!(
            r.accepted(),
            before_index,
            "index descriptor pre-effect accepted prefix"
        );
        assert_eq!(
            r.denied(),
            descriptor,
            "index descriptor complete pre-effect grant"
        );
        assert_eq!(a.spent(CounterId::Output), before_index);
        assert_eq!(a.refusal(), Some(r));
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
        assert_eq!(a.charge(Event::PaRecordIndexWrite, Debit::work(1)), Err(r));
    }
}
