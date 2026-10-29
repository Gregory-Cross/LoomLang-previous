//! PROPOSED: Full fixed P-A raw retention and derived offset/name-index data, not native import.
use super::{
    CorpusLocator, PaError, PaLimits, RetainedDeclaration, RetainedDeclarationKind as Kind,
    RetainedPaCorpus, WireLine,
};
use crate::g3::{
    G3Limits,
    source::{self, CheckedSource, CtorRec, DeclRec, RecRec, Span, TypeRec},
};
use master_graph_types::composition::SourceAnchor;
use master_graph_types::composition::meter::{Account, Debit, Event, ExternalBound};
use std::mem::{MaybeUninit, size_of};

struct Index {
    lines: Vec<WireLine>,
    declarations: Vec<RetainedDeclaration>,
    grants: [u64; 2],
}

// SOURCE: Logical fixed work regions, including the temporary checked-source descriptor.
// Native compiler-stack/process qualification remains separate; there is no recursive index builder.
const WORK: u64 = (size_of::<Index>()
    + size_of::<CheckedSource<'static>>()
    + size_of::<PaLimits>()
    + size_of::<G3Limits>()
    + size_of::<[u64; 16]>()
    + size_of::<Vec<u8>>()
    + size_of::<Vec<WireLine>>()
    + size_of::<Vec<RetainedDeclaration>>()
    + size_of::<SourceAnchor>()
    + size_of::<MaybeUninit<RetainedDeclaration>>()) as u64;

fn bound(
    a: &mut Account,
    event: Event,
    b: ExternalBound,
    n: u64,
    ceiling: u64,
) -> Result<(), PaError> {
    a.charge_external(event, Debit::work(1), &[(b, n, ceiling)])?;
    Ok(())
}

fn allocate<T>(count: usize, event: Event, a: &mut Account) -> Result<(Vec<T>, u64), PaError> {
    let bytes = (count as u64)
        .checked_mul(size_of::<T>() as u64)
        .ok_or(PaError::Overflow)?;
    a.reserve(event, bytes)?;
    // SOURCE: Fund the helper's vector descriptor before its construction.
    if let Err(r) = a.charge(
        event,
        Debit {
            work: 1,
            output: size_of::<Vec<T>>() as u64,
            ..Debit::NONE
        },
    ) {
        a.release(bytes);
        return Err(r.into());
    }
    let mut items = Vec::new();
    if items.try_reserve_exact(count).is_err() {
        drop(items);
        a.release(bytes);
        return Err(PaError::AllocationFailed { bytes });
    }
    // SOURCE: Never return an owner with a larger visible capacity than its prepaid region.
    if items.capacity() != count {
        drop(items);
        a.release(bytes);
        return Err(PaError::RetentionInvariant);
    }
    Ok((items, bytes))
}

fn drop_index(index: Index, a: &mut Account) {
    // SOURCE: Scalar grant bookkeeping, without a copied/iterated grant array.
    let lines = index.grants[0];
    let declarations = index.grants[1];
    drop(index);
    a.release(lines);
    a.release(declarations);
}

/// SOURCE: Retain the exact full fixture under one caller aggregate account and both explicit profiles.
/// On error all new regions and temporary borrows are dropped/released; input is immutable.
pub fn retain_pa(
    bytes: &[u8],
    limits: &PaLimits,
    g3_limits: &G3Limits,
    a: &mut Account,
) -> Result<RetainedPaCorpus, PaError> {
    a.charge_external(
        Event::PaRawRetain,
        Debit {
            work: 1,
            read: 8,
            compare: 8,
            ..Debit::NONE
        },
        &[(
            ExternalBound::PaRawBytes,
            bytes.len() as u64,
            limits.raw_bytes,
        )],
    )?;
    if bytes.len() as u64 != CorpusLocator::PA.bytes {
        return Err(PaError::Corpus);
    }
    // SOURCE: Fixed-fixture requirements are data denominators, checked before any owned growth.
    bound(
        a,
        Event::PaRecordIndexReserve,
        ExternalBound::PaRecords,
        11_756,
        limits.records,
    )?;
    bound(
        a,
        Event::PaRecordIndexReserve,
        ExternalBound::PaIndexEntries,
        11_756 + 444,
        limits.index_entries,
    )?;
    let borrowed = (bytes.len() as u64)
        .checked_add(WORK)
        .ok_or(PaError::Overflow)?;
    a.reserve(Event::PaSessionBorrow, borrowed)?;
    let result = retain_held(bytes, limits, g3_limits, a);
    a.release(borrowed);
    result
}

fn retain_held(
    bytes: &[u8],
    limits: &PaLimits,
    g3_limits: &G3Limits,
    a: &mut Account,
) -> Result<RetainedPaCorpus, PaError> {
    let header = size_of::<RetainedPaCorpus>() as u64;
    a.reserve(Event::PaRawRetain, header)?;
    if let Err(r) = a.charge(
        Event::PaRawRetain,
        Debit {
            work: 1,
            read: (size_of::<PaLimits>() + size_of::<G3Limits>()) as u64,
            output: header,
            ..Debit::NONE
        },
    ) {
        a.release(header);
        return Err(r.into());
    }
    let mut retained = RetainedPaCorpus {
        raw: Vec::new(),
        lines: Vec::new(),
        declarations: Vec::new(),
        limits: *limits,
        g3_limits: *g3_limits,
        grants: [header, 0, 0, 0],
    };
    let result = (|| {
        // SOURCE: Prepay installation before acquiring a region that must be tracked immediately.
        descriptor_install::<u8>(a)?;
        let (raw, grant) = allocate::<u8>(bytes.len(), Event::PaRawRetain, a)?;
        retained.raw = raw;
        retained.grants[1] = grant;
        let n = bytes.len() as u64;
        a.charge(
            Event::PaRawRetain,
            Debit {
                work: n,
                read: n,
                output: n,
                ..Debit::NONE
            },
        )?;
        // SOURCE: Exactly the preallocated logical length; no later raw growth or mutation API.
        retained.raw.extend_from_slice(bytes);
        // SOURCE: Two moved vector descriptors and two grant words are installed on success.
        let install = (size_of::<Vec<WireLine>>()
            + size_of::<Vec<RetainedDeclaration>>()
            + 2 * size_of::<u64>()) as u64;
        a.charge(
            Event::PaRecordIndexWrite,
            Debit {
                work: 1,
                read: install,
                output: install,
                ..Debit::NONE
            },
        )?;
        let index = build_wire_index(&retained.raw, limits, g3_limits, a)?;
        retained.lines = index.lines;
        retained.declarations = index.declarations;
        retained.grants[2] = index.grants[0];
        retained.grants[3] = index.grants[1];
        Ok(())
    })();
    match result {
        Ok(()) => Ok(retained),
        Err(e) => {
            release_retained(retained, a);
            Err(e)
        }
    }
}

/// SOURCE: Consume the owner before releasing its prepaid regions, even after a first refusal.
pub fn release_retained(retained: RetainedPaCorpus, a: &mut Account) {
    // SOURCE: No aggregate construction is required after a possible first refusal.
    let header = retained.grants[0];
    let raw = retained.grants[1];
    let lines = retained.grants[2];
    let declarations = retained.grants[3];
    drop(retained);
    a.release(header);
    a.release(raw);
    a.release(lines);
    a.release(declarations);
}

fn validate_full_population(s: &CheckedSource<'_>, a: &mut Account) -> Result<(), PaError> {
    // SOURCE: No cardinality array. The by-value anchor getter has one funded descriptor copy.
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: 13,
            read: 10 * 8 + 32 + 8 + size_of::<SourceAnchor>() as u64,
            compare: 2 * (10 * 8 + 32 + 8),
            output: size_of::<SourceAnchor>() as u64,
            ..Debit::NONE
        },
    )?;
    let anchor = s.anchor();
    // SOURCE: Decoded names/levels include the implicit anonymous/zero entries.
    if s.lines() != 11_756
        || s.names().len() != 1_920
        || s.levels().len() != 25
        || s.exprs().len() != 9_484
        || s.decls().len() != 328
        || s.decl_lines().len() != 328
        || s.declared().len() != 444
        || s.types().len() != 50
        || s.ctors().len() != 64
        || s.recs().len() != 52
        || anchor.length != CorpusLocator::PA.bytes
        || anchor.digest != CorpusLocator::PA.sha256
    {
        return Err(PaError::Corpus);
    }
    Ok(())
}

fn build_wire_index(
    raw: &[u8],
    limits: &PaLimits,
    g3_limits: &G3Limits,
    a: &mut Account,
) -> Result<Index, PaError> {
    let source = source::admit(raw, g3_limits, a).map_err(PaError::from)?;
    let result = index_checked(&source, limits, a);
    // SOURCE: The temporary borrow/arenas end before the caller can move the owned raw buffer.
    source.release(a);
    result
}

fn index_checked(
    source: &CheckedSource<'_>,
    limits: &PaLimits,
    a: &mut Account,
) -> Result<Index, PaError> {
    validate_full_population(source, a)?;
    let line_count = usize::try_from(source.lines()).map_err(|_| PaError::Overflow)?;
    let declaration_count = source.declared().len();
    let entries = source
        .lines()
        .checked_add(declaration_count as u64)
        .ok_or(PaError::Overflow)?;
    bound(
        a,
        Event::PaRecordIndexReserve,
        ExternalBound::PaRecords,
        source.lines(),
        limits.records,
    )?;
    bound(
        a,
        Event::PaRecordIndexReserve,
        ExternalBound::PaIndexEntries,
        entries,
        limits.index_entries,
    )?;
    a.charge(
        Event::PaRecordIndexWrite,
        Debit {
            work: 1,
            output: size_of::<Index>() as u64,
            ..Debit::NONE
        },
    )?;
    let mut index = Index {
        lines: Vec::new(),
        declarations: Vec::new(),
        grants: [0, 0],
    };
    let result = (|| {
        descriptor_install::<WireLine>(a)?;
        let (lines, grant) = allocate::<WireLine>(line_count, Event::PaRecordIndexReserve, a)?;
        index.lines = lines;
        index.grants[0] = grant;
        let raw = source.bytes();
        let n = raw.len() as u64;
        a.charge(
            Event::PaRecordIndexRead,
            Debit {
                work: n,
                read: n,
                compare: n,
                ..Debit::NONE
            },
        )?;
        let mut start = 0_usize;
        for (at, &byte) in raw.iter().enumerate() {
            if byte != b'\n' {
                continue;
            }
            if index.lines.len() >= line_count {
                return Err(PaError::RetentionInvariant);
            }
            let end = at.checked_add(1).ok_or(PaError::Overflow)?;
            let start_u32 = u32::try_from(start).map_err(|_| PaError::Overflow)?;
            let len_u32 = u32::try_from(end - start).map_err(|_| PaError::Overflow)?;
            a.charge(
                Event::PaRecordIndexWrite,
                Debit {
                    work: 1,
                    output: size_of::<WireLine>() as u64,
                    ..Debit::NONE
                },
            )?;
            // SOURCE: Construct directly after the grant; no earlier named WireLine workspace.
            index.lines.push(WireLine {
                start: start_u32,
                len: len_u32,
            });
            start = end;
        }
        if start != raw.len() || index.lines.len() != line_count {
            return Err(PaError::RetentionInvariant);
        }
        descriptor_install::<RetainedDeclaration>(a)?;
        let (declarations, grant) =
            allocate::<RetainedDeclaration>(declaration_count, Event::PaRecordIndexReserve, a)?;
        index.declarations = declarations;
        index.grants[1] = grant;
        for block in 0..source.decls().len() {
            a.charge(
                Event::PaRecordIndexRead,
                Debit {
                    work: 1,
                    read: (size_of::<DeclRec>() + 4) as u64,
                    ..Debit::NONE
                },
            )?;
            let line = source.decl_lines()[block];
            if line == 0 || line as usize > line_count {
                return Err(PaError::RetentionInvariant);
            }
            let record = source
                .decls()
                .get(block)
                .ok_or(PaError::RetentionInvariant)?;
            let b = u32::try_from(block).map_err(|_| PaError::Overflow)?;
            match record {
                DeclRec::Axiom { name, .. } => push(
                    &mut index,
                    declaration_count,
                    *name,
                    line,
                    b,
                    0,
                    Kind::Axiom,
                    a,
                )?,
                DeclRec::Def { name, .. } => push(
                    &mut index,
                    declaration_count,
                    *name,
                    line,
                    b,
                    0,
                    Kind::Definition,
                    a,
                )?,
                DeclRec::Thm { name, .. } => push(
                    &mut index,
                    declaration_count,
                    *name,
                    line,
                    b,
                    0,
                    Kind::Theorem,
                    a,
                )?,
                DeclRec::Opaque { name, .. } => push(
                    &mut index,
                    declaration_count,
                    *name,
                    line,
                    b,
                    0,
                    Kind::Opaque,
                    a,
                )?,
                DeclRec::Quot { name, .. } => push(
                    &mut index,
                    declaration_count,
                    *name,
                    line,
                    b,
                    0,
                    Kind::Quotient,
                    a,
                )?,
                DeclRec::Inductive { types, ctors, recs } => {
                    // SOURCE: Three borrowed spans, not an owned tuple iteration array.
                    push_group(
                        source,
                        &mut index,
                        declaration_count,
                        types,
                        Kind::Inductive,
                        size_of::<TypeRec>(),
                        line,
                        b,
                        a,
                    )?;
                    push_group(
                        source,
                        &mut index,
                        declaration_count,
                        ctors,
                        Kind::Constructor,
                        size_of::<CtorRec>(),
                        line,
                        b,
                        a,
                    )?;
                    push_group(
                        source,
                        &mut index,
                        declaration_count,
                        recs,
                        Kind::Recursor,
                        size_of::<RecRec>(),
                        line,
                        b,
                        a,
                    )?;
                }
            }
        }
        if index.declarations.len() != declaration_count {
            return Err(PaError::RetentionInvariant);
        }
        // SOURCE: In-place metered insertion sort; no hidden stable-sort allocation or display key.
        let width = size_of::<RetainedDeclaration>() as u64;
        for at in 1..index.declarations.len() {
            let mut j = at;
            while j > 0 {
                a.charge(
                    Event::PaRecordIndexRead,
                    Debit {
                        work: 1,
                        read: 2 * width,
                        compare: 8,
                        ..Debit::NONE
                    },
                )?;
                match index.declarations[j - 1]
                    .name
                    .cmp(&index.declarations[j].name)
                {
                    std::cmp::Ordering::Less => break,
                    std::cmp::Ordering::Equal => return Err(PaError::RetentionInvariant),
                    std::cmp::Ordering::Greater => {}
                }
                a.charge(
                    Event::PaRecordIndexWrite,
                    Debit {
                        work: 1,
                        // SOURCE: Pinned ptr::swap: x->scratch, y->x, scratch->y.
                        read: 3 * width,
                        output: 3 * width,
                        ..Debit::NONE
                    },
                )?;
                index.declarations.swap(j - 1, j);
                j -= 1;
            }
        }
        for (i, expected) in source.declared().iter().enumerate() {
            a.charge(
                Event::PaPackageCompare,
                Debit {
                    work: 1,
                    read: width + 4,
                    compare: 8,
                    ..Debit::NONE
                },
            )?;
            if index.declarations[i].name != *expected {
                return Err(PaError::RetentionInvariant);
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => Ok(index),
        Err(e) => {
            drop_index(index, a);
            Err(e)
        }
    }
}

fn push(
    index: &mut Index,
    count: usize,
    name: u32,
    wire_line: u32,
    block: u32,
    member: u32,
    kind: Kind,
    a: &mut Account,
) -> Result<(), PaError> {
    if index.declarations.len() >= count {
        return Err(PaError::RetentionInvariant);
    }
    a.charge(
        Event::PaRecordIndexWrite,
        Debit {
            work: 1,
            output: size_of::<RetainedDeclaration>() as u64,
            ..Debit::NONE
        },
    )?;
    index.declarations.push(RetainedDeclaration {
        name,
        wire_line,
        block,
        member,
        kind,
    });
    Ok(())
}

fn descriptor_install<T>(a: &mut Account) -> Result<(), PaError> {
    let bytes = (size_of::<Vec<T>>() + size_of::<u64>()) as u64;
    a.charge(
        Event::PaRecordIndexWrite,
        Debit {
            work: 1,
            read: bytes,
            output: bytes,
            ..Debit::NONE
        },
    )?;
    Ok(())
}

fn push_group(
    source: &CheckedSource<'_>,
    index: &mut Index,
    count: usize,
    span: &Span,
    kind: Kind,
    layout: usize,
    line: u32,
    block: u32,
    a: &mut Account,
) -> Result<(), PaError> {
    for member in 0..span.len {
        a.charge(
            Event::PaRecordIndexRead,
            Debit {
                work: 1,
                read: layout as u64,
                ..Debit::NONE
            },
        )?;
        let at = span.start.checked_add(member).ok_or(PaError::Overflow)? as usize;
        let name = match kind {
            Kind::Inductive => source.types().get(at).map(|x| x.name),
            Kind::Constructor => source.ctors().get(at).map(|x| x.name),
            Kind::Recursor => source.recs().get(at).map(|x| x.name),
            _ => None,
        }
        .ok_or(PaError::RetentionInvariant)?;
        push(index, count, name, line, block, member, kind, a)?;
    }
    Ok(())
}
