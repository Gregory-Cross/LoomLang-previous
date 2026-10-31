//! Successor-only B1b snapshots. Content inventories and source catalogue have separate roots;
//! the exact artifact includes both manifests, never itself or the publication. Query objects have
//! no allowed location. Construction is private until the single final metered slot replacement.
use super::meter::{Account, Debit, Event};
use super::snapshot_candidate::{
    Artifact, Catalogue, Core, Publication, Source, content_domain, domain, inventory, parse,
    source_insert,
};
use super::wire::{Domain, Encoded, Key, Reader};
use super::{Charged, CompositionError, ContentPool};
use super::{b1b, exact, reconstruct, syntax, wire};
use std::mem::size_of;

#[derive(Clone, Copy)]
pub struct SourceObject<'a> {
    pub bytes: &'a [u8],
}
#[derive(Debug)]
pub struct Snapshot {
    pool: ContentPool,
    sources: Vec<Source>,
    core: Key,
    catalogue: Key,
    artifact: Encoded,
    publication: Encoded,
}
impl Snapshot {
    pub fn roots(&self) -> [Key; 3] {
        [self.core, self.catalogue, self.artifact.key()]
    }
    pub fn publication(&self) -> &[u8] {
        self.publication.bytes()
    }
    pub fn publication_key(&self) -> Key {
        self.publication.key()
    }
    pub fn artifact(&self) -> &[u8] {
        self.artifact.bytes()
    }
    pub fn pool(&self) -> &ContentPool {
        &self.pool
    }
}
fn check_inventory(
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
                        if anchor.length != sources[j].bytes.len() as u64 {
                            return Err(CompositionError::SourceAnchorMismatch);
                        }
                        if anchor.kind != syntax::AnchorKind::SyntheticFixture {
                            return Err(CompositionError::UnsupportedSourceRule);
                        }
                        let selection =
                            super::synthetic::select_synthetic_source(&sources[j].bytes, a)?;
                        let faithful = reconstruct::check_source_fidelity(pool, key, &selection, a);
                        selection.release(a);
                        faithful?;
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
        for &flag in &flags {
            b1b::read(a, Event::SnapshotRead, 1)?;
            if flag == 0 {
                return Err(CompositionError::SnapshotClosure);
            }
        }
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

fn construct(
    base: Option<&Snapshot>,
    staged: &[&[u8]],
    source_input: &[SourceObject<'_>],
    a: &mut Account,
) -> Result<Charged<Snapshot>, CompositionError> {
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
        let base_count = base.map_or(0, |b| b.pool.len().saturating_sub(2));
        let capacity = base_count
            .checked_add(staged.len())
            .and_then(|n| n.checked_add(2))
            .ok_or(CompositionError::SnapshotClosure)?;
        let mut pool = ContentPool::with_capacity(a, capacity)?;
        let source_count = base
            .map_or(0, |b| b.sources.len())
            .checked_add(source_input.len())
            .ok_or(CompositionError::SnapshotClosure)?;
        let mut sources = b1b::vector(a, Event::SnapshotReserve, source_count)?;
        if let Some(base) = base {
            b1b::read(a, Event::SnapshotInventoryRead, size_of::<Snapshot>())?;
            for i in 0..base.pool.len() {
                let (k, b) = base.pool.entry_at(i, a)?;
                if content_domain(k.domain) {
                    pool.admit(b, a)?;
                } else if !matches!(k.domain, Domain::CoreManifest | Domain::CatalogueManifest) {
                    return Err(CompositionError::SnapshotLocation { domain: k.domain });
                }
            }
            for source in &base.sources {
                b1b::read(a, Event::SnapshotRead, size_of::<Source>())?;
                source_insert(&mut sources, &source.bytes, a)?;
            }
        }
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
        check_inventory(&pool, &sources, a)?;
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
        let core = pool.insert(core, a)?;
        let catalogue = wire::encode_object(
            a,
            Domain::CatalogueManifest,
            &Catalogue {
                inventory: inventory.value(),
                sources: &sources,
            },
        )?;
        let catalogue = pool.insert(catalogue, a)?;
        inventory.release(a);
        let objects = b1b::owned(a, |a| {
            let mut objects = b1b::vector(a, Event::SnapshotReserve, pool.len())?;
            for i in 0..pool.len() {
                let item = pool.entry_at(i, a)?;
                b1b::push(a, Event::SnapshotInventoryWrite, &mut objects, item)?;
            }
            Ok(objects)
        })?;
        let mut read_bytes = 2 * size_of::<(Key, &[u8])>() * objects.value().len()
            + 2 * size_of::<Source>() * sources.len();
        for (_, b) in objects.value() {
            read_bytes = read_bytes.saturating_add(b.len());
        }
        for source in &sources {
            read_bytes = read_bytes.saturating_add(source.bytes.len());
        }
        b1b::read(a, Event::SnapshotRead, read_bytes)?;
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
            &Publication([core, catalogue, artifact.key()]),
        )?;
        a.reserve(Event::SnapshotRootReserve, size_of::<Snapshot>() as u64)?;
        a.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 1,
                output: size_of::<Snapshot>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(Snapshot {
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

/// The only publication path. All source/closure/index/root checks have completed in a private
/// successor before the complete pointer write is authorized. The active account reserves the
/// borrowed predecessor while the new owner is constructed. The returned predecessor remains charged
/// to its creator account until explicitly released there; the successor belongs to this account.
pub fn publish(
    slot: &mut Option<Charged<Snapshot>>,
    staged: &[&[u8]],
    sources: &[SourceObject<'_>],
    a: &mut Account,
) -> Result<Option<Charged<Snapshot>>, CompositionError> {
    let retained = slot.as_ref().map_or(0, Charged::footprint);
    a.reserve(Event::SnapshotOldRetain, retained)?;
    let next = construct(slot.as_ref().map(Charged::value), staged, sources, a);
    // The private successor owns all new regions; the borrowed predecessor reservation covers the
    // whole operation even when its Charged owner was produced under a different account.
    let next = match next {
        Ok(next) => next,
        Err(e) => {
            a.release(retained);
            return Err(e);
        }
    };
    if let Err(e) = publication_charge(a) {
        next.release(a);
        a.release(retained);
        return Err(e);
    }
    let old = slot.replace(next);
    a.release(retained);
    Ok(old)
}
pub(crate) fn publication_charge(a: &mut Account) -> Result<(), CompositionError> {
    a.charge(
        Event::SnapshotPublish,
        Debit {
            work: 1,
            read: size_of::<Option<Charged<Snapshot>>>() as u64,
            output: size_of::<Option<Charged<Snapshot>>>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

/// No legacy snapshot adapter. Rebuilds every content/index/source check and all manifests from
/// raw bytes, then compares complete artifact and publication bytes. No producer cache is accepted.
pub fn load(
    artifact: &[u8],
    publication: &[u8],
    a: &mut Account,
) -> Result<Charged<Snapshot>, CompositionError> {
    let retained = (artifact.len() as u64).saturating_add(publication.len() as u64);
    a.reserve(Event::SnapshotInputRetain, retained)?;
    let result = (|| {
        let parsed = parse(artifact, publication, a)?;
        let next = construct(None, &parsed.value().staged, &parsed.value().sources, a);
        parsed.release(a);
        let next = next?;
        let checked = (|| {
            if !wire::same_bytes(a, Event::SnapshotCompare, artifact, next.value().artifact())?
                || !wire::same_bytes(
                    a,
                    Event::SnapshotCompare,
                    publication,
                    next.value().publication(),
                )?
            {
                return Err(CompositionError::SnapshotClosure);
            }
            let mut r = Reader::at(publication, wire::HEADER_BYTES, Event::SnapshotRead);
            for (d, key) in [
                (Domain::CoreManifest, next.value().core),
                (Domain::CatalogueManifest, next.value().catalogue),
                (Domain::Artifact, next.value().artifact.key()),
            ] {
                let supplied = r.reference(a, d)?;
                if !wire::same_bytes(
                    a,
                    Event::SnapshotCompare,
                    &supplied.reference(),
                    &key.reference(),
                )? {
                    return Err(CompositionError::SnapshotClosure);
                }
            }
            r.finish()?;
            Ok(())
        })();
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
