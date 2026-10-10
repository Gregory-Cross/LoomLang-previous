//! Shared fallible, fixed-capacity B1b storage and the first external diagnostic consumer.
//! These helpers execute only after their named precharge; no failed event grows a container.

use super::meter::{Account, Debit, Event, REFUSAL_BYTES, Refusal};
use super::storage;
use super::{Charged, CompositionError};
use std::mem::size_of;

/// Owns every newly reserved region in the closure, including nested Charged values. A nested value
/// must be dropped, not separately released after this owner is returned. Every failure releases the
/// new live amount after the closure's locals have dropped; cumulative counters are never refunded.
pub(crate) fn owned<T>(
    a: &mut Account,
    f: impl FnOnce(&mut Account) -> Result<T, CompositionError>,
) -> Result<Charged<T>, CompositionError> {
    let before = a.live();
    let result = f(a);
    let held = a
        .live()
        .checked_sub(before)
        .expect("new scope released a predecessor");
    match result {
        Ok(value) => Ok(Charged::new(value, held)),
        Err(error) => {
            a.release(held);
            Err(error)
        }
    }
}

pub(crate) fn vector<T>(
    a: &mut Account,
    event: Event,
    n: usize,
) -> Result<Vec<T>, CompositionError> {
    let bytes = (n as u64).saturating_mul(size_of::<T>() as u64);
    a.reserve(event, bytes)?;
    let mut v = Vec::new();
    if !storage::reserve_exact(&mut v, n) {
        return Err(CompositionError::AllocationFailed { bytes });
    }
    Ok(v)
}

pub(crate) fn push<T>(
    a: &mut Account,
    event: Event,
    v: &mut Vec<T>,
    value: T,
) -> Result<(), CompositionError> {
    a.charge(
        event,
        Debit {
            work: 1,
            output: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    assert!(v.len() < v.capacity(), "unpriced vector growth");
    v.push(value);
    Ok(())
}

pub(crate) fn read(a: &mut Account, event: Event, n: usize) -> Result<(), CompositionError> {
    a.charge(
        event,
        Debit {
            work: 1,
            read: n as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

/// Reads an outside envelope only through a named registry: this build's registry (generation 3),
/// the preserved G3 extraction registry (generation 2), the preserved G3 entrance registry
/// (generation 1) or the preserved B1b registry (generation 0).
/// It does not install the input as this account's first refusal or infer an event from a
/// phase/counter.
///
/// The registry is identified first, by one `DiagnosticRegistryCompare` per identity tried in that
/// order. The counter is an account counter or shape bound (0 to 13), or, from generation 1, a G3
/// external component bound (`0x80` to `0x93`); the event is a code of the registry's generations.
/// Every listed code is probed (`DiagnosticCodeProbe`) under any registry.
pub fn decode_refusal(
    bytes: &[u8],
    registry: &[u8; 32],
    a: &mut Account,
) -> Result<Refusal, CompositionError> {
    if bytes.len() != REFUSAL_BYTES {
        return Err(CompositionError::DiagnosticLength {
            bytes: bytes.len() as u64,
        });
    }
    read(a, Event::DiagnosticRead, REFUSAL_BYTES)?;
    let mut generation = None;
    for (identity, candidate) in [
        (3_u8, &super::meter::EVENT_REGISTRY_ID),
        (2, &super::meter::G3_EXTRACT_EVENT_REGISTRY_ID),
        (1, &super::meter::G3_INPUT_EVENT_REGISTRY_ID),
        (0, &super::meter::B1B_EVENT_REGISTRY_ID),
    ] {
        if super::wire::same_bytes(a, Event::DiagnosticRegistryCompare, registry, candidate)? {
            generation = Some(identity);
            break;
        }
    }
    let Some(generation) = generation else {
        return Err(CompositionError::EventRegistryMismatch);
    };
    let counter = bytes[0];
    let external = (0x80..0x80 + super::meter::ExternalBound::ALL.len() as u8).contains(&counter);
    if counter > 13 && (generation == 0 || !external) {
        return Err(CompositionError::DiagnosticCounter { code: counter });
    }
    let code = u16::from_le_bytes([bytes[25], bytes[26]]);
    let mut listed = false;
    for event in Event::ALL {
        a.charge(
            Event::DiagnosticCodeProbe,
            Debit {
                work: 1,
                read: std::mem::size_of::<Event>() as u64,
                compare: 4,
                ..Debit::NONE
            },
        )?;
        listed |= event.code() == code && event.stage().generation() <= generation;
    }
    if !listed {
        return Err(CompositionError::UnknownEventCode { code });
    }
    // The fixed stack envelope is copied only after its complete input read and write charge.
    a.charge(
        Event::DiagnosticWrite,
        Debit {
            work: 1,
            output: REFUSAL_BYTES as u64,
            ..Debit::NONE
        },
    )?;
    let mut envelope = [0; REFUSAL_BYTES];
    envelope.copy_from_slice(bytes);
    a.charge(Event::DiagnosticValidate, Debit::work(4))?;
    let record = Refusal::from_checked_envelope(envelope);
    let valid = if record.counter() < 8 {
        record.accepted() <= record.ceiling()
            && record
                .accepted()
                .checked_add(record.denied())
                .is_none_or(|total| total > record.ceiling())
    } else {
        record.accepted() == 0 && record.denied() > record.ceiling()
    };
    if !valid {
        return Err(CompositionError::DiagnosticOperands);
    }
    Ok(record)
}
