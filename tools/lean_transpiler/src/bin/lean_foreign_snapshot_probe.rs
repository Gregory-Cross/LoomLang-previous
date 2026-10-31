//! SOURCE: Runtime-only cold typed loader. Inputs are named by an independently pinned request.
//! No fixture include, source fallback, cache, Lean invocation or network path. M3 confinement,
//! linked executable closure and actual cold-child comparisons remain separate NOT RUN gates.

use lean_transpiler::{
    g3::G3Limits,
    native_foreign::{ExpectedLeanSubject, ForeignError, SourceView, load_foreign},
};
use master_graph_types::composition::{Account, AnchorKind, Debit, Event, Limits, SourceAnchor};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    mem::size_of,
    path::Path,
};

#[path = "foreign_snapshot_account/mod.rs"]
mod account_channel;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn numbers<const N: usize>(text: &str) -> Result<[u64; N]> {
    let mut result = [0; N];
    let mut fields = text.split(',');
    for value in &mut result {
        let field = fields.next().ok_or("missing finite request field")?;
        if field.is_empty() || !field.bytes().all(|b| b.is_ascii_digit()) {
            return Err("nondecimal request field".into());
        }
        *value = field.parse()?;
    }
    if fields.next().is_some() {
        return Err("extra finite request field".into());
    }
    Ok(result)
}

fn digest(text: &str) -> Result<[u8; 32]> {
    if text.len() != 64 || !text.is_ascii() {
        return Err("expected digest needs64 hex digits".into());
    }
    let mut result = [0; 32];
    for (index, value) in result.iter_mut().enumerate() {
        *value = u8::from_str_radix(&text[2 * index..2 * index + 2], 16)?;
    }
    Ok(result)
}

struct InputBytes {
    bytes: Vec<u8>,
    held: u64,
}
impl InputBytes {
    fn read(path: &Path, maximum: u64, active: &mut Account) -> Result<Self> {
        let mut file = File::open(path)?;
        let length = file.metadata()?.len();
        if length > maximum {
            return Err("file exceeds pinned input bound".into());
        }
        let n = usize::try_from(length)?;
        let held = length
            .checked_add(size_of::<Self>() as u64)
            .ok_or("input bound overflow")?;
        active
            .reserve(Event::SnapshotInputRetain, held)
            .map_err(ForeignError::from)?;
        let mut bytes = Vec::new();
        let result = (|| {
            active
                .charge(
                    Event::SnapshotInventoryWrite,
                    Debit {
                        work: 1,
                        output: length + size_of::<Self>() as u64,
                        ..Debit::NONE
                    },
                )
                .map_err(ForeignError::from)?;
            bytes.try_reserve_exact(n)?;
            bytes.resize(n, 0);
            active
                .charge(
                    Event::SnapshotRead,
                    Debit {
                        work: 1,
                        read: length + 1,
                        ..Debit::NONE
                    },
                )
                .map_err(ForeignError::from)?;
            file.read_exact(&mut bytes)?;
            let mut extra = [0_u8; 1];
            if file.read(&mut extra)? != 0 {
                return Err("input changed while reading".into());
            }
            Ok::<(), Box<dyn Error>>(())
        })();
        match result {
            Ok(()) => Ok(Self { bytes, held }),
            Err(error) => {
                drop(bytes);
                active.release(held);
                Err(error)
            }
        }
    }
    fn release(self, active: &mut Account) {
        let held = self.held;
        drop(self);
        active.release(held);
    }
}

fn output(path: &Path, bytes: &[u8], active: &mut Account) -> Result<()> {
    active
        .charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 1,
                read: bytes.len() as u64,
                output: bytes.len() as u64,
                ..Debit::NONE
            },
        )
        .map_err(ForeignError::from)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn account_limits(text: &str) -> Result<Limits> {
    let [
        work,
        read,
        compare,
        output_limit,
        hashed,
        allowance,
        live,
        candidates,
        _,
        _,
        _,
        _,
        _,
        _,
    ] = numbers::<14>(text)?;
    let mut shapes = [0_u32; 6];
    for (value, field) in shapes.iter_mut().zip(text.split(',').skip(8)) {
        *value = field.parse()?;
    }
    let [
        max_depth,
        max_term_nodes,
        max_proof_nodes,
        max_search_states,
        max_counter_carrier,
        max_counter_candidates,
    ] = shapes;
    Ok(Limits {
        work,
        read,
        compare,
        output: output_limit,
        hashed,
        allowance,
        live,
        candidates,
        max_depth,
        max_term_nodes,
        max_proof_nodes,
        max_search_states,
        max_counter_carrier,
        max_counter_candidates,
    })
}

fn read_inputs(args: &[String], active: &mut Account) -> Result<(InputBytes, InputBytes)> {
    let artifact = InputBytes::read(Path::new(&args[0]), args[7].parse()?, active)?;
    let publication = match (|| InputBytes::read(Path::new(&args[1]), args[8].parse()?, active))() {
        Ok(value) => value,
        Err(error) => {
            artifact.release(active);
            return Err(error);
        }
    };
    Ok((artifact, publication))
}

fn load_and_export(
    artifact: &[u8],
    publication: &[u8],
    expected: &ExpectedLeanSubject<'_>,
    g3: &G3Limits,
    directory: &Path,
    active: &mut Account,
    out: &mut impl Write,
) -> Result<()> {
    account_channel::record(out, "load_foreign", "before", "pending", active, None)?;
    let loaded = load_foreign(artifact, publication, expected, g3, active);
    let report = account_channel::record(
        out,
        "load_foreign",
        "after_call",
        if loaded.is_ok() { "ok" } else { "error" },
        active,
        None,
    );
    match loaded {
        Err(first) => Err(first.into()),
        Ok(checked) => {
            let result = (|| {
                report?;
                account_channel::record(out, "loaded_export", "before", "pending", active, None)?;
                let exported = (|| {
                    fs::create_dir(directory)?;
                    output(
                        &directory.join("artifact.mg"),
                        checked.artifact(active)?,
                        active,
                    )?;
                    output(
                        &directory.join("publication.mg"),
                        checked.publication(active)?,
                        active,
                    )?;
                    output(
                        &directory.join("semigroup.mg"),
                        checked.structure(SourceView::Semigroup, active)?,
                        active,
                    )?;
                    output(
                        &directory.join("monoid-core.mg"),
                        checked.structure(SourceView::MonoidCore, active)?,
                        active,
                    )?;
                    output(
                        &directory.join("current-g3-receipt.bin"),
                        checked.receipt(active)?,
                        active,
                    )?;
                    let source = checked.source(active)?;
                    let roots = checked.roots(active)?;
                    let publication_key = checked.publication_key(active)?;
                    let profile = checked.profile(active)?;
                    writeln!(
                        out,
                        "SOURCE current load profile={profile} source={source:?} roots={roots:?} publication={publication_key:?}"
                    )?;
                    Ok(())
                })();
                let exported_report = account_channel::record(
                    out,
                    "loaded_export",
                    "after_call",
                    if exported.is_ok() { "ok" } else { "error" },
                    active,
                    None,
                );
                account_channel::finish(exported, exported_report)
            })();
            checked.release(active);
            let cleaned = account_channel::record(
                out,
                "load_foreign",
                "after_cleanup",
                if result.is_ok() { "ok" } else { "error" },
                active,
                None,
            );
            account_channel::finish(result, cleaned)
        }
    }
}

// SOURCE: parsed request prefix inserted here by author71.py, unchanged from the pinned child.
fn run_args(args: &[String], out: &mut impl Write) -> Result<()> {
    // Positional request, NO defaults: artifact, publication, expected source SHA, length, profile,
    // eight counters+six shapes, all20 G3 bounds, artifact max, publication max, NEW output directory.
    if args.len() != 10 {
        return Err("expected10 positional pinned request arguments; see source contract".into());
    }
    let limits = account_limits(&args[5])?;
    let [
        input_bytes,
        line_bytes,
        json_nesting,
        table_entries,
        declarations,
        group_edges,
        expression_depth,
        delta_depth,
        telescope_fields,
        substitution_entries,
        receiver_path,
        generated_nodes,
        generated_depth,
        reduction_steps,
        memo_entries,
        memo_key_bytes,
        memo_result_bytes,
        dependency_edges,
        receipt_rows,
        receipt_bytes,
    ] = numbers::<20>(&args[6])?;
    let g3 = G3Limits {
        input_bytes,
        line_bytes,
        json_nesting,
        table_entries,
        declarations,
        group_edges,
        expression_depth,
        delta_depth,
        telescope_fields,
        substitution_entries,
        receiver_path,
        generated_nodes,
        generated_depth,
        reduction_steps,
        memo_entries,
        memo_key_bytes,
        memo_result_bytes,
        dependency_edges,
        receipt_rows,
        receipt_bytes,
    };
    let expected = ExpectedLeanSubject::new(
        SourceAnchor {
            kind: AnchorKind::ForeignExport,
            digest: digest(&args[2])?,
            length: args[3].parse()?,
        },
        &args[4],
    );

    let mut active = match Account::open(limits) {
        Ok(active) => active,
        Err(first) => {
            let _ = account_channel::opening_refusal(out, first);
            return Err(ForeignError::from(first).into());
        }
    };
    account_channel::record(out, "account_open", "after_call", "ok", &active, None)?;
    let result = (|| {
        account_channel::record(out, "read_pair", "before", "pending", &active, None)?;
        let inputs = read_inputs(args, &mut active);
        let report = account_channel::record(
            out,
            "read_pair",
            "after_call",
            if inputs.is_ok() { "ok" } else { "error" },
            &active,
            None,
        );
        match inputs {
            Err(first) => Err(first),
            Ok((artifact, publication)) => {
                let result = (|| {
                    report?;
                    load_and_export(
                        &artifact.bytes,
                        &publication.bytes,
                        &expected,
                        &g3,
                        Path::new(&args[9]),
                        &mut active,
                        out,
                    )
                })();
                publication.release(&mut active);
                artifact.release(&mut active);
                let cleaned = account_channel::record(
                    out,
                    "read_pair",
                    "after_cleanup",
                    if result.is_ok() { "ok" } else { "error" },
                    &active,
                    None,
                );
                account_channel::finish(result, cleaned)
            }
        }
    })();
    account_channel::terminal(out, &active, result)
}

fn run() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    run_args(&args, &mut std::io::stdout().lock())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("foreign snapshot probe: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn probe_requires_every_finite_request_field() {
        assert_eq!(
            numbers::<3>("1,0,18446744073709551615").unwrap(),
            [1, 0, u64::MAX]
        );
        for bad in [
            "1,2",
            "1,2,3,4",
            "1,-2,3",
            "1,,3",
            "1,inf,3",
            "1,18446744073709551616,3",
        ] {
            assert!(numbers::<3>(bad).is_err());
        }
    }
    #[test]
    fn probe_requires_exact_pinned_digest() {
        assert_eq!(digest(&"00".repeat(32)).unwrap(), [0; 32]);
        for bad in ["00".repeat(31), "gg".repeat(32), "00".repeat(33)] {
            assert!(digest(&bad).is_err());
        }
    }

    struct ProbeFiles {
        directory: std::path::PathBuf,
        artifact: std::path::PathBuf,
        publication: std::path::PathBuf,
    }
    impl ProbeFiles {
        fn new() -> Self {
            let root = std::env::var_os("LOOM_FOREIGN_PROBE_TEST_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(std::env::temp_dir);
            fs::create_dir_all(&root).unwrap();
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let directory = root.join(format!("probe-inputs-{}-{nonce}", std::process::id()));
            fs::create_dir(&directory).unwrap();
            let artifact = directory.join("artifact.mg");
            let publication = directory.join("publication.mg");
            fs::write(&artifact, []).unwrap();
            fs::write(&publication, []).unwrap();
            Self {
                directory,
                artifact,
                publication,
            }
        }
        fn args(&self, artifact_maximum: u64, publication_maximum: &str) -> Vec<String> {
            vec![
                self.artifact.to_str().unwrap().into(),
                self.publication.to_str().unwrap().into(),
                "a1dc829d0410acbd99e6bbf0fc9e07f797674eebdbc8e0ffecf4544ac2f3ceec".into(),
                "658119".into(),
                "LEAN-G3-MGCOMP1-CORE-1".into(),
                "1125899906842624,1125899906842624,1125899906842624,1125899906842624,1125899906842624,1125899906842624,1125899906842624,0,100000,1000000,0,0,0,0".into(),
                "1000000,1000000,1000,1000000,1000000,1000000,100000,100000,100000,100000,100000,10000000,100000,10000000,100000,10000000,10000000,10000000,1000000,10000000".into(),
                artifact_maximum.to_string(),
                publication_maximum.into(),
                self.directory.join("new-output").to_str().unwrap().into(),
            ]
        }
    }
    impl Drop for ProbeFiles {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.publication);
            let _ = fs::remove_file(&self.artifact);
            let _ = fs::remove_dir(&self.directory);
        }
    }
    fn input_account() -> Account {
        Account::open(Limits {
            work: 1 << 50,
            read: 1 << 50,
            compare: 1 << 50,
            output: 1 << 50,
            hashed: 1 << 50,
            allowance: 1 << 50,
            live: 1 << 50,
            candidates: 0,
            max_depth: 100_000,
            max_term_nodes: 1_000_000,
            max_proof_nodes: 0,
            max_search_states: 0,
            max_counter_carrier: 0,
            max_counter_candidates: 0,
        })
        .unwrap()
    }

    #[test]
    fn probe_malformed_publication_bound_releases_artifact() {
        let files = ProbeFiles::new();
        let mut all_released = true;
        for maximum in ["not-u64", "-1", "18446744073709551616"] {
            let mut active = input_account();
            let baseline = active.live();
            let error = match read_inputs(&files.args(0, maximum), &mut active) {
                Err(error) => error,
                Ok(_) => panic!("malformed publication bound accepted"),
            };
            assert_eq!(
                error.to_string(),
                maximum.parse::<u64>().unwrap_err().to_string()
            );
            eprintln!(
                "SOURCE A0414-F01 bound={maximum} H={} baseline={baseline} live={} first={error}",
                size_of::<InputBytes>(),
                active.live()
            );
            all_released &= active.live() == baseline;
        }
        assert!(
            all_released,
            "acquired artifact must be released before parse error return"
        );
    }

    #[test]
    fn probe_publication_read_failure_releases_only_acquired_artifact() {
        let files = ProbeFiles::new();
        fs::remove_file(&files.publication).unwrap();
        let mut active = input_account();
        let baseline = active.live();
        let error = match read_inputs(&files.args(0, "0"), &mut active) {
            Err(error) => error,
            Ok(_) => panic!("missing publication accepted"),
        };
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::NotFound
        );
        assert_eq!(active.live(), baseline);
        fs::write(&files.publication, b"x").unwrap();
        let error = match read_inputs(&files.args(0, "0"), &mut active) {
            Err(error) => error,
            Ok(_) => panic!("publication exceeds bound"),
        };
        assert_eq!(error.to_string(), "file exceeds pinned input bound");
        assert_eq!(active.live(), baseline);
    }

    #[test]
    fn probe_successful_input_pair_keeps_both_owners_until_release() {
        let files = ProbeFiles::new();
        fs::write(&files.artifact, b"artifact").unwrap();
        fs::write(&files.publication, b"publication").unwrap();
        let mut active = input_account();
        let baseline = active.live();
        let (artifact, publication) = read_inputs(&files.args(8, "11"), &mut active).unwrap();
        assert_eq!(artifact.bytes, b"artifact");
        assert_eq!(publication.bytes, b"publication");
        assert_eq!(
            active.live(),
            baseline + 2 * size_of::<InputBytes>() as u64 + 19
        );
        publication.release(&mut active);
        assert_eq!(active.live(), baseline + size_of::<InputBytes>() as u64 + 8);
        artifact.release(&mut active);
        assert_eq!(active.live(), baseline);
    }

    #[test]
    fn probe_artifact_read_error_stays_before_publication_parse_error() {
        let files = ProbeFiles::new();
        fs::remove_file(&files.artifact).unwrap();
        let mut active = input_account();
        let baseline = active.live();
        let error = match read_inputs(&files.args(0, "not-u64"), &mut active) {
            Err(error) => error,
            Ok(_) => panic!("missing artifact accepted"),
        };
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::NotFound
        );
        assert_eq!(active.live(), baseline);
    }

    #[test]
    fn probe_shape_bound_out_of_range_is_a_typed_parse_error() {
        let mut fields = vec![(1_u64 << 50).to_string(); 8];
        fields.extend(vec![u32::MAX.to_string(); 6]);
        let accepted = account_limits(&fields.join(",")).unwrap();
        assert_eq!(accepted.work, 1_u64 << 50);
        assert_eq!(accepted.candidates, 1_u64 << 50);
        assert_eq!(
            [
                accepted.max_depth,
                accepted.max_term_nodes,
                accepted.max_proof_nodes,
                accepted.max_search_states,
                accepted.max_counter_carrier,
                accepted.max_counter_candidates,
            ],
            [u32::MAX; 6]
        );
        for index in 8..14 {
            for maximum in [u64::from(u32::MAX) + 1, u64::MAX] {
                let mut rejected = fields.clone();
                rejected[index] = maximum.to_string();
                let error = match account_limits(&rejected.join(",")) {
                    Err(error) => error,
                    Ok(_) => panic!("out-of-range shape bound accepted at {index}"),
                };
                let parsed = error.downcast_ref::<std::num::ParseIntError>().unwrap();
                assert_eq!(
                    parsed.to_string(),
                    maximum.to_string().parse::<u32>().unwrap_err().to_string()
                );
                eprintln!("SOURCE shape field={index} value={maximum} refused with ParseIntError");
            }
        }
        fields[8..].fill("0".into());
        let minimum = account_limits(&fields.join(",")).unwrap();
        assert_eq!(minimum.max_depth, 0);
        assert_eq!(minimum.max_counter_candidates, 0);
    }
    #[test]
    fn probe_small_pair_reports_native_refusal_and_terminal_cleanup() {
        let files = ProbeFiles::new();
        let mut out = Vec::new();
        let error = run_args(&files.args(0, "0"), &mut out).unwrap_err();
        assert!(error.downcast_ref::<ForeignError>().is_some());
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(
            "\"operation\":\"load_foreign\",\"point\":\"after_call\",\"status\":\"error\""
        ));
        assert!(text.contains("\"operation\":\"read_pair\",\"point\":\"after_cleanup\""));
        assert!(
            text.contains("\"terminal_live_27\":{\"fact\":\"assertion-derived\",\"value\":true}")
        );
        assert!(!files.directory.join("new-output").exists());
        eprint!("{text}");
    }

    #[test]
    fn probe_account_channel_covers_input_and_open_refusals_without_fabricated_counters() {
        let files = ProbeFiles::new();
        for work in [0, 2] {
            let mut args = files.args(0, "0");
            let mut fields = args[5].split(',').map(str::to_owned).collect::<Vec<_>>();
            fields[0] = work.to_string();
            args[5] = fields.join(",");
            let mut out = Vec::new();
            assert!(run_args(&args, &mut out).is_err());
            let text = String::from_utf8(out).unwrap();
            assert!(text.contains("\"counter\":0"));
            if work == 0 {
                assert!(text.contains("\"spent\":null,\"live_peak\":null"));
                assert!(text.contains("\"unavailable\":\"account_not_open\""));
                assert!(!text.contains("\"value\":true"));
            } else {
                assert!(text.contains(
                    "\"operation\":\"read_pair\",\"point\":\"after_call\",\"status\":\"error\""
                ));
                assert!(text.contains(
                    "\"terminal_live_27\":{\"fact\":\"assertion-derived\",\"value\":true}"
                ));
            }
            eprint!("{text}");
        }
        let mut out = Vec::new();
        assert!(run_args(&[], &mut out).is_err());
        assert!(
            out.is_empty(),
            "pre-account parse error grants no account observation"
        );
    }

    #[test]
    fn probe_account_observer_does_not_charge_or_replace_first_error() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut active = input_account();
        active
            .charge(
                Event::SnapshotRead,
                Debit {
                    work: 1,
                    read: 3,
                    ..Debit::NONE
                },
            )
            .unwrap();
        let before = (
            active.spent(master_graph_types::composition::CounterId::Work),
            active.live(),
            active.live_peak(),
            active.refusal(),
        );
        let mut out = Vec::new();
        account_channel::record(&mut out, "small_native", "after_call", "ok", &active, None)
            .unwrap();
        assert_eq!(
            before,
            (
                active.spent(master_graph_types::composition::CounterId::Work),
                active.live(),
                active.live_peak(),
                active.refusal()
            )
        );
        let first: Result<()> =
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied).into());
        let report = account_channel::record(
            &mut Broken,
            "small_native",
            "after_call",
            "error",
            &active,
            None,
        );
        let error = account_channel::finish(first, report).unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::PermissionDenied
        );
        assert!(
            account_channel::record(
                &mut Vec::new(),
                "bad\"label",
                "after_call",
                "ok",
                &active,
                None
            )
            .is_err()
        );
        eprint!("{}", String::from_utf8(out).unwrap());
    }
}
