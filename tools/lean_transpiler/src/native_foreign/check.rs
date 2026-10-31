//! SOURCE: exact active-account custody, concrete G3 replay, selected-set and complete-body gate.

use std::cmp::Ordering;
use std::mem::size_of;

use master_graph_types::composition::reconstruct::{reconstruct_content, reconstruct_declaration};
use master_graph_types::composition::wire::{self, Sha256};
use master_graph_types::composition::{
    Account, AnchorKind, CompositionError, ContentPool, Debit, DeclarationReceipt, Domain, Event,
    ExternalBound, Key, Receipt, SourceAnchor,
};

use crate::g3::check::CheckedLeanExtraction;
use crate::g3::translate::Extraction;
use crate::g3::{self, G3Error, G3Limits, profile};

use super::{ExpectedLeanSubject, ForeignError, PoolSide, SelectedKeys, VerifiedForeignSelection};

#[cfg(test)]
thread_local! {
    static FAIL_RECEIPT_ALLOCATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(super) fn fail_receipt_allocation(fail: bool) {
    FAIL_RECEIPT_ALLOCATION.with(|cell| cell.set(fail));
}

fn reserve_receipt(receipt: &mut Vec<u8>, bytes: usize) -> bool {
    #[cfg(test)]
    if FAIL_RECEIPT_ALLOCATION.with(|cell| cell.replace(false)) {
        return false;
    }
    receipt.try_reserve_exact(bytes).is_ok()
}

/// The actual fixed initialized verifier record. Its input descriptors, full return descriptor,
/// acquired-only tracker and complete selected-key array are funded before initialization.
struct Frame<'a, 'p> {
    original: &'a [u8],
    offered: &'a ContentPool,
    expected: &'a ExpectedLeanSubject<'p>,
    limits: &'a G3Limits,
    footprint_result: Result<u64, CompositionError>,
    acquired: Option<u64>,
    source_acquired: Option<u64>,
    checked: Option<CheckedLeanExtraction>,
    selected: SelectedKeys,
}

/// Conservative fixed transfer overlap, in addition to Frame. These are logical records, not a
/// measurement of the ABI stack, allocator overhead or RSS. All operands use compiled layouts.
/// Called G3/reconstruction operations retain their existing independently priced workspaces.
struct Transfers {
    footprint: Result<u64, CompositionError>,
    import: Result<CheckedLeanExtraction, G3Error>,
    output: Result<VerifiedForeignSelection, ForeignError>,
    error_moves: [ForeignError; 2],
    inventory: [Result<Option<(Key, &'static [u8])>, CompositionError>; 2],
    reconstruction: Result<Receipt, CompositionError>,
    declaration: Result<DeclarationReceipt, CompositionError>,
    anchor: Result<SourceAnchor, CompositionError>,
    hasher: Sha256,
    keys: [Key; 4],
    key_references: [[u8; 34]; 2],
    receipt_vector: Vec<u8>,
    context: ExpectedLeanSubject<'static>,
    limits: G3Limits,
    counters: [usize; 8],
}

pub(super) fn frame_bytes() -> u64 {
    (size_of::<Frame<'_, '_>>() + size_of::<Transfers>()) as u64
}

#[cfg(test)]
pub(super) fn frame_record_bytes() -> u64 {
    size_of::<Frame<'_, '_>>() as u64
}

fn read<T>(active: &mut Account) -> Result<(), ForeignError> {
    active.charge(
        Event::SnapshotInventoryRead,
        Debit {
            work: 1,
            read: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

fn copy<T>(active: &mut Account) -> Result<(), ForeignError> {
    active.charge(
        Event::SnapshotInventoryWrite,
        Debit {
            work: 1,
            read: size_of::<T>() as u64,
            output: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

pub(super) fn verify(
    original: &[u8],
    offered: &ContentPool,
    expected: &ExpectedLeanSubject<'_>,
    limits: &G3Limits,
    active: &mut Account,
) -> Result<VerifiedForeignSelection, ForeignError> {
    let fixed = frame_bytes();
    active.reserve(Event::SnapshotReserve, fixed)?;
    if let Err(error) = copy::<Frame<'_, '_>>(active) {
        active.release(fixed);
        return Err(error);
    }
    let mut frame = Frame {
        original,
        offered,
        expected,
        limits,
        footprint_result: Ok(0),
        acquired: None,
        source_acquired: None,
        checked: None,
        selected: SelectedKeys::empty(),
    };
    // The full output/error move and tracker store/read/cleanup are prepaid before any F grant.
    let result = (|| {
        copy::<Result<VerifiedForeignSelection, ForeignError>>(active)?;
        active.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 4,
                read: 2 * size_of::<Option<u64>>() as u64,
                output: 4 * size_of::<Option<u64>>() as u64,
                ..Debit::NONE
            },
        )?;
        // Preserve all old input_footprint caller prices: the NEW invocation pays its full result.
        active.charge(
            Event::SnapshotInventoryRead,
            Debit {
                work: 1,
                read: size_of::<Result<u64, CompositionError>>() as u64,
                output: size_of::<Result<u64, CompositionError>>() as u64,
                ..Debit::NONE
            },
        )?;
        frame.footprint_result = offered.input_footprint(active);
        let footprint = match &frame.footprint_result {
            Ok(bytes) => *bytes,
            Err(error) => return Err(ForeignError::Composition(error.clone())),
        };
        active.reserve(Event::ExactPoolRetain, footprint)?;
        // Infallible after the reserve. None remains on refusal, so denied F is never released.
        frame.acquired = Some(footprint);
        run(&mut frame, active)
    })();
    // No fallible cleanup or new charge: first status survives. All payload views ended in run.
    if let Some(checked) = frame.checked.take() {
        checked.release(active);
    }
    if let Some(bytes) = frame.source_acquired.take() {
        active.release(bytes);
    }
    if let Some(footprint) = frame.acquired.take() {
        active.release(footprint);
    }
    drop(frame);
    active.release(fixed);
    result
}

fn run(
    frame: &mut Frame<'_, '_>,
    active: &mut Account,
) -> Result<VerifiedForeignSelection, ForeignError> {
    read::<ExpectedLeanSubject<'_>>(active)?;
    if frame.expected.source.kind != AnchorKind::ForeignExport {
        return Err(ForeignError::ContextKind);
    }
    read::<G3Limits>(active)?;
    active
        .charge_external(
            Event::G3InputShape,
            Debit::work(1),
            &[(
                ExternalBound::InputBytes,
                frame.original.len() as u64,
                frame.limits.input_bytes,
            )],
        )
        .map_err(G3Error::from)?;
    if frame.original.len() as u64 > u64::from(u32::MAX) {
        return Err(G3Error::Input {
            line: 0,
            fault: g3::InputFault::InputTooLarge,
        }
        .into());
    }
    // Custody for this gate's own prehash/profile reads and later declaration source replays.
    // G3 independently retains its own original-source input while its decode/replay is live.
    let input = (frame.original.len() as u64)
        .checked_add(frame.expected.profile.len() as u64)
        .ok_or(ForeignError::SelectedClosure)?;
    active.reserve(Event::SnapshotInputRetain, input)?;
    frame.source_acquired = Some(input);
    if !wire::same_bytes(
        active,
        Event::SnapshotCompare,
        frame.expected.profile.as_bytes(),
        profile::PROFILE_ID.as_bytes(),
    )? {
        return Err(ForeignError::ContextProfile);
    }
    copy::<Result<SourceAnchor, CompositionError>>(active)?;
    let anchor = SourceAnchor::of(AnchorKind::ForeignExport, frame.original, active)?;
    active.charge(
        Event::SnapshotCompare,
        Debit {
            work: 1,
            compare: 2 * size_of::<SourceAnchor>() as u64,
            ..Debit::NONE
        },
    )?;
    if anchor != frame.expected.source {
        return Err(ForeignError::ContextSource);
    }
    copy::<Result<CheckedLeanExtraction, G3Error>>(active)?;
    // No candidate, callback, archived receipt, retained source or producer vector selects this.
    frame.checked = Some(g3::import(frame.original, frame.limits, active)?);
    let checked = frame
        .checked
        .as_ref()
        .ok_or(ForeignError::SelectedClosure)?;
    read::<CheckedLeanExtraction>(active)?;
    active.charge(
        Event::SnapshotCompare,
        Debit {
            work: 1,
            compare: 2 * size_of::<SourceAnchor>() as u64,
            ..Debit::NONE
        },
    )?;
    if checked.anchor() != anchor {
        return Err(ForeignError::ContextSource);
    }
    derive_selected(checked.extraction(), &mut frame.selected, active)?;
    // Actual complete fresh extraction pool, never a filtered selected copy.
    census_pool(
        checked.extraction().pool(),
        &frame.selected,
        PoolSide::Expected,
        active,
    )?;
    census_pool(frame.offered, &frame.selected, PoolSide::Offered, active)?;
    compare_bodies(
        checked.extraction().pool(),
        frame.offered,
        &frame.selected,
        active,
    )?;
    // Native independent typed reconstruction traverses the selected structures' full template
    // closure. Every pool template is selected by those outputs; no standalone entry is allowed.
    for output in 0..2 {
        read::<Extraction>(active)?;
        let structure = checked.extraction().structure(output).key();
        copy::<Result<Receipt, CompositionError>>(active)?;
        reconstruct_content(frame.offered, structure, active)?;
        let declaration = checked.extraction().declaration(output);
        copy::<Result<DeclarationReceipt, CompositionError>>(active)?;
        let receipt = reconstruct_declaration(frame.offered, declaration, frame.original, active)?;
        read::<DeclarationReceipt>(active)?;
        active.charge(
            Event::SnapshotCompare,
            Debit {
                work: 1,
                compare: 2 * size_of::<DeclarationReceipt>() as u64,
                ..Debit::NONE
            },
        )?;
        if receipt.anchor() != AnchorKind::ForeignExport
            || receipt.declaration() != declaration
            || receipt.structure() != structure
        {
            return Err(ForeignError::SelectedClosure);
        }
    }
    owned_result(checked, &frame.selected, anchor, active)
}

fn compare_key(active: &mut Account, left: Key, right: Key) -> Result<Ordering, ForeignError> {
    active.charge(
        Event::SnapshotCompare,
        Debit {
            work: 1,
            compare: 2 * wire::REFERENCE_BYTES as u64,
            ..Debit::NONE
        },
    )?;
    Ok(left.cmp(&right))
}

fn insert(selected: &mut SelectedKeys, key: Key, active: &mut Account) -> Result<(), ForeignError> {
    read::<SelectedKeys>(active)?;
    let mut at = 0;
    while at < selected.len {
        read::<Option<Key>>(active)?;
        let previous = selected.items[at].ok_or(ForeignError::SelectedClosure)?;
        match compare_key(active, previous, key)? {
            Ordering::Equal => return Ok(()),
            Ordering::Greater => break,
            Ordering::Less => at += 1,
        }
    }
    if selected.len == selected.items.len() {
        return Err(ForeignError::SelectedClosure);
    }
    copy::<SelectedKeys>(active)?;
    for index in (at..selected.len).rev() {
        selected.items[index + 1] = selected.items[index];
    }
    selected.items[at] = Some(key);
    selected.len += 1;
    Ok(())
}

pub(super) fn derive_selected(
    extraction: &Extraction,
    selected: &mut SelectedKeys,
    active: &mut Account,
) -> Result<(), ForeignError> {
    for output in 0..2 {
        read::<Extraction>(active)?;
        for key in extraction.templates(output) {
            read::<Key>(active)?;
            insert(selected, *key, active)?;
        }
        read::<master_graph_types::composition::FormedStructure>(active)?;
        insert(selected, extraction.structure(output).key(), active)?;
        read::<Key>(active)?;
        insert(selected, extraction.declaration(output), active)?;
    }
    if selected.len != 10 {
        return Err(ForeignError::SelectedClosure);
    }
    let mut counts = [0; 3];
    for item in &selected.items {
        read::<Option<Key>>(active)?;
        match item.ok_or(ForeignError::SelectedClosure)?.domain {
            Domain::SortTemplate | Domain::OperationTemplate | Domain::LawTemplate => {
                counts[0] += 1
            }
            Domain::Structure => counts[1] += 1,
            Domain::Declaration => counts[2] += 1,
            _ => return Err(ForeignError::SelectedClosure),
        }
    }
    if counts != [6, 2, 2] {
        return Err(ForeignError::SelectedClosure);
    }
    Ok(())
}

pub(super) fn census_pool(
    pool: &ContentPool,
    selected: &SelectedKeys,
    side: PoolSide,
    active: &mut Account,
) -> Result<(), ForeignError> {
    for index in 0..10 {
        let (key, _) = pool
            .inspect_entry(index, active)?
            .ok_or(ForeignError::PoolClosure { side, index })?;
        read::<Option<Key>>(active)?;
        let expected = selected.items[index].ok_or(ForeignError::SelectedClosure)?;
        if compare_key(active, key, expected)? != Ordering::Equal {
            return Err(ForeignError::PoolClosure { side, index });
        }
    }
    if pool.inspect_entry(10, active)?.is_some() {
        return Err(ForeignError::PoolClosure { side, index: 10 });
    }
    Ok(())
}

pub(super) fn compare_bodies(
    expected: &ContentPool,
    offered: &ContentPool,
    selected: &SelectedKeys,
    active: &mut Account,
) -> Result<(), ForeignError> {
    for index in 0..10 {
        read::<Option<Key>>(active)?;
        let key = selected.items[index].ok_or(ForeignError::SelectedClosure)?;
        let (expected_key, left) =
            expected
                .inspect_entry(index, active)?
                .ok_or(ForeignError::PoolClosure {
                    side: PoolSide::Expected,
                    index,
                })?;
        let (offered_key, right) =
            offered
                .inspect_entry(index, active)?
                .ok_or(ForeignError::PoolClosure {
                    side: PoolSide::Offered,
                    index,
                })?;
        if compare_key(active, expected_key, key)? != Ordering::Equal
            || compare_key(active, offered_key, key)? != Ordering::Equal
        {
            return Err(ForeignError::Body { index });
        }
        compare_object(expected_key, left, offered_key, right, index, active)?;
    }
    Ok(())
}

// This non-capability helper also permits a conditional equal-key/unequal-body control without
// an unchecked pool constructor, public injection API or mutation of CheckedLeanExtraction.
pub(super) fn compare_object(
    expected_key: Key,
    left: &[u8],
    offered_key: Key,
    right: &[u8],
    index: usize,
    active: &mut Account,
) -> Result<(), ForeignError> {
    if compare_key(active, expected_key, offered_key)? != Ordering::Equal
        || !wire::same_bytes(active, Event::SnapshotCompare, left, right)?
    {
        return Err(ForeignError::Body { index });
    }
    Ok(())
}

fn owned_result(
    checked: &CheckedLeanExtraction,
    selected: &SelectedKeys,
    anchor: SourceAnchor,
    active: &mut Account,
) -> Result<VerifiedForeignSelection, ForeignError> {
    read::<g3::receipt::ExtractionReceipt>(active)?;
    let bytes = checked.receipt().bytes();
    let footprint = (size_of::<VerifiedForeignSelection>() as u64)
        .checked_add(bytes.len() as u64)
        .ok_or(ForeignError::SelectedClosure)?;
    active.reserve(Event::SnapshotReserve, footprint)?;
    let result = (|| {
        copy::<VerifiedForeignSelection>(active)?;
        let mut receipt = Vec::new();
        if !reserve_receipt(&mut receipt, bytes.len()) {
            return Err(CompositionError::AllocationFailed {
                bytes: bytes.len() as u64,
            }
            .into());
        }
        active.charge(
            Event::SnapshotInventoryWrite,
            Debit {
                work: 1,
                read: bytes.len() as u64,
                output: bytes.len() as u64,
                ..Debit::NONE
            },
        )?;
        receipt.extend_from_slice(bytes);
        read::<SelectedKeys>(active)?;
        read::<Extraction>(active)?;
        Ok(VerifiedForeignSelection {
            anchor,
            selected: SelectedKeys {
                items: selected.items,
                len: selected.len,
            },
            structures: [
                checked.extraction().structure(0).key(),
                checked.extraction().structure(1).key(),
            ],
            declarations: [
                checked.extraction().declaration(0),
                checked.extraction().declaration(1),
            ],
            receipt,
            footprint,
        })
    })();
    if result.is_err() {
        active.release(footprint);
    }
    result
}
