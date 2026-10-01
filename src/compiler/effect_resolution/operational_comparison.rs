//! Migration-only I3-D operational comparison.
//! The retained membership component and full record comparison remain separate.
//! A matching membership projection is NOT a completed equivalence result.
//! Views borrow finalized owners; comparison never reconstructs their semantics.

use super::super::effect_audit::RecoverableFailureIdentity;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resource {
    SourceBytes,
    Records,
    Lookups,
    ComparedBytes,
}
impl Resource {
    fn index(self) -> usize {
        self as usize
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Limits {
    pub channels: [u64; 4],
    pub aggregate: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            channels: [134_217_728, 8_388_608, 8_388_608, 268_435_456],
            aggregate: 536_870_912,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    Overflow,
    Interrupted(Resource),
    AggregateInterrupted,
    Missing(&'static str),
    Duplicate(&'static str),
    DifferentSource,
    DifferentUniverse(&'static str),
    InvalidCases,
}
pub(crate) type Result<T> = std::result::Result<T, Error>;
#[derive(Debug)]
pub(crate) struct Meter {
    limits: Limits,
    pub used: [u64; 4],
    pub aggregate: u64,
}
impl Meter {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            used: [0; 4],
            aggregate: 0,
        }
    }
    pub fn charge(&mut self, resource: Resource, amount: usize) -> Result<()> {
        let n = u64::try_from(amount).map_err(|_| Error::Overflow)?;
        let i = resource.index();
        let next = self.used[i].checked_add(n).ok_or(Error::Overflow)?;
        let total = self.aggregate.checked_add(n).ok_or(Error::Overflow)?;
        if next > self.limits.channels[i] {
            return Err(Error::Interrupted(resource));
        }
        if total > self.limits.aggregate {
            return Err(Error::AggregateInterrupted);
        }
        self.used[i] = next;
        self.aggregate = total;
        Ok(())
    }
    pub fn read<T>(&mut self) -> Result<()> {
        self.charge(Resource::SourceBytes, size_of::<T>())
    }
    pub fn bytes_equal(&mut self, a: &[u8], b: &[u8]) -> Result<bool> {
        let n = a.len().checked_add(b.len()).ok_or(Error::Overflow)?;
        self.charge(Resource::ComparedBytes, n)?;
        Ok(a == b)
    }
    fn paths_equal(&mut self, a: &[u16], b: &[u16]) -> Result<bool> {
        let n = a
            .len()
            .checked_add(b.len())
            .and_then(|n| n.checked_mul(size_of::<u16>()))
            .ok_or(Error::Overflow)?;
        self.charge(Resource::ComparedBytes, n)?;
        Ok(a == b)
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Definition<'a> {
    pub historical: &'a [u8],
    // Present on V5. Retained exact stable owner, not an ordinal or name.
    pub stable_owner: Option<&'a [u8]>,
}
#[derive(Clone, Copy)]
pub(crate) enum Cases<'a> {
    V4(&'a [RecoverableFailureIdentity]),
    V5(&'a [u8]),
}
#[derive(Clone, Copy)]
pub(crate) struct Vertex<'a> {
    pub definition: &'a [u8],
    pub path: &'a [u16],
    // 0 callable; 1 OptionMap; 2 VectorMap; 3 Iterate.
    pub role: u8,
    pub cases: Cases<'a>,
    pub unknown: bool,
}
pub(crate) trait Source {
    // This is a migration bridge only; it never enters V5 semantic identity.
    fn historical_topology<'a>(&'a self, meter: &mut Meter) -> Result<&'a [u8]>;
    fn definition_count(&self, meter: &mut Meter) -> Result<usize>;
    fn definition<'a>(&'a self, i: usize, meter: &mut Meter) -> Result<Definition<'a>>;
    fn vertex_count(&self, meter: &mut Meter) -> Result<usize>;
    fn vertex<'a>(&'a self, i: usize, meter: &mut Meter) -> Result<Vertex<'a>>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Membership {
    pub known: u8,
    pub unknown: bool,
}
fn membership(m: &mut Meter, v: Vertex<'_>) -> Result<Membership> {
    let mut bits = 0u8;
    let mut last = 0u8;
    let count = match v.cases {
        Cases::V4(xs) => xs.len(),
        Cases::V5(xs) => xs.len(),
    };
    for i in 0..count {
        let tag = match v.cases {
            Cases::V4(xs) => {
                m.read::<RecoverableFailureIdentity>()?;
                match xs[i] {
                    RecoverableFailureIdentity::IntegerOverflow => 1,
                    RecoverableFailureIdentity::IntegerDivisionByZero => 2,
                    RecoverableFailureIdentity::InvalidBounds => 3,
                    RecoverableFailureIdentity::AllocationFailure => 4,
                }
            }
            Cases::V5(xs) => {
                m.read::<u8>()?;
                xs[i]
            }
        };
        if tag <= last || tag > 4 {
            return Err(Error::InvalidCases);
        }
        bits |= 1 << (tag - 1);
        last = tag;
    }
    m.read::<bool>()?;
    Ok(Membership {
        known: bits,
        unknown: v.unknown,
    })
}
fn same_key(m: &mut Meter, a: Vertex<'_>, b: Vertex<'_>) -> Result<bool> {
    m.charge(Resource::ComparedBytes, 2 * size_of::<u8>())?;
    Ok(a.role == b.role
        && m.bytes_equal(a.definition, b.definition)?
        && m.paths_equal(a.path, b.path)?)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Difference {
    pub v4_vertex: usize,
    pub v5_vertex: usize,
    pub v4: Membership,
    pub v5: Membership,
}
#[derive(Debug)]
pub(crate) struct Report {
    pub callables: usize,
    pub controls: usize,
    pub differences: usize,
    pub first: Option<Difference>,
    pub compared_pairs: usize,
}
fn definitions(source: &impl Source, v5: bool, meter: &mut Meter) -> Result<usize> {
    let n = source.definition_count(meter)?;
    for i in 0..n {
        meter.charge(Resource::Records, 1)?;
        let a = source.definition(i, meter)?;
        if a.historical.is_empty() || (v5 && a.stable_owner.is_none_or(|x| x.is_empty())) {
            return Err(Error::Missing("definition identity"));
        }
        for j in 0..i {
            meter.charge(Resource::Lookups, 1)?;
            let b = source.definition(j, meter)?;
            if meter.bytes_equal(a.historical, b.historical)? {
                return Err(Error::Duplicate("historical definition"));
            }
            if v5 && meter.bytes_equal(a.stable_owner.unwrap(), b.stable_owner.unwrap())? {
                return Err(Error::Duplicate("stable V5 owner"));
            }
        }
    }
    Ok(n)
}
fn validate_vertices(source: &impl Source, definitions: usize, meter: &mut Meter) -> Result<usize> {
    let n = source.vertex_count(meter)?;
    let mut callables = 0usize;
    for i in 0..n {
        meter.charge(Resource::Records, 1)?;
        let a = source.vertex(i, meter)?;
        if a.role > 3 || (a.role == 0 && !a.path.is_empty()) {
            return Err(Error::Missing("vertex role/path"));
        }
        if a.role == 0 {
            callables = callables.checked_add(1).ok_or(Error::Overflow)?;
        }
        let mut owner = false;
        for d in 0..definitions {
            meter.charge(Resource::Lookups, 1)?;
            let definition = source.definition(d, meter)?;
            if meter.bytes_equal(a.definition, definition.historical)? {
                owner = true;
                break;
            }
        }
        if !owner {
            return Err(Error::Missing("vertex owner"));
        }
        for j in 0..i {
            meter.charge(Resource::Lookups, 1)?;
            let b = source.vertex(j, meter)?;
            if same_key(meter, a, b)? {
                return Err(Error::Duplicate("vertex coordinate"));
            }
        }
    }
    if callables != definitions {
        return Err(Error::DifferentUniverse("callable definitions"));
    }
    Ok(n)
}
/// Complete correspondence for this channel, not an intersection comparison.
/// Even all-pair agreement cannot construct an I3-D equivalence certificate.
pub(crate) fn compare_failure_membership(
    v4: &impl Source,
    v5: &impl Source,
    meter: &mut Meter,
) -> Result<Report> {
    let a = v4.historical_topology(meter)?;
    let b = v5.historical_topology(meter)?;
    if !meter.bytes_equal(a, b)? {
        return Err(Error::DifferentSource);
    }
    let n4 = definitions(v4, false, meter)?;
    let n5 = definitions(v5, true, meter)?;
    if n4 != n5 {
        return Err(Error::DifferentUniverse("definitions"));
    }
    for i in 0..n4 {
        let a = v4.definition(i, meter)?;
        let mut found = false;
        for j in 0..n5 {
            meter.charge(Resource::Lookups, 1)?;
            let b = v5.definition(j, meter)?;
            if meter.bytes_equal(a.historical, b.historical)? {
                found = true;
                break;
            }
        }
        if !found {
            return Err(Error::DifferentUniverse("definition correspondence"));
        }
    }
    let c4 = validate_vertices(v4, n4, meter)?;
    let c5 = validate_vertices(v5, n5, meter)?;
    if c4 != c5 {
        return Err(Error::DifferentUniverse("vertices"));
    }
    let mut report = Report {
        callables: n4,
        controls: c4.checked_sub(n4).ok_or(Error::Overflow)?,
        differences: 0,
        first: None,
        compared_pairs: 0,
    };
    for i in 0..c4 {
        let a = v4.vertex(i, meter)?;
        let mut found = None;
        for j in 0..c5 {
            meter.charge(Resource::Lookups, 1)?;
            let b = v5.vertex(j, meter)?;
            if same_key(meter, a, b)? {
                found = Some((j, b));
                break;
            }
        }
        let (j, b) = found.ok_or(Error::DifferentUniverse("vertex correspondence"))?;
        let left = membership(meter, a)?;
        let right = membership(meter, b)?;
        // Two complete two-field memberships, authorized before comparison.
        meter.charge(
            Resource::ComparedBytes,
            2 * (size_of::<u8>() + size_of::<bool>()),
        )?;
        if left != right {
            report.differences = report.differences.checked_add(1).ok_or(Error::Overflow)?;
            if report.first.is_none() {
                report.first = Some(Difference {
                    v4_vertex: i,
                    v5_vertex: j,
                    v4: left,
                    v5: right,
                });
            }
        }
        report.compared_pairs = report
            .compared_pairs
            .checked_add(1)
            .ok_or(Error::Overflow)?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests;

pub(crate) mod full;
