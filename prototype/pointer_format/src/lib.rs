//! Throwaway cloud prototype (PROPOSED, not a production format): EA-4-B
//! completed records that store each completed component once and refer to it
//! by checked table number, instead of copying its full identity into every
//! reference, dependency list, behavior identity and summary.
//!
//! Pipeline: `produce` (kernel input to pointer graph, v1-canonical order by
//! lazy comparison) -> `archive::encode` -> bytes -> `Archive::open`
//! (bounded decode, closure validation, canonical-order check) ->
//! `check::against_source` (independent population check) and `v1`
//! (exact sizes, streamed unfolding, byte-for-byte equality with current
//! records, V4 meter replay).
//!
//! Scope: the closed EA-4-B profile the shared kernel accepts (callable and
//! control vertices, SCCs, open protocol terminals, candidate arms, callback
//! paths, all completeness and failure cases). No publication (EA-4-C)
//! records, no preparation, no native resource account.

pub mod archive;
pub mod check;
pub mod graphfile;
pub mod identity;
pub mod model;
pub mod produce;
pub mod v1;

use model::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_POOL: AtomicU64 = AtomicU64::new(1);

/// Which table a handle names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Table {
    Component,
    Definition,
}

/// A handle is (pool, table, checked index): never a process address, a
/// display name, a digest or a free-standing semantic identity. Pool numbers
/// are never reused, so a handle outlives its archive only as a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    pool: u64,
    table: Table,
    index: u32,
}

impl Handle {
    /// A raw handle as it might arrive from elsewhere (tests and adapters);
    /// every use is checked by the archive it is presented to.
    pub fn forge(pool: u64, table: Table, index: u32) -> Self {
        Self { pool, table, index }
    }
    pub fn pool(&self) -> u64 {
        self.pool
    }
    pub fn index(&self) -> u32 {
        self.index
    }
}

/// A frozen, validated archive. Built only by `open`; no handle exists
/// before validation finished, and nothing in it can change afterwards.
pub struct Archive {
    pool: u64,
    completion: Completion,
    sizes: v1::Sizes,
}

impl Archive {
    /// Decode, validate closure, and require the canonical form.
    pub fn open(bytes: &[u8], limits: archive::Limits) -> Result<Self> {
        let archive = Self::open_noncanonical(bytes, limits)?;
        check::canonical(&archive.completion, &archive.sizes)?;
        Ok(archive)
    }

    /// Decode and validate closure, accepting any valid physical order.
    pub fn open_noncanonical(bytes: &[u8], limits: archive::Limits) -> Result<Self> {
        let completion = archive::decode(bytes, limits)?;
        check::validate(&completion)?;
        let sizes = v1::Sizes::for_completion(&completion)?;
        Ok(Self {
            pool: NEXT_POOL.fetch_add(1, Ordering::Relaxed),
            completion,
            sizes,
        })
    }

    pub fn pool(&self) -> u64 {
        self.pool
    }
    pub fn completion(&self) -> &Completion {
        &self.completion
    }
    pub fn sizes(&self) -> &v1::Sizes {
        &self.sizes
    }
    pub fn view(&self) -> v1::View<'_> {
        v1::View::new(&self.completion, &self.sizes).expect("sized at open")
    }

    fn check(&self, h: Handle, table: Table, len: usize) -> Result<usize> {
        if h.pool != self.pool {
            return Err(Refusal::WrongPool);
        }
        if h.table != table {
            return Err(Refusal::WrongTable);
        }
        if h.index as usize >= len {
            return Err(Refusal::IndexOutOfRange);
        }
        Ok(h.index as usize)
    }

    /// The typed root list: one definition handle per definition row.
    pub fn roots(&self) -> Vec<Handle> {
        (0..self.completion.definitions.len() as u32)
            .map(|index| Handle {
                pool: self.pool,
                table: Table::Definition,
                index,
            })
            .collect()
    }

    pub fn definition(&self, h: Handle) -> Result<&Definition> {
        let i = self.check(h, Table::Definition, self.completion.definitions.len())?;
        Ok(&self.completion.definitions[i])
    }

    pub fn component(&self, h: Handle) -> Result<&Component> {
        let i = self.check(h, Table::Component, self.completion.components.len())?;
        Ok(&self.completion.components[i])
    }

    /// Follow a definition's pointer to its component.
    pub fn component_of(&self, h: Handle) -> Result<Handle> {
        let d = self.definition(h)?;
        Ok(Handle {
            pool: self.pool,
            table: Table::Component,
            index: d.component,
        })
    }

    /// The v1 completed summary of a root, unfolded only up to `cap` bytes.
    pub fn summary_bytes(&self, h: Handle, cap: u64) -> Result<Vec<u8>> {
        let i = self.check(h, Table::Definition, self.completion.definitions.len())?;
        v1::materialize(self.view(), v1::Rec::Summary(narrow(i)?), cap)
    }
}
