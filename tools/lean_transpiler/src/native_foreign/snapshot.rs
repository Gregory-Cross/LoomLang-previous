//! SOURCE: Typed foreign native owners. All trusted constructors call the complete M1 gate.
//! PROPOSED author source; native verification NOT RUN. No legacy/raw/receipt conversion exists.

use super::{
    ExpectedLeanSubject, ForeignError, VerifiedForeignSelection, verify_foreign_selection,
};
use crate::g3::{G3Limits, profile};
use master_graph_types::composition::{
    Account, Charged, CompositionError, Debit, Event, Key, SourceAnchor,
    exact::{self, ExactIndex},
    snapshot_candidate::{self, RawSnapshotCandidate, SourceObject},
    wire,
};
use std::mem::size_of;

/// The two fixed CORE-1 views; identity is never rediscovered from a display name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceView {
    Semigroup,
    MonoidCore,
}
impl SourceView {
    fn index(self) -> usize {
        match self {
            Self::Semigroup => 0,
            Self::MonoidCore => 1,
        }
    }
}

/// An owned current source check and complete native snapshot. Fields and construction are private.
/// Release exactly once on the creating account after its last immutable view.
///
/// PROPOSED / NOT RUN: external construction and defaulting are compile-fail controls.
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// let _ = CheckedForeignSnapshot {};
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// let _: CheckedForeignSnapshot = Default::default();
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// fn clone_checked(value: &CheckedForeignSnapshot) -> CheckedForeignSnapshot { value.clone() }
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// use master_graph_types::composition::{Charged, snapshot_candidate::RawSnapshotCandidate};
/// fn forge(raw: Charged<RawSnapshotCandidate>) -> CheckedForeignSnapshot { raw.into() }
/// ```
pub struct CheckedForeignSnapshot {
    raw: Charged<RawSnapshotCandidate>,
    selected: VerifiedForeignSelection,
    indices: [Charged<ExactIndex>; 2],
    held: u64,
}

impl std::fmt::Debug for CheckedForeignSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckedForeignSnapshot")
            .finish_non_exhaustive()
    }
}

fn read_result<T>(active: &mut Account, bytes: usize) -> Result<(), ForeignError> {
    active.charge(
        Event::SnapshotInventoryRead,
        Debit {
            work: 1,
            read: bytes as u64,
            output: size_of::<Result<T, ForeignError>>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

impl CheckedForeignSnapshot {
    pub fn source(&self, active: &mut Account) -> Result<SourceAnchor, ForeignError> {
        read_result::<SourceAnchor>(active, size_of::<Self>())?;
        Ok(self.selected.anchor)
    }
    pub fn profile(&self, active: &mut Account) -> Result<&'static str, ForeignError> {
        read_result::<&str>(active, size_of::<Self>())?;
        Ok(profile::PROFILE_ID)
    }
    pub fn roots(&self, active: &mut Account) -> Result<[Key; 3], ForeignError> {
        read_result::<[Key; 3]>(active, size_of::<Self>())?;
        Ok(self.raw.value().roots(active)?)
    }
    pub fn publication_key(&self, active: &mut Account) -> Result<Key, ForeignError> {
        read_result::<Key>(active, size_of::<Self>())?;
        Ok(self.raw.value().publication_key(active)?)
    }
    pub fn artifact<'s>(&'s self, active: &mut Account) -> Result<&'s [u8], ForeignError> {
        read_result::<&[u8]>(active, size_of::<Self>())?;
        Ok(self.raw.value().artifact(active)?)
    }
    pub fn publication<'s>(&'s self, active: &mut Account) -> Result<&'s [u8], ForeignError> {
        read_result::<&[u8]>(active, size_of::<Self>())?;
        Ok(self.raw.value().publication(active)?)
    }
    /// Existing current LOOM-G3-RECEIPT-1 evidence, never whole-M2 account observations or input.
    pub fn receipt<'s>(&'s self, active: &mut Account) -> Result<&'s [u8], ForeignError> {
        read_result::<&[u8]>(active, size_of::<Self>())?;
        Ok(&self.selected.receipt)
    }
    pub fn structure_key(
        &self,
        view: SourceView,
        active: &mut Account,
    ) -> Result<Key, ForeignError> {
        read_result::<Key>(active, size_of::<Self>())?;
        Ok(self.selected.structures[view.index()])
    }
    pub fn declaration_key(
        &self,
        view: SourceView,
        active: &mut Account,
    ) -> Result<Key, ForeignError> {
        read_result::<Key>(active, size_of::<Self>())?;
        Ok(self.selected.declarations[view.index()])
    }
    /// Complete canonical structure, including every ordered occurrence. No mutable index escapes.
    pub fn structure<'s>(
        &'s self,
        view: SourceView,
        active: &mut Account,
    ) -> Result<&'s [u8], ForeignError> {
        read_result::<&[u8]>(active, size_of::<Self>() + size_of::<ExactIndex>())?;
        Ok(self.indices[view.index()].value().bytes())
    }
    pub fn footprint(&self, active: &mut Account) -> Result<u64, ForeignError> {
        read_result::<u64>(active, size_of::<Self>())?;
        Ok(self.held)
    }
    pub fn release(self, active: &mut Account) {
        let held = self.held;
        // Nested Charged values are owned by this aggregate. Drop all of them, then release ONCE.
        drop(self);
        active.release(held);
    }
}

struct BuildFrame {
    raw: Option<Charged<RawSnapshotCandidate>>,
    selected: Option<VerifiedForeignSelection>,
    first: Option<Charged<ExactIndex>>,
    second: Option<Charged<ExactIndex>>,
}

// Conservative fixed descriptor/result/move overlap, not an assertion about physical Rust stack.
struct BuildTransfers<'a> {
    input: Input<'a>,
    expected: &'a ExpectedLeanSubject<'a>,
    limits: &'a G3Limits,
    staged: [&'a [u8]; 10],
    source: [SourceObject<'a>; 1],
    raw_result: Result<Charged<RawSnapshotCandidate>, CompositionError>,
    selected_result: Result<VerifiedForeignSelection, ForeignError>,
    index_result: Result<Charged<ExactIndex>, CompositionError>,
    finish_result: Result<[Charged<ExactIndex>; 2], ForeignError>,
    return_result: Result<CheckedForeignSnapshot, ForeignError>,
    count_result: Result<usize, CompositionError>,
    pool_result: Result<&'a master_graph_types::composition::ContentPool, CompositionError>,
    source_result: Result<Option<&'a [u8]>, CompositionError>,
    entry_result: Result<Option<(Key, &'a [u8])>, CompositionError>,
    roots_result: Result<[Key; 3], CompositionError>,
    bytes_result: Result<&'a [u8], CompositionError>,
    baseline: u64,
    fixed: u64,
    held: Option<u64>,
}

enum Input<'a> {
    Create {
        staged: &'a [&'a [u8]],
        sources: &'a [SourceObject<'a>],
    },
    Load {
        artifact: &'a [u8],
        publication: &'a [u8],
    },
}

fn fixed_bytes() -> u64 {
    (size_of::<BuildFrame>() + size_of::<BuildTransfers<'_>>()) as u64
}

fn build(
    input: Input<'_>,
    expected: &ExpectedLeanSubject<'_>,
    limits: &G3Limits,
    active: &mut Account,
) -> Result<CheckedForeignSnapshot, ForeignError> {
    let baseline = active.live();
    let fixed = fixed_bytes();
    active.reserve(Event::SnapshotReserve, fixed)?;
    // Fund the constructor and all four Option stores/takes/drop bookkeeping, call/result
    // descriptors and the final held scalar BEFORE the first acquired child owner. No cleanup
    // charge can replace first status. The full record is conservatively copied for each move.
    if let Err(error) = active.charge(
        Event::SnapshotInventoryWrite,
        Debit {
            work: 16,
            read: 16 * fixed,
            output: 16 * fixed,
            ..Debit::NONE
        },
    ) {
        active.release(fixed);
        return Err(error.into());
    }
    let mut frame = BuildFrame {
        raw: None,
        selected: None,
        first: None,
        second: None,
    };
    let result = (|| {
        frame.raw = Some(match input {
            Input::Create { staged, sources } => {
                snapshot_candidate::prepare_candidate(staged, sources, active)?
            }
            Input::Load {
                artifact,
                publication,
            } => snapshot_candidate::decode_candidate(artifact, publication, active)?,
        });
        let raw = frame.raw.as_ref().expect("private raw owner").value();
        if raw.source_count(active)? != 1 {
            return Err(ForeignError::ContextSource);
        }
        let original = raw
            .source_at(0, active)?
            .ok_or(ForeignError::ContextSource)?;
        let pool = raw.pool(active)?;
        // Mandatory concrete full-F gate. Raw ownership remains live independently of its F lease.
        frame.selected = Some(verify_foreign_selection(
            original, pool, expected, limits, active,
        )?);
        let selected = frame.selected.as_ref().expect("fresh selection");
        let [first, second] = native_finish(raw, selected, active)?;
        frame.first = Some(first);
        frame.second = Some(second);
        // Every move/take/return, including the held scalar store, was prepaid above. No fallible
        // operation is performed after ownership is extracted from the cleanup frame.
        Ok(CheckedForeignSnapshot {
            raw: frame.raw.take().expect("raw"),
            selected: frame.selected.take().expect("selection"),
            indices: [
                frame.first.take().expect("first index"),
                frame.second.take().expect("second index"),
            ],
            held: 0,
        })
    })();
    drop(frame);
    let held = active
        .live()
        .checked_sub(baseline + fixed)
        .expect("build never releases caller ownership");
    match result {
        Ok(mut checked) => {
            active.release(fixed);
            checked.held = held;
            Ok(checked)
        }
        Err(error) => {
            active.release(held);
            active.release(fixed);
            Err(error)
        }
    }
}

fn native_finish(
    raw: &RawSnapshotCandidate,
    selected: &VerifiedForeignSelection,
    active: &mut Account,
) -> Result<[Charged<ExactIndex>; 2], ForeignError> {
    let pool = raw.pool(active)?;
    let original = raw
        .source_at(0, active)?
        .ok_or(ForeignError::ContextSource)?;
    // Fresh cold indices acquire/release their OWN full pool borrow. M1's ended F is not reused.
    let first = exact::cold_index(pool, selected.structures[0], active)?;
    let second = exact::cold_index(pool, selected.structures[1], active)?;
    // Rebuild all manifests/roots after the gate from every actual immutable entry, compare
    // COMPLETE artifact/publication bytes, then discard the independently owned rebuild.
    let mut staged = [&[][..]; 10];
    for (index, entry) in staged.iter_mut().enumerate() {
        let (key, body) = pool
            .inspect_entry(index, active)?
            .ok_or(ForeignError::SelectedClosure)?;
        active.charge(
            Event::SnapshotCompare,
            Debit {
                work: 1,
                compare: 2 * size_of::<Key>() as u64,
                ..Debit::NONE
            },
        )?;
        if selected.selected.items[index] != Some(key) {
            return Err(ForeignError::SelectedClosure);
        }
        active.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 1,
                read: size_of::<&[u8]>() as u64,
                output: size_of::<&[u8]>() as u64,
                ..Debit::NONE
            },
        )?;
        *entry = body;
    }
    if pool.inspect_entry(10, active)?.is_some() {
        return Err(ForeignError::SelectedClosure);
    }
    let sources = [SourceObject { bytes: original }];
    let rebuilt = snapshot_candidate::prepare_candidate(&staged, &sources, active)?;
    let compared = (|| {
        let roots = raw.roots(active)?;
        let rebuilt_roots = rebuilt.value().roots(active)?;
        active.charge(
            Event::SnapshotCompare,
            Debit {
                work: 1,
                compare: 2 * size_of::<[Key; 3]>() as u64,
                ..Debit::NONE
            },
        )?;
        let artifact = raw.artifact(active)?;
        let rebuilt_artifact = rebuilt.value().artifact(active)?;
        let publication = raw.publication(active)?;
        let rebuilt_publication = rebuilt.value().publication(active)?;
        if roots != rebuilt_roots
            || !wire::same_bytes(active, Event::SnapshotCompare, artifact, rebuilt_artifact)?
            || !wire::same_bytes(
                active,
                Event::SnapshotCompare,
                publication,
                rebuilt_publication,
            )?
        {
            return Err(ForeignError::Composition(CompositionError::SnapshotClosure));
        }
        Ok(())
    })();
    rebuilt.release(active);
    compared?;
    let header = size_of::<CheckedForeignSnapshot>() as u64;
    active.reserve(Event::SnapshotReserve, header)?;
    Ok([first, second])
}

pub fn create_foreign(
    staged: &[&[u8]],
    sources: &[SourceObject<'_>],
    expected: &ExpectedLeanSubject<'_>,
    limits: &G3Limits,
    active: &mut Account,
) -> Result<CheckedForeignSnapshot, ForeignError> {
    build(Input::Create { staged, sources }, expected, limits, active)
}

pub fn load_foreign(
    artifact: &[u8],
    publication: &[u8],
    expected: &ExpectedLeanSubject<'_>,
    limits: &G3Limits,
    active: &mut Account,
) -> Result<CheckedForeignSnapshot, ForeignError> {
    build(
        Input::Load {
            artifact,
            publication,
        },
        expected,
        limits,
        active,
    )
}

/// Isolated replacement-only slot. No public setter or mutable current view exists.
///
/// PROPOSED / NOT RUN: legacy/serde/ownership helpers cannot construct the private capability.
/// ```compile_fail
/// use lean_transpiler::native_foreign::ForeignSnapshotSlot;
/// let _ = ForeignSnapshotSlot { current: None, held: 0 };
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// use master_graph_types::snapshot::MasterGraphSnapshot;
/// fn legacy(value: MasterGraphSnapshot) -> CheckedForeignSnapshot { value.into() }
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// use master_graph_types::composition::{Charged, snapshot_candidate::RawSnapshotCandidate};
/// fn parts(raw: Charged<RawSnapshotCandidate>) -> CheckedForeignSnapshot {
///     let (value, _reservation) = raw.into_parts(); value.into()
/// }
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// use master_graph_types::transaction::MasterGraphTransaction;
/// fn transaction(tx: MasterGraphTransaction) -> CheckedForeignSnapshot { tx.into() }
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// use master_graph_types::transaction::MasterGraphStore;
/// fn store(value: &MasterGraphStore) -> CheckedForeignSnapshot { value.current().unwrap().into() }
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// fn receipt(bytes: Vec<u8>) -> CheckedForeignSnapshot { bytes.into() }
/// ```
/// ```compile_fail
/// use lean_transpiler::native_foreign::CheckedForeignSnapshot;
/// fn raw_escape(value: &mut CheckedForeignSnapshot) { let _ = &mut value.raw; }
/// ```
pub struct ForeignSnapshotSlot {
    current: Option<CheckedForeignSnapshot>,
    held: u64,
}

impl ForeignSnapshotSlot {
    pub fn empty(active: &mut Account) -> Result<Self, ForeignError> {
        let held = size_of::<Self>() as u64;
        active.reserve(Event::SnapshotReserve, held)?;
        // Constructor and consuming close/output transfer are prepaid while no owner is installed.
        if let Err(error) = active.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 3,
                read: 3 * held,
                output: 3 * held,
                ..Debit::NONE
            },
        ) {
            active.release(held);
            return Err(error.into());
        }
        Ok(Self {
            current: None,
            held,
        })
    }
    pub fn current<'s>(
        &'s self,
        active: &mut Account,
    ) -> Result<Option<&'s CheckedForeignSnapshot>, ForeignError> {
        read_result::<Option<&CheckedForeignSnapshot>>(active, size_of::<Self>())?;
        Ok(self.current.as_ref())
    }
    /// Dispose the slot on ITS creating account; the returned current owner keeps its own creator
    /// reservation and must be separately released there. This is not a checked constructor.
    pub fn close(self, active: &mut Account) -> Option<CheckedForeignSnapshot> {
        let Self { current, held } = self;
        active.release(held);
        current
    }
}

struct PublishTransfers<'a> {
    slot: &'a mut ForeignSnapshotSlot,
    staged: &'a [&'a [u8]],
    sources: &'a [SourceObject<'a>],
    expected: &'a ExpectedLeanSubject<'a>,
    limits: &'a G3Limits,
    old_bound: Option<u64>,
    old_result: Result<u64, ForeignError>,
    next: Result<CheckedForeignSnapshot, ForeignError>,
    returned: Result<Option<CheckedForeignSnapshot>, ForeignError>,
}

pub fn publish_foreign(
    slot: &mut ForeignSnapshotSlot,
    staged: &[&[u8]],
    sources: &[SourceObject<'_>],
    expected: &ExpectedLeanSubject<'_>,
    limits: &G3Limits,
    active: &mut Account,
) -> Result<Option<CheckedForeignSnapshot>, ForeignError> {
    let fixed = size_of::<PublishTransfers<'_>>() as u64;
    active.reserve(Event::SnapshotReserve, fixed)?;
    let prepared = (|| {
        // Complete header/move/tracker/return records are funded before old-owner acquisition.
        active.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 4,
                read: 4 * fixed,
                output: 4 * fixed,
                ..Debit::NONE
            },
        )?;
        read_result::<u64>(active, size_of::<ForeignSnapshotSlot>())?;
        let old = slot.current.as_ref().map_or(0, |owner| owner.held);
        let retained = (size_of::<ForeignSnapshotSlot>() as u64)
            .checked_add(old)
            .ok_or(ForeignError::SelectedClosure)?;
        active.reserve(Event::SnapshotOldRetain, retained)?;
        Ok::<u64, ForeignError>(retained)
    })();
    let retained = match prepared {
        Ok(retained) => retained,
        Err(error) => {
            active.release(fixed);
            return Err(error);
        }
    };
    // Never accept an old CheckedForeignSnapshot, receipt, success bit or raw-owner shortcut.
    let next = match create_foreign(staged, sources, expected, limits, active) {
        Ok(next) => next,
        Err(error) => {
            active.release(retained);
            active.release(fixed);
            return Err(error);
        }
    };
    let bytes = size_of::<Option<CheckedForeignSnapshot>>() as u64;
    if let Err(error) = active.charge(
        Event::SnapshotPublish,
        Debit {
            work: 1,
            read: bytes,
            output: bytes,
            ..Debit::NONE
        },
    ) {
        next.release(active);
        active.release(retained);
        active.release(fixed);
        return Err(error.into());
    }
    let old = slot.current.replace(next);
    // No fallible gate, allocation or charge after the one authorized replacement.
    active.release(retained);
    active.release(fixed);
    Ok(old)
}

#[cfg(test)]
mod tests;
