//! Producer: kernel input (`SourceGraph`) to the pointer completion.
//!
//! It follows the shared kernel's rules (`complete_with_checkpoint` in
//! `src/compiler/effect_resolution/completed_behavior.rs`): input checks,
//! coordinate order, SCC partition, the indexed condensation scheduler's
//! dependency-first order (ready heap keyed by the framed first-member
//! coordinate), member ordinals, the v1 order of references and external
//! dependencies, and the canonical definition order. It never builds a v1
//! record: the two orders that depend on v1 bytes (references, dependencies)
//! use the lazy comparison of `v1::compare`, which stops at the first
//! differing byte.

use crate::model::*;
use crate::v1::{self, Rec, Sizes, View};
use std::cmp::Ordering;

/// Fallible stable insertion sort (inputs here are short per-member lists).
pub(crate) fn try_sort<T>(
    items: &mut [T],
    mut cmp: impl FnMut(&T, &T) -> Result<Ordering>,
) -> Result<()> {
    for i in 1..items.len() {
        let mut j = i;
        while j > 0 && cmp(&items[j - 1], &items[j])? == Ordering::Greater {
            items.swap(j - 1, j);
            j -= 1;
        }
    }
    Ok(())
}

fn cases_ok(cases: &[u8]) -> bool {
    cases.iter().all(|c| (1..=4).contains(c)) && cases.windows(2).all(|w| w[0] < w[1])
}

/// The kernel's input checks, in its order where the order is observable.
pub fn validate_source(s: &SourceGraph) -> Result<()> {
    narrow(s.vertices.len())?;
    narrow(s.edges.len())?;
    for (i, v) in s.vertices.iter().enumerate() {
        let i = narrow(i)?;
        match (v.kind, &v.definition) {
            (VertexKind::Callable, Some(_)) | (VertexKind::Control, None) => {}
            _ => return Err(Refusal::MalformedVertex { vertex: i }),
        }
        if !cases_ok(&v.may_failure.known_cases) {
            return Err(Refusal::MalformedVertex { vertex: i });
        }
        if v.fresh_may_failure != v.may_failure {
            return Err(Refusal::MayFailureMismatch { vertex: i });
        }
    }
    let mut coordinates: Vec<&[u8]> = s.vertices.iter().map(|v| v.coordinate.as_slice()).collect();
    coordinates.sort();
    if coordinates.windows(2).any(|w| w[0] == w[1]) {
        return Err(Refusal::DuplicateCoordinate);
    }
    let n = s.vertices.len() as u32;
    for (i, e) in s.edges.iter().enumerate() {
        let i = narrow(i)?;
        let ok = e.source < n
            && match &e.target {
                SourceTarget::Vertex(t) => *t < n && (KIND_MIN..=KIND_MAX_VERTEX).contains(&e.kind),
                SourceTarget::Open { disposition, .. } => {
                    (*disposition == DISPOSITION_OPEN_EXPLICIT && e.kind == KIND_OPEN_EXPLICIT)
                        || (*disposition == DISPOSITION_MAXIMAL_UNKNOWN
                            && e.kind == KIND_MAXIMAL_UNKNOWN)
                }
            };
        if !ok {
            return Err(Refusal::MalformedEdge { edge: i });
        }
    }
    // Two edges are duplicates when every encoded field agrees (the kernel
    // compares the injective canonical edge bytes).
    let mut keys: Vec<_> = s
        .edges
        .iter()
        .map(|e| {
            let target = match &e.target {
                SourceTarget::Vertex(t) => {
                    (1u8, s.vertices[*t as usize].coordinate.as_slice(), 0u8)
                }
                SourceTarget::Open {
                    disposition,
                    protocol,
                } => (2u8, protocol.as_slice(), *disposition),
            };
            (
                e.kind,
                s.vertices[e.source as usize].coordinate.as_slice(),
                target,
                e.occurrence.as_slice(),
                e.candidate_arm,
                e.callback_path.as_slice(),
            )
        })
        .collect();
    keys.sort();
    if keys.windows(2).any(|w| w[0] == w[1]) {
        return Err(Refusal::DuplicateEdge);
    }
    Ok(())
}

/// Iterative Tarjan SCC over vertex indices.
pub(crate) fn strongly_connected(n: usize, adjacency: &[Vec<u32>]) -> Vec<Vec<u32>> {
    const UNSEEN: u32 = u32::MAX;
    let mut index = vec![UNSEEN; n];
    let mut low = vec![0u32; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<u32> = Vec::new();
    let mut call: Vec<(u32, usize)> = Vec::new();
    let mut components = Vec::new();
    let mut next = 0u32;
    for root in 0..n {
        if index[root] != UNSEEN {
            continue;
        }
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root as u32);
        on_stack[root] = true;
        call.push((root as u32, 0));
        while let Some(top) = call.last_mut() {
            let v = top.0 as usize;
            if top.1 < adjacency[v].len() {
                let w = adjacency[v][top.1] as usize;
                top.1 += 1;
                if index[w] == UNSEEN {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w as u32);
                    on_stack[w] = true;
                    call.push((w as u32, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                call.pop();
                if let Some(parent) = call.last() {
                    let p = parent.0 as usize;
                    low[p] = low[p].min(low[v]);
                }
                if low[v] == index[v] {
                    let mut component = Vec::new();
                    loop {
                        let w = stack.pop().expect("Tarjan stack holds v");
                        on_stack[w as usize] = false;
                        component.push(w);
                        if w as usize == v {
                            break;
                        }
                    }
                    components.push(component);
                }
            }
        }
    }
    components
}

/// Produce the pointer completion. No v1 record is built.
pub fn produce(s: &SourceGraph) -> Result<Completion> {
    validate_source(s)?;
    let n = s.vertices.len();
    let coordinate = |v: u32| s.vertices[v as usize].coordinate.as_slice();
    let mut rank_order: Vec<u32> = (0..narrow(n)?).collect();
    rank_order.sort_by(|&a, &b| coordinate(a).cmp(coordinate(b)));
    let mut rank = vec![0u32; n];
    for (r, &v) in rank_order.iter().enumerate() {
        rank[v as usize] = narrow(r)?;
    }
    let mut adjacency = vec![Vec::new(); n];
    let mut out_edges = vec![Vec::new(); n];
    for (i, e) in s.edges.iter().enumerate() {
        out_edges[e.source as usize].push(i);
        if let SourceTarget::Vertex(t) = e.target {
            adjacency[e.source as usize].push(t);
        }
    }
    for list in &mut adjacency {
        list.sort();
        list.dedup();
    }
    // Every vertex must be reachable from a callable (kernel: OrphanControl).
    let mut reached = vec![false; n];
    let mut pending: Vec<u32> = (0..narrow(n)?)
        .filter(|&v| s.vertices[v as usize].kind == VertexKind::Callable)
        .collect();
    while let Some(v) = pending.pop() {
        if std::mem::replace(&mut reached[v as usize], true) {
            continue;
        }
        pending.extend(adjacency[v as usize].iter().copied());
    }
    if reached.iter().any(|r| !r) {
        return Err(Refusal::OrphanControl);
    }
    // SCC partition; members of each raw component in coordinate (rank) order.
    let mut raw = strongly_connected(n, &adjacency);
    for members in &mut raw {
        members.sort_by_key(|&v| rank[v as usize]);
    }
    let mut raw_of = vec![0u32; n];
    let mut ordinal_of = vec![0u32; n];
    for (r, members) in raw.iter().enumerate() {
        for (ordinal, &v) in members.iter().enumerate() {
            raw_of[v as usize] = narrow(r)?;
            ordinal_of[v as usize] = narrow(ordinal)?;
        }
    }
    // Condensation: distinct (user, dependency) pairs.
    let mut deps: Vec<(u32, u32)> = Vec::new();
    for (v, targets) in adjacency.iter().enumerate() {
        for &t in targets {
            let (a, b) = (raw_of[v], raw_of[t as usize]);
            if a != b {
                deps.push((a, b));
            }
        }
    }
    deps.sort();
    deps.dedup();
    // Ready-heap priority: framed first-member coordinate, then raw id.
    let mut by_priority: Vec<u32> = (0..narrow(raw.len())?).collect();
    by_priority.sort_by(|&a, &b| {
        v1::compare_framed(
            coordinate(raw[a as usize][0]),
            coordinate(raw[b as usize][0]),
        )
        .then(a.cmp(&b))
    });
    let mut priority = vec![0u32; raw.len()];
    for (p, &r) in by_priority.iter().enumerate() {
        priority[r as usize] = narrow(p)?;
    }
    let schedule = dependency_first(raw.len(), &deps, &priority)?;
    // Build components in schedule order.
    let mut table_of_raw = vec![u32::MAX; raw.len()];
    let mut components: Vec<Component> = Vec::with_capacity(raw.len());
    let mut sizes = Sizes::new(&s.profile);
    for &r in &schedule {
        let at = narrow(components.len())?;
        let mut members = Vec::with_capacity(raw[r as usize].len());
        let mut dependencies = Vec::new();
        for &v in &raw[r as usize] {
            let vertex = &s.vertices[v as usize];
            let mut references = Vec::with_capacity(out_edges[v as usize].len());
            for &e in &out_edges[v as usize] {
                let edge = &s.edges[e];
                let target = match &edge.target {
                    SourceTarget::Vertex(t) => {
                        let t = *t as usize;
                        if raw_of[t] == r {
                            Target::Internal {
                                ordinal: ordinal_of[t],
                            }
                        } else {
                            let component = table_of_raw[raw_of[t] as usize];
                            if component == u32::MAX {
                                return Err(Refusal::ForwardOrCyclicReference {
                                    from: at,
                                    to: raw_of[t],
                                });
                            }
                            dependencies.push(component);
                            Target::External {
                                component,
                                entry: ordinal_of[t],
                            }
                        }
                    }
                    SourceTarget::Open {
                        disposition,
                        protocol,
                    } => Target::Open {
                        disposition: *disposition,
                        protocol: protocol.clone(),
                    },
                };
                references.push(Reference {
                    kind: edge.kind,
                    occurrence: edge.occurrence.clone(),
                    candidate_arm: edge.candidate_arm,
                    callback_path: edge.callback_path.clone(),
                    target,
                });
            }
            let view = View::prefix(&s.profile, &components, &[], &sizes)?;
            try_sort(&mut references, |a, b| {
                v1::compare(
                    view,
                    Rec::Reference { at, reference: a },
                    Rec::Reference { at, reference: b },
                )
            })?;
            for pair in references.windows(2) {
                let order = v1::compare(
                    view,
                    Rec::Reference {
                        at,
                        reference: &pair[0],
                    },
                    Rec::Reference {
                        at,
                        reference: &pair[1],
                    },
                )?;
                if order == Ordering::Equal {
                    return Err(Refusal::DuplicateReference {
                        component: at,
                        member: narrow(members.len())?,
                    });
                }
            }
            members.push(Member {
                kind: vertex.kind,
                coordinate: vertex.coordinate.clone(),
                refined_summary: vertex.refined_summary.clone(),
                endpoint_outcome: vertex.endpoint_outcome.clone(),
                completeness: vertex.completeness,
                may_failure: vertex.may_failure.clone(),
                references,
            });
        }
        // Distinct table numbers first: comparing a record with itself would
        // only confirm equality, and the kernel's duplicate-bearing sort is
        // not needed to decide the order of distinct identities.
        dependencies.sort_unstable();
        dependencies.dedup();
        let view = View::prefix(&s.profile, &components, &[], &sizes)?;
        try_sort(&mut dependencies, |a, b| {
            v1::compare(view, Rec::ComponentIdentity(*a), Rec::ComponentIdentity(*b))
        })?;
        let component = Component {
            members,
            dependencies,
        };
        sizes.push(&component)?;
        components.push(component);
        table_of_raw[r as usize] = at;
    }
    let mut definitions = Vec::new();
    for (v, vertex) in s.vertices.iter().enumerate() {
        if let Some(definition) = &vertex.definition {
            definitions.push(Definition {
                definition: definition.clone(),
                component: table_of_raw[raw_of[v] as usize],
                entry: ordinal_of[v],
            });
        }
    }
    definitions.sort_by(|a, b| a.definition.cmp(&b.definition));
    if definitions
        .windows(2)
        .any(|w| w[0].definition == w[1].definition)
    {
        return Err(Refusal::DuplicateDefinition);
    }
    Ok(Completion {
        profile: s.profile.clone(),
        components,
        definitions,
    })
}

/// Kahn's algorithm, always taking the ready component of least priority.
/// `deps` holds distinct (user, dependency) pairs over raw ids.
pub(crate) fn dependency_first(
    count: usize,
    deps: &[(u32, u32)],
    priority: &[u32],
) -> Result<Vec<u32>> {
    let mut remaining = vec![0u32; count];
    let mut users = vec![Vec::new(); count];
    for &(user, dependency) in deps {
        if user as usize >= count || dependency as usize >= count {
            return Err(Refusal::IndexOutOfRange);
        }
        remaining[user as usize] += 1;
        users[dependency as usize].push(user);
    }
    let mut ready: Vec<u32> = (0..narrow(count)?)
        .filter(|&r| remaining[r as usize] == 0)
        .collect();
    let mut schedule = Vec::with_capacity(count);
    while !ready.is_empty() {
        let (at, _) = ready
            .iter()
            .enumerate()
            .min_by_key(|(_, r)| priority[**r as usize])
            .expect("nonempty");
        let next = ready.swap_remove(at);
        schedule.push(next);
        for &user in &users[next as usize] {
            remaining[user as usize] -= 1;
            if remaining[user as usize] == 0 {
                ready.push(user);
            }
        }
    }
    if schedule.len() != count {
        // A cycle among components cannot occur for a true SCC partition.
        return Err(Refusal::ForwardOrCyclicReference { from: 0, to: 0 });
    }
    Ok(schedule)
}
