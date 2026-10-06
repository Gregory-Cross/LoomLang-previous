//! Independent V3 expectations: fresh core view, Tarjan membership, independent
//! buckets and a bitmap ready queue. Byte primitives, the fallible sorts and the
//! bind, make_graph and finish_partition services are shared with the builder.
use super::*;
use legacy::same;
use records::{Identity, Product, v3};
use std::cmp::Ordering;

fn row_set(s: &Scope, out: &mut Owned<u8>, mut rows: Owned<Owned<u8>>) -> Result<()> {
    sort(&mut rows, |a, b| s.compare(a, b))?;
    for pair in rows.windows(2) {
        if s.compare(&pair[0], &pair[1])? != Ordering::Less {
            return Err(Error::Malformed("independent duplicate row"));
        }
    }
    out.len_field(rows.len())?;
    for row in rows.iter() {
        s.charge(VISIT, 1)?;
        out.append(row)?;
    }
    Ok(())
}
fn independent_order(s: &Scope, n: usize, pairs: &[(usize, usize)]) -> Result<Owned<usize>> {
    let mut pending = Owned::with_capacity(s, n)?;
    let mut reverse = Owned::with_capacity(s, n)?;
    for _ in 0..n {
        pending.push(0usize)?;
        reverse.push(Owned::new(s))?;
    }
    for &(caller, callee) in pairs {
        s.charge(GRAPH, 1)?;
        if caller >= n || callee >= n || caller == callee {
            return Err(Error::Malformed("independent condensation endpoint"));
        }
        pending[caller] = pending[caller].checked_add(1).ok_or(Error::Overflow)?;
        reverse[callee].push(caller)?;
    }
    let mut ready = Owned::with_capacity(s, n.div_ceil(64))?;
    for _ in 0..n.div_ceil(64) {
        ready.push(0u64)?;
    }
    for (rank, &count) in pending.iter().enumerate() {
        s.charge(GRAPH, 1)?;
        if count == 0 {
            ready[rank / 64] |= 1u64 << (rank % 64);
        }
    }
    let mut result = Owned::with_capacity(s, n)?;
    while result.len() < n {
        let mut next = None;
        for (word, bits) in ready.iter().enumerate() {
            s.charge(GRAPH, 1)?;
            if *bits != 0 {
                next = Some(word * 64 + bits.trailing_zeros() as usize);
                break;
            }
        }
        let rank = next.ok_or(Error::Malformed("independent cyclic condensation"))?;
        ready[rank / 64] &= !(1u64 << (rank % 64));
        result.push(rank)?;
        for &caller in reverse[rank].iter() {
            s.charge(GRAPH, 1)?;
            pending[caller] = pending[caller]
                .checked_sub(1)
                .ok_or(Error::Malformed("independent pending underflow"))?;
            if pending[caller] == 0 {
                ready[caller / 64] |= 1u64 << (caller % 64);
            }
        }
    }
    Ok(result)
}
struct Expected {
    component: usize,
    groups: [Owned<usize>; 5],
    slice: Identity,
    record: Identity,
}

/// A fresh core-side projection, not yet bound. Its only production source is
/// `project`; `view::equal` reads it before `finish`.
pub(super) struct Projected<'a>(view::View<'a>);

/// Checker-owned inputs: a fresh bind, graph and Tarjan partition over one
/// projection. Private fields; field order is the release order.
pub(super) struct Inputs<'a> {
    partition: graph::Partition,
    // Held only to keep today's live span and release order.
    _graph: graph::Graph,
    bound: view::Bound,
    view: view::View<'a>,
}

pub(super) fn project<'a>(s: &Scope, c: view::CoreBehavior<'a>) -> Result<Projected<'a>> {
    view::View::independent(s, c).map(Projected)
}

impl<'a> Projected<'a> {
    pub(super) fn view(&self) -> &view::View<'a> {
        &self.0
    }
    pub(super) fn finish(self, s: &Scope) -> Result<Inputs<'a>> {
        let projected = self.0;
        let bound = view::bind(s, &projected)?;
        let checked_graph = graph::make_graph(s, projected.owners.len(), &bound.pairs)?;
        let partition = graph::components_i(s, &checked_graph)?;
        Ok(Inputs {
            partition,
            _graph: checked_graph,
            bound,
            view: projected,
        })
    }
    /// Model controls only; the bind, graph and partition still come from
    /// `finish`.
    #[cfg(test)]
    pub(super) fn from_model(v: view::View<'a>) -> Self {
        Self(v)
    }
}

impl<'a> Inputs<'a> {
    pub(super) fn view(&self) -> &view::View<'a> {
        &self.view
    }
    pub(super) fn bound(&self) -> &view::Bound {
        &self.bound
    }
    pub(super) fn partition(&self) -> &graph::Partition {
        &self.partition
    }
}

fn expected_profile(s: &Scope) -> Result<Identity> {
    let mut schema = Owned::new(s);
    schema.framed(b"loom.effect-audit.operational-summary-schema.v1")?;
    schema.u16(1)?;
    schema.append(b"exact-tree-order;recursive-schema;explicit-no-recursive-scc")?;
    let profile = v3(s, records::PROFILE, |out| {
        out.framed(&schema)?;
        out.u8(1)?;
        out.u8(1)
    })?;
    drop(schema);
    Ok(profile)
}

/// Expected local slices and records. No builder product and no aggregate
/// behavior identity is in scope.
fn expected_locals(s: &Scope, inputs: &Inputs<'_>, profile: &Identity) -> Result<Owned<Expected>> {
    let (v, b, p) = (&inputs.view, &inputs.bound, &inputs.partition);
    // Independent ownership tables are built from independently resolved core
    // fields. No builder group, component number or rank is an expected input.
    let mut groups: Owned<[Owned<usize>; 5]> = Owned::with_capacity(s, p.members.len())?;
    for _ in p.members.iter() {
        groups.push(std::array::from_fn(|_| Owned::new(s)))?;
    }
    for i in (0..v.occurrences.len()).rev() {
        s.charge(VISIT, 1)?;
        groups[p.component[b.occurrence_owners[i]]][0].push(i)?;
    }
    for i in (0..v.direct.len()).rev() {
        s.charge(VISIT, 1)?;
        groups[p.component[b.direct[i].0]][1].push(i)?;
    }
    for i in (0..v.candidates.len()).rev() {
        s.charge(VISIT, 1)?;
        groups[p.component[b.candidates[i].0]][2].push(i)?;
    }
    for i in (0..v.open.len()).rev() {
        s.charge(VISIT, 1)?;
        groups[p.component[b.open[i].0]][3].push(i)?;
    }
    for i in (0..v.iterations.len()).rev() {
        s.charge(VISIT, 1)?;
        groups[p.component[b.iteration_owners[i]]][4].push(i)?;
    }
    let mut expected = Owned::with_capacity(s, p.members.len())?;
    for component in 0..p.members.len() {
        s.charge(GRAPH, 1)?;
        let mut group = std::mem::replace(
            &mut groups[component],
            std::array::from_fn(|_| Owned::new(s)),
        );
        for population in &mut group {
            sort(population, |a, b| s.scalar_cmp(a, b))?;
        }
        let slice = v3(s, records::SLICE, |out| {
            out.framed(&profile.bytes)?;
            out.u8(if group[3].is_empty() { 1 } else { 2 })?;
            out.len_field(p.members[component].len())?;
            for &owner in p.members[component].iter() {
                s.charge(VISIT, 1)?;
                out.framed(v.owners[owner])?;
            }
            for population in 0..5 {
                let mut rows = Owned::with_capacity(s, group[population].len())?;
                for &i in group[population].iter() {
                    s.charge(VISIT, 1)?;
                    let mut row = Owned::new(s);
                    match population {
                        0 => {
                            let r = &v.occurrences[i];
                            row.u32(p.position[b.occurrence_owners[i]] as u32)?;
                            row.path(r.path)?;
                            row.u8(r.kind)?;
                            if let Some(path) = r.callback {
                                row.u8(1)?;
                                row.path(path)?;
                            } else {
                                row.u8(0)?;
                            }
                            row.framed(r.id)?;
                        }
                        1 | 2 => {
                            let (r, (source, target, _)) = if population == 1 {
                                (&v.direct[i], b.direct[i])
                            } else {
                                (&v.candidates[i], b.candidates[i])
                            };
                            row.u32(p.position[source] as u32)?;
                            row.framed(r.occurrence)?;
                            if population == 2 {
                                row.u32(
                                    r.ordinal
                                        .ok_or(Error::Malformed("independent candidate ordinal"))?,
                                )?;
                            }
                            if p.component[target] == component {
                                row.u8(1)?;
                                row.u32(p.position[target] as u32)?;
                            } else {
                                row.u8(2)?;
                                row.framed(v.owners[target])?;
                            }
                        }
                        3 => {
                            let r = &v.open[i];
                            row.u32(p.position[b.open[i].0] as u32)?;
                            row.framed(r.occurrence)?;
                            row.framed(r.protocol)?;
                            row.u8(r.kind)?;
                        }
                        4 => {
                            let r = &v.iterations[i];
                            row.u32(p.position[b.iteration_owners[i]] as u32)?;
                            row.path(r.path)?;
                            row.u16(r.captures)?;
                        }
                        _ => unreachable!(),
                    }
                    rows.push(row)?;
                }
                row_set(s, out, rows)?;
            }
            Ok(())
        })?;
        let record = v3(s, records::RECORD, |out| out.framed(&slice.bytes))?;
        expected.push(Expected {
            component,
            groups: group,
            slice,
            record,
        })?;
    }
    drop(groups);
    record_sort(s, &mut expected, |a, b| {
        s.compare(&a.record.bytes, &b.record.bytes)
    })?;
    Ok(expected)
}

pub(super) fn verify(
    s: &Scope,
    inputs: &Inputs<'_>,
    behavior: &[u8],
    actual: &Product,
) -> Result<()> {
    let profile = expected_profile(s)?;
    check_identity(s, &profile, &actual.profile)?;
    let expected = expected_locals(s, inputs, &profile)?;
    let (v, b, p) = (&inputs.view, &inputs.bound, &inputs.partition);
    same(
        s,
        &expected.len(),
        &actual.records.len(),
        "V3 record coverage",
    )?;
    let mut ranks = Owned::with_capacity(s, expected.len())?;
    for _ in expected.iter() {
        ranks.push(usize::MAX)?;
    }
    for (rank, (e, a)) in expected.iter().zip(actual.records.iter()).enumerate() {
        s.charge(VISIT, 1)?;
        ranks[e.component] = rank;
        check_identity(s, &e.slice, &a.slice)?;
        check_identity(s, &e.record, &a.record)?;
        same_scalars(
            s,
            &p.members[e.component],
            &a.members,
            "V3 member correspondence",
        )?;
        for (expected, actual) in e.groups.iter().zip(a.rows.iter()) {
            same_scalars(s, expected, actual, "V3 source group correspondence")?;
        }
    }
    same(
        s,
        &v.owners.len(),
        &actual.owner_members.len(),
        "V3 member index totality",
    )?;
    let mut member_rows = Owned::with_capacity(s, v.owners.len())?;
    let mut member_order = Owned::with_capacity(s, v.owners.len())?;
    for owner in 0..v.owners.len() {
        s.charge(GRAPH, 1)?;
        let rank = ranks[p.component[owner]];
        let member = p.position[owner];
        member_order.push(owner)?;
        let mut row = Owned::new(s);
        row.framed(v.owners[owner])?;
        row.u32(rank as u32)?;
        row.u32(member as u32)?;
        member_rows.push(row)?;
    }
    sort(&mut member_order, |a, b| {
        s.compare(&member_rows[*a], &member_rows[*b])
    })?;
    for (position, &owner) in member_order.iter().enumerate() {
        same(
            s,
            &(owner, ranks[p.component[owner]], p.position[owner]),
            &actual.owner_members[position],
            "V3 member index",
        )?;
    }
    let mut pairs = Owned::new(s);
    // Use the independent concrete relation populations, not A's adjacency or
    // condensation. Multiplicity is erased only in this numeric quotient set.
    for relation in b.direct.iter().chain(b.candidates.iter()) {
        s.charge(GRAPH, 1)?;
        let a = ranks[p.component[relation.0]];
        let z = ranks[p.component[relation.1]];
        if a != z {
            pairs.push((a, z))?;
        }
    }
    sort(&mut pairs, |a, b| s.scalar_cmp(a, b))?;
    let mut used = 0;
    for i in 0..pairs.len() {
        s.charge(GRAPH, 1)?;
        if used == 0 || s.scalar_cmp(&pairs[i], &pairs[used - 1])? != Ordering::Equal {
            pairs[used] = pairs[i];
            used += 1;
        }
    }
    pairs.truncate(used);
    sort(&mut pairs, |a, b| {
        let mut left = [0u8; 8];
        let mut right = [0u8; 8];
        left[..4].copy_from_slice(&(a.0 as u32).to_le_bytes());
        left[4..].copy_from_slice(&(a.1 as u32).to_le_bytes());
        right[..4].copy_from_slice(&(b.0 as u32).to_le_bytes());
        right[4..].copy_from_slice(&(b.1 as u32).to_le_bytes());
        s.compare(&left, &right)
    })?;
    same_scalars(s, &pairs, &actual.condensation, "V3 condensation")?;
    let order = independent_order(s, expected.len(), &pairs)?;
    same_scalars(s, &order, &actual.order, "V3 current-ready order")?;
    let authority = v3(s, records::AUTHORITY, |out| {
        out.framed(&profile.bytes)?;
        out.framed(behavior)?;
        out.len_field(expected.len())?;
        for r in expected.iter() {
            s.charge(VISIT, 1)?;
            out.framed(&r.record.bytes)?;
        }
        row_set(s, out, member_rows)?;
        let mut rows = Owned::with_capacity(s, pairs.len())?;
        for &(a, b) in pairs.iter() {
            s.charge(VISIT, 1)?;
            let mut row = Owned::new(s);
            row.u32(a as u32)?;
            row.u32(b as u32)?;
            rows.push(row)?;
        }
        row_set(s, out, rows)?;
        out.len_field(order.len())?;
        for &rank in order.iter() {
            s.charge(VISIT, 1)?;
            out.u32(rank as u32)?;
        }
        Ok(())
    })?;
    check_identity(s, &authority, &actual.authority)?;
    let mut identities = Owned::new(s);
    identities.push(&profile)?;
    identities.push(&authority)?;
    for r in expected.iter() {
        identities.push(&r.slice)?;
        identities.push(&r.record)?;
    }
    records::check_collisions(s, &identities)
}
pub(super) fn check_identity(s: &Scope, expected: &Identity, actual: &Identity) -> Result<()> {
    s.equal(expected.domain, actual.domain, "V3 domain")?;
    s.equal(&expected.bytes, &actual.bytes, "V3 independent encoding")?;
    same(s, &expected.digest, &actual.digest, "V3 fingerprint")
}
fn same_scalars<T: Ord>(s: &Scope, a: &[T], b: &[T], label: &'static str) -> Result<()> {
    same(s, &a.len(), &b.len(), label)?;
    for (a, b) in a.iter().zip(b) {
        same(s, a, b, label)?;
    }
    Ok(())
}
