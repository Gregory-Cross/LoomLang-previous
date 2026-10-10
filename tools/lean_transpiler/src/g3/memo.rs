//! The per-request extraction memo (design §4; RESOURCE_ACCOUNT section 3, `G3Memo`).
//!
//! A memo entry is one law derivation: its complete scope, framed as fixed little-endian bytes,
//! and the law it produced. The scope names the exact export (digest and length), the profile, the
//! derivation mode, the source declaration and constructor field whose type is derived, the
//! selected declaration and receiver token of the context, the term environment (the receiver's
//! own fields, or one helper's arguments) and the universe substitution. Pointers and evaluator
//! handles are never part of a key, so a memo outlives the evaluator that filled it, and a result
//! is a complete law value, never a reference into an arena.
//!
//! Entries are kept sorted by the SHA-256 of their framed key. A lookup sizes, reserves and writes
//! the key (`G3MemoKeySize`, `G3MemoKeyReserve`, `G3MemoKeyWrite`), hashes it and probes the table
//! (`G3MemoProbe`), and compares the complete stored key with it when the digest is found
//! (`G3MemoCompare`, after the stored length is read). Equal keys are a hit, and the stored law is
//! copied out (`G3MemoRetain`). A stored key with the same digest and different bytes claims
//! another scope under the requested key and refuses (`MemoScopeMismatch`); a different scope is an
//! ordinary miss. Storing an entry checks `G3Limits::memo_entries`, `memo_key_bytes` and
//! `memo_result_bytes` before anything is stored.
//!
//! Storage (B128-4). A stored law's root record is inline in its entry, so the entry table, reserved
//! at its capacity when the memo is made, already holds it. Only the law's separately owned regions
//! are reserved and written when it is stored: its sort entries and their boxed universes, its
//! signature records and their argument vectors, its variable and slot vectors, and every term node
//! below the two inline roots (`Shape::heap`). `memo_result_bytes` bounds the total of those heap
//! bytes. A complete copy, into an entry on a miss or out of one on a hit, reads the whole law (its
//! root and its heap), visits each of its records once (`Shape::visits`) and writes its heap. On a
//! hit the copy's heap is reserved and handed to the extraction, which holds it until it is
//! released. Its root moves to the caller: into the caller's own reserved law vector where the law
//! is kept (a constructor-field law), or a temporary that is compared and dropped (a theorem or
//! helper law).
//!
//! A memo belongs to one request's limits (C160-1): it records the complete `G3Limits` it was made
//! for, and an extraction under any other limits refuses before it looks anything up
//! (`MemoLimitsMismatch`). A hit therefore never skips a bound that its request enforces: the
//! stored law was derived, and its entry admitted, under exactly those limits.

use std::cmp::Ordering;
use std::mem::size_of;

use master_graph_types::composition::wire::Sha256;
use master_graph_types::composition::{
    Account, Debit, Event, ExternalBound, LawTemplate, Signature, Term, Universe,
};

use super::{G3Error, G3Limits};

/// One law: its template and the output operation slot of each template operation, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Law {
    pub(super) template: LawTemplate,
    pub(super) slots: Vec<u32>,
}

/// The derivation a memo entry records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    /// A constructor field type under the receiver's own projections.
    ConstructorField,
    /// A projection theorem's declared type under the receiver.
    ProjectionTheorem,
    /// A helper target's constructor field type under that helper's arguments.
    HelperTarget,
}

impl Mode {
    const fn tag(self) -> u8 {
        match self {
            Mode::ConstructorField => 1,
            Mode::ProjectionTheorem => 2,
            Mode::HelperTarget => 3,
        }
    }
}

/// The term environment a derivation runs under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Environment {
    /// The receiver's own `count` field projections.
    ReceiverFields { count: u32 },
    /// The `count` constructor arguments of the helper declaration `helper`.
    HelperArguments { helper: u32, count: u32 },
}

/// The complete scope of one law derivation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Scope {
    pub(super) export: [u8; 32],
    pub(super) length: u64,
    pub(super) profile: &'static [u8],
    pub(super) mode: Mode,
    /// The source declaration whose type expression is derived.
    pub(super) declaration: u32,
    /// Its constructor field, or `u32::MAX` for a theorem.
    pub(super) field: u32,
    /// The selected declaration of the receiver context.
    pub(super) selected: u32,
    /// The receiver token of that context.
    pub(super) receiver: u32,
    pub(super) environment: Environment,
    /// The bound universe parameter and the context parameter it is bound to.
    pub(super) universe: (u32, u32),
}

/// The components of a framed key, each sized once (`G3MemoKeySize`: W per component): export,
/// length, profile length, profile, mode, declaration, field, selected, receiver, environment tag,
/// helper and count, substitution count, parameter and value.
pub const KEY_COMPONENTS: u64 = 15;

impl Scope {
    /// The framed key length: 80 fixed bytes and the profile identifier.
    pub(super) const fn key_bytes(profile_length: usize) -> u64 {
        80 + profile_length as u64
    }

    /// Actual framing inputs: export, length, the copied profile slice descriptor, mode, four
    /// selectors, the copied environment and universe pair, plus the profile bytes. Generated
    /// environment/substitution tags and constants are output only, not source reads (B130-1).
    pub(super) const fn framing_reads(profile_length: usize) -> u64 {
        32 + 8
            + size_of::<&[u8]>() as u64
            + size_of::<Mode>() as u64
            + 4 * 4
            + size_of::<Environment>() as u64
            + 2 * 4
            + profile_length as u64
    }

    /// `export (32) || length (8) || profile length (2) || profile || mode (1) || declaration ||
    /// field || selected || receiver (4 each) || environment tag (1) || environment helper (4) ||
    /// environment count (4) || substitution count (4) || parameter (4) || value (4)`.
    fn frame(&self, profile_length: usize, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.export);
        out.extend_from_slice(&self.length.to_le_bytes());
        out.extend_from_slice(&(profile_length as u16).to_le_bytes());
        let profile = self.profile; // The native slice descriptor copy is part of framing_reads.
        out.extend_from_slice(profile);
        out.push(self.mode.tag());
        for value in [self.declaration, self.field, self.selected, self.receiver] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        let (tag, helper, count) = match self.environment {
            Environment::ReceiverFields { count } => (1_u8, 0_u32, count),
            Environment::HelperArguments { helper, count } => (2, helper, count),
        };
        out.push(tag);
        out.extend_from_slice(&helper.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&1_u32.to_le_bytes());
        out.extend_from_slice(&self.universe.0.to_le_bytes());
        out.extend_from_slice(&self.universe.1.to_le_bytes());
    }
}

#[derive(Debug)]
struct Entry {
    digest: [u8; 32],
    key: Vec<u8>,
    law: Law,
    /// The stored law's separately owned bytes and its record count (`law_shape`).
    heap: u64,
    visits: u64,
}

/// The bytes of one entry row; the table holds `capacity` of them.
pub(super) const ENTRY_BYTES: u64 = size_of::<Entry>() as u64;

/// A law's storage shape (B128-4): `heap`, the bytes of its separately owned regions (every sort
/// entry and boxed universe, signature record and argument, variable, slot, and term node below
/// the two inline roots); `visits`, the records a complete walk or copy visits (the root, every
/// universe node, every signature record and every term node).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shape {
    pub(super) heap: u64,
    pub(super) visits: u64,
}

/// A request's memo. Its entry table is reserved at its capacity when it is created; every stored
/// key and law holds its own reservation until the memo is released.
#[derive(Debug)]
pub struct Memo {
    entries: Vec<Entry>,
    cap: usize,
    /// The request limits this memo serves.
    limits: G3Limits,
    key_bytes: u64,
    result_bytes: u64,
    hits: u64,
    misses: u64,
    footprint: u64,
}

/// A framed key whose lookup missed: its bytes, digest and insertion point. It holds its key
/// reservation until it is stored or released.
#[derive(Debug)]
pub(super) struct Pending {
    key: Vec<u8>,
    digest: [u8; 32],
    at: usize,
}

impl Pending {
    pub(super) fn release(self, account: &mut Account) {
        let bytes = self.key.len() as u64;
        drop(self);
        account.release(bytes);
    }
}

/// The outcome of a lookup: a copied law and the heap bytes its copy holds, or a miss.
#[derive(Debug)]
pub(super) enum Lookup {
    Hit { law: Law, bytes: u64 },
    Miss(Pending),
}

enum Found {
    Hit(Law, u64),
    Miss([u8; 32], usize),
}

impl Memo {
    /// A memo for at most `capacity` entries of one request under `limits`; its entry table is
    /// reserved now (`G3MemoKeyReserve`) and the limits it serves are read and recorded with it
    /// (`G3MemoKeyWrite`: W 1, R and O |G3Limits|, B128-2), before they are copied.
    pub fn new(account: &mut Account, capacity: usize, limits: &G3Limits) -> Result<Memo, G3Error> {
        let bytes = (capacity as u64).saturating_mul(ENTRY_BYTES);
        account.reserve(Event::G3MemoKeyReserve, bytes)?;
        let mut entries = Vec::new();
        if entries.try_reserve_exact(capacity).is_err() {
            account.release(bytes);
            return Err(G3Error::AllocationFailed { bytes });
        }
        let record = size_of::<G3Limits>() as u64;
        if let Err(refusal) = account.charge(
            Event::G3MemoKeyWrite,
            Debit {
                work: 1,
                read: record,
                output: record,
                ..Debit::NONE
            },
        ) {
            drop(entries);
            account.release(bytes);
            return Err(refusal.into());
        }
        Ok(Memo {
            entries,
            cap: capacity,
            limits: *limits,
            key_bytes: 0,
            result_bytes: 0,
            hits: 0,
            misses: 0,
            footprint: bytes,
        })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Lookups that found their complete key, and lookups that did not.
    pub fn counts(&self) -> (u64, u64) {
        (self.hits, self.misses)
    }

    /// The stored key bytes and the stored laws' heap bytes.
    pub fn totals(&self) -> (u64, u64) {
        (self.key_bytes, self.result_bytes)
    }

    pub fn footprint(&self) -> u64 {
        self.footprint
    }

    /// The request limits this memo serves.
    pub fn limits(&self) -> &G3Limits {
        &self.limits
    }

    /// Admits this memo to an extraction under `limits` (C160-1): the recorded limits and the
    /// requested ones are read and compared complete (`G3MemoCompare`: W 1, R 2|G3Limits|,
    /// C 2|G3Limits|) before anything is looked up. Any difference refuses `MemoLimitsMismatch`.
    pub(super) fn bound_to(&self, account: &mut Account, limits: &G3Limits) -> Result<(), G3Error> {
        let bytes = size_of::<G3Limits>() as u64;
        account.charge(
            Event::G3MemoCompare,
            Debit {
                work: 1,
                read: 2 * bytes,
                compare: 2 * bytes,
                ..Debit::NONE
            },
        )?;
        if self.limits != *limits {
            return Err(G3Error::MemoLimitsMismatch);
        }
        Ok(())
    }

    /// Disposes of every entry, then releases the table, key and result bytes.
    pub fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }

    /// Looks `scope` up. `item` names the derivation in a scope refusal.
    pub(super) fn find(
        &mut self,
        account: &mut Account,
        scope: &Scope,
        item: u32,
    ) -> Result<Lookup, G3Error> {
        // Read the native profile length before sizing or reserving the key (B130-1).
        account.charge(
            Event::G3MemoKeySize,
            Debit {
                work: KEY_COMPONENTS,
                read: size_of::<usize>() as u64,
                ..Debit::NONE
            },
        )?;
        let profile_length = scope.profile.len();
        let length = Scope::key_bytes(profile_length);
        account.reserve(Event::G3MemoKeyReserve, length)?;
        let mut key = Vec::new();
        if key.try_reserve_exact(length as usize).is_err() {
            account.release(length);
            return Err(G3Error::AllocationFailed { bytes: length });
        }
        match self.search(account, scope, profile_length, length, &mut key, item) {
            Ok(Found::Hit(law, bytes)) => {
                drop(key);
                account.release(length);
                Ok(Lookup::Hit { law, bytes })
            }
            Ok(Found::Miss(digest, at)) => Ok(Lookup::Miss(Pending { key, digest, at })),
            Err(error) => {
                drop(key);
                account.release(length);
                Err(error)
            }
        }
    }

    /// `length` is the key length `find` sized; it is not read again here.
    fn search(
        &mut self,
        account: &mut Account,
        scope: &Scope,
        profile_length: usize,
        length: u64,
        key: &mut Vec<u8>,
        item: u32,
    ) -> Result<Found, G3Error> {
        // The actual scope inputs are separate from encoded output/hash width (B130-1).
        account.charge(
            Event::G3MemoKeyWrite,
            Debit {
                work: 1,
                read: Scope::framing_reads(profile_length),
                output: length,
                ..Debit::NONE
            },
        )?;
        scope.frame(profile_length, key);
        account.charge(
            Event::G3MemoProbe,
            Debit {
                work: 1,
                read: length,
                hashed: length,
                ..Debit::NONE
            },
        )?;
        let mut hasher = Sha256::new();
        hasher.update(key);
        let digest = hasher.finish();
        let (mut low, mut high) = (0, self.entries.len());
        while low < high {
            let middle = low + (high - low) / 2;
            account.charge(
                Event::G3MemoProbe,
                Debit {
                    work: 1,
                    read: 32,
                    compare: 64,
                    ..Debit::NONE
                },
            )?;
            match self.entries[middle].digest.cmp(&digest) {
                Ordering::Equal => {
                    // The stored key's length (R 8), then the stored key against the requested one
                    // complete, each charged before it is read (B128-2).
                    account.charge(
                        Event::G3MemoCompare,
                        Debit {
                            work: 1,
                            read: 8,
                            ..Debit::NONE
                        },
                    )?;
                    let stored = self.entries[middle].key.len() as u64;
                    account.charge(
                        Event::G3MemoCompare,
                        Debit {
                            work: 1,
                            read: stored,
                            compare: stored + length,
                            ..Debit::NONE
                        },
                    )?;
                    if self.entries[middle].key != *key {
                        return Err(G3Error::MemoScopeMismatch { item });
                    }
                    // The stored shape (R 16), then the copy: its heap is reserved and handed to
                    // the extraction; the copy reads the whole law, visits each record once and
                    // writes the heap (B128-4).
                    account.charge(
                        Event::G3MemoRetain,
                        Debit {
                            work: 1,
                            read: 16,
                            ..Debit::NONE
                        },
                    )?;
                    let (heap, visits) = (self.entries[middle].heap, self.entries[middle].visits);
                    account.reserve(Event::G3MemoRetain, heap)?;
                    if let Err(refusal) = account.charge(
                        Event::G3MemoRetain,
                        Debit {
                            work: visits,
                            read: size_of::<Law>() as u64 + heap,
                            output: heap,
                            ..Debit::NONE
                        },
                    ) {
                        account.release(heap);
                        return Err(refusal.into());
                    }
                    let law = self.entries[middle].law.clone();
                    self.hits += 1;
                    return Ok(Found::Hit(law, heap));
                }
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
            }
        }
        self.misses += 1;
        Ok(Found::Miss(digest, low))
    }

    /// Stores `law` under a missed key. The entry, key and result bounds are checked first; on any
    /// refusal the key is released and nothing is stored.
    pub(super) fn insert(
        &mut self,
        account: &mut Account,
        pending: Pending,
        law: &Law,
        limits: &G3Limits,
    ) -> Result<(), G3Error> {
        let length = pending.key.len() as u64;
        let admitted = law_shape(account, law).and_then(|shape| {
            self.admit(account, pending.at, length, shape, limits)
                .map(|()| shape)
        });
        let shape = match admitted {
            Ok(shape) => shape,
            Err(error) => {
                pending.release(account);
                return Err(error);
            }
        };
        let Pending { key, digest, at } = pending;
        self.entries.insert(
            at,
            Entry {
                digest,
                key,
                law: law.clone(),
                heap: shape.heap,
                visits: shape.visits,
            },
        );
        self.key_bytes += length;
        self.result_bytes += shape.heap;
        self.footprint += length + shape.heap;
        Ok(())
    }

    /// Checks the three memo bounds and charges the stored copy and the move of every later entry
    /// (`G3MemoRetain`: W 1 + moved + visits; R the moved rows, the law's root and its heap; O the
    /// moved rows, the new row with its inline root, and the heap), then reserves the heap (B128-4).
    fn admit(
        &mut self,
        account: &mut Account,
        at: usize,
        length: u64,
        shape: Shape,
        limits: &G3Limits,
    ) -> Result<(), G3Error> {
        if self.entries.len() == self.cap || at > self.entries.len() {
            return Err(G3Error::EntranceInvariant);
        }
        let moved = (self.entries.len() - at) as u64;
        account.charge_external(
            Event::G3MemoRetain,
            Debit {
                work: 1 + moved + shape.visits,
                read: moved * ENTRY_BYTES + size_of::<Law>() as u64 + shape.heap,
                output: (moved + 1) * ENTRY_BYTES + shape.heap,
                ..Debit::NONE
            },
            &[
                (
                    ExternalBound::MemoEntries,
                    self.entries.len() as u64 + 1,
                    limits.memo_entries,
                ),
                (
                    ExternalBound::MemoKeyBytes,
                    self.key_bytes + length,
                    limits.memo_key_bytes,
                ),
                (
                    ExternalBound::MemoResultBytes,
                    self.result_bytes + shape.heap,
                    limits.memo_result_bytes,
                ),
            ],
        )?;
        account.reserve(Event::G3MemoRetain, shape.heap)?;
        Ok(())
    }
}

/// The storage shape of a law (B128-4), each record read under its own charge before it is used
/// (`G3MemoKeySize`: W 1, R its layout): the root (whose read covers the variable and slot vector
/// lengths), every universe node of every sort, every signature record (before its argument count
/// is used, B128-2) and every term node. The root and the two root terms are inline; everything else
/// counted is a separately owned region.
pub(super) fn law_shape(account: &mut Account, law: &Law) -> Result<Shape, G3Error> {
    account.charge(
        Event::G3MemoKeySize,
        Debit {
            work: 1,
            read: size_of::<Law>() as u64,
            ..Debit::NONE
        },
    )?;
    let template = &law.template;
    let mut shape = Shape {
        heap: 4 * (template.variables.len() + law.slots.len()) as u64,
        visits: 1,
    };
    for sort in &template.sorts {
        shape.heap += size_of::<Universe>() as u64;
        universe_shape(account, sort, &mut shape)?;
    }
    for signature in &template.operations {
        account.charge(
            Event::G3MemoKeySize,
            Debit {
                work: 1,
                read: size_of::<Signature>() as u64,
                ..Debit::NONE
            },
        )?;
        shape.visits += 1;
        shape.heap += (size_of::<Signature>() + 4 * signature.arguments.len()) as u64;
    }
    term_shape(account, &template.left, true, &mut shape)?;
    term_shape(account, &template.right, true, &mut shape)?;
    Ok(shape)
}

/// One universe node; each boxed child is a separately owned region.
fn universe_shape(
    account: &mut Account,
    universe: &Universe,
    shape: &mut Shape,
) -> Result<(), G3Error> {
    account.charge(
        Event::G3MemoKeySize,
        Debit {
            work: 1,
            read: size_of::<Universe>() as u64,
            ..Debit::NONE
        },
    )?;
    shape.visits += 1;
    match universe {
        Universe::Succ(inner) => {
            shape.heap += size_of::<Universe>() as u64;
            universe_shape(account, inner, shape)
        }
        Universe::Max(left, right) | Universe::IMax(left, right) => {
            shape.heap += 2 * size_of::<Universe>() as u64;
            universe_shape(account, left, shape)?;
            universe_shape(account, right, shape)
        }
        Universe::Zero | Universe::Param(_) => Ok(()),
    }
}

/// One term node; a node below a root is an entry of its parent's children vector.
fn term_shape(
    account: &mut Account,
    term: &Term,
    root: bool,
    shape: &mut Shape,
) -> Result<(), G3Error> {
    account.charge(
        Event::G3MemoKeySize,
        Debit {
            work: 1,
            read: size_of::<Term>() as u64,
            ..Debit::NONE
        },
    )?;
    shape.visits += 1;
    if !root {
        shape.heap += size_of::<Term>() as u64;
    }
    if let Term::App(_, arguments) = term {
        for argument in arguments {
            term_shape(account, argument, false, shape)?;
        }
    }
    Ok(())
}

#[cfg(test)]
impl Memo {
    /// Test only: the position of the entry stored under `scope`'s digest.
    pub(super) fn position(&self, scope: &Scope) -> Option<usize> {
        let mut key = Vec::new();
        scope.frame(scope.profile.len(), &mut key);
        let mut hasher = Sha256::new();
        hasher.update(&key);
        let digest = hasher.finish();
        self.entries.iter().position(|entry| entry.digest == digest)
    }

    /// Test only: replaces entry `at`'s stored key with the framing of `scope`, keeping its digest:
    /// an injected entry that claims another scope under the requested key. `scope` must frame to
    /// the same length.
    pub(super) fn forge(&mut self, at: usize, scope: &Scope) {
        let mut key = Vec::new();
        scope.frame(scope.profile.len(), &mut key);
        assert_eq!(key.len(), self.entries[at].key.len(), "same framed length");
        self.entries[at].key = key;
    }

    /// Test only: the stored scope bytes of entry `at`.
    pub(super) fn key(&self, at: usize) -> &[u8] {
        &self.entries[at].key
    }
}
