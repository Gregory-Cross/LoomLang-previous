//! Checks on a decoded pointer completion. Three independent questions:
//!
//! * `validate`: is the pointer graph closed and well-formed? (typed tags,
//!   ranges, dependency-first table numbers, dependency lists equal to the
//!   distinct external targets, strongly connected components, reachability,
//!   one definition per callable member, unique coordinates.)
//! * `canonical`: is it in the profile's single canonical form? (the v1
//!   orders of definitions, members, references and dependencies, and the
//!   kernel scheduler's component order; the two v1-byte orders are checked
//!   by lazy comparison, never by building records.)
//! * `against_source`: does it carry exactly the kernel input? Rebuilt from
//!   the source graph without the producer: vertex/member and edge/reference
//!   populations with every field, target resolution by coordinate, and the
//!   callable/definition binding.

use crate::model::*;
use crate::v1::{self, Rec, Sizes, View};
use std::cmp::Ordering;
use std::collections::BTreeMap;

fn cases_ok(cases: &[u8]) -> bool {
    cases.iter().all(|c| (1..=4).contains(c)) && cases.windows(2).all(|w| w[0] < w[1])
}

pub fn validate(c: &Completion) -> Result<()> {
    let mut coordinates: Vec<&[u8]> = Vec::new();
    for (at, component) in c.components.iter().enumerate() {
        let at = narrow(at)?;
        let size = component.members.len();
        if size == 0 {
            return Err(Refusal::EmptyComponent { component: at });
        }
        let mut external: Vec<u32> = Vec::new();
        for (mi, m) in component.members.iter().enumerate() {
            let member = narrow(mi)?;
            coordinates.push(&m.coordinate);
            if !cases_ok(&m.may_failure.known_cases) {
                return Err(Refusal::BadFailureCases);
            }
            for r in &m.references {
                match &r.target {
                    Target::Internal { ordinal } => {
                        if !(KIND_MIN..=KIND_MAX_VERTEX).contains(&r.kind) {
                            return Err(Refusal::BadVertexKind {
                                component: at,
                                member,
                            });
                        }
                        if *ordinal as usize >= size {
                            return Err(Refusal::InternalOrdinalOutOfRange {
                                component: at,
                                member,
                            });
                        }
                    }
                    Target::External {
                        component: to,
                        entry,
                    } => {
                        if !(KIND_MIN..=KIND_MAX_VERTEX).contains(&r.kind) {
                            return Err(Refusal::BadVertexKind {
                                component: at,
                                member,
                            });
                        }
                        if *to >= at {
                            return Err(Refusal::ForwardOrCyclicReference { from: at, to: *to });
                        }
                        let target = c
                            .components
                            .get(*to as usize)
                            .ok_or(Refusal::DanglingComponent { from: at, to: *to })?;
                        if *entry as usize >= target.members.len() {
                            return Err(Refusal::EntryOutOfRange {
                                component: *to,
                                entry: *entry,
                            });
                        }
                        external.push(*to);
                    }
                    Target::Open { disposition, .. } => {
                        let paired = (*disposition == DISPOSITION_OPEN_EXPLICIT
                            && r.kind == KIND_OPEN_EXPLICIT)
                            || (*disposition == DISPOSITION_MAXIMAL_UNKNOWN
                                && r.kind == KIND_MAXIMAL_UNKNOWN);
                        if !paired {
                            return Err(Refusal::BadOpenPairing {
                                component: at,
                                member,
                            });
                        }
                    }
                }
            }
        }
        external.sort();
        external.dedup();
        let mut declared = component.dependencies.clone();
        declared.sort();
        let distinct = declared.windows(2).all(|w| w[0] != w[1]);
        if !distinct || declared != external {
            return Err(Refusal::DependencyListMismatch { component: at });
        }
        // Strong connectivity over internal references, both directions.
        let mut forward = vec![Vec::new(); size];
        let mut backward = vec![Vec::new(); size];
        for (mi, m) in component.members.iter().enumerate() {
            for r in &m.references {
                if let Target::Internal { ordinal } = r.target {
                    forward[mi].push(ordinal as usize);
                    backward[ordinal as usize].push(mi);
                }
            }
        }
        for adjacency in [&forward, &backward] {
            let mut seen = vec![false; size];
            let mut pending = vec![0usize];
            while let Some(v) = pending.pop() {
                if !std::mem::replace(&mut seen[v], true) {
                    pending.extend(adjacency[v].iter().copied());
                }
            }
            if seen.iter().any(|s| !s) {
                return Err(Refusal::NotStronglyConnected { component: at });
            }
        }
    }
    coordinates.sort();
    if coordinates.windows(2).any(|w| w[0] == w[1]) {
        return Err(Refusal::DuplicateCoordinate);
    }
    // One definition per callable member, none for a control member.
    let mut bound: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for (i, d) in c.definitions.iter().enumerate() {
        let i = narrow(i)?;
        let m = c
            .member(d.component, d.entry)
            .ok_or(Refusal::DefinitionBindingMismatch { definition: i })?;
        if m.kind != VertexKind::Callable || bound.insert((d.component, d.entry), i).is_some() {
            return Err(Refusal::DefinitionBindingMismatch { definition: i });
        }
    }
    let mut definition_bytes: Vec<&[u8]> = c
        .definitions
        .iter()
        .map(|d| d.definition.as_slice())
        .collect();
    definition_bytes.sort();
    if definition_bytes.windows(2).any(|w| w[0] == w[1]) {
        return Err(Refusal::DuplicateDefinition);
    }
    for (at, component) in c.components.iter().enumerate() {
        for (mi, m) in component.members.iter().enumerate() {
            if m.kind == VertexKind::Callable && !bound.contains_key(&(narrow(at)?, narrow(mi)?)) {
                return Err(Refusal::DefinitionBindingMismatch {
                    definition: u32::MAX,
                });
            }
        }
    }
    // Every member reachable from a callable member.
    let mut seen: Vec<Vec<bool>> = c
        .components
        .iter()
        .map(|k| vec![false; k.members.len()])
        .collect();
    let mut pending: Vec<(u32, u32)> = bound.keys().copied().collect();
    while let Some((k, mi)) = pending.pop() {
        if std::mem::replace(&mut seen[k as usize][mi as usize], true) {
            continue;
        }
        for r in &c.components[k as usize].members[mi as usize].references {
            match r.target {
                Target::Internal { ordinal } => pending.push((k, ordinal)),
                Target::External { component, entry } => pending.push((component, entry)),
                Target::Open { .. } => {}
            }
        }
    }
    for (k, members) in seen.iter().enumerate() {
        if let Some(mi) = members.iter().position(|s| !s) {
            return Err(Refusal::UnreachableMember {
                component: narrow(k)?,
                member: narrow(mi)?,
            });
        }
    }
    Ok(())
}

/// The profile's canonical order. Requires `validate` first.
pub fn canonical(c: &Completion, sizes: &Sizes) -> Result<()> {
    let view = View::new(c, sizes)?;
    if c.definitions
        .windows(2)
        .any(|w| w[0].definition >= w[1].definition)
    {
        return Err(Refusal::NonCanonical {
            what: "definition order",
            component: u32::MAX,
        });
    }
    for (at, component) in c.components.iter().enumerate() {
        let at = narrow(at)?;
        if component
            .members
            .windows(2)
            .any(|w| w[0].coordinate >= w[1].coordinate)
        {
            return Err(Refusal::NonCanonical {
                what: "member order",
                component: at,
            });
        }
        for m in &component.members {
            for pair in m.references.windows(2) {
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
                if order != Ordering::Less {
                    return Err(Refusal::NonCanonical {
                        what: "reference order",
                        component: at,
                    });
                }
            }
        }
        for pair in component.dependencies.windows(2) {
            let order = v1::compare(
                view,
                Rec::ComponentIdentity(pair[0]),
                Rec::ComponentIdentity(pair[1]),
            )?;
            if order != Ordering::Less {
                return Err(Refusal::NonCanonical {
                    what: "dependency order",
                    component: at,
                });
            }
        }
    }
    // The kernel scheduler's order: ready component of least priority, where
    // priority is the framed coordinate of the component's first member.
    let count = c.components.len();
    let mut by_priority: Vec<u32> = (0..narrow(count)?).collect();
    by_priority.sort_by(|&a, &b| {
        v1::compare_framed(
            &c.components[a as usize].members[0].coordinate,
            &c.components[b as usize].members[0].coordinate,
        )
        .then(a.cmp(&b))
    });
    let mut priority = vec![0u32; count];
    for (p, &k) in by_priority.iter().enumerate() {
        priority[k as usize] = narrow(p)?;
    }
    let mut deps = Vec::new();
    for (at, component) in c.components.iter().enumerate() {
        for &d in &component.dependencies {
            deps.push((narrow(at)?, d));
        }
    }
    let schedule = crate::produce::dependency_first(count, &deps, &priority)?;
    if schedule.iter().enumerate().any(|(i, &k)| i as u32 != k) {
        return Err(Refusal::NonCanonical {
            what: "component order",
            component: u32::MAX,
        });
    }
    Ok(())
}

/// Independent source check: every vertex is exactly one member with equal
/// fields, every edge exactly one reference with equal fields and a target
/// that resolves to the same coordinate (or the same open protocol), and every
/// callable exactly one definition bound to its own member. Populations are
/// compared as complete ordered multisets.
pub fn against_source(c: &Completion, s: &SourceGraph) -> Result<()> {
    if c.profile != s.profile {
        return Err(Refusal::SourceMismatch("profile"));
    }
    let mut at_coordinate: BTreeMap<&[u8], (u32, u32)> = BTreeMap::new();
    for (k, component) in c.components.iter().enumerate() {
        for (mi, m) in component.members.iter().enumerate() {
            if at_coordinate
                .insert(&m.coordinate, (narrow(k)?, narrow(mi)?))
                .is_some()
            {
                return Err(Refusal::SourceMismatch("duplicate member coordinate"));
            }
        }
    }
    if at_coordinate.len() != s.vertices.len() {
        return Err(Refusal::SourceMismatch("vertex population"));
    }
    let resolve = |k: u32, target: &Target| -> Result<(u8, Vec<u8>, u8)> {
        Ok(match target {
            Target::Internal { ordinal } => (
                1,
                c.components[k as usize].members[*ordinal as usize]
                    .coordinate
                    .clone(),
                0,
            ),
            Target::External { component, entry } => (
                1,
                c.member(*component, *entry)
                    .ok_or(Refusal::SourceMismatch("target"))?
                    .coordinate
                    .clone(),
                0,
            ),
            Target::Open {
                disposition,
                protocol,
            } => (2, protocol.clone(), *disposition),
        })
    };
    let mut expected_refs: BTreeMap<&[u8], Vec<_>> = BTreeMap::new();
    for e in &s.edges {
        let source = &s.vertices[e.source as usize];
        let target = match &e.target {
            SourceTarget::Vertex(t) => (1u8, s.vertices[*t as usize].coordinate.clone(), 0u8),
            SourceTarget::Open {
                disposition,
                protocol,
            } => (2u8, protocol.clone(), *disposition),
        };
        expected_refs
            .entry(source.coordinate.as_slice())
            .or_default()
            .push((
                e.kind,
                e.occurrence.clone(),
                e.candidate_arm,
                e.callback_path.clone(),
                target,
            ));
    }
    for v in &s.vertices {
        let (k, mi) = *at_coordinate
            .get(v.coordinate.as_slice())
            .ok_or(Refusal::SourceMismatch("vertex coordinate"))?;
        let m = &c.components[k as usize].members[mi as usize];
        if m.kind != v.kind
            || m.refined_summary != v.refined_summary
            || m.endpoint_outcome != v.endpoint_outcome
            || m.completeness != v.completeness
            || m.may_failure != v.may_failure
            || v.fresh_may_failure != v.may_failure
        {
            return Err(Refusal::SourceMismatch("member fields"));
        }
        // Internal targets must stay inside the member's component, external
        // ones must leave it.
        let mut actual = Vec::with_capacity(m.references.len());
        for r in &m.references {
            let resolved = resolve(k, &r.target)?;
            if let Target::Internal { .. } | Target::External { .. } = r.target {
                let (tk, _) = at_coordinate[resolved.1.as_slice()];
                if matches!(r.target, Target::Internal { .. }) != (tk == k) {
                    return Err(Refusal::SourceMismatch("internal/external classification"));
                }
            }
            actual.push((
                r.kind,
                r.occurrence.clone(),
                r.candidate_arm,
                r.callback_path.clone(),
                resolved,
            ));
        }
        let mut expected = expected_refs
            .remove(v.coordinate.as_slice())
            .unwrap_or_default();
        expected.sort();
        actual.sort();
        if expected != actual {
            return Err(Refusal::SourceMismatch("reference population"));
        }
    }
    if !expected_refs.is_empty() {
        return Err(Refusal::SourceMismatch("edge with unknown source"));
    }
    let mut expected_defs: Vec<(&[u8], (u32, u32))> = Vec::new();
    for v in &s.vertices {
        if let Some(d) = &v.definition {
            expected_defs.push((d, at_coordinate[v.coordinate.as_slice()]));
        }
    }
    let mut actual_defs: Vec<(&[u8], (u32, u32))> = c
        .definitions
        .iter()
        .map(|d| (d.definition.as_slice(), (d.component, d.entry)))
        .collect();
    expected_defs.sort();
    actual_defs.sort();
    if expected_defs != actual_defs {
        return Err(Refusal::SourceMismatch("definition population or binding"));
    }
    Ok(())
}
