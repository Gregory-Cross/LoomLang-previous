//! The current ("v1", V4-profile) EA-4-B byte records as a function of the
//! pointer graph, without ever building them unless asked to.
//!
//! Byte layout source: `src/compiler/effect_resolution/completed_behavior.rs`
//! (`len`, `framed`, `path`, `completeness`, `failures`, `schema`,
//! `reference_bytes`, `manifest_bytes`, `member_bytes`, `component_bytes`,
//! `component_identity`, `behavior_identity`, `definition_summary`, and the
//! charge amounts `component_size` / `summary_size`).
//!
//! Three things are provided for every record kind:
//! * an exact size, by dynamic programming over the component table;
//! * a byte stream produced by an explicit stack (bounded depth, no
//!   recursion), used for lazy lexicographic comparison, streaming digests,
//!   streaming equality against existing bytes, and (capped) materialization;
//! * the V4 meter's charge sequence, to replay its refusal points.

use crate::model::*;
use std::cmp::Ordering;

pub const SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-schema";
pub const COMPONENT_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.completed-component";
pub const COMPONENT_ID_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.component-identity";
pub const REFERENCE_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.completed-reference";
pub const SUMMARY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.definition-summary";
pub const BEHAVIOR_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-identity";
pub const MEMBER_GRAMMAR: &[u8] = b"ea4b.completed-member.v1";
pub const MANIFEST_GRAMMAR: &[u8] = b"ea4b.direct-manifest.v1";
pub const FAILURE_GRAMMAR: &[u8] = b"ea4b.may-failure.v1";

/// The V4 meter's default local limits for the two canonical-byte counters
/// (`Ea4bBudgets::default`): placeholders under review, used here only to
/// replay where the current format refuses.
pub const V4_COMPONENT_CANONICAL_BYTES_LIMIT: u64 = 128 * 1024 * 1024;
pub const V4_COMPLETED_SUMMARY_CANONICAL_BYTES_LIMIT: u64 = 64 * 1024 * 1024;

fn frame(len: u64) -> Result<u64> {
    add(8, len)
}
fn frame_of(bytes: &[u8]) -> Result<u64> {
    frame(bytes.len() as u64)
}

pub fn schema_bytes(profile: &Profile) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(SCHEMA_DOMAIN.len() as u64).to_le_bytes());
    out.extend_from_slice(SCHEMA_DOMAIN);
    out.extend_from_slice(&profile.version.to_le_bytes());
    for part in &profile.schema_parts {
        out.extend_from_slice(&(part.len() as u64).to_le_bytes());
        out.extend_from_slice(part);
    }
    out
}

fn completeness_size(c: Completeness) -> u64 {
    if matches!(c, Completeness::ComponentBacked { .. }) {
        2
    } else {
        1
    }
}

fn failure_size(f: &MayFailure) -> Result<u64> {
    add(
        add(frame_of(FAILURE_GRAMMAR)?, 8)?,
        add(f.known_cases.len() as u64, 1)?,
    )
}

/// Exact v1 sizes of every component canonical record and component identity,
/// built in table order. A component may only point below itself.
#[derive(Clone, Debug)]
pub struct Sizes {
    pub schema: Vec<u8>,
    pub canonical: Vec<u64>,
    pub identity: Vec<u64>,
}

impl Sizes {
    pub fn new(profile: &Profile) -> Self {
        Self {
            schema: schema_bytes(profile),
            canonical: Vec::new(),
            identity: Vec::new(),
        }
    }

    pub fn for_completion(c: &Completion) -> Result<Self> {
        let mut sizes = Self::new(&c.profile);
        for component in &c.components {
            sizes.push(component)?;
        }
        Ok(sizes)
    }

    fn identity_of(&self, from: u32, to: u32) -> Result<u64> {
        if to >= from {
            return Err(Refusal::ForwardOrCyclicReference { from, to });
        }
        Ok(self.identity[to as usize])
    }

    pub fn reference(&self, at: u32, r: &Reference) -> Result<u64> {
        let mut size = add(frame_of(REFERENCE_DOMAIN)?, 4)?;
        size = add(size, frame_of(&r.occurrence)?)?;
        size = add(size, if r.candidate_arm.is_some() { 5 } else { 1 })?;
        size = add(size, add(8, 2 * r.callback_path.len() as u64)?)?;
        let target = match &r.target {
            Target::Internal { .. } => 4,
            Target::External { component, .. } => {
                add(frame(self.identity_of(at, *component)?)?, 4)?
            }
            Target::Open { protocol, .. } => add(1, frame_of(protocol)?)?,
        };
        add(size, target)
    }

    pub fn manifest(&self, at: u32, m: &Member) -> Result<u64> {
        let mut size = add(frame_of(MANIFEST_GRAMMAR)?, 10)?;
        for r in &m.references {
            size = add(size, frame(self.reference(at, r)?)?)?;
        }
        Ok(size)
    }

    pub fn member(&self, at: u32, m: &Member) -> Result<u64> {
        let mut size = add(frame_of(MEMBER_GRAMMAR)?, 2 + 4 + 1)?;
        size = add(size, frame_of(&m.coordinate)?)?;
        size = add(size, frame_of(&m.refined_summary)?)?;
        size = add(size, frame_of(&m.endpoint_outcome)?)?;
        size = add(size, completeness_size(m.completeness))?;
        size = add(size, failure_size(&m.may_failure)?)?;
        size = add(size, 8)?;
        for r in &m.references {
            size = add(size, frame(self.reference(at, r)?)?)?;
        }
        add(size, frame(self.manifest(at, m)?)?)
    }

    /// Append the next component's sizes. Its targets must already be sized.
    pub fn push(&mut self, c: &Component) -> Result<()> {
        let at = narrow(self.canonical.len())?;
        let schema = frame(self.schema.len() as u64)?;
        let mut canonical = add(add(frame_of(COMPONENT_DOMAIN)?, 2)?, schema)?;
        canonical = add(canonical, 8)?;
        for m in &c.members {
            canonical = add(canonical, frame(self.member(at, m)?)?)?;
        }
        canonical = add(canonical, 8)?;
        for &d in &c.dependencies {
            canonical = add(canonical, frame(self.identity_of(at, d)?)?)?;
        }
        let identity = add(
            add(add(frame_of(COMPONENT_ID_DOMAIN)?, 2)?, schema)?,
            frame(canonical)?,
        )?;
        self.canonical.push(canonical);
        self.identity.push(identity);
        Ok(())
    }
}

/// A borrowed view: the profile, a sized prefix of the component table and
/// (optionally) the definition table.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub profile: &'a Profile,
    pub components: &'a [Component],
    pub definitions: &'a [Definition],
    pub sizes: &'a Sizes,
}

impl<'a> View<'a> {
    pub fn new(c: &'a Completion, sizes: &'a Sizes) -> Result<Self> {
        Self::prefix(&c.profile, &c.components, &c.definitions, sizes)
    }

    pub fn prefix(
        profile: &'a Profile,
        components: &'a [Component],
        definitions: &'a [Definition],
        sizes: &'a Sizes,
    ) -> Result<Self> {
        if sizes.canonical.len() < components.len() {
            return Err(Refusal::IndexOutOfRange);
        }
        Ok(Self {
            profile,
            components,
            definitions,
            sizes,
        })
    }

    fn definition(&self, d: u32) -> Result<(&'a Definition, &'a Member)> {
        let def = self
            .definitions
            .get(d as usize)
            .ok_or(Refusal::IndexOutOfRange)?;
        let member = self
            .components
            .get(def.component as usize)
            .and_then(|c| c.members.get(def.entry as usize))
            .ok_or(Refusal::DefinitionBindingMismatch { definition: d })?;
        Ok((def, member))
    }

    pub fn behavior_size(&self, d: u32) -> Result<u64> {
        let (def, m) = self.definition(d)?;
        let s = self.sizes;
        let mut size = add(frame_of(BEHAVIOR_DOMAIN)?, 2)?;
        size = add(size, frame(s.schema.len() as u64)?)?;
        size = add(size, frame(s.identity[def.component as usize])?)?;
        size = add(size, 4)?;
        size = add(size, frame_of(&def.definition)?)?;
        size = add(size, frame_of(&m.refined_summary)?)?;
        size = add(size, frame_of(&m.endpoint_outcome)?)?;
        size = add(size, failure_size(&m.may_failure)?)?;
        add(size, frame(s.manifest(def.component, m)?)?)
    }

    pub fn summary_size(&self, d: u32) -> Result<u64> {
        let (def, m) = self.definition(d)?;
        let s = self.sizes;
        let mut size = add(frame_of(SUMMARY_DOMAIN)?, 2)?;
        size = add(size, frame_of(&def.definition)?)?;
        size = add(size, frame_of(&m.refined_summary)?)?;
        size = add(size, frame_of(&m.endpoint_outcome)?)?;
        size = add(size, completeness_size(m.completeness))?;
        size = add(size, frame(s.identity[def.component as usize])?)?;
        size = add(size, 4)?;
        size = add(size, frame(s.manifest(def.component, m)?)?)?;
        size = add(size, failure_size(&m.may_failure)?)?;
        add(size, frame(self.behavior_size(d)?)?)
    }

    pub fn size(&self, rec: Rec<'a>) -> Result<u64> {
        let s = self.sizes;
        match rec {
            Rec::ComponentCanonical(c) => s.canonical.get(c as usize).copied(),
            Rec::ComponentIdentity(c) => s.identity.get(c as usize).copied(),
            Rec::Member { at, member, .. } => return s.member(at, member),
            Rec::Reference { at, reference } => return s.reference(at, reference),
            Rec::Manifest { at, member } => return s.manifest(at, member),
            Rec::BehaviorIdentity(d) => return self.behavior_size(d),
            Rec::Summary(d) => return self.summary_size(d),
        }
        .ok_or(Refusal::IndexOutOfRange)
    }
}

/// A v1 record named by the pointer graph. `at` is the table number of the
/// component that owns a member, reference or manifest.
#[derive(Clone, Copy)]
pub enum Rec<'a> {
    ComponentCanonical(u32),
    ComponentIdentity(u32),
    Member {
        at: u32,
        ordinal: u32,
        member: &'a Member,
    },
    Reference {
        at: u32,
        reference: &'a Reference,
    },
    Manifest {
        at: u32,
        member: &'a Member,
    },
    BehaviorIdentity(u32),
    Summary(u32),
}

impl Rec<'_> {
    /// Same record of the same view, hence the same bytes. Pointer identity
    /// for borrowed members and references; table numbers otherwise.
    pub fn same(&self, other: &Rec<'_>) -> bool {
        match (self, other) {
            (Rec::ComponentCanonical(a), Rec::ComponentCanonical(b))
            | (Rec::ComponentIdentity(a), Rec::ComponentIdentity(b))
            | (Rec::BehaviorIdentity(a), Rec::BehaviorIdentity(b))
            | (Rec::Summary(a), Rec::Summary(b)) => a == b,
            (
                Rec::Member {
                    ordinal: a,
                    member: x,
                    ..
                },
                Rec::Member {
                    ordinal: b,
                    member: y,
                    ..
                },
            ) => a == b && std::ptr::eq(*x, *y),
            (Rec::Reference { reference: x, .. }, Rec::Reference { reference: y, .. }) => {
                std::ptr::eq(*x, *y)
            }
            (Rec::Manifest { member: x, .. }, Rec::Manifest { member: y, .. }) => {
                std::ptr::eq(*x, *y)
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
enum Item<'a> {
    Bytes(&'a [u8]),
    Small([u8; 8], u8),
    Expand(Rec<'a>),
}

/// One emitted piece of a v1 record.
#[derive(Clone, Copy)]
pub enum Chunk<'a> {
    Bytes(&'a [u8]),
    Small([u8; 8], u8),
}

impl Chunk<'_> {
    pub fn as_slice(&self) -> &[u8] {
        match self {
            Chunk::Bytes(b) => b,
            Chunk::Small(buf, len) => &buf[..*len as usize],
        }
    }
}

fn small(bytes: &[u8]) -> Item<'static> {
    let mut buf = [0u8; 8];
    buf[..bytes.len()].copy_from_slice(bytes);
    Item::Small(buf, bytes.len() as u8)
}
fn small_len(n: u64) -> Item<'static> {
    Item::Small(n.to_le_bytes(), 8)
}

struct Frame<'a> {
    items: Vec<Item<'a>>,
    next: usize,
}

/// The v1 byte stream of one record, produced with an explicit stack.
pub struct Stream<'a> {
    view: View<'a>,
    stack: Vec<Frame<'a>>,
    /// Deepest stack seen; the nesting depth is bounded by the dependency
    /// chain length, not by the expanded size.
    pub max_depth: usize,
}

impl<'a> Stream<'a> {
    pub fn new(view: View<'a>, rec: Rec<'a>) -> Result<Self> {
        let mut stream = Self {
            view,
            stack: Vec::new(),
            max_depth: 0,
        };
        let items = stream.items(rec)?;
        stream.stack.push(Frame { items, next: 0 });
        Ok(stream)
    }

    fn framed_slice(items: &mut Vec<Item<'a>>, bytes: &'a [u8]) {
        items.push(small_len(bytes.len() as u64));
        items.push(Item::Bytes(bytes));
    }

    fn framed_rec(&self, items: &mut Vec<Item<'a>>, rec: Rec<'a>) -> Result<()> {
        items.push(small_len(self.view.size(rec)?));
        items.push(Item::Expand(rec));
        Ok(())
    }

    fn failure(items: &mut Vec<Item<'a>>, f: &'a MayFailure) {
        Self::framed_slice(items, FAILURE_GRAMMAR);
        items.push(small_len(f.known_cases.len() as u64));
        items.push(Item::Bytes(&f.known_cases));
        items.push(small(&[u8::from(f.contains_unknown)]));
    }

    fn completeness(items: &mut Vec<Item<'a>>, c: Completeness) {
        items.push(match c {
            Completeness::ExactAcyclic => small(&[1]),
            Completeness::ComponentBacked { unknown } => small(&[2, u8::from(unknown)]),
            Completeness::ConservativeUnknown => small(&[3]),
        });
    }

    fn component(&self, c: u32) -> Result<&'a Component> {
        self.view
            .components
            .get(c as usize)
            .ok_or(Refusal::IndexOutOfRange)
    }

    fn items(&self, rec: Rec<'a>) -> Result<Vec<Item<'a>>> {
        let v = self.view;
        let ver = small(&v.profile.version.to_le_bytes());
        let schema: &'a [u8] = &v.sizes.schema;
        let mut items = Vec::new();
        match rec {
            Rec::ComponentCanonical(c) => {
                let component = self.component(c)?;
                Self::framed_slice(&mut items, COMPONENT_DOMAIN);
                items.push(ver);
                Self::framed_slice(&mut items, schema);
                items.push(small_len(component.members.len() as u64));
                for (ordinal, member) in component.members.iter().enumerate() {
                    let ordinal = narrow(ordinal)?;
                    self.framed_rec(
                        &mut items,
                        Rec::Member {
                            at: c,
                            ordinal,
                            member,
                        },
                    )?;
                }
                items.push(small_len(component.dependencies.len() as u64));
                for &d in &component.dependencies {
                    if d >= c {
                        return Err(Refusal::ForwardOrCyclicReference { from: c, to: d });
                    }
                    self.framed_rec(&mut items, Rec::ComponentIdentity(d))?;
                }
            }
            Rec::ComponentIdentity(c) => {
                self.component(c)?;
                Self::framed_slice(&mut items, COMPONENT_ID_DOMAIN);
                items.push(ver);
                Self::framed_slice(&mut items, schema);
                self.framed_rec(&mut items, Rec::ComponentCanonical(c))?;
            }
            Rec::Member {
                at,
                ordinal,
                member,
            } => {
                Self::framed_slice(&mut items, MEMBER_GRAMMAR);
                items.push(ver);
                items.push(small(&ordinal.to_le_bytes()));
                items.push(small(&[match member.kind {
                    VertexKind::Callable => 1,
                    VertexKind::Control => 2,
                }]));
                Self::framed_slice(&mut items, &member.coordinate);
                Self::framed_slice(&mut items, &member.refined_summary);
                Self::framed_slice(&mut items, &member.endpoint_outcome);
                Self::completeness(&mut items, member.completeness);
                Self::failure(&mut items, &member.may_failure);
                items.push(small_len(member.references.len() as u64));
                for reference in &member.references {
                    self.framed_rec(&mut items, Rec::Reference { at, reference })?;
                }
                self.framed_rec(&mut items, Rec::Manifest { at, member })?;
            }
            Rec::Reference { at, reference } => {
                Self::framed_slice(&mut items, REFERENCE_DOMAIN);
                items.push(ver);
                let variant = match reference.target {
                    Target::Internal { .. } => 1,
                    Target::External { .. } => 2,
                    Target::Open { .. } => 3,
                };
                items.push(small(&[variant, reference.kind]));
                Self::framed_slice(&mut items, &reference.occurrence);
                items.push(match reference.candidate_arm {
                    Some(arm) => {
                        let a = arm.to_le_bytes();
                        small(&[1, a[0], a[1], a[2], a[3]])
                    }
                    None => small(&[0]),
                });
                items.push(small_len(reference.callback_path.len() as u64));
                for step in &reference.callback_path {
                    items.push(small(&step.to_le_bytes()));
                }
                match &reference.target {
                    Target::Internal { ordinal } => items.push(small(&ordinal.to_le_bytes())),
                    Target::External { component, entry } => {
                        if *component >= at {
                            return Err(Refusal::ForwardOrCyclicReference {
                                from: at,
                                to: *component,
                            });
                        }
                        self.framed_rec(&mut items, Rec::ComponentIdentity(*component))?;
                        items.push(small(&entry.to_le_bytes()));
                    }
                    Target::Open {
                        disposition,
                        protocol,
                    } => {
                        items.push(small(&[*disposition]));
                        Self::framed_slice(&mut items, protocol);
                    }
                }
            }
            Rec::Manifest { at, member } => {
                Self::framed_slice(&mut items, MANIFEST_GRAMMAR);
                items.push(ver);
                items.push(small_len(member.references.len() as u64));
                for reference in &member.references {
                    self.framed_rec(&mut items, Rec::Reference { at, reference })?;
                }
            }
            Rec::BehaviorIdentity(d) => {
                let (def, m) = v.definition(d)?;
                Self::framed_slice(&mut items, BEHAVIOR_DOMAIN);
                items.push(ver);
                Self::framed_slice(&mut items, schema);
                self.framed_rec(&mut items, Rec::ComponentIdentity(def.component))?;
                items.push(small(&def.entry.to_le_bytes()));
                Self::framed_slice(&mut items, &def.definition);
                Self::framed_slice(&mut items, &m.refined_summary);
                Self::framed_slice(&mut items, &m.endpoint_outcome);
                Self::failure(&mut items, &m.may_failure);
                self.framed_rec(
                    &mut items,
                    Rec::Manifest {
                        at: def.component,
                        member: m,
                    },
                )?;
            }
            Rec::Summary(d) => {
                let (def, m) = v.definition(d)?;
                Self::framed_slice(&mut items, SUMMARY_DOMAIN);
                items.push(ver);
                Self::framed_slice(&mut items, &def.definition);
                Self::framed_slice(&mut items, &m.refined_summary);
                Self::framed_slice(&mut items, &m.endpoint_outcome);
                Self::completeness(&mut items, m.completeness);
                self.framed_rec(&mut items, Rec::ComponentIdentity(def.component))?;
                items.push(small(&def.entry.to_le_bytes()));
                self.framed_rec(
                    &mut items,
                    Rec::Manifest {
                        at: def.component,
                        member: m,
                    },
                )?;
                Self::failure(&mut items, &m.may_failure);
                self.framed_rec(&mut items, Rec::BehaviorIdentity(d))?;
            }
        }
        Ok(items)
    }

    /// If the next item (after closing finished frames) is a whole nested
    /// record, name it without expanding it.
    fn peek_record(&mut self) -> Option<Rec<'a>> {
        while let Some(frame) = self.stack.last() {
            if frame.next < frame.items.len() {
                return match frame.items[frame.next] {
                    Item::Expand(rec) => Some(rec),
                    _ => None,
                };
            }
            self.stack.pop();
        }
        None
    }

    /// Consume the nested record `peek_record` named, without expanding it.
    fn skip_record(&mut self) {
        if let Some(frame) = self.stack.last_mut() {
            frame.next += 1;
        }
    }

    /// The next non-empty piece of the record, or `None` at its end.
    pub fn next_chunk(&mut self) -> Result<Option<Chunk<'a>>> {
        loop {
            let Some(frame) = self.stack.last_mut() else {
                return Ok(None);
            };
            if frame.next == frame.items.len() {
                self.stack.pop();
                continue;
            }
            let item = frame.items[frame.next];
            frame.next += 1;
            match item {
                Item::Bytes(b) if b.is_empty() => continue,
                Item::Bytes(b) => return Ok(Some(Chunk::Bytes(b))),
                Item::Small(buf, len) => return Ok(Some(Chunk::Small(buf, len))),
                Item::Expand(rec) => {
                    let items = self.items(rec)?;
                    self.stack.push(Frame { items, next: 0 });
                    self.max_depth = self.max_depth.max(self.stack.len());
                }
            }
        }
    }
}

/// Work of the lazy comparisons on this thread: calls, bytes examined, and
/// the largest single comparison. A real implementation would charge these;
/// here they are reported, and one comparison is bounded by `COMPARE_LIMIT`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompareStats {
    pub calls: u64,
    /// Bytes actually examined (per side).
    pub bytes: u64,
    pub max_bytes: u64,
    /// Bytes skipped because both sides were the same shared record at the
    /// same offset (identical by construction, never examined).
    pub skipped_bytes: u64,
}

/// One lazy comparison may examine at most this many bytes per side before
/// it refuses (fail closed) rather than degrade into the expansion it avoids.
pub const COMPARE_LIMIT: u64 = 1 << 30;

thread_local! {
    static COMPARE_STATS: std::cell::Cell<CompareStats> =
        const { std::cell::Cell::new(CompareStats { calls: 0, bytes: 0, max_bytes: 0, skipped_bytes: 0 }) };
}

/// Return and reset this thread's comparison statistics.
pub fn take_compare_stats() -> CompareStats {
    COMPARE_STATS.with(|s| s.replace(CompareStats::default()))
}

/// Lexicographic comparison of two v1 records (as the kernel's `compare`,
/// i.e. `[u8]::cmp`), stopping at the first difference.
///
/// Shared records are not re-read: whenever both sides stand at the start of
/// the same nested record (same table entry or same borrowed member or
/// reference, hence identical bytes at the same offset) that record is
/// skipped on both sides. The cost then follows the bytes that differ in
/// structure, not the expanded size.
pub fn compare(view: View<'_>, a: Rec<'_>, b: Rec<'_>) -> Result<Ordering> {
    let mut examined = 0u64;
    let mut skipped = 0u64;
    let result = if a.same(&b) {
        Ok(Ordering::Equal)
    } else {
        compare_inner(view, a, b, &mut examined, &mut skipped)
    };
    COMPARE_STATS.with(|s| {
        let mut stats = s.get();
        stats.calls += 1;
        stats.bytes = stats.bytes.saturating_add(examined);
        stats.max_bytes = stats.max_bytes.max(examined);
        stats.skipped_bytes = stats.skipped_bytes.saturating_add(skipped);
        s.set(stats);
    });
    result
}

fn compare_inner(
    view: View<'_>,
    a: Rec<'_>,
    b: Rec<'_>,
    examined: &mut u64,
    skipped: &mut u64,
) -> Result<Ordering> {
    let mut left = Stream::new(view, a)?;
    let mut right = Stream::new(view, b)?;
    // Both sides start at a record boundary and advance in lockstep, so
    // whenever both have consumed their current chunk they are at the same
    // byte offset and may skip a common nested record.
    let skip_common = |left: &mut Stream, right: &mut Stream, skipped: &mut u64| -> Result<()> {
        while let (Some(x), Some(y)) = (left.peek_record(), right.peek_record()) {
            if !x.same(&y) {
                break;
            }
            *skipped = skipped.saturating_add(view.size(x)?);
            left.skip_record();
            right.skip_record();
        }
        Ok(())
    };
    skip_common(&mut left, &mut right, skipped)?;
    let (mut lc, mut lo): (Option<Chunk>, usize) = (left.next_chunk()?, 0);
    let (mut rc, mut ro): (Option<Chunk>, usize) = (right.next_chunk()?, 0);
    loop {
        match (&lc, &rc) {
            (None, None) => return Ok(Ordering::Equal),
            (None, Some(_)) => return Ok(Ordering::Less),
            (Some(_), None) => return Ok(Ordering::Greater),
            (Some(l), Some(r)) => {
                let ls = &l.as_slice()[lo..];
                let rs = &r.as_slice()[ro..];
                let n = ls.len().min(rs.len());
                match ls[..n].cmp(&rs[..n]) {
                    Ordering::Equal => {}
                    other => {
                        let at = ls[..n]
                            .iter()
                            .zip(&rs[..n])
                            .take_while(|(x, y)| x == y)
                            .count();
                        *examined += at as u64 + 1;
                        return Ok(other);
                    }
                }
                *examined += n as u64;
                if *examined > COMPARE_LIMIT {
                    return Err(Refusal::Budget {
                        what: "lazy comparison bytes",
                        limit: COMPARE_LIMIT,
                        attempted: *examined,
                    });
                }
                lo += n;
                ro += n;
                let left_done = lo == l.as_slice().len();
                let right_done = ro == r.as_slice().len();
                if left_done && right_done {
                    skip_common(&mut left, &mut right, skipped)?;
                }
                if left_done {
                    lc = left.next_chunk()?;
                    lo = 0;
                }
                if right_done {
                    rc = right.next_chunk()?;
                    ro = 0;
                }
            }
        }
    }
}

/// The kernel's `compare_framed` on two plain byte strings: the 8-byte
/// little-endian length prefixes are compared as bytes first.
pub fn compare_framed(a: &[u8], b: &[u8]) -> Ordering {
    let la = (a.len() as u64).to_le_bytes();
    let lb = (b.len() as u64).to_le_bytes();
    la.cmp(&lb).then_with(|| a.cmp(b))
}

/// Does the record unfold to exactly `bytes`? Streams; never materializes.
pub fn equals_bytes(view: View<'_>, rec: Rec<'_>, bytes: &[u8]) -> Result<bool> {
    if view.size(rec)? != bytes.len() as u64 {
        return Ok(false);
    }
    let mut stream = Stream::new(view, rec)?;
    let mut at = 0usize;
    while let Some(chunk) = stream.next_chunk()? {
        let s = chunk.as_slice();
        let end = at.checked_add(s.len()).ok_or(Refusal::Overflow)?;
        if end > bytes.len() || &bytes[at..end] != s {
            return Ok(false);
        }
        at = end;
    }
    Ok(at == bytes.len())
}

/// Build the bytes, refusing before allocation when the exact size exceeds
/// `cap`.
pub fn materialize(view: View<'_>, rec: Rec<'_>, cap: u64) -> Result<Vec<u8>> {
    let size = view.size(rec)?;
    if size > cap {
        return Err(Refusal::Budget {
            what: "v1 materialization bytes",
            limit: cap,
            attempted: size,
        });
    }
    let mut out = Vec::with_capacity(usize::try_from(size).map_err(|_| Refusal::Overflow)?);
    let mut stream = Stream::new(view, rec)?;
    while let Some(chunk) = stream.next_chunk()? {
        out.extend_from_slice(chunk.as_slice());
    }
    if out.len() as u64 != size {
        return Err(Refusal::Overflow);
    }
    Ok(out)
}

/// The V4 adapter's `stable_fingerprint` (four FNV-style lanes with the byte
/// index mixed in), fed incrementally.
#[derive(Clone)]
pub struct Fingerprint {
    lanes: [u64; 4],
    index: u64,
}

impl Default for Fingerprint {
    fn default() -> Self {
        Self::new()
    }
}

impl Fingerprint {
    pub fn new() -> Self {
        Self {
            lanes: [
                0xcbf29ce484222325,
                0x84222325cbf29ce4,
                0x9e3779b185ebca87,
                0xd6e8feb86659fd93,
            ],
            index: 0,
        }
    }
    pub fn update(&mut self, bytes: &[u8]) {
        const PRIME: u64 = 0x100000001b3;
        for &byte in bytes {
            for (lane_index, lane) in self.lanes.iter_mut().enumerate() {
                *lane ^= u64::from(byte).wrapping_add(self.index << (lane_index + 1));
                *lane = lane.wrapping_mul(PRIME);
            }
            self.index = self.index.wrapping_add(1);
        }
    }
    pub fn finish(&self) -> [u64; 4] {
        self.lanes
    }
}

/// `stable_fingerprint(domain, v1 bytes of rec)`, streamed.
pub fn fingerprint(view: View<'_>, domain: &[u8], rec: Rec<'_>) -> Result<[u64; 4]> {
    let mut f = Fingerprint::new();
    f.update(domain);
    let mut stream = Stream::new(view, rec)?;
    while let Some(chunk) = stream.next_chunk()? {
        f.update(chunk.as_slice());
    }
    Ok(f.finish())
}

/// The two canonical-byte charges the V4 meter makes, in the kernel's order:
/// one `ComponentCanonicalBytes` charge per component in table (schedule)
/// order, then one `CompletedSummaryCanonicalBytes` charge per callable in
/// coordinate order (the kernel's `order`, not the final definition order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charges {
    pub component: Vec<u64>,
    /// (definition index, summary bytes) in charge order.
    pub summary: Vec<(u32, u64)>,
}

impl Charges {
    pub fn of(view: View<'_>) -> Result<Self> {
        let component = view.sizes.canonical[..view.components.len()].to_vec();
        let mut by_coordinate: Vec<u32> = (0..narrow(view.definitions.len())?).collect();
        let mut keyed = Vec::with_capacity(by_coordinate.len());
        for &d in &by_coordinate {
            let (_, m) = view.definition(d)?;
            keyed.push((m.coordinate.as_slice(), d));
        }
        keyed.sort();
        by_coordinate = keyed.into_iter().map(|(_, d)| d).collect();
        let mut summary = Vec::with_capacity(by_coordinate.len());
        for d in by_coordinate {
            summary.push((d, view.summary_size(d)?));
        }
        Ok(Self { component, summary })
    }

    pub fn component_total(&self) -> Result<u64> {
        self.component.iter().try_fold(0u64, |a, &b| add(a, b))
    }
    pub fn summary_total(&self) -> Result<u64> {
        self.summary.iter().try_fold(0u64, |a, &(_, b)| add(a, b))
    }

    /// Replay the two local guards: the first charge that would exceed its
    /// limit refuses; everything after it is not reached.
    pub fn replay(&self, component_limit: u64, summary_limit: u64) -> Result<Replay> {
        let mut used = 0u64;
        for (i, &amount) in self.component.iter().enumerate() {
            let attempted = add(used, amount)?;
            if attempted > component_limit {
                return Ok(Replay::Refused {
                    resource: "ComponentCanonicalBytes",
                    index: i,
                    accepted: used,
                    amount,
                    attempted,
                    limit: component_limit,
                });
            }
            used = attempted;
        }
        let component_used = used;
        let mut used = 0u64;
        for (i, &(_, amount)) in self.summary.iter().enumerate() {
            let attempted = add(used, amount)?;
            if attempted > summary_limit {
                return Ok(Replay::Refused {
                    resource: "CompletedSummaryCanonicalBytes",
                    index: i,
                    accepted: used,
                    amount,
                    attempted,
                    limit: summary_limit,
                });
            }
            used = attempted;
        }
        Ok(Replay::Accepted {
            component: component_used,
            summary: used,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Replay {
    Accepted {
        component: u64,
        summary: u64,
    },
    Refused {
        resource: &'static str,
        index: usize,
        accepted: u64,
        amount: u64,
        attempted: u64,
        limit: u64,
    },
}
