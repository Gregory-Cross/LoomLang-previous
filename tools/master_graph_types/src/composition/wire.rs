//! MG-COMP-1 framing and typed keys (WIRE_FORMAT section 1), the priced reader, exact-capacity
//! output regions, the encoder driver and streaming SHA-256.
//!
//! `E(domain, body) = MAGIC || U16(1) || U16(1) || U16(domain) || N || body`, a 55-byte header.
//! `Key = (domain, SHA256(E))` and `R(key) = U16(domain) || digest`, 34 bytes. Integers are little
//! endian. The legacy `canonical` module has another magic; its writer and reader are not used here.
//! Its `sha256` copies the input into a growable vector, so the priced path uses the streaming hasher
//! below instead, which allocates nothing. Tests check the two digests agree.
//!
//! Reads of input or stored authority are priced as R; bytes fed to a digest as H; bytes written to
//! output or workspace as O. Hashing input therefore costs R and H; hashing a freshly written region
//! costs H only.

use super::meter::{Account, CounterId, Debit, Event};
use super::storage;
use super::{CompositionError, OccurrenceKind, ProfileField, TagField};

pub const MAGIC: [u8; 17] = *b"LOOM\0COMPOSITION\0";
pub const LEGACY_MAGIC: [u8; 17] = *b"LOOM\0MASTERGRAPH\0";
pub const FORMAT_VERSION: u16 = 1;
pub const SHA256_V1: u16 = 1;
pub const PROFILE_PREIMAGE: &[u8] = b"MG-COMP-1/FOEQ-1/ORDERED-1/APP-1";
/// `N = SHA256(PROFILE_PREIMAGE)`, the only supported profile.
pub const PROFILE: [u8; 32] = [
    0x4e, 0xb6, 0x06, 0xba, 0x3b, 0x5e, 0x61, 0x70, 0x7c, 0xca, 0x76, 0xe2, 0x9a, 0x6e, 0x5c, 0xd0,
    0x74, 0x7e, 0xc8, 0xb0, 0x31, 0x80, 0x73, 0xd0, 0x5f, 0x13, 0x8b, 0xea, 0x63, 0x98, 0xd5, 0xc5,
];
pub const HEADER_BYTES: usize = 55;
pub const REFERENCE_BYTES: usize = 34;
pub const DIGEST_BYTES: usize = 32;
/// Hashed bytes of one occurrence key: header, `R(structure)`, kind and slot.
pub const OCCURRENCE_PREIMAGE_BYTES: usize = HEADER_BYTES + REFERENCE_BYTES + 1 + 4;

/// The closed successor domain table. B1a encodes 0101 to 0106; the rest are recognized only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Domain {
    SortTemplate,
    OperationTemplate,
    LawTemplate,
    Structure,
    Occurrence,
    Declaration,
    ModelCore,
    InstantiatedObligation,
    Admission,
    ObligationEvidence,
    Map,
    EquationalProof,
    Counterexample,
    Request,
    QueryResult,
    ConsumedCertificate,
    CoreManifest,
    CatalogueManifest,
    JustificationBundle,
    Publication,
    Artifact,
}

impl Domain {
    pub const fn code(self) -> u16 {
        match self {
            Domain::SortTemplate => 0x0101,
            Domain::OperationTemplate => 0x0102,
            Domain::LawTemplate => 0x0103,
            Domain::Structure => 0x0104,
            Domain::Occurrence => 0x0105,
            Domain::Declaration => 0x0106,
            Domain::ModelCore => 0x0107,
            Domain::InstantiatedObligation => 0x0108,
            Domain::Admission => 0x0109,
            Domain::ObligationEvidence => 0x010A,
            Domain::Map => 0x0201,
            Domain::EquationalProof => 0x0202,
            Domain::Counterexample => 0x0203,
            Domain::Request => 0x0204,
            Domain::QueryResult => 0x0205,
            Domain::ConsumedCertificate => 0x0206,
            Domain::CoreManifest => 0x0301,
            Domain::CatalogueManifest => 0x0302,
            Domain::JustificationBundle => 0x0303,
            Domain::Publication => 0x0304,
            Domain::Artifact => 0x0305,
        }
    }

    pub const fn from_code(code: u16) -> Option<Domain> {
        match code {
            0x0101 => Some(Domain::SortTemplate),
            0x0102 => Some(Domain::OperationTemplate),
            0x0103 => Some(Domain::LawTemplate),
            0x0104 => Some(Domain::Structure),
            0x0105 => Some(Domain::Occurrence),
            0x0106 => Some(Domain::Declaration),
            0x0107 => Some(Domain::ModelCore),
            0x0108 => Some(Domain::InstantiatedObligation),
            0x0109 => Some(Domain::Admission),
            0x010A => Some(Domain::ObligationEvidence),
            0x0201 => Some(Domain::Map),
            0x0202 => Some(Domain::EquationalProof),
            0x0203 => Some(Domain::Counterexample),
            0x0204 => Some(Domain::Request),
            0x0205 => Some(Domain::QueryResult),
            0x0206 => Some(Domain::ConsumedCertificate),
            0x0301 => Some(Domain::CoreManifest),
            0x0302 => Some(Domain::CatalogueManifest),
            0x0303 => Some(Domain::JustificationBundle),
            0x0304 => Some(Domain::Publication),
            0x0305 => Some(Domain::Artifact),
            _ => None,
        }
    }
}

/// A typed content key. Equal digests under different domains never compare equal. The derived
/// order is `(domain code, digest)`, because the domains are declared in code order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub domain: Domain,
    pub digest: [u8; DIGEST_BYTES],
}

impl Key {
    /// `R(key)`: the 34-byte typed reference.
    pub fn reference(&self) -> [u8; REFERENCE_BYTES] {
        let mut bytes = [0_u8; REFERENCE_BYTES];
        bytes[..2].copy_from_slice(&self.domain.code().to_le_bytes());
        bytes[2..].copy_from_slice(&self.digest);
        bytes
    }
}

/// The 55-byte header of `E(domain, ...)`.
pub fn header(domain: Domain) -> [u8; HEADER_BYTES] {
    let mut bytes = [0_u8; HEADER_BYTES];
    bytes[..17].copy_from_slice(&MAGIC);
    bytes[17..19].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
    bytes[19..21].copy_from_slice(&SHA256_V1.to_le_bytes());
    bytes[21..23].copy_from_slice(&domain.code().to_le_bytes());
    bytes[23..].copy_from_slice(&PROFILE);
    bytes
}

/// A priced cursor. Every read is one `event`: W 1 and R for each byte read; rereads are charged again.
#[derive(Debug)]
pub struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
    event: Event,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8], event: Event) -> Reader<'a> {
        Reader {
            bytes,
            position: 0,
            event,
        }
    }

    /// A cursor over `bytes` starting at `position`.
    pub fn at(bytes: &'a [u8], position: usize, event: Event) -> Reader<'a> {
        Reader {
            bytes,
            position: position.min(bytes.len()),
            event,
        }
    }

    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn remaining(&self) -> u64 {
        (self.bytes.len() - self.position) as u64
    }

    pub fn take(
        &mut self,
        account: &mut Account,
        count: usize,
    ) -> Result<&'a [u8], CompositionError> {
        let event = self.event;
        self.take_as(account, count, event)
    }

    fn take_as(
        &mut self,
        account: &mut Account,
        count: usize,
        event: Event,
    ) -> Result<&'a [u8], CompositionError> {
        let remaining = self.bytes.len() - self.position;
        if count > remaining {
            return Err(CompositionError::Truncated {
                needed: count as u64,
                remaining: remaining as u64,
            });
        }
        account.charge(
            event,
            Debit {
                work: 1,
                read: count as u64,
                ..Debit::NONE
            },
        )?;
        let bytes = self.bytes;
        let start = self.position;
        self.position += count;
        Ok(&bytes[start..self.position])
    }

    pub fn u8(&mut self, account: &mut Account) -> Result<u8, CompositionError> {
        Ok(self.take(account, 1)?[0])
    }

    pub fn u32(&mut self, account: &mut Account) -> Result<u32, CompositionError> {
        let bytes = self.take(account, 4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    pub fn u64(&mut self, account: &mut Account) -> Result<u64, CompositionError> {
        let mut value = [0_u8; 8];
        value.copy_from_slice(self.take(account, 8)?);
        Ok(u64::from_le_bytes(value))
    }

    pub fn digest(
        &mut self,
        account: &mut Account,
    ) -> Result<[u8; DIGEST_BYTES], CompositionError> {
        let mut value = [0_u8; DIGEST_BYTES];
        value.copy_from_slice(self.take(account, DIGEST_BYTES)?);
        Ok(value)
    }

    /// Reads a vector count and refuses it, before any allocation, unless `count` items of at least
    /// `minimum_item_bytes` each fit the remaining input.
    pub fn count(
        &mut self,
        account: &mut Account,
        minimum_item_bytes: u64,
    ) -> Result<u64, CompositionError> {
        let count = self.u64(account)?;
        let remaining = self.remaining();
        match count.checked_mul(minimum_item_bytes) {
            Some(needed) if needed <= remaining => Ok(count),
            _ => Err(CompositionError::CountExceedsInput { count, remaining }),
        }
    }

    /// Reads one typed reference whose field allows only `allowed`; any other domain is refused.
    pub fn reference(
        &mut self,
        account: &mut Account,
        allowed: Domain,
    ) -> Result<Key, CompositionError> {
        let bytes = self.take(account, REFERENCE_BYTES)?;
        let code = u16::from_le_bytes([bytes[0], bytes[1]]);
        if code != allowed.code() {
            return Err(CompositionError::InvalidTag {
                field: TagField::ReferenceDomain,
                value: u64::from(code),
            });
        }
        let mut digest = [0_u8; DIGEST_BYTES];
        digest.copy_from_slice(&bytes[2..]);
        Ok(Key {
            domain: allowed,
            digest,
        })
    }

    /// Decoding consumes the entire object.
    pub fn finish(&self) -> Result<(), CompositionError> {
        let left = self.bytes.len() - self.position;
        if left == 0 {
            Ok(())
        } else {
            Err(CompositionError::TrailingBytes { count: left as u64 })
        }
    }
}

/// Reads and checks the 55-byte header as one `HeaderRead` event (R 55) and returns the domain.
///
/// Input shorter than a header is classified by the magic prefix it has (one `MagicProbe` event): the
/// legacy magic refuses as `LegacySchemaRequiresOfflineMigration`, a successor prefix as `Truncated`,
/// anything else as `BadMagic`.
pub fn read_header(
    reader: &mut Reader<'_>,
    account: &mut Account,
) -> Result<Domain, CompositionError> {
    let available = reader.remaining();
    if available < HEADER_BYTES as u64 {
        let probe = available.min(MAGIC.len() as u64) as usize;
        let prefix = reader.take_as(account, probe, Event::MagicProbe)?;
        if probe == MAGIC.len() && prefix == &LEGACY_MAGIC[..] {
            return Err(CompositionError::LegacySchemaRequiresOfflineMigration);
        }
        if prefix == &MAGIC[..probe] {
            return Err(CompositionError::Truncated {
                needed: HEADER_BYTES as u64,
                remaining: available,
            });
        }
        return Err(CompositionError::BadMagic);
    }
    let bytes = reader.take_as(account, HEADER_BYTES, Event::HeaderRead)?;
    if bytes[..17] == LEGACY_MAGIC[..] {
        return Err(CompositionError::LegacySchemaRequiresOfflineMigration);
    }
    if bytes[..17] != MAGIC[..] {
        return Err(CompositionError::BadMagic);
    }
    if u16::from_le_bytes([bytes[17], bytes[18]]) != FORMAT_VERSION {
        return Err(CompositionError::UnsupportedProfile {
            field: ProfileField::Version,
        });
    }
    if u16::from_le_bytes([bytes[19], bytes[20]]) != SHA256_V1 {
        return Err(CompositionError::UnsupportedProfile {
            field: ProfileField::DigestAlgorithm,
        });
    }
    let code = u16::from_le_bytes([bytes[21], bytes[22]]);
    let domain = Domain::from_code(code).ok_or(CompositionError::InvalidTag {
        field: TagField::Domain,
        value: u64::from(code),
    })?;
    if bytes[23..] != PROFILE[..] {
        return Err(CompositionError::UnsupportedProfile {
            field: ProfileField::Profile,
        });
    }
    Ok(domain)
}

/// An exact-size output region. Its full size is priced before allocation and it never grows.
#[derive(Debug)]
pub struct Region {
    bytes: Vec<u8>,
    size: usize,
}

impl Region {
    pub fn allocate(
        account: &mut Account,
        event: Event,
        size: usize,
    ) -> Result<Region, CompositionError> {
        account.reserve(event, size as u64)?;
        let mut bytes = Vec::new();
        if !storage::reserve_exact(&mut bytes, size) {
            account.release(size as u64);
            return Err(CompositionError::AllocationFailed { bytes: size as u64 });
        }
        Ok(Region { bytes, size })
    }

    /// Appends within the priced size. Writing past it is an internal sizing error, never growth.
    pub fn append(&mut self, data: &[u8]) {
        assert!(
            self.bytes.len() + data.len() <= self.size,
            "region write exceeds its priced size"
        );
        self.bytes.extend_from_slice(data);
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.bytes
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn release(self, account: &mut Account) {
        account.release(self.size as u64);
    }

    /// Hands out the written bytes; their live amount stays charged to the new owner.
    pub(crate) fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// A complete encoded object and its key. Its bytes stay live in the account until released or
/// handed to a pool.
#[derive(Debug)]
pub struct Encoded {
    bytes: Vec<u8>,
    key: Key,
}

impl Encoded {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn key(&self) -> Key {
        self.key
    }

    pub fn release(self, account: &mut Account) {
        account.release(self.bytes.len() as u64);
    }

    /// Only callers that have already preauthorized the complete write and hash may use this.
    /// The Exact result finalizer needs observations taken after those final debits.
    pub(crate) fn from_authorized_region(region: Region, domain: Domain) -> Encoded {
        let mut hasher = Sha256::new();
        hasher.update(region.as_slice());
        Encoded {
            key: Key {
                domain,
                digest: hasher.finish(),
            },
            bytes: region.into_bytes(),
        }
    }

    pub(crate) fn into_parts(self) -> (Vec<u8>, Key) {
        (self.bytes, self.key)
    }
}

/// Destination of one encoding pass: the sizing pass prices nodes, the writing pass stores bytes.
pub(crate) trait Sink {
    fn put(&mut self, bytes: &[u8]);
    /// One grammar node, with the shape bounds it reaches.
    fn node(&mut self, shapes: &[(CounterId, u64)]) -> Result<(), CompositionError>;
}

/// A record body with one canonical encoding.
pub(crate) trait Body {
    fn emit<S: Sink>(&self, sink: &mut S) -> Result<(), CompositionError>;
}

struct Sizer<'a> {
    account: &'a mut Account,
    bytes: u64,
    nodes: u64,
}

impl Sink for Sizer<'_> {
    fn put(&mut self, bytes: &[u8]) {
        self.bytes = self.bytes.saturating_add(bytes.len() as u64);
    }

    fn node(&mut self, shapes: &[(CounterId, u64)]) -> Result<(), CompositionError> {
        self.nodes += 1;
        self.account
            .charge_shaped(Event::EncodeSizeNode, Debit::work(1), shapes)?;
        Ok(())
    }
}

impl Sink for Region {
    fn put(&mut self, bytes: &[u8]) {
        self.append(bytes);
    }

    fn node(&mut self, _shapes: &[(CounterId, u64)]) -> Result<(), CompositionError> {
        Ok(())
    }
}

pub(crate) fn put_u8<S: Sink>(sink: &mut S, value: u8) {
    sink.put(&[value]);
}

pub(crate) fn put_u32<S: Sink>(sink: &mut S, value: u32) {
    sink.put(&value.to_le_bytes());
}

pub(crate) fn put_u64<S: Sink>(sink: &mut S, value: u64) {
    sink.put(&value.to_le_bytes());
}

pub(crate) fn put_count<S: Sink>(sink: &mut S, count: usize) {
    put_u64(sink, count as u64);
}

pub(crate) fn put_reference<S: Sink>(sink: &mut S, key: Key) {
    sink.put(&key.reference());
}

/// Encodes `E(domain, body)`:
/// 1. `EncodeSizeNode`: a sizing pass prices every node (W 1 each, with its shape bounds);
/// 2. `EncodeReserve`: one exact region of the full size is priced and allocated (W 2, A 2n, L n);
/// 3. `EncodeWrite`: the write is priced as one event (O n, W one per node) before any byte is
///    written;
/// 4. `HashWorkspace`: the hash of the fresh region is priced (H n) before hashing.
///
/// A refused write or hash releases the region; its allowance stays spent.
pub(crate) fn encode_object<B: Body>(
    account: &mut Account,
    domain: Domain,
    body: &B,
) -> Result<Encoded, CompositionError> {
    let mut sizer = Sizer {
        account: &mut *account,
        bytes: HEADER_BYTES as u64,
        nodes: 0,
    };
    body.emit(&mut sizer)?;
    let (size, nodes) = (sizer.bytes, sizer.nodes);
    let size =
        usize::try_from(size).map_err(|_| CompositionError::AllocationFailed { bytes: size })?;
    let mut region = Region::allocate(account, Event::EncodeReserve, size)?;
    let write = Debit {
        work: nodes,
        output: size as u64,
        ..Debit::NONE
    };
    if let Err(refusal) = account.charge(Event::EncodeWrite, write) {
        region.release(account);
        return Err(refusal.into());
    }
    region.append(&header(domain));
    if let Err(error) = body.emit(&mut region) {
        region.release(account);
        return Err(error);
    }
    match key_of(account, Event::HashWorkspace, domain, region.as_slice()) {
        Ok(key) => Ok(Encoded {
            bytes: region.into_bytes(),
            key,
        }),
        Err(error) => {
            region.release(account);
            Err(error)
        }
    }
}

/// Copies stored E bytes into a fresh priced region and keys them:
/// 1. `HeaderRead`: the header (R 55);
/// 2. `PoolAdmitReserve`: the region (W 2, A 2n, L n);
/// 3. `PoolAdmitCopy`: the copy rereads every stored byte and writes it (W 1, R n, O n);
/// 4. `PoolAdmitHash`: the fresh copy is hashed (W 1, H n).
///
/// The body is not checked here.
pub(crate) fn copy_object(
    stored: &[u8],
    account: &mut Account,
) -> Result<Encoded, CompositionError> {
    let mut reader = Reader::new(stored, Event::HeaderRead);
    let domain = read_header(&mut reader, account)?;
    let mut region = Region::allocate(account, Event::PoolAdmitReserve, stored.len())?;
    let copy = Debit {
        work: 1,
        read: stored.len() as u64,
        output: stored.len() as u64,
        ..Debit::NONE
    };
    if let Err(refusal) = account.charge(Event::PoolAdmitCopy, copy) {
        region.release(account);
        return Err(refusal.into());
    }
    region.append(stored);
    match key_of(account, Event::PoolAdmitHash, domain, region.as_slice()) {
        Ok(key) => Ok(Encoded {
            bytes: region.into_bytes(),
            key,
        }),
        Err(error) => {
            region.release(account);
            Err(error)
        }
    }
}

/// Hashes complete E bytes of a freshly written region after pricing them (W 1, H n) and returns the
/// typed key. The bytes are workspace this operation produced, so no read is charged.
// Conditional SHA collision witness only: two selected, unequal canonical Tsort objects hash
// to the left object's actual digest. Both closures still run the full independent checker. This
// changes no stored key/index directly and is absent from every non-test build.
#[cfg(test)]
thread_local! { static TSORT_COLLISION: std::cell::RefCell<Option<(Vec<u8>,Vec<u8>,[u8;32])>> = const { std::cell::RefCell::new(None) }; }
#[cfg(test)]
pub(crate) struct TsortCollisionGuard;
#[cfg(test)]
impl Drop for TsortCollisionGuard {
    fn drop(&mut self) {
        TSORT_COLLISION.with(|v| *v.borrow_mut() = None);
    }
}
#[cfg(test)]
pub(crate) fn tsort_collision(left: &[u8], right: &[u8]) -> TsortCollisionGuard {
    assert_ne!(left, right);
    assert!(left.starts_with(&header(Domain::SortTemplate)));
    assert!(right.starts_with(&header(Domain::SortTemplate)));
    let mut h = Sha256::new();
    h.update(left);
    let digest = h.finish();
    TSORT_COLLISION.with(|v| {
        assert!(v.borrow().is_none());
        *v.borrow_mut() = Some((left.to_vec(), right.to_vec(), digest));
    });
    TsortCollisionGuard
}
fn finish_object_hash(bytes: &[u8], digest: [u8; 32]) -> [u8; 32] {
    #[cfg(test)]
    if let Some(hit) = TSORT_COLLISION.with(|v| {
        v.borrow()
            .as_ref()
            .filter(|(left, right, _)| bytes == left.as_slice() || bytes == right.as_slice())
            .map(|(_, _, digest)| *digest)
    }) {
        return hit;
    }
    let _ = bytes;
    digest
}

pub fn key_of(
    account: &mut Account,
    event: Event,
    domain: Domain,
    object: &[u8],
) -> Result<Key, CompositionError> {
    account.charge(
        event,
        Debit {
            work: 1,
            hashed: object.len() as u64,
            ..Debit::NONE
        },
    )?;
    let mut hasher = Sha256::new();
    hasher.update(object);
    Ok(Key {
        domain,
        digest: finish_object_hash(object, hasher.finish()),
    })
}

/// Hashes input or stored authority bytes after pricing their read and their digest (W 1, R n, H n).
pub fn hash_input(
    account: &mut Account,
    event: Event,
    input: &[u8],
) -> Result<[u8; DIGEST_BYTES], CompositionError> {
    account.charge(
        event,
        Debit {
            work: 1,
            read: input.len() as u64,
            hashed: input.len() as u64,
            ..Debit::NONE
        },
    )?;
    let mut hasher = Sha256::new();
    hasher.update(input);
    Ok(finish_object_hash(input, hasher.finish()))
}

/// `Key(0105, R(structure) || kind || U32(slot))`, priced as its 94 hashed bytes. Callers check
/// `slot` against the completed population first.
pub fn occurrence_key(
    account: &mut Account,
    event: Event,
    structure: Key,
    kind: OccurrenceKind,
    slot: u32,
) -> Result<Key, CompositionError> {
    account.charge(
        event,
        Debit {
            work: 1,
            hashed: OCCURRENCE_PREIMAGE_BYTES as u64,
            ..Debit::NONE
        },
    )?;
    let mut hasher = Sha256::new();
    hasher.update(&header(Domain::Occurrence));
    hasher.update(&structure.reference());
    hasher.update(&[kind.tag()]);
    hasher.update(&slot.to_le_bytes());
    Ok(Key {
        domain: Domain::Occurrence,
        digest: hasher.finish(),
    })
}

/// Compares two complete byte strings after pricing both lengths (C a + b); an early mismatch earns
/// no discount. Comparison traffic is C; it is not charged again as R.
pub fn same_bytes(
    account: &mut Account,
    event: Event,
    left: &[u8],
    right: &[u8],
) -> Result<bool, CompositionError> {
    account.charge(
        event,
        Debit {
            work: 1,
            compare: (left.len() as u64).saturating_add(right.len() as u64),
            ..Debit::NONE
        },
    )?;
    Ok(left == right)
}

const ROUND: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const INITIAL: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// Streaming SHA-256 with a fixed 64-byte block buffer.
#[derive(Clone, Debug)]
pub struct Sha256 {
    state: [u32; 8],
    block: [u8; 64],
    filled: usize,
    length: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Sha256::new()
    }
}

impl Sha256 {
    pub fn new() -> Sha256 {
        Sha256 {
            state: INITIAL,
            block: [0; 64],
            filled: 0,
            length: 0,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.length = self.length.wrapping_add(data.len() as u64);
        let mut data = data;
        if self.filled > 0 {
            let take = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            self.filled += take;
            data = &data[take..];
            if self.filled == 64 {
                let block = self.block;
                compress(&mut self.state, &block);
                self.filled = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0_u8; 64];
            block.copy_from_slice(&data[..64]);
            compress(&mut self.state, &block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.block[..data.len()].copy_from_slice(data);
            self.filled = data.len();
        }
    }

    pub fn finish(mut self) -> [u8; 32] {
        let bit_length = self.length.wrapping_mul(8);
        let padding = if self.filled < 56 {
            56 - self.filled
        } else {
            120 - self.filled
        };
        let mut pad = [0_u8; 64];
        pad[0] = 0x80;
        self.update(&pad[..padding]);
        self.update(&bit_length.to_be_bytes());
        debug_assert_eq!(self.filled, 0);
        let mut output = [0_u8; 32];
        for (chunk, word) in output.chunks_exact_mut(4).zip(self.state) {
            chunk.copy_from_slice(&word.to_be_bytes());
        }
        output
    }
}

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut words = [0_u32; 64];
    for (index, bytes) in block.chunks_exact(4).enumerate() {
        words[index] = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    }
    for index in 16..64 {
        let s0 = words[index - 15].rotate_right(7)
            ^ words[index - 15].rotate_right(18)
            ^ (words[index - 15] >> 3);
        let s1 = words[index - 2].rotate_right(17)
            ^ words[index - 2].rotate_right(19)
            ^ (words[index - 2] >> 10);
        words[index] = words[index - 16]
            .wrapping_add(s0)
            .wrapping_add(words[index - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for index in 0..64 {
        let sum1 = h
            .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
            .wrapping_add((e & f) ^ ((!e) & g))
            .wrapping_add(ROUND[index])
            .wrapping_add(words[index]);
        let sum0 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
            .wrapping_add((a & b) ^ (a & c) ^ (b & c));
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(sum1);
        d = c;
        c = b;
        b = a;
        a = sum0.wrapping_add(sum1);
    }
    for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *slot = slot.wrapping_add(value);
    }
}
