//! Migration-only borrowed V4 projection. Install as a child of
//! publication/comparison.rs; no V4 owner is reconstructed.
use super::*;
use crate::compiler::effect_audit::{OperationalSccFingerprint, OperationalSummary};
use crate::compiler::effect_preparation::effect_control::{
    CurrentControlManifest, CurrentTraversalDisposition, DefinitionOperationalSummaryCompleteness,
    OperationalEquationRequirement,
};
use crate::compiler::effect_resolution::{
    DefinitionOperationalSummary, OperationalProjectionCompleteness, ResolvedInvocationTarget,
    ResolvedOperationalExprNode,
};
use crate::compiler::effect_scc::CanonicalOperationalSccRecord;
use c::full as f;
use std::mem::size_of;
#[path = "endpoints_v4.rs"]
mod endpoints_v4;

mod control_equations_v4;
mod dependencies_v4;
mod dependency_tables_v4;
mod equations_v4;
mod requirements_v4;

impl EffectAuditedMonoCatProgram {
    fn emit_definition_outcomes(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let propagation = &self.completed.ea4a.ea3e.propagation;
        m.read::<usize>()?;
        m.read::<usize>()?;
        if propagation.topology.coordinates.len() != propagation.outcomes.records.len() {
            return Err(c::Error::DifferentUniverse(
                "V4 endpoint outcome coordinates",
            ));
        }
        let mut definitions = 0usize;
        for (i, coordinate) in propagation.topology.coordinates.iter().enumerate() {
            m.read::<crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedCoordinate>()?;
            let crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedLocalAnchor::EndpointOutcomeProjection(definition)
                = &coordinate.local else { continue; };
            m.read::<crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedOutcomeRecord>()?;
            m.charge(c::Resource::Lookups, 1)?;
            let record = propagation
                .outcomes
                .records
                .get(i)
                .ok_or(c::Error::Missing("V4 endpoint projection outcome"))?;
            // `Meter::bytes_equal` of both canonical byte strings, compared in
            // place: the same ComparedBytes charge, without temporary copies.
            m.charge(
                c::Resource::ComparedBytes,
                coordinate
                    .stable
                    .canonical_len()
                    .checked_add(record.coordinate.canonical_len())
                    .ok_or(c::Error::Overflow)?,
            )?;
            if coordinate.stable != record.coordinate {
                return Err(c::Error::DifferentUniverse(
                    "V4 endpoint projection coordinate",
                ));
            }
            let owner = self.mapped_definition(*definition, map, m)?;
            let mut failure_ordinal = 0usize;
            let mut unknown = false;
            let mut normal = false;
            for outcome in record.ordered_outcomes.iter() {
                m.read::<crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedEndpointOutcome>()?;
                m.charge(c::Resource::ComparedBytes, 3)?;
                if unknown {
                    return Err(c::Error::DifferentUniverse(
                        "V4 unknown outcome must be last",
                    ));
                }
                match outcome {
                    crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedEndpointOutcome::NormalReturn => {
                        if normal || failure_ordinal != 0 {
                            return Err(c::Error::DifferentUniverse("V4 normal outcome must be first"));
                        }
                        normal = true;
                    }
                    crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedEndpointOutcome::RecoverableFailure(case) => {
                        if !normal { return Err(c::Error::DifferentUniverse("V4 failure before normal outcome")); }
                        let mut key = f::coordinate(owner, &[], 0, m)?;
                        key.tag(3, m)?;
                        key.count(failure_ordinal, m)?;
                        let mut value = f::Encoder::new();
                        value.tag(f::failure_tag(*case), m)?;
                        out.add(f::Channel::Endpoints, key, value, m)?;
                        failure_ordinal = failure_ordinal.checked_add(1).ok_or(c::Error::Overflow)?;
                    }
                    crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedEndpointOutcome::Unknown => {
                        if !normal { return Err(c::Error::DifferentUniverse("V4 unknown before normal outcome")); }
                        unknown = true;
                    }
                    crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedEndpointOutcome::ProcessFatal(_)
                    | crate::compiler::effect_resolution::effect_endpoint::propagation::PropagatedEndpointOutcome::ProvenDivergence(_) => {
                        out.gap(f::Channel::Endpoints, "V4 proven endpoint conclusion has no selected V5 witness",
                            f::coordinate(owner, &[], 0, m)?, m)?;
                    }
                }
            }
            if !normal {
                return Err(c::Error::Missing("V4 normal definition outcome"));
            }
            let mut key = f::coordinate(owner, &[], 0, m)?;
            key.tag(4, m)?;
            let mut value = f::Encoder::new();
            value.bool(unknown, m)?;
            out.add(f::Channel::Endpoints, key, value, m)?;
            definitions = definitions.checked_add(1).ok_or(c::Error::Overflow)?;
        }
        m.read::<usize>()?;
        if definitions != self.full_snapshot().definition_summaries.len() {
            return Err(c::Error::DifferentUniverse(
                "V4 endpoint definition outcomes",
            ));
        }
        Ok(())
    }
    fn equation_entry_owner<'a>(
        &self,
        entry: crate::compiler::effect_resolution::OperationalEquationEntry,
        map: &f::Correspondence<'a>,
        m: &mut c::Meter,
    ) -> c::Result<&'a [u8]> {
        let mut found = None;
        for (id, set) in self.full_snapshot().equation_sets.iter() {
            m.read::<crate::compiler::effect_resolution::OperationalSccEquationSet>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<crate::compiler::effect_resolution::OperationalSccEquationSetId>(),
            )?;
            if *id == entry.equation_set {
                for member in set.members.iter() {
                    m.read::<crate::compiler::effect_resolution::OperationalMemberEquation>()?;
                    m.charge(c::Resource::ComparedBytes, 2 * size_of::<u32>())?;
                    if member.member_ordinal == entry.entry_member {
                        if found.is_some() {
                            return Err(c::Error::Duplicate("V4 equation entry"));
                        }
                        found = Some(member.definition.canonical_bytes());
                    }
                }
            }
        }
        map.owner(found.ok_or(c::Error::Missing("V4 equation entry"))?, m)
    }

    fn control_vertex(
        &self,
        equation: crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId,
        m: &mut c::Meter,
    ) -> c::Result<&BehaviorVertex> {
        let mut found = None;
        for vertex in self.completed.graph.vertices.iter() {
            m.read::<BehaviorVertex>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<
                    crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId,
                >(),
            )?;
            if vertex.local == BehaviorLocalAnchor::Control(equation) {
                if found.is_some() {
                    return Err(c::Error::Duplicate("V4 control equation vertex"));
                }
                found = Some(vertex);
            }
        }
        found.ok_or(c::Error::Missing("V4 control equation vertex"))
    }

    fn emit_call(
        &self,
        out: &mut f::Projection,
        caller: &[u8],
        path: &[u16],
        kind: u8,
        callback_path: &[u16],
        target: &[u8],
        candidate: bool,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut key = f::coordinate(caller, path, 4, m)?;
        key.tag(kind, m)?;
        key.path(callback_path, m)?;
        if candidate {
            key.bytes(target, m)?;
        }
        let mut value = f::Encoder::new();
        value.tag(if candidate { 2 } else { 1 }, m)?;
        value.bytes(target, m)?;
        out.add(f::Channel::Calls, key, value, m)
    }

    fn full_snapshot(
        &self,
    ) -> &crate::compiler::effect_resolution::effect_endpoint::Ea3dSemanticSnapshot {
        &self
            .completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .snapshot
    }

    fn mapped_definition<'a>(
        &self,
        definition: crate::pcg::ids::DefId,
        map: &f::Correspondence<'a>,
        m: &mut c::Meter,
    ) -> c::Result<&'a [u8]> {
        let mut found = None;
        for (_, summary) in self.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<crate::pcg::ids::DefId>(),
            )?;
            if summary.definition == definition {
                if found.is_some() {
                    return Err(c::Error::Duplicate("V4 definition local id"));
                }
                found = Some(summary.identity.canonical_bytes());
            }
        }
        map.owner(found.ok_or(c::Error::Missing("V4 definition local id"))?, m)
    }

    fn mapped_scc_members<'a>(
        &self,
        record: &CanonicalOperationalSccRecord,
        map: &f::Correspondence<'a>,
        m: &mut c::Meter,
    ) -> c::Result<Vec<&'a [u8]>> {
        let mut members = Vec::new();
        for member in record.members.iter() {
            m.read::<crate::compiler::effect_scc::CanonicalSccMember>()?;
            f::push(
                &mut members,
                map.owner(member.definition.canonical_bytes(), m)?,
                m,
            )?;
        }
        for i in 1..members.len() {
            let mut j = i;
            while j > 0 && f::cmp(members[j - 1], members[j], m)?.is_gt() {
                m.charge(c::Resource::Records, 2 * size_of::<&[u8]>())?;
                members.swap(j - 1, j);
                j -= 1;
            }
        }
        for adjacent in members.windows(2) {
            if f::cmp(adjacent[0], adjacent[1], m)?.is_eq() {
                return Err(c::Error::Duplicate("V4 SCC member"));
            }
        }
        Ok(members)
    }

    fn encode_scc_ref(
        &self,
        fingerprint: OperationalSccFingerprint,
        map: &f::Correspondence<'_>,
        out: &mut f::Encoder,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut record = None;
        for (_, candidate) in self.full_snapshot().scc_records.iter() {
            m.read::<CanonicalOperationalSccRecord>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<OperationalSccFingerprint>(),
            )?;
            if candidate.fingerprint == fingerprint {
                if record.is_some() {
                    return Err(c::Error::Duplicate("V4 SCC fingerprint"));
                }
                record = Some(candidate);
            }
        }
        let record = record.ok_or(c::Error::Missing("V4 recursive SCC fingerprint"))?;
        let members = self.mapped_scc_members(record, map, m)?;
        out.count(members.len(), m)?;
        for owner in members {
            out.bytes(owner, m)?;
        }
        Ok(())
    }

    fn emit_summary(
        &self,
        projection: &mut f::Projection,
        map: &f::Correspondence<'_>,
        owner: &[u8],
        path: &[u16],
        role: u8,
        summary: &OperationalSummary,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<OperationalSummary>()?;
        let mut effects = f::Encoder::new();
        f::effects(&summary.effects, &mut effects, m, |s, out, meter| {
            self.encode_scc_ref(s, map, out, meter)
        })?;
        projection.add(
            f::Channel::Effects,
            f::coordinate(owner, path, role, m)?,
            effects,
            m,
        )?;
        let mut failures = f::Encoder::new();
        f::failures(
            &summary.failure.ordered_failures,
            &mut failures,
            m,
            |s, out, meter| self.encode_scc_ref(s, map, out, meter),
        )?;
        projection.add(
            f::Channel::OrderedFailures,
            f::coordinate(owner, path, role, m)?,
            failures,
            m,
        )?;
        let mut resources = f::Encoder::new();
        f::resources(&summary.resources, &mut resources, m, |s, out, meter| {
            self.encode_scc_ref(s, map, out, meter)
        })?;
        projection.add(
            f::Channel::Resources,
            f::coordinate(owner, path, role, m)?,
            resources,
            m,
        )?;
        let mut totality = f::Encoder::new();
        f::totality(summary.failure.totality, &mut totality, m)?;
        projection.add(
            f::Channel::Totality,
            f::coordinate(owner, path, role, m)?,
            totality,
            m,
        )
    }

    fn emit_callable_completeness(
        &self,
        projection: &mut f::Projection,
        map: &f::Correspondence<'_>,
        owner: &[u8],
        value: &OperationalProjectionCompleteness,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<OperationalProjectionCompleteness>()?;
        let key = f::coordinate(owner, &[], 0, m)?;
        let mut out = f::Encoder::new();
        match value {
            OperationalProjectionCompleteness::ExactAcyclic => {
                out.tag(1, m)?;
                out.bool(false, m)?;
            }
            OperationalProjectionCompleteness::ConservativeUnknown => {
                out.tag(3, m)?;
                out.bool(true, m)?;
            }
            OperationalProjectionCompleteness::RecursiveEquationBacked {
                contains_conservative_unknown,
                ..
            } => {
                out.tag(2, m)?;
                out.bool(*contains_conservative_unknown, m)?;
            }
        }
        projection.add_native_completeness(key, out, m)?;
        Ok(())
    }

    fn emit_control_completeness(
        &self,
        projection: &mut f::Projection,
        map: &f::Correspondence<'_>,
        owner: &[u8],
        path: &[u16],
        role: u8,
        value: &DefinitionOperationalSummaryCompleteness,
        completed: &CompletedProjectionCompleteness,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<DefinitionOperationalSummaryCompleteness>()?;
        let key = f::coordinate(owner, path, role, m)?;
        let mut out = f::Encoder::new();
        // Compare the retained completed B value, as the V5 projection does.
        // The private control completeness below still supplies requirements.
        m.read::<CompletedProjectionCompleteness>()?;
        match completed {
            CompletedProjectionCompleteness::ExactAcyclic => {
                out.tag(1, m)?;
                out.bool(false, m)?;
            }
            CompletedProjectionCompleteness::ConservativeUnknown => {
                out.tag(3, m)?;
                out.bool(true, m)?;
            }
            CompletedProjectionCompleteness::ComponentBacked {
                contains_conservative_unknown,
            } => {
                out.tag(2, m)?;
                out.bool(*contains_conservative_unknown, m)?;
            }
        }
        projection.add_native_completeness(key, out, m)?;
        Ok(())
    }

    pub(crate) fn full_projection(
        &self,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<f::Projection> {
        // Refuse before dereferencing even an empty retained population.
        m.read::<usize>()?;
        let mut projection = f::Projection::new();
        let snapshot = self.full_snapshot();
        let refined = &self.completed.ea4a.ea3e.propagation.refined.definitions;
        m.read::<usize>()?;
        m.read::<usize>()?;
        m.read::<usize>()?;
        m.read::<usize>()?;
        if snapshot.definition_summaries.len() != refined.len()
            || snapshot.definition_summaries.len()
                != self.completed.definition_summaries.records.len()
            || snapshot.definition_summaries.len() != self.definition_bindings.records.len()
        {
            return Err(c::Error::DifferentUniverse("V4 final definition census"));
        }
        for binding in self.definition_bindings.records.iter() {
            m.read::<DefinitionBehaviorBinding>()?;
            let _ = map.owner(binding.definition.canonical_bytes(), m)?;
        }
        for completed in self.completed.definition_summaries.records.iter() {
            m.read::<CompletedDefinitionOperationalSummary>()?;
            let _ = map.owner(completed.definition.canonical_bytes(), m)?;
        }
        for (_, definition) in snapshot.definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            let owner = map.owner(definition.identity.canonical_bytes(), m)?;
            projection.add(
                f::Channel::Definitions,
                f::coordinate(owner, &[], 0, m)?,
                f::Encoder::new(),
                m,
            )?;
            let mut matching_refined = None;
            for record in refined.iter() {
                m.read::<crate::compiler::effect_resolution::effect_endpoint::propagation::RefinedDefinitionProjection>()?;
                m.charge(c::Resource::Lookups, 1)?;
                m.charge(
                    c::Resource::ComparedBytes,
                    2 * size_of::<crate::pcg::ids::DefId>(),
                )?;
                if record.definition == definition.definition {
                    if matching_refined.is_some() {
                        return Err(c::Error::Duplicate("V4 refined definition"));
                    }
                    matching_refined = Some(record);
                }
            }
            let refined = matching_refined.ok_or(c::Error::Missing("V4 refined definition"))?;
            self.emit_summary(&mut projection, map, owner, &[], 0, &refined.operational, m)?;
            self.emit_callable_completeness(&mut projection, map, owner, &refined.completeness, m)?;
        }
        for vertex in self.completed.graph.vertices.iter() {
            m.read::<BehaviorVertex>()?;
            let (historical, path, role) = vertex_identity(vertex)?;
            let owner = map.owner(historical, m)?;
            let mut membership = f::Encoder::new();
            let mut bits = 0u8;
            let mut last = 0u8;
            for case in vertex.may_failure.known_cases.iter().copied() {
                m.read::<crate::compiler::effect_audit::RecoverableFailureIdentity>()?;
                let tag = f::failure_tag(case);
                if tag <= last {
                    return Err(c::Error::InvalidCases);
                }
                bits |= 1 << (tag - 1);
                last = tag;
            }
            membership.tag(bits, m)?;
            membership.bool(vertex.may_failure.contains_unknown, m)?;
            projection.add(
                f::Channel::Membership,
                f::coordinate(owner, path, role, m)?,
                membership,
                m,
            )?;
            if let BehaviorLocalAnchor::Control(equation) = vertex.local {
                let crate::compiler::effect_resolution::Ea3dResolvedAuthority::ControlBearing(
                    ready,
                ) = &self.completed.ea4a.ea3e.propagation.base.source.authority
                else {
                    return Err(c::Error::Missing("V4 control-bearing source"));
                };
                // The completed owner has one projection per reserved equation.
                // A BTreeMap lookup may visit every retained entry in the
                // worst case; authorize that entire visit before calling it.
                m.read::<usize>()?;
                let count = ready.control.control_count();
                m.charge(c::Resource::Lookups, count)?;
                let source_bytes = count
                    .checked_mul(ready.control.comparison_projection_entry_bytes())
                    .ok_or(c::Error::Overflow)?;
                m.charge(c::Resource::SourceBytes, source_bytes)?;
                let compared = count
                    .checked_mul(2 * size_of::<crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId>())
                    .ok_or(c::Error::Overflow)?;
                m.charge(c::Resource::ComparedBytes, compared)?;
                let (summary, completeness) = ready
                    .control
                    .current_summary_borrowed(equation)
                    .map_err(|_| c::Error::Missing("V4 retained control projection"))?;
                self.emit_summary(&mut projection, map, owner, path, role, summary, m)?;
                self.emit_control_completeness(
                    &mut projection,
                    map,
                    owner,
                    path,
                    role,
                    completeness,
                    &vertex.completeness,
                    m,
                )?;
            }
        }
        for (_, scc) in snapshot.scc_records.iter() {
            m.read::<CanonicalOperationalSccRecord>()?;
            let members = self.mapped_scc_members(scc, map, m)?;
            let mut key = f::Encoder::new();
            key.tag(1, m)?;
            key.count(members.len(), m)?;
            for member in members {
                key.bytes(member, m)?;
            }
            let mut value = f::Encoder::new();
            value.tag(match scc.completeness {
                crate::pcg::callable_topology::CallTopologyCompleteness::Closed => 1,
                crate::pcg::callable_topology::CallTopologyCompleteness::ContainsOpenIndirect => 2,
            }, m)?;
            projection.add(f::Channel::Scc, key, value, m)?;
        }
        for component in self.completed.graph.components.iter() {
            m.read::<Box<[u32]>>()?;
            let mut members = Vec::new();
            for &index in component.iter() {
                m.read::<u32>()?;
                m.charge(c::Resource::Lookups, 1)?;
                let vertex = self
                    .completed
                    .graph
                    .vertices
                    .get(index as usize)
                    .ok_or(c::Error::Missing("V4 completed component vertex"))?;
                let (historical, path, role) = vertex_identity(vertex)?;
                let stable = map.owner(historical, m)?;
                f::push(
                    &mut members,
                    f::coordinate(stable, path, role, m)?.into_bytes(),
                    m,
                )?;
            }
            for i in 1..members.len() {
                let mut j = i;
                while j > 0 && f::cmp(&members[j - 1], &members[j], m)?.is_gt() {
                    m.charge(c::Resource::Records, 2 * size_of::<Vec<u8>>())?;
                    members.swap(j - 1, j);
                    j -= 1;
                }
            }
            let mut key = f::Encoder::new();
            key.tag(2, m)?;
            key.count(members.len(), m)?;
            for member in members.iter() {
                key.bytes(member, m)?;
            }
            projection.add(f::Channel::Scc, key, f::Encoder::new(), m)?;
        }
        self.emit_source_calls(&mut projection, map, m)?;
        self.emit_callable_equations(&mut projection, map, m)?;
        self.emit_control_equations(&mut projection, map, m)?;
        self.emit_completed_edges(&mut projection, map, m)?;
        self.emit_condensation_dependencies(&mut projection, map, m)?;
        self.check_resolution_dependency_aliases(&projection, map, m)?;
        self.emit_requirement_correspondence(&mut projection, map, m)?;
        self.emit_definition_outcomes(&mut projection, map, m)?;
        self.emit_endpoint_projection(&mut projection, map, m)?;
        // The remaining populations are traversed below. An unmatched semantic
        // operand is a retained gap, never an omitted or empty channel.
        census_unmapped(self, map, &mut projection, m)?;
        for channel in f::Channel::ALL {
            projection.complete(channel);
        }
        Ok(projection)
    }
}

fn vertex_identity(vertex: &BehaviorVertex) -> c::Result<(&[u8], &[u16], u8)> {
    Ok(match &vertex.coordinate.kind {
        CompletedBehaviorCoordinateKind::CallableDefinition {
            canonical_definition,
        } => (canonical_definition.canonical_bytes(), &[], 0),
        CompletedBehaviorCoordinateKind::ControlEquation {
            canonical_owner,
            structural_path,
            kind,
            ..
        } => (
            canonical_owner.canonical_bytes(),
            structural_path,
            match kind {
                ResolvedControlKind::OptionMap => 1,
                ResolvedControlKind::VectorMap => 2,
                ResolvedControlKind::Iterate => 3,
            },
        ),
    })
}

fn census_unmapped(
    source: &EffectAuditedMonoCatProgram,
    map: &f::Correspondence<'_>,
    out: &mut f::Projection,
    m: &mut c::Meter,
) -> c::Result<()> {
    let snapshot = source.full_snapshot();
    // Retained control bodies are emitted by emit_control_equations.
    for (i, _) in snapshot.protocol_dependencies.iter().enumerate() {
        m.read::<crate::compiler::effect_resolution::ProtocolOperationalDependency>()?;
        let mut key = f::Encoder::new();
        key.tag(3, m)?;
        key.count(i, m)?;
        out.gap(
            f::Channel::Dependencies,
            "V4 open protocol dependency outside selected closed profile",
            key,
            m,
        )?;
    }

    let ea3e = &source.completed.ea4a.ea3e;
    let ea4a = &source.completed.ea4a;
    if !ea3e.bound_declarations.records.is_empty()
        || !ea3e.bound_uses.records.is_empty()
        || !ea3e.bound_use_decisions.records.is_empty()
        || !ea3e.applicable_pending_obligations.records.is_empty()
        || !ea3e.inapplicable_uses.records.is_empty()
        || !ea3e.complete_matches.is_empty()
        || !ea3e.unused_declarations.is_empty()
        || !ea4a.disposition_inventory.dispositions.is_empty()
        || !ea4a.disposition_inventory.maximal_unknown.is_empty()
        || !ea4a.claim_classifications.records.is_empty()
        || !ea4a.staged_policy_outcomes.records.is_empty()
    {
        out.gap(
            f::Channel::Applicability,
            "nonempty V4 bound-use inventory",
            f::Encoder::new(),
            m,
        )?;
    }
    if !source.final_records.records.is_empty() {
        out.gap(
            f::Channel::FinalDisposition,
            "nonempty V4 final-use inventory",
            f::Encoder::new(),
            m,
        )?;
    }
    Ok(())
}
