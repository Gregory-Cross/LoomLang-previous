//! Independently allocated partitions, without recursion or canonical rank reuse.
use super::meter::*;
use std::cmp::Ordering;

#[derive(Debug)]
pub(super) struct Graph {
    pub outgoing: Owned<Owned<usize>>,
    pub incoming: Owned<Owned<usize>>,
}

fn filled<T: Copy>(scope: &Scope, count: usize, value: T) -> Result<Owned<T>> {
    let mut out = Owned::with_capacity(scope, count)?;
    for _ in 0..count {
        out.push(value)?;
    }
    Ok(out)
}

pub(super) fn make_graph(scope: &Scope, n: usize, pairs: &[(usize, usize)]) -> Result<Graph> {
    for (resource, amount, limit) in [
        (9, n, scope.limits().owners),
        (11, pairs.len(), scope.limits().relations),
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
    let mut outgoing = Owned::with_capacity(scope, n)?;
    let mut incoming = Owned::with_capacity(scope, n)?;
    for _ in 0..n {
        outgoing.push(Owned::new(scope))?;
        incoming.push(Owned::new(scope))?;
    }
    for &(source, target) in pairs {
        scope.charge(GRAPH, 1)?;
        if source >= n || target >= n {
            return Err(Error::Malformed("graph endpoint"));
        }
        outgoing[source].push(target)?;
    }
    let mut unique = 0usize;
    for (source, targets) in outgoing.iter_mut().enumerate() {
        sort(targets, |a, b| scope.scalar_cmp(a, b))?;
        let mut end = 0;
        for i in 0..targets.len() {
            scope.charge(GRAPH, 1)?;
            if end == 0 || scope.scalar_cmp(&targets[i], &targets[end - 1])? != Ordering::Equal {
                targets[end] = targets[i];
                end += 1;
            }
        }
        targets.truncate(end);
        unique = unique.checked_add(end).ok_or(Error::Overflow)?;
        if unique > scope.limits().edges {
            return Err(Error::Limit {
                lane: scope.lane,
                resource: 13,
                prior: 0,
                amount: unique as u64,
                limit: scope.limits().edges as u64,
            });
        }
        for &target in targets.iter() {
            scope.charge(GRAPH, 1)?;
            incoming[target].push(source)?;
        }
    }
    Ok(Graph { outgoing, incoming })
}

#[derive(Debug)]
pub(super) struct Partition {
    pub members: Owned<Owned<usize>>,
    pub component: Owned<usize>,
    pub position: Owned<usize>,
}

fn finish_partition(
    scope: &Scope,
    n: usize,
    mut members: Owned<Owned<usize>>,
) -> Result<Partition> {
    let mut component = filled(scope, n, usize::MAX)?;
    let mut position = filled(scope, n, usize::MAX)?;
    for (c, group) in members.iter_mut().enumerate() {
        if group.is_empty() {
            return Err(Error::Malformed("empty SCC"));
        }
        sort(group, |a, b| scope.scalar_cmp(a, b))?;
        for (p, &v) in group.iter().enumerate() {
            scope.charge(GRAPH, 1)?;
            if v >= n || component[v] != usize::MAX {
                return Err(Error::Malformed("SCC partition"));
            }
            component[v] = c;
            position[v] = p;
        }
    }
    for &c in component.iter() {
        scope.charge(GRAPH, 1)?;
        if c == usize::MAX {
            return Err(Error::Malformed("missing SCC owner"));
        }
    }
    Ok(Partition {
        members,
        component,
        position,
    })
}

/// Authoritative path: iterative two-pass Kosaraju traversal.
pub(super) fn components_a(scope: &Scope, graph: &Graph) -> Result<Partition> {
    let n = graph.outgoing.len();
    let mut seen = filled(scope, n, false)?;
    let mut finish = Owned::with_capacity(scope, n)?;
    let mut frames = Owned::with_capacity(scope, n)?;
    for root in 0..n {
        scope.charge(GRAPH, 1)?;
        if seen[root] {
            continue;
        }
        seen[root] = true;
        frames.push((root, 0usize))?;
        while let Some(&(vertex, next)) = frames.last() {
            scope.charge(GRAPH, 1)?;
            if next < graph.outgoing[vertex].len() {
                let target = graph.outgoing[vertex][next];
                frames.last_mut().unwrap().1 += 1;
                if !seen[target] {
                    seen[target] = true;
                    frames.push((target, 0))?;
                }
            } else {
                frames.pop()?;
                finish.push(vertex)?;
            }
        }
    }
    let mut assigned = filled(scope, n, false)?;
    let mut groups = Owned::new(scope);
    let mut pending = Owned::with_capacity(scope, n)?;
    for &root in finish.iter().rev() {
        scope.charge(GRAPH, 1)?;
        if assigned[root] {
            continue;
        }
        let mut group = Owned::new(scope);
        assigned[root] = true;
        pending.push(root)?;
        while let Some(vertex) = pending.pop()? {
            group.push(vertex)?;
            for &source in graph.incoming[vertex].iter() {
                scope.charge(GRAPH, 1)?;
                if !assigned[source] {
                    assigned[source] = true;
                    pending.push(source)?;
                }
            }
        }
        groups.push(group)?;
    }
    finish_partition(scope, n, groups)
}

/// Independent path: iterative Tarjan lowlinks, not A's finish/reverse state.
pub(super) fn components_i(scope: &Scope, graph: &Graph) -> Result<Partition> {
    let n = graph.outgoing.len();
    let mut index = filled(scope, n, usize::MAX)?;
    let mut low = filled(scope, n, 0usize)?;
    let mut active = filled(scope, n, false)?;
    let mut vertices = Owned::with_capacity(scope, n)?;
    let mut frames = Owned::with_capacity(scope, n)?;
    let mut groups = Owned::new(scope);
    let mut next_index = 0;
    for root in (0..n).rev() {
        scope.charge(GRAPH, 1)?;
        if index[root] != usize::MAX {
            continue;
        }
        index[root] = next_index;
        low[root] = next_index;
        next_index += 1;
        active[root] = true;
        vertices.push(root)?;
        frames.push((root, 0usize))?;
        while let Some(&(v, next)) = frames.last() {
            scope.charge(GRAPH, 1)?;
            if next < graph.outgoing[v].len() {
                let w = graph.outgoing[v][next];
                frames.last_mut().unwrap().1 += 1;
                if index[w] == usize::MAX {
                    index[w] = next_index;
                    low[w] = next_index;
                    next_index += 1;
                    active[w] = true;
                    vertices.push(w)?;
                    frames.push((w, 0))?;
                } else if active[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                frames.pop()?;
                if low[v] == index[v] {
                    let mut group = Owned::new(scope);
                    loop {
                        let w = vertices.pop()?.ok_or(Error::Malformed("Tarjan stack"))?;
                        active[w] = false;
                        group.push(w)?;
                        if w == v {
                            break;
                        }
                    }
                    groups.push(group)?;
                }
                if let Some(&(parent, _)) = frames.last() {
                    low[parent] = low[parent].min(low[v]);
                }
            }
        }
    }
    finish_partition(scope, n, groups)
}

/// Numeric ranks here were already established by strict complete-record byte
/// order. Both pending counts and notifications use this one deduplicated set.
pub(super) fn sink_first(
    scope: &Scope,
    count: usize,
    pairs: &[(usize, usize)],
) -> Result<Owned<usize>> {
    let mut pending = filled(scope, count, 0usize)?;
    let mut dependents = Owned::with_capacity(scope, count)?;
    for _ in 0..count {
        dependents.push(Owned::new(scope))?;
    }
    for &(caller, callee) in pairs {
        scope.charge(GRAPH, 1)?;
        if caller >= count || callee >= count {
            return Err(Error::Malformed("condensation endpoint"));
        }
        pending[caller] = pending[caller].checked_add(1).ok_or(Error::Overflow)?;
        dependents[callee].push(caller)?;
    }
    // A metered binary min-heap avoids byte copies and linear ready-set scans.
    let mut ready = Owned::new(scope);
    fn insert(scope: &Scope, heap: &mut Owned<usize>, rank: usize) -> Result<()> {
        heap.push(rank)?;
        let mut p = heap.len() - 1;
        while p > 0 {
            let parent = (p - 1) / 2;
            if scope.scalar_cmp(&heap[parent], &heap[p])? != Ordering::Greater {
                break;
            }
            scope.charge(GRAPH, 1)?;
            heap.swap(p, parent);
            p = parent;
        }
        Ok(())
    }
    for (rank, &p) in pending.iter().enumerate() {
        scope.charge(GRAPH, 1)?;
        if p == 0 {
            insert(scope, &mut ready, rank)?;
        }
    }
    let mut result = Owned::with_capacity(scope, count)?;
    while !ready.is_empty() {
        let rank = ready[0];
        let last = ready.pop()?.unwrap();
        if !ready.is_empty() {
            ready[0] = last;
            let mut p = 0;
            loop {
                let mut child = 2 * p + 1;
                if child >= ready.len() {
                    break;
                }
                if child + 1 < ready.len()
                    && scope.scalar_cmp(&ready[child + 1], &ready[child])? == Ordering::Less
                {
                    child += 1;
                }
                if scope.scalar_cmp(&ready[p], &ready[child])? != Ordering::Greater {
                    break;
                }
                scope.charge(GRAPH, 1)?;
                ready.swap(p, child);
                p = child;
            }
        }
        result.push(rank)?;
        for &caller in dependents[rank].iter() {
            scope.charge(GRAPH, 1)?;
            pending[caller] = pending[caller]
                .checked_sub(1)
                .ok_or(Error::Malformed("dependency underflow"))?;
            if pending[caller] == 0 {
                insert(scope, &mut ready, caller)?;
            }
        }
    }
    if result.len() != count {
        return Err(Error::Malformed("condensation cycle"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn i3a_graph_partitions_agree_on_all_three_vertex_graphs() {
        for mask in 0..512u32 {
            let s = Scope::new(Limits::default()).unwrap();
            let i = s.independent();
            let pairs = (0..9)
                .filter(|bit| mask & (1 << bit) != 0)
                .map(|bit| (bit / 3, bit % 3))
                .collect::<Vec<_>>();
            let a = make_graph(&s, 3, &pairs).unwrap();
            let b = make_graph(&i, 3, &pairs).unwrap();
            let a = components_a(&s, &a).unwrap();
            let b = components_i(&i, &b).unwrap();
            for x in 0..3 {
                for y in 0..3 {
                    assert_eq!(
                        a.component[x] == a.component[y],
                        b.component[x] == b.component[y],
                        "mask {mask}"
                    );
                }
            }
        }
    }
    #[test]
    fn i3a_graph_empty_isolated_self_and_newly_ready_priority() {
        let s = Scope::new(Limits::default()).unwrap();
        assert!(
            components_a(&s, &make_graph(&s, 0, &[]).unwrap())
                .unwrap()
                .members
                .is_empty()
        );
        let isolated = make_graph(&s, 1, &[]).unwrap();
        let recursive = make_graph(&s, 1, &[(0, 0)]).unwrap();
        assert_eq!(components_a(&s, &isolated).unwrap().members.len(), 1);
        assert_eq!(components_i(&s, &recursive).unwrap().members.len(), 1);
        assert!(isolated.outgoing[0].is_empty());
        assert_eq!(&*recursive.outgoing[0], &[0]);
        assert_eq!(&*sink_first(&s, 3, &[(0, 1)]).unwrap(), &[1, 0, 2]);
        assert!(sink_first(&s, 2, &[(0, 1), (1, 0)]).is_err());
    }
}
