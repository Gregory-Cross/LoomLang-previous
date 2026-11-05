//! The pointer archive: one immutable byte string holding every completed
//! component once, with references between records as checked table numbers.
//!
//! Wire layout (PROPOSED, prototype profile only; all integers little-endian;
//! `blob` = u32 length + bytes; `count` = u32):
//!
//! ```text
//! archive    = magic "LOOMPTR0" | format u16 = 1 | profile u16
//!              | 9 x blob (schema parts, stored once)
//!              | count components | component* | count definitions | definition*
//! component  = count members | member* | count deps | u32 table number*
//! member     = kind u8 (1 callable, 2 control) | blob coordinate
//!              | blob refined summary | blob endpoint outcome
//!              | completeness u8 (1 exact, 2 component-backed + unknown u8, 3 conservative)
//!              | blob known failure cases | unknown u8 | count refs | reference*
//! reference  = variant u8 (1 internal, 2 external, 3 open) | edge kind u8
//!              | blob occurrence | arm flag u8 [+ u32] | count path | u16*
//!              | internal: member ordinal u32
//!              | external: component table number u32 | entry ordinal u32
//!              | open: disposition u8 | blob protocol
//! definition = blob definition | component table number u32 | entry ordinal u32
//! ```
//!
//! What is not stored, because it is determined: member ordinals (position),
//! each member's direct manifest (its reference list), component identities
//! (one per component row), and each definition's behavior identity and
//! completed summary (from its row and the member it names). Nothing is
//! deduplicated by content: two equal byte strings in two owners stay two.
//!
//! The decoder is length-first: every count and length is checked against the
//! remaining input and the caller's limits before anything is allocated or
//! copied. Table numbers are checked as they are read: an external target or
//! dependency must name an earlier component (dependency-first, so no cycle
//! can be expressed), and every entry must name an existing member.

use crate::model::*;

pub const MAGIC: &[u8; 8] = b"LOOMPTR0";
pub const FORMAT_VERSION: u16 = 1;

/// Caller-chosen decode limits. `needed` gives the exact fit of an archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_bytes: u64,
    pub max_components: u64,
    pub max_members: u64,
    pub max_references: u64,
    pub max_definitions: u64,
    pub max_field: u64,
}

impl Limits {
    pub const UNLIMITED: Self = Self {
        max_bytes: u64::MAX,
        max_components: u64::MAX,
        max_members: u64::MAX,
        max_references: u64::MAX,
        max_definitions: u64::MAX,
        max_field: u64::MAX,
    };

    /// The exact limits an encoded completion needs.
    pub fn needed(c: &Completion, encoded_len: usize) -> Self {
        let mut members = 0u64;
        let mut references = 0u64;
        let mut field = 0u64;
        let mut see = |b: &[u8]| field = field.max(b.len() as u64);
        for part in &c.profile.schema_parts {
            see(part);
        }
        for component in &c.components {
            members += component.members.len() as u64;
            for m in &component.members {
                references += m.references.len() as u64;
                see(&m.coordinate);
                see(&m.refined_summary);
                see(&m.endpoint_outcome);
                see(&m.may_failure.known_cases);
                for r in &m.references {
                    see(&r.occurrence);
                    if let Target::Open { protocol, .. } = &r.target {
                        see(protocol);
                    }
                }
            }
        }
        for d in &c.definitions {
            see(&d.definition);
        }
        Self {
            max_bytes: encoded_len as u64,
            max_components: c.components.len() as u64,
            max_members: members,
            max_references: references,
            max_definitions: c.definitions.len() as u64,
            max_field: field,
        }
    }
}

/// Byte accounting of one encoding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncodeStats {
    pub total: u64,
    pub header_and_schema: u64,
    pub component_table: u64,
    pub definition_table: u64,
    /// Bytes of opaque payload (coordinates, summaries, outcomes, failure
    /// cases, occurrences, paths, protocols, definitions, schema parts).
    pub opaque_payload: u64,
    /// Number of fixed 4-byte length, count and table-number fields; each
    /// would cost 4 more bytes under an 8-byte handle/length profile.
    pub u32_fields: u64,
}

struct Writer {
    out: Vec<u8>,
    opaque: u64,
    u32s: u64,
}

impl Writer {
    fn u8(&mut self, v: u8) {
        self.out.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.out.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.u32s += 1;
        self.out.extend_from_slice(&v.to_le_bytes());
    }
    fn count(&mut self, n: usize) -> Result<()> {
        self.u32(narrow(n)?);
        Ok(())
    }
    fn blob(&mut self, b: &[u8]) -> Result<()> {
        self.count(b.len())?;
        self.opaque += b.len() as u64;
        self.out.extend_from_slice(b);
        Ok(())
    }
}

pub fn encode(c: &Completion) -> Result<(Vec<u8>, EncodeStats)> {
    encode_inner(c, true)
}

/// Writes whatever table numbers it is given, even forward or self
/// references. Refusal controls only: the reader must refuse the result.
pub fn encode_unchecked(c: &Completion) -> Result<(Vec<u8>, EncodeStats)> {
    encode_inner(c, false)
}

fn encode_inner(c: &Completion, checked: bool) -> Result<(Vec<u8>, EncodeStats)> {
    let mut w = Writer {
        out: Vec::new(),
        opaque: 0,
        u32s: 0,
    };
    w.out.extend_from_slice(MAGIC);
    w.u16(FORMAT_VERSION);
    w.u16(c.profile.version);
    for part in &c.profile.schema_parts {
        w.blob(part)?;
    }
    let header = w.out.len() as u64;
    w.count(c.components.len())?;
    for (at, component) in c.components.iter().enumerate() {
        let at = narrow(at)?;
        w.count(component.members.len())?;
        for m in &component.members {
            w.u8(match m.kind {
                VertexKind::Callable => 1,
                VertexKind::Control => 2,
            });
            w.blob(&m.coordinate)?;
            w.blob(&m.refined_summary)?;
            w.blob(&m.endpoint_outcome)?;
            match m.completeness {
                Completeness::ExactAcyclic => w.u8(1),
                Completeness::ComponentBacked { unknown } => {
                    w.u8(2);
                    w.u8(u8::from(unknown));
                }
                Completeness::ConservativeUnknown => w.u8(3),
            }
            w.blob(&m.may_failure.known_cases)?;
            w.u8(u8::from(m.may_failure.contains_unknown));
            w.count(m.references.len())?;
            for r in &m.references {
                w.u8(match r.target {
                    Target::Internal { .. } => 1,
                    Target::External { .. } => 2,
                    Target::Open { .. } => 3,
                });
                w.u8(r.kind);
                w.blob(&r.occurrence)?;
                match r.candidate_arm {
                    Some(arm) => {
                        w.u8(1);
                        w.u32(arm);
                    }
                    None => w.u8(0),
                }
                w.count(r.callback_path.len())?;
                for step in &r.callback_path {
                    w.u16(*step);
                    w.opaque += 2;
                }
                match &r.target {
                    Target::Internal { ordinal } => w.u32(*ordinal),
                    Target::External { component, entry } => {
                        if checked && *component >= at {
                            return Err(Refusal::ForwardOrCyclicReference {
                                from: at,
                                to: *component,
                            });
                        }
                        w.u32(*component);
                        w.u32(*entry);
                    }
                    Target::Open {
                        disposition,
                        protocol,
                    } => {
                        w.u8(*disposition);
                        w.blob(protocol)?;
                    }
                }
            }
        }
        w.count(component.dependencies.len())?;
        for &d in &component.dependencies {
            w.u32(d);
        }
    }
    let after_components = w.out.len() as u64;
    w.count(c.definitions.len())?;
    for d in &c.definitions {
        w.blob(&d.definition)?;
        w.u32(d.component);
        w.u32(d.entry);
    }
    let total = w.out.len() as u64;
    let stats = EncodeStats {
        total,
        header_and_schema: header,
        component_table: after_components - header,
        definition_table: total - after_components,
        opaque_payload: w.opaque,
        u32_fields: w.u32s,
    };
    Ok((w.out, stats))
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    limits: Limits,
    members: u64,
    references: u64,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or(Refusal::Overflow)?;
        if end > self.bytes.len() {
            return Err(Refusal::Truncated {
                at: self.at,
                wanted: n,
            });
        }
        let slice = &self.bytes[self.at..end];
        self.at = end;
        Ok(slice)
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn flag(&mut self, what: &'static str) -> Result<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(Refusal::BadTag { what, value }),
        }
    }
    /// A count whose items occupy at least `min_item` bytes each: refused
    /// before any allocation if the remaining input cannot hold them.
    fn count(&mut self, what: &'static str, min_item: u64) -> Result<usize> {
        let count = u64::from(self.u32()?);
        let remaining = (self.bytes.len() - self.at) as u64;
        if count
            .checked_mul(min_item)
            .is_none_or(|need| need > remaining)
        {
            return Err(Refusal::CountExceedsInput { what, count });
        }
        usize::try_from(count).map_err(|_| Refusal::Overflow)
    }
    fn blob(&mut self) -> Result<Vec<u8>> {
        let len = u64::from(self.u32()?);
        if len > self.limits.max_field {
            return Err(Refusal::Budget {
                what: "field bytes",
                limit: self.limits.max_field,
                attempted: len,
            });
        }
        Ok(self
            .take(usize::try_from(len).map_err(|_| Refusal::Overflow)?)?
            .to_vec())
    }
    fn charge(what: &'static str, used: &mut u64, n: u64, limit: u64) -> Result<()> {
        let attempted = used.checked_add(n).ok_or(Refusal::Overflow)?;
        if attempted > limit {
            return Err(Refusal::Budget {
                what,
                limit,
                attempted,
            });
        }
        *used = attempted;
        Ok(())
    }
}

/// Decode with framing and local closure checks only. Use
/// `check::validate` (or `Archive::open`) before trusting the result.
pub fn decode(bytes: &[u8], limits: Limits) -> Result<Completion> {
    if bytes.len() as u64 > limits.max_bytes {
        return Err(Refusal::Budget {
            what: "archive bytes",
            limit: limits.max_bytes,
            attempted: bytes.len() as u64,
        });
    }
    let mut r = Reader {
        bytes,
        at: 0,
        limits,
        members: 0,
        references: 0,
    };
    if r.take(8)? != MAGIC {
        return Err(Refusal::BadMagic);
    }
    let format = r.u16()?;
    if format != FORMAT_VERSION {
        return Err(Refusal::UnsupportedFormat(format));
    }
    let version = r.u16()?;
    let mut parts: [Vec<u8>; 9] = Default::default();
    for part in &mut parts {
        *part = r.blob()?;
    }
    let profile = Profile {
        version,
        schema_parts: parts,
    };
    // Minimum encoded sizes: component 8 (two counts), member 23 (kind, three
    // blobs, completeness, cases blob, unknown, count), reference 15 (variant,
    // kind, occurrence blob, arm flag, path count, internal ordinal), definition 12.
    let count = r.count("components", 8)?;
    let mut used_components = 0u64;
    Reader::charge(
        "components",
        &mut used_components,
        count as u64,
        limits.max_components,
    )?;
    let mut components: Vec<Component> = Vec::with_capacity(count);
    for at in 0..count {
        let at = narrow(at)?;
        let member_count = r.count("members", 23)?;
        Reader::charge(
            "members",
            &mut r.members,
            member_count as u64,
            limits.max_members,
        )?;
        let mut members = Vec::with_capacity(member_count);
        for _ in 0..member_count {
            let kind = match r.u8()? {
                1 => VertexKind::Callable,
                2 => VertexKind::Control,
                value => {
                    return Err(Refusal::BadTag {
                        what: "vertex kind",
                        value,
                    });
                }
            };
            let coordinate = r.blob()?;
            let refined_summary = r.blob()?;
            let endpoint_outcome = r.blob()?;
            let completeness = match r.u8()? {
                1 => Completeness::ExactAcyclic,
                2 => Completeness::ComponentBacked {
                    unknown: r.flag("component-backed unknown")?,
                },
                3 => Completeness::ConservativeUnknown,
                value => {
                    return Err(Refusal::BadTag {
                        what: "completeness",
                        value,
                    });
                }
            };
            let known_cases = r.blob()?;
            let contains_unknown = r.flag("failure unknown")?;
            let ref_count = r.count("references", 15)?;
            Reader::charge(
                "references",
                &mut r.references,
                ref_count as u64,
                limits.max_references,
            )?;
            let mut references = Vec::with_capacity(ref_count);
            for _ in 0..ref_count {
                let variant = r.u8()?;
                let kind = r.u8()?;
                let occurrence = r.blob()?;
                let candidate_arm = if r.flag("candidate arm")? {
                    Some(r.u32()?)
                } else {
                    None
                };
                let steps = r.count("callback path", 2)?;
                let mut callback_path = Vec::with_capacity(steps);
                for _ in 0..steps {
                    callback_path.push(r.u16()?);
                }
                let target = match variant {
                    1 => Target::Internal {
                        ordinal: {
                            let ordinal = r.u32()?;
                            if ordinal as usize >= member_count {
                                return Err(Refusal::InternalOrdinalOutOfRange {
                                    component: at,
                                    member: narrow(members.len())?,
                                });
                            }
                            ordinal
                        },
                    },
                    2 => {
                        let component = r.u32()?;
                        let entry = r.u32()?;
                        if component >= at {
                            return Err(Refusal::ForwardOrCyclicReference {
                                from: at,
                                to: component,
                            });
                        }
                        if entry as usize >= components[component as usize].members.len() {
                            return Err(Refusal::EntryOutOfRange { component, entry });
                        }
                        Target::External { component, entry }
                    }
                    3 => {
                        let disposition = r.u8()?;
                        Target::Open {
                            disposition,
                            protocol: r.blob()?,
                        }
                    }
                    value => {
                        return Err(Refusal::BadTag {
                            what: "reference variant",
                            value,
                        });
                    }
                };
                references.push(Reference {
                    kind,
                    occurrence,
                    candidate_arm,
                    callback_path,
                    target,
                });
            }
            members.push(Member {
                kind,
                coordinate,
                refined_summary,
                endpoint_outcome,
                completeness,
                may_failure: MayFailure {
                    known_cases,
                    contains_unknown,
                },
                references,
            });
        }
        let dep_count = r.count("dependencies", 4)?;
        let mut dependencies = Vec::with_capacity(dep_count);
        for _ in 0..dep_count {
            let d = r.u32()?;
            if d >= at {
                return Err(Refusal::ForwardOrCyclicReference { from: at, to: d });
            }
            dependencies.push(d);
        }
        components.push(Component {
            members,
            dependencies,
        });
    }
    let def_count = r.count("definitions", 12)?;
    let mut used_definitions = 0u64;
    Reader::charge(
        "definitions",
        &mut used_definitions,
        def_count as u64,
        limits.max_definitions,
    )?;
    let mut definitions = Vec::with_capacity(def_count);
    for i in 0..def_count {
        let definition = r.blob()?;
        let component = r.u32()?;
        let entry = r.u32()?;
        let ok = components
            .get(component as usize)
            .is_some_and(|c| (entry as usize) < c.members.len());
        if !ok {
            return Err(Refusal::DefinitionBindingMismatch {
                definition: narrow(i)?,
            });
        }
        definitions.push(Definition {
            definition,
            component,
            entry,
        });
    }
    if r.at != bytes.len() {
        return Err(Refusal::TrailingBytes { at: r.at });
    }
    Ok(Completion {
        profile,
        components,
        definitions,
    })
}
