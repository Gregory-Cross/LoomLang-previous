//! Borrow immutable leaves; independently enumerate the core, not the witness.
use super::*;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug)]
pub(super) struct Occurrence<'a> {
    pub owner: &'a [u8],
    pub path: &'a [u16],
    pub kind: u8,
    pub callback: Option<&'a [u16]>,
    pub id: &'a [u8],
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Relation<'a> {
    pub owner: &'a [u8],
    pub occurrence: &'a [u8],
    pub target: &'a [u8],
    pub ordinal: Option<u32>,
    pub id: &'a [u8],
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Open<'a> {
    pub owner: &'a [u8],
    pub occurrence: &'a [u8],
    pub protocol: &'a [u8],
    pub kind: u8,
    pub id: &'a [u8],
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Iteration<'a> {
    pub owner: &'a [u8],
    pub path: &'a [u16],
    pub captures: u16,
    pub id: &'a [u8],
}
#[derive(Debug)]
pub(super) struct View<'a> {
    pub owners: Owned<&'a [u8]>,
    pub occurrences: Owned<Occurrence<'a>>,
    pub direct: Owned<Relation<'a>>,
    pub candidates: Owned<Relation<'a>>,
    pub open: Owned<Open<'a>>,
    pub iterations: Owned<Iteration<'a>>,
}
/// The core-side behavior projection's only inputs: the shadow owner map and
/// the five behavior arrays. Plain borrows; no allocation, charge or closure.
/// Built at the I3-A boundary from the candidate's own core.
#[derive(Clone, Copy)]
pub(super) struct CoreBehavior<'a> {
    pub owners: &'a std::collections::BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    pub occurrences: &'a [LanguageCallOccurrenceV5],
    pub direct: &'a [ConcreteDirectCallEdgeV5],
    pub candidates: &'a [ConcreteCandidateCallEdgeV5],
    pub open: &'a [OpenCallableDependencyV5],
    pub iterations: &'a [CallableIterationV5],
}
fn unique<T>(scope: &Scope, items: &mut [T], bytes: impl Fn(&T) -> &[u8]) -> Result<()> {
    sort(items, |a, b| scope.compare(bytes(a), bytes(b)))?;
    for pair in items.windows(2) {
        if scope.compare(bytes(&pair[0]), bytes(&pair[1]))? != Ordering::Less {
            return Err(Error::Malformed("duplicate behavior identity"));
        }
    }
    Ok(())
}
pub(super) fn cardinality(
    scope: &Scope,
    owners: usize,
    occurrences: usize,
    direct: usize,
    candidates: usize,
    open: usize,
    iterations: usize,
) -> Result<()> {
    let l = scope.limits();
    let relations = direct
        .checked_add(candidates)
        .and_then(|n| n.checked_add(open))
        .ok_or(Error::Overflow)?;
    for (resource, amount, limit) in [
        (9, owners, l.owners),
        (10, occurrences, l.occurrences),
        (11, relations, l.relations),
        (12, iterations, l.iterations),
    ] {
        if amount > limit {
            return Err(Error::Limit {
                lane: scope.lane,
                resource,
                prior: 0,
                amount: amount as u64,
                limit: limit as u64,
            });
        }
    }
    Ok(())
}
fn ordered<T>(scope: &Scope, items: &[T], bytes: impl Fn(&T) -> &[u8]) -> Result<()> {
    for pair in items.windows(2) {
        if scope.compare(bytes(&pair[0]), bytes(&pair[1]))? != Ordering::Less {
            return Err(Error::Malformed("retained behavior ordering"));
        }
    }
    Ok(())
}
impl<'a> View<'a> {
    fn empty(scope: &Scope) -> Self {
        Self {
            owners: Owned::new(scope),
            occurrences: Owned::new(scope),
            direct: Owned::new(scope),
            candidates: Owned::new(scope),
            open: Owned::new(scope),
            iterations: Owned::new(scope),
        }
    }
    fn finish(&mut self, scope: &Scope) -> Result<()> {
        let limits = scope.limits();
        let relations = self
            .direct
            .len()
            .checked_add(self.candidates.len())
            .and_then(|n| n.checked_add(self.open.len()))
            .ok_or(Error::Overflow)?;
        if self.owners.len() > limits.owners
            || self.occurrences.len() > limits.occurrences
            || relations > limits.relations
            || self.iterations.len() > limits.iterations
        {
            return Err(Error::Malformed("behavior cardinality"));
        }
        unique(scope, &mut self.owners, |v| v)?;
        unique(scope, &mut self.occurrences, |v| v.id)?;
        unique(scope, &mut self.direct, |v| v.id)?;
        unique(scope, &mut self.candidates, |v| v.id)?;
        unique(scope, &mut self.open, |v| v.id)?;
        unique(scope, &mut self.iterations, |v| v.id)?;
        Ok(())
    }
    pub fn retained(scope: &Scope, w: &'a CallableBehaviorTopologyWitnessV1) -> Result<Self> {
        cardinality(
            scope,
            w.owners.len(),
            w.occurrences.len(),
            w.direct_relations.len(),
            w.candidate_relations.len(),
            w.open_dependencies.len(),
            w.iterations.len(),
        )?;
        // Output row indices refer to these exact retained arrays. Never
        // silently sort a malformed retained population into a different map.
        ordered(scope, &w.owners, |x| x.canonical_bytes())?;
        ordered(scope, &w.occurrences, |x| {
            x.source_identity.canonical_bytes()
        })?;
        ordered(scope, &w.direct_relations, |x| {
            x.source_identity.canonical_bytes()
        })?;
        ordered(scope, &w.candidate_relations, |x| {
            x.source_identity.canonical_bytes()
        })?;
        ordered(scope, &w.open_dependencies, |x| {
            x.source_identity.canonical_bytes()
        })?;
        ordered(scope, &w.iterations, |x| {
            x.source_identity.canonical_bytes()
        })?;
        let mut v = Self::empty(scope);
        for owner in w.owners.iter() {
            scope.charge(VISIT, 1)?;
            v.owners.push(owner.canonical_bytes())?;
        }
        for o in w.occurrences.iter() {
            scope.charge(VISIT, 1)?;
            v.occurrences.push(Occurrence {
                owner: o.source_owner.canonical_bytes(),
                path: &o.structural_path,
                kind: o.kind.tag(),
                callback: o.callback_component_path.as_deref(),
                id: o.source_identity.canonical_bytes(),
            })?;
        }
        for r in w.direct_relations.iter() {
            scope.charge(VISIT, 1)?;
            v.direct.push(Relation {
                owner: r.source_owner.canonical_bytes(),
                occurrence: r.occurrence.canonical_bytes(),
                target: r.target_owner.canonical_bytes(),
                ordinal: None,
                id: r.source_identity.canonical_bytes(),
            })?;
        }
        for r in w.candidate_relations.iter() {
            scope.charge(VISIT, 1)?;
            v.candidates.push(Relation {
                owner: r.source_owner.canonical_bytes(),
                occurrence: r.occurrence.canonical_bytes(),
                target: r.target_owner.canonical_bytes(),
                ordinal: Some(r.ordinal),
                id: r.source_identity.canonical_bytes(),
            })?;
        }
        for r in w.open_dependencies.iter() {
            scope.charge(VISIT, 1)?;
            v.open.push(Open {
                owner: r.source_owner.canonical_bytes(),
                occurrence: r.occurrence.canonical_bytes(),
                protocol: r.semantic_protocol.canonical_bytes(),
                kind: r.kind.tag(),
                id: r.source_identity.canonical_bytes(),
            })?;
        }
        for r in w.iterations.iter() {
            scope.charge(VISIT, 1)?;
            v.iterations.push(Iteration {
                owner: r.owner.canonical_bytes(),
                path: &r.occurrence_path,
                captures: r.capture_components,
                id: r.source_identity.canonical_bytes(),
            })?;
        }
        v.finish(scope)?;
        Ok(v)
    }
    pub fn independent(scope: &Scope, c: CoreBehavior<'a>) -> Result<Self> {
        cardinality(
            scope,
            c.owners.len(),
            c.occurrences.len(),
            c.direct.len(),
            c.candidates.len(),
            c.open.len(),
            c.iterations.len(),
        )?;
        let mut v = Self::empty(scope);
        // This enumeration reads only the core's six behavior containers.
        // Reverse input order also keeps the independent ordering path
        // exercised for already sorted sources.
        for (_, owner) in c.owners.iter().rev() {
            scope.charge(VISIT, 1)?;
            v.owners.push(owner.canonical_bytes())?;
        }
        for o in c.occurrences.iter().rev() {
            scope.charge(VISIT, 1)?;
            v.occurrences.push(Occurrence {
                owner: o.source_owner.canonical_bytes(),
                path: &o.structural_path,
                kind: o.kind.tag(),
                callback: o.callback_component_path.as_deref(),
                id: o.identity.canonical_bytes(),
            })?;
        }
        for r in c.direct.iter().rev() {
            scope.charge(VISIT, 1)?;
            v.direct.push(Relation {
                owner: r.source_owner.canonical_bytes(),
                occurrence: r.occurrence.canonical_bytes(),
                target: r.target_owner.canonical_bytes(),
                ordinal: None,
                id: r.identity.canonical_bytes(),
            })?;
        }
        for r in c.candidates.iter().rev() {
            scope.charge(VISIT, 1)?;
            v.candidates.push(Relation {
                owner: r.source_owner.canonical_bytes(),
                occurrence: r.occurrence.canonical_bytes(),
                target: r.target_owner.canonical_bytes(),
                ordinal: Some(r.ordinal),
                id: r.identity.canonical_bytes(),
            })?;
        }
        for r in c.open.iter().rev() {
            scope.charge(VISIT, 1)?;
            v.open.push(Open {
                owner: r.source_owner.canonical_bytes(),
                occurrence: r.occurrence.canonical_bytes(),
                protocol: r.semantic_protocol.canonical_bytes(),
                kind: r.kind.tag(),
                id: r.identity.canonical_bytes(),
            })?;
        }
        for r in c.iterations.iter().rev() {
            scope.charge(VISIT, 1)?;
            v.iterations.push(Iteration {
                owner: r.owner.canonical_bytes(),
                path: &r.occurrence_path,
                captures: r.capture_components,
                id: r.identity.canonical_bytes(),
            })?;
        }
        v.finish(scope)?;
        Ok(v)
    }
}

pub(super) fn equal(scope: &Scope, a: &View<'_>, b: &View<'_>) -> Result<()> {
    fn paths(scope: &Scope, a: &[u16], b: &[u16]) -> Result<()> {
        scope.charge(LOOKUP, 1)?;
        if a.len() != b.len() {
            return Err(Error::Malformed("behavior path length"));
        }
        for (a, b) in a.iter().zip(b) {
            if scope.scalar_cmp(a, b)? != Ordering::Equal {
                return Err(Error::Malformed("behavior path"));
            }
        }
        Ok(())
    }
    for (a, b) in [
        (a.owners.len(), b.owners.len()),
        (a.occurrences.len(), b.occurrences.len()),
        (a.direct.len(), b.direct.len()),
        (a.candidates.len(), b.candidates.len()),
        (a.open.len(), b.open.len()),
        (a.iterations.len(), b.iterations.len()),
    ] {
        if scope.scalar_cmp(&a, &b)? != Ordering::Equal {
            return Err(Error::Malformed("behavior coverage"));
        }
    }
    for (a, b) in a.owners.iter().zip(b.owners.iter()) {
        scope.charge(VISIT, 1)?;
        scope.equal(a, b, "behavior owner")?;
    }
    for (a, b) in a.occurrences.iter().zip(b.occurrences.iter()) {
        scope.charge(VISIT, 1)?;
        scope.equal(a.owner, b.owner, "occurrence owner")?;
        scope.equal(a.id, b.id, "occurrence identity")?;
        paths(scope, a.path, b.path)?;
        if scope.scalar_cmp(&a.kind, &b.kind)? != Ordering::Equal {
            return Err(Error::Malformed("occurrence kind"));
        }
        match (a.callback, b.callback) {
            (None, None) => (),
            (Some(a), Some(b)) => paths(scope, a, b)?,
            _ => return Err(Error::Malformed("callback path")),
        }
    }
    for (aa, bb) in [(&a.direct, &b.direct), (&a.candidates, &b.candidates)] {
        for (a, b) in aa.iter().zip(bb.iter()) {
            scope.charge(VISIT, 1)?;
            for (a, b) in [
                (a.owner, b.owner),
                (a.occurrence, b.occurrence),
                (a.target, b.target),
                (a.id, b.id),
            ] {
                scope.equal(a, b, "behavior relation")?;
            }
            if scope.scalar_cmp(&a.ordinal, &b.ordinal)? != Ordering::Equal {
                return Err(Error::Malformed("relation ordinal"));
            }
        }
    }
    for (a, b) in a.open.iter().zip(b.open.iter()) {
        scope.charge(VISIT, 1)?;
        for (a, b) in [
            (a.owner, b.owner),
            (a.occurrence, b.occurrence),
            (a.protocol, b.protocol),
            (a.id, b.id),
        ] {
            scope.equal(a, b, "behavior Open")?;
        }
        if scope.scalar_cmp(&a.kind, &b.kind)? != Ordering::Equal {
            return Err(Error::Malformed("Open kind"));
        }
    }
    for (a, b) in a.iterations.iter().zip(b.iterations.iter()) {
        scope.charge(VISIT, 1)?;
        scope.equal(a.owner, b.owner, "iteration owner")?;
        scope.equal(a.id, b.id, "iteration identity")?;
        paths(scope, a.path, b.path)?;
        if scope.scalar_cmp(&a.captures, &b.captures)? != Ordering::Equal {
            return Err(Error::Malformed("iteration captures"));
        }
    }
    Ok(())
}

pub(super) fn find<T>(
    scope: &Scope,
    values: &[T],
    key: &[u8],
    bytes: impl Fn(&T) -> &[u8],
) -> Result<usize> {
    let (mut start, mut end) = (0, values.len());
    while start < end {
        scope.charge(LOOKUP, 1)?;
        let middle = start + (end - start) / 2;
        match scope.compare(bytes(&values[middle]), key)? {
            Ordering::Equal => return Ok(middle),
            Ordering::Less => start = middle + 1,
            Ordering::Greater => end = middle,
        }
    }
    Err(Error::Malformed("missing behavior reference"))
}
#[derive(Debug)]
pub(super) struct Bound {
    pub occurrence_owners: Owned<usize>,
    pub direct: Owned<(usize, usize, usize)>,
    pub candidates: Owned<(usize, usize, usize)>,
    pub open: Owned<(usize, usize)>,
    pub iteration_owners: Owned<usize>,
    pub pairs: Owned<(usize, usize)>,
}
pub(super) fn bind(scope: &Scope, v: &View<'_>) -> Result<Bound> {
    let mut b = Bound {
        occurrence_owners: Owned::new(scope),
        direct: Owned::new(scope),
        candidates: Owned::new(scope),
        open: Owned::new(scope),
        iteration_owners: Owned::new(scope),
        pairs: Owned::new(scope),
    };
    let mut direct_count = Owned::new(scope);
    let mut open_count = Owned::new(scope);
    let mut candidates_by_occurrence = Owned::new(scope);
    for o in v.occurrences.iter() {
        scope.charge(VISIT, 1)?;
        if !(1..=7).contains(&o.kind) {
            return Err(Error::Malformed("call kind"));
        }
        if (o.kind >= 6) != o.callback.is_some() {
            return Err(Error::Malformed("callback path role"));
        }
        b.occurrence_owners
            .push(find(scope, &v.owners, o.owner, |x| x)?)?;
        direct_count.push(0usize)?;
        open_count.push(0usize)?;
        candidates_by_occurrence.push(Owned::new(scope))?;
    }
    for r in v.direct.iter() {
        scope.charge(VISIT, 1)?;
        let s = find(scope, &v.owners, r.owner, |x| x)?;
        let t = find(scope, &v.owners, r.target, |x| x)?;
        let o = find(scope, &v.occurrences, r.occurrence, |x| x.id)?;
        if b.occurrence_owners[o] != s || r.ordinal.is_some() {
            return Err(Error::Malformed("direct source"));
        }
        direct_count[o] += 1;
        b.direct.push((s, t, o))?;
        b.pairs.push((s, t))?;
    }
    for (index, r) in v.candidates.iter().enumerate() {
        scope.charge(VISIT, 1)?;
        let s = find(scope, &v.owners, r.owner, |x| x)?;
        let t = find(scope, &v.owners, r.target, |x| x)?;
        let o = find(scope, &v.occurrences, r.occurrence, |x| x.id)?;
        if b.occurrence_owners[o] != s || r.ordinal.is_none() {
            return Err(Error::Malformed("candidate source"));
        }
        candidates_by_occurrence[o].push(index)?;
        b.candidates.push((s, t, o))?;
        b.pairs.push((s, t))?;
    }
    for r in v.open.iter() {
        scope.charge(VISIT, 1)?;
        let s = find(scope, &v.owners, r.owner, |x| x)?;
        let o = find(scope, &v.occurrences, r.occurrence, |x| x.id)?;
        if b.occurrence_owners[o] != s || r.kind != v.occurrences[o].kind {
            return Err(Error::Malformed("open source/kind"));
        }
        open_count[o] += 1;
        b.open.push((s, o))?;
    }
    for (o, group) in candidates_by_occurrence.iter_mut().enumerate() {
        scope.charge(VISIT, 1)?;
        sort(group, |a, b| {
            scope.scalar_cmp(&v.candidates[*a].ordinal, &v.candidates[*b].ordinal)
        })?;
        for (ordinal, &index) in group.iter().enumerate() {
            scope.charge(VISIT, 1)?;
            if v.candidates[index].ordinal
                != Some(u32::try_from(ordinal).map_err(|_| Error::Overflow)?)
            {
                return Err(Error::Malformed("candidate ordinal"));
            }
            if ordinal > 0
                && scope.compare(
                    v.candidates[group[ordinal - 1]].target,
                    v.candidates[index].target,
                )? != Ordering::Less
            {
                return Err(Error::Malformed("candidate target order"));
            }
        }
        if v.occurrences[o].kind <= 4 {
            if direct_count[o] != 1 || open_count[o] != 0 || !group.is_empty() {
                return Err(Error::Malformed("direct occurrence partition"));
            }
        } else if direct_count[o] != 0
            || !((open_count[o] == 1 && group.is_empty())
                || (open_count[o] == 0 && !group.is_empty()))
        {
            return Err(Error::Malformed("indirect occurrence partition"));
        }
    }
    for r in v.iterations.iter() {
        scope.charge(VISIT, 1)?;
        b.iteration_owners
            .push(find(scope, &v.owners, r.owner, |x| x)?)?;
    }
    // The semantic iteration key excludes capture count and identity bytes.
    let mut order = Owned::with_capacity(scope, v.iterations.len())?;
    for n in 0..v.iterations.len() {
        order.push(n)?;
    }
    let compare = |left_index: usize, right_index: usize| -> Result<Ordering> {
        let mut c = scope.scalar_cmp(
            &b.iteration_owners[left_index],
            &b.iteration_owners[right_index],
        )?;
        if c == Ordering::Equal {
            let left = v.iterations[left_index].path;
            let right = v.iterations[right_index].path;
            for (a, b) in left.iter().zip(right) {
                c = scope.scalar_cmp(a, b)?;
                if c != Ordering::Equal {
                    return Ok(c);
                }
            }
            c = scope.scalar_cmp(&left.len(), &right.len())?;
        }
        Ok(c)
    };
    sort(&mut order, |a, b| compare(*a, *b))?;
    for pair in order.windows(2) {
        if compare(pair[0], pair[1])? == Ordering::Equal {
            return Err(Error::Malformed("duplicate iteration key"));
        }
    }
    Ok(b)
}
