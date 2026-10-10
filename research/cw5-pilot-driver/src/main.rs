use cw5_pilot_driver::{
    digest, driver,
    observation::StdHost,
    profile::{Profile, RunKind},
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
    let bytes = bounded(&PathBuf::from(&args[2]), pcap)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| "UTF-8 profile required")?;
    let profile = Profile::parse(text, pcap).map_err(|e| format!("profile {e:?}"))?;
    if profile.kind() != RunKind::Development {
        return Err("TEST_ONLY profiles have no pilot launcher".into());
    }
    if profile
        .field("profile_input_cap_bytes")
        .map_err(|e| format!("{e:?}"))?
        != pcap.to_string()
        || profile
            .field("artifact_input_cap_bytes")
            .map_err(|e| format!("{e:?}"))?
            != acap.to_string()
    {
        return Err("argv cap/profile binding".into());
    }
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    if PathBuf::from(
        profile
            .field("frozen_driver_path")
            .map_err(|e| format!("{e:?}"))?,
    ) != executable
    {
        return Err("exact executable path binding".into());
    }
    let artifact = bounded(&executable, acap)?;
    if digest::hex(digest::sha256(&artifact))
        != profile
            .field("frozen_driver_sha256")
            .map_err(|e| format!("{e:?}"))?
    {
        return Err("executable digest binding".into());
    }
    // Unit separator preserves argv boundaries. Spaces and quoting are not normalized.
    if args.join("\u{1f}")
        != profile
            .field("pilot_invocation_argv")
            .map_err(|e| format!("{e:?}"))?
    {
        return Err("exact argv binding".into());
    }
    // Naming a card/qualification is insufficient. This stays fail-closed until
    // PD-5 is implemented and independently reviewed by its owning lane.
    driver::require_launch(&profile).map_err(|e| format!("{e:?}"))?;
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
    match driver::run_batch(&profile, &mut host) {
        Ok(report) => {
            trace::write_document(&profile, Document::Batch(&report), &mut out, budget)
                .map_err(|e| format!("trace {e:?}; original batch retained until return"))?;
            out.flush().map_err(|e| e.to_string())?;
            Ok(())
        }
        Err(failure) => {
            let exported =
                trace::write_document(&profile, Document::Failure(&failure), &mut out, budget);
            Err(format!("batch {failure:?}; failure export {exported:?}"))
        }
    }
}
