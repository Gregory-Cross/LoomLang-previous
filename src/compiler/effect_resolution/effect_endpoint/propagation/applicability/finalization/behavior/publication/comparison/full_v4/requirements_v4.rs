//! Independently reconstruct native projection requirements, then close seeds.
//! Neither solution uses retained completeness entries as starting values.
use super::*;
use crate::compiler::effect_preparation::effect_control::{
    ResolvedControlEquationId, ResolvedTraversalSymbolicTarget,
};
use crate::compiler::effect_resolution::{
    DefinitionOperationalBody, DefinitionOperationalSummaryId, OperationalSccEquationSet,
    ResolvedOperationalExprId,
};
use f::requirements::{Graph, Namespace, Value};
use std::mem::size_of_val;
fn source_bytes_equal(m: &mut c::Meter, a: &[u8], b: &[u8]) -> c::Result<bool> {
    m.charge(
        c::Resource::SourceBytes,
        a.len().checked_add(b.len()).ok_or(c::Error::Overflow)?,
    )?;
    m.bytes_equal(a, b)
}

fn lookup<K: Copy + Eq>(rows: &[(K, usize)], id: K, m: &mut c::Meter) -> c::Result<usize> {
    let mut found = None;
    for &(candidate, index) in rows {
        m.read::<(K, usize)>()?;
        m.charge(c::Resource::Lookups, 1)?;
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<K>())?;
        if candidate == id && found.replace(index).is_some() {
            return Err(c::Error::Duplicate("V4 requirement source id"));
        }
    }
    found.ok_or(c::Error::Missing("V4 requirement source id"))
}

impl EffectAuditedMonoCatProgram {
    #[cfg(test)]
    pub(crate) fn i3d67_requirement_projection_for_test(
        &self,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<f::Projection> {
        let mut projection = f::Projection::new();
        self.emit_requirement_correspondence(&mut projection, map, m)?;
        Ok(projection)
    }
    #[cfg(test)]
    pub(crate) fn i3d67_omit_native_requirement_for_test(&mut self) {
        let mut selected = None;
        for (_, summary) in self
            .completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .definition_summaries
            .iter_mut()
        {
            let OperationalProjectionCompleteness::RecursiveEquationBacked {
                required_entries,
                required_control_equations,
                contains_conservative_unknown,
            } = &summary.projection_completeness
            else {
                continue;
            };
            if required_entries.is_empty() {
                continue;
            }
            let entries = required_entries[..required_entries.len() - 1]
                .to_vec()
                .into_boxed_slice();
            let replacement = if entries.is_empty() && required_control_equations.is_empty() {
                if *contains_conservative_unknown {
                    OperationalProjectionCompleteness::ConservativeUnknown
                } else {
                    OperationalProjectionCompleteness::ExactAcyclic
                }
            } else {
                OperationalProjectionCompleteness::RecursiveEquationBacked {
                    required_entries: entries,
                    required_control_equations: required_control_equations.clone(),
                    contains_conservative_unknown: *contains_conservative_unknown,
                }
            };
            // Completeness payloads are ordinary finite metadata, not owners.
            summary.projection_completeness = replacement.clone();
            selected = Some((summary.definition, replacement));
            break;
        }
        let (definition, replacement) = selected.expect("actual native callable requirement");
        let mut count = 0;
        for refined in self
            .completed
            .ea4a
            .ea3e
            .propagation
            .refined
            .definitions
            .iter_mut()
        {
            if refined.definition == definition {
                refined.completeness = replacement.clone();
                count += 1;
            }
        }
        assert_eq!(count, 1, "native refined metadata mirror");
    }
    fn requirement_callable(&self, owner: &[u8], g: &Graph, m: &mut c::Meter) -> c::Result<usize> {
        g.find(
            Namespace::Callable,
            f::coordinate(owner, &[], 0, m)?.as_slice(),
            m,
        )
    }
    fn requirement_root(
        &self,
        summary: &DefinitionOperationalSummary,
        m: &mut c::Meter,
    ) -> c::Result<ResolvedOperationalExprId> {
        m.read::<DefinitionOperationalBody>()?;
        match summary.body {
            DefinitionOperationalBody::Acyclic { root } => Ok(root),
            DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => {
                let mut found = None;
                for (id, set) in self.full_snapshot().equation_sets.iter() {
                    m.read::<OperationalSccEquationSet>()?;
                    m.charge(c::Resource::Lookups, 1)?;
                    m.charge(c::Resource::ComparedBytes, 2 * size_of_val(id))?;
                    if *id != equation_set {
                        continue;
                    }
                    for member in set.members.iter() {
                        m.read::<crate::compiler::effect_resolution::OperationalMemberEquation>()?;
                        m.charge(c::Resource::ComparedBytes, 2 * size_of::<u32>())?;
                        if member.member_ordinal != entry_member {
                            continue;
                        }
                        if !source_bytes_equal(
                            m,
                            member.definition.canonical_bytes(),
                            summary.identity.canonical_bytes(),
                        )? {
                            return Err(c::Error::DifferentUniverse(
                                "V4 requirement equation owner",
                            ));
                        }
                        if found.replace(member.root).is_some() {
                            return Err(c::Error::Duplicate("V4 requirement equation root"));
                        }
                    }
                }
                found.ok_or(c::Error::Missing("V4 requirement equation root"))
            }
        }
    }
    fn read_callable_requirements(
        &self,
        value: &OperationalProjectionCompleteness,
        g: &Graph,
        controls: &[(ResolvedControlEquationId, usize)],
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<Value> {
        m.read::<OperationalProjectionCompleteness>()?;
        let mut actual = Value::default();
        match value {
            OperationalProjectionCompleteness::ExactAcyclic => (),
            OperationalProjectionCompleteness::ConservativeUnknown => actual.unknown = true,
            OperationalProjectionCompleteness::RecursiveEquationBacked {
                required_entries,
                required_control_equations,
                contains_conservative_unknown,
            } => {
                actual.unknown = *contains_conservative_unknown;
                for &entry in required_entries.iter() {
                    m.read::<crate::compiler::effect_resolution::OperationalEquationEntry>()?;
                    let owner = self.equation_entry_owner(entry, map, m)?;
                    let target = self.requirement_callable(owner, g, m)?;
                    if !actual.insert(target, m)? {
                        return Err(c::Error::Duplicate("V4 native callable requirement"));
                    }
                }
                for &equation in required_control_equations.iter() {
                    m.read::<ResolvedControlEquationId>()?;
                    let target = lookup(controls, equation, m)?;
                    if !actual.insert(target, m)? {
                        return Err(c::Error::Duplicate("V4 native control requirement"));
                    }
                }
                if actual.requirements.is_empty() {
                    return Err(c::Error::DifferentUniverse(
                        "V4 empty equation-backed requirements",
                    ));
                }
            }
        }
        Ok(actual)
    }
    fn read_control_requirements(
        &self,
        value: &DefinitionOperationalSummaryCompleteness,
        g: &Graph,
        controls: &[(ResolvedControlEquationId, usize)],
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<Value> {
        m.read::<DefinitionOperationalSummaryCompleteness>()?;
        let mut actual = Value::default();
        match value {
            DefinitionOperationalSummaryCompleteness::Complete => (),
            DefinitionOperationalSummaryCompleteness::ConservativeUnknown => actual.unknown = true,
            DefinitionOperationalSummaryCompleteness::EquationDependent {
                required_equations,
                contains_conservative_unknown,
            } => {
                actual.unknown = *contains_conservative_unknown;
                for requirement in required_equations.iter() {
                    m.read::<OperationalEquationRequirement>()?;
                    let target = match requirement {
                        OperationalEquationRequirement::CurrentCallableMember(entry) => {
                            let owner = self.equation_entry_owner(*entry, map, m)?;
                            self.requirement_callable(owner, g, m)?
                        }
                        OperationalEquationRequirement::CurrentControl(equation) => {
                            lookup(controls, *equation, m)?
                        }
                        OperationalEquationRequirement::Control {
                            occurrence,
                            equation,
                        } => {
                            let vertex = self.control_vertex(*equation, m)?;
                            let (historical, path, _) = vertex_identity(vertex)?;
                            let owner =
                                self.mapped_definition(occurrence.owner_definition, map, m)?;
                            let expected_owner = map.owner(historical, m)?;
                            if !source_bytes_equal(m, owner, expected_owner)? {
                                return Err(c::Error::DifferentUniverse(
                                    "V4 requirement control owner",
                                ));
                            }
                            let bytes = path
                                .len()
                                .checked_add(occurrence.structural_path.len())
                                .and_then(|n| n.checked_mul(size_of::<u16>()))
                                .ok_or(c::Error::Overflow)?;
                            m.charge(c::Resource::SourceBytes, bytes)?;
                            m.charge(c::Resource::ComparedBytes, bytes)?;
                            if path != occurrence.structural_path.as_ref() {
                                return Err(c::Error::DifferentUniverse(
                                    "V4 requirement control path",
                                ));
                            }
                            lookup(controls, *equation, m)?
                        }
                        OperationalEquationRequirement::CallableMember { .. } => {
                            return Err(c::Error::DifferentUniverse(
                                "V4 unresolved native requirement",
                            ));
                        }
                    };
                    if !actual.insert(target, m)? {
                        return Err(c::Error::Duplicate("V4 native control requirement"));
                    }
                }
                if actual.requirements.is_empty() {
                    return Err(c::Error::DifferentUniverse("V4 empty control requirements"));
                }
            }
        }
        Ok(actual)
    }
    pub(super) fn emit_requirement_correspondence(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let snapshot = self.full_snapshot();
        let mut g = Graph::default();
        let mut definitions: Vec<(DefinitionOperationalSummaryId, usize)> = Vec::new();
        let mut expressions = Vec::new();
        let mut controls = Vec::new();
        let mut inputs = Vec::new();
        for (id, summary) in snapshot.definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            let owner = map.owner(summary.identity.canonical_bytes(), m)?;
            let node = g.add(Namespace::Callable, f::coordinate(owner, &[], 0, m)?, m)?;
            f::push(&mut definitions, (*id, node), m)?;
        }
        for (id, _) in snapshot.resolved_expressions.iter() {
            m.read::<ResolvedOperationalExprId>()?;
            let node = g.add(Namespace::Intermediate, f::Encoder::new(), m)?;
            f::push(&mut expressions, (*id, node), m)?;
        }
        for manifest in snapshot.control_dependencies.iter() {
            m.read::<CurrentControlManifest>()?;
            let equation = manifest.equation();
            let vertex = self.control_vertex(equation, m)?;
            let (historical, path, role) = vertex_identity(vertex)?;
            let owner = map.owner(historical, m)?;
            let occurrence = match manifest {
                CurrentControlManifest::Iterate(v) => &v.occurrence,
                CurrentControlManifest::Traversal(v) => &v.context.occurrence,
            };
            let actual_owner = self.mapped_definition(occurrence.owner_definition, map, m)?;
            let path_bytes = path
                .len()
                .checked_add(occurrence.structural_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::SourceBytes, path_bytes)?;
            m.charge(c::Resource::ComparedBytes, path_bytes)?;
            if !source_bytes_equal(m, owner, actual_owner)?
                || path != occurrence.structural_path.as_ref()
            {
                return Err(c::Error::DifferentUniverse(
                    "V4 requirement manifest occurrence",
                ));
            }
            let node = g.add(Namespace::Control, f::coordinate(owner, path, role, m)?, m)?;
            let input = g.add(Namespace::Intermediate, f::Encoder::new(), m)?;
            g.seed(node, node, m)?;
            g.edge(node, input, true, m)?;
            f::push(&mut controls, (equation, node), m)?;
            f::push(&mut inputs, (equation, input), m)?;
        }
        for (id, summary) in snapshot.definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            let source = lookup(&definitions, *id, m)?;
            let root = self.requirement_root(summary, m)?;
            g.edge(source, lookup(&expressions, root, m)?, true, m)?;
        }
        for (id, expression) in snapshot.resolved_expressions.iter() {
            m.read::<ResolvedOperationalExprNode>()?;
            let source = lookup(&expressions, *id, m)?;
            match expression {
                ResolvedOperationalExprNode::Local { .. } => (),
                ResolvedOperationalExprNode::Seq(children) => {
                    for &child in children.iter() {
                        m.read::<ResolvedOperationalExprId>()?;
                        g.edge(source, lookup(&expressions, child, m)?, true, m)?;
                    }
                }
                ResolvedOperationalExprNode::Choice { arms, .. } => {
                    for arm in arms.iter() {
                        m.read::<crate::compiler::effect_resolution::ResolvedOperationalArm>()?;
                        g.edge(source, lookup(&expressions, arm.body, m)?, true, m)?;
                    }
                }
                ResolvedOperationalExprNode::Invocation { target, .. } => match target {
                    ResolvedInvocationTarget::Definition(target) => {
                        g.edge(source, lookup(&definitions, *target, m)?, true, m)?
                    }
                    ResolvedInvocationTarget::UnknownOpenProtocol(_) => g.unknown(source, m)?,
                    ResolvedInvocationTarget::ProtocolBound(_)
                    | ResolvedInvocationTarget::TopologyBound(_) => (),
                },
                ResolvedOperationalExprNode::RecursiveMemberInvocation {
                    scc,
                    target_member,
                    ..
                } => {
                    let owner = self.recursive_target(*scc, *target_member, map, m)?;
                    let target = self.requirement_callable(owner, &g, m)?;
                    g.seed(source, target, m)?;
                    g.edge(source, target, false, m)?;
                }
                ResolvedOperationalExprNode::Control { equation, .. } => {
                    g.edge(source, lookup(&controls, *equation, m)?, true, m)?
                }
            }
        }
        for manifest in snapshot.control_dependencies.iter() {
            m.read::<CurrentControlManifest>()?;
            let input = lookup(&inputs, manifest.equation(), m)?;
            match manifest {
                CurrentControlManifest::Iterate(v) => {
                    g.edge(input, lookup(&expressions, v.step_expression, m)?, true, m)?
                }
                CurrentControlManifest::Traversal(v) => match &v.disposition {
                    CurrentTraversalDisposition::MaximalUnknown => g.unknown(input, m)?,
                    CurrentTraversalDisposition::OpenExplicit { .. } => (),
                    CurrentTraversalDisposition::Closed(arms) => {
                        for arm in arms.iter() {
                            m.read::<crate::compiler::effect_preparation::effect_control::ResolvedTraversalCandidateArm>()?;
                            let owner = map.owner(arm.canonical_definition.canonical_bytes(), m)?;
                            let target = self.requirement_callable(owner, &g, m)?;
                            match &arm.target {
                                ResolvedTraversalSymbolicTarget::RecursiveMember {
                                    target_scc,
                                    target_member,
                                    ..
                                } => {
                                    let recursive =
                                        self.recursive_target(*target_scc, *target_member, map, m)?;
                                    if !source_bytes_equal(m, owner, recursive)? {
                                        return Err(c::Error::DifferentUniverse(
                                            "V4 requirement callback member",
                                        ));
                                    }
                                    g.seed(input, target, m)?;
                                    g.edge(input, target, false, m)?;
                                }
                                ResolvedTraversalSymbolicTarget::ExternalDefinition {
                                    target: identity,
                                    ..
                                } => {
                                    let expected_owner =
                                        map.owner(identity.canonical_bytes(), m)?;
                                    if !source_bytes_equal(m, owner, expected_owner)? {
                                        return Err(c::Error::DifferentUniverse(
                                            "V4 requirement callback definition",
                                        ));
                                    }
                                    g.edge(input, target, true, m)?;
                                }
                            }
                        }
                    }
                },
            }
        }
        let native = g.solve(true, m)?;
        let closed = g.solve(false, m)?;
        for (id, summary) in snapshot.definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            let source = lookup(&definitions, *id, m)?;
            let actual = self.read_callable_requirements(
                &summary.projection_completeness,
                &g,
                &controls,
                map,
                m,
            )?;
            g.require(&native[source], &actual, m)?;
            // Production endpoint refinement admits no witness-based pruning.
            // Still validate the retained refined metadata explicitly: equality
            // with a derived closure would hide a native producer omission.
            let mut found = false;
            for refined in self
                .completed
                .ea4a
                .ea3e
                .propagation
                .refined
                .definitions
                .iter()
            {
                m.read::<crate::compiler::effect_resolution::effect_endpoint::propagation::RefinedDefinitionProjection>()?;
                m.charge(
                    c::Resource::ComparedBytes,
                    2 * size_of::<crate::pcg::ids::DefId>(),
                )?;
                if refined.definition != summary.definition {
                    continue;
                }
                if found {
                    return Err(c::Error::Duplicate("V4 requirement refined definition"));
                }
                found = true;
                let retained =
                    self.read_callable_requirements(&refined.completeness, &g, &controls, map, m)?;
                g.require(&native[source], &retained, m)?;
                g.emit(source, &retained, true, out, m)?;
            }
            if !found {
                return Err(c::Error::Missing("V4 requirement refined definition"));
            }
            g.emit(source, &closed[source], false, out, m)?;
            g.emit_completeness(source, &closed[source], out, m)?;
        }
        if !controls.is_empty() {
            let crate::compiler::effect_resolution::Ea3dResolvedAuthority::ControlBearing(ready) =
                &self.completed.ea4a.ea3e.propagation.base.source.authority
            else {
                return Err(c::Error::Missing("V4 requirement control authority"));
            };
            for &(equation, source) in &controls {
                m.read::<(ResolvedControlEquationId, usize)>()?;
                m.read::<usize>()?;
                let count = ready.control.control_count();
                m.charge(c::Resource::Lookups, count)?;
                m.charge(
                    c::Resource::SourceBytes,
                    count
                        .checked_mul(ready.control.comparison_projection_entry_bytes())
                        .ok_or(c::Error::Overflow)?,
                )?;
                m.charge(
                    c::Resource::ComparedBytes,
                    count
                        .checked_mul(2 * size_of::<ResolvedControlEquationId>())
                        .ok_or(c::Error::Overflow)?,
                )?;
                let (_, retained) = ready
                    .control
                    .current_summary_borrowed(equation)
                    .map_err(|_| c::Error::Missing("V4 native control requirements"))?;
                let mut actual = self.read_control_requirements(retained, &g, &controls, map, m)?;
                // Private filled projections carry just the input population.
                // current_projection adds its own equation only at the boundary.
                let input = lookup(&inputs, equation, m)?;
                g.require(&native[input], &actual, m)?;
                actual.insert(source, m)?;
                g.require(&native[source], &actual, m)?;
                let vertex = self.control_vertex(equation, m)?;
                m.read::<CompletedProjectionCompleteness>()?;
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<bool>())?;
                if !matches!(vertex.completeness,
                    CompletedProjectionCompleteness::ComponentBacked { contains_conservative_unknown }
                    if contains_conservative_unknown == actual.unknown)
                {
                    return Err(c::Error::DifferentUniverse(
                        "V4 completed native control completeness",
                    ));
                }
                g.emit(source, &actual, true, out, m)?;
                g.emit(source, &closed[source], false, out, m)?;
                g.emit_completeness(source, &closed[source], out, m)?;
            }
        }
        Ok(())
    }
}
