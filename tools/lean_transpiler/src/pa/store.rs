//! SOURCE: P3S archive transport and P3R fresh reconstruction under explicit policies.
use super::{
    CorpusLocator, PaError, PaStoreCommit, PaStoreError as Error, PaStorePolicy, StoredPaPackage,
    format::{self, Manifest, Section},
};
use master_graph_types::composition::meter::{
    Account, Debit, EVENT_REGISTRY_ID, Event, ExternalBound,
};
use master_graph_types::composition::{CompositionError, wire};
use std::{
    fs::File,
    io::{Read, Write},
    mem::size_of,
    path::Path,
};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as disk;
#[cfg(not(windows))]
#[path = "store/unsupported.rs"]
mod disk;

const COMMIT_SIZE: usize = 64;
const COMMIT_MAGIC: &[u8; 8] = b"LOOMPS1\n";
const MANIFEST: &str = "manifest.bin";
const COMMIT: &str = "COMMIT";
const NEXT: &str = "COMMIT.next";
const SLOT: [&str; 2] = ["slot0", "slot1"];
const FILES: [&str; 7] = [
    "manifest.bin",
    "source.ndjson",
    "census.bin",
    "selection.bin",
    "answers.bin",
    "cores.bin",
    "receipt.bin",
];
// SOURCE: Fixed streaming SHA object, message schedule, padding/block/output and round scalars.
const HASH_WORK: u64 = (2 * size_of::<wire::Sha256>()
    + size_of::<[u32; 64]>()
    + 3 * size_of::<[u8; 64]>()
    + 4 * size_of::<[u32; 8]>()
    + size_of::<[u32; 16]>()) as u64;
const WORK: u64 = HASH_WORK
    + (8 * size_of::<[u64; 10]>()
        + 4 * size_of::<[u8; COMMIT_SIZE]>()
        + 3 * size_of::<StoredPaPackage>()
        + 3 * size_of::<PaStoreCommit>()
        + 4 * size_of::<Manifest<'static>>()
        + 4 * size_of::<[Option<Section<'static>>; 6]>()
        + 4 * size_of::<[Option<&'static [u8]>; 6]>()
        + 8 * size_of::<File>()
        + 2 * size_of::<PaStorePolicy>()) as u64;

fn frame(a: &mut Account) -> Result<(), Error> {
    a.charge(
        Event::PaPackageRead,
        Debit {
            work: 1,
            read: WORK,
            output: 4 * WORK,
            ..Debit::NONE
        },
    )?;
    Ok(())
}
fn add(x: u64, y: u64) -> Result<u64, Error> {
    x.checked_add(y).ok_or(PaError::Overflow.into())
}
fn mul(x: u64, y: u64) -> Result<u64, Error> {
    x.checked_mul(y).ok_or(PaError::Overflow.into())
}
fn hash(bytes: &[u8], a: &mut Account) -> Result<[u8; 32], Error> {
    // SOURCE: wire.rs729-836 has64schedule words,64rounds,8state words and fixed buffers.
    // At most floor(n/64)+2 compression blocks. Per block16384 scalar steps and32 complete
    // HASH_WORK traversals conservatively cover all local scalar/schedule/copy traffic.
    // The existing primitive additionally charges the external input R/H; no price is inferred
    // from observed spending, and this is a logical source bound, never physical stack/RAM.
    let blocks = add(bytes.len() as u64 / 64, 2)?;
    let traffic = mul(mul(blocks, HASH_WORK)?, 32)?;
    a.charge(
        Event::PaPackageRead,
        Debit {
            work: mul(blocks, 16384)?,
            read: traffic,
            output: traffic,
            ..Debit::NONE
        },
    )?;
    wire::hash_input(a, Event::PaPackageRead, bytes).map_err(|e| match e {
        CompositionError::Resource(r) => Error::from(r),
        CompositionError::AllocationFailed { bytes } => {
            Error::from(PaError::AllocationFailed { bytes })
        }
        _ => Error::from(PaError::RetentionInvariant),
    })
}
fn equal(x: &[u8], y: &[u8], a: &mut Account) -> Result<bool, Error> {
    let n = add(x.len() as u64, y.len() as u64)?;
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: 1,
            read: n,
            compare: n,
            ..Debit::NONE
        },
    )?;
    Ok(x == y)
}
fn bound(n: u64, ceiling: u64, which: ExternalBound, a: &mut Account) -> Result<(), Error> {
    a.charge_external(Event::PaPackageRead, Debit::work(1), &[(which, n, ceiling)])?;
    Ok(())
}
fn number(bytes: &[u8], at: usize) -> Result<u64, Error> {
    let s = bytes.get(at..at + 8).ok_or(PaError::Truncated)?;
    Ok(u64::from_le_bytes(
        s.try_into().map_err(|_| PaError::Truncated)?,
    ))
}
fn census_schema(bytes: &[u8], p: &PaStorePolicy, a: &mut Account) -> Result<(), Error> {
    if bytes.len() < 416 {
        return Err(PaError::Truncated.into());
    }
    // Eight complete frame traversals bound scalar/tag/padding checks and key copies/comparisons.
    // Fixed arrays and moved-from descriptors are separately reserved in WORK.
    let n = bytes.len() as u64;
    a.charge(
        Event::PaCensusRead,
        Debit {
            work: mul(n, 16)?,
            read: mul(n, 8)?,
            compare: mul(n, 8)?,
            output: mul(n, 4)?,
            ..Debit::NONE
        },
    )?;
    if &bytes[..8] != format::CENSUS_MAGIC
        || bytes[8..40] != EVENT_REGISTRY_ID
        || bytes[40..72] != CorpusLocator::PA.sha256
        || number(bytes, 72)? != CorpusLocator::PA.bytes
        || number(bytes, 80)? != 444
    {
        return Err(PaError::Schema.into());
    }
    for (i, (_, v)) in p.limits.bounds().iter().enumerate() {
        if number(bytes, 88 + i * 8)? != *v {
            return Err(PaError::Context.into());
        }
    }
    // G3 policy words are archival here; P3R checks them against the requested rebuild policy.
    let sidecar = number(bytes, 352)?;
    if sidecar > 1 || (sidecar == 0 && bytes[360..392].iter().any(|x| *x != 0)) {
        return Err(PaError::Context.into());
    }
    let profile = number(bytes, 392)?;
    let side = number(bytes, 400)?;
    let total = number(bytes, 408)?;
    bound(total, p.limits.census_rows, ExternalBound::PaCensusRows, a)?;
    if profile != 6801
        || add(profile, side)? != total
        || (side > 0 && sidecar == 0)
        || add(416, mul(total, 80)?)? != n
    {
        return Err(PaError::Inventory.into());
    }
    let mut previous = [0_u64; 10];
    let mut first = true;
    let mut captures = 0_u64;
    for row in bytes[416..].chunks_exact(80) {
        let mut w = [0_u64; 10];
        for (i, v) in w.iter_mut().enumerate() {
            *v = number(row, i * 8)?;
        }
        if w[0] > 1 || w[1] > 5 || w[6] > 7 || w[7] > 3 {
            return Err(PaError::Tag.into());
        }
        if w[0] == 0 {
            captures += 1;
        }
        if !first && previous[..6] >= w[..6] {
            return Err(PaError::DuplicateMember.into());
        }
        first = false;
        match w[1] {
            0 if w[2] <= 6 && w[3] <= u64::from(u32::MAX) && w[4] == 0 && w[5] == 0 => {}
            1 if w[2] <= u64::from(u32::MAX)
                && w[3] <= u64::from(u32::MAX)
                && w[4] == 0
                && w[5] == 0 => {}
            2 if w[2] <= 4 && w[3..6].iter().all(|x| *x == 0) => {}
            3 if w[2] <= u64::from(u32::MAX) && w[3] <= 5 && w[4] == 0 && w[5] == 0 => {}
            4 if w[2..6].iter().all(|x| *x == 0) => {}
            5 if w[2] <= u64::from(u32::MAX)
                && w[3] <= u64::from(u32::MAX)
                && ((w[4] == u64::MAX && w[5] == u64::MAX)
                    || (w[4] <= u64::from(u32::MAX) && w[5] <= u64::from(u32::MAX))) => {}
            _ => return Err(PaError::Tag.into()),
        }
        if w[0] == 1 && (!(w[1] == 2 || w[1] == 3) || w[6] != 6) {
            return Err(PaError::Context.into());
        }
        match (w[7], w[8], w[9]) {
            (0, 1..=11, 0) | (1..=2, 0, 0) | (3, 0..=2, 0) | (3, 3, 0..=1) | (3, 4, 0..=4) => {}
            _ => return Err(PaError::Tag.into()),
        }
        previous = w;
    }
    if captures != profile {
        return Err(PaError::Inventory.into());
    }
    Ok(())
}
fn validate(
    manifest: &[u8],
    members: &[Option<&[u8]>; 6],
    p: &PaStorePolicy,
    a: &mut Account,
) -> Result<usize, Error> {
    frame(a)?;
    bound(
        manifest.len() as u64,
        p.limits.manifest_bytes,
        ExternalBound::PaManifestBytes,
        a,
    )?;
    let mut total = manifest.len() as u64;
    for data in members.iter().flatten() {
        total = add(total, data.len() as u64)?;
    }
    bound(
        total,
        p.limits.package_bytes,
        ExternalBound::PaPackageBytes,
        a,
    )?;
    let digest = hash(manifest, a)?;
    if !equal(&digest, &p.manifest_sha256, a)? {
        return Err(Error::Integrity);
    }
    let parsed = format::parse_manifest(manifest, &p.limits, a)?;
    let result = (|| {
        let m = parsed.value();
        a.charge(
            Event::PaPackageRead,
            Debit {
                work: 14,
                read: size_of::<Manifest>() as u64 + size_of::<[Option<&[u8]>; 6]>() as u64,
                ..Debit::NONE
            },
        )?;
        let mut count = 0;
        for (i, data) in members.iter().enumerate() {
            match (m.sections[i], data) {
                (None, None) => {}
                (Some(section), Some(bytes)) => {
                    if section.bytes != bytes.len() as u64 {
                        return Err(Error::Integrity);
                    }
                    let actual = hash(bytes, a)?;
                    if !equal(&actual, &section.sha256, a)? {
                        return Err(Error::Integrity);
                    }
                    count += 1;
                }
                _ => return Err(Error::Inventory),
            }
        }
        if count != 4 && count != 6 {
            return Err(Error::Inventory);
        }
        if !equal(members[2].ok_or(Error::Inventory)?, m.selected_name, a)? {
            return Err(Error::Integrity);
        }
        census_schema(members[1].ok_or(Error::Inventory)?, p, a)?;
        // answers/optional core/receipt remain exact opaque payloads; no capability is decoded.
        Ok(count)
    })();
    parsed.release(a);
    result
}
fn read_into(file: &mut impl Read, output: &mut [u8], a: &mut Account) -> Result<(), Error> {
    let mut at = 0;
    while at < output.len() {
        let n = (output.len() - at) as u64;
        a.charge(
            Event::PaPackageRead,
            Debit {
                work: 1,
                read: n,
                output: n,
                ..Debit::NONE
            },
        )?;
        let got = file.read(&mut output[at..]).map_err(|e| disk::io(4, e))?;
        if got == 0 {
            return Err(Error::ShortRead);
        }
        at += got;
    }
    a.charge(
        Event::PaPackageRead,
        Debit {
            work: 1,
            read: 1,
            output: 2,
            ..Debit::NONE
        },
    )?;
    let mut extra = [0_u8; 1];
    if file.read(&mut extra).map_err(|e| disk::io(4, e))? != 0 {
        return Err(PaError::Trailing.into());
    }
    Ok(())
}
fn write_all(file: &mut impl Write, bytes: &[u8], a: &mut Account) -> Result<(), Error> {
    let mut at = 0;
    while at < bytes.len() {
        let n = (bytes.len() - at) as u64;
        a.charge(
            Event::PaPackageWrite,
            Debit {
                work: 1,
                read: n,
                output: n,
                ..Debit::NONE
            },
        )?;
        let wrote = file.write(&bytes[at..]).map_err(|e| disk::io(5, e))?;
        if wrote == 0 {
            return Err(Error::ShortRead);
        }
        at += wrote;
    }
    a.charge(Event::PaPackageWrite, Debit::work(1))?;
    file.flush().map_err(|e| disk::io(5, e))
}
fn commit(
    bytes: &[u8; COMMIT_SIZE],
    p: &PaStorePolicy,
    a: &mut Account,
) -> Result<(usize, u64, u64), Error> {
    a.charge(
        Event::PaPackageRead,
        Debit {
            work: COMMIT_SIZE as u64,
            read: COMMIT_SIZE as u64,
            compare: COMMIT_SIZE as u64,
            output: COMMIT_SIZE as u64,
            ..Debit::NONE
        },
    )?;
    if &bytes[..8] != COMMIT_MAGIC {
        return Err(PaError::Schema.into());
    }
    let slot = number(bytes, 8)?;
    let length = number(bytes, 16)?;
    let total = number(bytes, 56)?;
    if slot > 1 || !equal(&bytes[24..56], &p.manifest_sha256, a)? {
        return Err(Error::Integrity);
    }
    bound(
        length,
        p.limits.manifest_bytes,
        ExternalBound::PaManifestBytes,
        a,
    )?;
    bound(
        total,
        p.limits.package_bytes,
        ExternalBound::PaPackageBytes,
        a,
    )?;
    Ok((slot as usize, length, total))
}
fn read_commit(fs: &disk::Fs, a: &mut Account) -> Result<(File, [u8; COMMIT_SIZE]), Error> {
    let mut f = fs.open(None, COMMIT, a)?;
    if disk::length(&f, a)? != COMMIT_SIZE as u64 {
        return Err(Error::Integrity);
    }
    a.charge(
        Event::PaPackageRead,
        Debit {
            work: 1,
            output: COMMIT_SIZE as u64,
            ..Debit::NONE
        },
    )?;
    let mut bytes = [0_u8; COMMIT_SIZE];
    read_into(&mut f, &mut bytes, a)?;
    Ok((f, bytes))
}
fn load(
    fs: &disk::Fs,
    p: &PaStorePolicy,
    a: &mut Account,
) -> Result<(StoredPaPackage, usize), Error> {
    frame(a)?;
    let (pin, record) = read_commit(fs, a)?;
    let (slot, manifest_length, declared_total) = commit(&record, p, a)?;
    let grant = add(size_of::<StoredPaPackage>() as u64, declared_total)?;
    a.reserve(Event::PaPackageRead, grant)?;
    let result = (|| {
        a.charge(
            Event::PaPackageRead,
            Debit {
                work: 1,
                output: 3 * size_of::<StoredPaPackage>() as u64,
                ..Debit::NONE
            },
        )?;
        let mut buffers: [Vec<u8>; 7] = std::array::from_fn(|_| Vec::new());
        let mut total = 0_u64;
        let mut count = 0;
        for i in 0..7 {
            let expected = if i == 0 {
                manifest_length
            } else {
                let parsed = format::parse_manifest(&buffers[0], &p.limits, a)?;
                let value = parsed.value().sections[i - 1].map(|s| s.bytes);
                parsed.release(a);
                match value {
                    Some(n) => n,
                    None => break,
                }
            };
            total = add(total, expected)?;
            bound(total, declared_total, ExternalBound::PaPackageBytes, a)?;
            let n = usize::try_from(expected).map_err(|_| PaError::Overflow)?;
            let mut file = fs.open(Some(slot), FILES[i], a)?;
            if disk::length(&file, a)? != expected {
                return Err(Error::Integrity);
            }
            a.charge(
                Event::PaPackageRead,
                Debit {
                    work: 1,
                    output: expected,
                    ..Debit::NONE
                },
            )?;
            buffers[i]
                .try_reserve_exact(n)
                .map_err(|_| PaError::AllocationFailed { bytes: expected })?;
            if buffers[i].capacity() != n {
                return Err(PaError::RetentionInvariant.into());
            }
            buffers[i].resize(n, 0);
            read_into(&mut file, &mut buffers[i], a)?;
            if i > 0 {
                count += 1;
            }
        }
        if total != declared_total {
            return Err(Error::Integrity);
        }
        fs.inventory(Some(slot), &FILES[..count + 1], a)?;
        let members = std::array::from_fn(|i| {
            if i < count {
                Some(buffers[i + 1].as_slice())
            } else {
                None
            }
        });
        validate(&buffers[0], &members, p, a)?;
        drop(pin); // pins COMMIT against replacement through complete active inventory/read validation.
        Ok((
            StoredPaPackage {
                buffers,
                count,
                grant,
            },
            slot,
        ))
    })();
    if result.is_err() {
        a.release(grant);
    }
    result
}
/// SOURCE: Reopen exact serialized members under an explicit integrity/policy pin; no source rebuild.
pub fn read_package(
    path: &Path,
    p: &PaStorePolicy,
    a: &mut Account,
) -> Result<StoredPaPackage, Error> {
    let work = add(WORK, disk::workspace(path)?)?;
    a.reserve(Event::PaSessionBorrow, work)?;
    let result = (|| {
        frame(a)?;
        let fs = disk::Fs::new(path, false, a)?;
        fs.root_inventory(a)?;
        let (package, _) = load(&fs, p, a)?;
        Ok(package)
    })();
    a.release(work);
    result
}
/// SOURCE: Inactive-slot staging; flush members, write its manifest last, then replace COMMIT last.
/// The caller supplies exact manifest/member bytes and owns their lifetime on the same Account.
pub fn write_package(
    path: &Path,
    manifest: &[u8],
    members: &[Option<&[u8]>; 6],
    p: &PaStorePolicy,
    a: &mut Account,
) -> Result<PaStoreCommit, Error> {
    let mut borrowed = add(add(WORK, disk::workspace(path)?)?, manifest.len() as u64)?;
    for b in members.iter().flatten() {
        borrowed = add(borrowed, b.len() as u64)?;
    }
    a.reserve(Event::PaSessionBorrow, borrowed)?;
    let result = (|| {
        frame(a)?;
        let count = validate(manifest, members, p, a)?;
        let mut total = manifest.len() as u64;
        for b in members.iter().flatten() {
            total = add(total, b.len() as u64)?;
        }
        let fs = disk::Fs::new(path, true, a)?;
        let _lease = fs.writer(a)?;
        fs.root_inventory(a)?;
        let previous = if fs.exists(None, COMMIT, a)? {
            let (_, old_record) = read_commit(&fs, a)?;
            let mut old_hash = [0_u8; 32];
            a.charge(
                Event::PaPackageRead,
                Debit {
                    work: 1,
                    read: 32,
                    output: 32,
                    ..Debit::NONE
                },
            )?;
            old_hash.copy_from_slice(&old_record[24..56]);
            Some(load(
                &fs,
                &PaStorePolicy {
                    limits: p.limits,
                    manifest_sha256: old_hash,
                },
                a,
            )?)
        } else {
            None
        };
        let staged = (|| {
            let slot = previous.as_ref().map_or(0, |(_, s)| 1 - s);
            fs.prepare(slot, a)?;
            let receipt_grant = size_of::<PaStoreCommit>() as u64;
            a.reserve(Event::PaPackageWrite, receipt_grant)?;
            let published = (|| {
                // All receipt/table/commit frame materialization is prepaid, before any member write.
                a.charge(
                    Event::PaPackageWrite,
                    Debit {
                        work: 1,
                        read: size_of::<PaStorePolicy>() as u64,
                        output: 3 * receipt_grant
                            + 3 * COMMIT_SIZE as u64
                            + size_of::<[Option<File>; 7]>() as u64,
                        ..Debit::NONE
                    },
                )?;
                let receipt = PaStoreCommit {
                    manifest_sha256: p.manifest_sha256,
                    package_bytes: total,
                    grant: receipt_grant,
                };
                let mut pins: [Option<File>; 7] = std::array::from_fn(|_| None);
                for i in 0..count {
                    let mut file = fs.create(Some(slot), format::MEMBERS[i], a)?;
                    write_all(&mut file, members[i].ok_or(Error::Inventory)?, a)?;
                    disk::sync(&file, a)?;
                    if disk::length(&file, a)? != members[i].ok_or(Error::Inventory)?.len() as u64 {
                        return Err(Error::Integrity);
                    }
                    pins[i + 1] = Some(file);
                }
                let mut file = fs.create(Some(slot), MANIFEST, a)?;
                write_all(&mut file, manifest, a)?;
                disk::sync(&file, a)?;
                if disk::length(&file, a)? != manifest.len() as u64 {
                    return Err(Error::Integrity);
                }
                pins[0] = Some(file);
                fs.inventory(Some(slot), &FILES[..count + 1], a)?;
                for pin in pins.iter().flatten() {
                    disk::check_file(pin, a)?;
                }
                let mut record = [0_u8; COMMIT_SIZE];
                record[..8].copy_from_slice(COMMIT_MAGIC);
                record[8..16].copy_from_slice(&(slot as u64).to_le_bytes());
                record[16..24].copy_from_slice(&(manifest.len() as u64).to_le_bytes());
                record[24..56].copy_from_slice(&p.manifest_sha256);
                record[56..64].copy_from_slice(&total.to_le_bytes());
                fs.remove_next(a)?;
                let mut next = fs.create(None, NEXT, a)?;
                write_all(&mut next, &record, a)?;
                disk::sync(&next, a)?;
                if disk::length(&next, a)? != COMMIT_SIZE as u64 {
                    return Err(Error::Integrity);
                }
                drop(next);
                // Final fallible/prepaid operation; no new grant/check/error after successful rename.
                fs.publish(a)?;
                Ok(receipt)
            })();
            if published.is_err() {
                a.release(receipt_grant);
            }
            published
        })();
        if let Some((old, _)) = previous {
            old.release(a);
        }
        staged
    })();
    a.release(borrowed);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use master_graph_types::composition::meter::{CounterId, Limits, REFUSAL_BYTES};
    fn budget(read: u64) -> Limits {
        let n = u64::MAX / 4;
        Limits {
            work: n,
            read,
            compare: n,
            output: n,
            hashed: n,
            allowance: n,
            live: n,
            candidates: n,
            max_depth: u32::MAX,
            max_term_nodes: u32::MAX,
            max_proof_nodes: u32::MAX,
            max_search_states: u32::MAX,
            max_counter_carrier: u32::MAX,
            max_counter_candidates: u32::MAX,
        }
    }
    struct Probe {
        calls: usize,
        deny: bool,
    }
    impl Read for Probe {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            self.calls += 1;
            if self.deny {
                Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
            } else {
                Ok(0)
            }
        }
    }
    #[test]
    fn pa_store_read_refuses_before_buffer_effect() {
        let mut a = Account::open(budget(3)).unwrap();
        a.reserve(Event::PaSessionBorrow, 4).unwrap();
        let mut output = Box::new([0x5a; 4]);
        let mut reader = Probe {
            calls: 0,
            deny: false,
        };
        let before = (
            a.spent(CounterId::Work),
            a.spent(CounterId::Read),
            a.spent(CounterId::Output),
            a.live(),
        );
        assert!(matches!(
            read_into(&mut reader, &mut output[..], &mut a),
            Err(Error::Pa(PaError::Refused(_)))
        ));
        let first = a.refusal().unwrap();
        assert_eq!(first.counter(), CounterId::Read.code());
        assert_eq!(first.denied(), 4);
        assert_eq!(reader.calls, 0);
        assert_eq!(*output, [0x5a; 4]);
        assert_eq!(
            (
                a.spent(CounterId::Work),
                a.spent(CounterId::Read),
                a.spent(CounterId::Output),
                a.live()
            ),
            before
        );
        assert_eq!(a.charge(Event::PaPackageWrite, Debit::work(1)), Err(first));
        drop(output);
        a.release(4);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
    }
    #[test]
    fn pa_store_short_read_and_permission_keep_cleanup() {
        for deny in [false, true] {
            let mut a = Account::open(budget(100)).unwrap();
            a.reserve(Event::PaSessionBorrow, 4).unwrap();
            let mut output = Box::new([0x5a; 4]);
            let mut reader = Probe { calls: 0, deny };
            let result = read_into(&mut reader, &mut output[..], &mut a);
            if deny {
                assert!(matches!(result, Err(Error::Io { operation: 4, .. })));
            } else {
                assert_eq!(result, Err(Error::ShortRead));
            }
            assert_eq!(reader.calls, 1);
            assert_eq!(*output, [0x5a; 4]);
            assert!(a.refusal().is_none());
            drop(output);
            a.release(4);
            assert_eq!(a.live(), REFUSAL_BYTES as u64);
        }
        let mut a = Account::open(budget(5)).unwrap();
        a.reserve(Event::PaSessionBorrow, 4).unwrap();
        let mut output = Box::new([0; 4]);
        let mut reader = std::io::Cursor::new([1, 2, 3, 4]);
        read_into(&mut reader, &mut output[..], &mut a).unwrap();
        assert_eq!(*output, [1, 2, 3, 4]);
        assert_eq!(a.spent(CounterId::Read), 5);
        drop(output);
        a.release(4);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
    }
}

/// SOURCE: Read only this archive, then reconstruct raw/index/census and compare all fixed values.
/// No original fixture, cache, Lean process, network, retained old arena or optional core is used.
pub fn reopen_retained(
    path: &Path,
    p: &super::PaReopenPolicy<'_>,
    a: &mut Account,
) -> Result<super::ReopenedPaCorpus, Error> {
    let frame = (std::mem::size_of::<super::ReopenedPaCorpus>()
        + std::mem::size_of::<super::PaReopenPolicy<'_>>()
        + std::mem::size_of::<[u64; 32]>()) as u64;
    a.reserve(Event::PaSessionBorrow, frame)?;
    let result: Result<super::ReopenedPaCorpus, Error> = (|| {
        // SOURCE: Policy/frame reads and temporary descriptor writes precede annotation-length inspection.
        a.charge(
            Event::PaPackageRead,
            Debit {
                work: 16,
                read: frame,
                output: frame.checked_mul(4).ok_or(PaError::Overflow)?,
                ..Debit::NONE
            },
        )?;
        let annotations = (p.sidecars.len() as u64)
            .checked_mul(std::mem::size_of::<super::SidecarObservation>() as u64)
            .ok_or(PaError::Overflow)?;
        a.reserve(Event::PaSessionBorrow, annotations)?;
        let held: Result<super::ReopenedPaCorpus, Error> = (|| {
            let package = read_package(path, &p.store, a)?;
            let rebuilt: Result<super::ReopenedPaCorpus, Error> = (|| {
                let manifest =
                    super::format::parse_manifest(package.manifest_bytes(), &p.store.limits, a)?;
                let result: Result<super::ReopenedPaCorpus, Error> = (|| {
                    let raw = package.member_bytes(0).ok_or(PaError::Inventory)?;
                    let retained =
                        super::retention::retain_pa(raw, &p.store.limits, &p.g3_limits, a)?;
                    let result: Result<
                        (super::PaCensus, super::replay::ReplayAnswers, u64),
                        Error,
                    > = (|| {
                        let census = super::census::collect_census(
                            &retained,
                            p.sidecars,
                            p.sidecar_provenance,
                            a,
                        )?;
                        let result: Result<(super::replay::ReplayAnswers, u64), Error> = (|| {
                            super::census::compare_census_rows(
                                &census,
                                package.member_bytes(1).ok_or(PaError::Inventory)?,
                                a,
                            )?;
                            let answers = super::replay::fixed_probes(
                                &retained,
                                &census,
                                manifest.value().selected_name,
                                a,
                            )?;
                            let result: Result<u64, Error> = (|| {
                                super::replay::compare_fixed(
                                    &answers,
                                    package.member_bytes(3).ok_or(PaError::Inventory)?,
                                    a,
                                )?;
                                let grant = std::mem::size_of::<super::ReopenedPaCorpus>() as u64;
                                a.reserve(Event::PaQueryWrite, grant)?;
                                if let Err(e) = a.charge(
                                    Event::PaQueryWrite,
                                    Debit {
                                        work: 1,
                                        read: grant,
                                        output: grant,
                                        ..Debit::NONE
                                    },
                                ) {
                                    a.release(grant);
                                    return Err(e.into());
                                }
                                Ok(grant)
                            })();
                            match result {
                                Ok(grant) => Ok((answers, grant)),
                                Err(e) => {
                                    answers.release(a);
                                    Err(e)
                                }
                            }
                        })(
                        );
                        match result {
                            Ok((answers, grant)) => Ok((census, answers, grant)),
                            Err(e) => {
                                census.release(a);
                                Err(e)
                            }
                        }
                    })();
                    match result {
                        Ok((census, answers, grant)) => Ok(super::ReopenedPaCorpus {
                            retained,
                            census,
                            answers,
                            recorded_state: manifest.value().state,
                            grant,
                        }),
                        Err(e) => {
                            super::retention::release_retained(retained, a);
                            Err(e)
                        }
                    }
                })();
                manifest.release(a);
                result
            })();
            package.release(a);
            rebuilt
        })();
        a.release(annotations);
        held
    })();
    a.release(frame);
    result
}
