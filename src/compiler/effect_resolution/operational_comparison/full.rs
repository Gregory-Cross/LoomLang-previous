//! Migration-only exact operational records. No projection feeds a source identity.
//! Records charge temporary storage before allocation, relocation and eventual
//! release. Expressions use a flat work stack and preserve constructor/child order.
use super::*;
use crate::compiler::effect_audit::{
    OperationalSccFingerprint, OrderedFailureExpr, ResourceObservation, ResourceObservationExpr,
    SemanticEffectExpr, SemanticEffectIdentity, Totality,
};
use std::cmp::Ordering;
pub(crate) mod requirements;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Channel {
    Definitions,
    Calls,
    Scc,
    Effects,
    OrderedFailures,
    Resources,
    Totality,
    Completeness,
    CallableEquations,
    ControlEquations,
    Membership,
    Endpoints,
    Applicability,
    FinalDisposition,
    Dependencies,
}
impl Channel {
    pub const ALL: [Self; 15] = [
        Self::Definitions,
        Self::Calls,
        Self::Scc,
        Self::Effects,
        Self::OrderedFailures,
        Self::Resources,
        Self::Totality,
        Self::Completeness,
        Self::CallableEquations,
        Self::ControlEquations,
        Self::Membership,
        Self::Endpoints,
        Self::Applicability,
        Self::FinalDisposition,
        Self::Dependencies,
    ];
}

/// Records quota also bounds temporary owned bytes, including work-stack slots.
/// A growth charges new allocation + eventual release and old-content relocation.
/// The old allocation's eventual release was charged when that allocation arose.
pub(crate) fn reserve<T>(items: &mut Vec<T>, extra: usize, m: &mut Meter) -> Result<()> {
    let next = items.len().checked_add(extra).ok_or(Error::Overflow)?;
    if next > items.capacity() {
        // Geometric capacity avoids copying the complete prefix at every
        // small field. Charge all requested spare storage and its cleanup.
        let capacity = items
            .capacity()
            .checked_mul(2)
            .ok_or(Error::Overflow)?
            .max(next);
        let bytes = capacity
            .checked_mul(2)
            .and_then(|n| n.checked_add(items.len()))
            .and_then(|n| n.checked_mul(size_of::<T>()))
            .ok_or(Error::Overflow)?;
        m.charge(Resource::Records, bytes)?;
        items
            .try_reserve_exact(capacity.checked_sub(items.len()).ok_or(Error::Overflow)?)
            .map_err(|_| Error::Missing("comparison allocation"))?;
    }
    Ok(())
}
pub(crate) fn push<T>(items: &mut Vec<T>, value: T, m: &mut Meter) -> Result<()> {
    reserve(items, 1, m)?;
    m.charge(Resource::Records, size_of::<T>())?;
    items.push(value);
    Ok(())
}
pub(crate) fn cmp(a: &[u8], b: &[u8], m: &mut Meter) -> Result<Ordering> {
    m.charge(
        Resource::ComparedBytes,
        a.len().checked_add(b.len()).ok_or(Error::Overflow)?,
    )?;
    Ok(a.cmp(b))
}

/// Checked reader for local occurrence descriptors, never for opaque identities.
/// All bytes are borrowed and charged before access; callers check semantic joins.
pub(crate) struct Cursor<'a> {
    remaining: &'a [u8],
}
impl<'a> Cursor<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { remaining: bytes }
    }
    pub fn take(&mut self, n: usize, m: &mut Meter) -> Result<&'a [u8]> {
        m.charge(Resource::SourceBytes, n)?;
        if n > self.remaining.len() {
            return Err(Error::Missing("truncated occurrence descriptor"));
        }
        let (head, tail) = self.remaining.split_at(n);
        self.remaining = tail;
        Ok(head)
    }
    pub fn byte(&mut self, m: &mut Meter) -> Result<u8> {
        Ok(self.take(1, m)?[0])
    }
    pub fn u32(&mut self, m: &mut Meter) -> Result<u32> {
        Ok(u32::from_le_bytes(
            self.take(4, m)?.try_into().map_err(|_| Error::Overflow)?,
        ))
    }
    pub fn count(&mut self, m: &mut Meter) -> Result<usize> {
        let value = u64::from_le_bytes(self.take(8, m)?.try_into().map_err(|_| Error::Overflow)?);
        usize::try_from(value).map_err(|_| Error::Overflow)
    }
    pub fn framed(&mut self, m: &mut Meter) -> Result<&'a [u8]> {
        let n = self.count(m)?;
        self.take(n, m)
    }
    pub fn path(&mut self, m: &mut Meter) -> Result<(usize, &'a [u8])> {
        let n = self.count(m)?;
        Ok((n, self.take(n.checked_mul(2).ok_or(Error::Overflow)?, m)?))
    }
    pub fn empty(&self) -> bool {
        self.remaining.is_empty()
    }
    pub fn end(self, m: &mut Meter) -> Result<()> {
        m.read::<usize>()?;
        if self.empty() {
            Ok(())
        } else {
            Err(Error::Missing("trailing occurrence descriptor"))
        }
    }
}

#[derive(Default, Debug)]
pub(crate) struct Encoder {
    data: Vec<u8>,
}
impl Encoder {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.data
    }
    pub fn raw(&mut self, bytes: &[u8], m: &mut Meter) -> Result<()> {
        m.charge(Resource::SourceBytes, bytes.len())?;
        reserve(&mut self.data, bytes.len(), m)?;
        m.charge(Resource::Records, bytes.len())?;
        self.data.extend_from_slice(bytes);
        Ok(())
    }
    pub fn tag(&mut self, tag: u8, m: &mut Meter) -> Result<()> {
        self.raw(&[tag], m)
    }
    pub fn bool(&mut self, b: bool, m: &mut Meter) -> Result<()> {
        self.tag(u8::from(b), m)
    }
    pub fn u64(&mut self, n: u64, m: &mut Meter) -> Result<()> {
        self.raw(&n.to_le_bytes(), m)
    }
    pub fn count(&mut self, n: usize, m: &mut Meter) -> Result<()> {
        self.u64(u64::try_from(n).map_err(|_| Error::Overflow)?, m)
    }
    pub fn bytes(&mut self, bytes: &[u8], m: &mut Meter) -> Result<()> {
        self.count(bytes.len(), m)?;
        self.raw(bytes, m)
    }
    /// `bytes` of the concatenation of `parts`: the same charges, in the same
    /// order, without first copying the parts into one temporary buffer.
    pub fn bytes_parts(&mut self, parts: &[&[u8]], m: &mut Meter) -> Result<()> {
        let len = parts.iter().try_fold(0usize, |total, part| {
            total.checked_add(part.len()).ok_or(Error::Overflow)
        })?;
        self.count(len, m)?;
        m.charge(Resource::SourceBytes, len)?;
        reserve(&mut self.data, len, m)?;
        m.charge(Resource::Records, len)?;
        for part in parts {
            self.data.extend_from_slice(part);
        }
        Ok(())
    }
    pub fn path(&mut self, path: &[u16], m: &mut Meter) -> Result<()> {
        self.count(path.len(), m)?;
        for &part in path {
            m.read::<u16>()?;
            self.raw(&part.to_le_bytes(), m)?;
        }
        Ok(())
    }
}
/// Common semantic coordinate: complete stable V5 owner, structural path, role.
/// 0 callable; 1 OptionMap; 2 VectorMap; 3 Iterate; 4 structural occurrence.
pub(crate) fn coordinate(owner: &[u8], path: &[u16], role: u8, m: &mut Meter) -> Result<Encoder> {
    let mut out = Encoder::new();
    out.bytes(owner, m)?;
    out.path(path, m)?;
    out.tag(role, m)?;
    Ok(out)
}

pub(crate) struct Correspondence<'a> {
    pairs: Vec<Definition<'a>>,
}
impl<'a> Correspondence<'a> {
    pub fn from_v5(source: &'a impl Source, m: &mut Meter) -> Result<Self> {
        let n = definitions(source, true, m)?;
        let mut pairs = Vec::new();
        for i in 0..n {
            let d = source.definition(i, m)?;
            push(&mut pairs, d, m)?;
        }
        Ok(Self { pairs })
    }
    pub fn owner(&self, historical: &[u8], m: &mut Meter) -> Result<&'a [u8]> {
        for p in &self.pairs {
            m.charge(Resource::Lookups, 1)?;
            m.read::<Definition<'_>>()?;
            if m.bytes_equal(historical, p.historical)? {
                return p.stable_owner.ok_or(Error::Missing("stable owner"));
            }
        }
        Err(Error::DifferentUniverse("historical owner association"))
    }
}

pub(crate) fn failure_tag(case: RecoverableFailureIdentity) -> u8 {
    match case {
        RecoverableFailureIdentity::IntegerOverflow => 1,
        RecoverableFailureIdentity::IntegerDivisionByZero => 2,
        RecoverableFailureIdentity::InvalidBounds => 3,
        RecoverableFailureIdentity::AllocationFailure => 4,
    }
}
pub(crate) fn totality(value: Totality, out: &mut Encoder, m: &mut Meter) -> Result<()> {
    m.read::<Totality>()?;
    out.tag(
        match value {
            Totality::ProvenTotal => 1,
            Totality::StatusPartial => 2,
            Totality::GeneralRecursive => 3,
            Totality::Unknown => 4,
        },
        m,
    )
}
enum Expr<'a> {
    Effects(&'a SemanticEffectExpr),
    Failures(&'a OrderedFailureExpr),
    Resources(&'a ResourceObservationExpr),
}
fn expression(
    value: Expr<'_>,
    out: &mut Encoder,
    m: &mut Meter,
    mut scc: impl FnMut(OperationalSccFingerprint, &mut Encoder, &mut Meter) -> Result<()>,
) -> Result<()> {
    let mut pending = Vec::new();
    push(&mut pending, value, m)?;
    while !pending.is_empty() {
        m.charge(Resource::Records, size_of::<Expr<'_>>())?;
        let value = pending
            .pop()
            .ok_or(Error::Missing("expression work item"))?;
        match value {
            Expr::Effects(v) => {
                m.read::<SemanticEffectExpr>()?;
                match v {
                    SemanticEffectExpr::Empty => out.tag(0, m)?,
                    SemanticEffectExpr::Event(e) => {
                        out.tag(1, m)?;
                        out.tag(
                            match e {
                                SemanticEffectIdentity::StandardOutputWrite => 1,
                                SemanticEffectIdentity::StandardErrorWrite => 2,
                                SemanticEffectIdentity::ExternalInputRead => 3,
                                SemanticEffectIdentity::ExternalStateMutation => 4,
                            },
                            m,
                        )?;
                    }
                    SemanticEffectExpr::Seq(xs) | SemanticEffectExpr::Choice(xs) => {
                        out.tag(
                            if matches!(v, SemanticEffectExpr::Seq(_)) {
                                3
                            } else {
                                4
                            },
                            m,
                        )?;
                        out.count(xs.len(), m)?;
                        for x in xs.iter().rev() {
                            push(&mut pending, Expr::Effects(x), m)?;
                        }
                    }
                    SemanticEffectExpr::Repeat(x) => {
                        out.tag(5, m)?;
                        push(&mut pending, Expr::Effects(x), m)?;
                    }
                    SemanticEffectExpr::RecursiveScc { scc: f, body } => {
                        out.tag(6, m)?;
                        scc(*f, out, m)?;
                        push(&mut pending, Expr::Effects(body), m)?;
                    }
                    SemanticEffectExpr::UnknownOrdered => out.tag(7, m)?,
                }
            }
            Expr::Failures(v) => {
                m.read::<OrderedFailureExpr>()?;
                match v {
                    OrderedFailureExpr::Empty => out.tag(0, m)?,
                    OrderedFailureExpr::Case(case) => {
                        out.tag(1, m)?;
                        out.tag(failure_tag(*case), m)?;
                    }
                    OrderedFailureExpr::PrioritizedCases(xs) => {
                        out.tag(2, m)?;
                        out.count(xs.len(), m)?;
                        for &x in xs.iter() {
                            m.read::<RecoverableFailureIdentity>()?;
                            out.tag(failure_tag(x), m)?;
                        }
                    }
                    OrderedFailureExpr::Seq(xs) | OrderedFailureExpr::Choice(xs) => {
                        out.tag(
                            if matches!(v, OrderedFailureExpr::Seq(_)) {
                                3
                            } else {
                                4
                            },
                            m,
                        )?;
                        out.count(xs.len(), m)?;
                        for x in xs.iter().rev() {
                            push(&mut pending, Expr::Failures(x), m)?;
                        }
                    }
                    OrderedFailureExpr::Repeat(x) => {
                        out.tag(5, m)?;
                        push(&mut pending, Expr::Failures(x), m)?;
                    }
                    OrderedFailureExpr::RecursiveScc { scc: f, body } => {
                        out.tag(6, m)?;
                        scc(*f, out, m)?;
                        push(&mut pending, Expr::Failures(body), m)?;
                    }
                    OrderedFailureExpr::UnknownOrdered => out.tag(7, m)?,
                }
            }
            Expr::Resources(v) => {
                m.read::<ResourceObservationExpr>()?;
                match v {
                    ResourceObservationExpr::Empty => out.tag(0, m)?,
                    ResourceObservationExpr::Observe(o) => {
                        out.tag(1, m)?;
                        match o {
                            ResourceObservation::CallableEnvironmentConstruction {
                                capture_count,
                            } => {
                                out.tag(1, m)?;
                                out.u64(u64::from(*capture_count), m)?;
                            }
                            ResourceObservation::VectorDestinationAllocationAttempt => {
                                out.tag(2, m)?
                            }
                            ResourceObservation::AllocationFailure => out.tag(3, m)?,
                            ResourceObservation::ResultPublication => out.tag(4, m)?,
                            ResourceObservation::InitializedPrefixRollback => out.tag(5, m)?,
                        }
                    }
                    ResourceObservationExpr::Seq(xs) | ResourceObservationExpr::Choice(xs) => {
                        out.tag(
                            if matches!(v, ResourceObservationExpr::Seq(_)) {
                                3
                            } else {
                                4
                            },
                            m,
                        )?;
                        out.count(xs.len(), m)?;
                        for x in xs.iter().rev() {
                            push(&mut pending, Expr::Resources(x), m)?;
                        }
                    }
                    ResourceObservationExpr::Repeat(x) => {
                        out.tag(5, m)?;
                        push(&mut pending, Expr::Resources(x), m)?;
                    }
                    ResourceObservationExpr::RecursiveScc { scc: f, body } => {
                        out.tag(6, m)?;
                        scc(*f, out, m)?;
                        push(&mut pending, Expr::Resources(body), m)?;
                    }
                    ResourceObservationExpr::UnknownOrdered => out.tag(7, m)?,
                }
            }
        }
    }
    Ok(())
}
pub(crate) fn effects(
    v: &SemanticEffectExpr,
    out: &mut Encoder,
    m: &mut Meter,
    scc: impl FnMut(OperationalSccFingerprint, &mut Encoder, &mut Meter) -> Result<()>,
) -> Result<()> {
    expression(Expr::Effects(v), out, m, scc)
}
pub(crate) fn failures(
    v: &OrderedFailureExpr,
    out: &mut Encoder,
    m: &mut Meter,
    scc: impl FnMut(OperationalSccFingerprint, &mut Encoder, &mut Meter) -> Result<()>,
) -> Result<()> {
    expression(Expr::Failures(v), out, m, scc)
}
pub(crate) fn resources(
    v: &ResourceObservationExpr,
    out: &mut Encoder,
    m: &mut Meter,
    scc: impl FnMut(OperationalSccFingerprint, &mut Encoder, &mut Meter) -> Result<()>,
) -> Result<()> {
    expression(Expr::Resources(v), out, m, scc)
}

#[derive(Debug)]
pub(crate) struct Record {
    pub channel: Channel,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}
#[derive(Debug)]
pub(crate) struct Gap {
    pub channel: Channel,
    pub reason: &'static str,
    pub key: Vec<u8>,
}
#[derive(Default, Debug)]
pub(crate) struct Projection {
    pub records: Vec<Record>,
    /// Raw retained requirement populations, before cross-representation closure.
    /// Diagnostic only: these never become canonical comparison operands.
    pub native_requirements: Vec<Record>,
    pub gaps: Vec<Gap>,
    covered: [bool; 15],
}
impl Projection {
    pub fn add_native_completeness(
        &mut self,
        key: Encoder,
        value: Encoder,
        m: &mut Meter,
    ) -> Result<()> {
        push(
            &mut self.native_requirements,
            Record {
                channel: Channel::Completeness,
                key: key.into_bytes(),
                value: value.into_bytes(),
            },
            m,
        )
    }
    pub fn add_native_requirement(
        &mut self,
        key: Encoder,
        value: Encoder,
        m: &mut Meter,
    ) -> Result<()> {
        push(
            &mut self.native_requirements,
            Record {
                channel: Channel::Dependencies,
                key: key.into_bytes(),
                value: value.into_bytes(),
            },
            m,
        )
    }
    pub fn new() -> Self {
        Self::default()
    }
    /// Call only after the adapter has traversed the entire retained population,
    /// including validating genuinely empty sections against its checked profile.
    pub fn complete(&mut self, c: Channel) {
        self.covered[c as usize] = true;
    }
    /// An inspected operand without an established exact cross-version semantic
    /// coordinate is retained as a coverage gap. Never manufacture equality by
    /// omitting it or copying another route's answer. Gaps preclude equivalence.
    pub fn gap(
        &mut self,
        c: Channel,
        reason: &'static str,
        key: Encoder,
        m: &mut Meter,
    ) -> Result<()> {
        push(
            &mut self.gaps,
            Gap {
                channel: c,
                reason,
                key: key.into_bytes(),
            },
            m,
        )
    }
    pub fn add(&mut self, c: Channel, key: Encoder, value: Encoder, m: &mut Meter) -> Result<()> {
        push(
            &mut self.records,
            Record {
                channel: c,
                key: key.into_bytes(),
                value: value.into_bytes(),
            },
            m,
        )
    }
    pub fn sort(&mut self, m: &mut Meter) -> Result<()> {
        for i in 1..self.records.len() {
            let mut j = i;
            while j > 0 {
                m.read::<Record>()?;
                m.read::<Record>()?;
                let a = &self.records[j - 1];
                let b = &self.records[j];
                m.charge(Resource::ComparedBytes, 2)?;
                let order = match a.channel.cmp(&b.channel) {
                    Ordering::Equal => cmp(&a.key, &b.key, m)?,
                    o => o,
                };
                match order {
                    Ordering::Less => break,
                    Ordering::Equal => return Err(Error::Duplicate("operational record")),
                    Ordering::Greater => {
                        m.charge(Resource::Records, 2 * size_of::<Record>())?;
                        self.records.swap(j - 1, j);
                        j -= 1;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn canonical(&self, m: &mut Meter) -> Result<Encoder> {
        let mut out = Encoder::new();
        out.bytes(b"LOOM_I3D_OPERATIONAL_PROJECTION_V1", m)?;
        for channel in Channel::ALL {
            m.read::<bool>()?;
            if !self.covered[channel as usize] {
                return Err(Error::Missing("unexamined operational channel"));
            }
            out.tag(channel as u8, m)?;
            let mut count = 0usize;
            for row in &self.records {
                m.read::<Record>()?;
                if row.channel == channel {
                    count = count.checked_add(1).ok_or(Error::Overflow)?;
                }
            }
            out.count(count, m)?;
            for row in &self.records {
                m.read::<Record>()?;
                if row.channel == channel {
                    out.bytes(&row.key, m)?;
                    out.bytes(&row.value, m)?;
                }
            }
        }
        Ok(out)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FullDifference {
    pub channel: Channel,
    pub left: Option<usize>,
    pub right: Option<usize>,
}
#[derive(Debug)]
pub(crate) struct FullReport {
    pub counts: [[usize; 15]; 2],
    pub differences: [usize; 15],
    pub first: Option<FullDifference>,
    pub canonical_equal: bool,
    pub gaps: [usize; 2],
    pub equivalent: bool,
}
pub(crate) fn compare(a: &mut Projection, b: &mut Projection, m: &mut Meter) -> Result<FullReport> {
    a.sort(m)?;
    b.sort(m)?;
    let ab = a.canonical(m)?;
    let bb = b.canonical(m)?;
    let mut out = FullReport {
        counts: [[0; 15]; 2],
        differences: [0; 15],
        first: None,
        canonical_equal: false,
        gaps: [a.gaps.len(), b.gaps.len()],
        equivalent: false,
    };
    for (side, source) in [a.records.as_slice(), b.records.as_slice()]
        .into_iter()
        .enumerate()
    {
        for row in source {
            m.read::<Record>()?;
            let n = &mut out.counts[side][row.channel as usize];
            *n = n.checked_add(1).ok_or(Error::Overflow)?;
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < a.records.len() || j < b.records.len() {
        m.read::<Option<&Record>>()?;
        m.read::<Option<&Record>>()?;
        let l = a.records.get(i);
        let r = b.records.get(j);
        let order = match (l, r) {
            (Some(l), Some(r)) => {
                m.charge(Resource::ComparedBytes, 2)?;
                match l.channel.cmp(&r.channel) {
                    Ordering::Equal => cmp(&l.key, &r.key, m)?,
                    o => o,
                }
            }
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => break,
        };
        let difference = match order {
            Ordering::Less => Some(FullDifference {
                channel: l.unwrap().channel,
                left: Some(i),
                right: None,
            }),
            Ordering::Greater => Some(FullDifference {
                channel: r.unwrap().channel,
                left: None,
                right: Some(j),
            }),
            Ordering::Equal => {
                if m.bytes_equal(&l.unwrap().value, &r.unwrap().value)? {
                    None
                } else {
                    Some(FullDifference {
                        channel: l.unwrap().channel,
                        left: Some(i),
                        right: Some(j),
                    })
                }
            }
        };
        if let Some(d) = difference {
            let n = &mut out.differences[d.channel as usize];
            *n = n.checked_add(1).ok_or(Error::Overflow)?;
            if out.first.is_none() {
                out.first = Some(d);
            }
        }
        if order != Ordering::Greater {
            i += 1;
        }
        if order != Ordering::Less {
            j += 1;
        }
    }
    out.canonical_equal = m.bytes_equal(ab.as_slice(), bb.as_slice())?;
    if out.canonical_equal != out.first.is_none() {
        return Err(Error::Missing("operational comparison census"));
    }
    out.equivalent = out.canonical_equal && out.gaps == [0, 0];
    Ok(out)
}

#[cfg(test)]
mod tests;
