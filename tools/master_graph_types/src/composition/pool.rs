//! The content pool: complete E objects by typed key, sorted by `(domain, digest)`.
//!
//! A digest hit is never accepted on the digest alone: insertion compares the complete stored and
//! offered bytes (C a + b, priced in full before comparing) and refuses unequal bytes as
//! `DigestCollision`. The entry table has a fixed priced capacity and never grows; each insertion
//! prices its entry write and the entries it shifts.

use std::cmp::Ordering;
use std::mem::size_of;

use super::CompositionError;
use super::meter::{Account, Debit, Event};
use super::storage;
use super::wire::{self, Encoded, Key, REFERENCE_BYTES};

#[derive(Debug)]
struct Entry {
    key: Key,
    bytes: Vec<u8>,
}

#[derive(Debug)]
pub struct ContentPool {
    entries: Vec<Entry>,
    capacity: usize,
    footprint: u64,
}

impl ContentPool {
    /// A pool for at most `capacity` objects. Its entry table is priced from its layout now.
    pub fn with_capacity(
        account: &mut Account,
        capacity: usize,
    ) -> Result<ContentPool, CompositionError> {
        let bytes = (capacity as u64).saturating_mul(size_of::<Entry>() as u64);
        account.reserve(Event::PoolTableReserve, bytes)?;
        let mut entries = Vec::new();
        if !storage::reserve_exact(&mut entries, capacity) {
            account.release(bytes);
            return Err(CompositionError::AllocationFailed { bytes });
        }
        Ok(ContentPool {
            entries,
            capacity,
            footprint: bytes,
        })
    }

    /// Immutable logical input bound: the complete private table capacity plus retained object
    /// bodies and the fixed pool record. Only priced admission/insertion maintains this aggregate;
    /// allocator overhead beyond the declared fixed regions is not part of this logical profile.
    pub(crate) fn input_footprint(&self, account: &mut Account) -> Result<u64, CompositionError> {
        account.charge(
            Event::ExactPoolRead,
            Debit {
                work: 1,
                read: size_of::<ContentPool>() as u64,
                ..Debit::NONE
            },
        )?;
        self.footprint
            .checked_add(size_of::<ContentPool>() as u64)
            .ok_or(CompositionError::SnapshotClosure)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Binary search. Each probe is one `PoolProbe` event: W 1, R 34 for the stored key and C 68 for
    /// comparing two complete 34-byte keys.
    fn find(
        &self,
        key: Key,
        account: &mut Account,
    ) -> Result<Result<usize, usize>, CompositionError> {
        let mut low = 0;
        let mut high = self.entries.len();
        while low < high {
            let middle = low + (high - low) / 2;
            account.charge(
                Event::PoolProbe,
                Debit {
                    work: 1,
                    read: REFERENCE_BYTES as u64,
                    compare: 2 * REFERENCE_BYTES as u64,
                    ..Debit::NONE
                },
            )?;
            match self.entries[middle].key.cmp(&key) {
                Ordering::Equal => return Ok(Ok(middle)),
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
            }
        }
        Ok(Err(low))
    }

    /// The stored bytes under `key`, or `MissingReference`.
    pub fn get(&self, key: Key, account: &mut Account) -> Result<&[u8], CompositionError> {
        match self.find(key, account)? {
            Ok(index) => Ok(&self.entries[index].bytes),
            Err(_) => Err(CompositionError::MissingReference { key }),
        }
    }

    /// Stores an encoded object. On a digest hit the complete bytes must be equal: the offered copy
    /// is then released and the existing key returned; unequal bytes refuse as `DigestCollision`.
    pub fn insert(
        &mut self,
        encoded: Encoded,
        account: &mut Account,
    ) -> Result<Key, CompositionError> {
        let (bytes, key) = encoded.into_parts();
        let size = bytes.len() as u64;
        let found = match self.find(key, account) {
            Ok(found) => found,
            Err(error) => {
                account.release(size);
                return Err(error);
            }
        };
        match found {
            Ok(index) => {
                let same = wire::same_bytes(
                    account,
                    Event::PoolHitCompare,
                    &self.entries[index].bytes,
                    &bytes,
                );
                account.release(size);
                if same? {
                    Ok(key)
                } else {
                    Err(CompositionError::DigestCollision { key })
                }
            }
            Err(position) => {
                if self.entries.len() == self.capacity {
                    account.release(size);
                    return Err(CompositionError::PoolFull {
                        capacity: self.capacity as u64,
                    });
                }
                let footprint = match self.footprint.checked_add(size) {
                    Some(footprint) => footprint,
                    None => {
                        account.release(size);
                        return Err(CompositionError::SnapshotClosure);
                    }
                };
                let moved = (self.entries.len() - position) as u64;
                let write = Debit {
                    work: 1 + moved,
                    output: (1 + moved).saturating_mul(size_of::<Entry>() as u64),
                    ..Debit::NONE
                };
                if let Err(refusal) = account.charge(Event::PoolInsertWrite, write) {
                    account.release(size);
                    return Err(refusal.into());
                }
                self.entries.insert(position, Entry { key, bytes });
                self.footprint = footprint;
                Ok(key)
            }
        }
    }

    /// Admits stored E bytes, for example from a snapshot: the header is read, then every stored byte
    /// is reread into a fresh exact region (R n, O n) and the copy is keyed (H n). The body is not
    /// checked here; `reconstruct` checks it.
    pub fn admit(&mut self, stored: &[u8], account: &mut Account) -> Result<Key, CompositionError> {
        let encoded = wire::copy_object(stored, account)?;
        self.insert(encoded, account)
    }

    pub fn release(self, account: &mut Account) {
        account.release(self.footprint);
    }

    /// Successor snapshot inventory only. Each retained key/table record is an authority read.
    pub(crate) fn entry_at<'a>(
        &'a self,
        index: usize,
        account: &mut Account,
    ) -> Result<(Key, &'a [u8]), CompositionError> {
        account.charge(
            Event::SnapshotInventoryRead,
            Debit {
                work: 1,
                read: size_of::<Entry>() as u64,
                ..Debit::NONE
            },
        )?;
        let entry = &self.entries[index];
        Ok((entry.key, &entry.bytes))
    }

    /// Test seam for I14: places `bytes` under `key` without hashing, as a forged or colliding entry.
    #[cfg(test)]
    pub(crate) fn inject_forged(&mut self, key: Key, bytes: Vec<u8>) {
        match self.entries.binary_search_by(|entry| entry.key.cmp(&key)) {
            Ok(index) => self.entries[index].bytes = bytes,
            Err(index) => self.entries.insert(index, Entry { key, bytes }),
        }
    }

    /// Test inspection without pricing.
    #[cfg(test)]
    pub(crate) fn holds(&self, key: Key) -> bool {
        self.entries
            .binary_search_by(|entry| entry.key.cmp(&key))
            .is_ok()
    }

    /// Test layout operand: the size of one entry.
    #[cfg(test)]
    pub(crate) fn entry_bytes() -> u64 {
        size_of::<Entry>() as u64
    }
}
