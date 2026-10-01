//! Check that the resolver's retained dependency tables are exact aliases of
//! the canonical SCC authority and the Calls records already compared to V5.
use super::*;
use crate::compiler::effect_resolution::{
    ExternalOperationalDependency, InternalOperationalDependency,
};
use crate::compiler::effect_scc::{
    CanonicalCallEdgeKind, CanonicalExternalDependency, CanonicalInternalSccEdge,
    CanonicalOperationalSccRecord, CanonicalSccMember, CanonicalTraversalKind, OperationalSccId,
};
use std::mem::size_of;

fn source_equal(m: &mut c::Meter, left: &[u8], right: &[u8]) -> c::Result<bool> {
    m.charge(
        c::Resource::SourceBytes,
        left.len()
            .checked_add(right.len())
            .ok_or(c::Error::Overflow)?,
    )?;
    m.bytes_equal(left, right)
}

fn equal_path(left: &[u16], right: &[u16], m: &mut c::Meter) -> c::Result<bool> {
    let bytes = left
        .len()
        .checked_add(right.len())
        .and_then(|n| n.checked_mul(size_of::<u16>()))
        .ok_or(c::Error::Overflow)?;
    m.charge(c::Resource::SourceBytes, bytes)?;
    m.charge(c::Resource::ComparedBytes, bytes)?;
    Ok(left == right)
}

fn kind_tag(kind: CanonicalCallEdgeKind) -> (u8, bool) {
    match kind {
        CanonicalCallEdgeKind::Direct => (1, false),
        CanonicalCallEdgeKind::RecursiveCurrent => (2, false),
        CanonicalCallEdgeKind::ClosedIndirectCandidate => (3, true),
        CanonicalCallEdgeKind::ClosedTraversalCandidate {
            kind: CanonicalTraversalKind::OptionMap,
        } => (4, true),
        CanonicalCallEdgeKind::ClosedTraversalCandidate {
            kind: CanonicalTraversalKind::VectorMap,
        } => (5, true),
    }
}

fn internal_matches(
    actual: &InternalOperationalDependency,
    expected: &CanonicalInternalSccEdge,
    m: &mut c::Meter,
) -> c::Result<bool> {
    m.charge(
        c::Resource::ComparedBytes,
        4 * size_of::<u32>()
            + 2 * size_of::<Option<u32>>()
            + 2 * size_of::<CanonicalCallEdgeKind>(),
    )?;
    Ok(actual.source_member == expected.source_member
        && actual.target_member == expected.target_member
        && actual.invocation.dispatch_arm == expected.dispatch_arm
        && actual.edge_kind == expected.edge_kind
        && equal_path(
            &actual.invocation.call_occurrence_path,
            &expected.invocation.path,
            m,
        )?)
}

fn external_matches(
    actual: &ExternalOperationalDependency,
    expected: &CanonicalExternalDependency,
    m: &mut c::Meter,
) -> c::Result<bool> {
    m.charge(
        c::Resource::ComparedBytes,
        2 * size_of::<u32>()
            + 2 * size_of::<Option<u32>>()
            + 2 * size_of::<CanonicalCallEdgeKind>(),
    )?;
    Ok(actual.source_member == expected.source_member
        && actual.invocation.dispatch_arm == expected.dispatch_arm
        && actual.edge_kind == expected.edge_kind
        && equal_path(
            &actual.invocation.call_occurrence_path,
            &expected.invocation.path,
            m,
        )?
        && source_equal(
            m,
            actual.target_identity.canonical_bytes(),
            expected.target.canonical_bytes(),
        )?)
}

impl EffectAuditedMonoCatProgram {
    fn dependency_scc(
        &self,
        id: OperationalSccId,
        m: &mut c::Meter,
    ) -> c::Result<&CanonicalOperationalSccRecord> {
        let mut found = None;
        m.read::<usize>()?;
        for (candidate, record) in self.full_snapshot().scc_records.iter() {
            m.read::<(OperationalSccId, CanonicalOperationalSccRecord)>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<OperationalSccId>(),
            )?;
            if *candidate == id {
                if found.is_some() {
                    return Err(c::Error::Duplicate("V4 dependency SCC"));
                }
                found = Some(record);
            }
        }
        found.ok_or(c::Error::Missing("V4 dependency SCC"))
    }

    fn dependency_member<'a>(
        &self,
        record: &'a CanonicalOperationalSccRecord,
        ordinal: u32,
        m: &mut c::Meter,
    ) -> c::Result<&'a CanonicalSccMember> {
        let index = usize::try_from(ordinal).map_err(|_| c::Error::Overflow)?;
        m.read::<CanonicalSccMember>()?;
        m.charge(c::Resource::Lookups, 1)?;
        let member = record
            .members
            .get(index)
            .ok_or(c::Error::Missing("V4 dependency SCC member"))?;
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<u32>())?;
        if member.ordinal != ordinal {
            return Err(c::Error::DifferentUniverse("V4 dependency member ordinal"));
        }
        Ok(member)
    }

    fn check_dependency_call(
        &self,
        out: &f::Projection,
        source: &[u8],
        path: &[u16],
        callback_path: &[u16],
        kind: CanonicalCallEdgeKind,
        target: &[u8],
        arm: Option<u32>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let (tag, candidate) = kind_tag(kind);
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<bool>())?;
        if candidate != arm.is_some() {
            return Err(c::Error::DifferentUniverse("V4 dependency candidate arm"));
        }
        let mut one = f::Projection::new();
        self.emit_call(
            &mut one,
            source,
            path,
            tag,
            callback_path,
            target,
            candidate,
            m,
        )?;
        m.read::<usize>()?;
        m.charge(c::Resource::Lookups, 1)?;
        let expected = one
            .records
            .first()
            .ok_or(c::Error::Missing("V4 dependency call key"))?;
        let mut matches = 0usize;
        m.read::<usize>()?;
        for record in out.records.iter() {
            m.read::<f::Record>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(c::Resource::ComparedBytes, 2 * size_of::<f::Channel>())?;
            if record.channel != f::Channel::Calls {
                continue;
            }
            if source_equal(m, &record.key, &expected.key)?
                && source_equal(m, &record.value, &expected.value)?
            {
                matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
            }
        }
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
        if matches != 1 {
            return Err(c::Error::DifferentUniverse("V4 dependency call alias"));
        }
        Ok(())
    }

    fn check_dependency_summary(
        &self,
        dep: &ExternalOperationalDependency,
        target: &[u8],
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut found = 0usize;
        m.read::<usize>()?;
        for (id, summary) in self.full_snapshot().definition_summaries.iter() {
            m.read::<(
                crate::compiler::effect_resolution::DefinitionOperationalSummaryId,
                DefinitionOperationalSummary,
            )>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<crate::compiler::effect_resolution::DefinitionOperationalSummaryId>(),
            )?;
            if *id != dep.target_summary {
                continue;
            }
            let summary_owner = map.owner(summary.identity.canonical_bytes(), m)?;
            if !source_equal(
                m,
                summary.identity.canonical_bytes(),
                dep.target_identity.canonical_bytes(),
            )? || !source_equal(m, summary_owner, target)?
            {
                return Err(c::Error::DifferentUniverse(
                    "V4 external dependency target summary",
                ));
            }
            found = found.checked_add(1).ok_or(c::Error::Overflow)?;
        }
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
        if found != 1 {
            return Err(c::Error::DifferentUniverse(
                "V4 external dependency summary id",
            ));
        }
        Ok(())
    }

    pub(super) fn check_resolution_dependency_aliases(
        &self,
        out: &f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let snapshot = self.full_snapshot();
        m.read::<usize>()?;
        m.read::<usize>()?;
        let mut expected_internal = 0usize;
        let mut expected_external = 0usize;
        for (_, record) in snapshot.scc_records.iter() {
            m.read::<(OperationalSccId, CanonicalOperationalSccRecord)>()?;
            m.read::<usize>()?;
            m.read::<usize>()?;
            expected_internal = expected_internal
                .checked_add(record.internal_edges.len())
                .ok_or(c::Error::Overflow)?;
            expected_external = expected_external
                .checked_add(record.external_dependencies.len())
                .ok_or(c::Error::Overflow)?;
        }
        m.read::<usize>()?;
        m.read::<usize>()?;
        m.charge(c::Resource::ComparedBytes, 4 * size_of::<usize>())?;
        if expected_internal != snapshot.internal_dependencies.len()
            || expected_external != snapshot.external_dependencies.len()
        {
            return Err(c::Error::DifferentUniverse(
                "V4 dependency table population",
            ));
        }
        for dep in snapshot.internal_dependencies.iter() {
            m.read::<InternalOperationalDependency>()?;
            let record = self.dependency_scc(dep.source_scc, m)?;
            let source = self.dependency_member(record, dep.source_member, m)?;
            let target = self.dependency_member(record, dep.target_member, m)?;
            let stable_source = map.owner(source.definition.canonical_bytes(), m)?;
            let caller = self.mapped_definition(dep.invocation.caller_definition, map, m)?;
            if !source_equal(m, stable_source, caller)? {
                return Err(c::Error::DifferentUniverse("V4 internal dependency caller"));
            }
            let stable_target = map.owner(target.definition.canonical_bytes(), m)?;
            let mut matched = None;
            m.read::<usize>()?;
            for edge in record.internal_edges.iter() {
                m.read::<CanonicalInternalSccEdge>()?;
                m.charge(c::Resource::Lookups, 1)?;
                if internal_matches(dep, edge, m)? {
                    if matched.is_some() {
                        return Err(c::Error::Duplicate("V4 internal dependency edge alias"));
                    }
                    matched = Some(edge);
                }
            }
            let edge = matched.ok_or(c::Error::Missing("V4 internal dependency edge alias"))?;
            let path_bytes = edge
                .invocation
                .path
                .len()
                .checked_add(edge.invocation.callback_component_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::SourceBytes, path_bytes)?;
            self.check_dependency_call(
                out,
                stable_source,
                &edge.invocation.path,
                &edge.invocation.callback_component_path,
                edge.edge_kind,
                stable_target,
                edge.dispatch_arm,
                m,
            )?;
        }
        for dep in snapshot.external_dependencies.iter() {
            m.read::<ExternalOperationalDependency>()?;
            let record = self.dependency_scc(dep.source_scc, m)?;
            let source = self.dependency_member(record, dep.source_member, m)?;
            let stable_source = map.owner(source.definition.canonical_bytes(), m)?;
            let caller = self.mapped_definition(dep.invocation.caller_definition, map, m)?;
            if !source_equal(m, stable_source, caller)? {
                return Err(c::Error::DifferentUniverse("V4 external dependency caller"));
            }
            let stable_target = map.owner(dep.target_identity.canonical_bytes(), m)?;
            self.check_dependency_summary(dep, stable_target, map, m)?;
            let mut matched = None;
            m.read::<usize>()?;
            for edge in record.external_dependencies.iter() {
                m.read::<CanonicalExternalDependency>()?;
                m.charge(c::Resource::Lookups, 1)?;
                if external_matches(dep, edge, m)? {
                    if matched.is_some() {
                        return Err(c::Error::Duplicate("V4 external dependency edge alias"));
                    }
                    matched = Some(edge);
                }
            }
            let edge = matched.ok_or(c::Error::Missing("V4 external dependency edge alias"))?;
            let path_bytes = edge
                .invocation
                .path
                .len()
                .checked_add(edge.invocation.callback_component_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::SourceBytes, path_bytes)?;
            self.check_dependency_call(
                out,
                stable_source,
                &edge.invocation.path,
                &edge.invocation.callback_component_path,
                edge.edge_kind,
                stable_target,
                edge.dispatch_arm,
                m,
            )?;
        }
        // Every actual row finds one authority edge, and the two population
        // counts agree. Explicitly reject duplicate rows so an omitted edge
        // cannot be hidden by repeating another alias.
        for (i, left) in snapshot.internal_dependencies.iter().enumerate() {
            m.read::<InternalOperationalDependency>()?;
            for right in snapshot
                .internal_dependencies
                .iter()
                .skip(i.checked_add(1).ok_or(c::Error::Overflow)?)
            {
                m.read::<InternalOperationalDependency>()?;
                m.charge(
                    c::Resource::ComparedBytes,
                    2 * size_of::<OperationalSccId>(),
                )?;
                if left.source_scc == right.source_scc && internal_rows_equal(left, right, m)? {
                    return Err(c::Error::Duplicate("V4 internal dependency row"));
                }
            }
        }
        for (i, left) in snapshot.external_dependencies.iter().enumerate() {
            m.read::<ExternalOperationalDependency>()?;
            for right in snapshot
                .external_dependencies
                .iter()
                .skip(i.checked_add(1).ok_or(c::Error::Overflow)?)
            {
                m.read::<ExternalOperationalDependency>()?;
                m.charge(
                    c::Resource::ComparedBytes,
                    2 * size_of::<OperationalSccId>(),
                )?;
                if left.source_scc == right.source_scc && external_rows_equal(left, right, m)? {
                    return Err(c::Error::Duplicate("V4 external dependency row"));
                }
            }
        }
        Ok(())
    }
}

fn internal_rows_equal(
    a: &InternalOperationalDependency,
    b: &InternalOperationalDependency,
    m: &mut c::Meter,
) -> c::Result<bool> {
    m.charge(
        c::Resource::ComparedBytes,
        4 * size_of::<u32>()
            + 2 * size_of::<Option<u32>>()
            + 2 * size_of::<CanonicalCallEdgeKind>(),
    )?;
    Ok(a.source_member == b.source_member
        && a.target_member == b.target_member
        && a.invocation.dispatch_arm == b.invocation.dispatch_arm
        && a.edge_kind == b.edge_kind
        && equal_path(
            &a.invocation.call_occurrence_path,
            &b.invocation.call_occurrence_path,
            m,
        )?)
}

fn external_rows_equal(
    a: &ExternalOperationalDependency,
    b: &ExternalOperationalDependency,
    m: &mut c::Meter,
) -> c::Result<bool> {
    m.charge(
        c::Resource::ComparedBytes,
        2 * size_of::<u32>()
            + 2 * size_of::<Option<u32>>()
            + 2 * size_of::<CanonicalCallEdgeKind>(),
    )?;
    Ok(a.source_member == b.source_member
        && a.invocation.dispatch_arm == b.invocation.dispatch_arm
        && a.edge_kind == b.edge_kind
        && equal_path(
            &a.invocation.call_occurrence_path,
            &b.invocation.call_occurrence_path,
            m,
        )?
        && source_equal(
            m,
            a.target_identity.canonical_bytes(),
            b.target_identity.canonical_bytes(),
        )?)
}
