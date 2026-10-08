//! Source-independent EA-4-C byte grammar and resource limits.
//! The owners supply checked source views and metered sinks. This module
//! neither acquires source authority nor publishes a compiler typestate.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Resource {
    OriginProofRecords,
    AdmissionProofRecords,
    FinalRecords,
    FinalRecordCanonicalBytes,
    EvidenceManifestCanonicalBytes,
    DefinitionBehaviorBindings,
    ProgramIdentityCanonicalBytes,
    ReadinessReconstructionWork,
    IndependentReconstructionWork,
    AggregateWork,
    WholeEa4AggregateWork,
}

impl Resource {
    pub(crate) const ALL: [Self; 11] = [
        Self::OriginProofRecords,
        Self::AdmissionProofRecords,
        Self::FinalRecords,
        Self::FinalRecordCanonicalBytes,
        Self::EvidenceManifestCanonicalBytes,
        Self::DefinitionBehaviorBindings,
        Self::ProgramIdentityCanonicalBytes,
        Self::ReadinessReconstructionWork,
        Self::IndependentReconstructionWork,
        Self::AggregateWork,
        Self::WholeEa4AggregateWork,
    ];

    pub(crate) const fn index(self) -> usize {
        match self {
            Self::OriginProofRecords => 0,
            Self::AdmissionProofRecords => 1,
            Self::FinalRecords => 2,
            Self::FinalRecordCanonicalBytes => 3,
            Self::EvidenceManifestCanonicalBytes => 4,
            Self::DefinitionBehaviorBindings => 5,
            Self::ProgramIdentityCanonicalBytes => 6,
            Self::ReadinessReconstructionWork => 7,
            Self::IndependentReconstructionWork => 8,
            Self::AggregateWork => 9,
            Self::WholeEa4AggregateWork => 10,
        }
    }
}

pub(crate) const WHOLE_EA4_AGGREGATE_LIMIT: usize = 971_767_808;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Budgets {
    pub(crate) limits: [usize; 11],
}

impl Default for Budgets {
    fn default() -> Self {
        Self {
            limits: [
                262_144,
                262_144,
                262_144,
                128 * 1024 * 1024,
                128 * 1024 * 1024,
                262_144,
                173_801_472,
                8_388_608,
                299_433_984,
                598_933_504,
                WHOLE_EA4_AGGREGATE_LIMIT,
            ],
        }
    }
}

impl Budgets {
    pub(crate) fn limit(self, resource: Resource) -> usize {
        self.limits[resource.index()]
    }

    #[cfg(test)]
    pub(crate) fn with_limit(mut self, resource: Resource, limit: usize) -> Self {
        self.limits[resource.index()] = limit;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WholeTotalError {
    Overflow,
    Exceeded { attempted: usize },
}

pub(crate) fn checked_whole_total(
    a: usize,
    b: usize,
    c: usize,
    limit: usize,
) -> Result<usize, WholeTotalError> {
    #[cfg(test)]
    let _g2_span =
        crate::compiler::backend_regression::cap_attrib::span("native-v4:whole-total-guard", 0);
    #[cfg(test)]
    let _g2_whole = crate::compiler::backend_regression::cap_attrib::meter(2);
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::cap(
            _g2_whole,
            2,
            Resource::WholeEa4AggregateWork as usize,
            &Resource::WholeEa4AggregateWork,
            limit,
        );
        if a.checked_add(b).and_then(|ab| ab.checked_add(c)).is_none() {
            crate::compiler::backend_regression::cap_attrib::deny_unknown(
                _g2_whole,
                &Resource::WholeEa4AggregateWork,
                limit,
                &WholeTotalError::Overflow,
            );
        }
    }
    let total = a
        .checked_add(b)
        .and_then(|ab| ab.checked_add(c))
        .ok_or(WholeTotalError::Overflow)?;
    if total > limit {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::deny(
                _g2_whole,
                "whole-total",
                &Resource::WholeEa4AggregateWork,
                0,
                total,
                Some(total),
                limit,
                None,
                None,
                &WholeTotalError::Exceeded { attempted: total },
            );
        }
        return Err(WholeTotalError::Exceeded { attempted: total });
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::accepted(
            _g2_whole,
            Resource::WholeEa4AggregateWork as usize,
            total,
        );
    }
    Ok(total)
}

/// A sink may charge reads, copies, and output writes in `source`. A sizing
/// pass uses `SizeSink`; the owning adapter performs the guarded write pass.
pub(crate) trait Sink {
    type Error;
    fn visit(&mut self, _records: usize) -> Result<(), Self::Error> {
        Ok(())
    }
    fn raw(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
    fn source(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.raw(bytes)
    }
    fn length(&mut self, n: usize) -> Result<(), Self::Error>;
    fn framed(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.length(bytes.len())?;
        self.source(bytes)
    }
    fn u16(&mut self, n: u16) -> Result<(), Self::Error> {
        self.raw(&n.to_le_bytes())
    }
    fn u32(&mut self, n: u32) -> Result<(), Self::Error> {
        self.raw(&n.to_le_bytes())
    }
    fn count(&mut self, n: usize) -> Result<(), Self::Error> {
        self.length(n)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum DomainForm {
    Framed,
    Raw,
}

#[derive(Clone, Copy)]
pub(crate) struct Header<'a> {
    pub(crate) domain: &'a [u8],
    pub(crate) version: u16,
    pub(crate) form: DomainForm,
}

fn header<S: Sink>(sink: &mut S, h: Header<'_>) -> Result<(), S::Error> {
    match h.form {
        DomainForm::Framed => sink.framed(h.domain)?,
        DomainForm::Raw => sink.source(h.domain)?,
    }
    sink.u16(h.version)
}

pub(crate) struct Binding<'a> {
    pub(crate) definition: &'a [u8],
    pub(crate) component: &'a [u8],
    pub(crate) entry: u32,
    pub(crate) behavior: &'a [u8],
}

pub(crate) fn encode_binding<S: Sink>(
    sink: &mut S,
    h: Header<'_>,
    binding: Binding<'_>,
) -> Result<(), S::Error> {
    header(sink, h)?;
    sink.visit(1)?;
    sink.framed(binding.definition)?;
    sink.visit(1)?;
    sink.framed(binding.component)?;
    sink.visit(1)?;
    sink.u32(binding.entry)?;
    sink.visit(1)?;
    sink.framed(binding.behavior)
}

#[derive(Clone, Copy)]
pub(crate) enum ManifestSection {
    Dispositions,
    FinalRecords,
    MaximalUnknown,
    UnusedDeclarations,
    Components,
    Behaviors,
}

impl ManifestSection {
    const ORDER: [Self; 6] = [
        Self::Dispositions,
        Self::FinalRecords,
        Self::MaximalUnknown,
        Self::UnusedDeclarations,
        Self::Components,
        Self::Behaviors,
    ];
}

pub(crate) trait ManifestSource {
    type Error;
    fn authority_count(&self) -> Result<usize, Self::Error>;
    fn authority(&self, index: usize) -> Result<&[u8], Self::Error>;
    fn count(&self, section: ManifestSection) -> Result<usize, Self::Error>;
    fn item(&self, section: ManifestSection, index: usize) -> Result<&[u8], Self::Error>;
    fn proof_count(&self, index: usize) -> Result<usize, Self::Error>;
}

pub(crate) fn encode_manifest<M: ManifestSource, S: Sink<Error = M::Error>>(
    sink: &mut S,
    h: Header<'_>,
    source: &M,
) -> Result<(), M::Error> {
    header(sink, h)?;
    sink.visit(1)?;
    for index in 0..source.authority_count()? {
        sink.visit(1)?;
        sink.framed(source.authority(index)?)?;
    }
    for section in ManifestSection::ORDER {
        sink.visit(1)?;
        let count = source.count(section)?;
        sink.count(count)?;
        for index in 0..count {
            sink.visit(1)?;
            sink.framed(source.item(section, index)?)?;
        }
    }
    for index in 0..4 {
        sink.visit(1)?;
        sink.count(source.proof_count(index)?)?;
    }
    Ok(())
}

pub(crate) trait ProgramSource {
    type Error;
    fn authority_count(&self) -> Result<usize, Self::Error>;
    fn authority(&self, index: usize) -> Result<&[u8], Self::Error>;
    fn component_count(&self) -> Result<usize, Self::Error>;
    fn component(&self, index: usize) -> Result<&[u8], Self::Error>;
    fn binding_count(&self) -> Result<usize, Self::Error>;
    fn binding(&self, index: usize) -> Result<&[u8], Self::Error>;
    fn evidence(&self) -> Result<&[u8], Self::Error>;
    fn emit_binding<S: Sink<Error = Self::Error>>(
        &self,
        index: usize,
        sink: &mut S,
    ) -> Result<(), Self::Error> {
        sink.framed(self.binding(index)?)
    }
    fn emit_evidence<S: Sink<Error = Self::Error>>(&self, sink: &mut S) -> Result<(), Self::Error> {
        sink.framed(self.evidence()?)
    }
}

pub(crate) fn encode_program<P: ProgramSource, S: Sink<Error = P::Error>>(
    sink: &mut S,
    h: Header<'_>,
    source: &P,
) -> Result<(), P::Error> {
    header(sink, h)?;
    sink.visit(1)?;
    for index in 0..source.authority_count()? {
        sink.visit(1)?;
        sink.framed(source.authority(index)?)?;
    }
    sink.visit(1)?;
    let component_count = source.component_count()?;
    sink.count(component_count)?;
    for index in 0..component_count {
        sink.visit(1)?;
        sink.framed(source.component(index)?)?;
    }
    sink.visit(1)?;
    let binding_count = source.binding_count()?;
    sink.count(binding_count)?;
    for index in 0..binding_count {
        sink.visit(1)?;
        source.emit_binding(index, sink)?;
    }
    sink.visit(1)?;
    source.emit_evidence(sink)
}

pub(crate) struct SizeSink<E, V> {
    size: usize,
    overflow: fn() -> E,
    visit: V,
}

impl<E, V> SizeSink<E, V> {
    pub(crate) fn new(overflow: fn() -> E, visit: V) -> Self {
        Self {
            size: 0,
            overflow,
            visit,
        }
    }
    pub(crate) fn size(&self) -> usize {
        self.size
    }
    fn add(&mut self, n: usize) -> Result<(), E> {
        self.size = self.size.checked_add(n).ok_or_else(self.overflow)?;
        Ok(())
    }
}

impl<E, V: FnMut(usize) -> Result<(), E>> Sink for SizeSink<E, V> {
    type Error = E;
    fn visit(&mut self, records: usize) -> Result<(), Self::Error> {
        (self.visit)(records)
    }
    fn raw(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        self.add(bytes.len())
    }
    fn source(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        (self.visit)(bytes.len())?;
        self.add(bytes.len())
    }
    fn length(&mut self, n: usize) -> Result<(), Self::Error> {
        u64::try_from(n).map_err(|_| (self.overflow)())?;
        self.add(8)
    }
}
