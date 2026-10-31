//! SOURCE: Thin parent publisher over the pinned G3 import and private-slot public APIs.
//! No real-export invocation belongs to this author check; M3 measurement is a later gate.
use lean_transpiler::{
    g3::{self, G3Limits},
    native_foreign::{
        ExpectedLeanSubject, ForeignError, ForeignSnapshotSlot, SourceView, publish_foreign,
    },
};
use master_graph_types::composition::{
    Account, AnchorKind, Debit, Event, Limits, SourceAnchor, snapshot_candidate::SourceObject,
};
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

fn g3_limits(text: &str) -> Result<G3Limits> {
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
    ] = numbers::<20>(text)?;
    Ok(G3Limits {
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
    })
}

fn publish_bytes(
    original: &[u8],
    anchor: SourceAnchor,
    expected: &ExpectedLeanSubject<'_>,
    g3: &G3Limits,
    directory: &Path,
    active: &mut Account,
    out: &mut impl Write,
) -> Result<()> {
    account_channel::record(out, "context_anchor", "before", "pending", active, None)?;
    let observed = SourceAnchor::of(AnchorKind::ForeignExport, original, active);
    let report = account_channel::record(
        out,
        "context_anchor",
        "after_call",
        if observed.is_ok() { "ok" } else { "error" },
        active,
        None,
    );
    let observed = observed?;
    report?;
    if observed != anchor {
        return Err("original differs from independently pinned source context".into());
    }
    account_channel::record(out, "g3_import", "before", "pending", active, None)?;
    let imported = g3::import(original, g3, active);
    let report = account_channel::record(
        out,
        "g3_import",
        "after_call",
        if imported.is_ok() { "ok" } else { "error" },
        active,
        None,
    );
    match imported {
        Err(first) => Err(ForeignError::from(first).into()),
        Ok(checked) => {
            let result = (|| {
                report?;
                fs::create_dir(directory)?;
                account_channel::record(
                    out,
                    "stage_source_inputs",
                    "before",
                    "pending",
                    active,
                    None,
                )?;
                let pool = checked.extraction().pool();
                let mut staged = [&[][..]; 10];
                let staged_result = (|| {
                    for (index, body) in staged.iter_mut().enumerate() {
                        let (key, bytes) = pool
                            .inspect_entry(index, active)?
                            .ok_or("missing source-derived content member")?;
                        *body = bytes;
                        output(
                            &directory.join(format!("source-content-{index:02}.mg")),
                            bytes,
                            active,
                        )?;
                        writeln!(
                            out,
                            "SOURCE source-content index={index} key={key:?} bytes={}",
                            bytes.len()
                        )?;
                    }
                    if pool.inspect_entry(10, active)?.is_some() {
                        return Err("extra source-derived content member".into());
                    }
                    output(
                        &directory.join("source-g3-receipt.bin"),
                        checked.receipt().bytes(),
                        active,
                    )?;
                    Ok(())
                })();
                let staged_report = account_channel::record(
                    out,
                    "stage_source_inputs",
                    "after_call",
                    if staged_result.is_ok() { "ok" } else { "error" },
                    active,
                    None,
                );
                account_channel::finish(staged_result, staged_report)?;
                // SOURCE: fixed native inputs, no spare-capacity pool copy or caller-selected subset.
                let sources = [SourceObject { bytes: original }];
                account_channel::record(out, "slot_empty", "before", "pending", active, None)?;
                let opened = ForeignSnapshotSlot::empty(active);
                let opened_report = account_channel::record(
                    out,
                    "slot_empty",
                    "after_call",
                    if opened.is_ok() { "ok" } else { "error" },
                    active,
                    None,
                );
                match opened {
                    Err(first) => Err(first.into()),
                    Ok(mut slot) => {
                        let result = (|| {
                            opened_report?;
                            account_channel::record(
                                out,
                                "publish_foreign",
                                "before",
                                "pending",
                                active,
                                None,
                            )?;
                            // SOURCE: this is the publication entry; it calls create_foreign internally.
                            let published =
                                publish_foreign(&mut slot, &staged, &sources, expected, g3, active);
                            let published_report = account_channel::record(
                                out,
                                "publish_foreign",
                                "after_call",
                                if published.is_ok() { "ok" } else { "error" },
                                active,
                                None,
                            );
                            let old = published?;
                            if let Some(old) = old {
                                old.release(active);
                                return Err("unexpected predecessor in new private slot".into());
                            }
                            published_report?;
                            account_channel::record(
                                out,
                                "published_export",
                                "before",
                                "pending",
                                active,
                                None,
                            )?;
                            let exported = (|| {
                                let current = slot
                                    .current(active)?
                                    .ok_or("publication left an empty slot")?;
                                output(
                                    &directory.join("artifact.mg"),
                                    current.artifact(active)?,
                                    active,
                                )?;
                                output(
                                    &directory.join("publication.mg"),
                                    current.publication(active)?,
                                    active,
                                )?;
                                output(
                                    &directory.join("semigroup.mg"),
                                    current.structure(SourceView::Semigroup, active)?,
                                    active,
                                )?;
                                output(
                                    &directory.join("monoid-core.mg"),
                                    current.structure(SourceView::MonoidCore, active)?,
                                    active,
                                )?;
                                output(
                                    &directory.join("current-g3-receipt.bin"),
                                    current.receipt(active)?,
                                    active,
                                )?;
                                let source = current.source(active)?;
                                let roots = current.roots(active)?;
                                let publication = current.publication_key(active)?;
                                let profile = current.profile(active)?;
                                writeln!(
                                    out,
                                    "SOURCE current publication profile={profile} source={source:?} roots={roots:?} publication={publication:?}"
                                )?;
                                Ok(())
                            })();
                            let exported_report = account_channel::record(
                                out,
                                "published_export",
                                "after_call",
                                if exported.is_ok() { "ok" } else { "error" },
                                active,
                                None,
                            );
                            account_channel::finish(exported, exported_report)
                        })();
                        // SOURCE: slot and installed owner share this account; release both exactly once.
                        if let Some(current) = slot.close(active) {
                            current.release(active);
                        }
                        let cleaned = account_channel::record(
                            out,
                            "publish_foreign",
                            "after_cleanup",
                            if result.is_ok() { "ok" } else { "error" },
                            active,
                            None,
                        );
                        account_channel::finish(result, cleaned)
                    }
                }
            })();
            checked.release(active);
            let cleaned = account_channel::record(
                out,
                "g3_import",
                "after_cleanup",
                if result.is_ok() { "ok" } else { "error" },
                active,
                None,
            );
            account_channel::finish(result, cleaned)
        }
    }
}

fn run_args(args: &[String], out: &mut impl Write) -> Result<()> {
    // SOURCE: original path, SHA256, length, profile,14 native limits,20 G3 bounds, IO max, NEW directory.
    if args.len() != 8 {
        return Err("expected8 positional pinned publisher request arguments".into());
    }
    let limits = account_limits(&args[4])?;
    let g3 = g3_limits(&args[5])?;
    let anchor = SourceAnchor {
        kind: AnchorKind::ForeignExport,
        digest: digest(&args[1])?,
        length: args[2].parse()?,
    };
    if args[3] != g3::profile::PROFILE_ID {
        return Err("publisher requires the pinned CORE-1 profile".into());
    }
    let maximum = args[6].parse()?;
    let expected = ExpectedLeanSubject::new(anchor, &args[3]);
    let mut active = match Account::open(limits) {
        Ok(active) => active,
        Err(first) => {
            let _ = account_channel::opening_refusal(out, first);
            return Err(ForeignError::from(first).into());
        }
    };
    account_channel::record(out, "account_open", "after_call", "ok", &active, None)?;
    let result = (|| {
        account_channel::record(out, "read_original", "before", "pending", &active, None)?;
        let read = InputBytes::read(Path::new(&args[0]), maximum, &mut active);
        let report = account_channel::record(
            out,
            "read_original",
            "after_call",
            if read.is_ok() { "ok" } else { "error" },
            &active,
            None,
        );
        match read {
            Err(first) => Err(first),
            Ok(original) => {
                let result = (|| {
                    report?;
                    publish_bytes(
                        &original.bytes,
                        anchor,
                        &expected,
                        &g3,
                        Path::new(&args[7]),
                        &mut active,
                        out,
                    )
                })();
                original.release(&mut active);
                let report = account_channel::record(
                    out,
                    "read_original",
                    "after_cleanup",
                    if result.is_ok() { "ok" } else { "error" },
                    &active,
                    None,
                );
                account_channel::finish(result, report)
            }
        }
    })();
    account_channel::terminal(out, &active, result)
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let Err(error) = run_args(&args, &mut std::io::stdout().lock()) {
        eprintln!("SOURCE publisher refused: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LIMITS: &str = "1125899906842624,1125899906842624,1125899906842624,1125899906842624,1125899906842624,1125899906842624,1125899906842624,0,100000,1000000,0,0,0,0";
    const G3: &str = "1000000,1000000,1000,1000000,1000000,1000000,100000,100000,100000,100000,100000,10000000,100000,10000000,100000,10000000,10000000,10000000,1000000,10000000";
    const HEADER: &[u8] = b"{\"meta\":{\"exporter\":{\"name\":\"lean4export\",\"version\":\"3.1.0\"},\"format\":{\"version\":\"3.1.0\"},\"lean\":{\"githash\":\"293d5d0c0c3f3dded4688b3ccd6a33939ac5102b\",\"version\":\"4.34.0\"}}}\n";
    struct Files {
        directory: std::path::PathBuf,
        original: std::path::PathBuf,
    }
    impl Files {
        fn new(bytes: &[u8]) -> Self {
            let root = std::env::var_os("LOOM_FOREIGN_PUBLISH_TEST_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(std::env::temp_dir);
            fs::create_dir_all(&root).unwrap();
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let directory = root.join(format!("publisher-small-{}-{nonce}", std::process::id()));
            fs::create_dir(&directory).unwrap();
            let original = directory.join("small.ndjson");
            fs::write(&original, bytes).unwrap();
            Self {
                directory,
                original,
            }
        }
        fn args(&self, bytes: &[u8]) -> Vec<String> {
            let mut setup = Account::open(account_limits(LIMITS).unwrap()).unwrap();
            let anchor = SourceAnchor::of(AnchorKind::ForeignExport, bytes, &mut setup).unwrap();
            let digest = anchor
                .digest
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            vec![
                self.original.to_str().unwrap().into(),
                digest,
                bytes.len().to_string(),
                g3::profile::PROFILE_ID.into(),
                LIMITS.into(),
                G3.into(),
                bytes.len().to_string(),
                self.directory.join("new-output").to_str().unwrap().into(),
            ]
        }
    }
    impl Drop for Files {
        fn drop(&mut self) {
            // SOURCE: unique owned test leaf, files only; never recursively delete a directory.
            if let Ok(entries) = fs::read_dir(&self.directory) {
                for entry in entries.flatten() {
                    if entry.file_type().is_ok_and(|t| t.is_file()) {
                        let _ = fs::remove_file(entry.path());
                    }
                }
            }
            let _ = fs::remove_dir(&self.directory);
        }
    }

    #[test]
    fn publisher_small_captures_reach_import_and_release_inputs() {
        for bytes in [b"".as_slice(), HEADER] {
            let files = Files::new(bytes);
            let mut out = Vec::new();
            let error = run_args(&files.args(bytes), &mut out).unwrap_err();
            assert!(matches!(
                error.downcast_ref::<ForeignError>(),
                Some(ForeignError::Source(_))
            ));
            let text = String::from_utf8(out).unwrap();
            assert!(text.contains(
                "\"operation\":\"g3_import\",\"point\":\"after_call\",\"status\":\"error\""
            ));
            assert!(text.contains("\"operation\":\"read_original\",\"point\":\"after_cleanup\""));
            assert!(
                text.contains(
                    "\"terminal_live_27\":{\"fact\":\"assertion-derived\",\"value\":true}"
                )
            );
            assert!(!files.directory.join("new-output").exists());
            eprint!("{text}");
        }
    }

    #[test]
    fn publisher_context_mismatch_precedes_import_and_preserves_original() {
        let files = Files::new(HEADER);
        let mut args = files.args(HEADER);
        args[2] = "0".into();
        let mut out = Vec::new();
        let error = run_args(&args, &mut out).unwrap_err();
        assert_eq!(
            error.to_string(),
            "original differs from independently pinned source context"
        );
        let text = String::from_utf8(out).unwrap();
        assert!(!text.contains("\"operation\":\"g3_import\""));
        assert!(
            text.contains("\"terminal_live_27\":{\"fact\":\"assertion-derived\",\"value\":true}")
        );
        assert_eq!(fs::read(&files.original).unwrap(), HEADER);
        assert!(!files.directory.join("new-output").exists());
        eprint!("{text}");
    }

    #[test]
    fn publisher_exact_input_and_create_new_outputs_keep_boundary_ownership() {
        let files = Files::new(b"small");
        let mut active = Account::open(account_limits(LIMITS).unwrap()).unwrap();
        let owned = InputBytes::read(&files.original, 5, &mut active).unwrap();
        assert_eq!(owned.bytes, b"small");
        assert_eq!(active.live(), 27 + size_of::<InputBytes>() as u64 + 5);
        let path = files.directory.join("part.bin");
        output(&path, b"tiny", &mut active).unwrap();
        let error = output(&path, b"replacement", &mut active).unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(&path).unwrap(), b"tiny");
        owned.release(&mut active);
        assert_eq!(active.live(), 27);
        let error = match InputBytes::read(&files.original, 4, &mut active) {
            Err(e) => e,
            Ok(_) => panic!("input max ignored"),
        };
        assert_eq!(error.to_string(), "file exceeds pinned input bound");
        assert_eq!(active.live(), 27);
        account_channel::terminal(&mut std::io::stderr().lock(), &active, Ok(())).unwrap();
    }

    #[test]
    fn publisher_open_and_input_refusals_are_observed_without_invented_account() {
        let files = Files::new(HEADER);
        for work in [0, 2] {
            let mut args = files.args(HEADER);
            let mut fields = args[4].split(',').map(str::to_owned).collect::<Vec<_>>();
            fields[0] = work.to_string();
            args[4] = fields.join(",");
            let mut out = Vec::new();
            assert!(run_args(&args, &mut out).is_err());
            let text = String::from_utf8(out).unwrap();
            assert!(text.contains("\"counter\":0"));
            if work == 0 {
                assert!(text.contains("\"spent\":null,\"live_peak\":null"));
                assert!(!text.contains("\"value\":true"));
            } else {
                assert!(text.contains(
                    "\"operation\":\"read_original\",\"point\":\"after_call\",\"status\":\"error\""
                ));
                assert!(text.contains(
                    "\"terminal_live_27\":{\"fact\":\"assertion-derived\",\"value\":true}"
                ));
            }
            eprint!("{text}");
        }
    }

    #[test]
    fn publisher_finite_request_rejects_shape_overflow_before_open() {
        let files = Files::new(HEADER);
        let mut args = files.args(HEADER);
        let mut fields = args[4].split(',').map(str::to_owned).collect::<Vec<_>>();
        fields[8] = "4294967296".into();
        args[4] = fields.join(",");
        let mut out = Vec::new();
        let error = run_args(&args, &mut out).unwrap_err();
        assert!(error.downcast_ref::<std::num::ParseIntError>().is_some());
        assert!(out.is_empty());
        args = files.args(HEADER);
        args[5].push_str(",1");
        assert!(run_args(&args, &mut out).is_err());
        assert!(out.is_empty());
    }
}
