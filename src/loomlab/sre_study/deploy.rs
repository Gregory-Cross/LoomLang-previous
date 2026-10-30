//! PROPOSED: Closed G09-02 cost channel over the registered G08 producer.
//! The caller starts its enclosing clock before admission/fallback and keeps it
//! through serialization. Audit reports never enter the numeric byte channel.
use super::{features, raw, registry};
use crate::loomlab::sre_search_work::{Clock, DeploymentDeadline, StopSignal};
use serde::Deserialize;

pub const INPUT_SCHEMA: &str = "sre-g09-costs-n-and-matrix-v1";
pub const OUTPUT_SCHEMA: &str = "sre-g09-numeric64-json-array-v1";
// A compact n20 matrix with 7-digit primary costs fits below 3300 bytes.
// 4096 is a transport representation bound, not a new study size/cost limit.
pub const MAX_INPUT_BYTES: usize = 4096;
pub const REGISTERED_SCHEMA: [u8; 32] = [
    0xdf, 0x81, 0x13, 0xec, 0xe3, 0x3f, 0xf0, 0xde, 0xa8, 0x5a, 0x66, 0x47, 0x2d, 0x70, 0xed, 0x23,
    0x5e, 0x05, 0xa5, 0xb8, 0x60, 0x1b, 0xa9, 0xff, 0xd6, 0xa3, 0x80, 0x83, 0xb2, 0x23, 0x52, 0x75,
];

/// No caller-supplied availability/public tag or named numeric producer exists.
/// Derive rejects unknown and duplicate fields, including escaped aliases.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CostWire {
    n: usize,
    costs: Vec<Vec<u64>>,
}

#[derive(Debug)]
pub enum Failure {
    Schema,
    Cost(raw::Error),
    Catalog,
    Shape,
    Status,
    NonFinite,
    Allocation,
    Enclosing(StopSignal),
    Producer(features::FeatureFailure),
}
impl Failure {
    pub fn action(&self) -> features::Action {
        match self {
            Self::Allocation | Self::Cost(raw::Error::Allocation) | Self::Enclosing(_) => {
                features::Action::RecordUnavailable
            }
            Self::Producer(f) => f.action,
            _ => features::Action::GlobalStop,
        }
    }
}

/// Only a numeric payload; no generic Serialize, arbitrary-field constructor,
/// row ID, routing token, status, timing, label or lineage storage.
#[derive(Debug)]
pub struct NumericOutput {
    bytes: Vec<u8>,
}
impl NumericOutput {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

fn decode(bytes: &[u8]) -> Result<raw::StudyCosts, Failure> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(Failure::Schema);
    }
    let first = bytes
        .iter()
        .copied()
        .find(|&byte| !matches!(byte, b' ' | b'\t' | b'\r' | b'\n'));
    if first != Some(b'{') {
        return Err(Failure::Schema);
    }
    // Deserialize directly, not through Value, which would lose duplicate keys.
    let wire: CostWire = serde_json::from_slice(bytes).map_err(|_| Failure::Schema)?;
    if wire.n != wire.costs.len() {
        return Err(Failure::Shape);
    }
    raw::StudyCosts::primary(&wire.costs).map_err(Failure::Cost)
}

fn catalog() -> Result<(), Failure> {
    if registry::REGISTRY_SHA256
        != "02f4c30042afd84f349de72e6283575c36bf114cac2cc6500bf93aa6f765c509"
        || registry::PROTOCOL_SHA256
            != "e7502f0a3ac3b736677fe2105cacb41b3e6e24d25a8c8655a34ac4be7214f9dc"
        || features::schema_digest().map_err(|_| Failure::Catalog)? != REGISTERED_SCHEMA
    {
        return Err(Failure::Catalog);
    }
    Ok(())
}

fn available(report: &features::FeatureReport) -> Result<[bool; 4], Failure> {
    use features::{Cause, GroupStatus};
    if report.version != features::VERSION
        || report.registry_version != registry::SCHEMA_VERSION
        || report.registry_sha256 != registry::REGISTRY_SHA256
        || report.protocol_sha256 != registry::PROTOCOL_SHA256
        || report.raw_numeric_version != raw::NUMERIC_VERSION
        || report.reached_numeric_version != super::reached::NUMERIC_VERSION
        || !report.cleanup_complete
        || report.identity.map(|i| i.schema) != Some(REGISTERED_SCHEMA)
    {
        return Err(Failure::Catalog);
    }
    let mut present = [false; 4];
    for (i, (g, receipt)) in features::ORDER.iter().zip(&report.groups).enumerate() {
        if *g != receipt.group || receipt.identity != report.identity {
            return Err(Failure::Catalog);
        }
        present[i] = match receipt.status {
            GroupStatus::Complete => true,
            GroupStatus::Missing(Cause::Allocation | Cause::Limit | Cause::FeatureCeiling)
            | GroupStatus::Unstarted(Cause::FeatureCeiling) => false,
            // Deadline/cancellation cannot publish successful records. Stopped,
            // integrity errors and unfinished required work are not missingness.
            _ => return Err(Failure::Status),
        };
    }
    Ok(present)
}

fn validate_row(values: &[Option<f64>], present: [bool; 4]) -> Result<(), Failure> {
    if values.len() != 64 {
        return Err(Failure::Shape);
    }
    // Claimed-success numerical corruption is never demoted to group missing.
    if values.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Failure::NonFinite);
    }
    for c in registry::COLUMNS {
        if matches!(c.group, registry::Group::Raw | registry::Group::Reached)
            && values[c.index].is_none()
        {
            return Err(Failure::Shape);
        }
    }
    for (i, g) in features::ORDER.iter().enumerate() {
        if g.columns().any(|col| values[col].is_some() != present[i])
            || values[g.missing_column()] != Some(if present[i] { 0.0 } else { 1.0 })
        {
            return Err(Failure::Shape);
        }
    }
    Ok(())
}

fn encode_rows(
    n: usize,
    rows: &[&[Option<f64>]],
    present: [bool; 4],
) -> Result<NumericOutput, Failure> {
    if !raw::STUDY_SIZES.contains(&n) || rows.len() != n * (n - 1) / 2 {
        return Err(Failure::Shape);
    }
    for row in rows {
        validate_row(row, present)?;
    }
    // 32 bytes per finite JSON float/null plus delimiter is conservative for the
    // locked serde_json formatter. Reserve before writing any publishable bytes.
    let bound = 3 + rows.len() * (3 + 64 * 33);
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(bound)
        .map_err(|_| Failure::Allocation)?;
    serde_json::to_writer(&mut bytes, rows).map_err(|_| Failure::Shape)?;
    bytes.push(b'\n');
    if bytes.len() > bound {
        return Err(Failure::Shape);
    }
    Ok(NumericOutput { bytes })
}

fn encode(table: &features::FeatureTable) -> Result<NumericOutput, Failure> {
    let n = table.raw().costs().n();
    let present = available(table.report())?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(table.rows().len())
        .map_err(|_| Failure::Allocation)?;
    let mut source = table.rows().iter();
    for u in 0..n {
        for v in u + 1..n {
            let row = source.next().ok_or(Failure::Shape)?;
            if row.endpoints() != [u, v] {
                return Err(Failure::Shape);
            }
            rows.push(row.values().as_slice());
        }
    }
    if source.next().is_some() {
        return Err(Failure::Shape);
    }
    encode_rows(n, &rows, present)
}

fn timely(clock: &mut impl Clock) -> Result<(), Failure> {
    match clock.stop() {
        None => Ok(()),
        Some(stop) => Err(Failure::Enclosing(stop)),
    }
}

/// Closed deployment entry. Costs are already scrambled by the separate
/// custodian; this function neither authenticates that custody nor reconstructs
/// labels. The audit tuple member must stay outside every model feature input.
/// F remains the sole numerical producer; no alternate callbacks or field maps.
pub fn produce(
    input: &[u8],
    enclosing: &mut DeploymentDeadline,
) -> Result<(NumericOutput, features::FeatureReport), Failure> {
    produce_with_clock(input, enclosing)
}

// Production accepts only the existing opaque deployment deadline. Arbitrary
// Clock implementations are private qualification seams, never public inputs.
fn produce_with_clock(
    input: &[u8],
    enclosing: &mut impl Clock,
) -> Result<(NumericOutput, features::FeatureReport), Failure> {
    // Structural/integrity refusal precedes local deadline recovery.
    let costs = decode(input)?;
    catalog()?;
    timely(enclosing)?;
    let table = features::FeatureTable::build(costs, enclosing).map_err(Failure::Producer)?;
    let numeric = encode(&table)?;
    let report = table.report().clone();
    drop(table);
    // Serialization and retirement remain inside the caller's enclosing clock.
    timely(enclosing)?;
    Ok((numeric, report))
}

#[cfg(test)]
#[path = "tests/deploy.rs"]
mod tests;
