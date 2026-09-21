//! Fresh retained-behavior reconstruction under the I lane, not a new P meter.
use super::*;
use graph::Partition;
use records::{Identity, identity};
use std::cmp::Ordering;
use view::{Bound, View};

pub(super) fn same<T: PartialEq>(s: &Scope, a: &T, b: &T, label: &'static str) -> Result<()> {
    s.charge(LOOKUP, 1)?;
    if a != b {
        return Err(Error::Malformed(label));
    }
    Ok(())
}
fn set<'a>(out: &mut Owned<u8>, n: usize, values: impl Iterator<Item = &'a [u8]>) -> Result<()> {
    out.len_field(n)?;
    for v in values {
        out.framed(v)?;
    }
    Ok(())
}
#[derive(Clone, Copy, Debug)]
struct Ref<'a> {
    source: u32,
    occurrence: &'a [u8],
    kind: u8,
    ordinal: Option<u32>,
    target: u32,
    external: &'a [u8],
}
fn cmp(s: &Scope, a: &Ref<'_>, b: &Ref<'_>) -> Result<Ordering> {
    let mut c = s.scalar_cmp(&a.source, &b.source)?;
    if c == Ordering::Equal {
        c = s.compare(a.occurrence, b.occurrence)?;
    }
    if c == Ordering::Equal {
        c = s.scalar_cmp(&a.kind, &b.kind)?;
    }
    if c == Ordering::Equal {
        c = s.scalar_cmp(&a.ordinal, &b.ordinal)?;
    }
    if c == Ordering::Equal {
        c = s.compare(a.external, b.external)?;
    }
    if c == Ordering::Equal {
        c = s.scalar_cmp(&a.target, &b.target)?;
    }
    Ok(c)
}
fn emit_ref(out: &mut Owned<u8>, tag: u8, r: &Ref<'_>) -> Result<()> {
    out.u8(tag)?;
    out.u32(r.source)?;
    out.framed(r.occurrence)?;
    if tag == 3 {
        return Ok(());
    }
    out.u8(r.kind)?;
    match r.ordinal {
        None => out.u8(0)?,
        Some(n) => {
            out.u8(1)?;
            out.u32(n)?;
        }
    }
    if tag == 2 {
        out.framed(r.external)?;
    }
    out.u32(r.target)
}
struct Local<'a> {
    component: usize,
    groups: [Owned<Ref<'a>>; 3],
    id: Identity,
}
pub(super) struct Checked {
    pub graph: Identity,
    pub scc: Owned<Identity>,
    pub owner_scc: Owned<usize>,
    pub condensation: Identity,
    pub authority: Identity,
    pub behavior: Identity,
}

pub(super) fn reconstruct(
    s: &Scope,
    v: &View<'_>,
    b: &Bound,
    p: &Partition,
    w: &CallableBehaviorTopologyWitnessV1,
) -> Result<Checked> {
    let graph = identity(s, StableLanguageCallGraphIdentityV5::DOMAIN, |out| {
        set(out, v.owners.len(), v.owners.iter().copied())?;
        set(out, v.occurrences.len(), v.occurrences.iter().map(|r| r.id))?;
        set(out, v.direct.len(), v.direct.iter().map(|r| r.id))?;
        set(out, v.candidates.len(), v.candidates.iter().map(|r| r.id))?;
        set(out, v.open.len(), v.open.iter().map(|r| r.id))
    })?;
    s.equal(&graph.bytes, w.graph.canonical_bytes(), "retained graph")?;
    let mut groups: Owned<[Owned<Ref<'_>>; 3]> = Owned::with_capacity(s, p.members.len())?;
    for _ in p.members.iter() {
        groups.push(std::array::from_fn(|_| Owned::new(s)))?;
    }
    for (relations, bound) in [(&v.direct, &b.direct), (&v.candidates, &b.candidates)] {
        for (r, &(source, target, occurrence)) in relations.iter().zip(bound.iter()) {
            s.charge(VISIT, 1)?;
            let local = p.component[source] == p.component[target];
            groups[p.component[source]][if local { 0 } else { 1 }].push(Ref {
                source: u32::try_from(p.position[source]).map_err(|_| Error::Overflow)?,
                occurrence: r.occurrence,
                kind: v.occurrences[occurrence].kind,
                ordinal: r.ordinal,
                target: if local {
                    u32::try_from(p.position[target]).map_err(|_| Error::Overflow)?
                } else {
                    0
                },
                external: if local { &[] } else { v.owners[target] },
            })?;
        }
    }
    for (r, &(source, _)) in v.open.iter().zip(b.open.iter()) {
        s.charge(VISIT, 1)?;
        groups[p.component[source]][2].push(Ref {
            source: p.position[source] as u32,
            occurrence: r.id,
            kind: 0,
            ordinal: None,
            target: 0,
            external: &[],
        })?;
    }
    let mut locals = Owned::with_capacity(s, p.members.len())?;
    for (component, members) in p.members.iter().enumerate() {
        s.charge(GRAPH, 1)?;
        let mut group = std::mem::replace(
            &mut groups[component],
            std::array::from_fn(|_| Owned::new(s)),
        );
        for refs in &mut group {
            sort(refs, |a, b| cmp(s, a, b))?;
        }
        let id = identity(
            s,
            StableCanonicalCallableSccRecordIdentityV5::DOMAIN,
            |out| {
                out.u8(if group[2].is_empty() { 1 } else { 2 })?;
                set(
                    out,
                    members.len(),
                    members.iter().map(|&owner| v.owners[owner]),
                )?;
                for (i, refs) in group.iter().enumerate() {
                    out.u8((i + 1) as u8)?;
                    out.len_field(refs.len())?;
                    for r in refs.iter() {
                        s.charge(VISIT, 1)?;
                        emit_ref(out, (i + 1) as u8, r)?;
                    }
                }
                Ok(())
            },
        )?;
        locals.push(Local {
            component,
            groups: group,
            id,
        })?;
    }
    drop(groups);
    sort(&mut locals, |a, b| s.compare(&a.id.bytes, &b.id.bytes))?;
    same(
        s,
        &locals.len(),
        &w.scc_records.len(),
        "retained SCC coverage",
    )?;
    let mut ranks = Owned::with_capacity(s, locals.len())?;
    for _ in locals.iter() {
        ranks.push(usize::MAX)?;
    }
    for (rank, (expected, actual)) in locals.iter().zip(w.scc_records.iter()).enumerate() {
        s.charge(VISIT, 1)?;
        ranks[expected.component] = rank;
        s.equal(
            &expected.id.bytes,
            actual.source_identity.canonical_bytes(),
            "retained SCC identity",
        )?;
        same(
            s,
            &actual.completeness.tag(),
            &if expected.groups[2].is_empty() { 1 } else { 2 },
            "retained SCC completeness",
        )?;
        let members = &p.members[expected.component];
        same(s, &members.len(), &actual.members.len(), "retained members")?;
        for (&owner, member) in members.iter().zip(actual.members.iter()) {
            s.charge(VISIT, 1)?;
            s.equal(v.owners[owner], member.canonical_bytes(), "retained member")?;
        }
        same(
            s,
            &expected.groups[0].len(),
            &actual.internal_references.len(),
            "internal coverage",
        )?;
        same(
            s,
            &expected.groups[1].len(),
            &actual.external_references.len(),
            "external coverage",
        )?;
        same(
            s,
            &expected.groups[2].len(),
            &actual.open_references.len(),
            "open coverage",
        )?;
        for (e, a) in expected.groups[0]
            .iter()
            .zip(actual.internal_references.iter())
        {
            s.charge(VISIT, 1)?;
            let a = Ref {
                source: a.source_member,
                occurrence: a.occurrence.canonical_bytes(),
                kind: a.kind.tag(),
                ordinal: a.candidate_ordinal,
                target: a.target_member,
                external: &[],
            };
            if cmp(s, e, &a)? != Ordering::Equal {
                return Err(Error::Malformed("internal typed reference"));
            }
        }
        for (e, a) in expected.groups[1]
            .iter()
            .zip(actual.external_references.iter())
        {
            s.charge(VISIT, 1)?;
            let a = Ref {
                source: a.source_member,
                occurrence: a.occurrence.canonical_bytes(),
                kind: a.kind.tag(),
                ordinal: a.candidate_ordinal,
                target: a.target_entry_ordinal,
                external: a.target_owner.canonical_bytes(),
            };
            if cmp(s, e, &a)? != Ordering::Equal {
                return Err(Error::Malformed("external typed reference"));
            }
        }
        for (e, a) in expected.groups[2].iter().zip(actual.open_references.iter()) {
            s.charge(VISIT, 1)?;
            same(s, &e.source, &a.source_member, "open source")?;
            s.equal(
                e.occurrence,
                a.dependency.canonical_bytes(),
                "open reference",
            )?;
        }
    }
    let mut pairs = Owned::new(s);
    for &(source, target) in b.pairs.iter() {
        s.charge(GRAPH, 1)?;
        let pair = (ranks[p.component[source]], ranks[p.component[target]]);
        if pair.0 != pair.1 {
            pairs.push(pair)?;
        }
    }
    sort(&mut pairs, |a, b| s.scalar_cmp(a, b))?;
    let mut end = 0;
    for n in 0..pairs.len() {
        s.charge(GRAPH, 1)?;
        if end == 0 || s.scalar_cmp(&pairs[n], &pairs[end - 1])? != Ordering::Equal {
            pairs[end] = pairs[n];
            end += 1;
        }
    }
    pairs.truncate(end);
    let order = graph::sink_first(s, locals.len(), &pairs)?;
    same(
        s,
        &pairs.len(),
        &w.condensation.dependency_pairs.len(),
        "retained condensation coverage",
    )?;
    same(
        s,
        &order.len(),
        &w.condensation.callee_first_order.len(),
        "retained schedule coverage",
    )?;
    for (&(a, b), &(c, d)) in pairs.iter().zip(w.condensation.dependency_pairs.iter()) {
        same(s, &(a as u32, b as u32), &(c, d), "retained condensation")?;
    }
    for (&a, &b) in order.iter().zip(w.condensation.callee_first_order.iter()) {
        same(s, &(a as u32), &b, "retained schedule")?;
    }
    let condensation = identity(s, StableCondensationAuthorityIdentityV5::DOMAIN, |out| {
        out.len_field(pairs.len())?;
        for &(a, b) in pairs.iter() {
            s.charge(VISIT, 1)?;
            out.u32(a as u32)?;
            out.u32(b as u32)?;
        }
        out.len_field(order.len())?;
        for &rank in order.iter() {
            s.charge(VISIT, 1)?;
            out.u32(rank as u32)?;
        }
        Ok(())
    })?;
    s.equal(
        &condensation.bytes,
        w.condensation.identity.canonical_bytes(),
        "retained condensation identity",
    )?;
    let authority = identity(s, StableCallableSccAuthorityIdentityV5::DOMAIN, |out| {
        out.framed(&graph.bytes)?;
        set(out, locals.len(), locals.iter().map(|r| &*r.id.bytes))?;
        out.framed(&condensation.bytes)
    })?;
    s.equal(
        &authority.bytes,
        w.scc_authority.canonical_bytes(),
        "retained SCC authority",
    )?;
    let behavior = identity(
        s,
        StableCallableBehaviorTopologyWitnessIdentityV1::DOMAIN,
        |out| {
            out.u32(1)?;
            out.u32(5)?;
            out.u8(1)?;
            out.u8(1)?;
            set(out, v.owners.len(), v.owners.iter().copied())?;
            out.u8(2)?;
            set(out, v.occurrences.len(), v.occurrences.iter().map(|r| r.id))?;
            out.u8(3)?;
            set(out, v.direct.len(), v.direct.iter().map(|r| r.id))?;
            out.u8(4)?;
            set(out, v.candidates.len(), v.candidates.iter().map(|r| r.id))?;
            out.u8(5)?;
            set(out, v.open.len(), v.open.iter().map(|r| r.id))?;
            out.u8(6)?;
            set(out, v.iterations.len(), v.iterations.iter().map(|r| r.id))?;
            out.u8(7)?;
            out.framed(&graph.bytes)?;
            out.u8(8)?;
            set(out, locals.len(), locals.iter().map(|r| &*r.id.bytes))?;
            out.u8(9)?;
            out.framed(&condensation.bytes)?;
            out.u8(10)?;
            out.framed(&authority.bytes)
        },
    )?;
    s.equal(
        &behavior.bytes,
        w.identity.canonical_bytes(),
        "retained behavior identity",
    )?;
    let mut owner_scc = Owned::with_capacity(s, v.owners.len())?;
    for owner in 0..v.owners.len() {
        s.charge(GRAPH, 1)?;
        owner_scc.push(ranks[p.component[owner]])?;
    }
    let mut scc = Owned::with_capacity(s, locals.len())?;
    // Move the flat local population without cloning canonical bytes.
    while let Some(local) = locals.pop()? {
        scc.push(local.id)?;
    }
    s.charge(VISIT, scc.len())?;
    scc.reverse();
    Ok(Checked {
        graph,
        scc,
        owner_scc,
        condensation,
        authority,
        behavior,
    })
}
