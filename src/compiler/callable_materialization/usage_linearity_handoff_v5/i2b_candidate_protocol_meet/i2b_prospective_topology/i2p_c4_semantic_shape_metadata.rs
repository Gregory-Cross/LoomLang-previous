//! S4-META-01 (C4 Slice 4, H-META): the selected early semantic-shape metadata
//! `(f, fP, Nobj, Smax)` of one semantic object table, derived by a forward
//! pass and by an independent reverse pass and compared (DC12-6 R1
//! BINDING_SHEET_R1.md:228-261; LOOM_C4_SLICE4_ENTRY_SELECTIONS_2026-10-05.md:73-77).
//!
//! Private and metered. The R0 caller wire holds its production entrance on
//! U03; M2 diagnostic callers can observe it. It is a conservative fallback convention, not a
//! semantic validator: a missing, self or larger-ID child contributes C, a
//! Callable is atomic and its protocol is never read, and unused roots are not
//! validated. Every effect is covered by a named charge family (`meta ...`)
//! charged before it; requested heap storage is admitted by an explicit
//! allowance before each fallible allocation, and every container is released
//! on every path.
//!
//! Independence (R1). The forward pass reads objects with `compound`, adds with
//! `capped` and aggregates with `finalize`. The reverse pass has its own object
//! reader, its own addition, its own tally, its own header and its own census,
//! written from the selected definition, and shares no helper with the forward
//! pass; only the charge and storage plumbing (`named_charge`, `funded`) is
//! common, and neither decides a value. A fault in one pass's semantics shows
//! as a mismatch at comparison (see the fault controls).

use crate::compiler::callable_materialization::usage_linearity_handoff_v5::I1Error;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{
    AuthorityObservationV1, AuthorityWorkV1,
};
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::named_charge;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::SemanticObjectId;
use cranelift_entity::{EntityRef, PrimaryMap};

/// B (selection record :73-74).
pub(super) const META_BOUND: u64 = 1_048_576;
/// The saturation sentinel C = B + 1.
pub(super) const META_SATURATED: u64 = META_BOUND + 1;

/// The four retained scalars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SourceShapeMetadataV1 {
    /// Maximum Product/Sum width; 0 for an empty table or no compound.
    pub(super) f: u64,
    /// Maximum Product width.
    pub(super) fp: u64,
    /// Number of present object entries.
    pub(super) nobj: u64,
    /// Maximum capped size; 0 only for the empty table.
    pub(super) smax: u64,
}

/// One reverse-pass frame: an object whose child positions are being summed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ReverseFrame {
    object_ordinal: usize,
    next_child_ordinal: usize,
    accumulator: u64,
}

/// The borrowed object table; it stays owned by its predecessor.
pub(super) type ObjectTable = PrimaryMap<SemanticObjectId, SemanticObject>;

/// Private typed failures. None has a public signature or canonical encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super::super::super) enum MetaErrorV1 {
    /// A refused or failed metered charge, as the observer reports it.
    Observed(I1Error),
    /// The storage allowance refused a request before allocation.
    Storage {
        requested: usize,
        live: usize,
        limit: usize,
    },
    /// Checked arithmetic or extent conversion failed.
    Arithmetic(&'static str),
    /// The fallible allocation failed after the allowance admitted it.
    Allocation,
    /// An enumerated key disagrees with its slot ordinal, or is absent.
    KeyAssociation,
    /// The finalized population disagrees with the source header.
    Census,
    /// The two derivations disagree, or derive from different sources.
    Mismatch(MetaFieldV1),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super::super) enum MetaFieldV1 {
    Source,
    Mode,
    Nobj,
    F,
    Fp,
    Smax,
}

impl From<I1Error> for MetaErrorV1 {
    fn from(error: I1Error) -> Self {
        Self::Observed(error)
    }
}

/// Test-only effect probe: a no-op in every non-test build. A test records
/// each charge as the observer accepts it; `effect` then asserts that the
/// family has been charged at least as many units as it has now effected, so
/// an effect that precedes its charge fails at the effect.
#[inline(always)]
fn effect(_family: &'static str, _units: usize) {
    #[cfg(test)]
    probe::effect(_family, _units);
}

/// Explicit local storage funding: the requested heap bytes of this kernel's
/// own containers, `cells * size_of::<T>()`. A request is admitted before its
/// allocation and returned at release. Inline container headers belong to
/// their enclosing owner (META-01 prints them); allocator or RSS bytes are a
/// different quantity.
#[derive(Debug)]
pub(super) struct StorageAllowanceV1 {
    limit: usize,
    live: usize,
    peak: usize,
}

impl StorageAllowanceV1 {
    pub(super) fn new(limit: usize) -> Self {
        Self {
            limit,
            live: 0,
            peak: 0,
        }
    }
    pub(super) fn live(&self) -> usize {
        self.live
    }
    pub(super) fn peak(&self) -> usize {
        self.peak
    }
    fn admit(&mut self, bytes: usize) -> Result<(), MetaErrorV1> {
        let next = self
            .live
            .checked_add(bytes)
            .ok_or(MetaErrorV1::Arithmetic("storage live bytes"))?;
        if next > self.limit {
            return Err(MetaErrorV1::Storage {
                requested: bytes,
                live: self.live,
                limit: self.limit,
            });
        }
        self.live = next;
        self.peak = self.peak.max(next);
        Ok(())
    }
    fn release(&mut self, bytes: usize) {
        debug_assert!(bytes <= self.live);
        self.live -= bytes;
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::scalar_marker("meta.requested-credit", "release", bytes);
    }
}

/// A source- and mode-associated forward derivation: the borrowed source and
/// the caller's checked mode travel with the four scalars, so comparison checks
/// association rather than a success flag.
struct Derived<'a, M> {
    source: &'a ObjectTable,
    mode: M,
    metadata: SourceShapeMetadataV1,
}

/// The reverse pass's own tally: its own fields and its own update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ReverseTally {
    objects: u64,
    widest: u64,
    widest_product: u64,
    largest: u64,
}

/// The reverse derivation, with the same source and mode association.
struct ReverseDerived<'a, M> {
    source: &'a ObjectTable,
    mode: M,
    tally: ReverseTally,
    #[cfg(test)]
    peak_frames: usize,
}

/// The selected metadata of `source`: forward, then independent reverse,
/// then the six-check comparison. The forward memo is released before the
/// reverse pass allocates; the reverse memo and stack are released before
/// the comparison starts.
pub(super) fn source_shape_metadata<M: Copy + Eq>(
    source: &ObjectTable,
    mode: M,
    observer: &AuthorityObservationV1,
    storage: &mut StorageAllowanceV1,
) -> Result<SourceShapeMetadataV1, MetaErrorV1> {
    let forward = forward(source, mode, observer, storage)?;
    let reverse = reverse(source, mode, observer, storage)?;
    compare(observer, &forward, &reverse)
}

// ---------------------------------------------------------------------------
// Shared plumbing: neither function decides a value.
// ---------------------------------------------------------------------------

/// One funded container: Operation 1 (`meta storage extent`) for the byte
/// extent and its checked multiplication, then Operation 2 (the family) for
/// the admission arithmetic and limit test, and for the allocation request with
/// its prepaid disposal. Each charge precedes the effects it covers; a refusal
/// keeps every earlier debit.
fn funded<T>(
    observer: &AuthorityObservationV1,
    storage: &mut StorageAllowanceV1,
    family: &'static str,
    cells: usize,
) -> Result<(Vec<T>, usize), MetaErrorV1> {
    named_charge(
        observer,
        "meta storage extent",
        AuthorityWorkV1::Operation,
        1,
    )?;
    effect("meta storage extent", 1);
    #[cfg(all(test, loom_c4_m2_link))]
    let _m2_funded = crate::c4_m2_allocator_probe::operation(
        if family == "meta forward storage" {
            "meta.forward"
        } else if std::any::type_name::<T>() == std::any::type_name::<ReverseFrame>() {
            "meta.reverse.stack"
        } else {
            "meta.reverse.memo"
        },
        "funded",
    );
    let bytes = cells
        .checked_mul(std::mem::size_of::<T>())
        .ok_or(MetaErrorV1::Arithmetic("storage bytes"))?;
    named_charge(observer, family, AuthorityWorkV1::Operation, 2)?;
    effect(family, 2);
    storage.admit(bytes)?;
    let mut values = Vec::new();
    let reserve_failed = values.try_reserve_exact(cells).is_err();
    #[cfg(all(test, loom_c4_m2_link))]
    let reserve_failed = reserve_failed || hmeta_reserve_control::after_owned_reserve();
    if reserve_failed {
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker(_m2_funded.row(), "failed-before-drop", &values);
        drop(values);
        storage.release(bytes);
        return Err(MetaErrorV1::Allocation);
    }
    #[cfg(all(test, loom_c4_m2_link))]
    crate::c4_m2_allocator_probe::vec_marker(_m2_funded.row(), "reserved", &values);
    Ok((values, bytes))
}

// ---------------------------------------------------------------------------
// Forward pass.
// ---------------------------------------------------------------------------

/// Object kind: None for an atomic object, else whether it is a Product.
fn compound(object: &SemanticObject) -> (&[SemanticObjectId], Option<bool>) {
    match object {
        SemanticObject::Unit
        | SemanticObject::I64
        | SemanticObject::Bool
        | SemanticObject::Callable(_) => (&[], None),
        SemanticObject::Product(fields) => (&fields[..], Some(true)),
        SemanticObject::Sum(fields) => {
            #[cfg(test)]
            {
                if fault::is(fault::Fault::ForwardSumAsProduct) {
                    return (&fields[..], Some(true));
                }
            }
            (&fields[..], Some(false))
        }
    }
}

/// Capped exact addition: cannot wrap, never exceeds C.
fn capped(accumulator: u64, term: u64) -> u64 {
    #[cfg(test)]
    {
        if fault::is(fault::Fault::ForwardCapAtBound) {
            return accumulator.saturating_add(term).min(META_BOUND);
        }
    }
    accumulator.saturating_add(term).min(META_SATURATED)
}

/// Header: Operation 1 for the checked source length and its conversion, the
/// entry iterator and the local initializations of the forward pass.
fn header(
    source: &ObjectTable,
    observer: &AuthorityObservationV1,
) -> Result<(usize, u64), MetaErrorV1> {
    named_charge(observer, "meta header", AuthorityWorkV1::Operation, 1)?;
    effect("meta header", 1);
    let n = source.len();
    let nobj = u64::try_from(n).map_err(|_| MetaErrorV1::Arithmetic("Nobj"))?;
    Ok((n, nobj))
}

/// Finalization: Operation 5, one unit each for the width conversion, the
/// count, the f guard and maximum, the fP guard and maximum, and Smax.
fn finalize(
    observer: &AuthorityObservationV1,
    shape: &mut SourceShapeMetadataV1,
    kind: Option<bool>,
    width: usize,
    value: u64,
) -> Result<(), MetaErrorV1> {
    named_charge(observer, "meta update", AuthorityWorkV1::Operation, 5)?;
    effect("meta update", 5);
    let width = u64::try_from(width).map_err(|_| MetaErrorV1::Arithmetic("width"))?;
    shape.nobj = shape
        .nobj
        .checked_add(1)
        .ok_or(MetaErrorV1::Arithmetic("Nobj count"))?;
    if kind.is_some() {
        shape.f = shape.f.max(width);
    }
    if kind == Some(true) {
        shape.fp = shape.fp.max(width);
    }
    shape.smax = shape.smax.max(value);
    Ok(())
}

/// The finalized population equals the header: Operation 1.
fn census(
    observer: &AuthorityObservationV1,
    shape: &SourceShapeMetadataV1,
    nobj: u64,
) -> Result<(), MetaErrorV1> {
    named_charge(observer, "meta census", AuthorityWorkV1::Operation, 1)?;
    effect("meta census", 1);
    if shape.nobj != nobj {
        return Err(MetaErrorV1::Census);
    }
    Ok(())
}

/// Forward: ascending checked IDs and one Nobj-cell u64 memo.
fn forward<'a, M: Copy>(
    source: &'a ObjectTable,
    mode: M,
    observer: &AuthorityObservationV1,
    storage: &mut StorageAllowanceV1,
) -> Result<Derived<'a, M>, MetaErrorV1> {
    let (n, nobj) = header(source, observer)?;
    let (mut memo, memo_bytes) = funded::<u64>(observer, storage, "meta forward storage", n)?;
    let result = (|| -> Result<SourceShapeMetadataV1, MetaErrorV1> {
        let mut shape = SourceShapeMetadataV1::default();
        let mut entries = source.iter();
        let mut ordinal = 0usize;
        loop {
            named_charge(
                observer,
                "meta object predicate",
                AuthorityWorkV1::Operation,
                1,
            )?;
            effect("meta object predicate", 1);
            let Some((key, object)) = entries.next() else {
                break;
            };
            named_charge(observer, "meta key", AuthorityWorkV1::Operation, 1)?;
            effect("meta key", 1);
            if key.index() != ordinal {
                return Err(MetaErrorV1::KeyAssociation);
            }
            named_charge(
                observer,
                "meta object read",
                AuthorityWorkV1::RecordVisit,
                1,
            )?;
            effect("meta object read", 1);
            let (fields, kind) = compound(object);
            named_charge(observer, "meta base", AuthorityWorkV1::Operation, 1)?;
            effect("meta base", 1);
            let mut value = 1u64;
            let mut cursor = 0usize;
            loop {
                named_charge(
                    observer,
                    "meta child predicate",
                    AuthorityWorkV1::Operation,
                    1,
                )?;
                effect("meta child predicate", 1);
                if cursor == fields.len() {
                    break;
                }
                named_charge(observer, "meta child read", AuthorityWorkV1::RecordVisit, 1)?;
                effect("meta child read", 1);
                let raw = &fields[cursor];
                named_charge(observer, "meta id test", AuthorityWorkV1::Operation, 3)?;
                effect("meta id test", 3);
                let child = raw.index();
                let term = if child < n && child < ordinal {
                    named_charge(observer, "meta memo read", AuthorityWorkV1::Operation, 1)?;
                    effect("meta memo read", 1);
                    memo[child]
                } else {
                    META_SATURATED
                };
                named_charge(observer, "meta capped add", AuthorityWorkV1::Operation, 1)?;
                effect("meta capped add", 1);
                value = capped(value, term);
                named_charge(observer, "meta cursor", AuthorityWorkV1::Operation, 1)?;
                effect("meta cursor", 1);
                cursor += 1;
            }
            finalize(observer, &mut shape, kind, fields.len(), value)?;
            named_charge(observer, "meta memo write", AuthorityWorkV1::Operation, 1)?;
            effect("meta memo write", 1);
            {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_effect = crate::c4_m2_allocator_probe::operation("meta.forward", "write");
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("meta.forward", "before-write", &memo);
                let m2_value = memo.push(value);
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("meta.forward", "after-write", &memo);
                m2_value
            };
            named_charge(observer, "meta ordinal", AuthorityWorkV1::Operation, 1)?;
            effect("meta ordinal", 1);
            ordinal += 1;
        }
        census(observer, &shape, nobj)?;
        Ok(shape)
    })();
    {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_drop = crate::c4_m2_allocator_probe::operation("meta.forward", "drop");
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("meta.forward", "before-drop", &memo);
        drop(memo);
    }
    storage.release(memo_bytes);
    Ok(Derived {
        source,
        mode,
        metadata: result?,
    })
}

// REVERSE-BEGIN
// ---------------------------------------------------------------------------
// Reverse pass: its own header, object reader, addition, tally and census.
// Nothing between REVERSE-BEGIN and REVERSE-END calls a forward helper.
// ---------------------------------------------------------------------------

const REVERSE_BOUND: u64 = 1 << 20;
const REVERSE_CAP: u64 = REVERSE_BOUND + 1;

/// The reverse pass's reading of one object: (compound, product, children).
fn reverse_read(object: &SemanticObject) -> (bool, bool, &[SemanticObjectId]) {
    let mut compound = false;
    let mut product = false;
    let children: &[SemanticObjectId] = match object {
        SemanticObject::Product(children) => {
            compound = true;
            product = true;
            &children[..]
        }
        SemanticObject::Sum(children) => {
            compound = true;
            #[cfg(test)]
            {
                if fault::is(fault::Fault::ReverseSumAsProduct) {
                    product = true;
                }
            }
            &children[..]
        }
        SemanticObject::Unit
        | SemanticObject::I64
        | SemanticObject::Bool
        | SemanticObject::Callable(_) => &[],
    };
    (compound, product, children)
}

/// Capped addition by headroom: the sum is taken only when it stays below the
/// cap, so nothing wraps and nothing exceeds it.
fn reverse_add(total: u64, term: u64) -> u64 {
    #[cfg(test)]
    {
        if fault::is(fault::Fault::ReverseCapAtBound) {
            return if term >= REVERSE_BOUND.saturating_sub(total) {
                REVERSE_BOUND
            } else {
                total + term
            };
        }
    }
    if term >= REVERSE_CAP - total.min(REVERSE_CAP) {
        REVERSE_CAP
    } else {
        total + term
    }
}

impl ReverseTally {
    /// One finalization: Operation 5 covers the width conversion, the object
    /// count, the widest compound, the widest product and the largest size.
    fn absorb(
        &mut self,
        compound: bool,
        product: bool,
        width: usize,
        size: u64,
    ) -> Result<(), MetaErrorV1> {
        let width = u64::try_from(width).map_err(|_| MetaErrorV1::Arithmetic("reverse width"))?;
        self.objects = self
            .objects
            .checked_add(1)
            .ok_or(MetaErrorV1::Arithmetic("reverse object count"))?;
        if compound && width > self.widest {
            self.widest = width;
        }
        if product && width > self.widest_product {
            self.widest_product = width;
        }
        if size > self.largest {
            self.largest = size;
        }
        Ok(())
    }
}

/// The reverse pass's own header: Operation 1 for the source length, its
/// conversion and the root cursor initialization.
fn reverse_header(
    source: &ObjectTable,
    observer: &AuthorityObservationV1,
) -> Result<(usize, u64), MetaErrorV1> {
    named_charge(observer, "meta header", AuthorityWorkV1::Operation, 1)?;
    effect("meta header", 1);
    let count = source.len();
    let total = u64::try_from(count).map_err(|_| MetaErrorV1::Arithmetic("reverse Nobj"))?;
    Ok((count, total))
}

/// A reverse frame push. Each charge immediately precedes what it covers:
/// Operation 1 for the checked key conversion and its ordinal test, RecordVisit
/// 1 for the presence inspection of the object entry, Operation 1 for the
/// frame's initial values and Operation 1 for the push itself.
fn push(
    source: &ObjectTable,
    observer: &AuthorityObservationV1,
    stack: &mut Vec<ReverseFrame>,
    ordinal: usize,
) -> Result<(), MetaErrorV1> {
    named_charge(observer, "meta key", AuthorityWorkV1::Operation, 1)?;
    effect("meta key", 1);
    let key = SemanticObjectId::new(ordinal);
    if key.index() != ordinal {
        return Err(MetaErrorV1::KeyAssociation);
    }
    named_charge(
        observer,
        "meta object read",
        AuthorityWorkV1::RecordVisit,
        1,
    )?;
    effect("meta object read", 1);
    if source.get(key).is_none() {
        return Err(MetaErrorV1::KeyAssociation);
    }
    named_charge(observer, "meta base", AuthorityWorkV1::Operation, 1)?;
    effect("meta base", 1);
    let frame = ReverseFrame {
        object_ordinal: ordinal,
        next_child_ordinal: 0,
        accumulator: 1,
    };
    named_charge(observer, "meta frame", AuthorityWorkV1::Operation, 1)?;
    effect("meta frame", 1);
    {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_push = crate::c4_m2_allocator_probe::operation("meta.reverse.stack", "push");
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("meta.reverse.stack", "before-push", stack);
        stack.push(frame);
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("meta.reverse.stack", "after-push", stack);
    }
    Ok(())
}

/// Reverse: its own header, its own zero-initialized memo (zero means
/// uncomputed; every computed value is at least 1) and an explicit
/// next-child stack, roots in descending checked ID order. It reads neither
/// the forward memo nor any forward total.
fn reverse<'a, M: Copy>(
    source: &'a ObjectTable,
    mode: M,
    observer: &AuthorityObservationV1,
    storage: &mut StorageAllowanceV1,
) -> Result<ReverseDerived<'a, M>, MetaErrorV1> {
    let (count, total) = reverse_header(source, observer)?;
    let (mut memo, memo_bytes) = funded::<u64>(observer, storage, "meta reverse storage", count)?;
    let (mut stack, stack_bytes) =
        match funded::<ReverseFrame>(observer, storage, "meta reverse storage", count) {
            Ok(stack) => stack,
            Err(error) => {
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_drop =
                        crate::c4_m2_allocator_probe::operation("meta.reverse.memo", "drop");
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker(
                        "meta.reverse.memo",
                        "before-drop",
                        &memo,
                    );
                    drop(memo);
                }
                storage.release(memo_bytes);
                return Err(error);
            }
        };
    #[cfg(test)]
    let mut peak_frames = 0usize;
    let result = (|| -> Result<ReverseTally, MetaErrorV1> {
        named_charge(
            observer,
            "meta memo init",
            AuthorityWorkV1::Operation,
            count,
        )?;
        effect("meta memo init", count);
        {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_effect = crate::c4_m2_allocator_probe::operation("meta.reverse.memo", "init");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("meta.reverse.memo", "before-init", &memo);
            let m2_value = memo.resize(count, 0);
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("meta.reverse.memo", "after-init", &memo);
            m2_value
        };
        let mut tally = ReverseTally::default();
        let mut root = count;
        loop {
            named_charge(
                observer,
                "meta object predicate",
                AuthorityWorkV1::Operation,
                1,
            )?;
            effect("meta object predicate", 1);
            if root == 0 {
                break;
            }
            named_charge(observer, "meta ordinal", AuthorityWorkV1::Operation, 1)?;
            effect("meta ordinal", 1);
            root -= 1;
            named_charge(observer, "meta memo read", AuthorityWorkV1::Operation, 1)?;
            effect("meta memo read", 1);
            if memo[root] != 0 {
                continue;
            }
            push(source, observer, &mut stack, root)?;
            loop {
                named_charge(observer, "meta stack test", AuthorityWorkV1::Operation, 1)?;
                effect("meta stack test", 1);
                let Some(&top) = stack.last() else {
                    break;
                };
                #[cfg(test)]
                {
                    peak_frames = peak_frames.max(stack.len());
                }
                named_charge(observer, "meta key", AuthorityWorkV1::Operation, 1)?;
                effect("meta key", 1);
                let key = SemanticObjectId::new(top.object_ordinal);
                named_charge(
                    observer,
                    "meta object read",
                    AuthorityWorkV1::RecordVisit,
                    1,
                )?;
                effect("meta object read", 1);
                let (is_compound, is_product, children) = reverse_read(&source[key]);
                named_charge(
                    observer,
                    "meta child predicate",
                    AuthorityWorkV1::Operation,
                    1,
                )?;
                effect("meta child predicate", 1);
                if top.next_child_ordinal == children.len() {
                    named_charge(observer, "meta update", AuthorityWorkV1::Operation, 5)?;
                    effect("meta update", 5);
                    tally.absorb(is_compound, is_product, children.len(), top.accumulator)?;
                    named_charge(observer, "meta memo write", AuthorityWorkV1::Operation, 1)?;
                    effect("meta memo write", 1);
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_effect =
                            crate::c4_m2_allocator_probe::operation("meta.reverse.memo", "write");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "meta.reverse.memo",
                            "before-write",
                            &memo,
                        );
                        let m2_value = memo[top.object_ordinal] = top.accumulator;
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "meta.reverse.memo",
                            "after-write",
                            &memo,
                        );
                        m2_value
                    };
                    named_charge(observer, "meta frame", AuthorityWorkV1::Operation, 1)?;
                    effect("meta frame", 1);
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_effect =
                            crate::c4_m2_allocator_probe::operation("meta.reverse.stack", "pop");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "meta.reverse.stack",
                            "before-pop",
                            &stack,
                        );
                        let m2_value = stack.pop();
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "meta.reverse.stack",
                            "after-pop",
                            &stack,
                        );
                        m2_value
                    };
                    named_charge(observer, "meta parent test", AuthorityWorkV1::Operation, 1)?;
                    effect("meta parent test", 1);
                    if let Some(parent) = stack.last_mut() {
                        named_charge(
                            observer,
                            "meta returned read",
                            AuthorityWorkV1::Operation,
                            1,
                        )?;
                        effect("meta returned read", 1);
                        let returned = memo[top.object_ordinal];
                        named_charge(observer, "meta capped add", AuthorityWorkV1::Operation, 1)?;
                        effect("meta capped add", 1);
                        parent.accumulator = reverse_add(parent.accumulator, returned);
                        named_charge(observer, "meta cursor", AuthorityWorkV1::Operation, 1)?;
                        effect("meta cursor", 1);
                        parent.next_child_ordinal += 1;
                    }
                    continue;
                }
                named_charge(observer, "meta child read", AuthorityWorkV1::RecordVisit, 1)?;
                effect("meta child read", 1);
                let raw = &children[top.next_child_ordinal];
                named_charge(observer, "meta id test", AuthorityWorkV1::Operation, 3)?;
                effect("meta id test", 3);
                let child = raw.index();
                let term = if child < count && child < top.object_ordinal {
                    named_charge(observer, "meta memo read", AuthorityWorkV1::Operation, 1)?;
                    effect("meta memo read", 1);
                    let probed = memo[child];
                    if probed == 0 {
                        push(source, observer, &mut stack, child)?;
                        continue;
                    }
                    probed
                } else {
                    REVERSE_CAP
                };
                named_charge(observer, "meta parent test", AuthorityWorkV1::Operation, 1)?;
                effect("meta parent test", 1);
                let Some(frame) = stack.last_mut() else {
                    return Err(MetaErrorV1::KeyAssociation);
                };
                named_charge(observer, "meta capped add", AuthorityWorkV1::Operation, 1)?;
                effect("meta capped add", 1);
                frame.accumulator = reverse_add(frame.accumulator, term);
                named_charge(observer, "meta cursor", AuthorityWorkV1::Operation, 1)?;
                effect("meta cursor", 1);
                frame.next_child_ordinal += 1;
            }
        }
        named_charge(observer, "meta census", AuthorityWorkV1::Operation, 1)?;
        effect("meta census", 1);
        if tally.objects != total {
            return Err(MetaErrorV1::Census);
        }
        Ok(tally)
    })();
    {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_drop = crate::c4_m2_allocator_probe::operation("meta.reverse.stack", "drop");
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("meta.reverse.stack", "before-drop", &stack);
        drop(stack);
    }
    storage.release(stack_bytes);
    {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_drop = crate::c4_m2_allocator_probe::operation("meta.reverse.memo", "drop");
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("meta.reverse.memo", "before-drop", &memo);
        drop(memo);
    }
    storage.release(memo_bytes);
    Ok(ReverseDerived {
        source,
        mode,
        tally: result?,
        #[cfg(test)]
        peak_frames,
    })
}
// REVERSE-END

/// Comparison: Operation 1 charged before each of its six checks, in order:
/// source association, mode association, then Nobj, f, fP and Smax.
fn compare<M: Copy + Eq>(
    observer: &AuthorityObservationV1,
    forward: &Derived<'_, M>,
    reverse: &ReverseDerived<'_, M>,
) -> Result<SourceShapeMetadataV1, MetaErrorV1> {
    named_charge(observer, "meta compare", AuthorityWorkV1::Operation, 1)?;
    effect("meta compare", 1);
    if !std::ptr::eq(forward.source, reverse.source) {
        return Err(MetaErrorV1::Mismatch(MetaFieldV1::Source));
    }
    named_charge(observer, "meta compare", AuthorityWorkV1::Operation, 1)?;
    effect("meta compare", 1);
    if forward.mode != reverse.mode {
        return Err(MetaErrorV1::Mismatch(MetaFieldV1::Mode));
    }
    named_charge(observer, "meta compare", AuthorityWorkV1::Operation, 1)?;
    effect("meta compare", 1);
    if forward.metadata.nobj != reverse.tally.objects {
        return Err(MetaErrorV1::Mismatch(MetaFieldV1::Nobj));
    }
    named_charge(observer, "meta compare", AuthorityWorkV1::Operation, 1)?;
    effect("meta compare", 1);
    if forward.metadata.f != reverse.tally.widest {
        return Err(MetaErrorV1::Mismatch(MetaFieldV1::F));
    }
    named_charge(observer, "meta compare", AuthorityWorkV1::Operation, 1)?;
    effect("meta compare", 1);
    if forward.metadata.fp != reverse.tally.widest_product {
        return Err(MetaErrorV1::Mismatch(MetaFieldV1::Fp));
    }
    named_charge(observer, "meta compare", AuthorityWorkV1::Operation, 1)?;
    effect("meta compare", 1);
    if forward.metadata.smax != reverse.tally.largest {
        return Err(MetaErrorV1::Mismatch(MetaFieldV1::Smax));
    }
    Ok(forward.metadata)
}

/// Test-only fault seam: one thread-local fault edits a single pass's
/// semantics (never both), so the controls can show that a unilateral fault is
/// caught by the comparison. Absent in every non-test build.
#[cfg(test)]
mod fault {
    use std::cell::Cell;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Fault {
        ForwardCapAtBound,
        ReverseCapAtBound,
        ForwardSumAsProduct,
        ReverseSumAsProduct,
    }

    thread_local! {
        static ACTIVE: Cell<Option<Fault>> = const { Cell::new(None) };
    }

    pub(super) struct Installed;

    pub(super) fn install(fault: Fault) -> Installed {
        ACTIVE.with(|slot| slot.set(Some(fault)));
        Installed
    }

    impl Drop for Installed {
        fn drop(&mut self) {
            ACTIVE.with(|slot| slot.set(None));
        }
    }

    pub(super) fn is(fault: Fault) -> bool {
        ACTIVE.with(|slot| slot.get()) == Some(fault)
    }
}

/// Test-only charge and effect record, thread-local. `charge` is called by the
/// tests' observer for each ACCEPTED charge; `effect` (called from the helper)
/// asserts the effect is already funded.
#[cfg(test)]
mod probe {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    #[derive(Clone, Debug, Default)]
    pub(super) struct Record {
        pub(super) charged: BTreeMap<&'static str, usize>,
        pub(super) effected: BTreeMap<&'static str, usize>,
        /// `(is_effect, family, units)` in order.
        pub(super) transcript: Vec<(bool, &'static str, usize)>,
        active: bool,
    }

    thread_local! {
        static RECORD: RefCell<Record> = RefCell::new(Record::default());
    }

    pub(super) fn begin() {
        RECORD.with(|record| {
            *record.borrow_mut() = Record {
                active: true,
                ..Record::default()
            };
        });
    }

    pub(super) fn charge(family: &'static str, units: usize) {
        RECORD.with(|record| {
            let mut record = record.borrow_mut();
            if !record.active {
                return;
            }
            *record.charged.entry(family).or_insert(0) += units;
            record.transcript.push((false, family, units));
        });
    }

    pub(super) fn effect(family: &'static str, units: usize) {
        RECORD.with(|record| {
            let mut record = record.borrow_mut();
            if !record.active {
                return;
            }
            let funded = record.charged.get(family).copied().unwrap_or(0);
            let used = record.effected.get(family).copied().unwrap_or(0);
            assert!(
                used + units <= funded,
                "effect before charge: {family} has {funded} units charged and {} effected",
                used + units
            );
            *record.effected.entry(family).or_insert(0) += units;
            record.transcript.push((true, family, units));
        });
    }

    pub(super) fn snapshot() -> Record {
        RECORD.with(|record| record.borrow().clone())
    }
}

/// META-01..META-16. Every control is NOT RUN at proposal delivery. Expected
/// values come from hand derivation (literal tuples, event counts and one
/// literal charge transcript) and from an independent closed-form event
/// calculator over the source (`expected`), never from replaying the kernel's
/// own trace. A test-only probe records every accepted charge and every effect
/// and fails an effect that is not already funded.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    use crate::pcg::ids::CallableEntrySignatureId;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    const C: u64 = META_SATURATED;
    /// A checked mode token as a future receiver would bind it.
    const MODE: u8 = 1;

    fn table(objects: Vec<SemanticObject>) -> ObjectTable {
        let mut table = PrimaryMap::new();
        for object in objects {
            table.push(object);
        }
        table
    }
    fn id(index: usize) -> SemanticObjectId {
        SemanticObjectId::new(index)
    }
    fn product(children: &[usize]) -> SemanticObject {
        SemanticObject::Product(children.iter().map(|&c| id(c)).collect())
    }
    fn sum(children: &[usize]) -> SemanticObject {
        SemanticObject::Sum(children.iter().map(|&c| id(c)).collect())
    }
    fn shape(f: u64, fp: u64, nobj: u64, smax: u64) -> SourceShapeMetadataV1 {
        SourceShapeMetadataV1 { f, fp, nobj, smax }
    }

    /// Accepted units per named family and per work kind, with an optional
    /// cumulative window on one family. Every charge must be named, and each
    /// accepted charge is also recorded by the probe.
    #[derive(Default)]
    struct Ledger {
        current: Option<&'static str>,
        accepted: BTreeMap<&'static str, usize>,
        record_visits: usize,
        operations: usize,
        unnamed: usize,
        window: Option<(&'static str, usize)>,
        denied: Option<(&'static str, usize)>,
    }
    fn metered(
        window: Option<(&'static str, usize)>,
    ) -> (AuthorityObservationV1, Rc<RefCell<Ledger>>) {
        let ledger = Rc::new(RefCell::new(Ledger {
            window,
            ..Ledger::default()
        }));
        let charging = Rc::clone(&ledger);
        let marking = Rc::clone(&ledger);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            let mut l = charging.borrow_mut();
            let Some(family) = l.current else {
                l.unnamed += 1;
                return Ok(());
            };
            let spent = l.accepted.get(family).copied().unwrap_or(0);
            if let Some((target, limit)) = l.window {
                if target == family && spent + amount > limit {
                    l.denied = Some((family, amount));
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "S4-META-01 family window",
                        limit,
                    });
                }
            }
            *l.accepted.entry(family).or_insert(0) += amount;
            match work {
                AuthorityWorkV1::RecordVisit => l.record_visits += amount,
                _ => l.operations += amount,
            }
            probe::charge(family, amount);
            Ok(())
        })
        .with_operation_boundary(move |name, after| {
            marking.borrow_mut().current = if after { None } else { Some(name) };
        });
        (observer, ledger)
    }

    /// Per-family unit: one-short refuses the family's last charge, so its
    /// retained prefix is `exact - unit`.
    fn unit(family: &str, n: usize) -> usize {
        match family {
            "meta forward storage" | "meta reverse storage" => 2,
            "meta id test" => 3,
            "meta update" => 5,
            "meta memo init" => n,
            _ => 1,
        }
    }

    /// The independent event calculator. With N objects, child positions E,
    /// valid (present, strictly smaller) positions V and P reverse roots that
    /// are uncomputed when visited (found here by plain reachability, not by
    /// the kernel's stack):
    struct Expected {
        families: BTreeMap<&'static str, usize>,
        record_visits: usize,
        operations: usize,
        forward_bytes: usize,
        reverse_bytes: usize,
        n: usize,
    }
    fn expected(source: &ObjectTable) -> Expected {
        let n = source.len();
        let children: Vec<Vec<usize>> = source
            .values()
            .map(|object| match object {
                SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                    fields.iter().map(|f| f.index()).collect()
                }
                _ => Vec::new(),
            })
            .collect();
        let e: usize = children.iter().map(Vec::len).sum();
        let v: usize = children
            .iter()
            .enumerate()
            .map(|(i, cs)| cs.iter().filter(|&&c| c < n && c < i).count())
            .sum();
        let mut computed = vec![false; n];
        let mut p = 0;
        for root in (0..n).rev() {
            if computed[root] {
                continue;
            }
            p += 1;
            let mut work = vec![root];
            while let Some(i) = work.pop() {
                if computed[i] {
                    continue;
                }
                computed[i] = true;
                for &c in &children[i] {
                    if c < n && c < i && !computed[c] {
                        work.push(c);
                    }
                }
            }
        }
        // Every row is (family, total units); the comment names forward + reverse.
        let all = [
            ("meta header", 2),
            ("meta storage extent", 3),
            ("meta forward storage", 2),
            ("meta reverse storage", 4),
            ("meta object predicate", 2 * n + 2),
            ("meta object read", 3 * n + e), // N + (N pushes + N + E reverse iterations)
            ("meta key", 3 * n + e),
            ("meta base", 2 * n),
            ("meta child predicate", 2 * n + 2 * e),
            ("meta child read", 2 * e),
            ("meta id test", 6 * e),
            ("meta memo read", n + 2 * v),
            ("meta capped add", 2 * e),
            ("meta cursor", 2 * e),
            ("meta update", 10 * n),
            ("meta memo write", 2 * n),
            ("meta ordinal", 2 * n),
            ("meta memo init", n),
            ("meta frame", 2 * n),
            ("meta returned read", n - p),
            ("meta stack test", n + e + p),
            ("meta parent test", e + p),
            ("meta census", 2),
            ("meta compare", 6),
        ];
        // RecordVisit families: object reads 3N + E and child reads 2E.
        let record_visits = 3 * n + 3 * e;
        let operations = all.iter().map(|(_, count)| count).sum::<usize>() - record_visits;
        assert_eq!(operations, 29 * n + 15 * e + 2 * v + p + 21, "closed form");
        let families: BTreeMap<&'static str, usize> =
            all.into_iter().filter(|(_, count)| *count > 0).collect();
        Expected {
            families,
            record_visits,
            operations,
            forward_bytes: n * std::mem::size_of::<u64>(),
            reverse_bytes: n * (std::mem::size_of::<u64>() + std::mem::size_of::<ReverseFrame>()),
            n,
        }
    }
    fn nonzero(accepted: &BTreeMap<&'static str, usize>) -> BTreeMap<&'static str, usize> {
        accepted
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(family, count)| (*family, *count))
            .collect()
    }

    /// A reached run: the tuple, the complete family ledger against the
    /// calculator, storage peak and full release, no unnamed charge, and a
    /// probe record in which every charge has exactly its effect.
    fn run(source: &ObjectTable, expected_shape: SourceShapeMetadataV1) -> Expected {
        let want = expected(source);
        probe::begin();
        let (observer, ledger) = metered(None);
        let mut storage = StorageAllowanceV1::new(usize::MAX);
        let got = source_shape_metadata(source, MODE, &observer, &mut storage);
        assert_eq!(got, Ok(expected_shape));
        let l = ledger.borrow();
        assert_eq!(l.unnamed, 0, "every charge is a named family");
        assert_eq!(nonzero(&l.accepted), want.families, "family ledger");
        assert_eq!(
            (l.record_visits, l.operations),
            (want.record_visits, want.operations)
        );
        assert_eq!(
            storage.peak(),
            want.forward_bytes.max(want.reverse_bytes),
            "requested-storage peak"
        );
        assert_eq!(storage.live(), 0, "every container released");
        let record = probe::snapshot();
        assert_eq!(record.charged, record.effected, "every charge is effected");
        assert_eq!(nonzero(&l.accepted), nonzero_probe(&record.charged));
        println!(
            "S4_META_LEDGER n={} families={:?} record_visits={} operations={} peak_bytes={}",
            want.n,
            l.accepted,
            l.record_visits,
            l.operations,
            storage.peak()
        );
        want
    }
    fn nonzero_probe(map: &BTreeMap<&'static str, usize>) -> BTreeMap<&'static str, usize> {
        nonzero(map)
    }

    fn on_512k(body: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(body)
            .unwrap()
            .join()
            .unwrap();
    }

    /// META-01: actual layouts and exhaustive field inventories on the pinned
    /// target; the requested-storage functions use these sizes.
    #[test]
    fn s4_meta_01_layouts_and_field_inventory() {
        let SourceShapeMetadataV1 { f, fp, nobj, smax } = SourceShapeMetadataV1::default();
        let _: (u64, u64, u64, u64) = (f, fp, nobj, smax);
        let ReverseFrame {
            object_ordinal,
            next_child_ordinal,
            accumulator,
        } = ReverseFrame {
            object_ordinal: 0,
            next_child_ordinal: 0,
            accumulator: 0,
        };
        let _: (usize, usize, u64) = (object_ordinal, next_child_ordinal, accumulator);
        let ReverseTally {
            objects,
            widest,
            widest_product,
            largest,
        } = ReverseTally::default();
        let _: (u64, u64, u64, u64) = (objects, widest, widest_product, largest);
        for (name, size, align) in [
            (
                "SourceShapeMetadataV1",
                std::mem::size_of::<SourceShapeMetadataV1>(),
                std::mem::align_of::<SourceShapeMetadataV1>(),
            ),
            (
                "ReverseFrame",
                std::mem::size_of::<ReverseFrame>(),
                std::mem::align_of::<ReverseFrame>(),
            ),
            (
                "ReverseTally",
                std::mem::size_of::<ReverseTally>(),
                std::mem::align_of::<ReverseTally>(),
            ),
            (
                "Vec<u64>",
                std::mem::size_of::<Vec<u64>>(),
                std::mem::align_of::<Vec<u64>>(),
            ),
            (
                "Vec<ReverseFrame>",
                std::mem::size_of::<Vec<ReverseFrame>>(),
                std::mem::align_of::<Vec<ReverseFrame>>(),
            ),
            (
                "StorageAllowanceV1",
                std::mem::size_of::<StorageAllowanceV1>(),
                std::mem::align_of::<StorageAllowanceV1>(),
            ),
            (
                "MetaErrorV1",
                std::mem::size_of::<MetaErrorV1>(),
                std::mem::align_of::<MetaErrorV1>(),
            ),
            (
                "Derived",
                std::mem::size_of::<Derived<'static, u8>>(),
                std::mem::align_of::<Derived<'static, u8>>(),
            ),
            (
                "ReverseDerived",
                std::mem::size_of::<ReverseDerived<'static, u8>>(),
                std::mem::align_of::<ReverseDerived<'static, u8>>(),
            ),
        ] {
            println!("S4_META_01 type={name} size={size} align={align}");
        }
        println!(
            "S4_META_01 fields SourceShapeMetadataV1=[f:u64, fp:u64, nobj:u64, smax:u64] \
             ReverseFrame=[object_ordinal:usize, next_child_ordinal:usize, accumulator:u64] \
             ReverseTally=[objects:u64, widest:u64, widest_product:u64, largest:u64]"
        );
        assert_eq!(
            expected(&table(vec![SemanticObject::Unit])).reverse_bytes,
            std::mem::size_of::<u64>() + std::mem::size_of::<ReverseFrame>()
        );
    }

    /// META-02: the empty table gives all zeros through both passes, with the
    /// header, loop exhaustion, storage and comparison charges and no memo
    /// entry. Not a reached-provider or missing-root control.
    #[test]
    fn s4_meta_02_empty_table_is_all_zero() {
        let want = run(&table(vec![]), shape(0, 0, 0, 0));
        assert_eq!(want.forward_bytes + want.reverse_bytes, 0);
        assert_eq!((want.record_visits, want.operations), (0, 21));
    }

    /// META-03: atomic entries, zero-field Product and Sum, and a Callable
    /// whose protocol is unresolved and never read: each contributes 1.
    #[test]
    fn s4_meta_03_atomics_and_zero_field_compounds() {
        let unresolved = CallableEntrySignatureId::new(999);
        run(
            &table(vec![
                SemanticObject::Unit,
                SemanticObject::I64,
                SemanticObject::Bool,
                SemanticObject::Callable(unresolved),
                product(&[]),
                sum(&[]),
            ]),
            shape(0, 0, 6, 1),
        );
    }

    /// META-04: ordered repeated child positions, a wide Product and Sum.
    /// Hand-derived: s = [1, 1+1+1+1 = 4, 1+4+1+4+1+1 = 12]; f 5, fP 3.
    /// N 3, E 8, V 8, P 1: object predicates 8, child predicates 22, id tests
    /// 48, memo reads 3+16 = 19, returned reads 2, stack tests 12, parent
    /// tests 9, record visits 3*3+3*8 = 33, operations 29*3+15*8+2*8+1+21 = 245.
    #[test]
    fn s4_meta_04_repeated_positions_wide_product_and_sum() {
        let source = table(vec![
            SemanticObject::Unit,
            product(&[0, 0, 0]),
            sum(&[1, 0, 1, 0, 0]),
        ]);
        let want = run(&source, shape(5, 3, 3, 12));
        for (family, count) in [
            ("meta object predicate", 8),
            ("meta child predicate", 22),
            ("meta id test", 48),
            ("meta memo read", 19),
            ("meta returned read", 2),
            ("meta stack test", 12),
            ("meta parent test", 9),
        ] {
            assert_eq!(want.families[family], count, "hand-derived {family}");
        }
        assert_eq!((want.record_visits, want.operations), (33, 245));
    }

    /// META-05: missing, self and larger-ID children contribute C.
    /// `[Product(1), Unit]` saturates; `[Unit, Product(0)]` gives Smax 2; no
    /// reordered-table reuse.
    #[test]
    fn s4_meta_05_missing_self_and_larger_children() {
        run(
            &table(vec![product(&[1]), SemanticObject::Unit]),
            shape(1, 1, 2, C),
        );
        run(
            &table(vec![SemanticObject::Unit, product(&[0])]),
            shape(1, 1, 2, 2),
        );
        run(&table(vec![sum(&[5]), product(&[1])]), shape(1, 1, 2, C));
    }

    /// A doubling chain: s(0) = 1 and s(k) = 2^(k+1) - 1 for k = 1..=19.
    fn doubling() -> Vec<SemanticObject> {
        let mut objects = vec![SemanticObject::Unit];
        for k in 1..=19 {
            objects.push(product(&[k - 1, k - 1]));
        }
        objects
    }

    /// META-06: exactly B and exactly C from a small table, and later child
    /// positions still inspected after saturation. Metadata inputs only, not
    /// provider success.
    #[test]
    fn s4_meta_06_bound_and_saturation_with_later_positions() {
        // s(19) = 2^20 - 1 = 1,048,575; Product(19) = B exactly.
        let mut objects = doubling();
        objects.push(product(&[19]));
        run(&table(objects.clone()), shape(2, 2, 21, META_BOUND));
        // Product(19, 0) = 1 + 1,048,575 + 1 = C; Product(21, 0, 0) saturates
        // at its first position and still reads the two later ones.
        objects.push(product(&[19, 0]));
        objects.push(product(&[21, 0, 0]));
        let want = run(&table(objects), shape(3, 3, 23, C));
        assert_eq!(want.families["meta child read"], 2 * (2 * 19 + 1 + 2 + 3));
    }

    /// META-07: a decreasing chain uses N active reverse frames although each
    /// value is small; exact keys and memo writes/finalizations.
    #[test]
    fn s4_meta_07_decreasing_chain_frame_occupancy() {
        let n = 64;
        let mut objects = vec![SemanticObject::Unit];
        for i in 1..n {
            objects.push(product(&[i - 1]));
        }
        let source = table(objects);
        let want = run(&source, shape(1, 1, n as u64, n as u64));
        // E = N - 1: keys 3N + E = 4N - 1.
        assert_eq!(want.families["meta key"], 4 * n - 1);
        assert_eq!(want.families["meta memo write"], 2 * n);
        assert_eq!(want.families["meta update"], 10 * n);
        let (observer, _) = metered(None);
        let mut storage = StorageAllowanceV1::new(usize::MAX);
        let reverse = reverse(&source, MODE, &observer, &mut storage).unwrap();
        assert_eq!(reverse.peak_frames, n, "N simultaneously active frames");
    }

    /// META-08: an unchanged-source baseline, then a foreign association and
    /// independent single-field corruptions each rejected at the named check.
    #[test]
    fn s4_meta_08_foreign_association_and_field_corruption() {
        let source = table(vec![SemanticObject::Unit, product(&[0, 0])]);
        let foreign = table(vec![SemanticObject::Unit, product(&[0, 0])]);
        let (observer, _) = metered(None);
        let mut storage = StorageAllowanceV1::new(usize::MAX);
        let forward = forward(&source, MODE, &observer, &mut storage).unwrap();
        let reverse = reverse(&source, MODE, &observer, &mut storage).unwrap();
        assert_eq!(
            compare(&observer, &forward, &reverse),
            Ok(shape(2, 2, 2, 3))
        );
        let other = super::reverse(&foreign, MODE, &observer, &mut storage).unwrap();
        assert_eq!(other.tally, reverse.tally, "equal values, foreign source");
        assert_eq!(
            compare(&observer, &forward, &other),
            Err(MetaErrorV1::Mismatch(MetaFieldV1::Source))
        );
        let other_mode = super::reverse(&source, MODE + 1, &observer, &mut storage).unwrap();
        assert_eq!(
            compare(&observer, &forward, &other_mode),
            Err(MetaErrorV1::Mismatch(MetaFieldV1::Mode))
        );
        let tally = |objects, widest, widest_product, largest| ReverseTally {
            objects,
            widest,
            widest_product,
            largest,
        };
        for (field, corrupt) in [
            (MetaFieldV1::Nobj, tally(3, 2, 2, 3)),
            (MetaFieldV1::F, tally(2, 1, 2, 3)),
            (MetaFieldV1::Fp, tally(2, 2, 1, 3)),
            (MetaFieldV1::Smax, tally(2, 2, 2, 4)),
        ] {
            let corrupted = ReverseDerived {
                source: &source,
                mode: MODE,
                tally: corrupt,
                peak_frames: 0,
            };
            assert_eq!(
                compare(&observer, &forward, &corrupted),
                Err(MetaErrorV1::Mismatch(field))
            );
        }
    }

    /// The META-09/10 subject: every family is exercised (invalid missing and
    /// self children, memo hits, child pushes and returned reads).
    /// s = [1, 3, C, C]; f 3, fP 3, N 4.
    fn mixed() -> ObjectTable {
        table(vec![
            SemanticObject::Unit,
            product(&[0, 0]),
            sum(&[1, 5]),
            product(&[2, 3, 1]),
        ])
    }

    /// META-09: independent exact and one-short pairs for every named family
    /// (source reads, keys, memo allocation, init, read and write, stack
    /// allocation and push/pop, capped updates, comparison and the disposal
    /// reservation inside each storage charge). One-short refuses that
    /// family's last charge before its effect and keeps the accepted prefix;
    /// the probe, active throughout, fails any effect that follows a refusal.
    /// The storage allowance gets its own exact and one-short pairs.
    #[test]
    fn s4_meta_09_exact_and_one_short_per_family_and_storage() {
        let source = mixed();
        let want = run(&source, shape(3, 3, 4, C));
        assert_eq!((want.record_visits, want.operations), (33, 253));
        for (&family, &exact) in &want.families {
            for limit in [exact, exact - 1] {
                probe::begin();
                let (observer, ledger) = metered(Some((family, limit)));
                let mut storage = StorageAllowanceV1::new(usize::MAX);
                let got = source_shape_metadata(&source, MODE, &observer, &mut storage);
                let l = ledger.borrow();
                if limit == exact {
                    assert_eq!(got, Ok(shape(3, 3, 4, C)), "{family} exact");
                    assert_eq!(l.denied, None);
                } else {
                    assert_eq!(
                        got,
                        Err(MetaErrorV1::Observed(I1Error::ObservationInterrupted)),
                        "{family} one short"
                    );
                    let step = unit(family, want.n);
                    assert_eq!(l.denied, Some((family, step)), "{family} refused");
                    assert_eq!(
                        l.accepted.get(family).copied().unwrap_or(0),
                        exact - step,
                        "{family} retained prefix"
                    );
                    let record = probe::snapshot();
                    assert_eq!(
                        record.charged, record.effected,
                        "{family}: a refused charge has no effect"
                    );
                }
                assert_eq!(storage.live(), 0, "{family} released");
            }
        }
        let peak = want.reverse_bytes;
        for (limit, refused) in [
            (peak, None),
            (
                peak - 1,
                Some(MetaErrorV1::Storage {
                    requested: want.n * std::mem::size_of::<ReverseFrame>(),
                    live: want.forward_bytes,
                    limit: peak - 1,
                }),
            ),
            (
                want.forward_bytes - 1,
                Some(MetaErrorV1::Storage {
                    requested: want.forward_bytes,
                    live: 0,
                    limit: want.forward_bytes - 1,
                }),
            ),
        ] {
            let (observer, _) = metered(None);
            let mut storage = StorageAllowanceV1::new(limit);
            let got = source_shape_metadata(&source, MODE, &observer, &mut storage);
            match refused {
                None => assert_eq!(got, Ok(shape(3, 3, 4, C))),
                Some(error) => assert_eq!(got, Err(error)),
            }
            assert_eq!(storage.live(), 0, "storage {limit} released");
        }
    }

    /// META-10: success, a forward refusal, a reverse refusal and teardown on
    /// the required 512 KiB stack; each path releases every container.
    #[test]
    fn s4_meta_10_lifecycle_on_512k_stack() {
        on_512k(|| {
            let source = mixed();
            for (window, outcome) in [
                (None, Ok(shape(3, 3, 4, C))),
                // The forward pass writes N = 4 memo cells first.
                (
                    Some(("meta memo write", 1)),
                    Err(MetaErrorV1::Observed(I1Error::ObservationInterrupted)),
                ),
                // Only the reverse pass charges frames.
                (
                    Some(("meta frame", 1)),
                    Err(MetaErrorV1::Observed(I1Error::ObservationInterrupted)),
                ),
            ] {
                let (observer, ledger) = metered(window);
                let mut storage = StorageAllowanceV1::new(usize::MAX);
                let got = source_shape_metadata(&source, MODE, &observer, &mut storage);
                assert_eq!(got, outcome);
                assert_eq!(storage.live(), 0, "{window:?} released");
                if window == Some(("meta memo write", 1)) {
                    let l = ledger.borrow();
                    assert_eq!(l.accepted.get("meta reverse storage"), None);
                }
            }
        });
    }

    /// An independent recursion over the definition (not the kernel's order),
    /// for fixtures without hand-derived tuples.
    fn naive(source: &ObjectTable) -> SourceShapeMetadataV1 {
        fn s(source: &ObjectTable, i: usize, cache: &mut Vec<Option<u64>>) -> u64 {
            if let Some(value) = cache[i] {
                return value;
            }
            let value = match &source[id(i)] {
                SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                    let mut total: u64 = 1;
                    for child in fields.iter().map(|f| f.index()) {
                        let term = if child < source.len() && child < i {
                            s(source, child, cache)
                        } else {
                            C
                        };
                        total = total.saturating_add(term).min(C);
                    }
                    total
                }
                _ => 1,
            };
            cache[i] = Some(value);
            value
        }
        let mut cache = vec![None; source.len()];
        let mut result = shape(0, 0, source.len() as u64, 0);
        for i in 0..source.len() {
            result.smax = result.smax.max(s(source, i, &mut cache));
            match &source[id(i)] {
                SemanticObject::Product(fields) => {
                    result.f = result.f.max(fields.len() as u64);
                    result.fp = result.fp.max(fields.len() as u64);
                }
                SemanticObject::Sum(fields) => result.f = result.f.max(fields.len() as u64),
                _ => {}
            }
        }
        result
    }

    /// META-11: current reached-root fixtures used only as metadata inputs;
    /// no provider runs and no E4-5 coverage is claimed.
    #[test]
    fn s4_meta_11_reached_fixture_tables_as_metadata_inputs() {
        on_512k(|| {
            use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
            let mut subjects: Vec<(String, ObjectTable)> = Vec::new();
            for name in ["textual_source_scalar", "compose_order", "forward_call"] {
                let typed =
                    super::super::super::super::source_eligibility::typed_positive_for_i3a(name);
                subjects.push((
                    name.into(),
                    typed.module().callable_signatures.objects.clone(),
                ));
            }
            for captures in [1, 2] {
                let (module, _) = curry_fixture(false, captures);
                subjects.push((
                    format!("curry{captures}"),
                    module.callable_signatures.objects.clone(),
                ));
            }
            for (label, objects) in subjects {
                let independent = naive(&objects);
                println!("S4_META_11 subject={label} metadata={independent:?}");
                run(&objects, independent);
            }
        });
    }

    /// META-12 (S4META-2): every effect is funded before it happens. The probe
    /// asserts, at each effect, that its family has been charged at least that
    /// many accepted units; here the whole transcript is also checked to be
    /// strictly charge-then-effect pairs with equal units, over the empty, a
    /// one-object, the mixed and the wide-sum subjects.
    #[test]
    fn s4_meta_12_every_effect_follows_its_own_charge() {
        for source in [
            table(vec![]),
            table(vec![SemanticObject::Unit]),
            mixed(),
            table(vec![SemanticObject::Unit, product(&[0]), sum(&[0, 0, 0])]),
        ] {
            probe::begin();
            let (observer, _) = metered(None);
            let mut storage = StorageAllowanceV1::new(usize::MAX);
            assert!(source_shape_metadata(&source, MODE, &observer, &mut storage).is_ok());
            let record = probe::snapshot();
            assert!(!record.transcript.is_empty());
            assert_eq!(record.transcript.len() % 2, 0);
            for pair in record.transcript.chunks(2) {
                let [(false, charged, c_units), (true, effected, e_units)] = pair else {
                    panic!("not a charge-then-effect pair: {pair:?}");
                };
                assert_eq!((charged, c_units), (effected, e_units));
            }
        }
    }

    /// The probe itself fails an effect that precedes its charge.
    #[test]
    #[should_panic(expected = "effect before charge")]
    fn s4_meta_12b_probe_rejects_an_unfunded_effect() {
        probe::begin();
        probe::effect("meta key", 1);
    }

    /// META-13: the literal ordered charge transcript of `[Unit]`, derived by
    /// hand from the code order (43 charges, each followed by its effect).
    #[test]
    fn s4_meta_13_literal_transcript_of_one_unit_object() {
        let want: [(&str, usize); 43] = [
            ("meta header", 1),
            ("meta storage extent", 1),
            ("meta forward storage", 2),
            ("meta object predicate", 1),
            ("meta key", 1),
            ("meta object read", 1),
            ("meta base", 1),
            ("meta child predicate", 1),
            ("meta update", 5),
            ("meta memo write", 1),
            ("meta ordinal", 1),
            ("meta object predicate", 1),
            ("meta census", 1),
            ("meta header", 1),
            ("meta storage extent", 1),
            ("meta reverse storage", 2),
            ("meta storage extent", 1),
            ("meta reverse storage", 2),
            ("meta memo init", 1),
            ("meta object predicate", 1),
            ("meta ordinal", 1),
            ("meta memo read", 1),
            ("meta key", 1),
            ("meta object read", 1),
            ("meta base", 1),
            ("meta frame", 1),
            ("meta stack test", 1),
            ("meta key", 1),
            ("meta object read", 1),
            ("meta child predicate", 1),
            ("meta update", 5),
            ("meta memo write", 1),
            ("meta frame", 1),
            ("meta parent test", 1),
            ("meta stack test", 1),
            ("meta object predicate", 1),
            ("meta census", 1),
            ("meta compare", 1),
            ("meta compare", 1),
            ("meta compare", 1),
            ("meta compare", 1),
            ("meta compare", 1),
            ("meta compare", 1),
        ];
        probe::begin();
        let (observer, _) = metered(None);
        let mut storage = StorageAllowanceV1::new(usize::MAX);
        let got = source_shape_metadata(
            &table(vec![SemanticObject::Unit]),
            MODE,
            &observer,
            &mut storage,
        );
        assert_eq!(got, Ok(shape(0, 0, 1, 1)));
        let record = probe::snapshot();
        let charges: Vec<(&str, usize)> = record
            .transcript
            .iter()
            .filter(|(is_effect, _, _)| !*is_effect)
            .map(|(_, family, units)| (*family, *units))
            .collect();
        assert_eq!(charges, want);
    }

    /// META-14 (S4META-1): unilateral faults. Each edits the semantics of ONE
    /// pass only; the comparison must reject it at the named field. A fault in
    /// shared code would hit both passes and pass here undetected, which is why
    /// the reverse pass carries its own implementation (META-15).
    #[test]
    fn s4_meta_14_unilateral_faults_are_caught_by_the_comparison() {
        let run_with = |fault: fault::Fault, source: &ObjectTable| {
            let _installed = fault::install(fault);
            let (observer, _) = metered(None);
            let mut storage = StorageAllowanceV1::new(usize::MAX);
            let got = source_shape_metadata(source, MODE, &observer, &mut storage);
            assert_eq!(storage.live(), 0, "{fault:?} released");
            got
        };
        // Baselines without a fault.
        let wide_sum = table(vec![SemanticObject::Unit, product(&[0]), sum(&[0, 0, 0])]);
        let saturating = table(vec![product(&[1]), SemanticObject::Unit]);
        run(&wide_sum, shape(3, 1, 3, 4));
        run(&saturating, shape(1, 1, 2, C));
        for (fault, source, field) in [
            (
                fault::Fault::ForwardSumAsProduct,
                &wide_sum,
                MetaFieldV1::Fp,
            ),
            (
                fault::Fault::ReverseSumAsProduct,
                &wide_sum,
                MetaFieldV1::Fp,
            ),
            (
                fault::Fault::ForwardCapAtBound,
                &saturating,
                MetaFieldV1::Smax,
            ),
            (
                fault::Fault::ReverseCapAtBound,
                &saturating,
                MetaFieldV1::Smax,
            ),
        ] {
            assert_eq!(
                run_with(fault, source),
                Err(MetaErrorV1::Mismatch(field)),
                "{fault:?}"
            );
        }
    }

    /// META-15 (S4META-1): source scan. Between the REVERSE markers no forward
    /// helper is called and neither forward constant is used, so the reverse
    /// pass cannot inherit a forward fault. Only `funded` and `named_charge`
    /// (charge and storage plumbing that decides no value) are common.
    #[test]
    fn s4_meta_15_reverse_region_shares_no_forward_helper() {
        let text = include_str!("i2p_c4_semantic_shape_metadata.rs");
        let begin = concat!("// REVERSE", "-BEGIN");
        let end = concat!("// REVERSE", "-END");
        let start = text.find(begin).expect("begin marker") + begin.len();
        let stop = start + text[start..].find(end).expect("end marker");
        let region = &text[start..stop];
        assert!(region.contains("fn reverse_read(") && region.contains("fn reverse_add("));
        assert!(region.contains("fn reverse<") && region.contains("impl ReverseTally"));
        let boundary = |name: &str, suffix: &str| -> Vec<usize> {
            let needle = format!("{name}{suffix}");
            region
                .match_indices(&needle)
                .filter(|(at, _)| {
                    !region[..*at]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_')
                })
                .map(|(at, _)| at)
                .collect()
        };
        for helper in [
            "compound", "capped", "finalize", "header", "census", "forward",
        ] {
            assert_eq!(
                boundary(helper, "("),
                Vec::<usize>::new(),
                "reverse region calls forward helper {helper}"
            );
        }
        for name in [
            "META_BOUND",
            "META_SATURATED",
            "Derived",
            "SourceShapeMetadataV1",
        ] {
            assert_eq!(
                boundary(name, ""),
                Vec::<usize>::new(),
                "reverse region uses forward item {name}"
            );
        }
    }

    /// META-16: the two additions agree on the boundary values where a cap
    /// defect would hide, yet are separate code.
    #[test]
    fn s4_meta_16_forward_and_reverse_addition_agree_at_the_boundary() {
        assert_eq!(REVERSE_BOUND, META_BOUND);
        assert_eq!(REVERSE_CAP, META_SATURATED);
        let values = [1, 2, 3, META_BOUND - 1, META_BOUND, META_SATURATED];
        for &total in &values {
            for &term in &values {
                let want = (total + term).min(META_SATURATED);
                assert_eq!(capped(total, term), want, "capped {total} {term}");
                assert_eq!(reverse_add(total, term), want, "reverse_add {total} {term}");
            }
        }
    }

    #[cfg(loom_c4_m2_link)]
    fn m2_observer(limit: usize) -> (AuthorityObservationV1, Rc<std::cell::Cell<[usize; 4]>>) {
        // Fixed POD counters; the Rc/closure owners are acquired while disarmed.
        let state = Rc::new(std::cell::Cell::new([0usize; 4]));
        let charged = state.clone();
        let observer = AuthorityObservationV1::new(move |work, amount| {
            let mut a = charged.get();
            let coordinate = if work == AuthorityWorkV1::RecordVisit {
                1
            } else {
                0
            };
            let next =
                a[coordinate]
                    .checked_add(amount)
                    .ok_or(AuthorityObservationFailureV1::Limit {
                        resource: "M2 logical arithmetic",
                        limit,
                    })?;
            if coordinate == 0 && next > limit {
                a[2] = amount;
                a[3] = a[0];
                charged.set(a);
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "M2 Operation",
                    limit,
                });
            }
            a[coordinate] = next;
            charged.set(a);
            Ok(())
        });
        // Prewarm the old inactive probe before a recorder window. Each named
        // control runs in a fresh process; old owning tests retain their probe.
        let _ = probe::snapshot();
        (observer, state)
    }

    #[cfg(loom_c4_m2_link)]
    fn m2_kernel(
        source: &ObjectTable,
        limit: usize,
        storage_limit: usize,
    ) -> (
        Result<SourceShapeMetadataV1, MetaErrorV1>,
        [usize; 4],
        crate::c4_m2_allocator_probe::Trace,
    ) {
        let (observer, counter) = m2_observer(limit);
        let mut storage = StorageAllowanceV1::new(storage_limit);
        // CAPACITY_LEDGER: this helper binds only the <=3-object controls below.
        // Three reserves/frees: E<=6, L<=2. Each reserve/drop uses 3 markers;
        // init uses 4, and forward write/reverse push/write/pop use <=16*N:
        // M<=25+16*N<=73. No marker count is inferred from callback absence.
        assert!(source.len() <= 3);
        let marker_demand = 25usize
            .checked_add(16usize.checked_mul(source.len()).unwrap())
            .unwrap();
        assert!(marker_demand <= 128);
        let ((result, live), trace) = crate::c4_m2_allocator_probe::record(6, 128, 2, || {
            let result = source_shape_metadata(source, MODE, &observer, &mut storage);
            (result, storage.live())
        });
        assert_eq!(live, 0);
        assert_eq!(trace.flags, 0);
        assert_eq!(trace.live_requested, 0);
        assert_eq!(trace.exported_generations, 0);
        (result, counter.get(), trace)
    }

    #[cfg(loom_c4_m2_link)]
    #[test]
    fn c4s4_m2_link_meta_funded_exact_one_short() {
        for limit in [3, 2] {
            let (observer, counts) = m2_observer(limit);
            let mut storage = StorageAllowanceV1::new(8);
            let ((result, capacity), trace) = crate::c4_m2_allocator_probe::record(2, 9, 1, || {
                match funded::<u64>(&observer, &mut storage, "meta forward storage", 1) {
                    Ok((values, bytes)) => {
                        let capacity = values.capacity();
                        drop(values);
                        storage.release(bytes);
                        (Ok(()), capacity)
                    }
                    Err(error) => (Err(error), 0),
                }
            });
            assert_eq!(trace.flags, 0);
            assert_eq!(storage.live(), 0);
            assert_eq!(trace.live_requested, 0);
            if limit == 3 {
                assert!(result.is_ok());
                assert!(capacity >= 1);
                assert_eq!(counts.get()[0], 3);
                assert_eq!(trace.events.len(), 2);
            } else {
                assert!(matches!(result, Err(MetaErrorV1::Observed(_))));
                assert_eq!(counts.get(), [1, 0, 2, 1]);
                assert!(trace.events.is_empty());
            }
        }
    }

    #[cfg(loom_c4_m2_link)]
    #[test]
    fn c4s4_m2_link_meta_comparison_exact_one_short() {
        let source = table(vec![SemanticObject::Unit]);
        for limit in [51, 50] {
            let (result, a, trace) =
                m2_kernel(&source, limit, 8 + std::mem::size_of::<ReverseFrame>());
            assert_eq!(a[1], 3);
            assert_eq!(trace.events.len(), 6);
            for (row, action, before_len, after_len) in [
                ("meta.forward", "write", 0, 1),
                ("meta.reverse.memo", "init", 0, 1),
                ("meta.reverse.memo", "write", 1, 1),
                ("meta.reverse.stack", "pop", 1, 0),
            ] {
                let before_action = match action {
                    "init" => "before-init",
                    "pop" => "before-pop",
                    _ => "before-write",
                };
                let after_action = match action {
                    "init" => "after-init",
                    "pop" => "after-pop",
                    _ => "after-write",
                };
                let before = trace
                    .markers
                    .iter()
                    .find(|m| m.row == row && m.action == before_action)
                    .unwrap();
                let after = trace
                    .markers
                    .iter()
                    .find(|m| {
                        m.row == row && m.action == after_action && m.operation == before.operation
                    })
                    .unwrap();
                assert_eq!((before.len, after.len), (before_len, after_len));
                assert_ne!(before.generation, 0);
                assert_eq!(
                    (
                        before.pointer,
                        before.capacity,
                        before.generation,
                        before.event_cursor
                    ),
                    (
                        after.pointer,
                        after.capacity,
                        after.generation,
                        after.event_cursor
                    )
                );
                assert!(trace.markers.iter().any(|m| m.row == row
                    && m.action == action
                    && m.operation == before.operation));
                assert!(
                    trace.markers.iter().any(|m| m.row == row
                        && m.action == "end"
                        && m.operation == before.operation)
                );
            }
            if limit == 51 {
                assert_eq!(result.unwrap(), shape(0, 0, 1, 1));
                assert_eq!(a, [51, 3, 0, 0]);
            } else {
                assert!(matches!(result, Err(MetaErrorV1::Observed(_))));
                assert_eq!(a, [50, 3, 1, 50]);
            }
        }
    }

    #[cfg(loom_c4_m2_link)]
    #[test]
    fn c4s4_m2_link_meta_storage_exact_one_short() {
        let source = table(vec![SemanticObject::Unit]);
        let g = std::mem::size_of::<ReverseFrame>();
        assert!(g > 0);
        let (result, _, exact) = m2_kernel(&source, 51, 8 + g);
        assert!(result.is_ok());
        let (result, a, short) = m2_kernel(&source, 51, 8 + g - 1);
        assert!(matches!(result, Err(MetaErrorV1::Storage { .. })));
        assert!(a[0] > 0);
        assert_eq!(a[2], 0);
        assert_eq!(exact.events.len(), 6);
        assert_eq!(short.events.len(), 4);
        assert!(
            !short
                .events
                .iter()
                .any(|e| e.row == "meta.reverse.stack" && e.pointer != 0)
        );
        println!("M2_STORAGE J=8 G={g} exact={} short={}", 8 + g, 8 + g - 1);
    }

    #[cfg(loom_c4_m2_link)]
    #[test]
    fn c4s4_m2_link_meta_lifetime_order() {
        for source in [
            table(vec![]),
            table(vec![SemanticObject::Unit]),
            table(vec![SemanticObject::Unit, product(&[0]), sum(&[0, 1])]),
        ] {
            let (result, _, trace) = m2_kernel(&source, usize::MAX, usize::MAX);
            assert!(result.is_ok());
            if source.is_empty() {
                assert!(trace.events.is_empty());
                continue;
            }
            use crate::c4_m2_allocator_probe::Method;
            let f = trace
                .events
                .iter()
                .position(|e| e.method == Method::Dealloc && e.row == "meta.forward")
                .unwrap();
            let r = trace
                .events
                .iter()
                .position(|e| e.method == Method::Alloc && e.row == "meta.reverse.memo")
                .unwrap();
            let s = trace
                .events
                .iter()
                .position(|e| e.method == Method::Dealloc && e.row == "meta.reverse.stack")
                .unwrap();
            let m = trace
                .events
                .iter()
                .position(|e| e.method == Method::Dealloc && e.row == "meta.reverse.memo")
                .unwrap();
            assert!(f < r && s < m);
            assert!(trace.peak_requested > 0);
        }
    }
}

/// Actual Entry mode under this executable's cfg; no u8 or proxy instantiation.
#[cfg(test)]
pub(in super::super::super) fn actual_entry_layouts()
-> [(&'static str, &'static str, usize, usize); 12] {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::initializer_entry::EntryDerivationModeV1;
    fn row<T>(id: &'static str) -> (&'static str, &'static str, usize, usize) {
        (
            id,
            std::any::type_name::<T>(),
            std::mem::size_of::<T>(),
            std::mem::align_of::<T>(),
        )
    }
    let _: fn(Derived<'static, EntryDerivationModeV1>) =
        |Derived {
             source,
             mode,
             metadata,
         }| {
            let _: &'static ObjectTable = source;
            let _: EntryDerivationModeV1 = mode;
            let _: SourceShapeMetadataV1 = metadata;
        };
    let _: fn(ReverseDerived<'static, EntryDerivationModeV1>) =
        |ReverseDerived {
             source,
             mode,
             tally,
             peak_frames,
         }| {
            let _: &'static ObjectTable = source;
            let _: EntryDerivationModeV1 = mode;
            let _: ReverseTally = tally;
            let _: usize = peak_frames;
        };
    [
        row::<EntryDerivationModeV1>("ENTRY::EntryDerivationModeV1"),
        row::<SourceShapeMetadataV1>("META::SourceShapeMetadataV1"),
        row::<ReverseFrame>("META::ReverseFrame"),
        row::<MetaErrorV1>("META::MetaErrorV1"),
        row::<MetaFieldV1>("META::MetaFieldV1"),
        row::<StorageAllowanceV1>("META::StorageAllowanceV1"),
        row::<Derived<'static, EntryDerivationModeV1>>("META::Derived<EntryDerivationModeV1>"),
        row::<ReverseTally>("META::ReverseTally"),
        row::<ReverseDerived<'static, EntryDerivationModeV1>>(
            "META::ReverseDerived<EntryDerivationModeV1>",
        ),
        row::<ObjectTable>("META::ObjectTable"),
        row::<Vec<u64>>("META::Vec<u64>"),
        row::<Vec<ReverseFrame>>("META::Vec<ReverseFrame>"),
    ]
}

// Concrete whole kernel types for default/test IR collection, not ABI guesses.
pub(super) const fn hmeta_layout_words() -> [usize; 8] {
    [
        std::mem::size_of::<ReverseFrame>(),
        std::mem::align_of::<ReverseFrame>(),
        std::mem::size_of::<Derived<'static, super::EntryDerivationModeV1>>(),
        std::mem::align_of::<Derived<'static, super::EntryDerivationModeV1>>(),
        std::mem::size_of::<ReverseDerived<'static, super::EntryDerivationModeV1>>(),
        std::mem::align_of::<ReverseDerived<'static, super::EntryDerivationModeV1>>(),
        std::mem::size_of::<StorageAllowanceV1>(),
        std::mem::align_of::<StorageAllowanceV1>(),
    ]
}
#[cfg(all(test, loom_c4_m2_link))]
pub(super) fn hmeta_m2_prewarm() {
    let _ = probe::snapshot();
}
#[cfg(all(test, loom_c4_m2_link))]
pub(super) mod hmeta_reserve_control {
    thread_local! { static REQUEST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
    pub(in super::super) fn force_after_owned_reserve(request: usize) {
        REQUEST.set(request);
    }
    pub(super) fn after_owned_reserve() -> bool {
        let n = REQUEST.get();
        if n == 0 {
            return false;
        }
        REQUEST.set(n - 1);
        n == 1
    }
}

#[cfg(test)]
pub(super) fn hmeta_test_limit(storage: &StorageAllowanceV1) -> usize {
    storage.limit
}
