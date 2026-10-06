//! Private V5 final validation. The only success edge retains the complete B
//! owner. This artifact has no production consumer or raw-parts constructor.
use super::*;
use crate::compiler::effect_resolution::publication_rules as rules;
use rules::{Budgets as CBudgets, Resource as CResource, Sink};

const MANIFEST: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_EVIDENCE_MANIFEST\0V1";
const BINDING: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_DEFINITION_BINDING\0V1";
const PROGRAM: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_FINAL_PROGRAM\0V1";

#[derive(Debug)]
pub(super) struct Budget {
    limits: CBudgets,
    counts: [[usize; 11]; 2],
    // C total (including both entry validations), final C independent subtotal.
    work: [u64; 2],
    // C's A- and B-entry independent subtotals, already included in work[0].
    entry_work: [u64; 2],
}
impl Budget {
    fn new(limits: CBudgets) -> Result<Self> {
        if limits
            .limits
            .iter()
            .zip(CBudgets::default().limits)
            .any(|(a, b)| *a > b)
        {
            return Err(Error::Policy);
        }
        Ok(Self {
            limits,
            counts: [[0; 11]; 2],
            work: [0; 2],
            entry_work: [0; 2],
        })
    }
    fn charge(&mut self, s: &Scope, resource: CResource, amount: usize) -> Result<()> {
        let lane = usize::from(s.lane == Lane::I);
        let mut next = self.counts[lane];
        let mut add = |r: CResource, n: usize| -> Result<()> {
            let value = next[r.index()].checked_add(n).ok_or(Error::Overflow)?;
            let limit = self.limits.limit(r);
            if value > limit {
                return Err(Error::PublicationLimit { resource: r, limit });
            }
            next[r.index()] = value;
            Ok(())
        };
        add(resource, amount)?;
        if lane == 1
            && resource != CResource::IndependentReconstructionWork
            && resource != CResource::AggregateWork
        {
            add(CResource::IndependentReconstructionWork, amount)?;
        }
        if resource != CResource::AggregateWork {
            add(CResource::AggregateWork, amount)?;
        }
        // Canonical-byte populations authorize output size; the actual
        // encoder visits records and Owned::append charges byte READ/WRITE.
        // A copied byte is not another consumed semantic record.
        if !matches!(
            resource,
            CResource::FinalRecordCanonicalBytes
                | CResource::EvidenceManifestCanonicalBytes
                | CResource::ProgramIdentityCanonicalBytes
        ) {
            s.charge(VISIT, amount)?;
        }
        self.counts[lane] = next;
        Ok(())
    }
}

#[derive(Debug)]
struct Binding {
    source_vertex: usize,
    component: u32,
    ordinal: u32,
    identity: records::Identity,
}
#[derive(Debug)]
struct Core {
    final_records: Owned<records::Identity>,
    // Only this scalar ordering view is sorted; B's coordinate table is kept.
    component_order: Owned<usize>,
    bindings: Owned<Binding>,
    evidence: records::Identity,
    program: records::Identity,
}
#[derive(Debug)]
struct Readiness {
    counts: [usize; 12],
    work: [u64; 4], // A, B, C, whole EA-4; included subtotals never added again.
}
pub(in super::super::super::super::super::super::super) struct Finalized {
    predecessor: super::Session,
    core: Core,
    readiness: Readiness,
}
impl std::fmt::Debug for Finalized {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivateFinalizedV5")
            .field("definitions", &self.core.bindings.len())
            .finish_non_exhaustive()
    }
}
pub(in super::super::super::super::super::super::super) struct Failure {
    pub predecessor: super::Session,
    pub error: Error,
}
impl std::fmt::Debug for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivateEa4cFailure")
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}
impl Finalized {
    pub fn into_behavior(self) -> super::Session {
        self.predecessor
    }
    pub fn program_identity(&self) -> &[u8] {
        &self.core.program.bytes
    }
    pub fn evidence_manifest(&self) -> &[u8] {
        &self.core.evidence.bytes
    }
}

fn header(domain: &[u8]) -> rules::Header<'_> {
    rules::Header {
        domain,
        version: 1,
        form: rules::DomainForm::Raw,
    }
}
// The sizing pass reads lengths/records; it does not inspect byte contents.
// The write pass's Owned::append reserves complete reads and writes.
struct Encoding<'a> {
    scope: &'a Scope,
    bytes: Option<Owned<u8>>,
    length: usize,
}
impl Sink for Encoding<'_> {
    type Error = Error;
    fn visit(&mut self, n: usize) -> Result<()> {
        self.scope.charge(
            READ,
            n.checked_mul(size_of::<usize>()).ok_or(Error::Overflow)?,
        )?;
        self.scope.charge(VISIT, n)
    }
    fn raw(&mut self, bytes: &[u8]) -> Result<()> {
        self.length = self
            .length
            .checked_add(bytes.len())
            .ok_or(Error::Overflow)?;
        if let Some(out) = &mut self.bytes {
            out.append(bytes)?;
        }
        Ok(())
    }
    fn source(&mut self, bytes: &[u8]) -> Result<()> {
        self.scope.charge(READ, size_of::<&[u8]>())?;
        self.raw(bytes)
    }
    fn length(&mut self, n: usize) -> Result<()> {
        self.raw(&u64::try_from(n).map_err(|_| Error::Overflow)?.to_le_bytes())
    }
}
fn encode(
    s: &Scope,
    budget: &mut Budget,
    domain: &'static [u8],
    resource: CResource,
    byte_quota: bool,
    emit: impl Fn(&mut Encoding<'_>) -> Result<()>,
) -> Result<records::Identity> {
    let mut sizing = Encoding {
        scope: s,
        bytes: None,
        length: 0,
    };
    emit(&mut sizing)?;
    budget.charge(s, resource, if byte_quota { sizing.length } else { 1 })?;
    let mut writer = Encoding {
        scope: s,
        bytes: Some(Owned::with_capacity(s, sizing.length)?),
        length: 0,
    };
    emit(&mut writer)?;
    same_scalar(s, &sizing.length, &writer.length)?;
    let bytes = writer.bytes.unwrap();
    s.charge(
        READ,
        domain
            .len()
            .checked_add(bytes.len())
            .ok_or(Error::Overflow)?,
    )?;
    let digest = stable_digest(domain, &bytes);
    Ok(records::Identity {
        domain,
        bytes,
        digest,
    })
}

/// The retained I3-A source binding S4 of one EA-4-A session. S4 frames P,
/// which frames complete X. One borrow, no copy and no charge; the tuple field
/// is private here, so PUBC cannot wrap an arbitrary identity.
mod binding {
    use super::records::Identity;
    type ASession = super::super::super::Session;

    #[derive(Clone, Copy)]
    pub(super) struct SourceBinding<'a>(&'a Identity);
    impl<'a> SourceBinding<'a> {
        pub(super) fn of(a: &'a ASession) -> Self {
            Self(
                &a.predecessor
                    .predecessor
                    .predecessor
                    .preparation
                    .inputs
                    .predecessor
                    .source_binding,
            )
        }
        pub(super) fn bytes(self) -> &'a [u8] {
            &self.0.bytes
        }
    }
}

struct View<'a> {
    scope: &'a Scope,
    a: &'a super::super::Session,
    source_binding: binding::SourceBinding<'a>,
    projection: &'a projection::Projection,
    completed: &'a kernel::Completion<Store>,
}
impl<'a> View<'a> {
    /// The only constructor: `source_binding` is derived from the same `a`
    /// and is never a separately supplied parameter.
    fn new(
        scope: &'a Scope,
        a: &'a super::super::Session,
        projection: &'a projection::Projection,
        completed: &'a kernel::Completion<Store>,
    ) -> Self {
        Self {
            scope,
            a,
            source_binding: binding::SourceBinding::of(a),
            projection,
            completed,
        }
    }
}
/// K4-U2, test builds only: both Views of one finalization take another
/// session's S4 through the same private constructor; `None` returns them
/// unchanged. Nothing else in either View changes.
#[cfg(test)]
fn with_source_binding<'v>(
    mut authoritative: View<'v>,
    mut fresh: View<'v>,
    foreign: Option<&'v super::super::Session>,
) -> (View<'v>, View<'v>) {
    if let Some(other) = foreign {
        authoritative.source_binding = binding::SourceBinding::of(other);
        fresh.source_binding = binding::SourceBinding::of(other);
    }
    (authoritative, fresh)
}
impl View<'_> {
    fn endpoint(&self) -> &Endpoint {
        &self.a.predecessor
    }
    fn source(&self) -> Result<&[u8]> {
        read::<records::Identity>(self.scope)?;
        Ok(self.source_binding.bytes())
    }
    fn bounds(&self) -> Result<&[u8]> {
        read::<records::Identity>(self.scope)?;
        Ok(&self
            .endpoint()
            .predecessor
            .predecessor
            .preparation
            .bounds
            .bytes)
    }
    fn definition(&self, index: usize) -> Result<&[u8]> {
        self.projection.definition_identity(self.scope, index)
    }
    fn component(&self, index: usize) -> Result<&kernel::Component<Store>> {
        read::<kernel::Component<Store>>(self.scope)?;
        self.completed
            .components
            .get(index)
            .ok_or(Error::Malformed("EA-4-C component coordinate"))
    }
}
struct ManifestView<'a, 'b> {
    view: &'a View<'b>,
    records: &'a [records::Identity],
}
impl rules::ManifestSource for ManifestView<'_, '_> {
    type Error = Error;
    fn authority_count(&self) -> Result<usize> {
        Ok(8)
    }
    fn authority(&self, i: usize) -> Result<&[u8]> {
        let v = self.view;
        Ok(match i {
            0 => v.source()?,
            1 => {
                read::<Owned<u8>>(v.scope)?;
                &v.endpoint().overlay.profile
            }
            2 => {
                read::<records::Identity>(v.scope)?;
                &v.endpoint().identity.bytes
            }
            3 => v.bounds()?,
            4 => {
                read::<records::Identity>(v.scope)?;
                &v.a.core.registry.bytes
            }
            5 => {
                read::<Owned<u8>>(v.scope)?;
                &v.completed.schema
            }
            6 => {
                read::<records::Identity>(v.scope)?;
                &v.a.core.inventory.bytes
            }
            7 => {
                read::<records::Identity>(v.scope)?;
                v.a.identity.domain
            }
            _ => return Err(Error::Malformed("EA-4-C manifest authority")),
        })
    }
    fn count(&self, section: rules::ManifestSection) -> Result<usize> {
        use rules::ManifestSection::*;
        Ok(match section {
            Dispositions | UnusedDeclarations => 0,
            FinalRecords => self.records.len(),
            MaximalUnknown => self.view.a.core.maximal_unknown.len(),
            Components => self.view.completed.components.len(),
            Behaviors => self.view.completed.definitions.len(),
        })
    }
    fn item(&self, section: rules::ManifestSection, i: usize) -> Result<&[u8]> {
        use rules::ManifestSection::*;
        let absent = Error::Malformed("EA-4-C manifest record");
        Ok(match section {
            FinalRecords => {
                read::<records::Identity>(self.view.scope)?;
                &self.records.get(i).ok_or(absent)?.bytes
            }
            MaximalUnknown => {
                read::<records::Identity>(self.view.scope)?;
                &self.view.a.core.maximal_unknown.get(i).ok_or(absent)?.bytes
            }
            Components => &self.view.component(i)?.identity,
            Behaviors => {
                read::<kernel::Definition<Store>>(self.view.scope)?;
                &self
                    .view
                    .completed
                    .definitions
                    .get(i)
                    .ok_or(absent)?
                    .behavior_identity
            }
            Dispositions | UnusedDeclarations => return Err(absent),
        })
    }

    fn proof_count(&self, i: usize) -> Result<usize> {
        if i >= 4 {
            return Err(Error::Malformed("EA-4-C proof census"));
        }
        Ok(0)
    }
}
struct ProgramView<'a, 'b> {
    view: &'a View<'b>,
    order: &'a [usize],
    bindings: &'a [Binding],
    evidence: &'a records::Identity,
}
impl rules::ProgramSource for ProgramView<'_, '_> {
    type Error = Error;
    fn authority_count(&self) -> Result<usize> {
        Ok(3)
    }
    fn authority(&self, i: usize) -> Result<&[u8]> {
        Ok(match i {
            0 => self.view.source()?,
            1 => {
                read::<Owned<u8>>(self.view.scope)?;
                &self.view.endpoint().overlay.profile
            }
            2 => {
                read::<Owned<u8>>(self.view.scope)?;
                &self.view.completed.schema
            }
            _ => return Err(Error::Malformed("EA-4-C program authority")),
        })
    }
    fn component_count(&self) -> Result<usize> {
        Ok(self.order.len())
    }
    fn component(&self, i: usize) -> Result<&[u8]> {
        read::<usize>(self.view.scope)?;
        let index = *self
            .order
            .get(i)
            .ok_or(Error::Malformed("EA-4-C component order"))?;
        Ok(&self.view.component(index)?.identity)
    }
    fn binding_count(&self) -> Result<usize> {
        Ok(self.bindings.len())
    }
    fn binding(&self, i: usize) -> Result<&[u8]> {
        read::<Binding>(self.view.scope)?;
        Ok(&self
            .bindings
            .get(i)
            .ok_or(Error::Malformed("EA-4-C binding index"))?
            .identity
            .bytes)
    }
    fn evidence(&self) -> Result<&[u8]> {
        read::<records::Identity>(self.view.scope)?;
        Ok(&self.evidence.bytes)
    }
}

// A complete-byte comparison sink owns no copy of the reconstructed identity.
// Every emitted chunk is compared before the cursor advances, and finish
// rejects a missing suffix. The same canonical encoders drive both sinks.
struct CompareSink<'a> {
    scope: &'a Scope,
    expected: &'a [u8],
    cursor: usize,
}
impl Sink for CompareSink<'_> {
    type Error = Error;
    fn visit(&mut self, n: usize) -> Result<()> {
        self.scope.charge(
            READ,
            n.checked_mul(size_of::<usize>()).ok_or(Error::Overflow)?,
        )?;
        self.scope.charge(VISIT, n)
    }
    fn raw(&mut self, bytes: &[u8]) -> Result<()> {
        read::<CompareSink<'_>>(self.scope)?;
        let end = self
            .cursor
            .checked_add(bytes.len())
            .ok_or(Error::Overflow)?;
        if end > self.expected.len() {
            return Err(Error::Malformed("EA-4-C encoded identity length"));
        }
        self.scope.equal(
            bytes,
            &self.expected[self.cursor..end],
            "EA-4-C encoded identity",
        )?;
        self.cursor = end;
        Ok(())
    }
    fn source(&mut self, bytes: &[u8]) -> Result<()> {
        self.scope.charge(READ, size_of::<&[u8]>())?;
        self.raw(bytes)
    }
    fn length(&mut self, n: usize) -> Result<()> {
        self.raw(&u64::try_from(n).map_err(|_| Error::Overflow)?.to_le_bytes())
    }
}
impl CompareSink<'_> {
    fn finish(&self) -> Result<()> {
        read::<CompareSink<'_>>(self.scope)?;
        same_scalar(self.scope, &self.cursor, &self.expected.len())
    }
}
fn compare_identity(
    s: &Scope,
    domain: &'static [u8],
    actual: &records::Identity,
    emit: impl FnOnce(&mut CompareSink<'_>) -> Result<()>,
) -> Result<()> {
    read::<records::Identity>(s)?;
    s.equal(domain, actual.domain, "EA-4-C identity domain")?;
    let mut out = CompareSink {
        scope: s,
        expected: &actual.bytes,
        cursor: 0,
    };
    emit(&mut out)?;
    out.finish()?;
    s.charge(
        READ,
        domain
            .len()
            .checked_add(actual.bytes.len())
            .ok_or(Error::Overflow)?,
    )?;
    same_scalar(s, &stable_digest(domain, &actual.bytes), &actual.digest)
}

// Independent scalar ordering is derived from B's actual components and
// definitions; neither retained C ordering nor its cached coordinate table is
// an input to this construction.
fn scalar_orders(s: &Scope, v: &View<'_>, reverse: bool) -> Result<(Owned<usize>, Owned<usize>)> {
    read::<kernel::Completion<Store>>(s)?;
    let mut components = Owned::with_capacity(s, v.completed.components.len())?;
    for pos in 0..v.completed.components.len() {
        components.push(if reverse {
            v.completed.components.len() - 1 - pos
        } else {
            pos
        })?;
    }
    record_sort(s, &mut components, |a, b| {
        read::<usize>(s)?;
        read::<usize>(s)?;
        s.compare(&v.component(*a)?.identity, &v.component(*b)?.identity)
    })?;
    for pair in components.windows(2) {
        read::<usize>(s)?;
        read::<usize>(s)?;
        if s.compare(
            &v.component(pair[0])?.identity,
            &v.component(pair[1])?.identity,
        )? != Ordering::Less
        {
            return Err(Error::Malformed("EA-4-C duplicate component"));
        }
    }
    let mut definitions = Owned::with_capacity(s, v.completed.definitions.len())?;
    for pos in 0..v.completed.definitions.len() {
        definitions.push(if reverse {
            v.completed.definitions.len() - 1 - pos
        } else {
            pos
        })?;
    }
    record_sort(s, &mut definitions, |a, b| {
        read::<usize>(s)?;
        read::<usize>(s)?;
        read::<kernel::Definition<Store>>(s)?;
        read::<kernel::Definition<Store>>(s)?;
        let x = usize::try_from(v.completed.definitions[*a].source_vertex)
            .map_err(|_| Error::Overflow)?;
        let y = usize::try_from(v.completed.definitions[*b].source_vertex)
            .map_err(|_| Error::Overflow)?;
        s.compare(v.definition(x)?, v.definition(y)?)
    })?;
    for pair in definitions.windows(2) {
        read::<usize>(s)?;
        read::<usize>(s)?;
        read::<kernel::Definition<Store>>(s)?;
        read::<kernel::Definition<Store>>(s)?;
        let x = usize::try_from(v.completed.definitions[pair[0]].source_vertex)
            .map_err(|_| Error::Overflow)?;
        let y = usize::try_from(v.completed.definitions[pair[1]].source_vertex)
            .map_err(|_| Error::Overflow)?;
        if s.compare(v.definition(x)?, v.definition(y)?)? != Ordering::Less {
            return Err(Error::Malformed("EA-4-C duplicate definition"));
        }
    }
    Ok((components, definitions))
}

fn fresh_binding<S: Sink<Error = Error>>(
    s: &Scope,
    v: &View<'_>,
    index: usize,
    out: &mut S,
) -> Result<()> {
    read::<kernel::Definition<Store>>(s)?;
    let def = v
        .completed
        .definitions
        .get(index)
        .ok_or(Error::Malformed("EA-4-C binding index"))?;
    let vertex = usize::try_from(def.source_vertex).map_err(|_| Error::Overflow)?;
    let definition = v.definition(vertex)?;
    read::<kernel::Component<Store>>(s)?;
    let component = v
        .completed
        .components
        .get(def.entry.component as usize)
        .ok_or(Error::Malformed("EA-4-C component coordinate"))?;
    read::<kernel::Member<Store>>(s)?;
    let member = component
        .members
        .get(def.entry.ordinal as usize)
        .ok_or(Error::Malformed("EA-4-C member coordinate"))?;
    read::<kernel::Entry>(s)?;
    let routed = v
        .completed
        .entry_by_source_vertex
        .get(vertex)
        .ok_or(Error::Malformed("EA-4-C binding routing"))?;
    same_scalar(s, &member.source_vertex, &def.source_vertex)?;
    same_scalar(s, &member.ordinal, &def.entry.ordinal)?;
    same_scalar(s, &routed.component, &def.entry.component)?;
    same_scalar(s, &routed.ordinal, &def.entry.ordinal)?;
    rules::encode_binding(
        out,
        header(BINDING),
        rules::Binding {
            definition,
            component: &component.identity,
            entry: def.entry.ordinal,
            behavior: &def.behavior_identity,
        },
    )
}

struct FreshProgramView<'a, 'b> {
    view: &'a View<'b>,
    order: &'a [usize],
    definitions: &'a [usize],
}
impl rules::ProgramSource for FreshProgramView<'_, '_> {
    type Error = Error;
    fn authority_count(&self) -> Result<usize> {
        Ok(3)
    }
    fn authority(&self, i: usize) -> Result<&[u8]> {
        Ok(match i {
            0 => self.view.source()?,
            1 => {
                read::<Owned<u8>>(self.view.scope)?;
                &self.view.endpoint().overlay.profile
            }
            2 => {
                read::<Owned<u8>>(self.view.scope)?;
                &self.view.completed.schema
            }
            _ => return Err(Error::Malformed("EA-4-C program authority")),
        })
    }
    fn component_count(&self) -> Result<usize> {
        Ok(self.order.len())
    }
    fn component(&self, i: usize) -> Result<&[u8]> {
        read::<usize>(self.view.scope)?;
        let index = *self
            .order
            .get(i)
            .ok_or(Error::Malformed("EA-4-C component order"))?;
        Ok(&self.view.component(index)?.identity)
    }
    fn binding_count(&self) -> Result<usize> {
        Ok(self.definitions.len())
    }
    fn binding(&self, _i: usize) -> Result<&[u8]> {
        Err(Error::Policy)
    }
    fn evidence(&self) -> Result<&[u8]> {
        Err(Error::Policy)
    }
    fn emit_binding<S: Sink<Error = Error>>(&self, i: usize, sink: &mut S) -> Result<()> {
        read::<usize>(self.view.scope)?;
        let index = *self
            .definitions
            .get(i)
            .ok_or(Error::Malformed("EA-4-C binding index"))?;
        let mut sizing = Encoding {
            scope: self.view.scope,
            bytes: None,
            length: 0,
        };
        fresh_binding(self.view.scope, self.view, index, &mut sizing)?;
        sink.length(sizing.length)?;
        fresh_binding(self.view.scope, self.view, index, sink)
    }
    fn emit_evidence<S: Sink<Error = Error>>(&self, sink: &mut S) -> Result<()> {
        let manifest = ManifestView {
            view: self.view,
            records: &[],
        };
        let mut sizing = Encoding {
            scope: self.view.scope,
            bytes: None,
            length: 0,
        };
        rules::encode_manifest(&mut sizing, header(MANIFEST), &manifest)?;
        sink.length(sizing.length)?;
        rules::encode_manifest(sink, header(MANIFEST), &manifest)
    }
}

fn retained_consistency(s: &Scope, v: &View<'_>, core: &Core) -> Result<()> {
    read::<Core>(s)?;
    same_scalar(s, &core.final_records.len(), &0usize)?;
    let (components, definitions) = scalar_orders(s, v, false)?;
    same_scalar(s, &core.component_order.len(), &components.len())?;
    for (actual, expected) in core.component_order.iter().zip(components.iter()) {
        same_scalar(s, actual, expected)?;
    }
    same_scalar(s, &core.bindings.len(), &definitions.len())?;
    for (binding, index) in core.bindings.iter().zip(definitions.iter()) {
        read::<Binding>(s)?;
        read::<usize>(s)?;
        read::<kernel::Definition<Store>>(s)?;
        let def = v
            .completed
            .definitions
            .get(*index)
            .ok_or(Error::Malformed("EA-4-C definition index"))?;
        let vertex = usize::try_from(def.source_vertex).map_err(|_| Error::Overflow)?;
        same_scalar(s, &binding.source_vertex, &vertex)?;
        same_scalar(s, &binding.component, &def.entry.component)?;
        same_scalar(s, &binding.ordinal, &def.entry.ordinal)?;
        compare_identity(s, BINDING, &binding.identity, |out| {
            fresh_binding(s, v, *index, out)
        })?;
    }
    let manifest = ManifestView {
        view: v,
        records: &core.final_records,
    };
    compare_identity(s, MANIFEST, &core.evidence, |out| {
        rules::encode_manifest(out, header(MANIFEST), &manifest)
    })?;
    let program = ProgramView {
        view: v,
        order: &core.component_order,
        bindings: &core.bindings,
        evidence: &core.evidence,
    };
    compare_identity(s, PROGRAM, &core.program, |out| {
        rules::encode_program(out, header(PROGRAM), &program)
    })
}

fn independent_program(s: &Scope, v: &View<'_>, core: &Core, budget: &mut Budget) -> Result<()> {
    read::<Core>(s)?;
    let (components, definitions) = scalar_orders(s, v, true)?;
    same_scalar(s, &core.component_order.len(), &components.len())?;
    for (actual, expected) in core.component_order.iter().zip(components.iter()) {
        read::<usize>(s)?;
        read::<usize>(s)?;
        same_scalar(s, actual, expected)?;
    }
    same_scalar(s, &core.bindings.len(), &definitions.len())?;
    for (binding, index) in core.bindings.iter().zip(definitions.iter()) {
        read::<Binding>(s)?;
        read::<usize>(s)?;
        read::<kernel::Definition<Store>>(s)?;
        let def = v
            .completed
            .definitions
            .get(*index)
            .ok_or(Error::Malformed("EA-4-C definition index"))?;
        let vertex = usize::try_from(def.source_vertex).map_err(|_| Error::Overflow)?;
        same_scalar(s, &binding.source_vertex, &vertex)?;
        same_scalar(s, &binding.component, &def.entry.component)?;
        same_scalar(s, &binding.ordinal, &def.entry.ordinal)?;
    }
    budget.charge(s, CResource::DefinitionBehaviorBindings, definitions.len())?;
    let manifest = ManifestView {
        view: v,
        records: &[],
    };
    let mut manifest_size = Encoding {
        scope: s,
        bytes: None,
        length: 0,
    };
    rules::encode_manifest(&mut manifest_size, header(MANIFEST), &manifest)?;
    budget.charge(
        s,
        CResource::EvidenceManifestCanonicalBytes,
        manifest_size.length,
    )?;
    let source = FreshProgramView {
        view: v,
        order: &components,
        definitions: &definitions,
    };
    let mut program_size = Encoding {
        scope: s,
        bytes: None,
        length: 0,
    };
    rules::encode_program(&mut program_size, header(PROGRAM), &source)?;
    budget.charge(
        s,
        CResource::ProgramIdentityCanonicalBytes,
        program_size.length,
    )?;
    read::<records::Identity>(s)?;
    s.equal(PROGRAM, core.program.domain, "EA-4-C program domain")?;
    let mut out = CompareSink {
        scope: s,
        expected: &core.program.bytes,
        cursor: 0,
    };
    rules::encode_program(&mut out, header(PROGRAM), &source)?;
    out.finish()
}

fn derive_core(
    s: &Scope,
    v: &View<'_>,
    budget: &mut Budget,
    reverse: bool,
    checkpoint: &mut impl FnMut(u8) -> Result<()>,
) -> Result<Core> {
    read::<kernel::Completion<Store>>(s)?;
    // A validation establishes this absence from the retained selected source.
    read::<Inputs>(s)?;
    if v.endpoint()
        .predecessor
        .predecessor
        .preparation
        .inputs
        .rejected_explicit
    {
        return Err(Error::Malformed("EA-4-C explicit-claim source"));
    }
    let final_records = Owned::new(s);
    checkpoint(2)?;
    let manifest = ManifestView {
        view: v,
        records: &final_records,
    };
    let evidence = encode(
        s,
        budget,
        MANIFEST,
        CResource::EvidenceManifestCanonicalBytes,
        true,
        |out| rules::encode_manifest(out, header(MANIFEST), &manifest),
    )?;
    checkpoint(3)?;
    let mut component_order = Owned::with_capacity(s, v.completed.components.len())?;
    for pos in 0..v.completed.components.len() {
        component_order.push(if reverse {
            v.completed.components.len() - 1 - pos
        } else {
            pos
        })?;
    }
    record_sort(s, &mut component_order, |a, b| {
        read::<usize>(s)?;
        read::<usize>(s)?;
        s.compare(&v.component(*a)?.identity, &v.component(*b)?.identity)
    })?;
    for pair in component_order.windows(2) {
        read::<usize>(s)?;
        read::<usize>(s)?;
        if s.compare(
            &v.component(pair[0])?.identity,
            &v.component(pair[1])?.identity,
        )? != Ordering::Less
        {
            return Err(Error::Malformed("EA-4-C duplicate component"));
        }
    }
    let mut bindings = Owned::with_capacity(s, v.completed.definitions.len())?;
    for pos in 0..v.completed.definitions.len() {
        read::<kernel::Definition<Store>>(s)?;
        let i = if reverse {
            v.completed.definitions.len() - 1 - pos
        } else {
            pos
        };
        let def = &v.completed.definitions[i];
        let source_vertex = usize::try_from(def.source_vertex).map_err(|_| Error::Overflow)?;
        let definition = v.definition(source_vertex)?;
        read::<kernel::Component<Store>>(s)?;
        let component = v
            .completed
            .components
            .get(def.entry.component as usize)
            .ok_or(Error::Malformed("EA-4-C component coordinate"))?;
        read::<kernel::Member<Store>>(s)?;
        let member = component
            .members
            .get(def.entry.ordinal as usize)
            .ok_or(Error::Malformed("EA-4-C member coordinate"))?;
        read::<kernel::Entry>(s)?;
        let routed = v
            .completed
            .entry_by_source_vertex
            .get(source_vertex)
            .ok_or(Error::Malformed("EA-4-C binding routing"))?;
        same_scalar(s, &member.source_vertex, &def.source_vertex)?;
        same_scalar(s, &member.ordinal, &def.entry.ordinal)?;
        same_scalar(s, &routed.component, &def.entry.component)?;
        same_scalar(s, &routed.ordinal, &def.entry.ordinal)?;
        let identity = encode(
            s,
            budget,
            BINDING,
            CResource::DefinitionBehaviorBindings,
            false,
            |out| {
                rules::encode_binding(
                    out,
                    header(BINDING),
                    rules::Binding {
                        definition,
                        component: &component.identity,
                        entry: def.entry.ordinal,
                        behavior: &def.behavior_identity,
                    },
                )
            },
        )?;
        bindings.push(Binding {
            source_vertex,
            component: def.entry.component,
            ordinal: def.entry.ordinal,
            identity,
        })?;
    }
    record_sort(s, &mut bindings, |a, b| {
        read::<Binding>(s)?;
        read::<Binding>(s)?;
        s.compare(
            v.definition(a.source_vertex)?,
            v.definition(b.source_vertex)?,
        )
    })?;
    for pair in bindings.windows(2) {
        read::<Binding>(s)?;
        read::<Binding>(s)?;
        if s.compare(
            v.definition(pair[0].source_vertex)?,
            v.definition(pair[1].source_vertex)?,
        )? != Ordering::Less
        {
            return Err(Error::Malformed("EA-4-C duplicate definition"));
        }
    }
    checkpoint(4)?;
    let input = ProgramView {
        view: v,
        order: &component_order,
        bindings: &bindings,
        evidence: &evidence,
    };
    let program = encode(
        s,
        budget,
        PROGRAM,
        CResource::ProgramIdentityCanonicalBytes,
        true,
        |out| rules::encode_program(out, header(PROGRAM), &input),
    )?;
    checkpoint(5)?;
    Ok(Core {
        final_records,
        component_order,
        bindings,
        evidence,
        program,
    })
}
fn readiness(
    s: &Scope,
    v: &View<'_>,
    final_records: usize,
    budget: &mut Budget,
) -> Result<Readiness> {
    read::<kernel::Completion<Store>>(s)?;
    read::<Owned<records::Identity>>(s)?; // maximal-unknown population metadata
    s.charge(READ, size_of::<usize>())?; // supplied final-record population
    let n = v
        .completed
        .definitions
        .len()
        .checked_add(final_records)
        .and_then(|n| n.checked_add(12))
        .ok_or(Error::Overflow)?;
    budget.charge(s, CResource::ReadinessReconstructionWork, n)?;
    s.charge(READ, 12 * size_of::<usize>())?;
    s.charge(WRITE, size_of::<Readiness>())?; // counts and initial work fields
    let counts = [
        0,
        0,
        v.a.core.maximal_unknown.len(),
        0,
        v.completed.components.len(),
        v.completed.definitions.len(),
        v.completed.definitions.len(),
        final_records,
        0,
        0,
        0,
        0,
    ];
    Ok(Readiness {
        counts,
        work: [0; 4],
    })
}

// Both inline work arrays and count[11] are filled only after every dynamic
// validation/encoding operation. This single reservation covers their actual
// reads, writes and final comparison; no metered work follows its fill.
fn reserve_readiness_seal(s: &Scope) -> Result<()> {
    let mut amounts = [0u64; 7];
    // No metered operation follows this reservation. The final whole_usage
    // call reads A/B/C spending and the whole limit after the window finishes.
    let total_inputs = 3 * size_of::<u64>() + size_of::<usize>();
    amounts[READ] = (total_inputs + 2 * size_of::<[u64; 4]>() + 2 * size_of::<usize>()) as u64;
    amounts[WRITE] = (2 * size_of::<[u64; 4]>() + 2 * size_of::<usize>()) as u64;
    amounts[COMPARE] = (2 * size_of::<[u64; 4]>() + 2 * size_of::<usize>()) as u64;
    s.atomic(amounts, 0)
}
fn fill_readiness(
    mut retained: Readiness,
    mut expected: Readiness,
    work: [u64; 4],
) -> Result<Readiness> {
    for ready in [&mut retained, &mut expected] {
        ready.work = work;
        ready.counts[11] = usize::try_from(work[3]).map_err(|_| Error::Overflow)?;
    }
    if retained.work != expected.work || retained.counts[11] != expected.counts[11] {
        return Err(Error::Malformed("EA-4-C final readiness work"));
    }
    Ok(retained)
}

fn whole_usage(prior: [u64; 2], budget: &Budget) -> Result<[u64; 4]> {
    let [a, b, c] = [prior[0], prior[1], budget.work[0]]
        .map(|x| usize::try_from(x).map_err(|_| Error::Overflow));
    let (a, b, c) = (a?, b?, c?);
    let limit = budget.limits.limit(CResource::WholeEa4AggregateWork);
    let total = rules::checked_whole_total(a, b, c, limit).map_err(|e| match e {
        rules::WholeTotalError::Overflow => Error::Overflow,
        rules::WholeTotalError::Exceeded { .. } => Error::PublicationLimit {
            resource: CResource::WholeEa4AggregateWork,
            limit,
        },
    })?;
    Ok([a as u64, b as u64, c as u64, total as u64])
}
fn remaining_total(prior: [u64; 2], budget: &Budget) -> Result<(u64, CResource)> {
    let usage = whole_usage(prior, budget)?;
    let whole = (budget.limits.limit(CResource::WholeEa4AggregateWork) as u64)
        .checked_sub(usage[3])
        .ok_or(Error::Overflow)?;
    let limit = budget.limits.limit(CResource::AggregateWork);
    let stage = (limit as u64)
        .checked_sub(budget.work[0])
        .ok_or(Error::PublicationLimit {
            resource: CResource::AggregateWork,
            limit,
        })?;
    Ok(if whole <= stage {
        (whole, CResource::WholeEa4AggregateWork)
    } else {
        (stage, CResource::AggregateWork)
    })
}
fn run_window<T>(
    s: &Scope,
    budget: &mut Budget,
    prior: [u64; 2],
    independent: u64,
    independent_resource: WorkResource,
    entry: Option<usize>,
    run: impl FnOnce(&mut Budget) -> Result<T>,
) -> Result<T> {
    let (all, resource) = remaining_total(prior, budget)?;
    let window = s.publication_window(
        [all, independent],
        [WorkResource::Publication(resource), independent_resource],
    )?;
    let result = run(budget);
    let spent = window.finish();
    budget.work[0] = budget.work[0]
        .checked_add(spent[0])
        .ok_or(Error::Overflow)?;
    if let Some(i) = entry {
        budget.entry_work[i] = budget.entry_work[i]
            .checked_add(spent[1])
            .ok_or(Error::Overflow)?;
    } else {
        budget.work[1] = budget.work[1]
            .checked_add(spent[1])
            .ok_or(Error::Overflow)?;
    }
    result
}
fn independent_remaining(limit: usize, spent: &[u64], resource: WorkResource) -> Result<u64> {
    spent.iter().try_fold(limit as u64, |a, b| {
        a.checked_sub(*b).ok_or_else(|| resource.error(limit))
    })
}
impl super::Session {
    pub fn finalize(self) -> std::result::Result<Finalized, Failure> {
        self.finalize_checked(CBudgets::default(), |_| Ok(()), |_| Ok(()))
    }
    fn finalize_checked(
        self,
        limits: CBudgets,
        checkpoint: impl FnMut(u8) -> Result<()>,
        inspect: impl FnOnce(&mut Core) -> Result<()>,
    ) -> std::result::Result<Finalized, Failure> {
        #[cfg(not(test))]
        let finalized = self.finalize_core(limits, checkpoint, inspect);
        #[cfg(test)]
        let finalized = self.finalize_core(limits, checkpoint, inspect, None);
        finalized
    }
    // Test builds only add `foreign_source`, the K4-U2 calibration (R2-5): the
    // session whose S4 both publication Views take, immediately after they are
    // built. `None` is the production behavior.
    fn finalize_core<'f>(
        mut self,
        limits: CBudgets,
        mut checkpoint: impl FnMut(u8) -> Result<()>,
        inspect: impl FnOnce(&mut Core) -> Result<()>,
        #[cfg(test)] foreign_source: Option<&'f super::super::Session>,
    ) -> std::result::Result<Finalized, Failure> {
        let mut budget = match self.publication_budget.take() {
            Some(b) if b.limits == limits => b,
            Some(b) => {
                self.publication_budget = Some(b);
                return Err(Failure {
                    predecessor: self,
                    error: Error::Policy,
                });
            }
            None => match Budget::new(limits) {
                Ok(b) => b,
                Err(error) => {
                    return Err(Failure {
                        predecessor: self,
                        error,
                    });
                }
            },
        };
        let a = &self.predecessor;
        let s = a
            .predecessor
            .predecessor
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .clone();
        let a_budget = a.predecessor.finalization_budget.as_ref().unwrap();
        let b_budget = a.behavior_budget.as_ref().unwrap();
        let prior = [a_budget.work[0], b_budget.work[0]];
        let result = (|| {
            let independent = s.independent();
            let ar = WorkResource::Finalization(Resource::IndependentReconstructionWork);
            let allowance = independent_remaining(
                a_budget
                    .limits
                    .limit(Resource::IndependentReconstructionWork),
                &[a_budget.work[1], b_budget.entry_work, budget.entry_work[0]],
                ar,
            )?;
            run_window(&s, &mut budget, prior, allowance, ar, Some(0), |_| {
                validate_a(&independent, a)?;
                checkpoint(0)
            })?;
            let br = WorkResource::Behavior(BResource::ReconstructionWork);
            let allowance = independent_remaining(
                b_budget.limits.limit(BResource::ReconstructionWork),
                &[b_budget.work[1], budget.entry_work[1]],
                br,
            )?;
            let (fresh_projection, fresh_completed) =
                run_window(&s, &mut budget, prior, allowance, br, Some(1), |_| {
                    let mut store = Store {
                        scope: independent.clone(),
                        budget: super::Budget::new(b_budget.limits)?,
                    };
                    let fresh = projection::project(&mut store, &a.predecessor, true)?;
                    same_source(&independent, &fresh, &self.projection)?;
                    let completed = kernel::complete(&fresh, &mut store).map_err(kernel_error)?;
                    same_completion(&independent, &completed, &self.completed)?;
                    checkpoint(1)?;
                    Ok((fresh, completed))
                })?;
            let cr = WorkResource::Publication(CResource::IndependentReconstructionWork);
            let allowance = independent_remaining(
                limits.limit(CResource::IndependentReconstructionWork),
                &[budget.work[1]],
                cr,
            )?;
            let (core, ready, expected_ready) =
                run_window(&s, &mut budget, prior, allowance, cr, None, |budget| {
                    let authoritative = View::new(&s, a, &self.projection, &self.completed);
                    let fresh = View::new(&independent, a, &fresh_projection, &fresh_completed);
                    #[cfg(test)]
                    let (authoritative, fresh) =
                        with_source_binding(authoritative, fresh, foreign_source);
                    let mut core = derive_core(&s, &authoritative, budget, false, &mut checkpoint)?;
                    inspect(&mut core)?;
                    checkpoint(6)?;
                    retained_consistency(&s, &authoritative, &core)?;
                    independent_program(&independent, &fresh, &core, budget)?;
                    checkpoint(7)?;
                    let ready = readiness(&s, &authoritative, core.final_records.len(), budget)?;
                    let expected_ready = readiness(&independent, &fresh, 0, budget)?;
                    same_scalar(&independent, &ready.counts, &expected_ready.counts)?;
                    checkpoint(8)?;
                    reserve_readiness_seal(&independent)?;
                    checkpoint(9)?;
                    Ok((core, ready, expected_ready))
                })?;
            let work = whole_usage(prior, &budget)?;
            let readiness = fill_readiness(ready, expected_ready, work)?;
            Ok((core, readiness))
        })();
        self.publication_budget = Some(budget);
        match result {
            Ok((core, readiness)) => Ok(Finalized {
                predecessor: self,
                core,
                readiness,
            }),
            Err(error) => Err(Failure {
                predecessor: self,
                error,
            }),
        }
    }
}

#[cfg(test)]
#[path = "i3c_publication_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "i3d_comparison_views.rs"]
mod comparison;

#[cfg(test)]
#[path = "i3d_comparison_tests.rs"]
mod comparison_tests;
