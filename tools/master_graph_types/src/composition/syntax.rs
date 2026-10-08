//! Typed MG-COMP-1 records (WIRE_FORMAT sections 2 to 4): construction input, the canonical encoding
//! and the builder's priced decoder.
//!
//! Records hold only what the grammar holds: no display names in templates, no structure reference
//! in a template or structure body, no parent, extension, map or proof field.

use std::mem::size_of;

use super::meter::{Account, CounterId, Debit, Event};
use super::storage;
use super::wire::{
    self, Body, DIGEST_BYTES, Domain, Key, Reader, Sink, put_count, put_reference, put_u8, put_u32,
    put_u64,
};
use super::{CompositionError, TagField};

/// Exact scoped universe syntax. `Max(u, v)` is not `Max(v, u)`; nothing is normalized.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Universe {
    Zero,
    Succ(Box<Universe>),
    Param(u32),
    Max(Box<Universe>, Box<Universe>),
    IMax(Box<Universe>, Box<Universe>),
}

/// Source application convention, kept even at arity zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convention {
    Curried,
    Tupled,
}

impl Convention {
    pub const fn tag(self) -> u8 {
        match self {
            Convention::Curried => 1,
            Convention::Tupled => 2,
        }
    }

    fn from_tag(tag: u8) -> Result<Convention, CompositionError> {
        match tag {
            1 => Ok(Convention::Curried),
            2 => Ok(Convention::Tupled),
            other => Err(CompositionError::InvalidTag {
                field: TagField::Convention,
                value: u64::from(other),
            }),
        }
    }
}

/// Argument and result sorts address the template's formal-sort vector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub arguments: Vec<u32>,
    pub result: u32,
    pub convention: Convention,
}

/// A first-order term: a quantified variable or an application of a formal operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Var(u32),
    App(u32, Vec<Term>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortTemplate {
    pub universe_parameters: u32,
    pub universe: Universe,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationTemplate {
    pub universe_parameters: u32,
    pub sorts: Vec<Universe>,
    pub signature: Signature,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LawTemplate {
    pub universe_parameters: u32,
    pub sorts: Vec<Universe>,
    pub operations: Vec<Signature>,
    pub variables: Vec<u32>,
    pub left: Term,
    pub right: Term,
}

/// Reusable content: closed over its numbered parameters, with no owner structure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Template {
    Sort(SortTemplate),
    Operation(OperationTemplate),
    Law(LawTemplate),
}

impl Template {
    pub fn domain(&self) -> Domain {
        match self {
            Template::Sort(_) => Domain::SortTemplate,
            Template::Operation(_) => Domain::OperationTemplate,
            Template::Law(_) => Domain::LawTemplate,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortOccurrence {
    pub template: Key,
    pub universes: Vec<Universe>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationOccurrence {
    pub template: Key,
    pub universes: Vec<Universe>,
    pub sorts: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LawOccurrence {
    pub template: Key,
    pub universes: Vec<Universe>,
    pub sorts: Vec<u32>,
    pub operations: Vec<u32>,
}

/// Direct content: the complete ordered sort, operation and law occurrences and every binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Structure {
    pub universe_parameters: u32,
    pub sorts: Vec<SortOccurrence>,
    pub operations: Vec<OperationOccurrence>,
    pub laws: Vec<LawOccurrence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameSegment {
    Text(String),
    Number(u64),
}

/// A structured name: typed segments, never a joined string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub segments: Vec<NameSegment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorKind {
    ForeignExport,
    LocalSource,
    SyntheticFixture,
}

impl AnchorKind {
    pub const fn tag(self) -> u8 {
        match self {
            AnchorKind::ForeignExport => 0,
            AnchorKind::LocalSource => 1,
            AnchorKind::SyntheticFixture => 2,
        }
    }

    fn from_tag(tag: u8) -> Result<AnchorKind, CompositionError> {
        match tag {
            0 => Ok(AnchorKind::ForeignExport),
            1 => Ok(AnchorKind::LocalSource),
            2 => Ok(AnchorKind::SyntheticFixture),
            other => Err(CompositionError::InvalidTag {
                field: TagField::SourceAnchor,
                value: u64::from(other),
            }),
        }
    }
}

/// The SHA-256 and length of the exact source artifact bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceAnchor {
    pub kind: AnchorKind,
    pub digest: [u8; DIGEST_BYTES],
    pub length: u64,
}

impl SourceAnchor {
    /// Anchors exact source bytes, priced as one `SourceAnchorHash` event that reads and hashes the
    /// whole input (W 1, R n, H n).
    pub fn of(
        kind: AnchorKind,
        source: &[u8],
        account: &mut Account,
    ) -> Result<SourceAnchor, CompositionError> {
        let digest = wire::hash_input(account, Event::SourceAnchorHash, source)?;
        Ok(SourceAnchor {
            kind,
            digest,
            length: source.len() as u64,
        })
    }
}

/// A catalogue binding of a source anchor and name to structure content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub source: SourceAnchor,
    pub name: Name,
    pub structure: Key,
}

/// A value whose heap footprint stays live in an account until it is released.
#[derive(Debug)]
pub struct Charged<T> {
    value: T,
    footprint: u64,
}

impl<T> Charged<T> {
    pub(crate) fn new(value: T, footprint: u64) -> Charged<T> {
        Charged { value, footprint }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn footprint(&self) -> u64 {
        self.footprint
    }

    pub fn release(self, account: &mut Account) {
        account.release(self.footprint);
    }

    /// Hands the value to the caller together with its still-held reservation. The live bytes stay
    /// charged until the caller releases the reservation, after the value is gone.
    pub fn into_parts(self) -> (T, Reservation) {
        (
            self.value,
            Reservation {
                bytes: self.footprint,
            },
        )
    }
}

/// Live bytes still held in an account for a value handed out by `Charged::into_parts`. Only an
/// explicit `release` returns them; dropping a reservation keeps them charged (an overcount, never
/// an undercount).
#[must_use = "a reservation holds live bytes until it is released"]
#[derive(Debug, PartialEq, Eq)]
pub struct Reservation {
    bytes: u64,
}

impl Reservation {
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Releases the held bytes. Call it only after the value it covered is disposed of.
    pub fn release(self, account: &mut Account) {
        account.release(self.bytes);
    }
}

fn emit_universe<S: Sink>(
    sink: &mut S,
    universe: &Universe,
    depth: u64,
) -> Result<(), CompositionError> {
    sink.node(&[(CounterId::Depth, depth)])?;
    match universe {
        Universe::Zero => {
            put_u8(sink, 0);
            Ok(())
        }
        Universe::Succ(inner) => {
            put_u8(sink, 1);
            emit_universe(sink, inner, depth + 1)
        }
        Universe::Param(index) => {
            put_u8(sink, 2);
            put_u32(sink, *index);
            Ok(())
        }
        Universe::Max(left, right) => {
            put_u8(sink, 3);
            emit_universe(sink, left, depth + 1)?;
            emit_universe(sink, right, depth + 1)
        }
        Universe::IMax(left, right) => {
            put_u8(sink, 4);
            emit_universe(sink, left, depth + 1)?;
            emit_universe(sink, right, depth + 1)
        }
    }
}

fn emit_universes<S: Sink>(sink: &mut S, universes: &[Universe]) -> Result<(), CompositionError> {
    put_count(sink, universes.len());
    for universe in universes {
        emit_universe(sink, universe, 1)?;
    }
    Ok(())
}

fn emit_indices<S: Sink>(sink: &mut S, indices: &[u32]) {
    put_count(sink, indices.len());
    for index in indices {
        put_u32(sink, *index);
    }
}

fn emit_signature<S: Sink>(sink: &mut S, signature: &Signature) -> Result<(), CompositionError> {
    sink.node(&[])?;
    emit_indices(sink, &signature.arguments);
    put_u32(sink, signature.result);
    put_u8(sink, signature.convention.tag());
    Ok(())
}

fn emit_term<S: Sink>(
    sink: &mut S,
    term: &Term,
    depth: u64,
    count: &mut u64,
) -> Result<(), CompositionError> {
    *count += 1;
    sink.node(&[(CounterId::Depth, depth), (CounterId::TermNodes, *count)])?;
    match term {
        Term::Var(index) => {
            put_u8(sink, 0);
            put_u32(sink, *index);
            Ok(())
        }
        Term::App(operation, arguments) => {
            put_u8(sink, 1);
            put_u32(sink, *operation);
            put_count(sink, arguments.len());
            for argument in arguments {
                emit_term(sink, argument, depth + 1, count)?;
            }
            Ok(())
        }
    }
}

impl Body for Template {
    fn emit<S: Sink>(&self, sink: &mut S) -> Result<(), CompositionError> {
        sink.node(&[])?;
        match self {
            Template::Sort(template) => {
                put_u32(sink, template.universe_parameters);
                emit_universe(sink, &template.universe, 1)
            }
            Template::Operation(template) => {
                put_u32(sink, template.universe_parameters);
                emit_universes(sink, &template.sorts)?;
                emit_signature(sink, &template.signature)
            }
            Template::Law(template) => {
                put_u32(sink, template.universe_parameters);
                emit_universes(sink, &template.sorts)?;
                put_count(sink, template.operations.len());
                for signature in &template.operations {
                    emit_signature(sink, signature)?;
                }
                emit_indices(sink, &template.variables);
                emit_term(sink, &template.left, 1, &mut 0)?;
                emit_term(sink, &template.right, 1, &mut 0)
            }
        }
    }
}

impl Body for Structure {
    fn emit<S: Sink>(&self, sink: &mut S) -> Result<(), CompositionError> {
        sink.node(&[])?;
        put_u32(sink, self.universe_parameters);
        put_count(sink, self.sorts.len());
        for occurrence in &self.sorts {
            sink.node(&[])?;
            put_reference(sink, occurrence.template);
            emit_universes(sink, &occurrence.universes)?;
        }
        put_count(sink, self.operations.len());
        for occurrence in &self.operations {
            sink.node(&[])?;
            put_reference(sink, occurrence.template);
            emit_universes(sink, &occurrence.universes)?;
            emit_indices(sink, &occurrence.sorts);
        }
        put_count(sink, self.laws.len());
        for occurrence in &self.laws {
            sink.node(&[])?;
            put_reference(sink, occurrence.template);
            emit_universes(sink, &occurrence.universes)?;
            emit_indices(sink, &occurrence.sorts);
            emit_indices(sink, &occurrence.operations);
        }
        Ok(())
    }
}

impl Body for Declaration {
    fn emit<S: Sink>(&self, sink: &mut S) -> Result<(), CompositionError> {
        sink.node(&[])?;
        put_u8(sink, self.source.kind.tag());
        sink.put(&self.source.digest);
        put_u64(sink, self.source.length);
        put_count(sink, self.name.segments.len());
        for segment in &self.name.segments {
            sink.node(&[])?;
            match segment {
                NameSegment::Text(text) => {
                    put_u8(sink, 0);
                    put_count(sink, text.len());
                    sink.put(text.as_bytes());
                }
                NameSegment::Number(number) => {
                    put_u8(sink, 1);
                    put_u64(sink, *number);
                }
            }
        }
        put_reference(sink, self.structure);
        Ok(())
    }
}

/// Minimum encoded sizes of vector items, used to refuse impossible counts before allocation.
const MIN_UNIVERSE: u64 = 1;
const MIN_INDEX: u64 = 4;
const MIN_SIGNATURE: u64 = 8 + 4 + 1;
const MIN_TERM: u64 = 1 + 4;
const MIN_SORT_OCCURRENCE: u64 = 34 + 8;
const MIN_OPERATION_OCCURRENCE: u64 = 34 + 8 + 8;
const MIN_LAW_OCCURRENCE: u64 = 34 + 8 + 8 + 8;
const MIN_NAME_SEGMENT: u64 = 1 + 8;

/// The builder's decoder.
///
/// - Every read is priced: R per byte and W per read (`DecodeRead`).
/// - Every heap allocation is priced from its layout (`size_of`) before it is made (`DecodeReserve`).
/// - Every element written into an allocation is priced as output before the write (`DecodePush`,
///   `DecodeBoxWrite`, `DecodeTextCopy`).
///
/// The reserved total is the decoded value's footprint. On any error the whole footprint is released,
/// and the allowance stays spent.
struct Decoder<'a> {
    reader: Reader<'a>,
    footprint: u64,
}

impl<'a> Decoder<'a> {
    fn new(bytes: &'a [u8]) -> Decoder<'a> {
        Decoder {
            reader: Reader::new(bytes, Event::DecodeRead),
            footprint: 0,
        }
    }

    fn finish<T>(
        self,
        result: Result<T, CompositionError>,
        account: &mut Account,
    ) -> Result<Charged<T>, CompositionError> {
        let checked = result.and_then(|value| {
            self.reader.finish()?;
            Ok(value)
        });
        match checked {
            Ok(value) => Ok(Charged::new(value, self.footprint)),
            Err(error) => {
                account.release(self.footprint);
                Err(error)
            }
        }
    }

    fn reserve(&mut self, account: &mut Account, bytes: u64) -> Result<(), CompositionError> {
        account.reserve(Event::DecodeReserve, bytes)?;
        self.footprint += bytes;
        Ok(())
    }

    fn vector<T>(&mut self, account: &mut Account, count: u64) -> Result<Vec<T>, CompositionError> {
        let bytes = count.saturating_mul(size_of::<T>() as u64);
        self.reserve(account, bytes)?;
        let mut items = Vec::new();
        if !storage::reserve_exact(&mut items, count as usize) {
            return Err(CompositionError::AllocationFailed { bytes });
        }
        Ok(items)
    }

    /// Prices one element written into a reserved vector (W 1, O `size_of::<T>()`), then writes it.
    /// The vector's capacity was reserved for its full count, so it never grows.
    fn push<T>(account: &mut Account, items: &mut Vec<T>, item: T) -> Result<(), CompositionError> {
        account.charge(
            Event::DecodePush,
            Debit {
                work: 1,
                output: size_of::<T>() as u64,
                ..Debit::NONE
            },
        )?;
        items.push(item);
        Ok(())
    }

    /// Prices a universe node's storage (A, L) and its write (O), then allocates it fallibly.
    fn boxed(
        &mut self,
        account: &mut Account,
        universe: Universe,
    ) -> Result<Box<Universe>, CompositionError> {
        let bytes = size_of::<Universe>() as u64;
        self.reserve(account, bytes)?;
        account.charge(
            Event::DecodeBoxWrite,
            Debit {
                work: 1,
                output: bytes,
                ..Debit::NONE
            },
        )?;
        storage::try_box(universe).ok_or(CompositionError::AllocationFailed { bytes })
    }

    fn universe(
        &mut self,
        account: &mut Account,
        depth: u64,
    ) -> Result<Universe, CompositionError> {
        account.charge_shaped(
            Event::DecodeShape,
            Debit::NONE,
            &[(CounterId::Depth, depth)],
        )?;
        match self.reader.u8(account)? {
            0 => Ok(Universe::Zero),
            1 => {
                let inner = self.universe(account, depth + 1)?;
                Ok(Universe::Succ(self.boxed(account, inner)?))
            }
            2 => Ok(Universe::Param(self.reader.u32(account)?)),
            3 => {
                let (left, right) = self.pair(account, depth)?;
                Ok(Universe::Max(left, right))
            }
            4 => {
                let (left, right) = self.pair(account, depth)?;
                Ok(Universe::IMax(left, right))
            }
            tag => Err(CompositionError::InvalidTag {
                field: TagField::Universe,
                value: u64::from(tag),
            }),
        }
    }

    fn pair(
        &mut self,
        account: &mut Account,
        depth: u64,
    ) -> Result<(Box<Universe>, Box<Universe>), CompositionError> {
        let left = self.universe(account, depth + 1)?;
        let left = self.boxed(account, left)?;
        let right = self.universe(account, depth + 1)?;
        let right = self.boxed(account, right)?;
        Ok((left, right))
    }

    fn universes(&mut self, account: &mut Account) -> Result<Vec<Universe>, CompositionError> {
        let count = self.reader.count(account, MIN_UNIVERSE)?;
        let mut universes = self.vector(account, count)?;
        for _ in 0..count {
            let universe = self.universe(account, 1)?;
            Decoder::push(account, &mut universes, universe)?;
        }
        Ok(universes)
    }

    fn indices(&mut self, account: &mut Account) -> Result<Vec<u32>, CompositionError> {
        let count = self.reader.count(account, MIN_INDEX)?;
        let mut indices = self.vector(account, count)?;
        for _ in 0..count {
            let index = self.reader.u32(account)?;
            Decoder::push(account, &mut indices, index)?;
        }
        Ok(indices)
    }

    fn signature(&mut self, account: &mut Account) -> Result<Signature, CompositionError> {
        let arguments = self.indices(account)?;
        let result = self.reader.u32(account)?;
        let convention = Convention::from_tag(self.reader.u8(account)?)?;
        Ok(Signature {
            arguments,
            result,
            convention,
        })
    }

    fn term(
        &mut self,
        account: &mut Account,
        depth: u64,
        count: &mut u64,
    ) -> Result<Term, CompositionError> {
        *count += 1;
        account.charge_shaped(
            Event::DecodeShape,
            Debit::NONE,
            &[(CounterId::Depth, depth), (CounterId::TermNodes, *count)],
        )?;
        match self.reader.u8(account)? {
            0 => Ok(Term::Var(self.reader.u32(account)?)),
            1 => {
                let operation = self.reader.u32(account)?;
                let arity = self.reader.count(account, MIN_TERM)?;
                let mut arguments = self.vector(account, arity)?;
                for _ in 0..arity {
                    let argument = self.term(account, depth + 1, count)?;
                    Decoder::push(account, &mut arguments, argument)?;
                }
                Ok(Term::App(operation, arguments))
            }
            tag => Err(CompositionError::InvalidTag {
                field: TagField::Term,
                value: u64::from(tag),
            }),
        }
    }

    fn template(&mut self, account: &mut Account) -> Result<Template, CompositionError> {
        let domain = wire::read_header(&mut self.reader, account)?;
        match domain {
            Domain::SortTemplate => {
                let universe_parameters = self.reader.u32(account)?;
                let universe = self.universe(account, 1)?;
                Ok(Template::Sort(SortTemplate {
                    universe_parameters,
                    universe,
                }))
            }
            Domain::OperationTemplate => {
                let universe_parameters = self.reader.u32(account)?;
                let sorts = self.universes(account)?;
                let signature = self.signature(account)?;
                Ok(Template::Operation(OperationTemplate {
                    universe_parameters,
                    sorts,
                    signature,
                }))
            }
            Domain::LawTemplate => {
                let universe_parameters = self.reader.u32(account)?;
                let sorts = self.universes(account)?;
                let count = self.reader.count(account, MIN_SIGNATURE)?;
                let mut operations = self.vector(account, count)?;
                for _ in 0..count {
                    let signature = self.signature(account)?;
                    Decoder::push(account, &mut operations, signature)?;
                }
                let variables = self.indices(account)?;
                let left = self.term(account, 1, &mut 0)?;
                let right = self.term(account, 1, &mut 0)?;
                Ok(Template::Law(LawTemplate {
                    universe_parameters,
                    sorts,
                    operations,
                    variables,
                    left,
                    right,
                }))
            }
            found => Err(CompositionError::UnexpectedDomain { found }),
        }
    }

    fn structure(&mut self, account: &mut Account) -> Result<Structure, CompositionError> {
        let domain = wire::read_header(&mut self.reader, account)?;
        if domain != Domain::Structure {
            return Err(CompositionError::UnexpectedDomain { found: domain });
        }
        let universe_parameters = self.reader.u32(account)?;
        let count = self.reader.count(account, MIN_SORT_OCCURRENCE)?;
        let mut sorts = self.vector(account, count)?;
        for _ in 0..count {
            let template = self.reader.reference(account, Domain::SortTemplate)?;
            let universes = self.universes(account)?;
            let occurrence = SortOccurrence {
                template,
                universes,
            };
            Decoder::push(account, &mut sorts, occurrence)?;
        }
        let count = self.reader.count(account, MIN_OPERATION_OCCURRENCE)?;
        let mut operations = self.vector(account, count)?;
        for _ in 0..count {
            let template = self.reader.reference(account, Domain::OperationTemplate)?;
            let universes = self.universes(account)?;
            let sorts = self.indices(account)?;
            let occurrence = OperationOccurrence {
                template,
                universes,
                sorts,
            };
            Decoder::push(account, &mut operations, occurrence)?;
        }
        let count = self.reader.count(account, MIN_LAW_OCCURRENCE)?;
        let mut laws = self.vector(account, count)?;
        for _ in 0..count {
            let template = self.reader.reference(account, Domain::LawTemplate)?;
            let universes = self.universes(account)?;
            let sorts = self.indices(account)?;
            let operations = self.indices(account)?;
            let occurrence = LawOccurrence {
                template,
                universes,
                sorts,
                operations,
            };
            Decoder::push(account, &mut laws, occurrence)?;
        }
        Ok(Structure {
            universe_parameters,
            sorts,
            operations,
            laws,
        })
    }

    fn declaration(&mut self, account: &mut Account) -> Result<Declaration, CompositionError> {
        let domain = wire::read_header(&mut self.reader, account)?;
        if domain != Domain::Declaration {
            return Err(CompositionError::UnexpectedDomain { found: domain });
        }
        let kind = AnchorKind::from_tag(self.reader.u8(account)?)?;
        let digest = self.reader.digest(account)?;
        let length = self.reader.u64(account)?;
        let count = self.reader.count(account, MIN_NAME_SEGMENT)?;
        let mut segments = self.vector(account, count)?;
        for _ in 0..count {
            let segment = match self.reader.u8(account)? {
                0 => {
                    let size = self.reader.count(account, 1)?;
                    // The read (R n) covers validation; the copy rereads the input (R n again).
                    let bytes = self.reader.take(account, size as usize)?;
                    account.charge(Event::DecodeTextValidate, Debit::work(size))?;
                    let text =
                        std::str::from_utf8(bytes).map_err(|_| CompositionError::InvalidUtf8)?;
                    self.reserve(account, size)?;
                    account.charge(
                        Event::DecodeTextCopy,
                        Debit {
                            work: 1,
                            read: size,
                            output: size,
                            ..Debit::NONE
                        },
                    )?;
                    let mut owned = String::new();
                    if !storage::reserve_text(&mut owned, text.len()) {
                        return Err(CompositionError::AllocationFailed { bytes: size });
                    }
                    owned.push_str(text);
                    NameSegment::Text(owned)
                }
                1 => NameSegment::Number(self.reader.u64(account)?),
                tag => {
                    return Err(CompositionError::InvalidTag {
                        field: TagField::NameSegment,
                        value: u64::from(tag),
                    });
                }
            };
            Decoder::push(account, &mut segments, segment)?;
        }
        let structure = self.reader.reference(account, Domain::Structure)?;
        Ok(Declaration {
            source: SourceAnchor {
                kind,
                digest,
                length,
            },
            name: Name { segments },
            structure,
        })
    }
}

/// Decodes one template object (0101, 0102 or 0103). The builder checks it with `validate_template`.
pub fn decode_template(
    bytes: &[u8],
    account: &mut Account,
) -> Result<Charged<Template>, CompositionError> {
    let mut decoder = Decoder::new(bytes);
    let result = decoder.template(account);
    decoder.finish(result, account)
}

/// Decodes one structure object (0104).
pub fn decode_structure(
    bytes: &[u8],
    account: &mut Account,
) -> Result<Charged<Structure>, CompositionError> {
    let mut decoder = Decoder::new(bytes);
    let result = decoder.structure(account);
    decoder.finish(result, account)
}

/// Decodes one declaration object (0106).
pub fn decode_declaration(
    bytes: &[u8],
    account: &mut Account,
) -> Result<Charged<Declaration>, CompositionError> {
    let mut decoder = Decoder::new(bytes);
    let result = decoder.declaration(account);
    decoder.finish(result, account)
}
