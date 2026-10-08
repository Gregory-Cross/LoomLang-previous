//! Shared private EA-4-B semantic kernel. Adapters provide frozen semantic
//! input; the kernel
//! owns graph closure, SCCs, references, canonical bytes, and entry bindings.

use std::cmp::Ordering;
use std::ops::{Deref, DerefMut};

const SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-schema";
const COMPONENT_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.completed-component";
const COMPONENT_ID_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.component-identity";
const REFERENCE_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.completed-reference";
const SUMMARY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.definition-summary";
const BEHAVIOR_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-identity";
const MEMBER_GRAMMAR: &[u8] = b"ea4b.completed-member.v1";
const MANIFEST_GRAMMAR: &[u8] = b"ea4b.direct-manifest.v1";
const FAILURE_GRAMMAR: &[u8] = b"ea4b.may-failure.v1";

/// The V4 constant reproduces `construct_behavior_schema` byte for byte.
/// A V5 profile can change versioned grammar/profile slices, never a source
/// root, topology fingerprint, local arena number, or evidence seed.
#[derive(Clone, Copy)]
pub struct EncodingProfile<'a> {
    pub version: u16,
    pub schema_parts: [&'a [u8]; 9],
}
impl EncodingProfile<'static> {
    pub const V4: Self = Self {
        version: 1,
        schema_parts: [
            b"ea4b.completed-component.v1",
            b"ea4b.behavior-only-coordinate.v1",
            MEMBER_GRAMMAR,
            b"ea4b.completed-reference.v1",
            b"loom.operational-summary.v1",
            b"ea4b.endpoint-outcome-view.v1",
            FAILURE_GRAMMAR,
            MANIFEST_GRAMMAR,
            b"ea4b.edge-kind.v1",
        ],
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VertexKind {
    Callable,
    Control,
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeKind {
    DirectStaticCall = 1,
    RecursiveCurrentCall = 2,
    ClosedIndirectCandidateArm = 3,
    DefinitionToControlOccurrence = 4,
    OptionMapCallbackCandidate = 5,
    VectorMapCallbackCandidate = 6,
    IterateStepRelation = 7,
    IterateRecurrenceBackedge = 8,
    NestedControlRelation = 9,
    CallableMemberRequirement = 10,
    ControlEquationRequirement = 11,
    OpenExplicitProtocolTerminal = 12,
    MaximalUnknownProtocolTerminal = 13,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Completeness {
    ExactAcyclic,
    ComponentBacked { unknown: bool },
    ConservativeUnknown,
}
#[derive(Clone, Copy)]
pub struct MayFailure<'a> {
    pub known_cases: &'a [u8],
    pub contains_unknown: bool,
}
#[derive(Clone, Copy)]
pub struct Vertex<'a> {
    pub kind: VertexKind,
    pub coordinate: &'a [u8],
    pub definition: Option<&'a [u8]>,
    pub refined_summary: &'a [u8],
    pub endpoint_outcome: &'a [u8],
    pub completeness: Completeness,
    pub may_failure: MayFailure<'a>,
}
#[derive(Clone, Copy)]
pub enum EdgeTarget<'a> {
    Vertex(usize),
    OpenProtocol {
        canonical_protocol: &'a [u8],
        disposition: u8,
    },
}
#[derive(Clone, Copy)]
pub struct Edge<'a> {
    pub source: usize,
    pub target: EdgeTarget<'a>,
    pub kind: EdgeKind,
    pub occurrence: &'a [u8],
    pub candidate_arm: Option<u32>,
    pub callback_path: &'a [u16],
}
pub trait Source {
    fn profile(&self) -> EncodingProfile<'_>;
    fn vertex_count(&self) -> usize;
    fn vertex(&self, index: usize) -> Vertex<'_>;
    fn edge_count(&self) -> usize;
    fn edge(&self, index: usize) -> Edge<'_>;
    /// Return the fresh failure membership prepared from local facts and all
    /// applicable checked equation dependencies, including symbolic references.
    /// Reconstruction must be fallible and metered before this borrowed view is
    /// exposed; never seed it from a stored MayFailureIndex. The kernel compares
    /// complete ordered case bytes and the separate unknown flag.
    fn reconstruct_may_failure(&self, vertex: usize) -> MayFailure<'_>;
}

/// Physical allocation, relocation, copying, comparison, hashing, and cleanup
/// must be charged before their effect by the implementation. `charge` also
/// applies the EA-4-B logical limit and aggregate limit with checked arithmetic.
pub trait Sequence<T>: Deref<Target = [T]> + DerefMut {
    type Error;
    fn push(&mut self, value: T) -> Result<(), Self::Error>;
    fn pop(&mut self) -> Result<Option<T>, Self::Error>;
}
pub trait Bytes: Deref<Target = [u8]> {
    type Error;
    fn append(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
}
#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    BehaviorCoordinates,
    CallableVertices,
    ControlVertices,
    SemanticEdgeRecords,
    SccAdjacencyPairs,
    SccWork,
    CondensationEdges,
    CompletedComponents,
    ComponentMembers,
    ComponentReferences,
    ComponentCanonicalBytes,
    BehaviorSchemaBytes,
    CompletedSummaryCanonicalBytes,
    BehaviorIdentities,
    DirectManifestRecords,
    ReconstructionWork,
    AggregateWork,
}
impl Resource {
    pub const ALL: [Self; 17] = [
        Self::BehaviorCoordinates,
        Self::CallableVertices,
        Self::ControlVertices,
        Self::SemanticEdgeRecords,
        Self::SccAdjacencyPairs,
        Self::SccWork,
        Self::CondensationEdges,
        Self::CompletedComponents,
        Self::ComponentMembers,
        Self::ComponentReferences,
        Self::ComponentCanonicalBytes,
        Self::BehaviorSchemaBytes,
        Self::CompletedSummaryCanonicalBytes,
        Self::BehaviorIdentities,
        Self::DirectManifestRecords,
        Self::ReconstructionWork,
        Self::AggregateWork,
    ];
    pub const DEFAULT_LIMITS: [usize; 17] = [
        1_048_576,
        262_144,
        262_144,
        2_097_152,
        2_097_152,
        16_187_392,
        2_097_152,
        262_144,
        1_048_576,
        2_097_152,
        128 * 1024 * 1024,
        1 << 20,
        64 * 1024 * 1024,
        262_144,
        2_097_152,
        306_708_480,
        372_768_768,
    ];
    pub const fn index(self) -> usize {
        self as usize
    }
    pub const fn default_limit(self) -> usize {
        Self::DEFAULT_LIMITS[self.index()]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    SccDecomposition,
    CondensationOrdering,
    ComponentReservation,
    FirstReference,
    FirstComponentCanonicalization,
    FirstCompletedSummary,
    FirstBehaviorIdentity,
}
pub trait Backend {
    type Error;
    type Buffer<T>: Sequence<T, Error = Self::Error>;
    type ByteBuffer: Bytes<Error = Self::Error>;
    type Digest: Copy + Eq;
    fn buffer<T>(&mut self, capacity: usize) -> Result<Self::Buffer<T>, Self::Error>;
    fn bytes(&mut self, capacity: usize) -> Result<Self::ByteBuffer, Self::Error>;
    fn charge(&mut self, resource: Resource, amount: usize) -> Result<(), Self::Error>;
    fn compare(&mut self, left: &[u8], right: &[u8]) -> Result<Ordering, Self::Error>;
    fn compare_u32(&mut self, left: u32, right: u32) -> Result<Ordering, Self::Error>;
    /// Charge both fixed-width digest reads before comparing hints.
    fn compare_digest(
        &mut self,
        left: &Self::Digest,
        right: &Self::Digest,
    ) -> Result<Ordering, Self::Error>;
    fn fingerprint(&mut self, domain: &[u8], bytes: &[u8]) -> Result<Self::Digest, Self::Error>;
    /// Charge a source-view read before calling `Source::vertex` or `edge`.
    fn visit_source(&mut self, visits: usize) -> Result<(), Self::Error>;
    /// Charge source-index/slice swaps before mutation; no raw `slice.swap`.
    fn swap<T>(&mut self, items: &mut [T], left: usize, right: usize) -> Result<(), Self::Error>;
}

#[derive(Debug)]
pub enum SemanticError {
    Overflow,
    MalformedVertex,
    MalformedEdge,
    DuplicateCoordinate,
    DuplicateEdge,
    DuplicateReference,
    DuplicateDefinition,
    MissingVertex,
    Partition,
    DependencyOrder,
    OrphanControl,
    DigestCollision,
    MayFailureMismatch,
}
#[derive(Debug)]
pub enum Error<E> {
    Semantic(SemanticError),
    Backend(E),
}
pub type ResultOf<T, B> = Result<T, Error<<B as Backend>::Error>>;
fn sem<E>(error: SemanticError) -> Error<E> {
    Error::Semantic(error)
}
fn back<E>(error: E) -> Error<E> {
    Error::Backend(error)
}
fn narrow<E>(n: usize) -> Result<u32, Error<E>> {
    u32::try_from(n).map_err(|_| sem(SemanticError::Overflow))
}

#[derive(Clone, Copy)]
pub enum ReferenceTarget {
    Internal(u32),
    External { component: u32, entry: u32 },
    Open(u8),
}
pub struct Reference<B: Backend> {
    pub source_edge: u32,
    pub target: ReferenceTarget,
    pub canonical: B::ByteBuffer,
}
pub struct Member<B: Backend> {
    pub source_vertex: u32,
    pub ordinal: u32,
    pub references: B::Buffer<Reference<B>>,
    pub direct_manifest: B::ByteBuffer,
    pub canonical: B::ByteBuffer,
}
pub struct Component<B: Backend> {
    pub members: B::Buffer<Member<B>>,
    pub external_dependencies: B::Buffer<u32>,
    pub canonical: B::ByteBuffer,
    pub identity: B::ByteBuffer,
    pub fingerprint: B::Digest,
}
#[derive(Clone, Copy)]
pub struct Entry {
    pub component: u32,
    pub ordinal: u32,
}
pub struct Definition<B: Backend> {
    pub source_vertex: u32,
    pub entry: Entry,
    pub behavior_identity: B::ByteBuffer,
    pub fingerprint: B::Digest,
    pub canonical_summary: B::ByteBuffer,
}
pub struct Completion<B: Backend> {
    pub schema: B::ByteBuffer,
    /// Dependency-first component order, as in the current V4 transaction.
    pub components: B::Buffer<Component<B>>,
    /// One entry for each source vertex, including controls.
    pub entry_by_source_vertex: B::Buffer<Entry>,
    /// Complete canonical definition identity order.
    pub definitions: B::Buffer<Definition<B>>,
}

#[derive(Clone, Copy)]
struct Arc {
    from: u32,
    to: u32,
}
#[derive(Clone, Copy)]
struct Frame {
    vertex: u32,
    next: usize,
}
struct Raw<B: Backend> {
    members: B::Buffer<u32>,
}
struct EdgeRecord<B: Backend> {
    source_edge: u32,
    source_rank: u32,
    target_rank: Option<u32>,
    canonical: B::ByteBuffer,
}

fn heap_sort<T, B: Backend>(
    backend: &mut B,
    items: &mut [T],
    mut cmp: impl FnMut(&mut B, &T, &T) -> Result<Ordering, B::Error>,
) -> Result<(), B::Error> {
    fn sift<T, B: Backend>(
        backend: &mut B,
        items: &mut [T],
        mut root: usize,
        end: usize,
        cmp: &mut impl FnMut(&mut B, &T, &T) -> Result<Ordering, B::Error>,
    ) -> Result<(), B::Error> {
        loop {
            let Some(child) = root.checked_mul(2).and_then(|n| n.checked_add(1)) else {
                return Ok(());
            };
            if child >= end {
                return Ok(());
            }
            let mut larger = child;
            if child + 1 < end && cmp(backend, &items[child], &items[child + 1])? == Ordering::Less
            {
                larger += 1;
            }
            if cmp(backend, &items[root], &items[larger])? != Ordering::Less {
                return Ok(());
            }
            backend.swap(items, root, larger)?;
            root = larger;
        }
    }
    let len = items.len();
    for root in (0..len / 2).rev() {
        sift(backend, items, root, len, &mut cmp)?;
    }
    for end in (1..len).rev() {
        backend.swap(items, 0, end)?;
        sift(backend, items, 0, end, &mut cmp)?;
    }
    Ok(())
}
fn len<B: Backend>(out: &mut B::ByteBuffer, n: usize) -> ResultOf<(), B> {
    out.append(
        &u64::try_from(n)
            .map_err(|_| sem(SemanticError::Overflow))?
            .to_le_bytes(),
    )
    .map_err(back)
}
fn framed<B: Backend>(out: &mut B::ByteBuffer, bytes: &[u8]) -> ResultOf<(), B> {
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::payload_segment(bytes.len());
    }
    len::<B>(out, bytes.len())?;
    out.append(bytes).map_err(back)
}
fn path<B: Backend>(out: &mut B::ByteBuffer, values: &[u16], backend: &mut B) -> ResultOf<(), B> {
    len::<B>(out, values.len())?;
    for &v in values {
        backend.visit_source(1).map_err(back)?;
        out.append(&v.to_le_bytes()).map_err(back)?;
    }
    Ok(())
}
fn completeness<B: Backend>(out: &mut B::ByteBuffer, value: Completeness) -> ResultOf<(), B> {
    match value {
        Completeness::ExactAcyclic => out.append(&[1]).map_err(back),
        Completeness::ComponentBacked { unknown } => {
            out.append(&[2, u8::from(unknown)]).map_err(back)
        }
        Completeness::ConservativeUnknown => out.append(&[3]).map_err(back),
    }
}
fn failures<B: Backend>(out: &mut B::ByteBuffer, value: MayFailure<'_>) -> ResultOf<(), B> {
    framed::<B>(out, FAILURE_GRAMMAR)?;
    len::<B>(out, value.known_cases.len())?;
    out.append(value.known_cases).map_err(back)?;
    out.append(&[u8::from(value.contains_unknown)])
        .map_err(back)
}
fn new_bytes<B: Backend>(backend: &mut B) -> ResultOf<B::ByteBuffer, B> {
    backend.bytes(0).map_err(back)
}
fn vtx<'a, S: Source, B: Backend>(
    source: &'a S,
    index: usize,
    backend: &mut B,
) -> ResultOf<Vertex<'a>, B> {
    backend.visit_source(1).map_err(back)?;
    Ok(source.vertex(index))
}
fn edg<'a, S: Source, B: Backend>(
    source: &'a S,
    index: usize,
    backend: &mut B,
) -> ResultOf<Edge<'a>, B> {
    backend.visit_source(1).map_err(back)?;
    Ok(source.edge(index))
}
fn sum<E>(a: usize, b: usize) -> Result<usize, Error<E>> {
    a.checked_add(b).ok_or_else(|| sem(SemanticError::Overflow))
}
fn frame_size<E>(bytes: &[u8]) -> Result<usize, Error<E>> {
    sum(8, bytes.len())
}
fn failure_size<E>(may: MayFailure<'_>) -> Result<usize, Error<E>> {
    sum(
        sum(frame_size::<E>(FAILURE_GRAMMAR)?, 8)?,
        sum(may.known_cases.len(), 1)?,
    )
}
fn completeness_size(value: Completeness) -> usize {
    if matches!(value, Completeness::ComponentBacked { .. }) {
        2
    } else {
        1
    }
}
fn schema<B: Backend>(backend: &mut B, p: EncodingProfile<'_>) -> ResultOf<B::ByteBuffer, B> {
    #[cfg(test)]
    let _g2_output = crate::compiler::backend_regression::cap_attrib::output_family("schema");
    let mut size = sum(frame_size::<B::Error>(SCHEMA_DOMAIN)?, 2)?;
    for part in p.schema_parts {
        backend.visit_source(1).map_err(back)?;
        size = sum(size, frame_size::<B::Error>(part)?)?;
    }
    backend
        .charge(Resource::BehaviorSchemaBytes, size)
        .map_err(back)?;
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, SCHEMA_DOMAIN)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    for part in p.schema_parts {
        backend.visit_source(1).map_err(back)?;
        framed::<B>(&mut out, part)?;
    }
    Ok(out)
}
fn edge_bytes<S: Source, B: Backend>(
    source: &S,
    edge: Edge<'_>,
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, b"loom.effect-audit.ea4-b.semantic-edge")?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    out.append(&[edge.kind as u8]).map_err(back)?;
    framed::<B>(&mut out, vtx(source, edge.source, backend)?.coordinate)?;
    match edge.target {
        EdgeTarget::Vertex(target) => {
            out.append(&[1]).map_err(back)?;
            framed::<B>(&mut out, vtx(source, target, backend)?.coordinate)?;
        }
        EdgeTarget::OpenProtocol {
            canonical_protocol,
            disposition,
        } => {
            out.append(&[2, disposition]).map_err(back)?;
            framed::<B>(&mut out, canonical_protocol)?;
        }
    }
    framed::<B>(&mut out, edge.occurrence)?;
    match edge.candidate_arm {
        Some(arm) => {
            out.append(&[1]).map_err(back)?;
            out.append(&arm.to_le_bytes()).map_err(back)?;
        }
        None => out.append(&[0]).map_err(back)?,
    }
    path::<B>(&mut out, edge.callback_path, backend)?;
    Ok(out)
}
fn reference_bytes<S: Source, B: Backend>(
    source: &S,
    edge: Edge<'_>,
    target: &ReferenceTarget,
    components: &[Component<B>],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, REFERENCE_DOMAIN)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    let variant = match target {
        ReferenceTarget::Internal(_) => 1,
        ReferenceTarget::External { .. } => 2,
        ReferenceTarget::Open(_) => 3,
    };
    out.append(&[variant, edge.kind as u8]).map_err(back)?;
    framed::<B>(&mut out, edge.occurrence)?;
    match edge.candidate_arm {
        Some(arm) => {
            out.append(&[1]).map_err(back)?;
            out.append(&arm.to_le_bytes()).map_err(back)?;
        }
        None => out.append(&[0]).map_err(back)?,
    }
    path::<B>(&mut out, edge.callback_path, backend)?;
    match *target {
        ReferenceTarget::Internal(ordinal) => out.append(&ordinal.to_le_bytes()).map_err(back)?,
        ReferenceTarget::External { component, entry } => {
            let identity = &components[component as usize].identity;
            framed::<B>(&mut out, identity)?;
            out.append(&entry.to_le_bytes()).map_err(back)?;
        }
        ReferenceTarget::Open(disposition) => {
            let EdgeTarget::OpenProtocol {
                canonical_protocol, ..
            } = edge.target
            else {
                return Err(sem(SemanticError::MalformedEdge));
            };
            out.append(&[disposition]).map_err(back)?;
            framed::<B>(&mut out, canonical_protocol)?;
        }
    }
    let _ = source; // semantic source is deliberately absent from reference bytes
    Ok(out)
}

fn arc_starts<B: Backend>(
    arcs: &[Arc],
    n: usize,
    backend: &mut B,
) -> ResultOf<B::Buffer<usize>, B> {
    let mut starts = backend.buffer::<usize>(sum(n, 1)?).map_err(back)?;
    let mut cursor = 0;
    for v in 0..n {
        backend.visit_source(1).map_err(back)?;
        starts.push(cursor).map_err(back)?;
        while cursor < arcs.len() {
            backend.visit_source(1).map_err(back)?;
            if arcs[cursor].from as usize != v {
                break;
            }
            cursor += 1;
        }
    }
    starts.push(cursor).map_err(back)?;
    if cursor != arcs.len() {
        return Err(sem(SemanticError::MalformedEdge));
    }
    Ok(starts)
}
fn compare_framed<B: Backend>(backend: &mut B, left: &[u8], right: &[u8]) -> ResultOf<Ordering, B> {
    let a = u64::try_from(left.len())
        .map_err(|_| sem(SemanticError::Overflow))?
        .to_le_bytes();
    let b = u64::try_from(right.len())
        .map_err(|_| sem(SemanticError::Overflow))?
        .to_le_bytes();
    let first = backend.compare(&a, &b).map_err(back)?;
    if first == Ordering::Equal {
        backend.compare(left, right).map_err(back)
    } else {
        Ok(first)
    }
}
fn same_arc<B: Backend>(backend: &mut B, left: Arc, right: Arc) -> ResultOf<bool, B> {
    let from = backend.compare_u32(left.from, right.from).map_err(back)?;
    let to = backend.compare_u32(left.to, right.to).map_err(back)?;
    Ok(from == Ordering::Equal && to == Ordering::Equal)
}
fn manifest_bytes<B: Backend>(
    refs: &[Reference<B>],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, MANIFEST_GRAMMAR)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    len::<B>(&mut out, refs.len())?;
    for reference in refs {
        backend.visit_source(1).map_err(back)?;
        framed::<B>(&mut out, &reference.canonical)?;
    }
    Ok(out)
}
fn member_bytes<B: Backend>(
    ordinal: u32,
    vertex: Vertex<'_>,
    refs: &[Reference<B>],
    manifest: &[u8],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, MEMBER_GRAMMAR)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    out.append(&ordinal.to_le_bytes()).map_err(back)?;
    out.append(&[match vertex.kind {
        VertexKind::Callable => 1,
        VertexKind::Control => 2,
    }])
    .map_err(back)?;
    framed::<B>(&mut out, vertex.coordinate)?;
    framed::<B>(&mut out, vertex.refined_summary)?;
    framed::<B>(&mut out, vertex.endpoint_outcome)?;
    completeness::<B>(&mut out, vertex.completeness)?;
    failures::<B>(&mut out, vertex.may_failure)?;
    len::<B>(&mut out, refs.len())?;
    for reference in refs {
        backend.visit_source(1).map_err(back)?;
        framed::<B>(&mut out, &reference.canonical)?;
    }
    framed::<B>(&mut out, manifest)?;
    Ok(out)
}
fn component_size<B: Backend>(
    schema: &[u8],
    members: &[Member<B>],
    external: &[u32],
    records: &[Component<B>],
    backend: &mut B,
) -> ResultOf<usize, B> {
    let mut size = sum(frame_size::<B::Error>(COMPONENT_DOMAIN)?, 2)?;
    size = sum(size, frame_size::<B::Error>(schema)?)?;
    size = sum(size, 8)?;
    for member in members {
        backend.visit_source(1).map_err(back)?;
        size = sum(size, frame_size::<B::Error>(&member.canonical)?)?;
    }
    size = sum(size, 8)?;
    for &record in external {
        backend.visit_source(1).map_err(back)?;
        size = sum(
            size,
            frame_size::<B::Error>(&records[record as usize].identity)?,
        )?;
    }
    Ok(size)
}
fn component_bytes<B: Backend>(
    schema: &[u8],
    members: &[Member<B>],
    external: &[u32],
    records: &[Component<B>],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    #[cfg(test)]
    let _g2_output =
        crate::compiler::backend_regression::cap_attrib::output_family("component_bytes");
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, COMPONENT_DOMAIN)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    framed::<B>(&mut out, schema)?;
    len::<B>(&mut out, members.len())?;
    for member in members {
        backend.visit_source(1).map_err(back)?;
        framed::<B>(&mut out, &member.canonical)?;
    }
    len::<B>(&mut out, external.len())?;
    for &record in external {
        backend.visit_source(1).map_err(back)?;
        framed::<B>(&mut out, &records[record as usize].identity)?;
    }
    Ok(out)
}
fn component_identity<B: Backend>(
    schema: &[u8],
    canonical: &[u8],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    #[cfg(test)]
    let _g2_output =
        crate::compiler::backend_regression::cap_attrib::output_family("component_identity");
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, COMPONENT_ID_DOMAIN)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    framed::<B>(&mut out, schema)?;
    framed::<B>(&mut out, canonical)?;
    Ok(out)
}
fn behavior_identity<B: Backend>(
    definition: &[u8],
    vertex: Vertex<'_>,
    schema: &[u8],
    component: &[u8],
    entry: u32,
    manifest: &[u8],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    #[cfg(test)]
    let _g2_output =
        crate::compiler::backend_regression::cap_attrib::output_family("behavior_identity");
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, BEHAVIOR_DOMAIN)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    framed::<B>(&mut out, schema)?;
    framed::<B>(&mut out, component)?;
    out.append(&entry.to_le_bytes()).map_err(back)?;
    framed::<B>(&mut out, definition)?;
    framed::<B>(&mut out, vertex.refined_summary)?;
    framed::<B>(&mut out, vertex.endpoint_outcome)?;
    failures::<B>(&mut out, vertex.may_failure)?;
    framed::<B>(&mut out, manifest)?;
    Ok(out)
}
fn summary_size<B: Backend>(
    definition: &[u8],
    vertex: Vertex<'_>,
    component: &[u8],
    manifest: &[u8],
    identity: &[u8],
    backend: &mut B,
) -> ResultOf<usize, B> {
    let mut size = sum(frame_size::<B::Error>(SUMMARY_DOMAIN)?, 2)?;
    for part in [
        definition,
        vertex.refined_summary,
        vertex.endpoint_outcome,
        component,
        manifest,
        identity,
    ] {
        backend.visit_source(1).map_err(back)?;
        size = sum(size, frame_size::<B::Error>(part)?)?;
    }
    size = sum(size, completeness_size(vertex.completeness))?;
    size = sum(size, 4)?;
    sum(size, failure_size::<B::Error>(vertex.may_failure)?)
}
fn definition_summary<B: Backend>(
    definition: &[u8],
    vertex: Vertex<'_>,
    component: &[u8],
    entry: u32,
    manifest: &[u8],
    behavior: &[u8],
    p: EncodingProfile<'_>,
    backend: &mut B,
) -> ResultOf<B::ByteBuffer, B> {
    #[cfg(test)]
    let _g2_output =
        crate::compiler::backend_regression::cap_attrib::output_family("definition_summary");
    let mut out = new_bytes(backend)?;
    framed::<B>(&mut out, SUMMARY_DOMAIN)?;
    out.append(&p.version.to_le_bytes()).map_err(back)?;
    framed::<B>(&mut out, definition)?;
    framed::<B>(&mut out, vertex.refined_summary)?;
    framed::<B>(&mut out, vertex.endpoint_outcome)?;
    completeness::<B>(&mut out, vertex.completeness)?;
    framed::<B>(&mut out, component)?;
    out.append(&entry.to_le_bytes()).map_err(back)?;
    framed::<B>(&mut out, manifest)?;
    failures::<B>(&mut out, vertex.may_failure)?;
    framed::<B>(&mut out, behavior)?;
    Ok(out)
}

/// The SccWork-priced events of the indexed condensation scheduler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SchedulerEvent {
    Entry,
    Reserve,
    Initialize,
    RankCompare,
    RankAssign,
    CountDependency,
    PrefixOffsets,
    CursorCopy,
    FillUser,
    CursorCheck,
    ReusePop,
    InitialReady,
    ScheduleGuard,
    HeapOperation,
    HeapStep,
    HeapCompare,
    DrainDependency,
}
/// Charge one SccWork before the named event acts.
fn scheduler_charge<B: Backend>(backend: &mut B, event: SchedulerEvent) -> ResultOf<(), B> {
    backend.charge(Resource::SccWork, 1).map_err(back)?;
    #[cfg(test)]
    scheduler_tests::observe(event);
    let _ = event;
    Ok(())
}
fn checked_increment<E>(value: u32) -> Result<u32, Error<E>> {
    value
        .checked_add(1)
        .ok_or_else(|| sem(SemanticError::Overflow))
}
fn checked_offset<E>(value: u32, prior: u32) -> Result<u32, Error<E>> {
    value
        .checked_add(prior)
        .ok_or_else(|| sem(SemanticError::Overflow))
}
fn heap_child<E>(parent: usize) -> Result<usize, Error<E>> {
    parent
        .checked_mul(2)
        .and_then(|n| n.checked_add(1))
        .ok_or_else(|| sem(SemanticError::Overflow))
}
/// Fallible heapsort of raw component IDs with `heap_sort`'s sift and
/// extraction policy. The comparator returns the kernel's combined error, so
/// semantic overflow and backend refusal both stop the sort unchanged.
fn rank_sort<B: Backend>(
    backend: &mut B,
    items: &mut [u32],
    mut cmp: impl FnMut(&mut B, u32, u32) -> ResultOf<Ordering, B>,
) -> ResultOf<(), B> {
    fn sift<B: Backend>(
        backend: &mut B,
        items: &mut [u32],
        mut root: usize,
        end: usize,
        cmp: &mut impl FnMut(&mut B, u32, u32) -> ResultOf<Ordering, B>,
    ) -> ResultOf<(), B> {
        loop {
            let child = heap_child::<B::Error>(root)?;
            if child >= end {
                return Ok(());
            }
            let mut larger = child;
            if child + 1 < end && cmp(backend, items[child], items[child + 1])? == Ordering::Less {
                larger += 1;
            }
            if cmp(backend, items[root], items[larger])? != Ordering::Less {
                return Ok(());
            }
            backend.swap(items, root, larger).map_err(back)?;
            root = larger;
        }
    }
    let len = items.len();
    for root in (0..len / 2).rev() {
        sift(backend, items, root, len, &mut cmp)?;
    }
    for end in (1..len).rev() {
        backend.swap(items, 0, end).map_err(back)?;
        sift(backend, items, 0, end, &mut cmp)?;
    }
    Ok(())
}
/// Enqueue `id` on the ready min-heap ordered by `priority`.
fn ready_push<B: Backend>(
    backend: &mut B,
    heap: &mut B::Buffer<u32>,
    priority: &[u32],
    id: u32,
) -> ResultOf<(), B> {
    scheduler_charge(backend, SchedulerEvent::HeapOperation)?;
    heap.push(id).map_err(back)?;
    let mut at = heap.len() - 1;
    loop {
        scheduler_charge(backend, SchedulerEvent::HeapStep)?;
        if at == 0 {
            return Ok(());
        }
        let parent = (at - 1) / 2;
        scheduler_charge(backend, SchedulerEvent::HeapCompare)?;
        if backend
            .compare_u32(priority[heap[at] as usize], priority[heap[parent] as usize])
            .map_err(back)?
            != Ordering::Less
        {
            return Ok(());
        }
        backend.swap(&mut heap[..], at, parent).map_err(back)?;
        at = parent;
    }
}
/// Remove the least-priority ID from the ready min-heap.
fn ready_pop<B: Backend>(
    backend: &mut B,
    heap: &mut B::Buffer<u32>,
    priority: &[u32],
) -> ResultOf<u32, B> {
    scheduler_charge(backend, SchedulerEvent::HeapOperation)?;
    let last = heap
        .len()
        .checked_sub(1)
        .ok_or_else(|| sem(SemanticError::DependencyOrder))?;
    if last > 0 {
        backend.swap(&mut heap[..], 0, last).map_err(back)?;
    }
    let top = heap
        .pop()
        .map_err(back)?
        .ok_or_else(|| sem(SemanticError::DependencyOrder))?;
    let len = heap.len();
    if len == 0 {
        return Ok(top);
    }
    let mut at = 0;
    loop {
        scheduler_charge(backend, SchedulerEvent::HeapStep)?;
        let left = heap_child::<B::Error>(at)?;
        if left >= len {
            return Ok(top);
        }
        let mut child = left;
        let right = left + 1;
        if right < len {
            scheduler_charge(backend, SchedulerEvent::HeapCompare)?;
            if backend
                .compare_u32(
                    priority[heap[right] as usize],
                    priority[heap[left] as usize],
                )
                .map_err(back)?
                == Ordering::Less
            {
                child = right;
            }
        }
        scheduler_charge(backend, SchedulerEvent::HeapCompare)?;
        if backend
            .compare_u32(priority[heap[child] as usize], priority[heap[at] as usize])
            .map_err(back)?
            != Ordering::Less
        {
            return Ok(top);
        }
        backend.swap(&mut heap[..], at, child).map_err(back)?;
        at = child;
    }
}
/// Dependency-first condensation order. `unique_deps` holds the sorted
/// distinct pairs in which `from` depends on `to`. Remaining-dependency counts
/// and one flat user index replace repeated component scans; the ready heap
/// orders by each component's position in the (framed representative, raw ID)
/// order, which is the earlier strict least-ready choice. Every event charges
/// one SccWork before it acts.
fn schedule_components<S: Source, B: Backend>(
    source: &S,
    order: &[u32],
    raw: &[Raw<B>],
    unique_deps: &[Arc],
    backend: &mut B,
) -> ResultOf<B::Buffer<u32>, B> {
    #[cfg(test)]
    let _g2_span = crate::compiler::backend_regression::cap_attrib::span("kernel:scheduler", 0);
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::scheduler_population(
            raw.len(),
            unique_deps.len(),
            order.len(),
        );
    }
    scheduler_charge(backend, SchedulerEvent::Entry)?;
    narrow::<B::Error>(raw.len())?;
    narrow::<B::Error>(unique_deps.len())?;
    sum::<B::Error>(raw.len(), 1)?;
    if raw.is_empty() && !unique_deps.is_empty() {
        return Err(sem(SemanticError::MalformedEdge));
    }
    scheduler_charge(backend, SchedulerEvent::Reserve)?;
    let mut schedule = backend.buffer::<u32>(raw.len()).map_err(back)?;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "schedule",
            schedule.as_ptr() as usize,
            schedule.len(),
        );
    }
    if !raw.is_empty() {
        schedule_into(source, order, raw, unique_deps, backend, &mut schedule)?;
    }
    Ok(schedule)
}
/// The scheduler after its output reservation. The work buffer holds the
/// sorted raw IDs, then the user-row cursors, then the ready heap. The five
/// workspace buffers drop at return, before CondensationOrdering.
fn schedule_into<S: Source, B: Backend>(
    source: &S,
    order: &[u32],
    raw: &[Raw<B>],
    unique_deps: &[Arc],
    backend: &mut B,
    schedule: &mut B::Buffer<u32>,
) -> ResultOf<(), B> {
    let components = raw.len();
    let total = narrow::<B::Error>(unique_deps.len())?;
    let rows = sum::<B::Error>(components, 1)?;
    scheduler_charge(backend, SchedulerEvent::Reserve)?;
    let mut work = backend.buffer::<u32>(components).map_err(back)?;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "work",
            work.as_ptr() as usize,
            work.len(),
        );
    }
    scheduler_charge(backend, SchedulerEvent::Reserve)?;
    let mut priority = backend.buffer::<u32>(components).map_err(back)?;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "priority",
            priority.as_ptr() as usize,
            priority.len(),
        );
    }
    scheduler_charge(backend, SchedulerEvent::Reserve)?;
    let mut remaining = backend.buffer::<u32>(components).map_err(back)?;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "remaining",
            remaining.as_ptr() as usize,
            remaining.len(),
        );
    }
    scheduler_charge(backend, SchedulerEvent::Reserve)?;
    let mut offsets = backend.buffer::<u32>(rows).map_err(back)?;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "offsets",
            offsets.as_ptr() as usize,
            offsets.len(),
        );
    }
    scheduler_charge(backend, SchedulerEvent::Reserve)?;
    let mut users = backend.buffer::<u32>(unique_deps.len()).map_err(back)?;
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "users",
            users.as_ptr() as usize,
            users.len(),
        );
    }
    for id in 0..components {
        scheduler_charge(backend, SchedulerEvent::Initialize)?;
        work.push(narrow::<B::Error>(id)?).map_err(back)?;
    }
    for _ in 0..components {
        scheduler_charge(backend, SchedulerEvent::Initialize)?;
        priority.push(u32::MAX).map_err(back)?;
    }
    for _ in 0..components {
        scheduler_charge(backend, SchedulerEvent::Initialize)?;
        remaining.push(0).map_err(back)?;
    }
    for _ in 0..rows {
        scheduler_charge(backend, SchedulerEvent::Initialize)?;
        offsets.push(0).map_err(back)?;
    }
    for _ in 0..unique_deps.len() {
        scheduler_charge(backend, SchedulerEvent::Initialize)?;
        users.push(u32::MAX).map_err(back)?;
    }
    rank_sort(backend, &mut work, |backend, a, b| {
        scheduler_charge(backend, SchedulerEvent::RankCompare)?;
        let left = vtx(
            source,
            order[raw[a as usize].members[0] as usize] as usize,
            backend,
        )?
        .coordinate;
        let right = vtx(
            source,
            order[raw[b as usize].members[0] as usize] as usize,
            backend,
        )?
        .coordinate;
        match compare_framed(backend, left, right)? {
            #[cfg(test)]
            Ordering::Equal => {
                crate::compiler::backend_regression::cap_attrib::scheduler_extra("Qtie");
                backend.compare_u32(a, b).map_err(back)
            }
            #[cfg(not(test))]
            Ordering::Equal => backend.compare_u32(a, b).map_err(back),
            unequal => Ok(unequal),
        }
    })?;
    for (rank, &id) in work.iter().enumerate() {
        scheduler_charge(backend, SchedulerEvent::RankAssign)?;
        priority[id as usize] = narrow::<B::Error>(rank)?;
    }
    for arc in unique_deps {
        scheduler_charge(backend, SchedulerEvent::CountDependency)?;
        let (from, to) = (arc.from as usize, arc.to as usize);
        if from >= components || to >= components {
            return Err(sem(SemanticError::MalformedEdge));
        }
        remaining[from] = checked_increment::<B::Error>(remaining[from])?;
        offsets[to + 1] = checked_increment::<B::Error>(offsets[to + 1])?;
    }
    for row in 0..components {
        scheduler_charge(backend, SchedulerEvent::PrefixOffsets)?;
        offsets[row + 1] = checked_offset::<B::Error>(offsets[row + 1], offsets[row])?;
        if row + 1 == components && offsets[components] != total {
            return Err(sem(SemanticError::MalformedEdge));
        }
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "users-cursors",
            work.as_ptr() as usize,
            work.len(),
        );
    }
    for row in 0..components {
        scheduler_charge(backend, SchedulerEvent::CursorCopy)?;
        work[row] = offsets[row];
    }
    for arc in unique_deps {
        scheduler_charge(backend, SchedulerEvent::FillUser)?;
        let to = arc.to as usize;
        let slot = work[to];
        if slot >= offsets[to + 1] {
            return Err(sem(SemanticError::MalformedEdge));
        }
        users[slot as usize] = arc.from;
        work[to] = checked_increment::<B::Error>(slot)?;
    }
    for row in 0..components {
        scheduler_charge(backend, SchedulerEvent::CursorCheck)?;
        if work[row] != offsets[row + 1] {
            return Err(sem(SemanticError::MalformedEdge));
        }
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::workspace(
            "heap-reuse",
            work.as_ptr() as usize,
            work.len(),
        );
    }
    for _ in 0..components {
        scheduler_charge(backend, SchedulerEvent::ReusePop)?;
        work.pop().map_err(back)?;
    }
    for id in 0..components {
        scheduler_charge(backend, SchedulerEvent::InitialReady)?;
        if remaining[id] == 0 {
            ready_push(backend, &mut work, &priority, narrow::<B::Error>(id)?)?;
        }
    }
    loop {
        scheduler_charge(backend, SchedulerEvent::ScheduleGuard)?;
        if schedule.len() == components {
            return Ok(());
        }
        if work.is_empty() {
            return Err(sem(SemanticError::DependencyOrder));
        }
        let next = ready_pop(backend, &mut work, &priority)?;
        schedule.push(next).map_err(back)?;
        let row = next as usize;
        for slot in offsets[row]..offsets[row + 1] {
            scheduler_charge(backend, SchedulerEvent::DrainDependency)?;
            let user = users[slot as usize];
            let count = remaining[user as usize];
            if count == 0 {
                return Err(sem(SemanticError::MalformedEdge));
            }
            remaining[user as usize] = count - 1;
            if count == 1 {
                ready_push(backend, &mut work, &priority, user)?;
            }
        }
    }
}

/// `source` must be an immutable, complete EA-3E projection. No published
/// authority is constructed here; the owning caller validates independently.
pub fn complete<S: Source, B: Backend>(source: &S, backend: &mut B) -> ResultOf<Completion<B>, B> {
    complete_with_checkpoint(source, backend, &mut |_| Ok(()))
}
pub fn complete_with_checkpoint<S: Source, B: Backend>(
    source: &S,
    backend: &mut B,
    checkpoint: &mut impl FnMut(Stage) -> Result<(), B::Error>,
) -> ResultOf<Completion<B>, B> {
    #[cfg(test)]
    let _g2_span = crate::compiler::backend_regression::cap_attrib::span("kernel:complete", 0);
    backend.visit_source(3).map_err(back)?;
    let p = source.profile();
    let schema = schema(backend, p)?;
    let n = source.vertex_count();
    let m = source.edge_count();
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::kernel_population(n, m);
    }
    narrow::<B::Error>(n)?;
    narrow::<B::Error>(m)?;
    let mut order = backend.buffer::<u32>(0).map_err(back)?;
    for i in 0..n {
        backend
            .charge(Resource::BehaviorCoordinates, 1)
            .map_err(back)?;
        let v = vtx(source, i, backend)?;
        match (v.kind, v.definition) {
            (VertexKind::Callable, Some(_)) => backend
                .charge(Resource::CallableVertices, 1)
                .map_err(back)?,
            (VertexKind::Control, None) => {
                backend.charge(Resource::ControlVertices, 1).map_err(back)?
            }
            _ => return Err(sem(SemanticError::MalformedVertex)),
        }
        for &case in v.may_failure.known_cases {
            backend.visit_source(1).map_err(back)?;
            if !(1..=4).contains(&case) {
                return Err(sem(SemanticError::MalformedVertex));
            }
        }
        for pair in v.may_failure.known_cases.windows(2) {
            if backend.compare(&pair[0..1], &pair[1..2]).map_err(back)? != Ordering::Less {
                return Err(sem(SemanticError::MalformedVertex));
            }
        }
        backend.visit_source(1).map_err(back)?;
        let fresh = source.reconstruct_may_failure(i);
        if backend
            .compare(fresh.known_cases, v.may_failure.known_cases)
            .map_err(back)?
            != Ordering::Equal
            || backend
                .compare_u32(
                    u32::from(fresh.contains_unknown),
                    u32::from(v.may_failure.contains_unknown),
                )
                .map_err(back)?
                != Ordering::Equal
        {
            return Err(sem(SemanticError::MayFailureMismatch));
        }
        order.push(narrow::<B::Error>(i)?).map_err(back)?;
    }
    heap_sort(backend, &mut order, |backend, a, b| {
        backend.visit_source(2)?;
        backend.compare(
            source.vertex(*a as usize).coordinate,
            source.vertex(*b as usize).coordinate,
        )
    })
    .map_err(back)?;
    for pair in order.windows(2) {
        let left = vtx(source, pair[0] as usize, backend)?;
        let right = vtx(source, pair[1] as usize, backend)?;
        if backend
            .compare(left.coordinate, right.coordinate)
            .map_err(back)?
            == Ordering::Equal
        {
            return Err(sem(SemanticError::DuplicateCoordinate));
        }
    }
    let mut rank = backend.buffer::<u32>(n).map_err(back)?;
    for _ in 0..n {
        rank.push(u32::MAX).map_err(back)?;
    }
    for (r, &original) in order.iter().enumerate() {
        backend.visit_source(1).map_err(back)?;
        rank[original as usize] = narrow::<B::Error>(r)?;
    }
    let mut edges = backend.buffer::<EdgeRecord<B>>(0).map_err(back)?;
    for i in 0..m {
        backend
            .charge(Resource::SemanticEdgeRecords, 1)
            .map_err(back)?;
        let e = edg(source, i, backend)?;
        if e.source >= n {
            return Err(sem(SemanticError::MalformedEdge));
        }
        let target_rank = match e.target {
            EdgeTarget::Vertex(t) if t < n && (e.kind as u8) <= 11 => Some(rank[t]),
            EdgeTarget::OpenProtocol { disposition: 1, .. }
                if e.kind == EdgeKind::OpenExplicitProtocolTerminal =>
            {
                None
            }
            EdgeTarget::OpenProtocol { disposition: 2, .. }
                if e.kind == EdgeKind::MaximalUnknownProtocolTerminal =>
            {
                None
            }
            _ => return Err(sem(SemanticError::MalformedEdge)),
        };
        let canonical = edge_bytes(source, e, p, backend)?;
        edges
            .push(EdgeRecord {
                source_edge: narrow::<B::Error>(i)?,
                source_rank: rank[e.source],
                target_rank,
                canonical,
            })
            .map_err(back)?;
    }
    heap_sort(backend, &mut edges, |backend, a, b| {
        backend.compare(&a.canonical, &b.canonical)
    })
    .map_err(back)?;
    for pair in edges.windows(2) {
        if backend
            .compare(&pair[0].canonical, &pair[1].canonical)
            .map_err(back)?
            == Ordering::Equal
        {
            return Err(sem(SemanticError::DuplicateEdge));
        }
    }
    let mut edge_order = backend.buffer::<u32>(m).map_err(back)?;
    for i in 0..m {
        edge_order.push(narrow::<B::Error>(i)?).map_err(back)?;
    }
    heap_sort(backend, &mut edge_order, |backend, a, b| {
        let l = &edges[*a as usize];
        let r = &edges[*b as usize];
        let first = backend.compare_u32(l.source_rank, r.source_rank)?;
        if first == Ordering::Equal {
            backend.compare(&l.canonical, &r.canonical)
        } else {
            Ok(first)
        }
    })
    .map_err(back)?;
    let mut edge_starts = backend.buffer::<usize>(sum(n, 1)?).map_err(back)?;
    let mut cursor = 0;
    for v in 0..n {
        backend.visit_source(1).map_err(back)?;
        edge_starts.push(cursor).map_err(back)?;
        while cursor < m {
            backend.visit_source(1).map_err(back)?;
            if edges[edge_order[cursor] as usize].source_rank as usize != v {
                break;
            }
            cursor += 1;
        }
    }
    edge_starts.push(cursor).map_err(back)?;
    let mut arcs = backend.buffer::<Arc>(m).map_err(back)?;
    for e in edges.iter() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        if let Some(t) = e.target_rank {
            arcs.push(Arc {
                from: e.source_rank,
                to: t,
            })
            .map_err(back)?;
        }
    }
    heap_sort(backend, &mut arcs, |backend, a, b| {
        let x = backend.compare_u32(a.from, b.from)?;
        if x == Ordering::Equal {
            backend.compare_u32(a.to, b.to)
        } else {
            Ok(x)
        }
    })
    .map_err(back)?;
    let mut unique = backend.buffer::<Arc>(0).map_err(back)?;
    for arc in arcs.iter() {
        backend.visit_source(1).map_err(back)?;
        let distinct = match unique.last().copied() {
            Some(prior) => !same_arc(backend, prior, *arc)?,
            None => true,
        };
        if distinct {
            backend
                .charge(Resource::SccAdjacencyPairs, 1)
                .map_err(back)?;
            unique.push(*arc).map_err(back)?;
        }
    }
    #[cfg(test)]
    {
        crate::compiler::backend_regression::cap_attrib::kernel_pairs(unique.len());
    }
    let mut reverse = backend.buffer::<Arc>(unique.len()).map_err(back)?;
    for arc in unique.iter() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        reverse
            .push(Arc {
                from: arc.to,
                to: arc.from,
            })
            .map_err(back)?;
    }
    heap_sort(backend, &mut reverse, |backend, a, b| {
        let x = backend.compare_u32(a.from, b.from)?;
        if x == Ordering::Equal {
            backend.compare_u32(a.to, b.to)
        } else {
            Ok(x)
        }
    })
    .map_err(back)?;
    let starts = arc_starts::<B>(&unique, n, backend)?;
    let reverse_starts = arc_starts::<B>(&reverse, n, backend)?;
    let mut visited = backend.buffer::<bool>(n).map_err(back)?;
    for _ in 0..n {
        visited.push(false).map_err(back)?;
    }
    let mut finish = backend.buffer::<u32>(n).map_err(back)?;
    let mut frames = backend.buffer::<Frame>(n).map_err(back)?;
    for root in 0..n {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        if visited[root] {
            continue;
        }
        visited[root] = true;
        frames
            .push(Frame {
                vertex: narrow::<B::Error>(root)?,
                next: starts[root],
            })
            .map_err(back)?;
        while let Some(frame) = frames.last().copied() {
            backend.charge(Resource::SccWork, 1).map_err(back)?;
            if frame.next < starts[frame.vertex as usize + 1] {
                frames.last_mut().unwrap().next += 1;
                let child = unique[frame.next].to as usize;
                if !visited[child] {
                    visited[child] = true;
                    frames
                        .push(Frame {
                            vertex: narrow::<B::Error>(child)?,
                            next: starts[child],
                        })
                        .map_err(back)?;
                }
            } else {
                finish.push(frame.vertex).map_err(back)?;
                frames.pop().map_err(back)?;
            }
        }
    }
    let mut assigned = backend.buffer::<bool>(n).map_err(back)?;
    let mut component_by_rank = backend.buffer::<u32>(n).map_err(back)?;
    for _ in 0..n {
        assigned.push(false).map_err(back)?;
        component_by_rank.push(u32::MAX).map_err(back)?;
    }
    let mut raw = backend.buffer::<Raw<B>>(n).map_err(back)?;
    let mut pending = backend.buffer::<u32>(n).map_err(back)?;
    while let Some(root) = finish.pop().map_err(back)? {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        if assigned[root as usize] {
            continue;
        }
        let raw_id = narrow::<B::Error>(raw.len())?;
        let mut members = backend.buffer::<u32>(0).map_err(back)?;
        assigned[root as usize] = true;
        pending.push(root).map_err(back)?;
        while let Some(v) = pending.pop().map_err(back)? {
            backend.charge(Resource::SccWork, 1).map_err(back)?;
            component_by_rank[v as usize] = raw_id;
            members.push(v).map_err(back)?;
            for i in (reverse_starts[v as usize]..reverse_starts[v as usize + 1]).rev() {
                backend.charge(Resource::SccWork, 1).map_err(back)?;
                let pred = reverse[i].to as usize;
                if !assigned[pred] {
                    assigned[pred] = true;
                    pending.push(narrow::<B::Error>(pred)?).map_err(back)?;
                }
            }
        }
        heap_sort(backend, &mut members, |backend, a, b| {
            backend.compare_u32(*a, *b)
        })
        .map_err(back)?;
        raw.push(Raw { members }).map_err(back)?;
    }
    for &is_assigned in assigned.iter() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        if !is_assigned {
            return Err(sem(SemanticError::Partition));
        }
    }
    checkpoint(Stage::SccDecomposition).map_err(back)?;
    let mut ordinal_by_rank = backend.buffer::<u32>(n).map_err(back)?;
    for _ in 0..n {
        ordinal_by_rank.push(u32::MAX).map_err(back)?;
    }
    for component in raw.iter() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        for (ordinal, &v) in component.members.iter().enumerate() {
            backend.charge(Resource::SccWork, 1).map_err(back)?;
            ordinal_by_rank[v as usize] = narrow::<B::Error>(ordinal)?;
        }
    }
    let mut deps = backend.buffer::<Arc>(unique.len()).map_err(back)?;
    for arc in unique.iter() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        let from = component_by_rank[arc.from as usize];
        let to = component_by_rank[arc.to as usize];
        if backend.compare_u32(from, to).map_err(back)? != Ordering::Equal {
            deps.push(Arc { from, to }).map_err(back)?;
        }
    }
    heap_sort(backend, &mut deps, |backend, a, b| {
        let x = backend.compare_u32(a.from, b.from)?;
        if x == Ordering::Equal {
            backend.compare_u32(a.to, b.to)
        } else {
            Ok(x)
        }
    })
    .map_err(back)?;
    let mut unique_deps = backend.buffer::<Arc>(0).map_err(back)?;
    for arc in deps.iter() {
        backend.visit_source(1).map_err(back)?;
        let distinct = match unique_deps.last().copied() {
            Some(prior) => !same_arc(backend, prior, *arc)?,
            None => true,
        };
        if distinct {
            backend
                .charge(Resource::CondensationEdges, 1)
                .map_err(back)?;
            unique_deps.push(*arc).map_err(back)?;
        }
    }
    // A test build can select the frozen predecessor as an old/new oracle; a
    // production build has only the indexed scheduler.
    #[cfg(test)]
    let schedule = if scheduler_tests::predecessor_selected() {
        scheduler_tests::predecessor_schedule::<S, B>(source, &order, &raw, &unique_deps, backend)?
    } else {
        schedule_components::<S, B>(source, &order, &raw, &unique_deps, backend)?
    };
    #[cfg(not(test))]
    let schedule = schedule_components::<S, B>(source, &order, &raw, &unique_deps, backend)?;
    checkpoint(Stage::CondensationOrdering).map_err(back)?;
    let mut components = backend.buffer::<Component<B>>(0).map_err(back)?;
    let mut record_by_raw = backend.buffer::<u32>(raw.len()).map_err(back)?;
    for _ in 0..raw.len() {
        record_by_raw.push(u32::MAX).map_err(back)?;
    }
    let mut entry_by_source = backend.buffer::<Entry>(n).map_err(back)?;
    for _ in 0..n {
        entry_by_source
            .push(Entry {
                component: u32::MAX,
                ordinal: u32::MAX,
            })
            .map_err(back)?;
    }
    let mut first_component = false;
    let mut first_reference = false;
    for &raw_id_u32 in schedule.iter() {
        backend.charge(Resource::SccWork, 1).map_err(back)?;
        let raw_id = raw_id_u32 as usize;
        backend
            .charge(Resource::CompletedComponents, 1)
            .map_err(back)?;
        if !first_component {
            checkpoint(Stage::ComponentReservation).map_err(back)?;
            first_component = true;
        }
        let record_id = narrow::<B::Error>(components.len())?;
        let mut members = backend.buffer::<Member<B>>(0).map_err(back)?;
        let mut external = backend.buffer::<u32>(0).map_err(back)?;
        for &v in raw[raw_id].members.iter() {
            backend.charge(Resource::SccWork, 1).map_err(back)?;
            let original = order[v as usize];
            let input = vtx(source, original as usize, backend)?;
            let ordinal = ordinal_by_rank[v as usize];
            let mut references = backend.buffer::<Reference<B>>(0).map_err(back)?;
            for j in edge_starts[v as usize]..edge_starts[v as usize + 1] {
                backend.charge(Resource::SccWork, 1).map_err(back)?;
                let stored = &edges[edge_order[j] as usize];
                let edge = edg(source, stored.source_edge as usize, backend)?;
                let target = match stored.target_rank {
                    Some(t) if component_by_rank[t as usize] as usize == raw_id => {
                        ReferenceTarget::Internal(ordinal_by_rank[t as usize])
                    }
                    Some(t) => {
                        let target_record = record_by_raw[component_by_rank[t as usize] as usize];
                        if target_record == u32::MAX {
                            return Err(sem(SemanticError::DependencyOrder));
                        }
                        external.push(target_record).map_err(back)?;
                        ReferenceTarget::External {
                            component: target_record,
                            entry: ordinal_by_rank[t as usize],
                        }
                    }
                    None => {
                        let EdgeTarget::OpenProtocol { disposition, .. } = edge.target else {
                            return Err(sem(SemanticError::MalformedEdge));
                        };
                        ReferenceTarget::Open(disposition)
                    }
                };
                backend
                    .charge(Resource::ComponentReferences, 1)
                    .map_err(back)?;
                let canonical = reference_bytes(source, edge, &target, &components, p, backend)?;
                if !first_reference {
                    checkpoint(Stage::FirstReference).map_err(back)?;
                    first_reference = true;
                }
                references
                    .push(Reference {
                        source_edge: stored.source_edge,
                        target,
                        canonical,
                    })
                    .map_err(back)?;
            }
            heap_sort(backend, &mut references, |backend, a, b| {
                backend.compare(&a.canonical, &b.canonical)
            })
            .map_err(back)?;
            for pair in references.windows(2) {
                if backend
                    .compare(&pair[0].canonical, &pair[1].canonical)
                    .map_err(back)?
                    == Ordering::Equal
                {
                    return Err(sem(SemanticError::DuplicateReference));
                }
            }
            backend
                .charge(Resource::DirectManifestRecords, references.len())
                .map_err(back)?;
            let manifest = manifest_bytes::<B>(&references, p, backend)?;
            backend
                .charge(Resource::ComponentMembers, 1)
                .map_err(back)?;
            let canonical = member_bytes::<B>(ordinal, input, &references, &manifest, p, backend)?;
            entry_by_source[original as usize] = Entry {
                component: record_id,
                ordinal,
            };
            members
                .push(Member {
                    source_vertex: original,
                    ordinal,
                    references,
                    direct_manifest: manifest,
                    canonical,
                })
                .map_err(back)?;
        }
        heap_sort(backend, &mut external, |backend, a, b| {
            backend.compare(
                &components[*a as usize].identity,
                &components[*b as usize].identity,
            )
        })
        .map_err(back)?;
        let mut distinct_external = backend.buffer::<u32>(external.len()).map_err(back)?;
        for &record in external.iter() {
            backend.visit_source(1).map_err(back)?;
            let distinct = match distinct_external.last().copied() {
                Some(prior) => backend.compare_u32(prior, record).map_err(back)? != Ordering::Equal,
                None => true,
            };
            if distinct {
                distinct_external.push(record).map_err(back)?;
            }
        }
        let required =
            component_size::<B>(&schema, &members, &distinct_external, &components, backend)?;
        backend
            .charge(Resource::ComponentCanonicalBytes, required)
            .map_err(back)?;
        let canonical = component_bytes::<B>(
            &schema,
            &members,
            &distinct_external,
            &components,
            p,
            backend,
        )?;
        let identity = component_identity::<B>(&schema, &canonical, p, backend)?;
        let fingerprint = backend
            .fingerprint(COMPONENT_ID_DOMAIN, &identity)
            .map_err(back)?;
        for prior in components.iter() {
            if backend
                .compare_digest(&prior.fingerprint, &fingerprint)
                .map_err(back)?
                == Ordering::Equal
                && backend.compare(&prior.identity, &identity).map_err(back)? != Ordering::Equal
            {
                return Err(sem(SemanticError::DigestCollision));
            }
        }
        if components.is_empty() {
            checkpoint(Stage::FirstComponentCanonicalization).map_err(back)?;
        }
        components
            .push(Component {
                members,
                external_dependencies: distinct_external,
                canonical,
                identity,
                fingerprint,
            })
            .map_err(back)?;
        record_by_raw[raw_id] = record_id;
    }
    // Exact reachability from retained callable bindings, not arena presence.
    let mut reached = backend.buffer::<bool>(n).map_err(back)?;
    for _ in 0..n {
        reached.push(false).map_err(back)?;
    }
    for r in 0..n {
        backend
            .charge(Resource::ReconstructionWork, 1)
            .map_err(back)?;
        if vtx(source, order[r] as usize, backend)?.kind == VertexKind::Callable {
            pending.push(narrow::<B::Error>(r)?).map_err(back)?;
        }
    }
    while let Some(v) = pending.pop().map_err(back)? {
        backend
            .charge(Resource::ReconstructionWork, 1)
            .map_err(back)?;
        if reached[v as usize] {
            continue;
        }
        reached[v as usize] = true;
        for j in starts[v as usize]..starts[v as usize + 1] {
            backend
                .charge(Resource::ReconstructionWork, 1)
                .map_err(back)?;
            pending.push(unique[j].to).map_err(back)?;
        }
    }
    for &is_reached in reached.iter() {
        backend
            .charge(Resource::ReconstructionWork, 1)
            .map_err(back)?;
        if !is_reached {
            return Err(sem(SemanticError::OrphanControl));
        }
    }
    let mut definitions = backend.buffer::<Definition<B>>(0).map_err(back)?;
    for &original in order.iter() {
        backend.visit_source(1).map_err(back)?;
        let input = vtx(source, original as usize, backend)?;
        let Some(definition) = input.definition else {
            continue;
        };
        let entry = entry_by_source[original as usize];
        backend.visit_source(2).map_err(back)?;
        let component = &components[entry.component as usize];
        let member = &component.members[entry.ordinal as usize];
        backend
            .charge(Resource::DirectManifestRecords, member.references.len())
            .map_err(back)?;
        backend
            .charge(Resource::BehaviorIdentities, 1)
            .map_err(back)?;
        let identity = behavior_identity::<B>(
            definition,
            input,
            &schema,
            &component.identity,
            entry.ordinal,
            &member.direct_manifest,
            p,
            backend,
        )?;
        if definitions.is_empty() {
            checkpoint(Stage::FirstBehaviorIdentity).map_err(back)?;
        }
        let fingerprint = backend
            .fingerprint(BEHAVIOR_DOMAIN, &identity)
            .map_err(back)?;
        for prior in definitions.iter() {
            if backend
                .compare_digest(&prior.fingerprint, &fingerprint)
                .map_err(back)?
                == Ordering::Equal
                && backend
                    .compare(&prior.behavior_identity, &identity)
                    .map_err(back)?
                    != Ordering::Equal
            {
                return Err(sem(SemanticError::DigestCollision));
            }
        }
        let required = summary_size::<B>(
            definition,
            input,
            &component.identity,
            &member.direct_manifest,
            &identity,
            backend,
        )?;
        backend
            .charge(Resource::CompletedSummaryCanonicalBytes, required)
            .map_err(back)?;
        let canonical_summary = definition_summary::<B>(
            definition,
            input,
            &component.identity,
            entry.ordinal,
            &member.direct_manifest,
            &identity,
            p,
            backend,
        )?;
        if definitions.is_empty() {
            checkpoint(Stage::FirstCompletedSummary).map_err(back)?;
        }
        definitions
            .push(Definition {
                source_vertex: original,
                entry,
                behavior_identity: identity,
                fingerprint,
                canonical_summary,
            })
            .map_err(back)?;
    }
    heap_sort(backend, &mut definitions, |backend, a, b| {
        backend.visit_source(2)?;
        backend.compare(
            source.vertex(a.source_vertex as usize).definition.unwrap(),
            source.vertex(b.source_vertex as usize).definition.unwrap(),
        )
    })
    .map_err(back)?;
    for pair in definitions.windows(2) {
        let left = vtx(source, pair[0].source_vertex as usize, backend)?;
        let right = vtx(source, pair[1].source_vertex as usize, backend)?;
        if backend
            .compare(left.definition.unwrap(), right.definition.unwrap())
            .map_err(back)?
            == Ordering::Equal
        {
            return Err(sem(SemanticError::DuplicateDefinition));
        }
    }
    Ok(Completion {
        schema,
        components,
        entry_by_source_vertex: entry_by_source,
        definitions,
    })
}

#[cfg(test)]
pub(crate) mod scheduler_tests;
