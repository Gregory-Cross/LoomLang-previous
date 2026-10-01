//! Source-derived seeds and exact direct relationships for the retained V5 answer.
use super::*;
use full::requirements::{Graph, Namespace, Value as Requirements};

fn requirement_row(rows: &[Vec<usize>], d: usize, r: usize, m: &mut c::Meter) -> c::Result<usize> {
    m.charge(c::Resource::Lookups, 2)?;
    m.read::<Vec<usize>>()?;
    m.read::<usize>()?;
    rows.get(d)
        .and_then(|rows| rows.get(r))
        .copied()
        .ok_or(c::Error::Missing("V5 requirement row"))
}
fn source_definition(ea2: &StageResult, owner: &[u8], m: &mut c::Meter) -> c::Result<usize> {
    let mut found = None;
    for (i, definition) in ea2.definitions.iter().enumerate() {
        m.read::<Definition>()?;
        m.charge(c::Resource::Lookups, 1)?;
        if retained_equal(&definition.owner, owner, m)? && found.replace(i).is_some() {
            return Err(c::Error::Duplicate("V5 requirement owner"));
        }
    }
    found.ok_or(c::Error::Missing("V5 requirement owner"))
}
fn source_entry(ea2: &StageResult, d: usize, m: &mut c::Meter) -> c::Result<Entry> {
    m.charge(c::Resource::Lookups, 1)?;
    m.read::<Definition>()?;
    let definition = ea2
        .definitions
        .get(d)
        .ok_or(c::Error::Missing("V5 requirement definition"))?;
    let prepared = &ea2.preparation.inputs.predecessor;
    let witness = &prepared.candidate.behavior_witness;
    let mut found = None;
    for (component, record) in prepared.operational.records.iter().enumerate() {
        m.read::<records::Local>()?;
        for (member, &owner) in record.members.iter().enumerate() {
            m.read::<usize>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
            let owner = witness
                .owners
                .get(owner)
                .ok_or(c::Error::Missing("V5 requirement SCC owner"))?;
            if retained_equal(owner.canonical_bytes(), &definition.owner, m)?
                && found.replace(Entry { component, member }).is_some()
            {
                return Err(c::Error::Duplicate("V5 requirement SCC membership"));
            }
        }
    }
    found.ok_or(c::Error::Missing("V5 requirement SCC membership"))
}
fn source_target(
    ea2: &StageResult,
    source: Entry,
    owner: &[u8],
    arm: Option<u32>,
    m: &mut c::Meter,
) -> c::Result<Target> {
    let definition = source_definition(ea2, owner, m)?;
    let entry = source_entry(ea2, definition, m)?;
    m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
    Ok(Target::Body {
        definition,
        entry,
        recursive: entry.component == source.component,
        arm,
    })
}
fn check_targets(expected: &[Target], actual: &[Target], m: &mut c::Meter) -> c::Result<()> {
    m.read::<usize>()?;
    m.read::<usize>()?;
    m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
    if expected.len() != actual.len() {
        return Err(c::Error::DifferentUniverse("V5 requirement target census"));
    }
    // Order does not determine requirement union. Match every exact target once,
    // including recursive classification, component/member, and candidate arm.
    for (i, target) in expected.iter().enumerate() {
        m.read::<Target>()?;
        let mut matches = 0usize;
        for retained in actual {
            m.read::<Target>()?;
            m.charge(c::Resource::ComparedBytes, 2 * size_of::<Target>())?;
            if target == retained {
                matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
            }
        }
        if matches != 1 {
            return Err(c::Error::DifferentUniverse(
                "V5 requirement target provenance",
            ));
        }
        for earlier in expected.iter().take(i) {
            m.read::<Target>()?;
            m.charge(c::Resource::ComparedBytes, 2 * size_of::<Target>())?;
            if earlier == target {
                return Err(c::Error::Duplicate("V5 source requirement target"));
            }
        }
    }
    Ok(())
}
fn read_requirements(
    value: &Value,
    ea2: &StageResult,
    roots: &[usize],
    rows: &[Vec<usize>],
    m: &mut c::Meter,
) -> c::Result<Requirements> {
    m.read::<Value>()?;
    let mut actual = Requirements {
        requirements: Vec::new(),
        unknown: value.unknown,
    };
    let prepared = &ea2.preparation.inputs.predecessor;
    let witness = &prepared.candidate.behavior_witness;
    for entry in value.entries.iter() {
        m.read::<Entry>()?;
        m.charge(c::Resource::Lookups, 3)?;
        m.read::<records::Local>()?;
        m.read::<usize>()?;
        m.read::<StableCallableOwnerDefinitionIdentityV5>()?;
        let owner = prepared
            .operational
            .records
            .get(entry.component)
            .and_then(|c| c.members.get(entry.member))
            .and_then(|o| witness.owners.get(*o))
            .ok_or(c::Error::Missing("V5 native requirement entry"))?;
        let definition = source_definition(ea2, owner.canonical_bytes(), m)?;
        m.read::<usize>()?;
        m.charge(c::Resource::Lookups, 1)?;
        let target = *roots
            .get(definition)
            .ok_or(c::Error::Missing("V5 requirement root"))?;
        if !actual.insert(target, m)? {
            return Err(c::Error::Duplicate("V5 native callable requirement"));
        }
    }
    for coordinate in value.controls.iter() {
        m.read::<control::Coordinate>()?;
        m.charge(c::Resource::Lookups, 2)?;
        m.read::<Record>()?;
        let row = ea2
            .definitions
            .get(coordinate.definition)
            .and_then(|d| d.records.get(coordinate.row))
            .ok_or(c::Error::Missing("V5 native control requirement"))?;
        if control::kind(row).is_none() {
            return Err(c::Error::DifferentUniverse(
                "V5 native control requirement role",
            ));
        }
        let target = requirement_row(rows, coordinate.definition, coordinate.row, m)?;
        if !actual.insert(target, m)? {
            return Err(c::Error::Duplicate("V5 native control requirement"));
        }
    }
    Ok(actual)
}

impl V5View<'_> {
    #[cfg(test)]
    pub(crate) fn i3d67_requirement_projection_for_test(
        &self,
        m: &mut c::Meter,
    ) -> c::Result<Projection> {
        let mut projection = Projection::new();
        self.emit_requirement_correspondence(&mut projection, m)?;
        Ok(projection)
    }
    pub(super) fn emit_requirement_correspondence(
        &self,
        out: &mut Projection,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let endpoint = &self.owner.predecessor.predecessor.predecessor;
        let resolved = &endpoint.predecessor;
        let ea2 = &resolved.predecessor;
        let prepared = &ea2.preparation.inputs.predecessor;
        let witness = &prepared.candidate.behavior_witness;
        let mut graph = Graph::default();
        let mut roots = Vec::new();
        let mut rows = Vec::new();
        for definition in ea2.definitions.iter() {
            m.read::<Definition>()?;
            let root = graph.add(
                Namespace::Callable,
                full::coordinate(&definition.owner, &[], 0, m)?,
                m,
            )?;
            full::push(&mut roots, root, m)?;
            let mut nodes = Vec::new();
            for row in definition.records.iter() {
                m.read::<Record>()?;
                let role = match control::kind(row) {
                    None => 0,
                    Some(control::Kind::OptionMap) => 1,
                    Some(control::Kind::VectorMap) => 2,
                    Some(control::Kind::Iterate) => 3,
                };
                let key = if role == 0 {
                    Encoder::new()
                } else {
                    full::coordinate(&definition.owner, &row.path, role, m)?
                };
                let namespace = if role == 0 {
                    Namespace::Intermediate
                } else {
                    Namespace::Control
                };
                let node = graph.add(namespace, key, m)?;
                if role != 0 {
                    graph.seed(node, node, m)?;
                }
                full::push(&mut nodes, node, m)?;
            }
            full::push(&mut rows, nodes, m)?;
        }
        for (d, definition) in ea2.definitions.iter().enumerate() {
            m.read::<Definition>()?;
            m.read::<usize>()?;
            m.charge(c::Resource::Lookups, 1)?;
            graph.edge(roots[d], requirement_row(&rows, d, 0, m)?, true, m)?;
            let entry = source_entry(ea2, d, m)?;
            for (r, row) in definition.records.iter().enumerate() {
                m.read::<Record>()?;
                let source = requirement_row(&rows, d, r, m)?;
                for link in row.children.iter() {
                    m.read::<Link>()?;
                    graph.edge(source, requirement_row(&rows, d, link.record, m)?, true, m)?;
                }
                let mut expected = Vec::new();
                if let Symbolic::Call { occurrence, .. } = row.symbolic {
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<BehaviorCallOccurrenceV1>()?;
                    let call = witness
                        .occurrences
                        .get(occurrence)
                        .ok_or(c::Error::Missing("V5 requirement occurrence"))?;
                    if !retained_equal(call.source_owner.canonical_bytes(), &definition.owner, m)? {
                        return Err(c::Error::DifferentUniverse(
                            "V5 requirement occurrence owner",
                        ));
                    }
                    for relation in witness.direct_relations.iter() {
                        m.read::<BehaviorDirectRelationV1>()?;
                        if retained_equal(
                            relation.occurrence.canonical_bytes(),
                            call.source_identity.canonical_bytes(),
                            m,
                        )? {
                            if !retained_equal(
                                relation.source_owner.canonical_bytes(),
                                &definition.owner,
                                m,
                            )? {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 requirement direct owner",
                                ));
                            }
                            let target = source_target(
                                ea2,
                                entry,
                                relation.target_owner.canonical_bytes(),
                                None,
                                m,
                            )?;
                            full::push(&mut expected, target, m)?;
                        }
                    }
                    for relation in witness.candidate_relations.iter() {
                        m.read::<BehaviorCandidateRelationV1>()?;
                        if retained_equal(
                            relation.occurrence.canonical_bytes(),
                            call.source_identity.canonical_bytes(),
                            m,
                        )? {
                            if !retained_equal(
                                relation.source_owner.canonical_bytes(),
                                &definition.owner,
                                m,
                            )? {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 requirement candidate owner",
                                ));
                            }
                            let target = source_target(
                                ea2,
                                entry,
                                relation.target_owner.canonical_bytes(),
                                Some(relation.ordinal),
                                m,
                            )?;
                            full::push(&mut expected, target, m)?;
                        }
                    }
                    for (dependency, relation) in witness.open_dependencies.iter().enumerate() {
                        m.read::<BehaviorOpenDependencyV1>()?;
                        if retained_equal(
                            relation.occurrence.canonical_bytes(),
                            call.source_identity.canonical_bytes(),
                            m,
                        )? {
                            if !retained_equal(
                                relation.source_owner.canonical_bytes(),
                                &definition.owner,
                                m,
                            )? {
                                return Err(c::Error::DifferentUniverse(
                                    "V5 requirement open owner",
                                ));
                            }
                            full::push(&mut expected, Target::Open { dependency }, m)?;
                        }
                    }
                    if expected.is_empty() {
                        return Err(c::Error::Missing("V5 source requirement target"));
                    }
                }
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<Row>()?;
                let retained = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|d| d.as_ref())
                    .and_then(|d| d.rows.get(r))
                    .and_then(|r| r.as_ref())
                    .ok_or(c::Error::Missing("V5 requirement retained row"))?;
                check_targets(&expected, &retained.targets, m)?;
                m.charge(
                    c::Resource::ComparedBytes,
                    2 * size_of::<Option<control::Kind>>(),
                )?;
                if retained.control.as_ref().map(|c| c.kind()) != control::kind(row) {
                    return Err(c::Error::DifferentUniverse(
                        "V5 requirement source control role",
                    ));
                }
                for target in expected {
                    m.read::<Target>()?;
                    match target {
                        Target::Open { .. } => graph.unknown(source, m)?,
                        Target::Body {
                            definition,
                            recursive,
                            ..
                        } => {
                            m.read::<usize>()?;
                            m.charge(c::Resource::Lookups, 1)?;
                            let target = *roots
                                .get(definition)
                                .ok_or(c::Error::Missing("V5 requirement target root"))?;
                            graph.edge(source, target, true, m)?;
                            if recursive {
                                graph.seed(source, target, m)?;
                            }
                        }
                    }
                }
            }
        }
        let closed = graph.solve(false, m)?;
        for (d, definition) in ea2.definitions.iter().enumerate() {
            m.read::<Definition>()?;
            for (r, row) in definition.records.iter().enumerate() {
                m.read::<Record>()?;
                let source = requirement_row(&rows, d, r, m)?;
                m.charge(c::Resource::Lookups, 4)?;
                m.read::<Row>()?;
                m.read::<RowView>()?;
                let original = resolved
                    .product
                    .definitions
                    .get(d)
                    .and_then(|d| d.as_ref())
                    .and_then(|d| d.rows.get(r))
                    .and_then(|r| r.as_ref())
                    .ok_or(c::Error::Missing("V5 requirement resolved value"))?;
                let endpoint_row = endpoint
                    .overlay
                    .definitions
                    .get(d)
                    .and_then(|d| d.rows.get(r))
                    .ok_or(c::Error::Missing("V5 requirement endpoint value"))?;
                let original = read_requirements(&original.value, ea2, &roots, &rows, m)?;
                let actual = read_requirements(&endpoint_row.value, ea2, &roots, &rows, m)?;
                graph.require(&closed[source], &original, m)?;
                graph.require(&closed[source], &actual, m)?;
                if r == 0 {
                    m.read::<usize>()?;
                    m.charge(c::Resource::Lookups, 1)?;
                    graph.emit(roots[d], &actual, true, out, m)?;
                    graph.emit(roots[d], &actual, false, out, m)?;
                }
                if control::kind(row).is_some() {
                    graph.emit(source, &actual, true, out, m)?;
                    graph.emit(source, &actual, false, out, m)?;
                }
            }
        }
        Ok(())
    }
}
