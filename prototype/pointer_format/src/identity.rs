//! Identity without expansion.
//!
//! * `Interner`: exact, digest-free structural equality across independent
//!   archives. Components are interned bottom-up (dependency-first) by their
//!   complete local record, with external targets replaced by the target's
//!   class. Equal class means equal fully-resolved structure; equal table
//!   numbers or archive-local positions prove nothing on their own.
//! * Merkle digests: a new digest domain (`DIGEST_DOMAIN`), computed from each
//!   component's local record and its children's digests. It is NOT the hash
//!   of the v1 expanded bytes and must not be confused with, or reused as, a v1
//!   fingerprint. Digests are hints: equal digests with unequal structures is
//!   `DigestCollision`, a refusal, never equality.

use crate::model::*;
use std::collections::BTreeMap;

pub const DIGEST_DOMAIN: &[u8] = b"loom.cloud-prototype.pointer-format.component.v0";
pub const ROOT_DIGEST_DOMAIN: &[u8] = b"loom.cloud-prototype.pointer-format.definition.v0";

pub type Digest = [u64; 4];
/// A digest function over a domain-separated byte string.
pub type DigestFn = fn(&[u8]) -> Digest;

/// The V4 four-lane fingerprint algorithm under this prototype's domains.
pub fn stable_digest(bytes: &[u8]) -> Digest {
    let mut f = crate::v1::Fingerprint::new();
    f.update(bytes);
    f.finish()
}

fn put(k: &mut Vec<u8>, b: &[u8]) {
    k.extend_from_slice(&(b.len() as u64).to_le_bytes());
    k.extend_from_slice(b);
}

/// The complete local record of a component; `child` encodes the identity of
/// an earlier component (a class number or a digest).
fn local_key(component: &Component, child: &mut dyn FnMut(u32, &mut Vec<u8>)) -> Vec<u8> {
    let mut k = Vec::new();
    k.extend_from_slice(&(component.members.len() as u64).to_le_bytes());
    for m in &component.members {
        k.push(match m.kind {
            VertexKind::Callable => 1,
            VertexKind::Control => 2,
        });
        put(&mut k, &m.coordinate);
        put(&mut k, &m.refined_summary);
        put(&mut k, &m.endpoint_outcome);
        match m.completeness {
            Completeness::ExactAcyclic => k.push(1),
            Completeness::ComponentBacked { unknown } => {
                k.extend_from_slice(&[2, u8::from(unknown)])
            }
            Completeness::ConservativeUnknown => k.push(3),
        }
        put(&mut k, &m.may_failure.known_cases);
        k.push(u8::from(m.may_failure.contains_unknown));
        k.extend_from_slice(&(m.references.len() as u64).to_le_bytes());
        for r in &m.references {
            k.push(r.kind);
            put(&mut k, &r.occurrence);
            match r.candidate_arm {
                Some(a) => {
                    k.push(1);
                    k.extend_from_slice(&a.to_le_bytes());
                }
                None => k.push(0),
            }
            k.extend_from_slice(&(r.callback_path.len() as u64).to_le_bytes());
            for s in &r.callback_path {
                k.extend_from_slice(&s.to_le_bytes());
            }
            match &r.target {
                Target::Internal { ordinal } => {
                    k.push(1);
                    k.extend_from_slice(&ordinal.to_le_bytes());
                }
                Target::External { component, entry } => {
                    k.push(2);
                    child(*component, &mut k);
                    k.extend_from_slice(&entry.to_le_bytes());
                }
                Target::Open {
                    disposition,
                    protocol,
                } => {
                    k.push(3);
                    k.push(*disposition);
                    put(&mut k, protocol);
                }
            }
        }
    }
    k.extend_from_slice(&(component.dependencies.len() as u64).to_le_bytes());
    for &d in &component.dependencies {
        child(d, &mut k);
    }
    k
}

/// Exact structural classes, shared across any number of archives of one
/// profile.
pub struct Interner {
    profile: Profile,
    classes: BTreeMap<Vec<u8>, u32>,
}

impl Interner {
    pub fn new(profile: &Profile) -> Self {
        Self {
            profile: profile.clone(),
            classes: BTreeMap::new(),
        }
    }

    /// One class per component, in table order. Requires dependency-first
    /// table numbers (checked).
    pub fn classes(&mut self, c: &Completion) -> Result<Vec<u32>> {
        if c.profile != self.profile {
            return Err(Refusal::ProfileMismatch);
        }
        let mut ids: Vec<u32> = Vec::with_capacity(c.components.len());
        for (at, component) in c.components.iter().enumerate() {
            let mut bad = None;
            let key = local_key(component, &mut |to, k| match ids.get(to as usize) {
                Some(id) if (to as usize) < at => k.extend_from_slice(&id.to_le_bytes()),
                _ => bad = Some(to),
            });
            if let Some(to) = bad {
                return Err(Refusal::ForwardOrCyclicReference {
                    from: narrow(at)?,
                    to,
                });
            }
            let next = narrow(self.classes.len())?;
            ids.push(*self.classes.entry(key).or_insert(next));
        }
        Ok(ids)
    }
}

/// Per-root structural equality of two independent archives (same profile).
/// Root `i` of each is compared: definition bytes, entry ordinal and the
/// class of the fully resolved component behind it.
pub fn same_roots(a: &Completion, b: &Completion) -> Result<Vec<bool>> {
    if a.profile != b.profile {
        return Err(Refusal::ProfileMismatch);
    }
    if a.definitions.len() != b.definitions.len() {
        return Err(Refusal::SourceMismatch("root count"));
    }
    let mut interner = Interner::new(&a.profile);
    let ca = interner.classes(a)?;
    let cb = interner.classes(b)?;
    Ok(a.definitions
        .iter()
        .zip(&b.definitions)
        .map(|(x, y)| {
            x.definition == y.definition
                && x.entry == y.entry
                && ca[x.component as usize] == cb[y.component as usize]
        })
        .collect())
}

/// Merkle digests of every component (table order) under `digest`.
pub fn component_digests(c: &Completion, digest: DigestFn) -> Result<Vec<Digest>> {
    let mut out: Vec<Digest> = Vec::with_capacity(c.components.len());
    for (at, component) in c.components.iter().enumerate() {
        let mut bad = None;
        let mut bytes = DIGEST_DOMAIN.to_vec();
        bytes.extend_from_slice(&c.profile.version.to_le_bytes());
        for part in &c.profile.schema_parts {
            put(&mut bytes, part);
        }
        bytes.extend(local_key(
            component,
            &mut |to, k| match out.get(to as usize) {
                Some(d) if (to as usize) < at => {
                    for lane in d {
                        k.extend_from_slice(&lane.to_le_bytes());
                    }
                }
                _ => bad = Some(to),
            },
        ));
        if let Some(to) = bad {
            return Err(Refusal::ForwardOrCyclicReference {
                from: narrow(at)?,
                to,
            });
        }
        out.push(digest(&bytes));
    }
    Ok(out)
}

/// Root digests (one per definition row).
pub fn root_digests(c: &Completion, digest: DigestFn) -> Result<Vec<Digest>> {
    let components = component_digests(c, digest)?;
    Ok(c.definitions
        .iter()
        .map(|d| {
            let mut bytes = ROOT_DIGEST_DOMAIN.to_vec();
            put(&mut bytes, &d.definition);
            for lane in components[d.component as usize] {
                bytes.extend_from_slice(&lane.to_le_bytes());
            }
            bytes.extend_from_slice(&d.entry.to_le_bytes());
            digest(&bytes)
        })
        .collect())
}

/// Inside one archive: distinct components must have distinct digests.
pub fn check_digest_table(c: &Completion, digest: DigestFn) -> Result<()> {
    let digests = component_digests(c, digest)?;
    let classes = Interner::new(&c.profile).classes(c)?;
    let mut seen: BTreeMap<Digest, u32> = BTreeMap::new();
    for (d, class) in digests.into_iter().zip(classes) {
        if let Some(&prior) = seen.get(&d) {
            if prior != class {
                return Err(Refusal::DigestCollision);
            }
        } else {
            seen.insert(d, class);
        }
    }
    Ok(())
}

/// Fail-closed root equality: unequal digests mean unequal roots; equal
/// digests must be confirmed by full structure, and a digest match over
/// unequal structures refuses with `DigestCollision`.
pub fn equal_roots_checked(a: &Completion, b: &Completion, digest: DigestFn) -> Result<Vec<bool>> {
    let da = root_digests(a, digest)?;
    let db = root_digests(b, digest)?;
    let structural = same_roots(a, b)?;
    let mut out = Vec::with_capacity(structural.len());
    for ((x, y), equal) in da.iter().zip(&db).zip(structural) {
        match (x == y, equal) {
            (true, true) => out.push(true),
            (true, false) => return Err(Refusal::DigestCollision),
            (false, false) => out.push(false),
            // A deterministic digest cannot separate equal structures.
            (false, true) => {
                return Err(Refusal::SourceMismatch(
                    "digest is not a function of structure",
                ));
            }
        }
    }
    Ok(out)
}
