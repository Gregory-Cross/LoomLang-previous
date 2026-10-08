//! Independent reconstruction (CONTRACT section 4 steps 5 and 6; WIRE_FORMAT section 8 steps 1 to 4).
//!
//! A separate byte-level checker. It shares only framing and hashing with the builder (`wire`: the
//! priced reader, the header check, regions, SHA-256, occurrence-key framing and full-byte
//! comparison). It builds no syntax tree and calls no builder decoder or formation function.
//!
//! It reads every record back from the pool and rehashes it against its reference (R and H: stored
//! bytes are authority input); parses and retypes it; re-encodes each parsed value into a fresh priced
//! region and compares the complete bytes; rederives every occurrence key from the structure-content
//! key; and compares the populations, occurrence keys and law-sort cache with the builder's claim. A
//! claim is evidence to compare, never a premise. Every scratch write (usage flags, offsets, slots,
//! law sorts) is priced as output before it happens.
//!
//! Receipts are minted only here, after the checks; their fields are private. A declaration receipt
//! states anchor binding and internal formation only. Source fidelity is a separate receipt that
//! consumes an independently checked source selection (`synthetic`).

use std::mem::size_of;

use super::formation::FormedStructure;
use super::meter::{Account, CounterId, Debit, Event};
use super::pool::ContentPool;
use super::storage;
use super::syntax::AnchorKind;
use super::synthetic::{SYNTHETIC_PROFILE_ID, SourceSelection};
use super::wire::{self, DIGEST_BYTES, Domain, Key, Reader, Region};
use super::{Binding, CompositionError, Mismatch, OccurrenceKind, Reference, SlotRef, TagField};

/// What the checker derived for one structure. Only reconstruction mints it.
///
/// ```compile_fail
/// use master_graph_types::composition::{Domain, Key, Receipt};
/// let key = Key { domain: Domain::Structure, digest: [0; 32] };
/// let _forged = Receipt { key, populations: [0, 0, 0] };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    key: Key,
    populations: [u64; 3],
}

impl Receipt {
    pub fn key(&self) -> Key {
        self.key
    }

    pub fn populations(&self) -> [u64; 3] {
        self.populations
    }
}

/// Anchor binding and internal formation of one declaration: its bytes reconstruct, its anchor
/// matches the supplied source bytes, and the structure it binds reconstructs. It is not source
/// fidelity: see `SourceFidelity`. Only reconstruction mints it.
///
/// ```compile_fail
/// use master_graph_types::composition::{DeclarationReceipt, Domain, Key};
/// let key = Key { domain: Domain::Declaration, digest: [0; 32] };
/// let _forged = DeclarationReceipt { declaration: key, structure: key, anchor: master_graph_types::composition::AnchorKind::SyntheticFixture };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclarationReceipt {
    declaration: Key,
    structure: Key,
    anchor: AnchorKind,
}

impl DeclarationReceipt {
    pub fn declaration(&self) -> Key {
        self.declaration
    }

    pub fn structure(&self) -> Key {
        self.structure
    }

    pub fn anchor(&self) -> AnchorKind {
        self.anchor
    }

    /// Refuses a receipt for any other subject than the expected declaration and structure.
    pub fn require(&self, declaration: Key, structure: Key) -> Result<(), CompositionError> {
        if self.declaration == declaration && self.structure == structure {
            Ok(())
        } else {
            Err(CompositionError::ExpectedSubjectMismatch)
        }
    }
}

/// Source fidelity of one declaration: an independently checked source selection (exact source
/// bytes, anchor kind, complete name and profile) selects exactly the structure the declaration binds.
/// Only `check_source_fidelity` mints it.
///
/// ```compile_fail
/// use master_graph_types::composition::{Domain, Key, SourceFidelity};
/// let key = Key { domain: Domain::Declaration, digest: [0; 32] };
/// let _forged = SourceFidelity { declaration: key, structure: key, profile: [0; 32], source: [0; 32] };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceFidelity {
    declaration: Key,
    structure: Key,
    profile: [u8; DIGEST_BYTES],
    source: [u8; DIGEST_BYTES],
}

impl SourceFidelity {
    pub fn declaration(&self) -> Key {
        self.declaration
    }

    pub fn structure(&self) -> Key {
        self.structure
    }

    pub fn profile(&self) -> [u8; DIGEST_BYTES] {
        self.profile
    }

    pub fn source(&self) -> [u8; DIGEST_BYTES] {
        self.source
    }

    /// Refuses fidelity for any other subject than the expected declaration and structure.
    pub fn require(&self, declaration: Key, structure: Key) -> Result<(), CompositionError> {
        if self.declaration == declaration && self.structure == structure {
            Ok(())
        } else {
            Err(CompositionError::ExpectedSubjectMismatch)
        }
    }
}

const INDEX_SPACE: u64 = 1 << 32;

/// A parse cursor that re-encodes every value it reads into a fresh region of the same priced size.
struct Cursor<'a> {
    reader: Reader<'a>,
    out: Region,
}

impl<'a> Cursor<'a> {
    /// Prices the re-encoding region (`CheckerRegionReserve`: W 2, A 2n, L n) and its whole write
    /// (`CheckerRegionWrite`: O n) before parsing.
    fn open(bytes: &'a [u8], account: &mut Account) -> Result<Cursor<'a>, CompositionError> {
        let out = Region::allocate(account, Event::CheckerRegionReserve, bytes.len())?;
        let write = Debit {
            work: 1,
            output: bytes.len() as u64,
            ..Debit::NONE
        };
        if let Err(refusal) = account.charge(Event::CheckerRegionWrite, write) {
            out.release(account);
            return Err(refusal.into());
        }
        Ok(Cursor {
            reader: Reader::new(bytes, Event::CheckerRead),
            out,
        })
    }

    /// Requires the whole input consumed and the re-encoding equal to it in full (C 2n), then
    /// releases the region on every path.
    fn close<T>(
        self,
        result: Result<T, CompositionError>,
        account: &mut Account,
    ) -> Result<T, CompositionError> {
        let Cursor { reader, out } = self;
        let checked = result.and_then(|value| {
            reader.finish()?;
            if wire::same_bytes(
                account,
                Event::CheckerBytesCompare,
                reader.bytes(),
                out.as_slice(),
            )? {
                Ok(value)
            } else {
                Err(CompositionError::ReconstructionMismatch {
                    what: Mismatch::Bytes,
                    index: 0,
                })
            }
        });
        out.release(account);
        checked
    }

    fn position(&self) -> usize {
        self.reader.position()
    }

    fn bytes(&self) -> &'a [u8] {
        self.reader.bytes()
    }

    fn header(&mut self, account: &mut Account) -> Result<Domain, CompositionError> {
        let domain = wire::read_header(&mut self.reader, account)?;
        self.out.append(&wire::header(domain));
        Ok(domain)
    }

    fn u8(&mut self, account: &mut Account) -> Result<u8, CompositionError> {
        let value = self.reader.u8(account)?;
        self.out.append(&[value]);
        Ok(value)
    }

    fn u32(&mut self, account: &mut Account) -> Result<u32, CompositionError> {
        let value = self.reader.u32(account)?;
        self.out.append(&value.to_le_bytes());
        Ok(value)
    }

    fn u64(&mut self, account: &mut Account) -> Result<u64, CompositionError> {
        let value = self.reader.u64(account)?;
        self.out.append(&value.to_le_bytes());
        Ok(value)
    }

    fn count(&mut self, account: &mut Account, minimum: u64) -> Result<u64, CompositionError> {
        let value = self.reader.count(account, minimum)?;
        self.out.append(&value.to_le_bytes());
        Ok(value)
    }

    fn digest(&mut self, account: &mut Account) -> Result<[u8; DIGEST_BYTES], CompositionError> {
        let value = self.reader.digest(account)?;
        self.out.append(&value);
        Ok(value)
    }

    fn reference(
        &mut self,
        account: &mut Account,
        allowed: Domain,
    ) -> Result<Key, CompositionError> {
        let key = self.reader.reference(account, allowed)?;
        self.out.append(&key.reference());
        Ok(key)
    }

    fn take(&mut self, account: &mut Account, size: usize) -> Result<&'a [u8], CompositionError> {
        let bytes = self.reader.take(account, size)?;
        self.out.append(bytes);
        Ok(bytes)
    }

    /// Reads text once (R n) into the re-encoding region, then validates that workspace copy as
    /// UTF-8 (`CheckerTextValidate`, W n). The input is not read again.
    fn text(&mut self, account: &mut Account, size: usize) -> Result<(), CompositionError> {
        let start = self.out.as_slice().len();
        self.take(account, size)?;
        account.charge(Event::CheckerTextValidate, Debit::work(size as u64))?;
        std::str::from_utf8(&self.out.as_slice()[start..])
            .map_err(|_| CompositionError::InvalidUtf8)?;
        Ok(())
    }
}

/// Offsets into one checked template's bytes.
struct TemplateView<'a> {
    bytes: &'a [u8],
    parameters: u32,
    /// Formal sort universes; for a sort template, its own universe.
    sorts: Vec<usize>,
    /// Formal operation signatures; for an operation template, its own signature.
    operations: Vec<usize>,
    variables: usize,
    variable_count: u64,
    equation_sort: u32,
}

struct SortSlot<'a> {
    template: TemplateView<'a>,
    actuals: Vec<usize>,
}

struct OperationSlot<'a> {
    template: TemplateView<'a>,
    sorts: usize,
}

struct StructureFacts {
    key: Key,
    populations: [u64; 3],
    law_sorts: Vec<u32>,
}

/// A declaration's parsed parts: anchor kind, digest and length, the byte range of its encoded name
/// within `bytes`, and the structure it binds.
struct DeclarationParts<'a> {
    bytes: &'a [u8],
    anchor: AnchorKind,
    digest: [u8; DIGEST_BYTES],
    length: u64,
    name: (usize, usize),
    structure: Key,
}

/// A signature read at an offset: arity, offset of its first argument, result and convention.
struct SignatureAt {
    arity: u64,
    arguments: usize,
    result: u32,
    convention: u8,
}

fn signature_at(
    bytes: &[u8],
    offset: usize,
    account: &mut Account,
) -> Result<SignatureAt, CompositionError> {
    let mut reader = Reader::at(bytes, offset, Event::CheckerReread);
    let arity = reader.u64(account)?;
    let arguments = reader.position();
    let skip = usize::try_from(arity.saturating_mul(4)).unwrap_or(usize::MAX);
    reader.take(account, skip)?;
    let result = reader.u32(account)?;
    let convention = reader.u8(account)?;
    Ok(SignatureAt {
        arity,
        arguments,
        result,
        convention,
    })
}

fn u32_at(bytes: &[u8], offset: usize, account: &mut Account) -> Result<u32, CompositionError> {
    Reader::at(bytes, offset, Event::CheckerReread).u32(account)
}

fn index_space(count: u64) -> Result<u64, CompositionError> {
    if count > INDEX_SPACE {
        Err(CompositionError::PopulationExceedsIndexSpace { count })
    } else {
        Ok(count)
    }
}

fn unused(
    account: &mut Account,
    flags: &[u8],
    reference: Reference,
) -> Result<(), CompositionError> {
    account.charge(Event::CheckerUnusedScan, Debit::work(flags.len() as u64))?;
    for (index, flag) in flags.iter().enumerate() {
        if *flag == 0 {
            return Err(CompositionError::UnusedFormal {
                reference,
                index: index as u64,
            });
        }
    }
    Ok(())
}

/// Prices one usage-flag write (W 1, O 1), then writes it.
fn mark(account: &mut Account, flag: &mut u8) -> Result<(), CompositionError> {
    account.charge(
        Event::CheckerMarkWrite,
        Debit {
            work: 1,
            output: 1,
            ..Debit::NONE
        },
    )?;
    *flag = 1;
    Ok(())
}

/// Prices one element written into a reserved scratch vector (W 1, O `size_of::<T>()`), then writes
/// it. The vector's capacity was reserved for its full count, so it never grows.
fn push<T>(account: &mut Account, items: &mut Vec<T>, item: T) -> Result<(), CompositionError> {
    account.charge(
        Event::CheckerPush,
        Debit {
            work: 1,
            output: size_of::<T>() as u64,
            ..Debit::NONE
        },
    )?;
    items.push(item);
    Ok(())
}

fn universe(
    cursor: &mut Cursor<'_>,
    account: &mut Account,
    scope: u32,
    at: Option<SlotRef>,
    used: &mut [u8],
    depth: u64,
) -> Result<(), CompositionError> {
    account.charge_shaped(
        Event::CheckerShape,
        Debit::NONE,
        &[(CounterId::Depth, depth)],
    )?;
    match cursor.u8(account)? {
        0 => Ok(()),
        1 => universe(cursor, account, scope, at, used, depth + 1),
        2 => {
            let index = cursor.u32(account)?;
            if index >= scope {
                return Err(CompositionError::OutOfScope {
                    at,
                    reference: Reference::UniverseParameter,
                    index: u64::from(index),
                    bound: u64::from(scope),
                });
            }
            if let Some(flag) = used.get_mut(index as usize) {
                mark(account, flag)?;
            }
            Ok(())
        }
        3 | 4 => {
            universe(cursor, account, scope, at, used, depth + 1)?;
            universe(cursor, account, scope, at, used, depth + 1)
        }
        tag => Err(CompositionError::InvalidTag {
            field: TagField::Universe,
            value: u64::from(tag),
        }),
    }
}

fn mark_sort(
    account: &mut Account,
    sort: u32,
    sorts: u64,
    used: &mut [u8],
) -> Result<(), CompositionError> {
    if u64::from(sort) >= sorts {
        return Err(CompositionError::OutOfScope {
            at: None,
            reference: Reference::FormalSort,
            index: u64::from(sort),
            bound: sorts,
        });
    }
    mark(account, &mut used[sort as usize])
}

fn signature(
    cursor: &mut Cursor<'_>,
    account: &mut Account,
    sorts: u64,
    used: &mut [u8],
) -> Result<(), CompositionError> {
    let arity = cursor.count(account, 4)?;
    for _ in 0..arity {
        let sort = cursor.u32(account)?;
        mark_sort(account, sort, sorts, used)?;
    }
    let result = cursor.u32(account)?;
    mark_sort(account, result, sorts, used)?;
    match cursor.u8(account)? {
        1 | 2 => Ok(()),
        tag => Err(CompositionError::InvalidTag {
            field: TagField::Convention,
            value: u64::from(tag),
        }),
    }
}

/// Types one term against the law template's own bytes: variable sorts and operation signatures are
/// re-read at their offsets (and priced again).
fn term(
    cursor: &mut Cursor<'_>,
    account: &mut Account,
    view: &TemplateView<'_>,
    used_operations: &mut [u8],
    used_variables: &mut [u8],
    depth: u64,
    count: &mut u64,
) -> Result<u32, CompositionError> {
    *count += 1;
    account.charge_shaped(
        Event::CheckerShape,
        Debit::NONE,
        &[(CounterId::Depth, depth), (CounterId::TermNodes, *count)],
    )?;
    match cursor.u8(account)? {
        0 => {
            let index = cursor.u32(account)?;
            if u64::from(index) >= view.variable_count {
                return Err(CompositionError::OutOfScope {
                    at: None,
                    reference: Reference::Variable,
                    index: u64::from(index),
                    bound: view.variable_count,
                });
            }
            mark(account, &mut used_variables[index as usize])?;
            u32_at(view.bytes, view.variables + 4 * index as usize, account)
        }
        1 => {
            let operation = cursor.u32(account)?;
            let Some(&offset) = view.operations.get(operation as usize) else {
                return Err(CompositionError::OutOfScope {
                    at: None,
                    reference: Reference::FormalOperation,
                    index: u64::from(operation),
                    bound: view.operations.len() as u64,
                });
            };
            mark(account, &mut used_operations[operation as usize])?;
            let signature = signature_at(view.bytes, offset, account)?;
            let arity = cursor.count(account, 5)?;
            if arity != signature.arity {
                return Err(CompositionError::ArityMismatch {
                    operation,
                    expected: signature.arity,
                    found: arity,
                });
            }
            for position in 0..arity as usize {
                let found = term(
                    cursor,
                    account,
                    view,
                    used_operations,
                    used_variables,
                    depth + 1,
                    count,
                )?;
                let expected = u32_at(view.bytes, signature.arguments + 4 * position, account)?;
                if found != expected {
                    return Err(CompositionError::SortMismatch { expected, found });
                }
            }
            Ok(signature.result)
        }
        tag => Err(CompositionError::InvalidTag {
            field: TagField::Term,
            value: u64::from(tag),
        }),
    }
}

/// One side of a universe comparison: a node position, and for a template universe the structure
/// bytes and actual offsets that its parameters resolve to.
#[derive(Clone, Copy)]
struct Side<'a> {
    bytes: &'a [u8],
    offset: usize,
    env: Option<(&'a [u8], &'a [usize])>,
}

impl<'a> Side<'a> {
    fn at(self, offset: usize) -> Side<'a> {
        Side { offset, ..self }
    }
}

fn node(side: Side<'_>, account: &mut Account) -> Result<(u8, u32), CompositionError> {
    let mut reader = Reader::at(side.bytes, side.offset, Event::CheckerReread);
    let tag = reader.u8(account)?;
    let parameter = if tag == 2 { reader.u32(account)? } else { 0 };
    Ok((tag, parameter))
}

fn resolve<'a>(
    structure: &'a [u8],
    actuals: &'a [usize],
    parameter: u32,
) -> Result<Side<'a>, CompositionError> {
    let offset = actuals
        .get(parameter as usize)
        .copied()
        .ok_or(CompositionError::OutOfScope {
            at: None,
            reference: Reference::UniverseParameter,
            index: u64::from(parameter),
            bound: actuals.len() as u64,
        })?;
    Ok(Side {
        bytes: structure,
        offset,
        env: None,
    })
}

/// Compares two already-validated universes node by node after substitution. Returns both subtree
/// end offsets when equal and `None` when not. Nothing is normalized.
fn same_universe<'a>(
    account: &mut Account,
    left: Side<'a>,
    right: Side<'a>,
) -> Result<Option<(usize, usize)>, CompositionError> {
    let (left_tag, left_parameter) = node(left, account)?;
    if let (2, Some((structure, actuals))) = (left_tag, left.env) {
        let resolved = resolve(structure, actuals, left_parameter)?;
        return Ok(same_universe(account, resolved, right)?.map(|(_, end)| (left.offset + 5, end)));
    }
    let (right_tag, right_parameter) = node(right, account)?;
    if let (2, Some((structure, actuals))) = (right_tag, right.env) {
        let resolved = resolve(structure, actuals, right_parameter)?;
        return Ok(same_universe(account, left, resolved)?.map(|(end, _)| (end, right.offset + 5)));
    }
    account.charge(Event::CheckerUniverseCompare, Debit::work(1))?;
    if left_tag != right_tag {
        return Ok(None);
    }
    match left_tag {
        0 => Ok(Some((left.offset + 1, right.offset + 1))),
        1 => same_universe(
            account,
            left.at(left.offset + 1),
            right.at(right.offset + 1),
        ),
        2 => Ok((left_parameter == right_parameter).then_some((left.offset + 5, right.offset + 5))),
        _ => {
            let Some((left_end, right_end)) = same_universe(
                account,
                left.at(left.offset + 1),
                right.at(right.offset + 1),
            )?
            else {
                return Ok(None);
            };
            same_universe(account, left.at(left_end), right.at(right_end))
        }
    }
}

/// Compares a law's formal signature `formal`, mapped through the law's sort bindings, with the
/// bound operation's signature, mapped through the operation's sort bindings.
fn same_signature(
    account: &mut Account,
    structure: &[u8],
    law: &TemplateView<'_>,
    formal: usize,
    law_sorts: usize,
    operation: &TemplateView<'_>,
    operation_sorts: usize,
) -> Result<bool, CompositionError> {
    let expected = signature_at(law.bytes, law.operations[formal], account)?;
    let actual = signature_at(operation.bytes, operation.operations[0], account)?;
    account.charge(
        Event::CheckerSignatureCompare,
        Debit::work(1 + expected.arity),
    )?;
    if expected.arity != actual.arity || expected.convention != actual.convention {
        return Ok(false);
    }
    for position in 0..expected.arity as usize {
        let left = u32_at(law.bytes, expected.arguments + 4 * position, account)?;
        let right = u32_at(operation.bytes, actual.arguments + 4 * position, account)?;
        let left = u32_at(structure, law_sorts + 4 * left as usize, account)?;
        let right = u32_at(structure, operation_sorts + 4 * right as usize, account)?;
        if left != right {
            return Ok(false);
        }
    }
    let left = u32_at(structure, law_sorts + 4 * expected.result as usize, account)?;
    let right = u32_at(
        structure,
        operation_sorts + 4 * actual.result as usize,
        account,
    )?;
    Ok(left == right)
}

/// Reads one binding vector: its count must equal the formal count before any element is used, and
/// every element must address an existing slot. Returns the offset of its first element.
fn binding_vector(
    cursor: &mut Cursor<'_>,
    account: &mut Account,
    at: SlotRef,
    binding: Binding,
    expected: u64,
    reference: Reference,
    bound: u64,
) -> Result<usize, CompositionError> {
    let count = cursor.count(account, 4)?;
    if count != expected {
        return Err(CompositionError::BindingCountMismatch {
            at,
            binding,
            expected,
            found: count,
        });
    }
    let start = cursor.position();
    for _ in 0..count {
        let slot = cursor.u32(account)?;
        if u64::from(slot) >= bound {
            return Err(CompositionError::OutOfScope {
                at: Some(at),
                reference,
                index: u64::from(slot),
                bound,
            });
        }
    }
    Ok(start)
}

struct Checker<'p> {
    pool: &'p ContentPool,
    scratch: u64,
}

impl<'p> Checker<'p> {
    fn vector<T>(&mut self, account: &mut Account, count: u64) -> Result<Vec<T>, CompositionError> {
        let bytes = count.saturating_mul(size_of::<T>() as u64);
        account.reserve(Event::CheckerReserve, bytes)?;
        self.scratch += bytes;
        let mut items = Vec::new();
        if !storage::reserve_exact(&mut items, count as usize) {
            return Err(CompositionError::AllocationFailed { bytes });
        }
        Ok(items)
    }

    /// Reserves `count` usage flags, then prices their zero-fill (W n, O n) before it happens.
    fn flags(&mut self, account: &mut Account, count: u64) -> Result<Vec<u8>, CompositionError> {
        let mut flags = self.vector::<u8>(account, count)?;
        account.charge(
            Event::CheckerFlagsInit,
            Debit {
                work: count,
                output: count,
                ..Debit::NONE
            },
        )?;
        flags.resize(count as usize, 0);
        Ok(flags)
    }

    /// Reads a record back and rehashes it in full (R n, H n: stored bytes are authority input); its
    /// digest must equal the reference's (C 64).
    fn verified(&mut self, key: Key, account: &mut Account) -> Result<&'p [u8], CompositionError> {
        let pool = self.pool;
        let bytes = pool.get(key, account)?;
        let digest = wire::hash_input(account, Event::CheckerVerifyHash, bytes)?;
        if !wire::same_bytes(account, Event::CheckerDigestCompare, &digest, &key.digest)? {
            return Err(CompositionError::DigestMismatch { key });
        }
        Ok(bytes)
    }

    fn template(
        &mut self,
        key: Key,
        account: &mut Account,
    ) -> Result<TemplateView<'p>, CompositionError> {
        let bytes = self.verified(key, account)?;
        let mut cursor = Cursor::open(bytes, account)?;
        let result = self.parse_template(&mut cursor, key.domain, account);
        cursor.close(result, account)
    }

    fn parse_template(
        &mut self,
        cursor: &mut Cursor<'p>,
        domain: Domain,
        account: &mut Account,
    ) -> Result<TemplateView<'p>, CompositionError> {
        let found = cursor.header(account)?;
        if found != domain {
            return Err(CompositionError::UnexpectedDomain { found });
        }
        let parameters = cursor.u32(account)?;
        let mut view = TemplateView {
            bytes: cursor.bytes(),
            parameters,
            sorts: Vec::new(),
            operations: Vec::new(),
            variables: 0,
            variable_count: 0,
            equation_sort: 0,
        };
        // Each `Param` node takes five bytes, so the first unused parameter is at most
        // `remaining / 5`.
        let parameter_flags = u64::from(parameters).min(cursor.reader.remaining() / 5 + 1);
        let mut used_parameters = self.flags(account, parameter_flags)?;
        match domain {
            Domain::SortTemplate => {
                view.sorts = self.vector(account, 1)?;
                push(account, &mut view.sorts, cursor.position())?;
                universe(cursor, account, parameters, None, &mut used_parameters, 1)?;
                unused(account, &used_parameters, Reference::UniverseParameter)?;
            }
            Domain::OperationTemplate => {
                let sort_count = cursor.count(account, 1)?;
                view.sorts = self.vector(account, sort_count)?;
                for _ in 0..sort_count {
                    push(account, &mut view.sorts, cursor.position())?;
                    universe(cursor, account, parameters, None, &mut used_parameters, 1)?;
                }
                let mut used_sorts = self.flags(account, sort_count)?;
                view.operations = self.vector(account, 1)?;
                push(account, &mut view.operations, cursor.position())?;
                signature(cursor, account, sort_count, &mut used_sorts)?;
                unused(account, &used_parameters, Reference::UniverseParameter)?;
                unused(account, &used_sorts, Reference::FormalSort)?;
            }
            Domain::LawTemplate => {
                let sort_count = cursor.count(account, 1)?;
                view.sorts = self.vector(account, sort_count)?;
                for _ in 0..sort_count {
                    push(account, &mut view.sorts, cursor.position())?;
                    universe(cursor, account, parameters, None, &mut used_parameters, 1)?;
                }
                let mut used_sorts = self.flags(account, sort_count)?;
                let operation_count = cursor.count(account, 13)?;
                view.operations = self.vector(account, operation_count)?;
                for _ in 0..operation_count {
                    push(account, &mut view.operations, cursor.position())?;
                    signature(cursor, account, sort_count, &mut used_sorts)?;
                }
                let variable_count = cursor.count(account, 4)?;
                view.variables = cursor.position();
                view.variable_count = variable_count;
                for _ in 0..variable_count {
                    let sort = cursor.u32(account)?;
                    mark_sort(account, sort, sort_count, &mut used_sorts)?;
                }
                let mut used_operations = self.flags(account, operation_count)?;
                let mut used_variables = self.flags(account, variable_count)?;
                let left = term(
                    cursor,
                    account,
                    &view,
                    &mut used_operations,
                    &mut used_variables,
                    1,
                    &mut 0,
                )?;
                let right = term(
                    cursor,
                    account,
                    &view,
                    &mut used_operations,
                    &mut used_variables,
                    1,
                    &mut 0,
                )?;
                if left != right {
                    return Err(CompositionError::EquationSortMismatch { left, right });
                }
                unused(account, &used_parameters, Reference::UniverseParameter)?;
                unused(account, &used_sorts, Reference::FormalSort)?;
                unused(account, &used_operations, Reference::FormalOperation)?;
                unused(account, &used_variables, Reference::Variable)?;
                view.equation_sort = left;
            }
            other => return Err(CompositionError::UnexpectedDomain { found: other }),
        }
        Ok(view)
    }

    fn actuals(
        &mut self,
        cursor: &mut Cursor<'p>,
        account: &mut Account,
        at: SlotRef,
        scope: u32,
        expected: u32,
    ) -> Result<Vec<usize>, CompositionError> {
        let count = cursor.count(account, 1)?;
        if count != u64::from(expected) {
            return Err(CompositionError::BindingCountMismatch {
                at,
                binding: Binding::Universe,
                expected: u64::from(expected),
                found: count,
            });
        }
        let mut offsets = self.vector(account, count)?;
        for _ in 0..count {
            push(account, &mut offsets, cursor.position())?;
            universe(cursor, account, scope, Some(at), &mut [], 1)?;
        }
        Ok(offsets)
    }

    fn structure(
        &mut self,
        key: Key,
        account: &mut Account,
    ) -> Result<StructureFacts, CompositionError> {
        if key.domain != Domain::Structure {
            return Err(CompositionError::UnexpectedDomain { found: key.domain });
        }
        let bytes = self.verified(key, account)?;
        let mut cursor = Cursor::open(bytes, account)?;
        let result = self.parse_structure(&mut cursor, key, account);
        cursor.close(result, account)
    }

    fn parse_structure(
        &mut self,
        cursor: &mut Cursor<'p>,
        key: Key,
        account: &mut Account,
    ) -> Result<StructureFacts, CompositionError> {
        let found = cursor.header(account)?;
        if found != Domain::Structure {
            return Err(CompositionError::UnexpectedDomain { found });
        }
        let scope = cursor.u32(account)?;
        let structure = cursor.bytes();

        let sort_count = index_space(cursor.count(account, 42)?)?;
        let mut sorts: Vec<SortSlot<'p>> = self.vector(account, sort_count)?;
        for slot in 0..sort_count {
            let at = SlotRef {
                kind: OccurrenceKind::Sort,
                slot: slot as u32,
            };
            let template_key = cursor.reference(account, Domain::SortTemplate)?;
            let template = self.template(template_key, account)?;
            let actuals = self.actuals(cursor, account, at, scope, template.parameters)?;
            push(account, &mut sorts, SortSlot { template, actuals })?;
        }

        let operation_count = index_space(cursor.count(account, 50)?)?;
        let mut operations: Vec<OperationSlot<'p>> = self.vector(account, operation_count)?;
        for slot in 0..operation_count {
            let at = SlotRef {
                kind: OccurrenceKind::Operation,
                slot: slot as u32,
            };
            let template_key = cursor.reference(account, Domain::OperationTemplate)?;
            let template = self.template(template_key, account)?;
            let actuals = self.actuals(cursor, account, at, scope, template.parameters)?;
            let bindings = binding_vector(
                cursor,
                account,
                at,
                Binding::Sort,
                template.sorts.len() as u64,
                Reference::SortSlot,
                sort_count,
            )?;
            for formal in 0..template.sorts.len() {
                let target = u32_at(structure, bindings + 4 * formal, account)? as usize;
                let bound = &sorts[target];
                let left = Side {
                    bytes: template.bytes,
                    offset: template.sorts[formal],
                    env: Some((structure, actuals.as_slice())),
                };
                let right = Side {
                    bytes: bound.template.bytes,
                    offset: bound.template.sorts[0],
                    env: Some((structure, bound.actuals.as_slice())),
                };
                if same_universe(account, left, right)?.is_none() {
                    return Err(CompositionError::UniverseMismatch {
                        at,
                        formal_sort: formal as u32,
                    });
                }
            }
            push(
                account,
                &mut operations,
                OperationSlot {
                    template,
                    sorts: bindings,
                },
            )?;
        }

        let law_count = index_space(cursor.count(account, 58)?)?;
        let mut law_sorts: Vec<u32> = self.vector(account, law_count)?;
        for slot in 0..law_count {
            let at = SlotRef {
                kind: OccurrenceKind::Law,
                slot: slot as u32,
            };
            let template_key = cursor.reference(account, Domain::LawTemplate)?;
            let template = self.template(template_key, account)?;
            let actuals = self.actuals(cursor, account, at, scope, template.parameters)?;
            let sort_bindings = binding_vector(
                cursor,
                account,
                at,
                Binding::Sort,
                template.sorts.len() as u64,
                Reference::SortSlot,
                sort_count,
            )?;
            let operation_bindings = binding_vector(
                cursor,
                account,
                at,
                Binding::Operation,
                template.operations.len() as u64,
                Reference::OperationSlot,
                operation_count,
            )?;
            for formal in 0..template.sorts.len() {
                let target = u32_at(structure, sort_bindings + 4 * formal, account)? as usize;
                let bound = &sorts[target];
                let left = Side {
                    bytes: template.bytes,
                    offset: template.sorts[formal],
                    env: Some((structure, actuals.as_slice())),
                };
                let right = Side {
                    bytes: bound.template.bytes,
                    offset: bound.template.sorts[0],
                    env: Some((structure, bound.actuals.as_slice())),
                };
                if same_universe(account, left, right)?.is_none() {
                    return Err(CompositionError::UniverseMismatch {
                        at,
                        formal_sort: formal as u32,
                    });
                }
            }
            for formal in 0..template.operations.len() {
                let target = u32_at(structure, operation_bindings + 4 * formal, account)? as usize;
                let bound = &operations[target];
                if !same_signature(
                    account,
                    structure,
                    &template,
                    formal,
                    sort_bindings,
                    &bound.template,
                    bound.sorts,
                )? {
                    return Err(CompositionError::SignatureMismatch {
                        at,
                        formal_operation: formal as u32,
                    });
                }
            }
            let equation = u32_at(
                structure,
                sort_bindings + 4 * template.equation_sort as usize,
                account,
            )?;
            push(account, &mut law_sorts, equation)?;
        }
        Ok(StructureFacts {
            key,
            populations: [sort_count, operation_count, law_count],
            law_sorts,
        })
    }

    /// Reads a declaration back, rehashes it, reparses and re-encodes it, and returns its parts.
    fn declaration(
        &mut self,
        key: Key,
        account: &mut Account,
    ) -> Result<DeclarationParts<'p>, CompositionError> {
        if key.domain != Domain::Declaration {
            return Err(CompositionError::UnexpectedDomain { found: key.domain });
        }
        let bytes = self.verified(key, account)?;
        let mut cursor = Cursor::open(bytes, account)?;
        let parsed = parse_declaration(&mut cursor, account);
        cursor.close(parsed, account)
    }
}

fn parse_declaration<'a>(
    cursor: &mut Cursor<'a>,
    account: &mut Account,
) -> Result<DeclarationParts<'a>, CompositionError> {
    let found = cursor.header(account)?;
    if found != Domain::Declaration {
        return Err(CompositionError::UnexpectedDomain { found });
    }
    let anchor = match cursor.u8(account)? {
        0 => AnchorKind::ForeignExport,
        1 => AnchorKind::LocalSource,
        2 => AnchorKind::SyntheticFixture,
        tag => {
            return Err(CompositionError::InvalidTag {
                field: TagField::SourceAnchor,
                value: u64::from(tag),
            });
        }
    };
    let digest = cursor.digest(account)?;
    let length = cursor.u64(account)?;
    let name_start = cursor.position();
    let segments = cursor.count(account, 9)?;
    for _ in 0..segments {
        match cursor.u8(account)? {
            0 => {
                let size = cursor.count(account, 1)?;
                cursor.text(account, size as usize)?;
            }
            1 => {
                cursor.u64(account)?;
            }
            tag => {
                return Err(CompositionError::InvalidTag {
                    field: TagField::NameSegment,
                    value: u64::from(tag),
                });
            }
        }
    }
    let name_end = cursor.position();
    let structure = cursor.reference(account, Domain::Structure)?;
    Ok(DeclarationParts {
        bytes: cursor.bytes(),
        anchor,
        digest,
        length,
        name: (name_start, name_end),
        structure,
    })
}

/// Compares the checker's facts with the builder's claim: populations, every occurrence key
/// (rederived from the structure-content key: H 94 and C 64 each) and the law-sort cache.
fn compare(
    account: &mut Account,
    facts: &StructureFacts,
    claimed: &FormedStructure,
) -> Result<Receipt, CompositionError> {
    account.charge(Event::CheckerClaimCompare, Debit::work(3))?;
    for index in 0..3 {
        if facts.populations[index] != claimed.populations[index] {
            return Err(CompositionError::ReconstructionMismatch {
                what: Mismatch::Population,
                index: index as u64,
            });
        }
    }
    let total: u64 = facts.populations.iter().sum();
    if claimed.occurrence_keys.len() as u64 != total {
        return Err(CompositionError::ReconstructionMismatch {
            what: Mismatch::Population,
            index: 3,
        });
    }
    let mut position = 0;
    for (index, kind) in OccurrenceKind::ALL.into_iter().enumerate() {
        for slot in 0..facts.populations[index] {
            let derived = wire::occurrence_key(
                account,
                Event::CheckerOccurrenceKey,
                facts.key,
                kind,
                slot as u32,
            )?;
            if !wire::same_bytes(
                account,
                Event::CheckerOccurrenceCompare,
                &derived.digest,
                &claimed.occurrence_keys[position],
            )? {
                return Err(CompositionError::OccurrenceKeyMismatch {
                    at: SlotRef {
                        kind,
                        slot: slot as u32,
                    },
                });
            }
            position += 1;
        }
    }
    if claimed.law_sorts.len() != facts.law_sorts.len() {
        return Err(CompositionError::ReconstructionMismatch {
            what: Mismatch::LawSort,
            index: claimed.law_sorts.len() as u64,
        });
    }
    account.charge(
        Event::CheckerClaimCompare,
        Debit::work(facts.law_sorts.len() as u64),
    )?;
    for (index, (found, claim)) in facts.law_sorts.iter().zip(&claimed.law_sorts).enumerate() {
        if found != claim {
            return Err(CompositionError::ReconstructionMismatch {
                what: Mismatch::LawSort,
                index: index as u64,
            });
        }
    }
    Ok(Receipt {
        key: facts.key,
        populations: facts.populations,
    })
}

/// Independently reconstructs one pooled structure and compares the builder's claim with it.
pub fn reconstruct_structure(
    pool: &ContentPool,
    claimed: &FormedStructure,
    account: &mut Account,
) -> Result<Receipt, CompositionError> {
    let mut checker = Checker { pool, scratch: 0 };
    let result = match checker.structure(claimed.key, account) {
        Ok(facts) => compare(account, &facts, claimed),
        Err(error) => Err(error),
    };
    account.release(checker.scratch);
    result
}

/// Anchor binding and internal formation of a declaration, against its available source bytes.
///
/// The declaration is re-read, rehashed and reparsed; its anchor digest and length must match the
/// exact source bytes (read and hashed: R n, H n); and the structure it binds is reconstructed. This
/// is not source fidelity: a coherently altered structure under the same anchor passes here and is
/// refused by `check_source_fidelity`.
pub fn reconstruct_declaration(
    pool: &ContentPool,
    declaration: Key,
    source: &[u8],
    account: &mut Account,
) -> Result<DeclarationReceipt, CompositionError> {
    let mut checker = Checker { pool, scratch: 0 };
    let result = anchored(&mut checker, declaration, source, account);
    account.release(checker.scratch);
    result
}

fn anchored(
    checker: &mut Checker<'_>,
    declaration: Key,
    source: &[u8],
    account: &mut Account,
) -> Result<DeclarationReceipt, CompositionError> {
    let parts = checker.declaration(declaration, account)?;
    let digest = wire::hash_input(account, Event::SourceAnchorHash, source)?;
    if !wire::same_bytes(account, Event::SourceAnchorCompare, &digest, &parts.digest)?
        || parts.length != source.len() as u64
    {
        return Err(CompositionError::SourceAnchorMismatch);
    }
    checker.structure(parts.structure, account)?;
    Ok(DeclarationReceipt {
        declaration,
        structure: parts.structure,
        anchor: parts.anchor,
    })
}

/// Source fidelity of a declaration under the B1a synthetic source profile.
///
/// `selection` is the independent census of the exact source bytes (`select_synthetic_source`); it
/// cannot be constructed from a caller's key. The declaration is reconstructed and must carry a
/// synthetic anchor equal to the selection's source digest and length, and exactly the selection's
/// name. The structure it binds is reconstructed internally and must equal, byte for byte, the
/// structure the source selects. Otherwise a population difference refuses as
/// `SourcePopulationMismatch` and any other difference as `SourceContentMismatch`.
pub fn check_source_fidelity(
    pool: &ContentPool,
    declaration: Key,
    selection: &SourceSelection,
    account: &mut Account,
) -> Result<SourceFidelity, CompositionError> {
    let mut checker = Checker { pool, scratch: 0 };
    let result = faithful(&mut checker, declaration, selection, account);
    account.release(checker.scratch);
    result
}

fn faithful(
    checker: &mut Checker<'_>,
    declaration: Key,
    selection: &SourceSelection,
    account: &mut Account,
) -> Result<SourceFidelity, CompositionError> {
    let parts = checker.declaration(declaration, account)?;
    if parts.anchor != AnchorKind::SyntheticFixture {
        return Err(CompositionError::UnsupportedSourceRule);
    }
    if !wire::same_bytes(
        account,
        Event::SourceAnchorCompare,
        &parts.digest,
        &selection.source_digest(),
    )? || parts.length != selection.source_length()
    {
        return Err(CompositionError::SourceAnchorMismatch);
    }
    let (start, end) = parts.name;
    if !wire::same_bytes(
        account,
        Event::SourceNameCompare,
        &parts.bytes[start..end],
        selection.name_bytes(),
    )? {
        return Err(CompositionError::SourceNameMismatch);
    }
    let facts = checker.structure(parts.structure, account)?;
    let pool = checker.pool;
    let stored = pool.get(parts.structure, account)?;
    if wire::same_bytes(
        account,
        Event::SourceCensusCompare,
        stored,
        selection.structure_bytes(),
    )? {
        return Ok(SourceFidelity {
            declaration,
            structure: parts.structure,
            profile: SYNTHETIC_PROFILE_ID,
            source: selection.source_digest(),
        });
    }
    let source = selection.populations();
    for (index, kind) in OccurrenceKind::ALL.into_iter().enumerate() {
        if source[index] != facts.populations[index] {
            return Err(CompositionError::SourcePopulationMismatch {
                kind,
                source: source[index],
                stored: facts.populations[index],
            });
        }
    }
    Err(CompositionError::SourceContentMismatch)
}

/// Test layout operands: the sizes of the checker's private slot records.
#[cfg(test)]
pub(crate) fn slot_layouts() -> (u64, u64) {
    (
        size_of::<SortSlot<'static>>() as u64,
        size_of::<OperationSlot<'static>>() as u64,
    )
}

/// Independently reconstructs a raw content subject without any producer index or claim.
pub fn reconstruct_content(
    pool: &ContentPool,
    key: Key,
    account: &mut Account,
) -> Result<Receipt, CompositionError> {
    let mut checker = Checker { pool, scratch: 0 };
    let result = checker.structure(key, account).map(|facts| Receipt {
        key,
        populations: facts.populations,
    });
    account.release(checker.scratch);
    result
}

/// Independent template-only inventory entry. This crate-private caller takes a pool already
/// funded by snapshot construction. No builder decode/validation, producer claim or used-only
/// filter is accepted; the re-encoding region and every checker allocation are released on return.
pub(crate) fn reconstruct_template(
    pool: &ContentPool,
    key: Key,
    account: &mut Account,
) -> Result<(), CompositionError> {
    account.charge(Event::CheckerTemplateEnter, Debit::work(1))?;
    let mut checker = Checker { pool, scratch: 0 };
    let result = checker.template(key, account).map(|_| ());
    account.release(checker.scratch);
    result
}
