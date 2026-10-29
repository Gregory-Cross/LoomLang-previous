//! Bounded, nonrecursive validation of an uninterpreted metadata object.
//! The enclosing record is JSON value depth 0; its mdata body is depth 1 and
//! its data object is depth 2. G2 permits value depths through 64, while G3
//! counts opened containers starting at 1. All workspaces are reserved before
//! the source count pass and reused, without growth, in the fill pass.

use super::source::{RawJsonSpan, Span};
use super::{Exact, G3Error, G3Limits, InputFault};
use master_graph_types::composition::{Account, Debit, Event, ExternalBound};
use std::mem::size_of;

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Copy,
    Compare,
    Write,
    Reserve,
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Trace {
    pub kind: Effect,
    pub before: bool,
    pub used: u64,
    pub cost: u64,
}
#[cfg(test)]
std::thread_local! {static TRACE:std::cell::RefCell<Option<Vec<Trace>>>=const{std::cell::RefCell::new(None)};}
#[cfg(test)]
pub(super) fn begin_trace() {
    TRACE.with(|t| *t.borrow_mut() = Some(Vec::new()));
}
#[cfg(test)]
pub(super) fn take_trace() -> Vec<Trace> {
    TRACE.with(|t| t.borrow_mut().take().unwrap_or_default())
}
#[cfg(test)]
pub(super) fn observe(kind: Effect, before: bool, account: &Account, cost: u64) {
    use master_graph_types::composition::CounterId;
    let counter = match kind {
        Effect::Copy => CounterId::Read,
        Effect::Compare => CounterId::Compare,
        Effect::Write => CounterId::Output,
        Effect::Reserve => CounterId::Allowance,
    };
    TRACE.with(|t| {
        if let Some(rows) = t.borrow_mut().as_mut() {
            assert!(rows.len() < 4096, "bounded tiny-test trace");
            rows.push(Trace {
                kind,
                before,
                used: account.spent(counter),
                cost,
            });
        }
    });
}

pub(super) trait Cursor {
    fn peek(&self) -> Option<u8>;
    fn position(&self) -> usize;
    fn bump(&mut self);
    fn ws(&mut self);
    fn json(&self) -> G3Error;
    fn fault(&self, fault: InputFault) -> G3Error;
    fn string(&mut self, account: &mut Account) -> Result<(), G3Error>;
    fn key(&mut self, account: &mut Account, text: &mut Exact<u8>) -> Result<Span, G3Error>;
    fn uint(&mut self) -> Result<(), G3Error>;
    fn literal(&mut self, expected: &[u8]) -> Result<(), G3Error>;
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    kind: u8,
    state: u8,
    depth: u8,
    scope: u32,
}
#[derive(Clone, Copy, Debug)]
struct Key {
    scope: u32,
    text: Span,
}

#[derive(Debug, Default)]
pub(super) struct Workspace {
    frames: Exact<Frame>,
    keys: Exact<Key>,
    text: Exact<u8>,
    footprint: u64,
}

impl Workspace {
    pub(super) fn reserve(
        longest: u64,
        limits: &G3Limits,
        account: &mut Account,
    ) -> Result<Self, G3Error> {
        let mut result = Self::default();
        let allocated = (|| {
            // Input and line bounds have already been checked. An object key
            // uses at least two quotes and a colon; decoded keys cannot occupy
            // more bytes than the complete raw line. Never size from a huge
            // configured ceiling when the observed longest line is smaller.
            #[cfg(test)]
            observe(
                Effect::Reserve,
                true,
                account,
                2 * limits.json_nesting.min(65) * size_of::<Frame>() as u64,
            );
            let (frames, n) = Exact::reserve(
                account,
                Event::G3InputTableReserve,
                limits.json_nesting.min(65) as usize,
            )?;
            #[cfg(test)]
            observe(Effect::Reserve, false, account, 0);
            result.frames = frames;
            result.footprint += n;
            #[cfg(test)]
            observe(
                Effect::Reserve,
                true,
                account,
                2 * (longest / 3 + 1) * size_of::<Key>() as u64,
            );
            let (keys, n) = Exact::reserve(
                account,
                Event::G3InputTableReserve,
                (longest / 3 + 1) as usize,
            )?;
            #[cfg(test)]
            observe(Effect::Reserve, false, account, 0);
            result.keys = keys;
            result.footprint += n;
            #[cfg(test)]
            observe(Effect::Reserve, true, account, 2 * longest);
            let (text, n) = Exact::reserve(account, Event::G3InputTableReserve, longest as usize)?;
            #[cfg(test)]
            observe(Effect::Reserve, false, account, 0);
            result.text = text;
            result.footprint += n;
            Ok(())
        })();
        if let Err(error) = allocated {
            result.release(account);
            return Err(error);
        }
        Ok(result)
    }
    pub(super) fn release(self, account: &mut Account) {
        let n = self.footprint;
        drop(self);
        account.release(n);
    }
    fn write<T>(account: &mut Account) -> Result<(), G3Error> {
        account.charge(
            Event::G3InputRecordWrite,
            Debit {
                work: 1,
                output: size_of::<T>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(())
    }
    fn push(&mut self, frame: Frame, account: &mut Account) -> Result<(), G3Error> {
        if !self.frames.has_room(1) {
            return Err(G3Error::EntranceInvariant);
        }
        #[cfg(test)]
        observe(Effect::Write, true, account, size_of::<Frame>() as u64);
        Self::write::<Frame>(account)?;
        self.frames.push(frame)?;
        #[cfg(test)]
        observe(Effect::Write, false, account, 0);
        Ok(())
    }
    fn pop(&mut self, account: &mut Account) -> Result<Frame, G3Error> {
        account.charge(
            Event::G3InputToken,
            Debit {
                work: 1,
                read: size_of::<Frame>() as u64,
                ..Debit::NONE
            },
        )?;
        // pop returns the single charged load; no prior last()/index reread.
        self.frames.pop().ok_or(G3Error::EntranceInvariant)
    }
    fn key(
        &mut self,
        cursor: &mut impl Cursor,
        scope: u32,
        account: &mut Account,
    ) -> Result<(), G3Error> {
        let text = cursor.key(account, &mut self.text)?;
        for i in 0..self.keys.len() {
            account.charge(
                Event::G3InputToken,
                Debit {
                    work: 1,
                    read: size_of::<Key>() as u64,
                    ..Debit::NONE
                },
            )?;
            let old = self.keys.as_slice()[i];
            if old.scope != scope {
                continue;
            }
            let n = u64::from(old.text.len) + u64::from(text.len);
            #[cfg(test)]
            observe(Effect::Compare, true, account, n);
            account.charge(
                Event::G3InputToken,
                Debit {
                    work: 1,
                    read: n,
                    compare: n,
                    ..Debit::NONE
                },
            )?;
            let slice = |s: Span| {
                &self.text.as_slice()[s.start as usize..s.start as usize + s.len as usize]
            };
            let duplicate = slice(old.text) == slice(text);
            #[cfg(test)]
            observe(Effect::Compare, false, account, 0);
            if duplicate {
                return Err(cursor.fault(InputFault::DuplicateKey));
            }
        }
        if !self.keys.has_room(1) {
            return Err(G3Error::EntranceInvariant);
        }
        Self::write::<Key>(account)?;
        self.keys.push(Key { scope, text })
    }
    fn value(
        &mut self,
        cursor: &mut impl Cursor,
        depth: u8,
        limits: &G3Limits,
        account: &mut Account,
    ) -> Result<(), G3Error> {
        if usize::from(depth) > crate::json::MAX_DEPTH {
            return Err(cursor.json());
        }
        cursor.ws();
        match cursor.peek() {
            Some(kind @ (b'{' | b'[')) => {
                account.charge_external(
                    Event::G3InputShape,
                    Debit::work(1),
                    &[(
                        ExternalBound::JsonNesting,
                        u64::from(depth) + 1,
                        limits.json_nesting,
                    )],
                )?;
                let scope = cursor.position() as u32;
                cursor.bump();
                self.push(
                    Frame {
                        kind,
                        state: 0,
                        depth,
                        scope,
                    },
                    account,
                )
            }
            Some(b'"') => cursor.string(account),
            Some(b'0'..=b'9') => cursor.uint(),
            Some(b't') => cursor.literal(b"true"),
            Some(b'f') => cursor.literal(b"false"),
            Some(b'n') => cursor.literal(b"null"),
            Some(b'-') => Err(cursor.fault(InputFault::WrongType)),
            _ => Err(cursor.json()),
        }
    }
}

pub(super) fn validate(
    cursor: &mut impl Cursor,
    workspace: &mut Workspace,
    limits: &G3Limits,
    account: &mut Account,
) -> Result<RawJsonSpan, G3Error> {
    // Reset only logical lengths of Copy tables; capacities stay reserved.
    // No record/text byte is read or copied by clear().
    account.charge(Event::G3InputRecordWrite, Debit::work(1))?;
    workspace.frames.clear();
    workspace.keys.clear();
    workspace.text.clear();
    cursor.ws();
    if cursor.peek() != Some(b'{') {
        return Err(cursor.fault(InputFault::WrongType));
    }
    let start = cursor.position();
    workspace.value(cursor, 2, limits, account)?;
    while workspace.frames.len() > 0 {
        let mut frame = workspace.pop(account)?;
        cursor.ws();
        let close = if frame.kind == b'{' { b'}' } else { b']' };
        if frame.state == 2 {
            match cursor.peek() {
                Some(b) if b == close => cursor.bump(),
                Some(b',') => {
                    cursor.bump();
                    frame.state = 1;
                    workspace.push(frame, account)?;
                }
                _ => return Err(cursor.json()),
            }
            continue;
        }
        if frame.state == 0 && cursor.peek() == Some(close) {
            cursor.bump();
            continue;
        }
        if frame.kind == b'{' {
            workspace.key(cursor, frame.scope, account)?;
            cursor.ws();
            if cursor.peek() != Some(b':') {
                return Err(cursor.json());
            }
            cursor.bump();
        }
        frame.state = 2;
        workspace.push(frame, account)?;
        workspace.value(cursor, frame.depth + 1, limits, account)?;
    }
    Ok(RawJsonSpan::new(
        start as u32,
        (cursor.position() - start) as u32,
    ))
}

// SOURCE: B0 test-only private workspace layout observation.
#[cfg(test)]
pub(super) fn b0_layouts() -> Vec<(&'static str, usize, usize)> {
    vec![
        (
            "metadata.Frame",
            std::mem::size_of::<Frame>(),
            std::mem::align_of::<Frame>(),
        ),
        (
            "metadata.Key",
            std::mem::size_of::<Key>(),
            std::mem::align_of::<Key>(),
        ),
        (
            "metadata.Workspace",
            std::mem::size_of::<Workspace>(),
            std::mem::align_of::<Workspace>(),
        ),
    ]
}
