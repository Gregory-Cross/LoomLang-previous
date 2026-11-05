//! A plain, bounded file format for `SourceGraph` (the kernel input), so that
//! graphs captured from the real compiler route can be replayed by this crate
//! alone. Layout: magic "LOOMSRC0", profile (u16 version, 9 blobs), u32 vertex
//! count, vertices, u32 edge count, edges; little-endian; blob = u32 length +
//! bytes. This is a test fixture container, not a proposed compiler format.

use crate::model::*;

pub const MAGIC: &[u8; 8] = b"LOOMSRC0";

fn blob(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
}

fn completeness_tag(c: Completeness) -> u8 {
    match c {
        Completeness::ExactAcyclic => 1,
        Completeness::ComponentBacked { unknown: false } => 2,
        Completeness::ComponentBacked { unknown: true } => 3,
        Completeness::ConservativeUnknown => 4,
    }
}

fn failure(out: &mut Vec<u8>, f: &MayFailure) {
    blob(out, &f.known_cases);
    out.push(u8::from(f.contains_unknown));
}

pub fn write(s: &SourceGraph) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&s.profile.version.to_le_bytes());
    for part in &s.profile.schema_parts {
        blob(&mut out, part);
    }
    out.extend_from_slice(&(s.vertices.len() as u32).to_le_bytes());
    for v in &s.vertices {
        out.push(match v.kind {
            VertexKind::Callable => 1,
            VertexKind::Control => 2,
        });
        blob(&mut out, &v.coordinate);
        match &v.definition {
            Some(d) => {
                out.push(1);
                blob(&mut out, d);
            }
            None => out.push(0),
        }
        blob(&mut out, &v.refined_summary);
        blob(&mut out, &v.endpoint_outcome);
        out.push(completeness_tag(v.completeness));
        failure(&mut out, &v.may_failure);
        failure(&mut out, &v.fresh_may_failure);
    }
    out.extend_from_slice(&(s.edges.len() as u32).to_le_bytes());
    for e in &s.edges {
        out.extend_from_slice(&e.source.to_le_bytes());
        match &e.target {
            SourceTarget::Vertex(t) => {
                out.push(1);
                out.extend_from_slice(&t.to_le_bytes());
            }
            SourceTarget::Open {
                disposition,
                protocol,
            } => {
                out.push(2);
                out.push(*disposition);
                blob(&mut out, protocol);
            }
        }
        out.push(e.kind);
        blob(&mut out, &e.occurrence);
        match e.candidate_arm {
            Some(a) => {
                out.push(1);
                out.extend_from_slice(&a.to_le_bytes());
            }
            None => out.push(0),
        }
        out.extend_from_slice(&(e.callback_path.len() as u32).to_le_bytes());
        for step in &e.callback_path {
            out.extend_from_slice(&step.to_le_bytes());
        }
    }
    out
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or(Refusal::Overflow)?;
        if end > self.b.len() {
            return Err(Refusal::Truncated {
                at: self.at,
                wanted: n,
            });
        }
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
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
    fn count(&mut self, what: &'static str, min_item: usize) -> Result<usize> {
        let n = self.u32()? as usize;
        if n.checked_mul(min_item)
            .is_none_or(|need| need > self.b.len() - self.at)
        {
            return Err(Refusal::CountExceedsInput {
                what,
                count: n as u64,
            });
        }
        Ok(n)
    }
    fn blob(&mut self) -> Result<Vec<u8>> {
        let n = self.u32()? as usize;
        Ok(self.take(n)?.to_vec())
    }
    fn flag(&mut self, what: &'static str) -> Result<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(Refusal::BadTag { what, value }),
        }
    }
    fn failure(&mut self) -> Result<MayFailure> {
        Ok(MayFailure {
            known_cases: self.blob()?,
            contains_unknown: self.flag("failure unknown")?,
        })
    }
}

pub fn read(bytes: &[u8]) -> Result<SourceGraph> {
    let mut r = Reader { b: bytes, at: 0 };
    if r.take(8)? != MAGIC {
        return Err(Refusal::BadMagic);
    }
    let version = r.u16()?;
    let mut schema_parts: [Vec<u8>; 9] = Default::default();
    for part in &mut schema_parts {
        *part = r.blob()?;
    }
    let n = r.count("vertices", 25)?;
    let mut vertices = Vec::with_capacity(n);
    for _ in 0..n {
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
        let definition = if r.flag("definition")? {
            Some(r.blob()?)
        } else {
            None
        };
        let refined_summary = r.blob()?;
        let endpoint_outcome = r.blob()?;
        let completeness = match r.u8()? {
            1 => Completeness::ExactAcyclic,
            2 => Completeness::ComponentBacked { unknown: false },
            3 => Completeness::ComponentBacked { unknown: true },
            4 => Completeness::ConservativeUnknown,
            value => {
                return Err(Refusal::BadTag {
                    what: "completeness",
                    value,
                });
            }
        };
        let may_failure = r.failure()?;
        let fresh_may_failure = r.failure()?;
        vertices.push(SourceVertex {
            kind,
            coordinate,
            definition,
            refined_summary,
            endpoint_outcome,
            completeness,
            may_failure,
            fresh_may_failure,
        });
    }
    let m = r.count("edges", 19)?;
    let mut edges = Vec::with_capacity(m);
    for _ in 0..m {
        let source = r.u32()?;
        let target = match r.u8()? {
            1 => SourceTarget::Vertex(r.u32()?),
            2 => {
                let disposition = r.u8()?;
                SourceTarget::Open {
                    disposition,
                    protocol: r.blob()?,
                }
            }
            value => {
                return Err(Refusal::BadTag {
                    what: "edge target",
                    value,
                });
            }
        };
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
        edges.push(SourceEdge {
            source,
            target,
            kind,
            occurrence,
            candidate_arm,
            callback_path,
        });
    }
    if r.at != bytes.len() {
        return Err(Refusal::TrailingBytes { at: r.at });
    }
    Ok(SourceGraph {
        profile: Profile {
            version,
            schema_parts,
        },
        vertices,
        edges,
    })
}
