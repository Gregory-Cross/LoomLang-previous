//! The G3 metered entrance (RESOURCE_ACCOUNT section 2): the exact capture bytes admitted under one
//! MG-COMP-1 account, decoded into exact-capacity arenas without calling the unmetered G2 decoder.
//!
//! Every read of a source byte, arena entry or index entry is charged before it happens. The
//! complete ledger, in order (n is the input length):
//! 1. `G3InputShape` (W 1) checks `G3Limits::input_bytes`;
//! 2. `G3InputCustody` reserves the borrowed capture as logical custody (W 2, A 2n, L n);
//! 3. `SourceAnchorHash` (B1a) reads and hashes it once (W 1, R n, H n);
//! 4. `G3InputScan` (W n, R n) pays one forward scan in which every byte is read exactly once: byte
//!    order marks (from the first three bytes, kept locally), NUL, CR, UTF-8 validity (an own
//!    state machine, no second pass), line count and the longest line; then `G3InputShape` (W 1)
//!    checks `G3Limits::line_bytes`;
//! 5. two decoder passes, each first paying `G3InputToken` (W n, R n): the decoder reads through a
//!    cursor that loads each byte exactly once when it arrives on it, so whitespace, newlines,
//!    escapes and the byte at which a syntax fault is found are all inside that segment;
//! 6. every key, record-family, tag and format-version recognition is a complete comparison of the
//!    raw bytes with one candidate, charged before it (`G3InputToken`: W 1, C both lengths);
//! 7. every opened object or array is checked against `G3Limits::json_nesting` (`G3InputShape`);
//! 8. after the counting pass, `G3InputShape` checks the table and declaration-record bounds and
//!    `G3InputTableReserve` reserves each of the 13 arenas at exactly its counted size;
//! 9. in the filling pass, each row write is `G3InputRecordWrite` (W 1, O its layout), each text copy
//!    reads each content byte once (`G3InputTextCopy`: W 1, R content bytes, O decoded; an escape's
//!    bytes are read once, so R is exact without escapes and an upper bound with them), a numeral's
//!    digit check
//!    rereads its copied text (`G3InputToken`: W 1, R digits), each name-index probe reads the index
//!    entry and the stored record (`G3InputNameProbe`: W 1, R 4 + record) and then compares complete
//!    keys (`G3InputNameCompare`: W 1, R stored text, C both keys), each declared-name probe is
//!    `G3InputNameProbe` (W 1, R 4, C 8) after the read of the inductive part record that names it
//!    (`G3InputNameProbe`: W 1, R the record layout), and each sorted insertion reads and rewrites
//!    every moved entry (`G3InputRecordWrite`: W 1 + m, R 4m, O 4 + 4m). A successful probe returns
//!    the index entry its `PROBE_READ` already loaded; no consumer reads it again.
//!
//! The grammar is G2's lean4export 3.1.0 grammar; the narrower spellings and the diagnostic
//! differences are listed in the package GAPS.md.

use std::cmp::Ordering;
use std::mem::size_of;

use master_graph_types::composition::{
    Account, AnchorKind, CompositionError, Debit, Event, ExternalBound, SourceAnchor,
};

use super::{Exact, G3Error, G3Limits, InputFault, Table};

/// The only format version this entrance admits.
pub const FORMAT_VERSION: &[u8] = b"3.1.0";

/// An exact range in the original immutable capture, not a children/text span.
/// Only the retained-source decoder constructs one; raw bytes are borrowed
/// through the owning RetainedSource, never through a foreign span argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawJsonSpan {
    start: u32,
    len: u32,
}
impl RawJsonSpan {
    pub(super) fn new(start: u32, len: u32) -> Self {
        Self { start, len }
    }
    pub fn start(self) -> u32 {
        self.start
    }
    pub fn len(self) -> u32 {
        self.len
    }
    pub fn is_empty(self) -> bool {
        self.len == 0
    }
}

/// A range of a children or text arena.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub len: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameRec {
    Anonymous,
    Str { pre: u32, text: Span },
    Num { pre: u32, value: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelRec {
    Zero,
    Succ(u32),
    Max(u32, u32),
    IMax(u32, u32),
    Param(u32),
}

/// Binder information, in G2's order: default, implicit, strict implicit, instance implicit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binder {
    Default,
    Implicit,
    StrictImplicit,
    InstImplicit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExprRec {
    BVar(u64),
    Sort(u32),
    Const {
        name: u32,
        levels: Span,
    },
    App {
        function: u32,
        argument: u32,
    },
    Lam {
        name: u32,
        binder_type: u32,
        body: u32,
        info: Binder,
    },
    Pi {
        name: u32,
        binder_type: u32,
        body: u32,
        info: Binder,
    },
    Let {
        name: u32,
        binder_type: u32,
        value: u32,
        body: u32,
        nondep: bool,
    },
    Proj {
        type_name: u32,
        field: u64,
        structure: u32,
    },
    MData {
        expr: u32,
        data: RawJsonSpan,
    },
    NatVal(Span),
    StrVal(Span),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hints {
    Opaque,
    Abbrev,
    Regular(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Safety {
    Safe,
    Unsafe,
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuotKind {
    Type,
    Ctor,
    Lift,
    Ind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRec {
    pub name: u32,
    pub level_params: Span,
    pub ty: u32,
    pub num_params: u64,
    pub num_indices: u64,
    pub all: Span,
    pub ctors: Span,
    pub num_nested: u64,
    pub is_rec: bool,
    pub is_unsafe: bool,
    pub is_reflexive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtorRec {
    pub name: u32,
    pub level_params: Span,
    pub ty: u32,
    pub induct: u32,
    pub cidx: u64,
    pub num_params: u64,
    pub num_fields: u64,
    pub is_unsafe: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleRec {
    pub ctor: u32,
    pub nfields: u64,
    pub rhs: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecRec {
    pub name: u32,
    pub level_params: Span,
    pub ty: u32,
    pub all: Span,
    pub num_params: u64,
    pub num_indices: u64,
    pub num_motives: u64,
    pub num_minors: u64,
    /// A span of the rule table.
    pub rules: Span,
    pub k: bool,
    pub is_unsafe: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclRec {
    Axiom {
        name: u32,
        level_params: Span,
        ty: u32,
        is_unsafe: bool,
    },
    Def {
        name: u32,
        level_params: Span,
        ty: u32,
        value: u32,
        hints: Hints,
        safety: Safety,
        all: Span,
    },
    Thm {
        name: u32,
        level_params: Span,
        ty: u32,
        value: u32,
        all: Span,
    },
    Opaque {
        name: u32,
        level_params: Span,
        ty: u32,
        value: u32,
        is_unsafe: bool,
        all: Span,
    },
    Quot {
        name: u32,
        level_params: Span,
        ty: u32,
        kind: QuotKind,
    },
    /// Spans of the type, constructor and recursor tables.
    Inductive {
        types: Span,
        ctors: Span,
        recs: Span,
    },
}

/// The header line's five strings, as text spans.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Meta {
    pub exporter_name: Span,
    pub exporter_version: Span,
    pub format_version: Span,
    pub lean_version: Span,
    pub lean_githash: Span,
}

/// Row counts of the counting pass; the filling pass reserves exactly these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counts {
    names: u64,
    levels: u64,
    exprs: u64,
    decls: u64,
    types: u64,
    ctors: u64,
    recs: u64,
    rules: u64,
    children: u64,
    text: u64,
    declared: u64,
}

/// The admitted capture: the exact bytes it binds, their anchor, and immutable decoded arenas. Only
/// [`admit`] builds one; its fields are private and it hands out read-only views.
#[derive(Debug)]
pub struct CheckedSource<'a> {
    bytes: &'a [u8],
    anchor: SourceAnchor,
    lines: u64,
    meta: Meta,
    names: Vec<NameRec>,
    levels: Vec<LevelRec>,
    exprs: Vec<ExprRec>,
    decls: Vec<DeclRec>,
    decl_lines: Vec<u32>,
    types: Vec<TypeRec>,
    ctors: Vec<CtorRec>,
    recs: Vec<RecRec>,
    rules: Vec<RuleRec>,
    children: Vec<u32>,
    text: Vec<u8>,
    /// Structured-name indices (never the anonymous name) sorted by `(parent, last segment)`.
    name_index: Vec<u32>,
    /// Declared constant names, sorted by index.
    declared: Vec<u32>,
    footprint: u64,
}

impl<'a> CheckedSource<'a> {
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub fn anchor(&self) -> SourceAnchor {
        self.anchor
    }

    pub fn lines(&self) -> u64 {
        self.lines
    }

    pub fn meta(&self) -> &Meta {
        &self.meta
    }

    pub fn names(&self) -> &[NameRec] {
        &self.names
    }

    pub fn levels(&self) -> &[LevelRec] {
        &self.levels
    }

    pub fn exprs(&self) -> &[ExprRec] {
        &self.exprs
    }

    pub fn decls(&self) -> &[DeclRec] {
        &self.decls
    }

    /// The 1-based line of each declaration record.
    pub fn decl_lines(&self) -> &[u32] {
        &self.decl_lines
    }

    pub fn types(&self) -> &[TypeRec] {
        &self.types
    }

    pub fn ctors(&self) -> &[CtorRec] {
        &self.ctors
    }

    pub fn recs(&self) -> &[RecRec] {
        &self.recs
    }

    pub fn rules(&self) -> &[RuleRec] {
        &self.rules
    }

    /// Every declared constant name, sorted by name index.
    pub fn declared(&self) -> &[u32] {
        &self.declared
    }

    pub fn children(&self, span: Span) -> &[u32] {
        &self.children[span.start as usize..(span.start + span.len) as usize]
    }

    pub fn text(&self, span: Span) -> &[u8] {
        &self.text[span.start as usize..(span.start + span.len) as usize]
    }

    /// The live bytes this source holds: the custody reservation and every arena.
    pub fn footprint(&self) -> u64 {
        self.footprint
    }

    /// Disposes of the arenas, then releases their live bytes and the custody reservation.
    pub fn release(self, account: &mut Account) {
        let footprint = self.footprint;
        drop(self);
        account.release(footprint);
    }

    /// The child name of `parent` with string segment `text`, by binary search over the sorted name
    /// index. Each probe is one `G3CensusResolve` read of the index entry and stored record
    /// (W 1, R 4 + record) and one `G3CensusResolve` complete-key comparison (W 1, R stored text,
    /// C both keys), each charged before it.
    pub fn find_str(
        &self,
        account: &mut Account,
        parent: u32,
        text: &[u8],
    ) -> Result<Option<u32>, G3Error> {
        let found = search(
            &self.names,
            &self.text,
            &self.name_index,
            (parent, Segment::Str(text)),
            Probe::Census,
            account,
        )?;
        Ok(found.ok().map(|(_, entry)| entry))
    }

    /// The structured name with these string segments, from the anonymous root.
    pub fn find_path(
        &self,
        account: &mut Account,
        segments: &[&[u8]],
    ) -> Result<Option<u32>, G3Error> {
        let mut name = 0;
        for segment in segments {
            match self.find_str(account, name, segment)? {
                Some(child) => name = child,
                None => return Ok(None),
            }
        }
        Ok(Some(name))
    }
}

/// Who pays for a name-index probe.
#[derive(Clone, Copy)]
enum Probe {
    /// The entrance's uniqueness check: `G3InputNameProbe` then `G3InputNameCompare`.
    Input,
    /// A census resolution: `G3CensusResolve` twice.
    Census,
}

/// The last segment of a name, as the name index orders it: strings before numbers, strings by
/// bytes, numbers by value.
#[derive(Clone, Copy)]
enum Segment<'b> {
    Str(&'b [u8]),
    Num(u64),
}

impl Segment<'_> {
    /// The bytes of a complete key: parent (4), kind (1), and the segment.
    fn key_bytes(&self) -> u64 {
        match self {
            Segment::Str(text) => 4 + 1 + text.len() as u64,
            Segment::Num(_) => 4 + 1 + 8,
        }
    }

    fn text_bytes(&self) -> u64 {
        match self {
            Segment::Str(text) => text.len() as u64,
            Segment::Num(_) => 0,
        }
    }
}

/// The key of a stored structured name. The anonymous name is never in the index.
fn stored_segment<'b>(names: &[NameRec], text: &'b [u8], index: u32) -> (u32, Segment<'b>) {
    match names[index as usize] {
        NameRec::Str { pre, text: span } => (
            pre,
            Segment::Str(&text[span.start as usize..(span.start + span.len) as usize]),
        ),
        NameRec::Num { pre, value } => (pre, Segment::Num(value)),
        NameRec::Anonymous => (u32::MAX, Segment::Num(u64::MAX)),
    }
}

fn order(left: (u32, Segment<'_>), right: (u32, Segment<'_>)) -> Ordering {
    left.0.cmp(&right.0).then(match (left.1, right.1) {
        (Segment::Str(a), Segment::Str(b)) => a.cmp(b),
        (Segment::Num(a), Segment::Num(b)) => a.cmp(&b),
        (Segment::Str(_), Segment::Num(_)) => Ordering::Less,
        (Segment::Num(_), Segment::Str(_)) => Ordering::Greater,
    })
}

/// The bytes one probe reads before its comparison: the index entry and the stored name record.
pub const PROBE_READ: u64 = 4 + size_of::<NameRec>() as u64;

/// A found key's position and the index entry the probe already read, or the insertion point.
fn search(
    names: &[NameRec],
    text: &[u8],
    index: &[u32],
    key: (u32, Segment<'_>),
    probe: Probe,
    account: &mut Account,
) -> Result<Result<(usize, u32), usize>, G3Error> {
    let (read_event, compare_event) = match probe {
        Probe::Input => (Event::G3InputNameProbe, Event::G3InputNameCompare),
        Probe::Census => (Event::G3CensusResolve, Event::G3CensusResolve),
    };
    let mut low = 0;
    let mut high = index.len();
    while low < high {
        let middle = low + (high - low) / 2;
        account.charge(
            read_event,
            Debit {
                work: 1,
                read: PROBE_READ,
                ..Debit::NONE
            },
        )?;
        let entry = index[middle];
        let (pre, segment) = stored_segment(names, text, entry);
        account.charge(
            compare_event,
            Debit {
                work: 1,
                read: segment.text_bytes(),
                compare: segment.key_bytes() + key.1.key_bytes(),
                ..Debit::NONE
            },
        )?;
        match order((pre, segment), key) {
            Ordering::Equal => return Ok(Ok((middle, entry))),
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
        }
    }
    Ok(Err(low))
}

/// Admits the exact capture bytes under `account`. On a refusal everything reserved here is
/// disposed of and released; the caller's bytes are never changed.
pub fn admit<'a>(
    bytes: &'a [u8],
    limits: &G3Limits,
    account: &mut Account,
) -> Result<CheckedSource<'a>, G3Error> {
    admit_mode(bytes, limits, account, false)
}

/// Lossless source retention only. This type cannot enter the CORE-1 semantic
/// census, reducer, memo, receipt or independent extraction checker.
pub fn admit_retained<'a>(
    bytes: &'a [u8],
    limits: &G3Limits,
    account: &mut Account,
) -> Result<super::retained::RetainedSource<'a>, G3Error> {
    admit_mode(bytes, limits, account, true)
        .map(|source| super::retained::RetainedSource::new(source, *limits))
}

fn admit_mode<'a>(
    bytes: &'a [u8],
    limits: &G3Limits,
    account: &mut Account,
    retain: bool,
) -> Result<CheckedSource<'a>, G3Error> {
    let size = bytes.len() as u64;
    account.charge_external(
        Event::G3InputShape,
        Debit::work(1),
        &[(ExternalBound::InputBytes, size, limits.input_bytes)],
    )?;
    if size > u64::from(u32::MAX) {
        return Err(input(0, InputFault::InputTooLarge));
    }
    account.reserve(Event::G3InputCustody, size)?;
    match admit_held(bytes, limits, account, retain) {
        Ok(mut source) => {
            source.footprint += size;
            Ok(source)
        }
        Err(error) => {
            account.release(size);
            Err(error)
        }
    }
}

fn composition(error: CompositionError) -> G3Error {
    match error {
        CompositionError::Resource(refusal) => G3Error::Resource(refusal),
        CompositionError::AllocationFailed { bytes } => G3Error::AllocationFailed { bytes },
        _ => G3Error::EntranceInvariant,
    }
}

fn input(line: u64, fault: InputFault) -> G3Error {
    G3Error::Input { line, fault }
}

/// The encoding scan: one forward pass in which every byte is read exactly once (W n, R n), with
/// UTF-8 validated by a state machine in the same pass. Faults are reported in G2's order: byte
/// order marks, NUL, CR, UTF-8, empty input, final newline, then the first empty line. Returns the
/// line count and the longest line, without its newline.
fn scan(bytes: &[u8], account: &mut Account) -> Result<(u64, u64), G3Error> {
    let size = bytes.len() as u64;
    account.charge(
        Event::G3InputScan,
        Debit {
            work: size,
            read: size,
            ..Debit::NONE
        },
    )?;
    let mut head = [0_u8; 3];
    let mut line = 1_u64;
    let mut start = 0_usize;
    let mut longest = 0_u64;
    let (mut nul, mut cr, mut empty, mut invalid) = (None, None, None, None);
    // UTF-8: the continuation bytes still needed, the admitted range of the next one, and the line
    // of the sequence's lead byte.
    let (mut need, mut lower, mut upper, mut lead_line) = (0_u8, 0x80_u8, 0xBF_u8, 1_u64);
    for (at, &byte) in bytes.iter().enumerate() {
        if at < head.len() {
            head[at] = byte;
        }
        if need > 0 {
            if (lower..=upper).contains(&byte) {
                need -= 1;
                lower = 0x80;
                upper = 0xBF;
                continue;
            }
            invalid.get_or_insert(lead_line);
            need = 0;
            lower = 0x80;
            upper = 0xBF;
        }
        match byte {
            0x00 => {
                nul.get_or_insert(line);
            }
            b'\r' => {
                cr.get_or_insert(line);
            }
            b'\n' => {
                if at == start {
                    empty.get_or_insert(line);
                }
                longest = longest.max((at - start) as u64);
                line += 1;
                start = at + 1;
            }
            0x01..=0x7F => {}
            0xC2..=0xDF => need = 1,
            0xE0 => (need, lower) = (2, 0xA0),
            0xE1..=0xEC | 0xEE..=0xEF => need = 2,
            0xED => (need, upper) = (2, 0x9F),
            0xF0 => (need, lower) = (3, 0x90),
            0xF1..=0xF3 => need = 3,
            0xF4 => (need, upper) = (3, 0x8F),
            _ => {
                invalid.get_or_insert(line);
            }
        }
        if need > 0 {
            lead_line = line;
        }
    }
    if need > 0 {
        invalid.get_or_insert(lead_line);
    }
    let length = bytes.len().min(head.len());
    let head = &head[..length];
    if head.starts_with(&[0xFF, 0xFE]) || head.starts_with(&[0xFE, 0xFF]) {
        return Err(input(0, InputFault::Utf16ByteOrderMark));
    }
    if head.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(input(0, InputFault::Utf8ByteOrderMark));
    }
    if let Some(line) = nul {
        return Err(input(line, InputFault::NulByte));
    }
    if let Some(line) = cr {
        return Err(input(line, InputFault::CarriageReturn));
    }
    if let Some(line) = invalid {
        return Err(input(line, InputFault::InvalidUtf8));
    }
    if bytes.is_empty() {
        return Err(input(0, InputFault::EmptyInput));
    }
    if start != bytes.len() {
        return Err(input(line, InputFault::MissingFinalNewline));
    }
    if let Some(line) = empty {
        return Err(input(line, InputFault::EmptyLine));
    }
    Ok((line - 1, longest))
}

fn admit_held<'a>(
    bytes: &'a [u8],
    limits: &G3Limits,
    account: &mut Account,
    retain: bool,
) -> Result<CheckedSource<'a>, G3Error> {
    let anchor =
        SourceAnchor::of(AnchorKind::ForeignExport, bytes, account).map_err(composition)?;
    let (lines, longest) = scan(bytes, account)?;
    account.charge_external(
        Event::G3InputShape,
        Debit::work(1),
        &[(ExternalBound::LineBytes, longest, limits.line_bytes)],
    )?;
    let mut workspace = if retain {
        Some(super::metadata::Workspace::reserve(
            longest, limits, account,
        )?)
    } else {
        None
    };
    let result = (|| {
        let mut counter = Decoder::new(bytes, limits, None, workspace.as_mut());
        counter.run(account)?;
        let counts = counter.counts;
        drop(counter);
        account.charge_external(
            Event::G3InputShape,
            Debit::work(1),
            &[
                (
                    ExternalBound::TableEntries,
                    counts.names.max(counts.levels).max(counts.exprs),
                    limits.table_entries,
                ),
                (
                    ExternalBound::Declarations,
                    counts.decls,
                    limits.declarations,
                ),
            ],
        )?;
        let mut arenas = Arenas::reserve(&counts, account)?;
        let mut filler = Decoder::new(bytes, limits, Some(&mut arenas), workspace.as_mut());
        let filled = filler.run(account);
        let meta = filler.meta;
        drop(filler);
        let footprint = arenas.footprint;
        if let Err(error) = filled {
            drop(arenas);
            account.release(footprint);
            return Err(error);
        }
        let complete = arenas.names.len() as u64 == counts.names
            && arenas.levels.len() as u64 == counts.levels
            && arenas.exprs.len() as u64 == counts.exprs
            && arenas.decls.len() as u64 == counts.decls
            && arenas.types.len() as u64 == counts.types
            && arenas.ctors.len() as u64 == counts.ctors
            && arenas.recs.len() as u64 == counts.recs
            && arenas.rules.len() as u64 == counts.rules
            && arenas.children.len() as u64 == counts.children
            && arenas.text.len() as u64 == counts.text
            && arenas.declared.len() as u64 == counts.declared;
        if !complete {
            drop(arenas);
            account.release(footprint);
            return Err(G3Error::EntranceInvariant);
        }
        Ok(CheckedSource {
            bytes,
            anchor,
            lines,
            meta,
            names: arenas.names.into_vec(),
            levels: arenas.levels.into_vec(),
            exprs: arenas.exprs.into_vec(),
            decls: arenas.decls.into_vec(),
            decl_lines: arenas.decl_lines.into_vec(),
            types: arenas.types.into_vec(),
            ctors: arenas.ctors.into_vec(),
            recs: arenas.recs.into_vec(),
            rules: arenas.rules.into_vec(),
            children: arenas.children.into_vec(),
            text: arenas.text.into_vec(),
            name_index: arenas.name_index.into_vec(),
            declared: arenas.declared.into_vec(),
            footprint,
        })
    })();
    if let Some(workspace) = workspace {
        workspace.release(account);
    }
    result
}

/// The exact-capacity arenas of the filling pass. The anonymous name and level zero are counted
/// rows; every other row comes from one input record.
#[derive(Debug, Default)]
struct Arenas {
    names: Exact<NameRec>,
    levels: Exact<LevelRec>,
    exprs: Exact<ExprRec>,
    decls: Exact<DeclRec>,
    decl_lines: Exact<u32>,
    types: Exact<TypeRec>,
    ctors: Exact<CtorRec>,
    recs: Exact<RecRec>,
    rules: Exact<RuleRec>,
    children: Exact<u32>,
    text: Exact<u8>,
    name_index: Exact<u32>,
    declared: Exact<u32>,
    footprint: u64,
}

impl Arenas {
    /// One `G3InputTableReserve` per arena, each at its counted size, into an owned bundle. On a
    /// refusal the bundle, holding every arena already granted, is disposed of before its live bytes
    /// are released (C146-2).
    fn reserve(counts: &Counts, account: &mut Account) -> Result<Arenas, G3Error> {
        let mut arenas = Arenas::default();
        match arenas.fill(counts, account) {
            Ok(()) => Ok(arenas),
            Err(error) => {
                let footprint = arenas.footprint;
                drop(arenas);
                account.release(footprint);
                Err(error)
            }
        }
    }

    fn fill(&mut self, counts: &Counts, account: &mut Account) -> Result<(), G3Error> {
        macro_rules! table {
            ($field:ident, $count:expr) => {{
                let (items, bytes) =
                    Exact::reserve(account, Event::G3InputTableReserve, $count as usize)?;
                self.$field = items;
                self.footprint += bytes;
            }};
        }
        table!(names, counts.names);
        table!(levels, counts.levels);
        table!(exprs, counts.exprs);
        table!(decls, counts.decls);
        table!(decl_lines, counts.decls);
        table!(types, counts.types);
        table!(ctors, counts.ctors);
        table!(recs, counts.recs);
        table!(rules, counts.rules);
        table!(children, counts.children);
        table!(text, counts.text);
        table!(name_index, counts.names - 1);
        table!(declared, counts.declared);
        Ok(())
    }
}

/// Pushes one row into an exact arena after pricing its write (W 1, O its layout).
fn push<T>(account: &mut Account, items: &mut Exact<T>, item: T) -> Result<(), G3Error> {
    if !items.has_room(1) {
        return Err(G3Error::EntranceInvariant);
    }
    account.charge(
        Event::G3InputRecordWrite,
        Debit {
            work: 1,
            output: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    items.push(item)
}

/// Inserts `value` at `position` of a sorted exact index, pricing the read and rewrite of every moved
/// entry and the new entry's write (`G3InputRecordWrite`: W 1 + m, R 4m, O 4 + 4m).
pub(super) fn insert_at(
    account: &mut Account,
    items: &mut Exact<u32>,
    position: usize,
    value: u32,
) -> Result<(), G3Error> {
    if !items.has_room(1) || position > items.len() {
        return Err(G3Error::EntranceInvariant);
    }
    let moved = (items.len() - position) as u64;
    account.charge(
        Event::G3InputRecordWrite,
        Debit {
            work: 1 + moved,
            read: 4 * moved,
            output: 4 * (1 + moved),
            ..Debit::NONE
        },
    )?;
    items.insert(position, value)
}

/// A key or string content, as positions in the input.
#[derive(Clone, Copy, Debug)]
struct Raw {
    start: usize,
    end: usize,
}

/// A decoded JSON string: its text-arena span (empty in the counting pass), decoded length, raw
/// content and whether it contained an escape.
#[derive(Clone, Copy, Debug)]
struct Text {
    span: Span,
    decoded: u64,
    raw: Raw,
    escaped: bool,
}

#[derive(Clone, Copy)]
enum Part {
    Type,
    Ctor,
    Rec,
    Rule,
}

/// Record families by their first key (G2's record kinds), in one table.
const FAMILY_KEYS: [&[u8]; 27] = [
    b"meta",
    b"in",
    b"str",
    b"num",
    b"il",
    b"succ",
    b"max",
    b"imax",
    b"param",
    b"ie",
    b"bvar",
    b"sort",
    b"const",
    b"app",
    b"lam",
    b"forallE",
    b"letE",
    b"proj",
    b"natVal",
    b"strVal",
    b"mdata",
    b"axiom",
    b"def",
    b"thm",
    b"opaque",
    b"quot",
    b"inductive",
];
const FAMILY_NAME: usize = 1;
const FAMILY_LEVEL: usize = 4;
const FAMILY_EXPR: usize = 9;
const FAMILY_DECL: usize = 21;

const NAME_KEYS: [&[u8]; 3] = [b"in", b"str", b"num"];
const LEVEL_KEYS: [&[u8]; 5] = [b"il", b"succ", b"max", b"imax", b"param"];
const EXPR_KEYS: [&[u8]; 12] = [
    b"ie", b"bvar", b"sort", b"const", b"app", b"lam", b"forallE", b"letE", b"proj", b"natVal",
    b"strVal", b"mdata",
];

/// The schema-directed decoder. Without arenas it is the counting pass: it reads and validates the
/// syntax of every line and counts rows. With arenas it is the filling pass: it also writes rows and
/// checks indices, references and uniqueness. Both passes read the input through `cur`, which holds
/// the byte at `pos` and is loaded exactly once when the cursor arrives there.
struct Decoder<'a, 'b> {
    bytes: &'a [u8],
    pos: usize,
    cur: Option<u8>,
    line: u64,
    line_start: usize,
    limits: &'b G3Limits,
    arenas: Option<&'b mut Arenas>,
    metadata: Option<&'b mut super::metadata::Workspace>,
    counts: Counts,
    meta: Meta,
}

impl<'a, 'b> Decoder<'a, 'b> {
    fn new(
        bytes: &'a [u8],
        limits: &'b G3Limits,
        arenas: Option<&'b mut Arenas>,
        metadata: Option<&'b mut super::metadata::Workspace>,
    ) -> Decoder<'a, 'b> {
        Decoder {
            bytes,
            pos: 0,
            cur: None,
            line: 1,
            line_start: 0,
            limits,
            arenas,
            metadata,
            counts: Counts {
                names: 1,
                levels: 1,
                ..Counts::default()
            },
            meta: Meta::default(),
        }
    }

    fn fault(&self, fault: InputFault) -> G3Error {
        input(self.line, fault)
    }

    fn json(&self) -> G3Error {
        self.fault(InputFault::Json {
            offset: (self.pos - self.line_start) as u64,
        })
    }

    /// The fault for a value of the wrong kind at the cursor: a wrong type when a JSON value starts
    /// there, otherwise a syntax fault. It inspects the already loaded byte only.
    fn mistyped(&self) -> G3Error {
        match self.cur {
            Some(b'"' | b'{' | b'[' | b't' | b'f' | b'n' | b'-' | b'0'..=b'9') => {
                self.fault(InputFault::WrongType)
            }
            _ => self.json(),
        }
    }

    fn filling(&self) -> bool {
        self.arenas.is_some()
    }

    /// Moves the cursor one byte and loads the next byte: the only read of the input.
    fn bump(&mut self) {
        self.pos += 1;
        self.cur = self.bytes.get(self.pos).copied();
    }

    /// One pass over the whole input, after its bulk read segment (`G3InputToken`: W n, R n).
    fn run(&mut self, account: &mut Account) -> Result<(), G3Error> {
        let size = self.bytes.len() as u64;
        account.charge(
            Event::G3InputToken,
            Debit {
                work: size,
                read: size,
                ..Debit::NONE
            },
        )?;
        if let Some(arenas) = self.arenas.as_deref_mut() {
            push(account, &mut arenas.names, NameRec::Anonymous)?;
            push(account, &mut arenas.levels, LevelRec::Zero)?;
        }
        self.cur = self.bytes.first().copied();
        while self.cur.is_some() {
            self.record(account)?;
            self.ws();
            if self.cur != Some(b'\n') {
                return Err(self.json());
            }
            self.bump();
            self.line += 1;
            self.line_start = self.pos;
        }
        Ok(())
    }

    // ---- tokens ------------------------------------------------------------------------------

    fn ws(&mut self) {
        while matches!(self.cur, Some(b' ' | b'\t')) {
            self.bump();
        }
    }

    /// Recognizes raw bytes against a candidate table: one complete comparison per candidate tried,
    /// each charged before it (`G3InputToken`: W 1, C both lengths).
    fn which(
        &self,
        account: &mut Account,
        raw: Raw,
        table: &[&[u8]],
    ) -> Result<Option<usize>, G3Error> {
        let text = &self.bytes[raw.start..raw.end];
        for (index, candidate) in table.iter().enumerate() {
            account.charge(
                Event::G3InputToken,
                Debit {
                    work: 1,
                    compare: (text.len() + candidate.len()) as u64,
                    ..Debit::NONE
                },
            )?;
            if text == *candidate {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    /// Opens an object or array at `depth`, checking `G3Limits::json_nesting` first.
    fn open(&mut self, account: &mut Account, bracket: u8, depth: u64) -> Result<(), G3Error> {
        account.charge_external(
            Event::G3InputShape,
            Debit::work(1),
            &[(ExternalBound::JsonNesting, depth, self.limits.json_nesting)],
        )?;
        self.ws();
        if self.cur != Some(bracket) {
            return Err(self.mistyped());
        }
        self.bump();
        Ok(())
    }

    /// A raw key and its colon. Keys of this format never need escapes; an escaped key is refused.
    fn raw_key(&mut self) -> Result<Raw, G3Error> {
        self.ws();
        if self.cur != Some(b'"') {
            return Err(self.json());
        }
        self.bump();
        let start = self.pos;
        loop {
            match self.cur {
                Some(b'"') => break,
                Some(b'\\') => return Err(self.fault(InputFault::EscapedKey)),
                Some(byte) if byte < 0x20 => return Err(self.json()),
                Some(_) => self.bump(),
                None => return Err(self.json()),
            }
        }
        let end = self.pos;
        self.bump();
        self.ws();
        if self.cur != Some(b':') {
            return Err(self.json());
        }
        self.bump();
        Ok(Raw { start, end })
    }

    /// The first key of an opened object, or `None` for `{}`.
    fn first_key(&mut self) -> Result<Option<Raw>, G3Error> {
        self.ws();
        if self.cur == Some(b'}') {
            self.bump();
            return Ok(None);
        }
        self.raw_key().map(Some)
    }

    /// After a member value: the next key, or `None` at the closing brace.
    fn next_key(&mut self) -> Result<Option<Raw>, G3Error> {
        self.ws();
        match self.cur {
            Some(b',') => {
                self.bump();
                self.raw_key().map(Some)
            }
            Some(b'}') => {
                self.bump();
                Ok(None)
            }
            _ => Err(self.json()),
        }
    }

    /// Before an array element: true for another element, false at the closing bracket.
    fn element(&mut self, first: bool) -> Result<bool, G3Error> {
        self.ws();
        match self.cur {
            Some(b']') => {
                self.bump();
                Ok(false)
            }
            Some(b',') if !first => {
                self.bump();
                Ok(true)
            }
            Some(_) if first => Ok(true),
            _ => Err(self.json()),
        }
    }

    fn uint(&mut self) -> Result<u64, G3Error> {
        self.ws();
        let first = match self.cur {
            Some(digit @ b'0'..=b'9') => digit,
            _ => return Err(self.mistyped()),
        };
        let mut value = u64::from(first - b'0');
        self.bump();
        while let Some(digit @ b'0'..=b'9') = self.cur {
            if first == b'0' {
                return Err(self.json());
            }
            value = value
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(digit - b'0')))
                .ok_or_else(|| self.json())?;
            self.bump();
        }
        if matches!(self.cur, Some(b'.' | b'e' | b'E')) {
            return Err(self.fault(InputFault::WrongType));
        }
        Ok(value)
    }

    /// Consumes `rest` exactly, one loaded byte at a time.
    fn literal(&mut self, rest: &[u8]) -> Result<(), G3Error> {
        for &expected in rest {
            if self.cur != Some(expected) {
                return Err(self.json());
            }
            self.bump();
        }
        Ok(())
    }

    fn boolean(&mut self) -> Result<bool, G3Error> {
        self.ws();
        match self.cur {
            Some(b't') => {
                self.bump();
                self.literal(b"rue")?;
                Ok(true)
            }
            Some(b'f') => {
                self.bump();
                self.literal(b"alse")?;
                Ok(false)
            }
            _ => Err(self.mistyped()),
        }
    }

    /// Four hexadecimal digits at the cursor.
    fn hex4(&mut self) -> Result<u32, G3Error> {
        let mut value = 0_u32;
        for _ in 0..4 {
            let digit = self
                .cur
                .and_then(|byte| (byte as char).to_digit(16))
                .ok_or_else(|| self.json())?;
            value = value * 16 + digit;
            self.bump();
        }
        Ok(value)
    }

    /// One escape at the cursor (a backslash), consumed through the cursor; returns its decoded
    /// UTF-8 length. Unknown escapes and unpaired surrogates refuse.
    fn escape(&mut self) -> Result<u64, G3Error> {
        self.bump();
        let code = self.cur.ok_or_else(|| self.json())?;
        if matches!(code, b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') {
            self.bump();
            return Ok(1);
        }
        if code != b'u' {
            return Err(self.json());
        }
        self.bump();
        let first = self.hex4()?;
        let point = if (0xD800..0xDC00).contains(&first) {
            if self.cur != Some(b'\\') {
                return Err(self.json());
            }
            self.bump();
            if self.cur != Some(b'u') {
                return Err(self.json());
            }
            self.bump();
            let second = self.hex4()?;
            if !(0xDC00..0xE000).contains(&second) {
                return Err(self.json());
            }
            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
        } else if (0xDC00..0xE000).contains(&first) {
            return Err(self.json());
        } else {
            first
        };
        let character = char::from_u32(point).ok_or_else(|| self.json())?;
        Ok(character.len_utf8() as u64)
    }

    /// Reads one JSON string through the cursor. With `copy`, the counting pass adds its decoded
    /// length to the text count, and the filling pass loads each raw content byte once and writes
    /// the decoded bytes into the text arena (`G3InputTextCopy`: W 1, R raw content, O decoded).
    fn string(&mut self, account: &mut Account, copy: bool) -> Result<Text, G3Error> {
        self.ws();
        if self.cur != Some(b'"') {
            return Err(self.mistyped());
        }
        self.bump();
        let start = self.pos;
        let mut decoded = 0_u64;
        let mut escaped = false;
        loop {
            match self.cur {
                Some(b'"') => break,
                Some(b'\\') => {
                    escaped = true;
                    decoded += self.escape()?;
                }
                Some(byte) if byte < 0x20 => return Err(self.json()),
                Some(_) => {
                    decoded += 1;
                    self.bump();
                }
                None => return Err(self.json()),
            }
        }
        let end = self.pos;
        self.bump();
        let raw = Raw { start, end };
        let mut text = Text {
            span: Span::default(),
            decoded,
            raw,
            escaped,
        };
        if !copy {
            return Ok(text);
        }
        let Some(arenas) = self.arenas.as_deref_mut() else {
            self.counts.text += decoded;
            return Ok(text);
        };
        if !arenas.text.has_room(decoded as usize) {
            return Err(G3Error::EntranceInvariant);
        }
        account.charge(
            Event::G3InputTextCopy,
            Debit {
                work: 1,
                read: (end - start) as u64,
                output: decoded,
                ..Debit::NONE
            },
        )?;
        let first = arenas.text.len() as u32;
        let mut at = start;
        while at < end {
            // Each content byte is loaded once: an ordinary byte is copied from that load, and an
            // escape's following bytes are read once by `decode_escape`.
            let byte = self.bytes[at];
            if byte == b'\\' {
                let (bytes, length, next) =
                    decode_escape(self.bytes, at).ok_or(G3Error::EntranceInvariant)?;
                arenas.text.extend(&bytes[..length])?;
                at = next;
            } else {
                arenas.text.extend(&[byte])?;
                at += 1;
            }
        }
        text.span = Span {
            start: first,
            len: decoded as u32,
        };
        Ok(text)
    }

    /// A tag string, recognized by complete comparison of its raw content with each candidate. An
    /// escaped spelling is not a tag of this format.
    fn tag(&mut self, account: &mut Account, table: &[&[u8]]) -> Result<Option<usize>, G3Error> {
        let text = self.string(account, false)?;
        if text.escaped {
            return Ok(None);
        }
        self.which(account, text.raw, table)
    }

    /// An array of unsigned integers, each a backward reference into `table`. The counting pass
    /// counts its elements; the filling pass writes each one into the children arena.
    fn uints(&mut self, account: &mut Account, depth: u64, table: Table) -> Result<Span, G3Error> {
        self.open(account, b'[', depth)?;
        let first_child = self
            .arenas
            .as_deref()
            .map_or(0, |arenas| arenas.children.len() as u32);
        let mut count = 0_u32;
        let mut first = true;
        while self.element(first)? {
            first = false;
            let raw = self.uint()?;
            let value = self.reference(table, raw)?;
            count += 1;
            match self.arenas.as_deref_mut() {
                Some(arenas) => push(account, &mut arenas.children, value)?,
                None => self.counts.children += 1,
            }
        }
        Ok(Span {
            start: first_child,
            len: count,
        })
    }

    /// A pair of level references `[a, b]`.
    fn level_pair(&mut self, account: &mut Account, depth: u64) -> Result<(u32, u32), G3Error> {
        self.open(account, b'[', depth)?;
        let mut values = [0_u32; 2];
        for (position, value) in values.iter_mut().enumerate() {
            if !self.element(position == 0)? {
                return Err(self.fault(InputFault::WrongType));
            }
            let raw = self.uint()?;
            *value = self.reference(Table::Level, raw)?;
        }
        if self.element(false)? {
            return Err(self.fault(InputFault::WrongType));
        }
        Ok((values[0], values[1]))
    }

    // ---- tables ------------------------------------------------------------------------------

    fn table_len(&self, table: Table) -> u64 {
        match self.arenas.as_deref() {
            Some(arenas) => match table {
                Table::Name => arenas.names.len() as u64,
                Table::Level => arenas.levels.len() as u64,
                Table::Expr => arenas.exprs.len() as u64,
            },
            None => match table {
                Table::Name => self.counts.names,
                Table::Level => self.counts.levels,
                Table::Expr => self.counts.exprs,
            },
        }
    }

    /// A backward reference into `table` (checked only in the filling pass).
    fn reference(&self, table: Table, value: u64) -> Result<u32, G3Error> {
        if self.filling() && value >= self.table_len(table) {
            return Err(self.fault(InputFault::DanglingReference {
                table,
                index: value,
            }));
        }
        u32::try_from(value).map_err(|_| self.fault(InputFault::IndexTooLarge { table, value }))
    }

    /// The defining index of a new table row: consecutive (checked in the filling pass), and within
    /// the `u32` index space.
    fn define(&self, table: Table, value: u64) -> Result<u32, G3Error> {
        let next = self.table_len(table);
        if self.filling() && value != next {
            return Err(self.fault(InputFault::NonConsecutiveIndex {
                table,
                expected: next,
                found: value,
            }));
        }
        u32::try_from(value).map_err(|_| self.fault(InputFault::IndexTooLarge { table, value }))
    }

    fn name_ref(&mut self) -> Result<u32, G3Error> {
        let raw = self.uint()?;
        self.reference(Table::Name, raw)
    }

    fn level_ref(&mut self) -> Result<u32, G3Error> {
        let raw = self.uint()?;
        self.reference(Table::Level, raw)
    }

    fn expr_ref(&mut self) -> Result<u32, G3Error> {
        let raw = self.uint()?;
        self.reference(Table::Expr, raw)
    }

    // ---- objects -----------------------------------------------------------------------------

    /// Records `bit` in a seen-key mask; a repeated key is refused.
    fn see(&self, seen: &mut u32, bit: u32) -> Result<(), G3Error> {
        if *seen & bit != 0 {
            return Err(self.fault(InputFault::DuplicateKey));
        }
        *seen |= bit;
        Ok(())
    }

    /// An object whose keys are exactly `keys` (bit i for key i), in any order. `value` reads the
    /// member of key i.
    fn fields(
        &mut self,
        account: &mut Account,
        depth: u64,
        keys: &[&[u8]],
        mut value: impl FnMut(&mut Self, &mut Account, usize) -> Result<(), G3Error>,
    ) -> Result<(), G3Error> {
        self.open(account, b'{', depth)?;
        let mut seen = 0_u32;
        let mut next = self.first_key()?;
        while let Some(key) = next {
            let position = self
                .which(account, key, keys)?
                .ok_or_else(|| self.fault(InputFault::UnexpectedKeys))?;
            self.see(&mut seen, 1 << position)?;
            value(self, account, position)?;
            next = self.next_key()?;
        }
        if seen != (1 << keys.len()) - 1 {
            return Err(self.fault(InputFault::UnexpectedKeys));
        }
        Ok(())
    }

    /// Closes a record object after its last member.
    fn end_record(&mut self) -> Result<(), G3Error> {
        match self.next_key()? {
            None => Ok(()),
            Some(_) => Err(self.fault(InputFault::UnexpectedKeys)),
        }
    }

    // ---- records -----------------------------------------------------------------------------

    /// One line's record. The first key selects the record family; each family then admits its
    /// members in any order.
    fn record(&mut self, account: &mut Account) -> Result<(), G3Error> {
        self.open(account, b'{', 1)?;
        let Some(key) = self.first_key()? else {
            return Err(self.fault(if self.line == 1 {
                InputFault::MissingMeta
            } else {
                InputFault::UnknownRecord
            }));
        };
        let family = self.which(account, key, &FAMILY_KEYS)?;
        if self.line == 1 {
            if family != Some(0) {
                return Err(self.fault(InputFault::MissingMeta));
            }
            self.meta_record(account)?;
            return self.end_record();
        }
        match family {
            Some(0) => Err(self.fault(InputFault::UnexpectedMeta)),
            Some(index) if index < FAMILY_LEVEL => self.name_record(account, index - FAMILY_NAME),
            Some(index) if index < FAMILY_EXPR => self.level_record(account, index - FAMILY_LEVEL),
            Some(index) if index < FAMILY_DECL => self.expr_record(account, index - FAMILY_EXPR),
            Some(index) => self.decl_record(account, index - FAMILY_DECL),
            None => Err(self.fault(InputFault::UnknownRecord)),
        }
    }

    fn meta_record(&mut self, account: &mut Account) -> Result<(), G3Error> {
        const KEYS: [&[u8]; 3] = [b"exporter", b"format", b"lean"];
        self.fields(account, 2, &KEYS, |this, account, key| {
            match key {
                0 => {
                    let [name, version] = this.string_pair(account, [b"name", b"version"])?;
                    this.meta.exporter_name = name;
                    this.meta.exporter_version = version;
                }
                1 => {
                    let mut version = Span::default();
                    this.fields(account, 3, &[b"version"], |this, account, _| {
                        let text = this.string(account, true)?;
                        let supported = !text.escaped
                            && this.which(account, text.raw, &[FORMAT_VERSION])?.is_some();
                        if !supported {
                            return Err(this.fault(InputFault::UnsupportedFormatVersion));
                        }
                        version = text.span;
                        Ok(())
                    })?;
                    this.meta.format_version = version;
                }
                _ => {
                    let [githash, version] = this.string_pair(account, [b"githash", b"version"])?;
                    this.meta.lean_githash = githash;
                    this.meta.lean_version = version;
                }
            }
            Ok(())
        })
    }

    /// An object of exactly two copied string members.
    fn string_pair(
        &mut self,
        account: &mut Account,
        keys: [&[u8]; 2],
    ) -> Result<[Span; 2], G3Error> {
        let mut spans = [Span::default(); 2];
        self.fields(account, 3, &keys, |this, account, key| {
            spans[key] = this.string(account, true)?.span;
            Ok(())
        })?;
        Ok(spans)
    }

    /// A name record; `first` is the `NAME_KEYS` position of its first key.
    fn name_record(&mut self, account: &mut Account, first: usize) -> Result<(), G3Error> {
        let mut seen = 0;
        let mut index = 0_u64;
        let mut node = NameRec::Anonymous;
        let mut key = Some(first);
        loop {
            match key {
                Some(0) => {
                    self.see(&mut seen, 1)?;
                    index = self.uint()?;
                }
                Some(1) => {
                    self.see(&mut seen, 2)?;
                    let (mut pre, mut text) = (0, Span::default());
                    self.fields(account, 2, &[b"pre", b"str"], |this, account, key| {
                        match key {
                            0 => pre = this.name_ref()?,
                            _ => text = this.string(account, true)?.span,
                        }
                        Ok(())
                    })?;
                    node = NameRec::Str { pre, text };
                }
                Some(2) => {
                    self.see(&mut seen, 4)?;
                    let (mut pre, mut value) = (0, 0);
                    self.fields(account, 2, &[b"i", b"pre"], |this, _, key| {
                        match key {
                            0 => value = this.uint()?,
                            _ => pre = this.name_ref()?,
                        }
                        Ok(())
                    })?;
                    node = NameRec::Num { pre, value };
                }
                _ => return Err(self.fault(InputFault::UnexpectedKeys)),
            }
            let Some(raw) = self.next_key()? else {
                break;
            };
            key = self.which(account, raw, &NAME_KEYS)?;
        }
        if seen != 3 && seen != 5 {
            return Err(self.fault(InputFault::UnexpectedKeys));
        }
        let index = self.define(Table::Name, index)?;
        let line = self.line;
        let Some(arenas) = self.arenas.as_deref_mut() else {
            self.counts.names += 1;
            return Ok(());
        };
        let (pre, segment) = match node {
            NameRec::Str { pre, text } => {
                let text =
                    &arenas.text.as_slice()[text.start as usize..(text.start + text.len) as usize];
                (pre, Segment::Str(text))
            }
            NameRec::Num { pre, value } => (pre, Segment::Num(value)),
            NameRec::Anonymous => return Err(G3Error::EntranceInvariant),
        };
        let found = search(
            arenas.names.as_slice(),
            arenas.text.as_slice(),
            arenas.name_index.as_slice(),
            (pre, segment),
            Probe::Input,
            account,
        )?;
        let position = match found {
            Ok((_, first)) => return Err(input(line, InputFault::DuplicateName { first })),
            Err(position) => position,
        };
        push(account, &mut arenas.names, node)?;
        insert_at(account, &mut arenas.name_index, position, index)
    }

    /// A level record; `first` is the `LEVEL_KEYS` position of its first key.
    fn level_record(&mut self, account: &mut Account, first: usize) -> Result<(), G3Error> {
        let mut seen = 0_u32;
        let mut index = 0_u64;
        let mut node = LevelRec::Zero;
        let mut key = Some(first);
        loop {
            match key {
                Some(0) => {
                    self.see(&mut seen, 1)?;
                    index = self.uint()?;
                }
                Some(1) => {
                    self.see(&mut seen, 2)?;
                    node = LevelRec::Succ(self.level_ref()?);
                }
                Some(2) => {
                    self.see(&mut seen, 4)?;
                    let (a, b) = self.level_pair(account, 2)?;
                    node = LevelRec::Max(a, b);
                }
                Some(3) => {
                    self.see(&mut seen, 8)?;
                    let (a, b) = self.level_pair(account, 2)?;
                    node = LevelRec::IMax(a, b);
                }
                Some(4) => {
                    self.see(&mut seen, 16)?;
                    node = LevelRec::Param(self.name_ref()?);
                }
                _ => return Err(self.fault(InputFault::UnexpectedKeys)),
            }
            let Some(raw) = self.next_key()? else {
                break;
            };
            key = self.which(account, raw, &LEVEL_KEYS)?;
        }
        if seen & 1 == 0 || (seen & !1).count_ones() != 1 {
            return Err(self.fault(InputFault::UnexpectedKeys));
        }
        self.define(Table::Level, index)?;
        match self.arenas.as_deref_mut() {
            Some(arenas) => push(account, &mut arenas.levels, node),
            None => {
                self.counts.levels += 1;
                Ok(())
            }
        }
    }

    fn binder_info(&mut self, account: &mut Account) -> Result<Binder, G3Error> {
        const TAGS: [&[u8]; 4] = [b"default", b"implicit", b"strictImplicit", b"instImplicit"];
        match self.tag(account, &TAGS)? {
            Some(0) => Ok(Binder::Default),
            Some(1) => Ok(Binder::Implicit),
            Some(2) => Ok(Binder::StrictImplicit),
            Some(3) => Ok(Binder::InstImplicit),
            _ => Err(self.fault(InputFault::UnknownTag)),
        }
    }

    /// A binder body `{binderInfo, body, name, type}`.
    fn binder(&mut self, account: &mut Account) -> Result<(u32, u32, u32, Binder), G3Error> {
        let (mut name, mut binder_type, mut body, mut info) = (0, 0, 0, Binder::Default);
        const KEYS: [&[u8]; 4] = [b"binderInfo", b"body", b"name", b"type"];
        self.fields(account, 2, &KEYS, |this, account, key| {
            match key {
                0 => info = this.binder_info(account)?,
                1 => body = this.expr_ref()?,
                2 => name = this.name_ref()?,
                _ => binder_type = this.expr_ref()?,
            }
            Ok(())
        })?;
        Ok((name, binder_type, body, info))
    }

    /// An expression record; `first` is the `EXPR_KEYS` position of its first key. A repeated key
    /// is a duplicate key; a second, different kind is not one record (G2's classification).
    fn expr_record(&mut self, account: &mut Account, first: usize) -> Result<(), G3Error> {
        let mut seen_index = false;
        let mut index = 0_u64;
        let mut node: Option<(usize, ExprRec)> = None;
        let mut key = Some(first);
        loop {
            match key {
                Some(0) => {
                    if seen_index {
                        return Err(self.fault(InputFault::DuplicateKey));
                    }
                    seen_index = true;
                    index = self.uint()?;
                }
                Some(kind) => match node {
                    Some((existing, _)) if existing == kind => {
                        return Err(self.fault(InputFault::DuplicateKey));
                    }
                    Some(_) => return Err(self.fault(InputFault::UnknownRecord)),
                    None => node = Some((kind, self.expr_body(account, kind)?)),
                },
                None => return Err(self.fault(InputFault::UnknownTag)),
            }
            let Some(raw) = self.next_key()? else {
                break;
            };
            key = self.which(account, raw, &EXPR_KEYS)?;
        }
        let (true, Some((_, node))) = (seen_index, node) else {
            return Err(self.fault(InputFault::UnknownRecord));
        };
        self.define(Table::Expr, index)?;
        match self.arenas.as_deref_mut() {
            Some(arenas) => push(account, &mut arenas.exprs, node),
            None => {
                self.counts.exprs += 1;
                Ok(())
            }
        }
    }

    /// The body of an expression of `EXPR_KEYS` kind `kind` (1 to 11).
    fn expr_body(&mut self, account: &mut Account, kind: usize) -> Result<ExprRec, G3Error> {
        match kind {
            1 => Ok(ExprRec::BVar(self.uint()?)),
            2 => Ok(ExprRec::Sort(self.level_ref()?)),
            3 => {
                let (mut name, mut levels) = (0, Span::default());
                self.fields(account, 2, &[b"name", b"us"], |this, account, key| {
                    match key {
                        0 => name = this.name_ref()?,
                        _ => levels = this.uints(account, 3, Table::Level)?,
                    }
                    Ok(())
                })?;
                Ok(ExprRec::Const { name, levels })
            }
            4 => {
                let (mut function, mut argument) = (0, 0);
                self.fields(account, 2, &[b"arg", b"fn"], |this, _, key| {
                    match key {
                        0 => argument = this.expr_ref()?,
                        _ => function = this.expr_ref()?,
                    }
                    Ok(())
                })?;
                Ok(ExprRec::App { function, argument })
            }
            5 => {
                let (name, binder_type, body, info) = self.binder(account)?;
                Ok(ExprRec::Lam {
                    name,
                    binder_type,
                    body,
                    info,
                })
            }
            6 => {
                let (name, binder_type, body, info) = self.binder(account)?;
                Ok(ExprRec::Pi {
                    name,
                    binder_type,
                    body,
                    info,
                })
            }
            7 => {
                let (mut name, mut binder_type, mut value, mut body, mut nondep) =
                    (0, 0, 0, 0, false);
                const KEYS: [&[u8]; 5] = [b"body", b"name", b"nondep", b"type", b"value"];
                self.fields(account, 2, &KEYS, |this, _, key| {
                    match key {
                        0 => body = this.expr_ref()?,
                        1 => name = this.name_ref()?,
                        2 => nondep = this.boolean()?,
                        3 => binder_type = this.expr_ref()?,
                        _ => value = this.expr_ref()?,
                    }
                    Ok(())
                })?;
                Ok(ExprRec::Let {
                    name,
                    binder_type,
                    value,
                    body,
                    nondep,
                })
            }
            8 => {
                let (mut field, mut structure, mut type_name) = (0, 0, 0);
                const KEYS: [&[u8]; 3] = [b"idx", b"struct", b"typeName"];
                self.fields(account, 2, &KEYS, |this, _, key| {
                    match key {
                        0 => field = this.uint()?,
                        1 => structure = this.expr_ref()?,
                        _ => type_name = this.name_ref()?,
                    }
                    Ok(())
                })?;
                Ok(ExprRec::Proj {
                    type_name,
                    field,
                    structure,
                })
            }
            9 => {
                let text = self.string(account, true)?;
                if text.decoded == 0 {
                    return Err(self.fault(InputFault::InvalidNatLiteral));
                }
                if let Some(arenas) = self.arenas.as_deref() {
                    account.charge(
                        Event::G3InputToken,
                        Debit {
                            work: 1,
                            read: text.decoded,
                            ..Debit::NONE
                        },
                    )?;
                    let digits = &arenas.text.as_slice()
                        [text.span.start as usize..(text.span.start + text.span.len) as usize];
                    if !digits.iter().all(u8::is_ascii_digit) {
                        return Err(self.fault(InputFault::InvalidNatLiteral));
                    }
                }
                Ok(ExprRec::NatVal(text.span))
            }
            10 => Ok(ExprRec::StrVal(self.string(account, true)?.span)),
            11 => {
                if self.metadata.is_none() {
                    return Err(self.fault(InputFault::UnsupportedExpression));
                }
                let (mut expr, mut data) = (0, RawJsonSpan::new(0, 0));
                self.fields(account, 2, &[b"data", b"expr"], |this, account, key| {
                    if key == 0 {
                        data = this.metadata_object(account)?;
                    } else {
                        expr = this.expr_ref()?;
                    }
                    Ok(())
                })?;
                Ok(ExprRec::MData { expr, data })
            }
            _ => Err(self.fault(InputFault::UnsupportedExpression)),
        }
    }

    fn metadata_object(&mut self, account: &mut Account) -> Result<RawJsonSpan, G3Error> {
        let workspace = self.metadata.take().ok_or(G3Error::EntranceInvariant)?;
        let limits = *self.limits;
        let result =
            super::metadata::validate(&mut MetadataCursor(self), workspace, &limits, account);
        self.metadata = Some(workspace);
        result
    }

    /// A declaration record of kind `kind` (axiom, def, thm, opaque, quot, inductive).
    fn decl_record(&mut self, account: &mut Account, kind: usize) -> Result<(), G3Error> {
        let record = match kind {
            5 => self.inductive(account)?,
            _ => self.plain_decl(account, kind)?,
        };
        self.end_record()?;
        let line = self.line;
        let Some(arenas) = self.arenas.as_deref_mut() else {
            self.counts.decls += 1;
            if !matches!(record, DeclRec::Inductive { .. }) {
                self.counts.declared += 1;
            }
            return Ok(());
        };
        match record {
            DeclRec::Inductive { types, ctors, recs } => {
                for position in types.start..types.start + types.len {
                    part_read(account, size_of::<TypeRec>())?;
                    let name = arenas.types.as_slice()[position as usize].name;
                    declare(account, arenas, name, line)?;
                }
                for position in ctors.start..ctors.start + ctors.len {
                    part_read(account, size_of::<CtorRec>())?;
                    let name = arenas.ctors.as_slice()[position as usize].name;
                    declare(account, arenas, name, line)?;
                }
                for position in recs.start..recs.start + recs.len {
                    part_read(account, size_of::<RecRec>())?;
                    let name = arenas.recs.as_slice()[position as usize].name;
                    declare(account, arenas, name, line)?;
                }
            }
            DeclRec::Axiom { name, .. }
            | DeclRec::Def { name, .. }
            | DeclRec::Thm { name, .. }
            | DeclRec::Opaque { name, .. }
            | DeclRec::Quot { name, .. } => declare(account, arenas, name, line)?,
        }
        push(account, &mut arenas.decls, record)?;
        push(account, &mut arenas.decl_lines, line as u32)
    }

    fn hints(&mut self, account: &mut Account) -> Result<Hints, G3Error> {
        self.ws();
        if self.cur == Some(b'{') {
            let mut value = 0;
            self.fields(account, 3, &[b"regular"], |this, _, _| {
                value = this.uint()?;
                Ok(())
            })?;
            return Ok(Hints::Regular(value));
        }
        match self.tag(account, &[b"opaque", b"abbrev"])? {
            Some(0) => Ok(Hints::Opaque),
            Some(1) => Ok(Hints::Abbrev),
            _ => Err(self.fault(InputFault::UnknownTag)),
        }
    }

    /// An axiom, def, thm, opaque or quot body, with G2's exact key sets.
    fn plain_decl(&mut self, account: &mut Account, kind: usize) -> Result<DeclRec, G3Error> {
        let keys: &[&[u8]] = match kind {
            0 => &[b"isUnsafe", b"levelParams", b"name", b"type"],
            1 => &[
                b"all",
                b"hints",
                b"levelParams",
                b"name",
                b"safety",
                b"type",
                b"value",
            ],
            2 => &[b"all", b"levelParams", b"name", b"type", b"value"],
            3 => &[
                b"all",
                b"isUnsafe",
                b"levelParams",
                b"name",
                b"type",
                b"value",
            ],
            _ => &[b"kind", b"levelParams", b"name", b"type"],
        };
        let (mut name, mut level_params, mut ty, mut value, mut all) =
            (0, Span::default(), 0, 0, Span::default());
        let (mut is_unsafe, mut hints, mut safety, mut quot) =
            (false, Hints::Opaque, Safety::Safe, QuotKind::Type);
        self.fields(account, 2, keys, |this, account, key| {
            match keys[key] {
                b"name" => name = this.name_ref()?,
                b"levelParams" => level_params = this.uints(account, 3, Table::Name)?,
                b"type" => ty = this.expr_ref()?,
                b"value" => value = this.expr_ref()?,
                b"all" => all = this.uints(account, 3, Table::Name)?,
                b"isUnsafe" => is_unsafe = this.boolean()?,
                b"hints" => hints = this.hints(account)?,
                b"safety" => {
                    safety = match this.tag(account, &[b"safe", b"unsafe", b"partial"])? {
                        Some(0) => Safety::Safe,
                        Some(1) => Safety::Unsafe,
                        Some(2) => Safety::Partial,
                        _ => return Err(this.fault(InputFault::UnknownTag)),
                    }
                }
                _ => {
                    quot = match this.tag(account, &[b"type", b"ctor", b"lift", b"ind"])? {
                        Some(0) => QuotKind::Type,
                        Some(1) => QuotKind::Ctor,
                        Some(2) => QuotKind::Lift,
                        Some(3) => QuotKind::Ind,
                        _ => return Err(this.fault(InputFault::UnknownTag)),
                    }
                }
            }
            Ok(())
        })?;
        Ok(match kind {
            0 => DeclRec::Axiom {
                name,
                level_params,
                ty,
                is_unsafe,
            },
            1 => DeclRec::Def {
                name,
                level_params,
                ty,
                value,
                hints,
                safety,
                all,
            },
            2 => DeclRec::Thm {
                name,
                level_params,
                ty,
                value,
                all,
            },
            3 => DeclRec::Opaque {
                name,
                level_params,
                ty,
                value,
                is_unsafe,
                all,
            },
            _ => DeclRec::Quot {
                name,
                level_params,
                ty,
                kind: quot,
            },
        })
    }

    fn inductive(&mut self, account: &mut Account) -> Result<DeclRec, G3Error> {
        let (mut types, mut ctors, mut recs) = (Span::default(), Span::default(), Span::default());
        self.fields(
            account,
            2,
            &[b"ctors", b"recs", b"types"],
            |this, account, key| {
                match key {
                    0 => ctors = this.objects(account, Part::Ctor, 3)?,
                    1 => recs = this.objects(account, Part::Rec, 3)?,
                    _ => types = this.objects(account, Part::Type, 3)?,
                }
                Ok(())
            },
        )?;
        Ok(DeclRec::Inductive { types, ctors, recs })
    }

    /// One array (at `depth`) of block objects; returns their span in the part's table.
    fn objects(&mut self, account: &mut Account, part: Part, depth: u64) -> Result<Span, G3Error> {
        self.open(account, b'[', depth)?;
        let start = match self.arenas.as_deref() {
            Some(arenas) => match part {
                Part::Type => arenas.types.len(),
                Part::Ctor => arenas.ctors.len(),
                Part::Rec => arenas.recs.len(),
                Part::Rule => arenas.rules.len(),
            },
            None => 0,
        } as u32;
        let mut count = 0_u32;
        let mut first = true;
        while self.element(first)? {
            first = false;
            count += 1;
            match part {
                Part::Type => self.type_object(account, depth + 1)?,
                Part::Ctor => self.ctor_object(account, depth + 1)?,
                Part::Rec => self.rec_object(account, depth + 1)?,
                Part::Rule => self.rule_object(account, depth + 1)?,
            }
            if !self.filling() {
                match part {
                    Part::Type => self.counts.types += 1,
                    Part::Ctor => self.counts.ctors += 1,
                    Part::Rec => self.counts.recs += 1,
                    Part::Rule => self.counts.rules += 1,
                }
                if !matches!(part, Part::Rule) {
                    self.counts.declared += 1;
                }
            }
        }
        Ok(Span { start, len: count })
    }

    fn type_object(&mut self, account: &mut Account, depth: u64) -> Result<(), G3Error> {
        let mut row = TypeRec {
            name: 0,
            level_params: Span::default(),
            ty: 0,
            num_params: 0,
            num_indices: 0,
            all: Span::default(),
            ctors: Span::default(),
            num_nested: 0,
            is_rec: false,
            is_unsafe: false,
            is_reflexive: false,
        };
        const KEYS: [&[u8]; 11] = [
            b"all",
            b"ctors",
            b"isRec",
            b"isReflexive",
            b"isUnsafe",
            b"levelParams",
            b"name",
            b"numIndices",
            b"numNested",
            b"numParams",
            b"type",
        ];
        self.fields(account, depth, &KEYS, |this, account, key| {
            match key {
                0 => row.all = this.uints(account, depth + 1, Table::Name)?,
                1 => row.ctors = this.uints(account, depth + 1, Table::Name)?,
                2 => row.is_rec = this.boolean()?,
                3 => row.is_reflexive = this.boolean()?,
                4 => row.is_unsafe = this.boolean()?,
                5 => row.level_params = this.uints(account, depth + 1, Table::Name)?,
                6 => row.name = this.name_ref()?,
                7 => row.num_indices = this.uint()?,
                8 => row.num_nested = this.uint()?,
                9 => row.num_params = this.uint()?,
                _ => row.ty = this.expr_ref()?,
            }
            Ok(())
        })?;
        match self.arenas.as_deref_mut() {
            Some(arenas) => push(account, &mut arenas.types, row),
            None => Ok(()),
        }
    }

    fn ctor_object(&mut self, account: &mut Account, depth: u64) -> Result<(), G3Error> {
        let mut row = CtorRec {
            name: 0,
            level_params: Span::default(),
            ty: 0,
            induct: 0,
            cidx: 0,
            num_params: 0,
            num_fields: 0,
            is_unsafe: false,
        };
        const KEYS: [&[u8]; 8] = [
            b"cidx",
            b"induct",
            b"isUnsafe",
            b"levelParams",
            b"name",
            b"numFields",
            b"numParams",
            b"type",
        ];
        self.fields(account, depth, &KEYS, |this, account, key| {
            match key {
                0 => row.cidx = this.uint()?,
                1 => row.induct = this.name_ref()?,
                2 => row.is_unsafe = this.boolean()?,
                3 => row.level_params = this.uints(account, depth + 1, Table::Name)?,
                4 => row.name = this.name_ref()?,
                5 => row.num_fields = this.uint()?,
                6 => row.num_params = this.uint()?,
                _ => row.ty = this.expr_ref()?,
            }
            Ok(())
        })?;
        match self.arenas.as_deref_mut() {
            Some(arenas) => push(account, &mut arenas.ctors, row),
            None => Ok(()),
        }
    }

    fn rec_object(&mut self, account: &mut Account, depth: u64) -> Result<(), G3Error> {
        let mut row = RecRec {
            name: 0,
            level_params: Span::default(),
            ty: 0,
            all: Span::default(),
            num_params: 0,
            num_indices: 0,
            num_motives: 0,
            num_minors: 0,
            rules: Span::default(),
            k: false,
            is_unsafe: false,
        };
        const KEYS: [&[u8]; 11] = [
            b"all",
            b"isUnsafe",
            b"k",
            b"levelParams",
            b"name",
            b"numIndices",
            b"numMinors",
            b"numMotives",
            b"numParams",
            b"rules",
            b"type",
        ];
        self.fields(account, depth, &KEYS, |this, account, key| {
            match key {
                0 => row.all = this.uints(account, depth + 1, Table::Name)?,
                1 => row.is_unsafe = this.boolean()?,
                2 => row.k = this.boolean()?,
                3 => row.level_params = this.uints(account, depth + 1, Table::Name)?,
                4 => row.name = this.name_ref()?,
                5 => row.num_indices = this.uint()?,
                6 => row.num_minors = this.uint()?,
                7 => row.num_motives = this.uint()?,
                8 => row.num_params = this.uint()?,
                9 => row.rules = this.objects(account, Part::Rule, depth + 1)?,
                _ => row.ty = this.expr_ref()?,
            }
            Ok(())
        })?;
        match self.arenas.as_deref_mut() {
            Some(arenas) => push(account, &mut arenas.recs, row),
            None => Ok(()),
        }
    }

    fn rule_object(&mut self, account: &mut Account, depth: u64) -> Result<(), G3Error> {
        let mut row = RuleRec {
            ctor: 0,
            nfields: 0,
            rhs: 0,
        };
        const KEYS: [&[u8]; 3] = [b"ctor", b"nfields", b"rhs"];
        self.fields(account, depth, &KEYS, |this, _, key| {
            match key {
                0 => row.ctor = this.name_ref()?,
                1 => row.nfields = this.uint()?,
                _ => row.rhs = this.expr_ref()?,
            }
            Ok(())
        })?;
        match self.arenas.as_deref_mut() {
            Some(arenas) => push(account, &mut arenas.rules, row),
            None => Ok(()),
        }
    }
}

/// Charges the read of one inductive part record before its name is declared (`G3InputNameProbe`:
/// W 1, R the record layout).
fn part_read(account: &mut Account, bytes: usize) -> Result<(), G3Error> {
    account.charge(
        Event::G3InputNameProbe,
        Debit {
            work: 1,
            read: bytes as u64,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

/// Records one declared constant in the sorted declared-name index (each probe `G3InputNameProbe`:
/// W 1, R 4, C 8, charged before it reads the entry); a second declaration of the same name refuses.
fn declare(
    account: &mut Account,
    arenas: &mut Arenas,
    name: u32,
    line: u64,
) -> Result<(), G3Error> {
    let mut low = 0;
    let mut high = arenas.declared.len();
    while low < high {
        let middle = low + (high - low) / 2;
        account.charge(
            Event::G3InputNameProbe,
            Debit {
                work: 1,
                read: 4,
                compare: 8,
                ..Debit::NONE
            },
        )?;
        match arenas.declared.as_slice()[middle].cmp(&name) {
            Ordering::Equal => return Err(input(line, InputFault::DuplicateDeclaration { name })),
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
        }
    }
    insert_at(account, &mut arenas.declared, low, name)
}

/// Decodes one escape of an already validated raw span at `at` (the backslash), during a charged
/// copy: its UTF-8 bytes, their length, and the position after it.
fn decode_escape(bytes: &[u8], at: usize) -> Option<([u8; 4], usize, usize)> {
    let code = *bytes.get(at + 1)?;
    let simple = match code {
        b'"' => Some(b'"'),
        b'\\' => Some(b'\\'),
        b'/' => Some(b'/'),
        b'b' => Some(0x08),
        b'f' => Some(0x0C),
        b'n' => Some(b'\n'),
        b'r' => Some(b'\r'),
        b't' => Some(b'\t'),
        _ => None,
    };
    if let Some(byte) = simple {
        return Some(([byte, 0, 0, 0], 1, at + 2));
    }
    if code != b'u' {
        return None;
    }
    let first = hex4_at(bytes, at + 2)?;
    let (point, next) = if (0xD800..0xDC00).contains(&first) {
        let second = hex4_at(bytes, at + 8)?;
        (
            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00),
            at + 12,
        )
    } else {
        (first, at + 6)
    };
    let character = char::from_u32(point)?;
    let mut buffer = [0_u8; 4];
    let length = character.encode_utf8(&mut buffer).len();
    Some((buffer, length, next))
}

fn hex4_at(bytes: &[u8], at: usize) -> Option<u32> {
    let mut value = 0_u32;
    for offset in 0..4 {
        let digit = (*bytes.get(at + offset)? as char).to_digit(16)?;
        value = value * 16 + digit;
    }
    Some(value)
}

/// Private adapter: the metadata validator shares the driver's once-loaded
/// cursor. Only decoded-key copies perform a separately precharged reread.
struct MetadataCursor<'d, 'a, 'b>(&'d mut Decoder<'a, 'b>);
impl super::metadata::Cursor for MetadataCursor<'_, '_, '_> {
    fn peek(&self) -> Option<u8> {
        self.0.cur
    }
    fn position(&self) -> usize {
        self.0.pos
    }
    fn bump(&mut self) {
        self.0.bump();
    }
    fn ws(&mut self) {
        self.0.ws();
    }
    fn json(&self) -> G3Error {
        self.0.json()
    }
    fn fault(&self, fault: InputFault) -> G3Error {
        self.0.fault(fault)
    }
    fn string(&mut self, account: &mut Account) -> Result<(), G3Error> {
        self.0.string(account, false).map(|_| ())
    }
    fn uint(&mut self) -> Result<(), G3Error> {
        self.0.uint().map(|_| ())
    }
    fn literal(&mut self, value: &[u8]) -> Result<(), G3Error> {
        self.0.literal(value)
    }
    fn key(&mut self, account: &mut Account, text: &mut Exact<u8>) -> Result<Span, G3Error> {
        let key = self.0.string(account, false)?;
        if !text.has_room(key.decoded as usize) {
            return Err(G3Error::EntranceInvariant);
        }
        #[cfg(test)]
        super::metadata::observe(
            super::metadata::Effect::Copy,
            true,
            account,
            (key.raw.end - key.raw.start) as u64,
        );
        account.charge(
            Event::G3InputTextCopy,
            Debit {
                work: 1,
                read: (key.raw.end - key.raw.start) as u64,
                output: key.decoded,
                ..Debit::NONE
            },
        )?;
        let start = text.len() as u32;
        let mut at = key.raw.start;
        while at < key.raw.end {
            let byte = self.0.bytes[at];
            if byte == b'\\' {
                let (bytes, len, next) =
                    decode_escape(self.0.bytes, at).ok_or(G3Error::EntranceInvariant)?;
                text.extend(&bytes[..len])?;
                at = next;
            } else {
                text.extend(&[byte])?;
                at += 1;
            }
        }
        #[cfg(test)]
        super::metadata::observe(super::metadata::Effect::Copy, false, account, 0);
        Ok(Span {
            start,
            len: key.decoded as u32,
        })
    }
}

// SOURCE: B0 test-only native layout observation; production paths unchanged.
#[cfg(test)]
pub(super) fn b0_layouts() -> Vec<(&'static str, usize, usize)> {
    vec![
        (
            "source.NameRec",
            std::mem::size_of::<NameRec>(),
            std::mem::align_of::<NameRec>(),
        ),
        (
            "source.LevelRec",
            std::mem::size_of::<LevelRec>(),
            std::mem::align_of::<LevelRec>(),
        ),
        (
            "source.ExprRec",
            std::mem::size_of::<ExprRec>(),
            std::mem::align_of::<ExprRec>(),
        ),
        (
            "source.DeclRec",
            std::mem::size_of::<DeclRec>(),
            std::mem::align_of::<DeclRec>(),
        ),
        (
            "source.TypeRec",
            std::mem::size_of::<TypeRec>(),
            std::mem::align_of::<TypeRec>(),
        ),
        (
            "source.CtorRec",
            std::mem::size_of::<CtorRec>(),
            std::mem::align_of::<CtorRec>(),
        ),
        (
            "source.RecRec",
            std::mem::size_of::<RecRec>(),
            std::mem::align_of::<RecRec>(),
        ),
        (
            "source.RuleRec",
            std::mem::size_of::<RuleRec>(),
            std::mem::align_of::<RuleRec>(),
        ),
        (
            "source.Counts",
            std::mem::size_of::<Counts>(),
            std::mem::align_of::<Counts>(),
        ),
        (
            "source.Arenas",
            std::mem::size_of::<Arenas>(),
            std::mem::align_of::<Arenas>(),
        ),
        (
            "source.CheckedSource",
            std::mem::size_of::<CheckedSource<'static>>(),
            std::mem::align_of::<CheckedSource<'static>>(),
        ),
    ]
}

#[cfg(test)]
pub(super) fn b0_arena_rows(s: &CheckedSource<'_>) -> Vec<(&'static str, u64, u64, u64)> {
    vec![
        (
            "names",
            s.names.len() as u64,
            std::mem::size_of::<NameRec>() as u64,
            s.names.capacity() as u64,
        ),
        (
            "levels",
            s.levels.len() as u64,
            std::mem::size_of::<LevelRec>() as u64,
            s.levels.capacity() as u64,
        ),
        (
            "exprs",
            s.exprs.len() as u64,
            std::mem::size_of::<ExprRec>() as u64,
            s.exprs.capacity() as u64,
        ),
        (
            "decls",
            s.decls.len() as u64,
            std::mem::size_of::<DeclRec>() as u64,
            s.decls.capacity() as u64,
        ),
        (
            "decl_lines",
            s.decl_lines.len() as u64,
            std::mem::size_of::<u32>() as u64,
            s.decl_lines.capacity() as u64,
        ),
        (
            "types",
            s.types.len() as u64,
            std::mem::size_of::<TypeRec>() as u64,
            s.types.capacity() as u64,
        ),
        (
            "ctors",
            s.ctors.len() as u64,
            std::mem::size_of::<CtorRec>() as u64,
            s.ctors.capacity() as u64,
        ),
        (
            "recs",
            s.recs.len() as u64,
            std::mem::size_of::<RecRec>() as u64,
            s.recs.capacity() as u64,
        ),
        (
            "rules",
            s.rules.len() as u64,
            std::mem::size_of::<RuleRec>() as u64,
            s.rules.capacity() as u64,
        ),
        (
            "children",
            s.children.len() as u64,
            std::mem::size_of::<u32>() as u64,
            s.children.capacity() as u64,
        ),
        (
            "text",
            s.text.len() as u64,
            std::mem::size_of::<u8>() as u64,
            s.text.capacity() as u64,
        ),
        (
            "name_index",
            s.name_index.len() as u64,
            std::mem::size_of::<u32>() as u64,
            s.name_index.capacity() as u64,
        ),
        (
            "declared",
            s.declared.len() as u64,
            std::mem::size_of::<u32>() as u64,
            s.declared.capacity() as u64,
        ),
    ]
}
