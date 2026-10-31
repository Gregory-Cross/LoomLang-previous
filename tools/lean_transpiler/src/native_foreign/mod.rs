//! SOURCE: M1's closed source gate. M2 native construction/publication is a separate change.
//!
//! The request is an observation, never a receipt or producer-selected member vector. The only
//! selection constructor is the concrete fresh source check in `check`; its result owns no pool
//! view or borrowed lease. This private module has no public acceptance or conversion API.

mod check;

use master_graph_types::composition::{Account, CompositionError, Key, Refusal, SourceAnchor};

use crate::g3::{G3Error, G3Limits};

/// Independently pinned caller context. CORE-1 fixes the two output views and structured names.
pub(crate) struct ExpectedLeanSubject<'a> {
    pub(crate) source: SourceAnchor,
    pub(crate) profile: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PoolSide {
    Expected,
    Offered,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ForeignError {
    Composition(CompositionError),
    Source(G3Error),
    ContextKind,
    ContextProfile,
    ContextSource,
    SelectedClosure,
    PoolClosure { side: PoolSide, index: usize },
    Body { index: usize },
}

impl From<CompositionError> for ForeignError {
    fn from(error: CompositionError) -> Self {
        Self::Composition(error)
    }
}

impl From<Refusal> for ForeignError {
    fn from(error: Refusal) -> Self {
        Self::Composition(CompositionError::Resource(error))
    }
}

impl From<G3Error> for ForeignError {
    fn from(error: G3Error) -> Self {
        Self::Source(error)
    }
}

/// Private, fixed-capacity selected set, derived only from checked output keys. No heap growth.
#[derive(Debug)]
struct SelectedKeys {
    items: [Option<Key>; 10],
    len: usize,
}

impl SelectedKeys {
    fn empty() -> Self {
        Self {
            items: [None; 10],
            len: 0,
        }
    }
}

/// A short-lived, owned result. It cannot be cloned, deserialized, defaulted or built from a raw
/// candidate/receipt. M2 must consume a fresh result, and separately fund all subsequent raw views.
#[derive(Debug)]
pub(crate) struct VerifiedForeignSelection {
    anchor: SourceAnchor,
    selected: SelectedKeys,
    structures: [Key; 2],
    declarations: [Key; 2],
    receipt: Vec<u8>,
    footprint: u64,
}

impl VerifiedForeignSelection {
    pub(crate) fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }
}

pub(crate) fn verify_foreign_selection(
    original: &[u8],
    offered: &master_graph_types::composition::ContentPool,
    expected: &ExpectedLeanSubject<'_>,
    limits: &G3Limits,
    active: &mut Account,
) -> Result<VerifiedForeignSelection, ForeignError> {
    check::verify(original, offered, expected, limits, active)
}

#[cfg(test)]
mod tests;
