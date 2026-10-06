//! Lossless V3 local bytes; scalar ranks exist only in the aggregate layer.
use super::graph::Partition;
use super::view::{Bound, View};
use super::*;
#[cfg(test)]
use neutral_native::Site;
use std::cmp::Ordering;

pub(super) const PROFILE: &[u8] = b"LOOM\0EFFECT_AUDIT\0OPERATIONAL_SCC_PROFILE\0V3";
pub(super) const SLICE: &[u8] = b"LOOM\0EFFECT_AUDIT\0CALLABLE_SCC_BEHAVIOR_SLICE\0V3";
pub(super) const RECORD: &[u8] = b"LOOM\0EFFECT_AUDIT\0CANONICAL_OPERATIONAL_SCC\0V3";
pub(super) const AUTHORITY: &[u8] = b"LOOM\0EFFECT_AUDIT\0OPERATIONAL_SCC_AUTHORITY\0V3";
pub(super) const SOURCE: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_SOURCE_BINDING\0V4";
pub(super) const ENVELOPE: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_I3A_SCC_ENVELOPE\0V3";

#[derive(Debug)]
pub(super) struct Identity {
    pub domain: &'static [u8],
    pub bytes: Owned<u8>,
    pub digest: StableDigestV1,
}
pub(super) fn identity(
    scope: &Scope,
    domain: &'static [u8],
    emit: impl FnOnce(&mut Owned<u8>) -> Result<()>,
) -> Result<Identity> {
    #[cfg(test)]
    {
        let mut bytes = Owned::new(scope);
        neutral_native::child(Site::OwnedAppend, Site::IdentityDomain, || {
            bytes.append(domain)
        })?;
        neutral_native::child(Site::VersionEmitter, Site::IdentityEmitter, || {
            emit(&mut bytes)
        })?;
        let amount = domain
            .len()
            .checked_add(bytes.len())
            .ok_or_else(|| neutral_native::error(Site::DigestLengthOverflow, Error::Overflow))?;
        neutral_native::child(Site::ScopeCharge, Site::IdentityDigestCharge, || {
            scope.charge(READ, amount)
        })?;
        let digest = stable_digest(domain, &bytes);
        Ok(Identity {
            domain,
            bytes,
            digest,
        })
    }
    #[cfg(not(test))]
    {
        let mut bytes = Owned::new(scope);
        bytes.append(domain)?;
        emit(&mut bytes)?;
        scope.charge(
            READ,
            domain
                .len()
                .checked_add(bytes.len())
                .ok_or(Error::Overflow)?,
        )?;
        let digest = stable_digest(domain, &bytes);
        Ok(Identity {
            domain,
            bytes,
            digest,
        })
    }
}
pub(super) fn v3(
    scope: &Scope,
    domain: &'static [u8],
    emit: impl FnOnce(&mut Owned<u8>) -> Result<()>,
) -> Result<Identity> {
    identity(scope, domain, |b| {
        b.u16(3)?;
        emit(b)
    })
}

// Source-only successor. The independently checked P binding already contains
// complete X bytes. Local operational identities and the envelope remain V3.
pub(super) fn source_v4(scope: &Scope, binding: &[u8]) -> Result<Identity> {
    identity(scope, SOURCE, |out| {
        out.u16(4)?;
        out.framed(binding)
    })
}
fn u32_index(n: usize) -> Result<u32> {
    u32::try_from(n).map_err(|_| Error::Overflow)
}
fn profile(scope: &Scope) -> Result<Identity> {
    let mut schema = Owned::new(scope);
    schema.framed(b"loom.effect-audit.operational-summary-schema.v1")?;
    schema.u16(1)?;
    schema.append(b"exact-tree-order;recursive-schema;explicit-no-recursive-scc")?;
    v3(scope, PROFILE, |b| {
        b.framed(&schema)?;
        b.u8(1)?;
        b.u8(1)
    })
}

// Reserve the complete encoded-row comparison, including LE framing, once.
fn member_row_cmp(
    s: &Scope,
    v: &View<'_>,
    a: &(usize, usize, usize),
    b: &(usize, usize, usize),
) -> Result<Ordering> {
    s.charge(LOOKUP, 2)?;
    let left = v.owners[a.0];
    let right = v.owners[b.0];
    s.charge(
        COMPARE,
        left.len()
            .checked_add(right.len())
            .and_then(|n| n.checked_add(32))
            .ok_or(Error::Overflow)?,
    )?;
    Ok((left.len() as u64)
        .to_le_bytes()
        .cmp(&(right.len() as u64).to_le_bytes())
        .then_with(|| left.cmp(right))
        .then_with(|| (a.1 as u32).to_le_bytes().cmp(&(b.1 as u32).to_le_bytes()))
        .then_with(|| (a.2 as u32).to_le_bytes().cmp(&(b.2 as u32).to_le_bytes())))
}
fn pair_row_cmp(s: &Scope, a: &(usize, usize), b: &(usize, usize)) -> Result<Ordering> {
    s.charge(COMPARE, 16)?;
    Ok((a.0 as u32)
        .to_le_bytes()
        .cmp(&(b.0 as u32).to_le_bytes())
        .then_with(|| (a.1 as u32).to_le_bytes().cmp(&(b.1 as u32).to_le_bytes())))
}

/// Collision indices are made only after the owning populations stop sorting.
/// They point to retained records and never own another copy of their bytes.
pub(super) fn check_collisions(scope: &Scope, items: &[&Identity]) -> Result<()> {
    let mut order = Owned::with_capacity(scope, items.len())?;
    for n in 0..items.len() {
        order.push(n)?;
    }
    sort(&mut order, |a, b| {
        scope.scalar_cmp(&items[*a].digest, &items[*b].digest)
    })?;
    for pair in order.windows(2) {
        scope.charge(LOOKUP, 1)?;
        if items[pair[0]].digest == items[pair[1]].digest {
            scope.equal(
                &items[pair[0]].bytes,
                &items[pair[1]].bytes,
                "fingerprint collision",
            )?;
        }
    }
    Ok(())
}

#[derive(Debug)]
pub(super) struct Local {
    pub component: usize,
    pub members: Owned<usize>,
    /// occurrence, direct, candidate, open, iteration indices in the checked view
    pub rows: [Owned<usize>; 5],
    pub slice: Identity,
    pub record: Identity,
}
#[derive(Debug)]
pub(super) struct Product {
    pub profile: Identity,
    pub records: Owned<Local>,
    pub owner_members: Owned<(usize, usize, usize)>,
    pub condensation: Owned<(usize, usize)>,
    pub order: Owned<usize>,
    pub authority: Identity,
}

fn rows(
    scope: &Scope,
    indices: &[usize],
    emit: impl Fn(usize, &mut Owned<u8>) -> Result<()>,
) -> Result<Owned<Owned<u8>>> {
    let mut values = Owned::with_capacity(scope, indices.len())?;
    for &i in indices {
        scope.charge(VISIT, 1)?;
        let mut value = Owned::new(scope);
        emit(i, &mut value)?;
        values.push(value)?;
    }
    sort(&mut values, |a, b| scope.compare(a, b))?;
    for pair in values.windows(2) {
        if scope.compare(&pair[0], &pair[1])? != Ordering::Less {
            return Err(Error::Malformed("duplicate encoded row"));
        }
    }
    Ok(values)
}
fn append_rows(bytes: &mut Owned<u8>, rows: &[Owned<u8>]) -> Result<()> {
    bytes.len_field(rows.len())?;
    for row in rows {
        bytes.append(row)?;
    }
    Ok(())
}
fn target(
    bytes: &mut Owned<u8>,
    v: &View<'_>,
    p: &Partition,
    source: usize,
    dest: usize,
) -> Result<()> {
    if p.component[source] == p.component[dest] {
        bytes.u8(1)?;
        bytes.u32(u32_index(p.position[dest])?)
    } else {
        bytes.u8(2)?;
        bytes.framed(v.owners[dest])
    }
}

pub(super) fn build(
    scope: &Scope,
    v: &View<'_>,
    b: &Bound,
    p: &Partition,
    behavior_identity: &[u8],
) -> Result<Product> {
    let mut stage = Stage::LocalRecords;
    build_with_checkpoint(scope, v, b, p, behavior_identity, &mut stage, || Ok(()))
}

pub(super) fn build_with_checkpoint(
    scope: &Scope,
    v: &View<'_>,
    b: &Bound,
    p: &Partition,
    behavior_identity: &[u8],
    stage: &mut Stage,
    mut local_ready: impl FnMut() -> Result<()>,
) -> Result<Product> {
    let (profile, records) = build_local(scope, v, b, p, &mut local_ready)?;
    *stage = Stage::Aggregate;
    build_aggregate(scope, v, b, p, behavior_identity, profile, records)
    // `local_ready` and its owned captures drop here, after the aggregate.
}

/// Local slices and records from the behavior view, binding, partition and the
/// fixed profile only. No whole-B identity, X, P, S4 or candidate is in scope.
fn build_local(
    scope: &Scope,
    v: &View<'_>,
    b: &Bound,
    p: &Partition,
    local_ready: &mut impl FnMut() -> Result<()>,
) -> Result<(Identity, Owned<Local>)> {
    let profile = profile(scope)?;
    let k = p.members.len();
    let mut groups: Owned<[Owned<usize>; 5]> = Owned::with_capacity(scope, k)?;
    for _ in 0..k {
        groups.push(std::array::from_fn(|_| Owned::new(scope)))?;
    }
    for (i, &s) in b.occurrence_owners.iter().enumerate() {
        scope.charge(VISIT, 1)?;
        groups[p.component[s]][0].push(i)?;
    }
    for (i, &(s, _, _)) in b.direct.iter().enumerate() {
        scope.charge(VISIT, 1)?;
        groups[p.component[s]][1].push(i)?;
    }
    for (i, &(s, _, _)) in b.candidates.iter().enumerate() {
        scope.charge(VISIT, 1)?;
        groups[p.component[s]][2].push(i)?;
    }
    for (i, &(s, _)) in b.open.iter().enumerate() {
        scope.charge(VISIT, 1)?;
        groups[p.component[s]][3].push(i)?;
    }
    for (i, &s) in b.iteration_owners.iter().enumerate() {
        scope.charge(VISIT, 1)?;
        groups[p.component[s]][4].push(i)?;
    }
    let mut records = Owned::with_capacity(scope, k)?;
    for component in 0..k {
        scope.charge(GRAPH, 1)?;
        let group = std::mem::replace(
            &mut groups[component],
            std::array::from_fn(|_| Owned::new(scope)),
        );
        let mut members = Owned::with_capacity(scope, p.members[component].len())?;
        for &member in p.members[component].iter() {
            members.push(member)?;
        }
        let slice = v3(scope, SLICE, |bytes| {
            bytes.framed(&profile.bytes)?;
            bytes.u8(if group[3].is_empty() { 1 } else { 2 })?;
            bytes.len_field(members.len())?;
            for &owner in members.iter() {
                scope.charge(VISIT, 1)?;
                bytes.framed(v.owners[owner])?;
            }
            let occurrences = rows(scope, &group[0], |i, row| {
                let o = &v.occurrences[i];
                row.u32(u32_index(p.position[b.occurrence_owners[i]])?)?;
                row.path(o.path)?;
                row.u8(o.kind)?;
                match o.callback {
                    None => row.u8(0)?,
                    Some(path) => {
                        row.u8(1)?;
                        row.path(path)?;
                    }
                }
                row.framed(o.id)
            })?;
            append_rows(bytes, &occurrences)?;
            drop(occurrences);
            let direct = rows(scope, &group[1], |i, row| {
                let (s, t, _) = b.direct[i];
                row.u32(u32_index(p.position[s])?)?;
                row.framed(v.direct[i].occurrence)?;
                target(row, v, p, s, t)
            })?;
            append_rows(bytes, &direct)?;
            drop(direct);
            let candidates = rows(scope, &group[2], |i, row| {
                let (s, t, _) = b.candidates[i];
                row.u32(u32_index(p.position[s])?)?;
                row.framed(v.candidates[i].occurrence)?;
                row.u32(
                    v.candidates[i]
                        .ordinal
                        .ok_or(Error::Malformed("candidate ordinal"))?,
                )?;
                target(row, v, p, s, t)
            })?;
            append_rows(bytes, &candidates)?;
            drop(candidates);
            let open = rows(scope, &group[3], |i, row| {
                let (s, _) = b.open[i];
                row.u32(u32_index(p.position[s])?)?;
                row.framed(v.open[i].occurrence)?;
                row.framed(v.open[i].protocol)?;
                row.u8(v.open[i].kind)
            })?;
            append_rows(bytes, &open)?;
            drop(open);
            let iterations = rows(scope, &group[4], |i, row| {
                row.u32(u32_index(p.position[b.iteration_owners[i]])?)?;
                row.path(v.iterations[i].path)?;
                row.u16(v.iterations[i].captures)
            })?;
            append_rows(bytes, &iterations)
        })?;
        let record = v3(scope, RECORD, |bytes| bytes.framed(&slice.bytes))?;
        records.push(Local {
            component,
            members,
            rows: group,
            slice,
            record,
        })?;
        local_ready()?;
    }
    drop(groups);
    Ok((profile, records))
}

/// The aggregate may read the whole-B identity (I3A:399-400). Parameter order
/// profile, records keeps the release order on an aggregate error: records
/// are released before profile.
fn build_aggregate(
    scope: &Scope,
    v: &View<'_>,
    b: &Bound,
    p: &Partition,
    behavior_identity: &[u8],
    profile: Identity,
    mut records: Owned<Local>,
) -> Result<Product> {
    let k = p.members.len();
    record_sort(scope, &mut records, |a, b| {
        scope.compare(&a.record.bytes, &b.record.bytes)
    })?;
    for pair in records.windows(2) {
        if scope.compare(&pair[0].record.bytes, &pair[1].record.bytes)? != Ordering::Less {
            return Err(Error::Malformed("duplicate SCC record"));
        }
    }
    let mut component_rank = Owned::with_capacity(scope, k)?;
    for _ in 0..k {
        component_rank.push(usize::MAX)?;
    }
    for (rank, record) in records.iter().enumerate() {
        scope.charge(GRAPH, 1)?;
        component_rank[record.component] = rank;
    }
    let mut owner_members = Owned::with_capacity(scope, v.owners.len())?;
    for owner in 0..v.owners.len() {
        scope.charge(GRAPH, 1)?;
        owner_members.push((owner, component_rank[p.component[owner]], p.position[owner]))?;
    }
    sort(&mut owner_members, |a, b| member_row_cmp(scope, v, a, b))?;
    let mut condensation = Owned::new(scope);
    for &(s, t) in b.pairs.iter() {
        scope.charge(GRAPH, 1)?;
        let pair = (
            component_rank[p.component[s]],
            component_rank[p.component[t]],
        );
        if pair.0 != pair.1 {
            condensation.push(pair)?;
        }
    }
    sort(&mut condensation, |a, b| scope.scalar_cmp(a, b))?;
    let mut end = 0;
    for i in 0..condensation.len() {
        scope.charge(GRAPH, 1)?;
        if end == 0
            || scope.scalar_cmp(&condensation[i], &condensation[end - 1])? != Ordering::Equal
        {
            condensation[end] = condensation[i];
            end += 1;
        }
    }
    condensation.truncate(end);
    if end > scope.limits().edges {
        return Err(Error::Limit {
            lane: scope.lane,
            resource: 13,
            prior: 0,
            amount: end as u64,
            limit: scope.limits().edges as u64,
        });
    }
    sort(&mut condensation, |a, b| pair_row_cmp(scope, a, b))?;
    let order = graph::sink_first(scope, k, &condensation)?;
    let authority = v3(scope, AUTHORITY, |bytes| {
        bytes.framed(&profile.bytes)?;
        bytes.framed(behavior_identity)?;
        bytes.len_field(records.len())?;
        for r in records.iter() {
            scope.charge(VISIT, 1)?;
            bytes.framed(&r.record.bytes)?;
        }
        let mut encoded = Owned::with_capacity(scope, owner_members.len())?;
        for &(owner, rank, member) in owner_members.iter() {
            scope.charge(VISIT, 1)?;
            let mut row = Owned::new(scope);
            row.framed(v.owners[owner])?;
            row.u32(u32_index(rank)?)?;
            row.u32(u32_index(member)?)?;
            encoded.push(row)?;
        }
        append_rows(bytes, &encoded)?;
        drop(encoded);
        let mut pairs = Owned::with_capacity(scope, condensation.len())?;
        for &(s, t) in condensation.iter() {
            scope.charge(VISIT, 1)?;
            let mut row = Owned::new(scope);
            row.u32(u32_index(s)?)?;
            row.u32(u32_index(t)?)?;
            pairs.push(row)?;
        }
        append_rows(bytes, &pairs)?;
        drop(pairs);
        bytes.len_field(order.len())?;
        for &rank in order.iter() {
            scope.charge(VISIT, 1)?;
            bytes.u32(u32_index(rank)?)?;
        }
        Ok(())
    })?;
    {
        let mut identities = Owned::new(scope);
        identities.push(&profile)?;
        for r in records.iter() {
            identities.push(&r.slice)?;
            identities.push(&r.record)?;
        }
        identities.push(&authority)?;
        check_collisions(scope, &identities)?;
    }
    Ok(Product {
        profile,
        records,
        owner_members,
        condensation,
        order,
        authority,
    })
}
