use cw5_pilot_driver::{
    launch,
    observation::StdHost,
    qualification,
    trace::{self, Document, TraceBudget},
};
use std::{
    fs::File,
    io::{Read, Write},
    path::PathBuf,
};
fn bounded(path: &std::path::Path, cap: usize) -> Result<Vec<u8>, String> {
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len()
        > u64::try_from(cap).map_err(|e| e.to_string())?
    {
        return Err("input cap".into());
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(cap).map_err(|e| e.to_string())?;
    let mut buffer = [0u8; 8192];
    while bytes.len() < cap {
        let take = (cap - bytes.len()).min(buffer.len());
        let n = file.read(&mut buffer[..take]).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&buffer[..n]);
    }
    // Probe a growing input into fixed stack storage, never extending the output
    // beyond its authorized allowance or provoking another Vec allocation.
    let mut extra = [0u8; 1];
    if file.read(&mut extra).map_err(|e| e.to_string())? != 0 {
        return Err("input grew beyond cap".into());
    }
    Ok(bytes)
}
fn main() -> std::process::ExitCode {
    match entry() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(
                std::io::stderr(),
                "REFUSED: {e}; no performance or complete-cost claim"
            );
            std::process::ExitCode::FAILURE
        }
    }
}
fn entry() -> Result<(), String> {
    let args = std::env::args().collect::<Vec<_>>();
    // Observation-only post-build probe: no controller, checker or task run.
    if args.len() == 2 && args[1] == "--binding-layout" {
        print!(
            "{}",
            launch::binding_probe().map_err(|e| format!("binding probe {e:?}"))?
        );
        return Ok(());
    }
    if args.len() != 7
        || args[1] != "--profile"
        || args[3] != "--profile-cap-bytes"
        || args[5] != "--artifact-cap-bytes"
    {
        return Err(
            "explicit argv: --profile PATH --profile-cap-bytes N --artifact-cap-bytes N required"
                .into(),
        );
    }
    let pcap = args[4].parse::<usize>().map_err(|_| "profile cap")?;
    let acap = args[6].parse::<usize>().map_err(|_| "artifact cap")?;
    if pcap != launch::INPUT_CAP || acap != launch::ARTIFACT_CAP {
        return Err(format!("{:?}", launch::LaunchFailure::ArgvBinding));
    }
    let bytes = bounded(&PathBuf::from(&args[2]), pcap)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| "UTF-8 profile required")?;
    let custody_path = PathBuf::from(format!("{}.custody", args[2]));
    let custody = bounded(&custody_path, launch::INPUT_CAP)
        .map_err(|e| format!("{:?}: {e}", launch::LaunchFailure::MissingCustody))?;
    let custody = std::str::from_utf8(&custody).map_err(|_| "UTF-8 custody required")?;
    let approved = launch::authorize(text, Some(custody)).map_err(|e| format!("launch {e:?}"))?;
    let profile = approved.profile();
    let budget = TraceBudget {
        max_bytes: profile
            .field("trace_output_cap_bytes")
            .map_err(|e| format!("{e:?}"))?
            .parse()
            .map_err(|_| "trace byte cap")?,
        work: profile
            .field("trace_export_work_cap")
            .map_err(|e| format!("{e:?}"))?
            .parse()
            .map_err(|_| "trace work cap")?,
    };
    let mut host = StdHost::new();
    let mut out = std::io::stdout().lock();
    match qualification::run(&approved, &mut host) {
        Ok(report) => {
            let mut receipts = std::io::stderr().lock();
            export_qualification(profile, &report, &mut out, &mut receipts, budget)?;
            Ok(())
        }
        Err(failure) => {
            let exported =
                trace::write_document(profile, Document::Failure(&failure), &mut out, budget);
            Err(format!(
                "qualification {failure:?}; failure export {exported:?}"
            ))
        }
    }
}

fn export_qualification<W: Write, R: Write>(
    profile: &cw5_pilot_driver::Profile,
    report: &qualification::QualificationReport,
    out: &mut W,
    receipts: &mut R,
    budget: TraceBudget,
) -> Result<trace::TraceReceipt, String> {
    let receipt = trace::write_document(profile, Document::Qualification(report), out, budget)
        .map_err(|e| format!("trace {e:?}; original qualification retained until return"))?;
    // Captured stderr retains the complete paid encoder ledger before stdout
    // can fail to flush. This external output has no measured physical price
    // or durability; it neither changes nor recharges the binary trace.
    writeln!(
        receipts,
        "TRACE_RECEIPT_V1 {receipt:?}; receipt_output_cost=NOT_OBSERVED; physical_durability=NOT_OBSERVED"
    )
    .map_err(|e| {
        format!(
            "receipt output {e}; paid receipt {receipt:?}; receipt_output_cost=NOT_OBSERVED; physical_durability=NOT_OBSERVED"
        )
    })?;
    out.flush().map_err(|e| {
        format!(
            "trace flush {e}; paid receipt {receipt:?}; receipt_output_cost=NOT_OBSERVED; physical_durability=NOT_OBSERVED"
        )
    })?;
    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cw4a_reference::{Arm, KernelBudget, Meter};
    use cw5_pilot_driver::driver::{AttemptId, AttemptReport, Status};
    use std::{cell::Cell, io, rc::Rc};

    // TEST_ONLY constructed export documents, not an ApprovedLaunch or a native
    // qualification. All 33 slots are explicitly NotRun; no gate is bypassed.
    fn export_fixture() -> (
        cw5_pilot_driver::Profile,
        qualification::QualificationReport,
        TraceBudget,
    ) {
        let text = include_str!("../APPROVED_DEVELOPMENT_PROFILE.txt").replacen(
            "mode=development",
            "mode=TEST_ONLY",
            1,
        );
        let profile = cw5_pilot_driver::Profile::parse(&text, launch::INPUT_CAP)
            .expect("TEST_ONLY export fixture profile");
        let empty = Meter::new(KernelBudget {
            work: 0,
            requested_payload_bytes: 0,
            proposals: 0,
        })
        .counters();
        let attempts = qualification::REGISTER
            .iter()
            .enumerate()
            .map(|(index, registered)| AttemptReport {
                id: AttemptId {
                    sequence: index as u64 + 1,
                    case: registered.case,
                    group: 1,
                    position: index + 1,
                    arm: Arm::StaticSkip,
                },
                status: Status::NotRun,
                events: Vec::new(),
                first_failure: None,
                kernel: None,
                driver: None,
                cleanup: None,
                adapter: None,
                checker: None,
                last_snapshot: None,
                last_snapshot_usable: false,
                in_horizon_snapshot: None,
                logical_controller_dropped: false,
                physical_release: "NOT_OBSERVED",
                denied_operand: "NOT_APPLICABLE_NOT_RUN",
                cleanup_failure: None,
                cleanup_observation_failures: [None, None],
                deadline_enforcement: "NOT_APPLICABLE_NOT_RUN",
            })
            .collect();
        let report = qualification::QualificationReport {
            profile_hash: [0; 32],
            custody_hash: [0; 32],
            source_binding: empty,
            attempts,
            storage: empty,
            retained_log_allowance: 0,
            registration_complete: true,
            result: "TEST_ONLY_CONSTRUCTED_NOT_RUN_SLOTS",
            all_in_cost: "INCOMPLETE",
        };
        let budget = TraceBudget {
            max_bytes: profile
                .field("trace_output_cap_bytes")
                .unwrap()
                .parse()
                .unwrap(),
            work: profile
                .field("trace_export_work_cap")
                .unwrap()
                .parse()
                .unwrap(),
        };
        (profile, report, budget)
    }

    struct ReceiptSink {
        bytes: Vec<u8>,
        complete: Rc<Cell<bool>>,
    }
    impl Write for ReceiptSink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            self.complete.set(self.bytes.ends_with(b"\n"));
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    struct TraceSink {
        bytes: Vec<u8>,
        receipt_complete: Rc<Cell<bool>>,
        flushes: usize,
        fail_flush: bool,
    }
    impl Write for TraceSink {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            assert!(
                self.receipt_complete.get(),
                "receipt must precede stdout flush"
            );
            self.flushes += 1;
            if self.fail_flush {
                Err(io::Error::other("injected-post-encode-flush"))
            } else {
                Ok(())
            }
        }
    }
    fn sinks(fail_flush: bool) -> (TraceSink, ReceiptSink) {
        let complete = Rc::new(Cell::new(false));
        (
            TraceSink {
                bytes: Vec::new(),
                receipt_complete: complete.clone(),
                flushes: 0,
                fail_flush,
            },
            ReceiptSink {
                bytes: Vec::new(),
                complete,
            },
        )
    }

    #[test]
    fn selected_entry_export_retains_complete_paid_receipt() {
        let (profile, report, budget) = export_fixture();
        let mut unchanged_bytes = Vec::new();
        let expected = trace::write_document(
            &profile,
            Document::Qualification(&report),
            &mut unchanged_bytes,
            budget,
        )
        .expect("unchanged encoder baseline must succeed");
        assert!(expected.bytes_written > 0);
        assert_eq!(expected.bytes_written, unchanged_bytes.len() as u64);
        assert_eq!(
            expected.ledger.work,
            expected.measurement_work.checked_mul(2).unwrap()
        );
        let (mut out, mut receipts) = sinks(false);
        // Same helper called by the actual successful entry, after its gate/run.
        let got = export_qualification(&profile, &report, &mut out, &mut receipts, budget)
            .expect("selected success export");
        assert_eq!(out.bytes, unchanged_bytes);
        assert_eq!(out.flushes, 1);
        assert_eq!(got.bytes_written, expected.bytes_written);
        assert_eq!(got.measurement_work, expected.measurement_work);
        assert_eq!(got.ledger, expected.ledger);
        assert_eq!(got.external_costs, expected.external_costs);
        assert_eq!(
            String::from_utf8(receipts.bytes).unwrap(),
            format!(
                "TRACE_RECEIPT_V1 {expected:?}; receipt_output_cost=NOT_OBSERVED; physical_durability=NOT_OBSERVED\n"
            )
        );
    }

    #[test]
    fn post_encode_flush_failure_preserves_complete_paid_receipt() {
        let (profile, report, budget) = export_fixture();
        let mut unchanged_bytes = Vec::new();
        let expected = trace::write_document(
            &profile,
            Document::Qualification(&report),
            &mut unchanged_bytes,
            budget,
        )
        .expect("unchanged encoder baseline must succeed before fault injection");
        let (mut out, mut receipts) = sinks(true);
        let failure = export_qualification(&profile, &report, &mut out, &mut receipts, budget)
            .expect_err("only the post-encode stdout flush is injected to fail");
        assert_eq!(out.bytes, unchanged_bytes);
        assert_eq!(out.flushes, 1);
        assert_eq!(
            String::from_utf8(receipts.bytes).unwrap(),
            format!(
                "TRACE_RECEIPT_V1 {expected:?}; receipt_output_cost=NOT_OBSERVED; physical_durability=NOT_OBSERVED\n"
            )
        );
        assert_eq!(
            failure,
            format!(
                "trace flush injected-post-encode-flush; paid receipt {expected:?}; receipt_output_cost=NOT_OBSERVED; physical_durability=NOT_OBSERVED"
            )
        );
    }
}
