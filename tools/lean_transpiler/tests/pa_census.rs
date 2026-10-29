//! PROPOSED: PA-2 owning author controls through the actual public library route.
use lean_transpiler::{
    g3::{
        self,
        census::{ArtifactField as AF, Category, DeclarationField as DF, RowKey},
    },
    normalized::ExportGap as E,
    pa::{
        CensusProvenance as Origin, FieldObservation as Seen, GapReason as Gap, PaCensus, PaError,
        PaLimits, PresentValue as Value, RetainedDeclarationKind as Kind, RetainedPaCorpus,
        SidecarObservation,
        census::*,
        retention::{release_retained, retain_pa},
    },
};
use master_graph_types::composition::meter::{
    Account, CounterId, Debit, Event, ExternalBound, Limits, REFUSAL_BYTES,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

const RAW: &[u8] = include_bytes!("fixtures/monoid_a.ndjson");
thread_local! {static FAIL:Cell<i64>=const{Cell::new(-1)};static COUNT:Cell<Option<usize>>=const{Cell::new(None)};}
struct Alloc;
fn allocation() -> bool {
    COUNT.with(|v| {
        if let Some(n) = v.get() {
            v.set(Some(n + 1));
        }
    });
    FAIL.with(|v| match v.get() {
        n if n < 0 => false,
        0 => {
            v.set(-1);
            true
        }
        n => {
            v.set(n - 1);
            false
        }
    })
}
unsafe impl GlobalAlloc for Alloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if allocation() {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc(l) }
        }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if allocation() {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc_zeroed(l) }
        }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if allocation() {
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
static ALLOC: Alloc = Alloc;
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
    PaLimits {
        manifest_bytes: 4096,
        package_bytes: 1_000_000,
        members: 6,
        raw_bytes: 658_119,
        records: 11_756,
        index_entries: 12_200,
        census_rows: 6_810,
        name_bytes: 256,
        name_segments: 32,
        query_nodes: 1024,
        dependency_edges: 1024,
        query_output_bytes: 1_000_000,
        cache_bytes: 1_000_000,
    }
}
fn g3_profile() -> g3::G3Limits {
    let n = u64::MAX / 4;
    g3::G3Limits {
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
fn retained(a: &mut Account, p: &PaLimits) -> RetainedPaCorpus {
    retain_pa(RAW, p, &g3_profile(), a).unwrap()
}
fn encode(c: &PaCensus, a: &mut Account) -> Vec<u8> {
    let mut b = vec![0; c.encoded_len().unwrap()];
    let n = encode_census_rows(c, &mut b, a).unwrap();
    assert_eq!(n, b.len());
    b
}

#[test]
fn pa_census_covers_all_scopes_and_eleven_reasons() {
    let mut a = Account::open(budget()).unwrap();
    let r = retained(&mut a, &profile());
    assert_eq!(
        a.live(),
        r.footprint() + REFUSAL_BYTES as u64,
        "retention live differs from its granted footprint before PA-2"
    );
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let s = summarize_dispositions(&c, &mut a).unwrap();
    assert_eq!(s.profile_rows, 6801);
    assert_eq!(s.sidecar_rows, 0);
    assert_eq!(s.declarations, 444);
    assert_eq!(s.dependencies, 379);
    assert_eq!(s.surplus, 28);
    assert_eq!(s.artifact_fields, 5);
    assert_eq!(s.declaration_fields, 6 * 444);
    assert_eq!(s.headers, 1);
    assert_eq!(
        s.fields,
        g3::profile::CLASSES
            .iter()
            .map(|x| x.fields.len() as u64)
            .sum::<u64>()
    );
    assert_eq!(
        s.declarations
            + s.fields
            + s.artifact_fields
            + s.declaration_fields
            + s.headers
            + s.lambda_pi_roles,
        6801
    );
    assert!(s.lambda_pi_roles > 0);
    assert!(s.gaps.iter().all(|x| *x > 0));
    assert_eq!(s.dispositions.iter().sum::<u64>(), 6801);
    let source = g3::source::admit(r.raw_bytes(), r.g3_limits(), &mut a).unwrap();
    assert_eq!(
        s.lambda_pi_roles,
        source
            .exprs()
            .iter()
            .filter(|e| matches!(
                e,
                g3::source::ExprRec::Lam { .. } | g3::source::ExprRec::Pi { .. }
            ))
            .count() as u64
    );
    source.release(&mut a);
    s.release(&mut a);
    let bytes = encode(&c, &mut a);
    let other = collect_census(&r, &[], None, &mut a).unwrap();
    compare_census_rows(&other, &bytes, &mut a).unwrap();
    other.release(&mut a);
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_absent_is_not_empty_false_or_unsupported() {
    let states = [
        Seen::Absent(Gap::ModuleNotExported),
        Seen::Present(Value::Empty),
        Seen::Present(Value::Bool(false)),
        Seen::NotApplicable,
        Seen::PresentUnadmitted,
    ];
    for (i, x) in states.iter().enumerate() {
        for y in &states[i + 1..] {
            assert_ne!(x, y);
        }
    }
    assert_eq!(body_observation(Kind::Theorem), Seen::PresentUnadmitted);
    for k in [
        Kind::Axiom,
        Kind::Quotient,
        Kind::Inductive,
        Kind::Constructor,
        Kind::Recursor,
    ] {
        assert_eq!(body_observation(k), Seen::NotApplicable);
    }
    let mut a = Account::open(budget()).unwrap();
    let r = retained(&mut a, &profile());
    let original = collect_census(&r, &[], None, &mut a).unwrap();
    let s = g3::source::admit(RAW, &g3_profile(), &mut a).unwrap();
    let npow = s.find_str(&mut a, 0, b"NPow").unwrap().unwrap();
    assert!(original.rows().iter().any(
        |x| matches!(x.key,RowKey::Declaration{category:Category::Class,name} if name==npow)
            && x.observation == Seen::PresentUnadmitted
    ));
    assert!(
        original
            .rows()
            .iter()
            .any(|x| matches!(x.key,RowKey::Field{owner,..} if owner==npow)
                && x.disposition == g3::census::Disposition::RetainedUnsupported
                && x.observation == Seen::PresentUnadmitted)
    );
    let safe_name = s
        .decls()
        .iter()
        .find_map(|d| match d {
            g3::source::DeclRec::Def {
                name,
                safety: g3::source::Safety::Safe,
                ..
            } => Some(*name),
            _ => None,
        })
        .unwrap();
    assert!(original.rows().iter().any(|x| x.key
        == RowKey::DeclarationMetadata {
            name: safe_name,
            field: DF::ExecutionStatus
        }
        && x.observation == Seen::Absent(Gap::ExecutionQualifiersNotExported)));
    s.release(&mut a);
    let mut frames = Vec::new();
    for observation in states {
        let side = [SidecarObservation {
            key: RowKey::Artifact(AF::ModuleName),
            observation,
        }];
        let c = collect_census(&r, &side, Some([7; 32]), &mut a).unwrap();
        assert!(c.rows().iter().any(|x| x.provenance == Origin::Capture
            && x.key == side[0].key
            && x.observation == states[0]));
        assert!(
            c.rows()
                .iter()
                .any(|x| x.provenance == Origin::Sidecar && x.observation == observation)
        );
        frames.push(encode(&c, &mut a));
        c.release(&mut a);
    }
    for (i, x) in frames.iter().enumerate() {
        for y in &frames[i + 1..] {
            assert_ne!(x, y);
        }
    }
    original.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

#[test]
fn pa_gap_enum_order_cannot_change_meaning() {
    use g3::census::Gap as G;
    let pairs = [
        (E::PackageNotExported, G::PackageNotExported, 1),
        (E::ModuleNotExported, G::ModuleNotExported, 2),
        (E::SourceContentNotExported, G::SourceContentNotExported, 3),
        (
            E::EnvironmentFingerprintUndecided,
            G::EnvironmentFingerprintUndecided,
            4,
        ),
        (E::AttributesNotExported, G::AttributesNotExported, 5),
        (
            E::InstanceMetadataNotExported,
            G::InstanceMetadataNotExported,
            6,
        ),
        (
            E::ReducibilityStatusNotExported,
            G::ReducibilityStatusNotExported,
            7,
        ),
        (
            E::ExecutionQualifiersNotExported,
            G::ExecutionQualifiersNotExported,
            8,
        ),
        (
            E::StructureAndClassInfoNotExported,
            G::StructureAndClassInfoNotExported,
            9,
        ),
        (
            E::FingerprintContractUndecided,
            G::FingerprintContractUndecided,
            10,
        ),
        (E::TelescopePolicyUndecided, G::TelescopePolicyUndecided, 11),
    ];
    for (e, g, code) in pairs {
        assert_eq!(Gap::from_export(e), Gap::from_profile(g));
        assert_eq!(Gap::from_export(e).code(), code);
    }
    let mut a = Account::open(budget()).unwrap();
    let r = retained(&mut a, &profile());
    let c = collect_census(&r, &[], None, &mut a).unwrap();
    let bytes = encode(&c, &mut a);
    for code in 1..=11 {
        let index = c
            .rows()
            .iter()
            .position(|r| matches!(r.observation,Seen::Absent(g) if g.code()==code))
            .unwrap();
        assert!(gap_name(&c.rows()[index]).is_some());
        let mut changed = bytes.clone();
        changed[416 + index * 80 + 64..416 + index * 80 + 72]
            .copy_from_slice(&(if code == 11 { 1_u64 } else { code + 1 }).to_le_bytes());
        assert!(compare_census_rows(&c, &changed, &mut a).is_err());
    }
    c.release(&mut a);
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}

fn run(l: Limits, p: PaLimits) -> (Result<(), PaError>, Account) {
    let mut a = Account::open(l).unwrap();
    let result = (|| {
        let r = retain_pa(RAW, &p, &g3_profile(), &mut a)?;
        let got = collect_census(&r, &[], None, &mut a);
        match got {
            Ok(c) => {
                c.release(&mut a);
                release_retained(r, &mut a);
                Ok(())
            }
            Err(e) => {
                release_retained(r, &mut a);
                Err(e)
            }
        }
    })();
    (result, a)
}

fn full_run(l: Limits) -> (Result<(), PaError>, Account) {
    let mut a = Account::open(l).unwrap();
    let result = (|| {
        let r = retain_pa(RAW, &profile(), &g3_profile(), &mut a)?;
        let c = match collect_census(&r, &[], None, &mut a) {
            Ok(c) => c,
            Err(e) => {
                release_retained(r, &mut a);
                return Err(e);
            }
        };
        let done = (|| {
            let summary = summarize_dispositions(&c, &mut a)?;
            summary.release(&mut a);
            let n = c.encoded_len()?;
            // The harness owns this output buffer across both codec operations.
            a.reserve(Event::PaSessionBorrow, n as u64)?;
            let codec = (|| {
                a.charge(
                    Event::PaCensusWrite,
                    Debit {
                        work: 1,
                        output: n as u64 + std::mem::size_of::<Vec<u8>>() as u64,
                        ..Debit::NONE
                    },
                )?;
                let mut bytes = vec![0; n];
                let result = encode_census_rows(&c, &mut bytes, &mut a)
                    .and_then(|_| compare_census_rows(&c, &bytes, &mut a));
                drop(bytes);
                result
            })();
            a.release(n as u64);
            codec
        })();
        c.release(&mut a);
        release_retained(r, &mut a);
        done
    })();
    (result, a)
}
#[test]
fn pa_census_rows_sort_output_and_failure_are_priced() {
    let (ok, measured) = run(budget(), profile());
    ok.unwrap();
    assert_eq!(measured.live(), REFUSAL_BYTES as u64);
    for counter in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Allowance,
        CounterId::Live,
    ] {
        let wanted = if counter == CounterId::Live {
            measured.live_peak()
        } else {
            measured.spent(counter)
        };
        assert!(wanted > 0);
        for short in [false, true] {
            let mut l = budget();
            let n = wanted - u64::from(short);
            match counter {
                CounterId::Work => l.work = n,
                CounterId::Read => l.read = n,
                CounterId::Compare => l.compare = n,
                CounterId::Output => l.output = n,
                CounterId::Allowance => l.allowance = n,
                CounterId::Live => l.live = n,
                _ => unreachable!(),
            }
            let (result, mut a) = run(l, profile());
            assert_eq!(result.is_err(), short);
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(first.counter(), counter.code());
                assert_eq!(a.charge(Event::PaCensusWrite, Debit::work(1)), Err(first));
            }
        }
    }
    let (result, full) = full_run(budget());
    result.unwrap();
    assert_eq!(full.live(), REFUSAL_BYTES as u64);
    for counter in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Allowance,
        CounterId::Live,
    ] {
        let exact = if counter == CounterId::Live {
            full.live_peak()
        } else {
            full.spent(counter)
        };
        for short in [false, true] {
            let mut l = budget();
            let n = exact - u64::from(short);
            match counter {
                CounterId::Work => l.work = n,
                CounterId::Read => l.read = n,
                CounterId::Compare => l.compare = n,
                CounterId::Output => l.output = n,
                CounterId::Allowance => l.allowance = n,
                CounterId::Live => l.live = n,
                _ => unreachable!(),
            }
            let (result, mut a) = full_run(l);
            assert_eq!(result.is_err(), short);
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
            if short {
                let first = a.refusal().unwrap();
                assert_eq!(first.counter(), counter.code());
                assert_eq!(a.charge(Event::PaCensusWrite, Debit::work(1)), Err(first));
            }
        }
    }
    let mut p = profile();
    p.census_rows = 6801;
    let (ok, exact) = run(budget(), p);
    ok.unwrap();
    assert_eq!(exact.live(), REFUSAL_BYTES as u64);
    p.census_rows = 6800;
    let (err, a) = run(budget(), p);
    assert!(
        matches!(err,Err(PaError::Refused(r))if r.counter()==ExternalBound::PaCensusRows.code())
    );
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
    let mut a = Account::open(budget()).unwrap();
    let r = retained(&mut a, &profile());
    let baseline = a.live();
    let side = [
        SidecarObservation {
            key: RowKey::Artifact(AF::ModuleName),
            observation: Seen::Present(Value::Empty),
        },
        SidecarObservation {
            key: RowKey::Artifact(AF::PackageName),
            observation: Seen::PresentUnadmitted,
        },
    ];
    assert!(collect_census(&r, &side, None, &mut a).is_err());
    assert_eq!(a.live(), baseline);
    let c = collect_census(&r, &side, Some([9; 32]), &mut a).unwrap();
    let bytes = encode(&c, &mut a);
    let reverse = [side[1], side[0]];
    let other = collect_census(&r, &reverse, Some([9; 32]), &mut a).unwrap();
    compare_census_rows(&other, &bytes, &mut a).unwrap();
    other.release(&mut a);
    for offset in [0, 8, 40, 88, 192, 352, 360, 392, 400, 408] {
        let mut changed = bytes.clone();
        changed[offset] ^= 1;
        assert!(compare_census_rows(&c, &changed, &mut a).is_err());
    }
    let live = a.live();
    let mut short = vec![0x5a; bytes.len() - 1];
    assert!(encode_census_rows(&c, &mut short, &mut a).is_err());
    assert!(short.iter().all(|x| *x == 0x5a));
    assert_eq!(a.live(), live);
    assert!(compare_census_rows(&c, &bytes[..bytes.len() - 1], &mut a).is_err());
    assert_eq!(a.live(), live);
    c.release(&mut a);
    assert_eq!(a.live(), baseline);
    // The member byte ceiling is separate from caller-buffer length.
    for short in [false, true] {
        let mut p = profile();
        p.package_bytes = bytes.len() as u64 - u64::from(short);
        let mut quota = Account::open(budget()).unwrap();
        let raw = retained(&mut quota, &p);
        let census = collect_census(&raw, &side, Some([9; 32]), &mut quota).unwrap();
        let mut output = vec![0x5a; bytes.len()];
        let result = encode_census_rows(&census, &mut output, &mut quota);
        assert_eq!(result.is_err(), short);
        if short {
            assert!(matches!(result, Err(PaError::Refused(r))
                if r.counter() == ExternalBound::PaPackageBytes.code()));
            assert!(output.iter().all(|b| *b == 0x5a));
        }
        census.release(&mut quota);
        release_retained(raw, &mut quota);
        assert_eq!(quota.live(), REFUSAL_BYTES as u64);
    }
    COUNT.with(|v| v.set(Some(0)));
    let good = collect_census(&r, &[], None, &mut a).unwrap();
    let allocations = COUNT.with(|v| v.replace(None).unwrap());
    good.release(&mut a);
    assert!(allocations > 0);
    for n in 0..allocations {
        FAIL.with(|v| v.set(n as i64));
        let result = collect_census(&r, &[], None, &mut a);
        FAIL.with(|v| v.set(-1));
        if let Ok(c) = result {
            c.release(&mut a);
            panic!("allocation {n} not reached");
        }
        assert_eq!(a.live(), baseline);
    }
    release_retained(r, &mut a);
    assert_eq!(a.live(), REFUSAL_BYTES as u64);
}
