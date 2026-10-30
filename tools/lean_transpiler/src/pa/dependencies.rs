//! SOURCE: P4Q dependency helpers (nonpublic functions). Direct dependencies are the constant
//! names reached from a declaration's type, value, recursor-rule right-hand sides and projection
//! targets, excluding the declaration itself, distinct and ordered by complete structured name
//! (segment by segment from the root; a string segment before a numeric one; strings by bytes,
//! numerals by value; a proper prefix first), as normalized.rs orders LeanQualifiedName.
//! Declared-group edges are reported separately, in source-index order, never merged into them.
//! Expressions are an admitted arena DAG: within one walk each expression is visited at most once,
//! on an explicit heap stack (no recursion); a closure runs one walk per declared name. Every
//! visit and distinct edge is charged before use against the persisted query_nodes and
//! dependency_edges bounds, and every workspace write (setup, bit, push, pop, sort move) is
//! charged before its effect; a refusal returns no partial value and refunds every grant.
use super::PaError;
use super::query::{DeclarationAnswer, KernelRecord, QuerySession, Visits};
use crate::g3::source::{CheckedSource, DeclRec, ExprRec, NameRec, Span};
use master_graph_types::composition::meter::{Account, Debit, Event};
use std::cmp::Ordering;
use std::mem::size_of;

/// SOURCE: An exactly reserved bit set over a fixed index universe, with its grant.
struct Bits {
    words: Vec<u64>,
    grant: u64,
}
impl Bits {
    /// SOURCE: Reserve the storage, price the descriptor and zero fill, then allocate and fill.
    fn new(universe: usize, a: &mut Account) -> Result<Self, PaError> {
        let n = universe.div_ceil(64);
        let grant = (n as u64).checked_mul(8).ok_or(PaError::Overflow)?;
        a.reserve(Event::PaQueryWrite, grant)?;
        if let Err(e) = a.charge(
            Event::PaQueryWrite,
            Debit {
                work: (n as u64).saturating_add(2),
                output: grant.saturating_add(size_of::<Vec<u64>>() as u64),
                ..Debit::NONE
            },
        ) {
            a.release(grant);
            return Err(e.into());
        }
        let mut words = Vec::new();
        if words.try_reserve_exact(n).is_err() {
            a.release(grant);
            return Err(PaError::AllocationFailed { bytes: grant });
        }
        if words.capacity() != n {
            drop(words);
            a.release(grant);
            return Err(PaError::RetentionInvariant);
        }
        words.resize(n, 0);
        Ok(Self { words, grant })
    }
    /// SOURCE: Sets bit `i` after pricing the word read/compare/write; returns whether it was new.
    fn insert(&mut self, i: u32, a: &mut Account) -> Result<bool, PaError> {
        let at = i as usize / 64;
        if at >= self.words.len() {
            return Err(PaError::RetentionInvariant);
        }
        a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 1,
                read: 8,
                compare: 8,
                output: 8,
                ..Debit::NONE
            },
        )?;
        let m = 1u64 << (i % 64);
        let fresh = self.words[at] & m == 0;
        self.words[at] |= m;
        Ok(fresh)
    }
    fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
}

/// SOURCE: How a finished id list is ordered.
#[derive(Clone, Copy)]
pub(super) enum Order {
    /// Source name-table index order (closure sets, group membership).
    Index,
    /// Complete structured-name order (direct dependencies).
    Structured,
}

/// SOURCE: An exactly reserved id list whose capacity is fixed before use; no reallocation.
struct Ids {
    ids: Vec<u32>,
    grant: u64,
}
impl Ids {
    /// SOURCE: Reserve the storage, price the descriptor write, then allocate.
    fn new(capacity: usize, a: &mut Account) -> Result<Self, PaError> {
        let grant = (capacity as u64).checked_mul(4).ok_or(PaError::Overflow)?;
        a.reserve(Event::PaQueryWrite, grant)?;
        if let Err(e) = a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 2,
                output: size_of::<Vec<u32>>() as u64,
                ..Debit::NONE
            },
        ) {
            a.release(grant);
            return Err(e.into());
        }
        let mut ids = Vec::new();
        if ids.try_reserve_exact(capacity).is_err() {
            a.release(grant);
            return Err(PaError::AllocationFailed { bytes: grant });
        }
        if ids.capacity() != capacity {
            drop(ids);
            a.release(grant);
            return Err(PaError::RetentionInvariant);
        }
        Ok(Self { ids, grant })
    }
    /// SOURCE: One priced element and length write; never past the reserved capacity.
    fn push(&mut self, id: u32, a: &mut Account) -> Result<(), PaError> {
        if self.ids.len() == self.ids.capacity() {
            return Err(PaError::OutputLength);
        }
        a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 1,
                output: 4 + size_of::<usize>() as u64,
                ..Debit::NONE
            },
        )?;
        self.ids.push(id);
        Ok(())
    }
    /// SOURCE: One priced element read and length write.
    fn pop(&mut self, a: &mut Account) -> Result<Option<u32>, PaError> {
        if self.ids.is_empty() {
            return Ok(None);
        }
        a.charge(
            Event::PaQueryWrite,
            Debit {
                work: 1,
                read: 4,
                output: size_of::<usize>() as u64,
                ..Debit::NONE
            },
        )?;
        Ok(self.ids.pop())
    }
    fn release(self, a: &mut Account) {
        let g = self.grant;
        drop(self);
        a.release(g);
    }
    /// SOURCE: A metered stable bottom-up merge sort through an exactly reserved scratch list.
    /// Every id read, comparison and element move is priced before it happens. The two buffers
    /// alternate roles in place (no descriptor is moved). Returns the sorted list with its own
    /// grant; the other buffer is dropped and its grant refunded. On a refusal both buffers are
    /// dropped and both grants refunded.
    fn finish(
        self,
        order: Order,
        s: &CheckedSource<'_>,
        a: &mut Account,
    ) -> Result<(Vec<u32>, u64), PaError> {
        let Ids {
            ids: mut x,
            grant: xg,
        } = self;
        let n = x.len();
        if n < 2 {
            return Ok((x, xg));
        }
        let Ids {
            ids: mut y,
            grant: yg,
        } = match Ids::new(n, a) {
            Ok(b) => b,
            Err(e) => {
                drop(x);
                a.release(xg);
                return Err(e);
            }
        };
        // SOURCE: Which buffer holds the latest complete pass: the original `x` or scratch `y`.
        let mut in_x = true;
        let run = (|| -> Result<(), PaError> {
            a.charge(
                Event::PaQueryWrite,
                Debit {
                    work: n as u64,
                    output: (n as u64).checked_mul(4).ok_or(PaError::Overflow)?,
                    ..Debit::NONE
                },
            )?;
            y.resize(n, 0);
            let mut width = 1usize;
            while width < n {
                if in_x {
                    merge_pass(&x, &mut y, width, order, s, a)?;
                } else {
                    merge_pass(&y, &mut x, width, order, s, a)?;
                }
                in_x = !in_x;
                width = width.saturating_mul(2);
            }
            Ok(())
        })();
        if let Err(e) = run {
            drop(x);
            drop(y);
            a.release(xg);
            a.release(yg);
            return Err(e);
        }
        // SOURCE: Keep the buffer holding the last pass with its own grant; refund the other.
        if in_x {
            drop(y);
            a.release(yg);
            Ok((x, xg))
        } else {
            drop(x);
            a.release(xg);
            Ok((y, yg))
        }
    }
}

/// SOURCE: One merge pass of runs of `width` from `src` into `dst` (equal lengths).
fn merge_pass(
    src: &[u32],
    dst: &mut [u32],
    width: usize,
    order: Order,
    s: &CheckedSource<'_>,
    a: &mut Account,
) -> Result<(), PaError> {
    let n = src.len();
    if dst.len() != n {
        return Err(PaError::RetentionInvariant);
    }
    let mut i = 0;
    while i < n {
        let mid = i.saturating_add(width).min(n);
        let end = i.saturating_add(width.saturating_mul(2)).min(n);
        let (mut l, mut r) = (i, mid);
        for k in i..end {
            let left = if l < mid && r < end {
                compare(src, l, r, order, s, a)? != Ordering::Greater
            } else {
                l < mid
            };
            a.charge(
                Event::PaQueryWrite,
                Debit {
                    work: 1,
                    read: 4,
                    output: 4,
                    ..Debit::NONE
                },
            )?;
            if left {
                dst[k] = src[l];
                l += 1;
            } else {
                dst[k] = src[r];
                r += 1;
            }
        }
        i = end;
    }
    Ok(())
}

/// SOURCE: A priced comparison of ids `src[l]` and `src[r]` under `order`: both 4-byte reads
/// and the id comparison are charged before either id is loaded.
fn compare(
    src: &[u32],
    l: usize,
    r: usize,
    order: Order,
    s: &CheckedSource<'_>,
    a: &mut Account,
) -> Result<Ordering, PaError> {
    a.charge(
        Event::PaQueryRead,
        Debit {
            work: 1,
            read: 8,
            compare: 8,
            ..Debit::NONE
        },
    )?;
    let (x, y) = (src[l], src[r]);
    match order {
        Order::Index => Ok(x.cmp(&y)),
        Order::Structured => structured(s, x, y, a),
    }
}

/// SOURCE: One priced name-table record read.
fn name_record(s: &CheckedSource<'_>, n: u32, a: &mut Account) -> Result<NameRec, PaError> {
    a.charge(
        Event::PaQueryRead,
        Debit {
            work: 1,
            read: size_of::<NameRec>() as u64,
            ..Debit::NONE
        },
    )?;
    s.names()
        .get(n as usize)
        .copied()
        .ok_or(PaError::RetentionInvariant)
}

/// SOURCE: The number of segments of name `n`, walking parents to the anonymous root.
fn depth(s: &CheckedSource<'_>, mut n: u32, a: &mut Account) -> Result<usize, PaError> {
    let mut d = 0usize;
    loop {
        match name_record(s, n, a)? {
            NameRec::Anonymous => return Ok(d),
            NameRec::Str { pre, .. } | NameRec::Num { pre, .. } => {
                d += 1;
                if d > s.names().len() {
                    return Err(PaError::RetentionInvariant);
                }
                n = pre;
            }
        }
    }
}

/// SOURCE: The record of the ancestor `up` parent steps above `n` (0 is `n` itself).
fn ancestor(
    s: &CheckedSource<'_>,
    mut n: u32,
    up: usize,
    a: &mut Account,
) -> Result<NameRec, PaError> {
    for _ in 0..up {
        match name_record(s, n, a)? {
            NameRec::Str { pre, .. } | NameRec::Num { pre, .. } => n = pre,
            NameRec::Anonymous => return Err(PaError::RetentionInvariant),
        }
    }
    name_record(s, n, a)
}

/// SOURCE: Complete structured-name order, segment by segment from the root.
fn structured(s: &CheckedSource<'_>, x: u32, y: u32, a: &mut Account) -> Result<Ordering, PaError> {
    if x == y {
        return Ok(Ordering::Equal);
    }
    let (dx, dy) = (depth(s, x, a)?, depth(s, y, a)?);
    for k in 1..=dx.min(dy) {
        let (sx, sy) = (ancestor(s, x, dx - k, a)?, ancestor(s, y, dy - k, a)?);
        // SOURCE: The two records' segment kinds are compared first.
        a.charge(
            Event::PaQueryRead,
            Debit {
                work: 1,
                compare: 2,
                ..Debit::NONE
            },
        )?;
        let o = match (sx, sy) {
            (NameRec::Str { text: p, .. }, NameRec::Str { text: q, .. }) => {
                let (p, q) = (s.text(p), s.text(q));
                a.charge(
                    Event::PaQueryRead,
                    Debit {
                        work: 1,
                        read: (p.len() + q.len()) as u64,
                        compare: (p.len() + q.len()) as u64,
                        ..Debit::NONE
                    },
                )?;
                p.cmp(q)
            }
            (NameRec::Num { value: p, .. }, NameRec::Num { value: q, .. }) => {
                a.charge(
                    Event::PaQueryRead,
                    Debit {
                        work: 1,
                        read: 16,
                        compare: 16,
                        ..Debit::NONE
                    },
                )?;
                p.cmp(&q)
            }
            (NameRec::Str { .. }, NameRec::Num { .. }) => Ordering::Less,
            (NameRec::Num { .. }, NameRec::Str { .. }) => Ordering::Greater,
            _ => return Err(PaError::RetentionInvariant),
        };
        if o != Ordering::Equal {
            return Ok(o);
        }
    }
    a.charge(
        Event::PaQueryRead,
        Debit {
            work: 1,
            read: 2 * size_of::<usize>() as u64,
            compare: 2 * size_of::<usize>() as u64,
            ..Debit::NONE
        },
    )?;
    Ok(dx.cmp(&dy))
}

/// SOURCE: The expression roots of a declaration: type, value, every recursor rule right-hand side.
fn roots(
    q: &QuerySession<'_>,
    d: &DeclarationAnswer,
    out: &mut [u32; 2],
) -> Result<(usize, Span), PaError> {
    out[0] = d.ty;
    let mut n = 1;
    if let Some(v) = d.value {
        out[1] = v;
        n = 2;
    }
    let rules = match d.kernel {
        KernelRecord::Recursor(x) => x.rules,
        _ => Span::default(),
    };
    let end = (rules.start as usize)
        .checked_add(rules.len as usize)
        .ok_or(PaError::Overflow)?;
    if end > q.source().rules().len() {
        return Err(PaError::RetentionInvariant);
    }
    Ok((n, rules))
}

/// SOURCE: Walks the expression DAG from `roots`, calling `found` once per distinct referenced
/// constant or projection-target name other than the declaration's own name. One charged node
/// visit per distinct expression of this walk.
fn walk(
    q: &QuerySession<'_>,
    d: &DeclarationAnswer,
    v: &mut Visits,
    a: &mut Account,
    mut found: impl FnMut(u32, &mut Visits, &mut Account) -> Result<(), PaError>,
) -> Result<(), PaError> {
    let s = q.source();
    let r = q.retained();
    let exprs = s.exprs();
    let mut seen = Bits::new(exprs.len(), a)?;
    let mut names = match Bits::new(s.names().len(), a) {
        Ok(b) => b,
        Err(e) => {
            seen.release(a);
            return Err(e);
        }
    };
    // SOURCE: The stack never holds more than one entry per distinct expression plus roots.
    let mut stack = match Ids::new(exprs.len().saturating_add(2), a) {
        Ok(x) => x,
        Err(e) => {
            names.release(a);
            seen.release(a);
            return Err(e);
        }
    };
    let result = (|| -> Result<(), PaError> {
        let mut first = [0u32; 2];
        let (n, rules) = roots(q, d, &mut first)?;
        for &e in &first[..n] {
            if seen.insert(e, a)? {
                stack.push(e, a)?;
            }
        }
        let rule_start = rules.start as usize;
        for rule in &s.rules()[rule_start..rule_start + rules.len as usize] {
            v.read(size_of::<crate::g3::source::RuleRec>() as u64, r, a)?;
            if seen.insert(rule.rhs, a)? {
                stack.push(rule.rhs, a)?;
            }
        }
        while let Some(e) = stack.pop(a)? {
            v.read(size_of::<ExprRec>() as u64, r, a)?;
            let node = *exprs.get(e as usize).ok_or(PaError::RetentionInvariant)?;
            let mut next = [u32::MAX; 3];
            match node {
                ExprRec::BVar(_) | ExprRec::Sort(_) | ExprRec::NatVal(_) | ExprRec::StrVal(_) => {}
                ExprRec::Const { name, .. } => {
                    if name != d.name && names.insert(name, a)? {
                        found(name, v, a)?;
                    }
                }
                ExprRec::App { function, argument } => {
                    next[..2].copy_from_slice(&[function, argument])
                }
                ExprRec::Lam {
                    binder_type, body, ..
                }
                | ExprRec::Pi {
                    binder_type, body, ..
                } => next[..2].copy_from_slice(&[binder_type, body]),
                ExprRec::Let {
                    binder_type,
                    value,
                    body,
                    ..
                } => next = [binder_type, value, body],
                ExprRec::Proj {
                    type_name,
                    structure,
                    ..
                } => {
                    if type_name != d.name && names.insert(type_name, a)? {
                        found(type_name, v, a)?;
                    }
                    next[0] = structure;
                }
                ExprRec::MData { expr, .. } => next[0] = expr,
            }
            for c in next {
                if c != u32::MAX && seen.insert(c, a)? {
                    stack.push(c, a)?;
                }
            }
        }
        Ok(())
    })();
    stack.release(a);
    names.release(a);
    seen.release(a);
    result
}

/// SOURCE: Distinct direct dependencies of one declaration (self excluded), in structured-name
/// order, with their exact grant.
pub(super) fn direct_dependencies(
    q: &QuerySession<'_>,
    d: &DeclarationAnswer,
    v: &mut Visits,
    a: &mut Account,
) -> Result<(Vec<u32>, u64), PaError> {
    let r = q.retained();
    let cap = (r.limits().dependency_edges as usize).min(q.source().names().len());
    let mut out = Ids::new(cap, a)?;
    let walked = walk(q, d, v, a, |name, v, a| {
        v.edge(r, a)?;
        out.push(name, a)
    });
    if let Err(e) = walked {
        out.release(a);
        return Err(e);
    }
    out.finish(Order::Structured, q.source(), a)
}

/// SOURCE: Distinct declared-group names in source-index order: the `all` span, an inductive
/// block's types, constructors and recursors, and a constructor's inductive. Charged as edges,
/// never as dependencies; group membership may include the declaration itself.
pub(super) fn declared_group_edges(
    q: &QuerySession<'_>,
    d: &DeclarationAnswer,
    v: &mut Visits,
    a: &mut Account,
) -> Result<(Vec<u32>, u64), PaError> {
    let s = q.source();
    let r = q.retained();
    let mut names = Bits::new(s.names().len(), a)?;
    let cap = (r.limits().dependency_edges as usize).min(s.names().len());
    let mut out = match Ids::new(cap, a) {
        Ok(x) => x,
        Err(e) => {
            names.release(a);
            return Err(e);
        }
    };
    let result = (|| -> Result<(), PaError> {
        let mut emit = |n: u32, v: &mut Visits, a: &mut Account, out: &mut Ids| {
            if names.insert(n, a)? {
                v.edge(r, a)?;
                out.push(n, a)?;
            }
            Ok::<(), PaError>(())
        };
        for &n in q.source().children(d.group) {
            v.read(4, r, a)?;
            emit(n, v, a, &mut out)?;
        }
        if let KernelRecord::Constructor(c) = d.kernel {
            emit(c.induct, v, a, &mut out)?;
        }
        // SOURCE: An inductive block's member tables, located through the declaration's line.
        let line = d.wire_line;
        for (i, x) in s.decls().iter().enumerate() {
            v.read(size_of::<DeclRec>() as u64, r, a)?;
            if s.decl_lines().get(i) != Some(&line) {
                continue;
            }
            if let DeclRec::Inductive { types, ctors, recs } = *x {
                let t = types.start as usize..(types.start + types.len) as usize;
                let c = ctors.start as usize..(ctors.start + ctors.len) as usize;
                let k = recs.start as usize..(recs.start + recs.len) as usize;
                for y in s.types().get(t).ok_or(PaError::RetentionInvariant)? {
                    v.read(size_of::<crate::g3::source::TypeRec>() as u64, r, a)?;
                    emit(y.name, v, a, &mut out)?;
                }
                for y in s.ctors().get(c).ok_or(PaError::RetentionInvariant)? {
                    v.read(size_of::<crate::g3::source::CtorRec>() as u64, r, a)?;
                    emit(y.name, v, a, &mut out)?;
                }
                for y in s.recs().get(k).ok_or(PaError::RetentionInvariant)? {
                    v.read(size_of::<crate::g3::source::RecRec>() as u64, r, a)?;
                    emit(y.name, v, a, &mut out)?;
                }
            }
            break;
        }
        Ok(())
    })();
    names.release(a);
    if let Err(e) = result {
        out.release(a);
        return Err(e);
    }
    out.finish(Order::Index, s, a)
}

/// SOURCE: The complete closure over direct dependencies from `root`, cycle-safe through a
/// visited bit set. Referenced names with no source declaration are external leaves. Returns the
/// index-sorted declared and external lists and their summed grant; any refusal releases all.
pub(super) fn bounded_dependency_closure(
    q: &QuerySession<'_>,
    root: &DeclarationAnswer,
    v: &mut Visits,
    a: &mut Account,
) -> Result<(Vec<u32>, Vec<u32>, u64), PaError> {
    let s = q.source();
    let r = q.retained();
    let universe = s.names().len();
    let cap = (r.limits().query_nodes as usize).min(universe);
    let mut seen = Bits::new(universe, a)?;
    let mut declared = match Ids::new(cap, a) {
        Ok(x) => x,
        Err(e) => {
            seen.release(a);
            return Err(e);
        }
    };
    let mut external = match Ids::new(cap, a) {
        Ok(x) => x,
        Err(e) => {
            declared.release(a);
            seen.release(a);
            return Err(e);
        }
    };
    let mut queue = match Ids::new(cap, a) {
        Ok(x) => x,
        Err(e) => {
            external.release(a);
            declared.release(a);
            seen.release(a);
            return Err(e);
        }
    };
    let result = (|| -> Result<(), PaError> {
        seen.insert(root.name, a)?;
        queue.push(root.name, a)?;
        let mut head = 0;
        while head < queue.ids.len() {
            a.charge(
                Event::PaQueryRead,
                Debit {
                    work: 1,
                    read: 4,
                    ..Debit::NONE
                },
            )?;
            let name = queue.ids[head];
            head += 1;
            if !q.is_declared(name, a)? {
                external.push(name, a)?;
                continue;
            }
            let d = q.declaration_with(name, v, a)?;
            declared.push(name, a)?;
            walk(q, &d, v, a, |dep, v, a| {
                v.edge(r, a)?;
                if seen.insert(dep, a)? {
                    queue.push(dep, a)?;
                }
                Ok(())
            })?;
        }
        Ok(())
    })();
    queue.release(a);
    seen.release(a);
    if let Err(e) = result {
        external.release(a);
        declared.release(a);
        return Err(e);
    }
    let (dv, dg) = match declared.finish(Order::Index, s, a) {
        Ok(x) => x,
        Err(e) => {
            external.release(a);
            return Err(e);
        }
    };
    let (ev, eg) = match external.finish(Order::Index, s, a) {
        Ok(x) => x,
        Err(e) => {
            drop(dv);
            a.release(dg);
            return Err(e);
        }
    };
    Ok((dv, ev, dg + eg))
}
