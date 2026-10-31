//! Untrusted MG-COMP-1 native snapshot frames. Structural closure is not source fidelity.
//!
//! Constructors return a charged raw owner only. They neither publish nor invoke a semantic source
//! rule. Keep the returned Charged owner live through every view and release it explicitly on its
//! creating account. M1's separate temporary full-pool borrow is neither acquired nor waived here.
use super::meter::{Account, Debit, Event};
pub use super::snapshot::SourceObject;
use super::wire::{
    Body, Domain, Encoded, Key, Reader, Region, Sink, put_count, put_reference, put_u64,
};
use super::{Charged, CompositionError, ContentPool};
use super::{b1b, exact, reconstruct, syntax, wire};
use std::mem::size_of;

#[derive(Debug)]
pub(super) struct Source {
    pub(super) digest: [u8; 32],
    pub(super) bytes: Vec<u8>,
}
/// Owned, immutable native data with structural closure only. No source-admission authority.
///
/// Release the returned Charged owner after its last borrowed view. No conversion to Snapshot,
/// SourceFidelity or a checked foreign snapshot exists, including through legacy ownership helpers.
pub struct RawSnapshotCandidate {
    pool: ContentPool,
    sources: Vec<Source>,
    core: Encoded,
    catalogue: Encoded,
    artifact: Encoded,
    publication: Encoded,
}
impl std::fmt::Debug for RawSnapshotCandidate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RawSnapshotCandidate")
            .finish_non_exhaustive()
    }
}
impl RawSnapshotCandidate {
    fn access<T>(a: &mut Account) -> Result<(), CompositionError> {
        a.charge(
            Event::SnapshotInventoryRead,
            Debit {
                work: 1,
                read: size_of::<Self>() as u64,
                output: size_of::<Result<T, CompositionError>>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(())
    }

    /// The complete content-only pool; native manifest frames are separately owned.
    /// A metered immutable view, never a source certificate or M1 borrow reservation.
    pub fn pool<'s>(&'s self, a: &mut Account) -> Result<&'s ContentPool, CompositionError> {
        Self::access::<&ContentPool>(a)?;
        Ok(&self.pool)
    }

    pub fn roots(&self, a: &mut Account) -> Result<[Key; 3], CompositionError> {
        Self::access::<[Key; 3]>(a)?;
        Ok([self.core.key(), self.catalogue.key(), self.artifact.key()])
    }

    pub fn artifact<'s>(&'s self, a: &mut Account) -> Result<&'s [u8], CompositionError> {
        Self::access::<&[u8]>(a)?;
        Ok(self.artifact.bytes())
    }

    pub fn publication<'s>(&'s self, a: &mut Account) -> Result<&'s [u8], CompositionError> {
        Self::access::<&[u8]>(a)?;
        Ok(self.publication.bytes())
    }

    pub fn publication_key(&self, a: &mut Account) -> Result<Key, CompositionError> {
        Self::access::<Key>(a)?;
        Ok(self.publication.key())
    }

    pub fn source_count(&self, a: &mut Account) -> Result<usize, CompositionError> {
        Self::access::<usize>(a)?;
        Ok(self.sources.len())
    }

    /// Bounds/header/result funding precedes bounds or entry observation; None is a typed miss.
    pub fn source_at<'s>(
        &'s self,
        index: usize,
        a: &mut Account,
    ) -> Result<Option<&'s [u8]>, CompositionError> {
        Self::access::<Option<&[u8]>>(a)?;
        if index >= self.sources.len() {
            return Ok(None);
        }
        b1b::read(a, Event::SnapshotInventoryRead, size_of::<Source>())?;
        Ok(Some(&self.sources[index].bytes))
    }
}

pub(super) fn content_domain(d: Domain) -> bool {
    matches!(
        d,
        Domain::SortTemplate
            | Domain::OperationTemplate
            | Domain::LawTemplate
            | Domain::Structure
            | Domain::Declaration
    )
}
pub(super) fn domain(bytes: &[u8], a: &mut Account) -> Result<Domain, CompositionError> {
    wire::read_header(&mut Reader::new(bytes, Event::SnapshotRead), a)
}

pub(super) fn source_insert(
    v: &mut Vec<Source>,
    bytes: &[u8],
    a: &mut Account,
) -> Result<(), CompositionError> {
    let digest = wire::hash_input(a, Event::SnapshotHash, bytes)?;
    let mut at = 0;
    while at < v.len() {
        a.charge(
            Event::SnapshotCompare,
            Debit {
                work: 1,
                read: 32,
                compare: 64,
                ..Debit::NONE
            },
        )?;
        match v[at].digest.cmp(&digest) {
            std::cmp::Ordering::Equal => {
                // The digest probe paid only the digest; fund the stored byte-view descriptor.
                b1b::read(a, Event::SnapshotRead, size_of::<Vec<u8>>())?;
                if wire::same_bytes(a, Event::SnapshotCompare, &v[at].bytes, bytes)? {
                    return Ok(());
                }
                return Err(CompositionError::DigestCollision {
                    key: Key {
                        domain: Domain::Declaration,
                        digest,
                    },
                });
            }
            std::cmp::Ordering::Greater => break,
            std::cmp::Ordering::Less => at += 1,
        }
    }
    let mut copy = Region::allocate(a, Event::SnapshotReserve, bytes.len())?;
    a.charge(
        Event::SnapshotSourceWrite,
        Debit {
            work: 1,
            read: bytes.len() as u64,
            output: bytes.len() as u64,
            ..Debit::NONE
        },
    )?;
    copy.append(bytes);
    let moved = v.len() - at;
    a.charge(
        Event::SnapshotInventoryWrite,
        Debit {
            work: 1 + moved as u64,
            read: (moved * size_of::<Source>()) as u64,
            output: ((1 + moved) * size_of::<Source>()) as u64,
            ..Debit::NONE
        },
    )?;
    assert!(v.len() < v.capacity());
    v.insert(
        at,
        Source {
            digest,
            bytes: copy.into_bytes(),
        },
    );
    Ok(())
}
pub(super) struct Inventory {
    pub(super) templates: Vec<Key>,
    pub(super) structures: Vec<Key>,
    pub(super) declarations: Vec<Key>,
}
pub(super) fn inventory(
    pool: &ContentPool,
    a: &mut Account,
) -> Result<Charged<Inventory>, CompositionError> {
    b1b::owned(a, |a| {
        let mut templates = b1b::vector(a, Event::SnapshotReserve, pool.len())?;
        let mut structures = b1b::vector(a, Event::SnapshotReserve, pool.len())?;
        let mut declarations = b1b::vector(a, Event::SnapshotReserve, pool.len())?;
        for i in 0..pool.len() {
            let (k, _) = pool.entry_at(i, a)?;
            let target = match k.domain {
                Domain::SortTemplate | Domain::OperationTemplate | Domain::LawTemplate => {
                    &mut templates
                }
                Domain::Structure => &mut structures,
                Domain::Declaration => &mut declarations,
                _ => return Err(CompositionError::SnapshotLocation { domain: k.domain }),
            };
            b1b::push(a, Event::SnapshotInventoryWrite, target, k)?;
        }
        Ok(Inventory {
            templates,
            structures,
            declarations,
        })
    })
}
pub(super) struct Core<'a>(pub(super) &'a Inventory);
impl Body for Core<'_> {
    fn emit<S: Sink>(&self, s: &mut S) -> Result<(), CompositionError> {
        for keys in [&self.0.templates, &self.0.structures] {
            s.node(&[])?;
            put_count(s, keys.len());
            for &k in keys {
                s.node(&[])?;
                put_reference(s, k);
            }
        }
        s.node(&[])?;
        put_count(s, 0);
        Ok(())
    }
}
fn binding<S: Sink>(s: &mut S, source: &Source) {
    s.put(&1_u16.to_le_bytes());
    s.put(&source.digest);
    put_u64(s, source.bytes.len() as u64);
}
pub(super) struct Catalogue<'a> {
    pub(super) inventory: &'a Inventory,
    pub(super) sources: &'a [Source],
}
impl Body for Catalogue<'_> {
    fn emit<S: Sink>(&self, s: &mut S) -> Result<(), CompositionError> {
        s.node(&[])?;
        put_count(s, self.inventory.declarations.len());
        for &k in &self.inventory.declarations {
            s.node(&[])?;
            put_reference(s, k);
        }
        s.node(&[])?;
        put_count(s, 0);
        s.node(&[])?;
        put_count(s, self.sources.len());
        for source in self.sources {
            s.node(&[])?;
            binding(s, source);
        }
        Ok(())
    }
}
pub(super) struct Artifact<'a> {
    pub(super) objects: &'a [(Key, &'a [u8])],
    pub(super) sources: &'a [Source],
}
impl Body for Artifact<'_> {
    fn emit<S: Sink>(&self, s: &mut S) -> Result<(), CompositionError> {
        s.node(&[])?;
        put_count(s, self.objects.len());
        for (_, b) in self.objects {
            s.node(&[])?;
            put_count(s, b.len());
            s.put(b);
        }
        s.node(&[])?;
        put_count(s, self.sources.len());
        for source in self.sources {
            s.node(&[])?;
            binding(s, source);
            put_count(s, source.bytes.len());
            s.put(&source.bytes);
        }
        Ok(())
    }
}
pub(super) struct Publication(pub(super) [Key; 3]);
impl Body for Publication {
    fn emit<S: Sink>(&self, s: &mut S) -> Result<(), CompositionError> {
        s.node(&[])?;
        for &k in &self.0 {
            put_reference(s, k);
        }
        Ok(())
    }
}

fn check_raw_inventory(
    pool: &ContentPool,
    sources: &[Source],
    a: &mut Account,
) -> Result<(), CompositionError> {
    let used = b1b::owned(a, |a| {
        let mut flags = b1b::vector(a, Event::SnapshotReserve, sources.len())?;
        for _ in sources {
            b1b::push(a, Event::SnapshotInventoryWrite, &mut flags, 0_u8)?;
        }
        for i in 0..pool.len() {
            let (key, bytes) = pool.entry_at(i, a)?;
            match key.domain {
                Domain::SortTemplate | Domain::OperationTemplate | Domain::LawTemplate => {
                    reconstruct::reconstruct_template(pool, key, a)?;
                }
                Domain::Structure => {
                    let index = exact::cold_index(pool, key, a)?;
                    index.release(a);
                }
                Domain::Declaration => {
                    let declaration = syntax::decode_declaration(bytes, a)?;
                    let result = (|| {
                        b1b::read(a, Event::SnapshotRead, size_of::<syntax::SourceAnchor>())?;
                        let anchor = declaration.value().source;
                        let mut found = None;
                        for (j, source) in sources.iter().enumerate() {
                            a.charge(
                                Event::SnapshotCompare,
                                Debit {
                                    work: 1,
                                    read: 32,
                                    compare: 64,
                                    ..Debit::NONE
                                },
                            )?;
                            if source.digest == anchor.digest {
                                found = Some(j);
                                break;
                            }
                        }
                        let j = found.ok_or(CompositionError::SourceAnchorMismatch)?;
                        // The digest scan paid the fixed digest only; fund the source descriptor
                        // before observing its length or forwarding its byte view.
                        b1b::read(a, Event::SnapshotRead, size_of::<Vec<u8>>())?;
                        if anchor.length != sources[j].bytes.len() as u64 {
                            return Err(CompositionError::SourceAnchorMismatch);
                        }
                        // Native structural closure and exact anchor binding only.
                        // This receipt deliberately supplies no source-fidelity capability.
                        reconstruct::reconstruct_declaration(pool, key, &sources[j].bytes, a)?;
                        a.charge(
                            Event::SnapshotInventoryWrite,
                            Debit {
                                work: 1,
                                output: 1,
                                ..Debit::NONE
                            },
                        )?;
                        flags[j] = 1;
                        Ok(())
                    })();
                    declaration.release(a);
                    result?;
                }
                _ => return Err(CompositionError::SnapshotLocation { domain: key.domain }),
            }
        }
        check_used_sources(&flags, a)?;
        Ok(flags)
    })?;
    used.release(a);
    Ok(())
}

#[cfg(test)]
thread_local! { static CENSUS_VISITS: std::cell::Cell<(u64,u64)> = const { std::cell::Cell::new((0,0)) }; }
#[cfg(test)]
pub(crate) fn take_census_visits() -> (u64, u64) {
    CENSUS_VISITS.with(|v| v.replace((0, 0)))
}

/// Prepare a structurally closed raw owner from complete native objects and source bytes.
/// No source kind is promoted to semantic fidelity; publication belongs to a later trusted layer.
pub fn prepare_candidate(
    staged: &[&[u8]],
    source_input: &[SourceObject<'_>],
    a: &mut Account,
) -> Result<Charged<RawSnapshotCandidate>, CompositionError> {
    // The count-derived descriptor bound needs no element visit. Reserve metadata and authorize
    // BOTH complete censuses before reading the first descriptor or payload length.
    let staged_bytes = (staged.len() as u64)
        .checked_mul(size_of::<&[u8]>() as u64)
        .ok_or(CompositionError::SnapshotClosure)?;
    let source_bytes = (source_input.len() as u64)
        .checked_mul(size_of::<SourceObject<'_>>() as u64)
        .ok_or(CompositionError::SnapshotClosure)?;
    let descriptors = staged_bytes
        .checked_add(source_bytes)
        .ok_or(CompositionError::SnapshotClosure)?;
    a.reserve(Event::SnapshotDescriptorRetain, descriptors)?;
    let census = (|| {
        a.charge(
            Event::SnapshotStagedCensus,
            Debit {
                work: staged.len() as u64,
                read: staged_bytes,
                ..Debit::NONE
            },
        )?;
        a.charge(
            Event::SnapshotSourceCensus,
            Debit {
                work: source_input.len() as u64,
                read: source_bytes,
                ..Debit::NONE
            },
        )?;
        let mut payload = 0_u64;
        for b in staged {
            #[cfg(test)]
            CENSUS_VISITS.with(|v| {
                let (s, t) = v.get();
                v.set((s + 1, t));
            });
            payload = payload
                .checked_add(b.len() as u64)
                .ok_or(CompositionError::SnapshotClosure)?;
        }
        for source in source_input {
            #[cfg(test)]
            CENSUS_VISITS.with(|v| {
                let (s, t) = v.get();
                v.set((s, t + 1));
            });
            payload = payload
                .checked_add(source.bytes.len() as u64)
                .ok_or(CompositionError::SnapshotClosure)?;
        }
        a.reserve(Event::SnapshotInputRetain, payload)?;
        Ok::<u64, CompositionError>(payload)
    })();
    let payload = match census {
        Ok(payload) => payload,
        Err(e) => {
            a.release(descriptors);
            return Err(e);
        }
    };
    let retained = descriptors
        .checked_add(payload)
        .expect("separately funded input regions");
    let result = b1b::owned(a, |a| {
        let capacity = staged.len();
        let mut pool = ContentPool::with_capacity(a, capacity)?;
        let source_count = source_input.len();
        let mut sources = b1b::vector(a, Event::SnapshotReserve, source_count)?;
        for &b in staged {
            let d = domain(b, a)?;
            if !content_domain(d) {
                return Err(CompositionError::SnapshotLocation { domain: d });
            }
            pool.admit(b, a)?;
        }
        for source in source_input {
            source_insert(&mut sources, source.bytes, a)?;
        }
        check_raw_inventory(&pool, &sources, a)?;
        let inventory = inventory(&pool, a)?;
        // Two encode passes read each retained reference/descriptor; the output bodies are copied
        // once. Byte write and hashing are separately charged by encode_object.
        b1b::read(
            a,
            Event::SnapshotRead,
            2 * wire::REFERENCE_BYTES
                * (inventory.value().templates.len()
                    + inventory.value().structures.len()
                    + inventory.value().declarations.len())
                + 2 * (42 * sources.len()),
        )?;
        let core = wire::encode_object(a, Domain::CoreManifest, &Core(inventory.value()))?;
        let catalogue = wire::encode_object(
            a,
            Domain::CatalogueManifest,
            &Catalogue {
                inventory: inventory.value(),
                sources: &sources,
            },
        )?;
        inventory.release(a);
        let objects = b1b::owned(a, |a| {
            let count = pool
                .len()
                .checked_add(2)
                .ok_or(CompositionError::SnapshotClosure)?;
            let mut objects = b1b::vector(a, Event::SnapshotReserve, count)?;
            for i in 0..pool.len() {
                let item = pool.entry_at(i, a)?;
                b1b::push(a, Event::SnapshotInventoryWrite, &mut objects, item)?;
            }
            // The closed content domains precede CoreManifest and CatalogueManifest.
            b1b::read(a, Event::SnapshotInventoryRead, 2 * size_of::<Encoded>())?;
            b1b::push(
                a,
                Event::SnapshotInventoryWrite,
                &mut objects,
                (core.key(), core.bytes()),
            )?;
            b1b::push(
                a,
                Event::SnapshotInventoryWrite,
                &mut objects,
                (catalogue.key(), catalogue.bytes()),
            )?;
            Ok(objects)
        })?;
        authorize_artifact_reads(objects.value(), &sources, a)?;
        let artifact = wire::encode_object(
            a,
            Domain::Artifact,
            &Artifact {
                objects: objects.value(),
                sources: &sources,
            },
        )?;
        objects.release(a);
        let publication = wire::encode_object(
            a,
            Domain::Publication,
            &Publication([core.key(), catalogue.key(), artifact.key()]),
        )?;
        a.reserve(
            Event::SnapshotRootReserve,
            size_of::<RawSnapshotCandidate>() as u64,
        )?;
        a.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 1,
                output: size_of::<RawSnapshotCandidate>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(RawSnapshotCandidate {
            pool,
            sources,
            core,
            catalogue,
            artifact,
            publication,
        })
    });
    a.release(retained);
    result
}

pub(super) struct Parsed<'a> {
    pub(super) staged: Vec<&'a [u8]>,
    pub(super) sources: Vec<SourceObject<'a>>,
}
pub(super) fn parse<'a>(
    artifact: &'a [u8],
    publication: &[u8],
    a: &mut Account,
) -> Result<Charged<Parsed<'a>>, CompositionError> {
    b1b::owned(a, |a| {
        let d = domain(publication, a)?;
        if d != Domain::Publication {
            return Err(CompositionError::SnapshotLocation { domain: d });
        }
        let mut r = Reader::new(artifact, Event::SnapshotRead);
        let d = wire::read_header(&mut r, a)?;
        if d != Domain::Artifact {
            return Err(CompositionError::SnapshotLocation { domain: d });
        }
        let n = r.count(a, 8 + wire::HEADER_BYTES as u64)?;
        let n = usize::try_from(n).map_err(|_| CompositionError::SnapshotClosure)?;
        let mut staged = b1b::vector(a, Event::SnapshotReserve, n)?;
        let mut previous: Option<(Key, &[u8])> = None;
        let mut roots = [false; 2];
        for _ in 0..n {
            let size = r.count(a, 1)?;
            let size = usize::try_from(size).map_err(|_| CompositionError::SnapshotClosure)?;
            let b = r.take(a, size)?;
            let d = domain(b, a)?;
            let digest = wire::hash_input(a, Event::SnapshotHash, b)?;
            let key = Key { domain: d, digest };
            if let Some((old, bytes)) = previous {
                a.charge(
                    Event::SnapshotCompare,
                    Debit {
                        work: 1,
                        compare: 68,
                        ..Debit::NONE
                    },
                )?;
                if key == old && !wire::same_bytes(a, Event::SnapshotCompare, bytes, b)? {
                    return Err(CompositionError::DigestCollision { key });
                }
                if key <= old {
                    return Err(CompositionError::SnapshotOrder);
                }
            }
            previous = Some((key, b));
            if content_domain(d) {
                b1b::push(a, Event::SnapshotInventoryWrite, &mut staged, b)?;
            } else {
                match d {
                    Domain::CoreManifest => roots[0] = true,
                    Domain::CatalogueManifest => roots[1] = true,
                    _ => return Err(CompositionError::SnapshotLocation { domain: d }),
                }
            }
        }
        if roots != [true, true] {
            return Err(CompositionError::SnapshotClosure);
        }
        let count = r.count(a, 42 + 8)?;
        let count = usize::try_from(count).map_err(|_| CompositionError::SnapshotClosure)?;
        let mut sources = b1b::vector(a, Event::SnapshotReserve, count)?;
        let mut previous = None;
        for _ in 0..count {
            let kind = r.take(a, 2)?;
            if kind != 1_u16.to_le_bytes() {
                return Err(CompositionError::SnapshotClosure);
            }
            let digest = r.digest(a)?;
            let length = r.u64(a)?;
            let n = r.count(a, 1)?;
            if n != length {
                return Err(CompositionError::SourceAnchorMismatch);
            }
            let n = usize::try_from(n).map_err(|_| CompositionError::SnapshotClosure)?;
            let bytes = r.take(a, n)?;
            let actual = wire::hash_input(a, Event::SnapshotHash, bytes)?;
            if !wire::same_bytes(a, Event::SnapshotCompare, &digest, &actual)? {
                return Err(CompositionError::SourceAnchorMismatch);
            }
            if let Some((old, old_bytes)) = previous {
                a.charge(
                    Event::SnapshotCompare,
                    Debit {
                        work: 1,
                        compare: 64,
                        ..Debit::NONE
                    },
                )?;
                if digest == old && !wire::same_bytes(a, Event::SnapshotCompare, old_bytes, bytes)?
                {
                    return Err(CompositionError::DigestCollision {
                        key: Key {
                            domain: Domain::Declaration,
                            digest,
                        },
                    });
                }
                if digest <= old {
                    return Err(CompositionError::SnapshotOrder);
                }
            }
            previous = Some((digest, bytes));
            b1b::push(
                a,
                Event::SnapshotInventoryWrite,
                &mut sources,
                SourceObject { bytes },
            )?;
        }
        r.finish()?;
        Ok(Parsed { staged, sources })
    })
}

/// Decode raw bytes, reconstruct all content and manifests, and compare complete frames.
/// The result is still untrusted RawSnapshotCandidate, never the old synthetic Snapshot.
pub fn decode_candidate(
    artifact: &[u8],
    publication: &[u8],
    a: &mut Account,
) -> Result<Charged<RawSnapshotCandidate>, CompositionError> {
    let retained = (artifact.len() as u64).saturating_add(publication.len() as u64);
    a.reserve(Event::SnapshotInputRetain, retained)?;
    let result = (|| {
        let parsed = parse(artifact, publication, a)?;
        let next = prepare_candidate(&parsed.value().staged, &parsed.value().sources, a);
        parsed.release(a);
        let next = next?;
        let checked = validate_candidate(artifact, publication, next.value(), a);
        match checked {
            Ok(()) => Ok(next),
            Err(e) => {
                next.release(a);
                Err(e)
            }
        }
    })();
    a.release(retained);
    result
}

// B405-R01: borrowing an element does not copy its byte; grant before the dereference.
fn check_used_sources(flags: &[u8], a: &mut Account) -> Result<(), CompositionError> {
    #[cfg(test)]
    phase_cut(1, Event::SnapshotRead, a);
    for flag in flags {
        b1b::read(a, Event::SnapshotRead, size_of::<u8>())?;
        #[cfg(test)]
        phase_effect(1);
        if *flag == 0 {
            return Err(CompositionError::SnapshotClosure);
        }
    }
    Ok(())
}

// B405-R02: this extra discovery pass is distinct from both encoding descriptor passes.
fn authorize_artifact_reads(
    objects: &[(Key, &[u8])],
    sources: &[Source],
    a: &mut Account,
) -> Result<(), CompositionError> {
    let descriptors = size_of::<(Key, &[u8])>()
        .saturating_mul(objects.len())
        .saturating_add(size_of::<Source>().saturating_mul(sources.len()));
    #[cfg(test)]
    phase_cut(2, Event::SnapshotRead, a);
    a.charge(
        Event::SnapshotRead,
        Debit {
            work: (objects.len() as u64).saturating_add(sources.len() as u64),
            read: descriptors as u64,
            ..Debit::NONE
        },
    )?;
    let mut read_bytes = descriptors.saturating_mul(2);
    for (_, bytes) in objects {
        #[cfg(test)]
        phase_effect(2);
        read_bytes = read_bytes.saturating_add(bytes.len());
    }
    for source in sources {
        #[cfg(test)]
        phase_effect(2);
        read_bytes = read_bytes.saturating_add(source.bytes.len());
    }
    b1b::read(a, Event::SnapshotRead, read_bytes)
}

struct DecodeFrame<'a> {
    reader: Reader<'a>,
    expected: [(Domain, Key); 3],
}
struct DecodeReferences {
    supplied: [u8; wire::REFERENCE_BYTES],
    expected: [u8; wire::REFERENCE_BYTES],
}
fn decode_scratch_bytes() -> usize {
    size_of::<DecodeFrame<'_>>()
        + size_of::<DecodeReferences>()
        + size_of::<(Domain, Key)>()
        + size_of::<Result<Key, CompositionError>>()
        + size_of::<Key>()
        + size_of::<Result<[Key; 3], CompositionError>>()
        + size_of::<[Key; 3]>()
        + 2 * size_of::<Result<&[u8], CompositionError>>()
        + 4 * size_of::<&[u8]>()
}

// B405-R03: paid views, stored descriptor/byte rereads, then separately paid local copies.
// The frame is a new temporary owner, never a source-fidelity capability or M1 F lease.
fn validate_candidate(
    artifact: &[u8],
    publication: &[u8],
    candidate: &RawSnapshotCandidate,
    a: &mut Account,
) -> Result<(), CompositionError> {
    let validation = b1b::owned(a, |a| {
        a.reserve(Event::SnapshotReserve, decode_scratch_bytes() as u64)?;
        let expected_artifact = candidate.artifact(a)?;
        let expected_publication = candidate.publication(a)?;
        let roots = candidate.roots(a)?;
        #[cfg(test)]
        phase_cut(3, Event::SnapshotInventoryRead, a);
        a.charge(
            Event::SnapshotInventoryRead,
            Debit {
                work: 4,
                read: (4 * size_of::<&[u8]>()) as u64,
                ..Debit::NONE
            },
        )?;
        #[cfg(test)]
        phase_effect(3);
        let bytes = artifact
            .len()
            .saturating_add(publication.len())
            .saturating_add(expected_artifact.len())
            .saturating_add(expected_publication.len());
        #[cfg(test)]
        phase_cut(4, Event::SnapshotRead, a);
        b1b::read(a, Event::SnapshotRead, bytes)?;
        #[cfg(test)]
        phase_effect(4);
        if !wire::same_bytes(a, Event::SnapshotCompare, artifact, expected_artifact)?
            || !wire::same_bytes(a, Event::SnapshotCompare, publication, expected_publication)?
        {
            return Err(CompositionError::SnapshotClosure);
        }
        #[cfg(test)]
        phase_cut(5, Event::SnapshotInventoryWrite, a);
        a.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 5, // Frame, Reader and three expected pair records.
                read: (size_of::<[Key; 3]>() + size_of::<&[u8]>()) as u64,
                output: size_of::<DecodeFrame<'_>>() as u64,
                ..Debit::NONE
            },
        )?;
        #[cfg(test)]
        phase_effect(5);
        let mut frame = DecodeFrame {
            reader: Reader::at(publication, wire::HEADER_BYTES, Event::SnapshotRead),
            expected: [
                (Domain::CoreManifest, roots[0]),
                (Domain::CatalogueManifest, roots[1]),
                (Domain::Artifact, roots[2]),
            ],
        };
        for pair in &frame.expected {
            #[cfg(test)]
            phase_cut(6, Event::SnapshotInventoryRead, a);
            a.charge(
                Event::SnapshotInventoryRead,
                Debit {
                    work: 2, // Pair observation/copy and complete returned reference Result.
                    read: size_of::<(Domain, Key)>() as u64,
                    output: (size_of::<(Domain, Key)>()
                        + size_of::<Result<Key, CompositionError>>())
                        as u64,
                    ..Debit::NONE
                },
            )?;
            #[cfg(test)]
            phase_effect(6);
            let (domain, key) = *pair;
            let supplied = frame.reader.reference(a, domain)?;
            #[cfg(test)]
            phase_cut(7, Event::SnapshotInventoryWrite, a);
            a.charge(
                Event::SnapshotInventoryWrite,
                Debit {
                    work: 2, // Two complete fixed reference-buffer copies.
                    read: (2 * size_of::<Key>()) as u64,
                    output: size_of::<DecodeReferences>() as u64,
                    ..Debit::NONE
                },
            )?;
            #[cfg(test)]
            phase_effect(7);
            let references = DecodeReferences {
                supplied: supplied.reference(),
                expected: key.reference(),
            };
            if !wire::same_bytes(
                a,
                Event::SnapshotCompare,
                &references.supplied,
                &references.expected,
            )? {
                return Err(CompositionError::SnapshotClosure);
            }
        }
        frame.reader.finish()?;
        Ok(())
    })?;
    validation.release(a);
    Ok(())
}

// Test-only cuts arm at the named raw phase, after all earlier production work.
// Effects count protected observations/copies only after their actual grant.
#[cfg(test)]
thread_local! {
    static PHASE_CUT: std::cell::Cell<Option<(u8, super::meter::CounterId, u64)>> = const {
        std::cell::Cell::new(None)
    };
    static PHASE_ENTRY: std::cell::Cell<Option<(u8, [u64; 3])>> = const {
        std::cell::Cell::new(None)
    };
    static PHASE_EFFECTS: std::cell::Cell<[u64; 8]> = const { std::cell::Cell::new([0; 8]) };
}
#[cfg(test)]
fn phase_cut(phase: u8, event: Event, a: &Account) {
    PHASE_CUT.with(|cell| {
        if let Some((target, counter, remaining)) = cell.get() {
            if target == phase {
                cell.set(None);
                PHASE_ENTRY.with(|entry| {
                    entry.set(Some((
                        phase,
                        [
                            a.spent(super::meter::CounterId::Work),
                            a.spent(super::meter::CounterId::Read),
                            a.spent(super::meter::CounterId::Output),
                        ],
                    )));
                });
                super::meter::cut_at(event, counter, remaining);
            }
        }
    });
}
#[cfg(test)]
fn phase_effect(phase: usize) {
    PHASE_EFFECTS.with(|cell| {
        let mut effects = cell.get();
        effects[phase] += 1;
        cell.set(effects);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composition::{
        AnchorKind, CounterId, Declaration, SourceAnchor, fixtures, formation,
    };
    use crate::composition::{meter, snapshot};

    struct Input {
        bodies: Vec<Vec<u8>>,
        source: Option<Vec<u8>>,
    }

    fn fixture(kind: Option<AnchorKind>, source: &[u8]) -> Input {
        let mut a = Account::open(fixtures::ample()).expect("fixture account");
        let mut pool = ContentPool::with_capacity(&mut a, 32).expect("fixture pool");
        let keys = fixtures::intern_all(&mut pool, &mut a);
        let formed = formation::form_structure(&mut pool, &fixtures::monoid(&keys), &mut a)
            .expect("fixture structure");
        let structure = formed.key();
        formed.release(&mut a);
        let mut selected = keys.all().to_vec();
        selected.push(structure);
        if let Some(kind) = kind {
            let anchor = SourceAnchor::of(kind, source, &mut a).expect("fixture anchor");
            let declaration = formation::declare(
                &mut pool,
                &Declaration {
                    source: anchor,
                    name: fixtures::name(&["Loom", "Monoid"]),
                    structure,
                },
                &mut a,
            )
            .expect("fixture declaration");
            selected.push(declaration);
        }
        let bodies = selected
            .into_iter()
            .map(|key| pool.get(key, &mut a).expect("fixture body").to_vec())
            .collect();
        pool.release(&mut a);
        assert_eq!(a.live(), 27);
        Input {
            bodies,
            source: kind.map(|_| source.to_vec()),
        }
    }

    fn staged(f: &Input) -> Vec<&[u8]> {
        f.bodies.iter().map(Vec::as_slice).collect()
    }

    fn sources(f: &Input) -> Vec<SourceObject<'_>> {
        f.source
            .as_deref()
            .map(|bytes| SourceObject { bytes })
            .into_iter()
            .collect()
    }

    fn raw(f: &Input, a: &mut Account) -> Charged<RawSnapshotCandidate> {
        prepare_candidate(&staged(f), &sources(f), a).expect("raw fixture")
    }

    fn refusal<T: std::fmt::Debug>(r: Result<T, CompositionError>) -> super::super::Refusal {
        match r {
            Err(CompositionError::Resource(r)) => r,
            other => panic!("expected resource refusal: {other:?}"),
        }
    }

    #[test]
    fn candidate_raw_decode_has_no_admission_authority() {
        let f = fixture(
            Some(AnchorKind::ForeignExport),
            b"opaque, unverified export",
        );
        let mut a = Account::open(fixtures::ample()).expect("account");
        let candidate: Charged<RawSnapshotCandidate> = raw(&f, &mut a);
        let artifact = candidate
            .value()
            .artifact(&mut a)
            .expect("artifact")
            .to_vec();
        let publication = candidate
            .value()
            .publication(&mut a)
            .expect("publication")
            .to_vec();
        let decoded: Charged<RawSnapshotCandidate> =
            decode_candidate(&artifact, &publication, &mut a).expect("raw decode");
        let live = a.live();
        assert_eq!(
            snapshot::load(&artifact, &publication, &mut a).err(),
            Some(CompositionError::UnsupportedSourceRule)
        );
        assert_eq!(a.live(), live);
        decoded.release(&mut a);
        candidate.release(&mut a);
        assert_eq!(a.live(), 27);
    }

    #[test]
    fn candidate_wire_roundtrip_preserves_synthetic_vectors() {
        let f = fixture(Some(AnchorKind::SyntheticFixture), fixtures::MONOID_SOURCE);
        let mut a = Account::open(fixtures::ample()).expect("account");
        let mut slot = None;
        assert!(
            snapshot::publish(&mut slot, &staged(&f), &sources(&f), &mut a)
                .expect("existing synthetic publication")
                .is_none()
        );
        let checked = slot.as_ref().expect("checked synthetic owner");
        let candidate = raw(&f, &mut a);
        assert_eq!(
            candidate.value().roots(&mut a).expect("roots"),
            checked.value().roots()
        );
        assert_eq!(
            candidate.value().artifact(&mut a).expect("artifact"),
            checked.value().artifact()
        );
        assert_eq!(
            candidate.value().publication(&mut a).expect("publication"),
            checked.value().publication()
        );
        assert_eq!(
            candidate.value().publication_key(&mut a).expect("key"),
            checked.value().publication_key()
        );
        let pool = candidate.value().pool(&mut a).expect("content pool");
        assert_eq!(pool.len(), f.bodies.len());
        for i in 0..pool.len() {
            let (key, _) = pool.entry_at(i, &mut a).expect("content entry");
            assert!(
                content_domain(key.domain),
                "manifest leaked into offered pool"
            );
        }
        let rebuilt = decode_candidate(
            checked.value().artifact(),
            checked.value().publication(),
            &mut a,
        )
        .expect("raw reconstruction of original wire vectors");
        assert_eq!(
            rebuilt.value().source_count(&mut a).expect("source count"),
            1
        );
        assert_eq!(
            rebuilt.value().source_at(0, &mut a).expect("source"),
            Some(fixtures::MONOID_SOURCE)
        );
        assert_eq!(
            rebuilt.value().source_at(usize::MAX, &mut a).expect("miss"),
            None
        );
        let loaded = snapshot::load(
            candidate.value().artifact.bytes(),
            candidate.value().publication.bytes(),
            &mut a,
        )
        .expect("old synthetic load still checks and admits");
        assert_eq!(loaded.value().artifact(), checked.value().artifact());
        loaded.release(&mut a);
        rebuilt.release(&mut a);
        candidate.release(&mut a);
        slot.take().expect("old owner").release(&mut a);
        assert_eq!(a.live(), 27);
    }

    fn changed_frame(raw: &RawSnapshotCandidate, mode: u8, a: &mut Account) -> Encoded {
        let mut objects = Vec::new();
        for i in 0..raw.pool.len() {
            objects.push(raw.pool.entry_at(i, a).expect("fixture content"));
        }
        objects.push((raw.core.key(), raw.core.bytes()));
        objects.push((raw.catalogue.key(), raw.catalogue.bytes()));
        if mode == 0 {
            objects.swap(0, 1);
        } else if mode == 1 {
            objects.insert(0, objects[0]);
        }
        let mut duplicate = Vec::new();
        if mode == 2 {
            for _ in 0..2 {
                duplicate.push(Source {
                    digest: raw.sources[0].digest,
                    bytes: raw.sources[0].bytes.clone(),
                });
            }
        }
        let source_view = if mode == 2 {
            &duplicate[..]
        } else {
            &raw.sources[..]
        };
        wire::encode_object(
            a,
            Domain::Artifact,
            &Artifact {
                objects: &objects,
                sources: source_view,
            },
        )
        .expect("malformed input frame fixture")
    }

    #[test]
    fn candidate_closed_grammar_order_duplicates_and_trailing_refuse() {
        let f = fixture(Some(AnchorKind::ForeignExport), b"raw source");
        let mut creator = Account::open(fixtures::ample()).expect("creator");
        let candidate = raw(&f, &mut creator);
        let baseline = creator.live();
        for mode in 0..3 {
            let changed = changed_frame(candidate.value(), mode, &mut creator);
            let mut a = Account::open(fixtures::ample()).expect("receiver");
            assert_eq!(
                decode_candidate(
                    changed.bytes(),
                    candidate.value().publication.bytes(),
                    &mut a,
                )
                .err(),
                Some(CompositionError::SnapshotOrder)
            );
            assert_eq!(a.live(), 27);
            changed.release(&mut creator);
            assert_eq!(creator.live(), baseline);
        }
        let mut bad_magic = candidate.value().artifact.bytes().to_vec();
        bad_magic[0] ^= 0xff;
        let mut receiver = Account::open(fixtures::ample()).expect("header receiver");
        assert_eq!(
            decode_candidate(
                &bad_magic,
                candidate.value().publication.bytes(),
                &mut receiver,
            )
            .err(),
            Some(CompositionError::BadMagic)
        );
        assert_eq!(receiver.live(), 27);
        let mut bad = candidate.value().artifact.bytes().to_vec();
        bad.push(0);
        let mut a = Account::open(fixtures::ample()).expect("trailing receiver");
        assert!(matches!(
            decode_candidate(&bad, candidate.value().publication.bytes(), &mut a),
            Err(CompositionError::TrailingBytes { count: 1 })
        ));
        assert_eq!(a.live(), 27);
        let forbidden = wire::header(Domain::Map);
        assert_eq!(
            prepare_candidate(&[&forbidden], &[], &mut a).err(),
            Some(CompositionError::SnapshotLocation {
                domain: Domain::Map
            })
        );
        assert_eq!(a.live(), 27);
        let mut publication = candidate.value().publication.bytes().to_vec();
        publication[wire::HEADER_BYTES + 2] ^= 1;
        assert_eq!(
            decode_candidate(candidate.value().artifact.bytes(), &publication, &mut a).err(),
            Some(CompositionError::SnapshotClosure)
        );
        assert_eq!(a.live(), 27);
        candidate.release(&mut creator);
        assert_eq!(creator.live(), 27);
    }

    #[test]
    fn candidate_foreign_decodes_only_as_raw() {
        let f = fixture(
            Some(AnchorKind::ForeignExport),
            b"not a source-fidelity proof",
        );
        let mut a = Account::open(fixtures::ample()).expect("account");
        let candidate = raw(&f, &mut a);
        let mut slot = None;
        let live = a.live();
        assert_eq!(
            snapshot::publish(&mut slot, &staged(&f), &sources(&f), &mut a).err(),
            Some(CompositionError::UnsupportedSourceRule)
        );
        assert!(slot.is_none());
        assert_eq!(a.live(), live);
        let decoded = decode_candidate(
            candidate.value().artifact.bytes(),
            candidate.value().publication.bytes(),
            &mut a,
        )
        .expect("structurally valid foreign data is only raw");
        assert_eq!(
            decoded.value().roots(&mut a).expect("roots"),
            candidate.value().roots(&mut a).expect("roots")
        );
        decoded.release(&mut a);
        candidate.release(&mut a);
        assert_eq!(a.live(), 27);
    }

    #[test]
    fn candidate_full_population_census_precedes_payload() {
        const N: u64 = 8;
        let f = fixture(None, b"");
        let bytes = &f.bodies[0];
        let objects = [bytes.as_slice(); N as usize];
        let sources = [SourceObject { bytes: b"opaque" }; N as usize];
        for event in [Event::SnapshotStagedCensus, Event::SnapshotSourceCensus] {
            for short in [false, true] {
                let mut a = Account::open(fixtures::ample()).expect("account");
                take_census_visits();
                meter::cut_at(event, CounterId::Work, N - u64::from(short));
                let r = refusal(prepare_candidate(&objects, &sources, &mut a));
                meter::clear_cut();
                let expected = if short {
                    event
                } else if event == Event::SnapshotStagedCensus {
                    Event::SnapshotSourceCensus
                } else {
                    Event::SnapshotInputRetain
                };
                assert_eq!(r.event_code(), expected.code());
                assert_eq!(r.counter(), CounterId::Work.code());
                assert_eq!(
                    r.denied(),
                    if expected == Event::SnapshotInputRetain {
                        2
                    } else {
                        N
                    }
                );
                assert_eq!(
                    take_census_visits(),
                    if !short && event == Event::SnapshotSourceCensus {
                        (N, N)
                    } else {
                        (0, 0)
                    }
                );
                assert_eq!(a.live(), 27);
            }
        }
    }

    #[test]
    fn candidate_layout_exact_short_cleanup() {
        let f = fixture(Some(AnchorKind::ForeignExport), b"layout source");
        for short in [false, true] {
            let mut a = Account::open(fixtures::ample()).expect("account");
            meter::cut_at(
                Event::SnapshotRootReserve,
                CounterId::Live,
                size_of::<RawSnapshotCandidate>() as u64 - u64::from(short),
            );
            let result = prepare_candidate(&staged(&f), &sources(&f), &mut a);
            meter::clear_cut();
            if short {
                let r = refusal(result);
                assert_eq!(r.event_code(), Event::SnapshotRootReserve.code());
                assert_eq!(r.counter(), CounterId::Live.code());
                assert_eq!(r.denied(), size_of::<RawSnapshotCandidate>() as u64);
            } else {
                result.expect("exact root region").release(&mut a);
            }
            assert_eq!(a.live(), 27);
        }
        for counter in [CounterId::Read, CounterId::Output] {
            for short in [false, true] {
                let mut a = Account::open(fixtures::ample()).expect("view account");
                let candidate = raw(&f, &mut a);
                let debit = if counter == CounterId::Read {
                    size_of::<RawSnapshotCandidate>()
                } else {
                    size_of::<Result<&ContentPool, CompositionError>>()
                };
                let before = [
                    a.spent(CounterId::Work),
                    a.spent(CounterId::Read),
                    a.spent(CounterId::Output),
                ];
                meter::cut_at(
                    Event::SnapshotInventoryRead,
                    counter,
                    debit as u64 - u64::from(short),
                );
                let result = candidate.value().pool(&mut a);
                meter::clear_cut();
                if short {
                    let r = refusal(result);
                    assert_eq!(r.event_code(), Event::SnapshotInventoryRead.code());
                    assert_eq!(r.counter(), counter.code());
                    assert_eq!(r.denied(), debit as u64);
                    assert_eq!(
                        [
                            a.spent(CounterId::Work),
                            a.spent(CounterId::Read),
                            a.spent(CounterId::Output),
                        ],
                        before
                    );
                } else {
                    assert_eq!(result.expect("exact view grant").len(), f.bodies.len());
                }
                candidate.release(&mut a);
                assert_eq!(a.live(), 27);
            }
        }
        println!(
            "M2A_LAYOUT raw={} source={} parsed={} result_pool={} result_slice={} result_optional_slice={}",
            size_of::<RawSnapshotCandidate>(),
            size_of::<Source>(),
            size_of::<Parsed<'_>>(),
            size_of::<Result<&ContentPool, CompositionError>>(),
            size_of::<Result<&[u8], CompositionError>>(),
            size_of::<Result<Option<&[u8]>, CompositionError>>()
        );
    }

    #[test]
    fn candidate_every_standalone_template_is_reconstructed() {
        let f = fixture(None, b"");
        for bytes in f.bodies.iter().take(6) {
            let mut a = Account::open(fixtures::ample()).expect("creator");
            meter::watch_at(Event::CheckerTemplateEnter);
            let candidate =
                prepare_candidate(&[bytes], &[], &mut a).expect("standalone raw template");
            assert_eq!(meter::take_watch().expect("independent entry").0, 1);
            let mut receiver = Account::open(fixtures::ample()).expect("receiver");
            meter::watch_at(Event::CheckerTemplateEnter);
            let loaded = decode_candidate(
                candidate.value().artifact.bytes(),
                candidate.value().publication.bytes(),
                &mut receiver,
            )
            .expect("standalone cold reconstruction");
            assert_eq!(meter::take_watch().expect("cold independent entry").0, 1);
            loaded.release(&mut receiver);
            assert_eq!(receiver.live(), 27);
            candidate.release(&mut a);
            assert_eq!(a.live(), 27);
        }
        let mut invalid = f.bodies[0].clone();
        assert_eq!(invalid.len(), wire::HEADER_BYTES + 9);
        invalid[wire::HEADER_BYTES + 5..].copy_from_slice(&1_u32.to_le_bytes());
        let mut a = Account::open(fixtures::ample()).expect("bad-template receiver");
        meter::watch_at(Event::CheckerTemplateEnter);
        assert!(matches!(
            prepare_candidate(&[&invalid], &[], &mut a),
            Err(CompositionError::OutOfScope { .. })
        ));
        assert_eq!(
            meter::take_watch()
                .expect("malformed standalone reached checker")
                .0,
            1
        );
        assert_eq!(a.live(), 27);
        let mut creator = Account::open(fixtures::ample()).expect("cold malformed creator");
        let good = prepare_candidate(&[&f.bodies[0]], &[], &mut creator).expect("good template");
        let mut artifact = good.value().artifact.bytes().to_vec();
        let at = wire::HEADER_BYTES + 8 + 8 + wire::HEADER_BYTES + 5;
        artifact[at..at + 4].copy_from_slice(&1_u32.to_le_bytes());
        let mut a = Account::open(fixtures::ample()).expect("cold malformed receiver");
        meter::watch_at(Event::CheckerTemplateEnter);
        assert!(matches!(
            decode_candidate(&artifact, good.value().publication.bytes(), &mut a),
            Err(CompositionError::OutOfScope { .. })
        ));
        assert_eq!(
            meter::take_watch()
                .expect("cold malformed reached checker")
                .0,
            1
        );
        assert_eq!(a.live(), 27);
        good.release(&mut creator);
        assert_eq!(creator.live(), 27);
    }

    fn arm_phase(phase: u8, counter: CounterId, remaining: u64) {
        meter::clear_cut();
        PHASE_CUT.with(|v| v.set(Some((phase, counter, remaining))));
        PHASE_ENTRY.with(|v| v.set(None));
        PHASE_EFFECTS.with(|v| v.set([0; 8]));
    }

    fn spent(a: &Account) -> [u64; 3] {
        [
            a.spent(CounterId::Work),
            a.spent(CounterId::Read),
            a.spent(CounterId::Output),
        ]
    }

    fn finish_phase(phase: u8) -> ([u64; 3], [u64; 8]) {
        meter::clear_cut();
        assert!(
            PHASE_CUT.with(|v| v.replace(None)).is_none(),
            "phase was not reached"
        );
        let (reached, entry) = PHASE_ENTRY.with(|v| v.replace(None)).expect("phase entry");
        assert_eq!(reached, phase);
        (entry, PHASE_EFFECTS.with(|v| v.get()))
    }

    #[test]
    fn candidate_used_source_read_precedes_dereference() {
        for counter in [CounterId::Work, CounterId::Read] {
            for short in [false, true] {
                let mut a = Account::open(fixtures::ample()).expect("flag account");
                let before = spent(&a);
                PHASE_EFFECTS.with(|v| v.set([0; 8]));
                meter::cut_at(Event::SnapshotRead, counter, 1 - u64::from(short));
                let result = check_used_sources(&[1], &mut a);
                meter::clear_cut();
                assert_eq!(PHASE_EFFECTS.with(|v| v.get())[1], u64::from(!short));
                if short {
                    let r = refusal(result);
                    assert_eq!(r.event_code(), Event::SnapshotRead.code());
                    assert_eq!(r.counter(), counter.code());
                    assert_eq!(r.denied(), 1);
                    assert_eq!(spent(&a), before);
                } else {
                    result.expect("exact flag grant");
                }
                assert_eq!(a.live(), 27);
            }
        }
        let mut a = Account::open(fixtures::ample()).expect("unused flag account");
        assert_eq!(
            check_used_sources(&[0], &mut a),
            Err(CompositionError::SnapshotClosure)
        );
        assert_eq!(a.live(), 27);
        let f = fixture(Some(AnchorKind::ForeignExport), b"flag closure source");
        for counter in [CounterId::Work, CounterId::Read] {
            let mut a = Account::open(fixtures::ample()).expect("late flag account");
            let old = raw(&f, &mut a);
            let baseline = a.live();
            arm_phase(1, counter, 0);
            let r = refusal(prepare_candidate(&staged(&f), &sources(&f), &mut a));
            let (entry, effects) = finish_phase(1);
            assert_eq!(r.event_code(), Event::SnapshotRead.code());
            assert_eq!(r.counter(), counter.code());
            assert_eq!(r.denied(), 1);
            assert_eq!(effects[1], 0);
            assert_eq!(spent(&a), entry);
            assert_eq!(a.live(), baseline);
            old.release(&mut a);
            assert_eq!(a.live(), 27);
        }
    }

    #[test]
    fn candidate_artifact_length_discovery_precedes_visits() {
        let f = fixture(Some(AnchorKind::ForeignExport), b"descriptor source");
        for short in [false, true] {
            let mut a = Account::open(fixtures::ample()).expect("discovery account");
            let old = raw(&f, &mut a);
            let baseline = a.live();
            let n = old.value().pool.len() + 2;
            let m = old.value().sources.len();
            let descriptors = n * size_of::<(Key, &[u8])>() + m * size_of::<Source>();
            let traffic = 2 * descriptors
                + f.bodies.iter().map(Vec::len).sum::<usize>()
                + old.value().core.bytes().len()
                + old.value().catalogue.bytes().len()
                + f.source.as_ref().expect("source").len();
            arm_phase(2, CounterId::Read, descriptors as u64 - u64::from(short));
            let r = refusal(prepare_candidate(&staged(&f), &sources(&f), &mut a));
            let (entry, effects) = finish_phase(2);
            assert_eq!(r.event_code(), Event::SnapshotRead.code());
            assert_eq!(r.counter(), CounterId::Read.code());
            assert_eq!(
                r.denied(),
                (if short { descriptors } else { traffic }) as u64
            );
            assert_eq!(effects[2], if short { 0 } else { (n + m) as u64 });
            assert_eq!(
                spent(&a),
                if short {
                    entry
                } else {
                    [
                        entry[0] + (n + m) as u64,
                        entry[1] + descriptors as u64,
                        entry[2],
                    ]
                }
            );
            assert_eq!(a.live(), baseline);
            old.release(&mut a);
            assert_eq!(a.live(), 27);
        }
    }

    #[test]
    fn candidate_decode_validation_precharges_reads_and_copies() {
        let f = fixture(Some(AnchorKind::ForeignExport), b"decode precharge source");
        let pair_read = size_of::<(Domain, Key)>() as u64;
        let pair_output =
            (size_of::<(Domain, Key)>() + size_of::<Result<Key, CompositionError>>()) as u64;
        let frame_read = (size_of::<[Key; 3]>() + size_of::<&[u8]>()) as u64;
        let reference_read = (2 * size_of::<Key>()) as u64;
        for phase in 3..=7 {
            let counters: &[CounterId] = if phase < 5 {
                &[CounterId::Read]
            } else {
                &[CounterId::Read, CounterId::Output]
            };
            for &counter in counters {
                for short in [false, true] {
                    let mut a = Account::open(fixtures::ample()).expect("decode account");
                    let old = raw(&f, &mut a);
                    let baseline = a.live();
                    let artifact = old.value().artifact.bytes();
                    let publication = old.value().publication.bytes();
                    let payload_read = (2 * (artifact.len() + publication.len())) as u64;
                    let (event, debit) = match phase {
                        3 => (
                            Event::SnapshotInventoryRead,
                            (4 * size_of::<&[u8]>()) as u64,
                        ),
                        4 => (Event::SnapshotRead, payload_read),
                        5 => (
                            Event::SnapshotInventoryWrite,
                            if counter == CounterId::Read {
                                frame_read
                            } else {
                                size_of::<DecodeFrame<'_>>() as u64
                            },
                        ),
                        6 => (
                            Event::SnapshotInventoryRead,
                            if counter == CounterId::Read {
                                pair_read
                            } else {
                                pair_output
                            },
                        ),
                        7 => (
                            Event::SnapshotInventoryWrite,
                            if counter == CounterId::Read {
                                reference_read
                            } else {
                                size_of::<DecodeReferences>() as u64
                            },
                        ),
                        _ => unreachable!(),
                    };
                    arm_phase(phase, counter, debit - u64::from(short));
                    let r = refusal(decode_candidate(artifact, publication, &mut a));
                    let (entry, effects) = finish_phase(phase);
                    let (denied_event, denied) = if short {
                        (event, debit)
                    } else {
                        match phase {
                            3 => (Event::SnapshotRead, payload_read),
                            4 => (Event::SnapshotInventoryWrite, frame_read),
                            5 | 7 => (
                                Event::SnapshotInventoryRead,
                                if counter == CounterId::Read {
                                    pair_read
                                } else {
                                    pair_output
                                },
                            ),
                            6 => {
                                if counter == CounterId::Read {
                                    (Event::SnapshotRead, wire::REFERENCE_BYTES as u64)
                                } else {
                                    (
                                        Event::SnapshotInventoryWrite,
                                        size_of::<DecodeReferences>() as u64,
                                    )
                                }
                            }
                            _ => unreachable!(),
                        }
                    };
                    assert_eq!(r.event_code(), denied_event.code(), "phase {phase}");
                    assert_eq!(r.counter(), counter.code(), "phase {phase}");
                    assert_eq!(r.denied(), denied, "phase {phase}");
                    assert_eq!(effects[phase as usize], u64::from(!short), "phase {phase}");
                    if short {
                        assert_eq!(spent(&a), entry, "atomic denial at phase {phase}");
                    }
                    assert_eq!(a.live(), baseline, "raw and validation owner cleanup");
                    old.release(&mut a);
                    assert_eq!(a.live(), 27);
                }
            }
        }
        let mut a = Account::open(fixtures::ample()).expect("complete decode account");
        let candidate = raw(&f, &mut a);
        let decoded = decode_candidate(
            candidate.value().artifact.bytes(),
            candidate.value().publication.bytes(),
            &mut a,
        )
        .expect("all prepaid phases complete");
        decoded.release(&mut a);
        candidate.release(&mut a);
        assert_eq!(a.live(), 27);
        println!(
            "M2A_R1_LAYOUT frame={} refs={} scratch={} pair={} key_result={}",
            size_of::<DecodeFrame<'_>>(),
            size_of::<DecodeReferences>(),
            decode_scratch_bytes(),
            size_of::<(Domain, Key)>(),
            size_of::<Result<Key, CompositionError>>()
        );
    }

    fn o007_f01_counters(a: &Account) -> [u64; 8] {
        [
            CounterId::Work,
            CounterId::Read,
            CounterId::Compare,
            CounterId::Output,
            CounterId::Hashed,
            CounterId::Allowance,
            CounterId::Live,
            CounterId::Candidates,
        ]
        .map(|counter| a.spent(counter))
    }

    fn o007_f01_source_insert_boundary(short: bool) {
        let source = b"O007 duplicate source";
        let n = source.len() as u64;
        let descriptor = size_of::<Vec<u8>>() as u64;
        let mut a = Account::open(fixtures::ample()).expect("boundary account");
        let baseline = a.live();
        let result = b1b::owned(&mut a, |a| {
            let mut rows = b1b::vector(a, Event::SnapshotReserve, 2)?;
            source_insert(&mut rows, source, a)?;
            let before = o007_f01_counters(a);
            let live = a.live();
            meter::watch_at(Event::SnapshotCompare);
            meter::cut_at(
                Event::SnapshotCompare,
                CounterId::Read,
                32 + descriptor - u64::from(short),
            );
            let inserted = source_insert(&mut rows, source, a);
            meter::clear_cut();
            let comparisons = meter::take_watch().expect("duplicate digest scan").0;
            assert_eq!(
                comparisons,
                if short { 1 } else { 2 },
                "O007-F01 descriptor denial must precede the byte comparison"
            );
            let mut expected = before;
            expected[0] += if short { 2 } else { 4 };
            expected[1] += n + 32 + if short { 0 } else { descriptor };
            expected[2] += 64 + if short { 0 } else { 2 * n };
            expected[4] += n;
            assert_eq!(o007_f01_counters(a), expected, "complete boundary debit");
            assert_eq!(a.live(), live, "deduplication allocates no new owner");
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].bytes, source);
            if short {
                let r = refusal(inserted);
                assert_eq!(r.event_code(), Event::SnapshotRead.code());
                assert_eq!(r.counter(), CounterId::Read.code());
                assert_eq!(r.accepted(), before[1] + n + 32);
                assert_eq!(r.denied(), descriptor);
                assert_eq!(r.ceiling(), r.accepted() + descriptor - 1);
                assert_eq!(a.refusal(), Some(r));
                assert_eq!(a.charge(Event::SnapshotSourceWrite, Debit::NONE), Err(r));
                assert_eq!(o007_f01_counters(a), expected, "first status is sticky");
                Err(CompositionError::Resource(r))
            } else {
                inserted.expect("exact descriptor grant completes duplicate insertion");
                assert!(a.refusal().is_none());
                Ok(rows)
            }
        });
        if short {
            assert!(matches!(result, Err(CompositionError::Resource(_))));
        } else {
            result.expect("exact table owner").release(&mut a);
        }
        assert_eq!(a.live(), baseline, "all temporary ownership released");
        println!("O007-F01 direct short={short} descriptor={descriptor} source={n}");
    }

    #[test]
    fn o007_f01_source_descriptor_one_short() {
        o007_f01_source_insert_boundary(true);
    }

    #[test]
    fn o007_f01_source_descriptor_exact() {
        o007_f01_source_insert_boundary(false);
    }

    #[test]
    fn o007_f01_prepare_duplicate_source_preserves_owner_and_bytes() {
        let f = fixture(Some(AnchorKind::SyntheticFixture), fixtures::MONOID_SOURCE);
        let inputs = staged(&f);
        let source = f.source.as_deref().expect("used source");
        let duplicate = [
            SourceObject { bytes: source },
            SourceObject { bytes: source },
        ];
        let mut creator = Account::open(fixtures::ample()).expect("creator");
        let original = raw(&f, &mut creator);
        let creator_live = creator.live();
        let mut a = Account::open(fixtures::ample()).expect("receiver");
        let predecessor = raw(&f, &mut a);
        let baseline = a.live();
        let descriptor = size_of::<Vec<u8>>() as u64;
        meter::watch_at(Event::SnapshotCompare);
        meter::cut_at(Event::SnapshotCompare, CounterId::Read, 32 + descriptor - 1);
        let denied = prepare_candidate(&inputs, &duplicate, &mut a);
        meter::clear_cut();
        let comparisons = meter::take_watch().expect("public duplicate scan").0;
        assert_eq!(comparisons, 1, "descriptor denied before second comparison");
        let r = refusal(denied);
        assert_eq!(r.event_code(), Event::SnapshotRead.code());
        assert_eq!(r.counter(), CounterId::Read.code());
        assert_eq!(r.denied(), descriptor);
        assert_eq!(r.ceiling(), r.accepted() + descriptor - 1);
        assert_eq!(a.refusal(), Some(r));
        assert_eq!(
            a.live(),
            baseline,
            "failed preparation preserves predecessor"
        );
        assert_eq!(
            predecessor.value().artifact.bytes(),
            original.value().artifact.bytes()
        );
        assert_eq!(
            creator.live(),
            creator_live,
            "borrowed creator is untouched"
        );
        predecessor.release(&mut a);
        assert_eq!(a.live(), 27);

        let mut exact = Account::open(fixtures::ample()).expect("public exact receiver");
        meter::watch_at(Event::SnapshotCompare);
        meter::cut_at(Event::SnapshotCompare, CounterId::Read, 32 + descriptor);
        let result = prepare_candidate(&inputs, &duplicate, &mut exact);
        meter::clear_cut();
        assert_eq!(meter::take_watch().expect("exact duplicate scan").0, 2);
        let r = refusal(result);
        assert_eq!(r.counter(), CounterId::Read.code());
        assert_eq!(
            r.ceiling(),
            r.accepted(),
            "descriptor used the exact remainder"
        );
        assert_eq!(r.event_code(), Event::SnapshotInventoryRead.code());
        assert_eq!(r.denied(), ContentPool::entry_bytes());
        assert_eq!(exact.refusal(), Some(r));
        assert_eq!(exact.live(), 27);

        let mut positive = Account::open(fixtures::ample()).expect("ample receiver");
        let candidate = prepare_candidate(&inputs, &duplicate, &mut positive)
            .expect("two identical used source inputs deduplicate successfully");
        assert_eq!(
            candidate
                .value()
                .source_count(&mut positive)
                .expect("count"),
            1
        );
        assert_eq!(
            candidate.value().artifact.bytes(),
            original.value().artifact.bytes()
        );
        assert_eq!(
            candidate.value().publication.bytes(),
            original.value().publication.bytes()
        );
        let mut slot = None;
        assert!(
            snapshot::publish(&mut slot, &inputs, &duplicate, &mut positive)
                .expect("legacy synthetic duplicate sources still publish")
                .is_none()
        );
        let published = slot.take().expect("published owner");
        assert_eq!(
            published.value().artifact(),
            original.value().artifact.bytes()
        );
        assert_eq!(
            published.value().publication(),
            original.value().publication.bytes()
        );
        published.release(&mut positive);
        candidate.release(&mut positive);
        assert_eq!(positive.live(), 27);
        original.release(&mut creator);
        assert_eq!(creator.live(), 27);
        println!("O007-F01 public short/exact/ample descriptor={descriptor}");
    }
}
