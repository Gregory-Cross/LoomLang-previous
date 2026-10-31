//! SOURCE: CLI observations of existing native getters; no charge, owner or registry is added.
use master_graph_types::composition::{Account, Refusal, meter::EVENT_REGISTRY_ID};
use std::io::{self, Write};

fn label(value: &str) -> io::Result<()> {
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "account label"));
    }
    Ok(())
}

fn refusal(out: &mut impl Write, value: Option<Refusal>, registry: &[u8; 32]) -> io::Result<()> {
    match value {
        None => write!(out, "null"),
        Some(value) => write!(
            out,
            "{{\"envelope\":{:?},\"counter\":{},\"accepted\":{},\"denied\":{},\"ceiling\":{},\"event_code\":{},\"registry\":{:?}}}",
            value.envelope(),
            value.counter(),
            value.accepted(),
            value.denied(),
            value.ceiling(),
            value.event_code(),
            registry,
        ),
    }
}

pub(super) fn record(
    out: &mut impl Write,
    operation: &str,
    point: &str,
    status: &str,
    active: &Account,
    terminal_live_27: Option<bool>,
) -> io::Result<()> {
    label(operation)?;
    label(point)?;
    label(status)?;
    use master_graph_types::composition::CounterId;
    let spent = [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
        CounterId::Candidates,
    ]
    .map(|counter| active.spent(counter));
    write!(
        out,
        "SOURCE ACCOUNT {{\"schema\":\"LOOM-NATIVE-ACCOUNT-1\",\"fact\":\"observed\",\"operation\":\"{operation}\",\"point\":\"{point}\",\"status\":\"{status}\",\"spent_order\":[\"W\",\"R\",\"C\",\"O\",\"H\",\"A\",\"L\",\"Q\"],\"spent\":{spent:?},\"live_peak\":{},\"refusal\":",
        active.live_peak(),
    )?;
    refusal(out, active.refusal(), active.event_registry())?;
    match terminal_live_27 {
        None => writeln!(out, ",\"terminal_live_27\":null}}"),
        Some(value) => writeln!(
            out,
            ",\"terminal_live_27\":{{\"fact\":\"assertion-derived\",\"value\":{value}}}}}"
        ),
    }
}

pub(super) fn opening_refusal(out: &mut impl Write, value: Refusal) -> io::Result<()> {
    write!(
        out,
        "SOURCE ACCOUNT {{\"schema\":\"LOOM-NATIVE-ACCOUNT-1\",\"fact\":\"observed\",\"operation\":\"account_open\",\"point\":\"after_call\",\"status\":\"error\",\"spent\":null,\"live_peak\":null,\"unavailable\":\"account_not_open\",\"refusal\":"
    )?;
    refusal(out, Some(value), &EVENT_REGISTRY_ID)?;
    writeln!(out, ",\"terminal_live_27\":null}}")
}

/// SOURCE: Apply only after owned results have been disposed. Preserve the native/IO first error.
pub(super) fn finish(
    result: Result<(), Box<dyn std::error::Error>>,
    report: io::Result<()>,
) -> Result<(), Box<dyn std::error::Error>> {
    match result {
        Err(first) => Err(first),
        Ok(()) => Ok(report?),
    }
}

pub(super) fn terminal(
    out: &mut impl Write,
    active: &Account,
    result: Result<(), Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let released = active.live() == 27;
    let cleanup = if released {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "terminal native live is not27",
        ))
    };
    let result = finish(result, cleanup);
    let report = record(
        out,
        "terminal",
        "after_cleanup",
        if result.is_ok() { "ok" } else { "error" },
        active,
        Some(released),
    );
    finish(result, report)
}
