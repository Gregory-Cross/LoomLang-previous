//! Checked normalization of retained V4 completed edges and SCC dependency.
//! Install as comparison/full_v4/dependencies_v4.rs.
use super::*;
use std::mem::size_of;

fn raw_path_equal(raw: &[u8], count: usize, path: &[u16], m: &mut c::Meter) -> c::Result<bool> {
    m.read::<usize>()?;
    if count != path.len() {
        return Ok(false);
    }
    let expected = count.checked_mul(2).ok_or(c::Error::Overflow)?;
    if raw.len() != expected {
        return Err(c::Error::Missing("V4 occurrence path bytes"));
    }
    m.charge(
        c::Resource::ComparedBytes,
        expected.checked_mul(2).ok_or(c::Error::Overflow)?,
    )?;
    for (bytes, &part) in raw.chunks_exact(2).zip(path.iter()) {
        if bytes != part.to_le_bytes().as_slice() {
            return Ok(false);
        }
    }
    Ok(true)
}

impl EffectAuditedMonoCatProgram {
    fn is_open_traversal_edge(
        &self,
        edge: &CompletedSemanticEdge,
        occurrence_owner: &[u8],
        path_count: usize,
        path_bytes: &[u8],
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let SemanticEdgeTarget::OpenProtocol {
            protocol,
            disposition,
        } = &edge.target
        else {
            return Ok(false);
        };
        let mut source_equation = None;
        for vertex in self.completed.graph.vertices.iter() {
            m.read::<BehaviorVertex>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if !m.bytes_equal(
                &vertex.coordinate.canonical_bytes,
                &edge.source.canonical_bytes,
            )? {
                continue;
            }
            if let BehaviorLocalAnchor::Control(equation) = vertex.local {
                if source_equation.is_some() {
                    return Err(c::Error::Duplicate("V4 open edge control source"));
                }
                source_equation = Some(equation);
            }
        }
        let Some(source_equation) = source_equation else {
            return Ok(false);
        };
        let mut found = false;
        for manifest in self.full_snapshot().control_dependencies.iter() {
            m.read::<CurrentControlManifest>()?;
            let CurrentControlManifest::Traversal(traversal) = manifest else {
                continue;
            };
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<
                    crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId,
                >(),
            )?;
            if traversal.context.equation != source_equation {
                continue;
            }
            let matching_disposition = matches!(
                (&traversal.disposition, disposition),
                (
                    CurrentTraversalDisposition::OpenExplicit { .. },
                    OpenProtocolDisposition::OpenExplicit
                ) | (
                    CurrentTraversalDisposition::MaximalUnknown,
                    OpenProtocolDisposition::MaximalUnknown
                )
            );
            if !matching_disposition {
                continue;
            }
            if !m.bytes_equal(
                traversal.context.protocol.canonical().canonical_bytes(),
                protocol.canonical_bytes(),
            )? {
                continue;
            }
            let callback_bytes = traversal
                .context
                .callback_component_path
                .len()
                .checked_add(edge.callback_component_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::ComparedBytes, callback_bytes)?;
            if traversal.context.callback_component_path.as_ref()
                != edge.callback_component_path.as_ref()
            {
                continue;
            }
            let owner =
                self.mapped_definition(traversal.context.occurrence.owner_definition, map, m)?;
            if !m.bytes_equal(owner, occurrence_owner)? {
                continue;
            }
            if !raw_path_equal(
                path_bytes,
                path_count,
                &traversal.context.occurrence.structural_path,
                m,
            )? {
                continue;
            }
            if found {
                return Err(c::Error::Duplicate("V4 open traversal manifest edge"));
            }
            found = true;
        }
        Ok(found)
    }

    pub(super) fn emit_completed_edges(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<usize>()?;
        for edge in self.completed.graph.semantic_edges.iter() {
            m.read::<CompletedSemanticEdge>()?;
            self.check_completed_vertex(&edge.source, m)?;
            let (source_coordinate, source_owner) =
                self.completed_coordinate(&edge.source, map, m)?;
            let mut cursor = f::Cursor::new(&edge.occurrence_bytes);
            let historical_owner = cursor.framed(m)?;
            let occurrence_owner = map.owner(historical_owner, m)?;
            if !m.bytes_equal(occurrence_owner, source_owner)? {
                return Err(c::Error::DifferentUniverse(
                    "V4 completed edge occurrence owner",
                ));
            }
            let (path_count, path_bytes) = cursor.path(m)?;
            let mut key = f::Encoder::new();
            key.tag(1, m)?;
            key.bytes(source_coordinate.as_slice(), m)?;
            m.read::<CompletedOperationalEdgeKind>()?;
            key.tag(edge.kind.tag(), m)?;
            key.bytes(occurrence_owner, m)?;
            key.count(path_count, m)?;
            key.raw(path_bytes, m)?;
            key.path(&edge.callback_component_path, m)?;
            let invocation = match edge.kind {
                CompletedOperationalEdgeKind::DirectStaticCall
                | CompletedOperationalEdgeKind::RecursiveCurrentCall
                | CompletedOperationalEdgeKind::ClosedIndirectCandidateArm
                | CompletedOperationalEdgeKind::IterateStepRelation => true,
                CompletedOperationalEdgeKind::OpenExplicitProtocolTerminal
                | CompletedOperationalEdgeKind::MaximalUnknownProtocolTerminal => !self
                    .is_open_traversal_edge(
                        edge,
                        occurrence_owner,
                        path_count,
                        path_bytes,
                        map,
                        m,
                    )?,
                CompletedOperationalEdgeKind::DefinitionToControlOccurrence
                | CompletedOperationalEdgeKind::OptionMapCallbackCandidate
                | CompletedOperationalEdgeKind::VectorMapCallbackCandidate
                | CompletedOperationalEdgeKind::IterateRecurrenceBackedge
                | CompletedOperationalEdgeKind::NestedControlRelation
                | CompletedOperationalEdgeKind::CallableMemberRequirement
                | CompletedOperationalEdgeKind::ControlEquationRequirement => false,
            };
            if invocation {
                let flag = cursor.byte(m)?;
                let encoded_arm = match flag {
                    0 => None,
                    1 => Some(cursor.u32(m)?),
                    _ => return Err(c::Error::Missing("V4 invocation arm flag")),
                };
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<Option<u32>>())?;
                if encoded_arm != edge.candidate_arm {
                    return Err(c::Error::DifferentUniverse("V4 invocation arm"));
                }
                if edge.kind == CompletedOperationalEdgeKind::ClosedIndirectCandidateArm
                    && encoded_arm.is_none()
                {
                    return Err(c::Error::Missing("V4 candidate arm"));
                }
            } else {
                m.read::<usize>()?;
                if !cursor.empty() {
                    return Err(c::Error::Missing("V4 operational occurrence tail"));
                }
                if matches!(
                    edge.kind,
                    CompletedOperationalEdgeKind::OptionMapCallbackCandidate
                        | CompletedOperationalEdgeKind::VectorMapCallbackCandidate
                ) && edge.candidate_arm.is_none()
                {
                    return Err(c::Error::Missing("V4 traversal candidate arm"));
                }
            }
            cursor.end(m)?;
            match &edge.target {
                SemanticEdgeTarget::Vertex(target) => {
                    self.check_completed_vertex(target, m)?;
                    let (target_coordinate, _) = self.completed_coordinate(target, map, m)?;
                    key.tag(1, m)?;
                    key.bytes(target_coordinate.as_slice(), m)?;
                }
                SemanticEdgeTarget::OpenProtocol { protocol, .. } => {
                    key.tag(2, m)?;
                    key.bytes(protocol.canonical_bytes(), m)?;
                    out.gap(
                        f::Channel::Dependencies,
                        "V4 open completed edge outside selected V5 profile",
                        f::coordinate(source_owner, &[], 4, m)?,
                        m,
                    )?;
                }
            }
            key.bool(edge.candidate_arm.is_some(), m)?;
            out.add(f::Channel::Dependencies, key, f::Encoder::new(), m)?;
        }
        Ok(())
    }
    fn completed_coordinate<'a>(
        &self,
        coordinate: &CompletedBehaviorCoordinate,
        map: &f::Correspondence<'a>,
        m: &mut c::Meter,
    ) -> c::Result<(f::Encoder, &'a [u8])> {
        m.read::<CompletedBehaviorCoordinate>()?;
        let (historical, path, role) = match &coordinate.kind {
            CompletedBehaviorCoordinateKind::CallableDefinition {
                canonical_definition,
            } => (canonical_definition.canonical_bytes(), &[][..], 0),
            CompletedBehaviorCoordinateKind::ControlEquation {
                canonical_owner,
                structural_path,
                kind,
                ..
            } => (
                canonical_owner.canonical_bytes(),
                structural_path.as_ref(),
                match kind {
                    ResolvedControlKind::OptionMap => 1,
                    ResolvedControlKind::VectorMap => 2,
                    ResolvedControlKind::Iterate => 3,
                },
            ),
        };
        let owner = map.owner(historical, m)?;
        Ok((f::coordinate(owner, path, role, m)?, owner))
    }

    fn check_completed_vertex(
        &self,
        coordinate: &CompletedBehaviorCoordinate,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut found = false;
        m.read::<usize>()?;
        for vertex in self.completed.graph.vertices.iter() {
            m.read::<BehaviorVertex>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if !m.bytes_equal(
                &vertex.coordinate.canonical_bytes,
                &coordinate.canonical_bytes,
            )? {
                continue;
            }
            // The outer canonical bytes do not pay for PartialEq's nested
            // owner, path and context comparisons. Visit each typed operand.
            m.charge(c::Resource::ComparedBytes, 2)?;
            match (&vertex.coordinate.kind, &coordinate.kind) {
                (
                    CompletedBehaviorCoordinateKind::CallableDefinition {
                        canonical_definition: a,
                    },
                    CompletedBehaviorCoordinateKind::CallableDefinition {
                        canonical_definition: b,
                    },
                ) => {
                    if !m.bytes_equal(a.canonical_bytes(), b.canonical_bytes())? {
                        return Err(c::Error::DifferentUniverse(
                            "V4 completed callable coordinate",
                        ));
                    }
                }
                (
                    CompletedBehaviorCoordinateKind::ControlEquation {
                        canonical_owner: a_owner,
                        structural_path: a_path,
                        kind: a_kind,
                        context_bytes: a_context,
                    },
                    CompletedBehaviorCoordinateKind::ControlEquation {
                        canonical_owner: b_owner,
                        structural_path: b_path,
                        kind: b_kind,
                        context_bytes: b_context,
                    },
                ) => {
                    if !m.bytes_equal(a_owner.canonical_bytes(), b_owner.canonical_bytes())? {
                        return Err(c::Error::DifferentUniverse("V4 completed control owner"));
                    }
                    m.charge(
                        c::Resource::ComparedBytes,
                        a_path
                            .len()
                            .checked_add(b_path.len())
                            .and_then(|n| n.checked_mul(size_of::<u16>()))
                            .ok_or(c::Error::Overflow)?,
                    )?;
                    if a_path != b_path {
                        return Err(c::Error::DifferentUniverse("V4 completed control path"));
                    }
                    m.charge(
                        c::Resource::ComparedBytes,
                        2 * size_of::<ResolvedControlKind>(),
                    )?;
                    if a_kind != b_kind {
                        return Err(c::Error::DifferentUniverse("V4 completed control kind"));
                    }
                    if !m.bytes_equal(a_context, b_context)? {
                        return Err(c::Error::DifferentUniverse("V4 completed control context"));
                    }
                }
                _ => return Err(c::Error::DifferentUniverse("V4 completed edge vertex kind")),
            }
            if found {
                return Err(c::Error::Duplicate("V4 completed vertex coordinate"));
            }
            found = true;
        }
        if found {
            Ok(())
        } else {
            Err(c::Error::Missing("V4 completed edge vertex"))
        }
    }

    fn topology_scc_key(
        &self,
        id: crate::compiler::effect_scc::OperationalSccId,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<f::Encoder> {
        let mut found = None;
        m.read::<usize>()?;
        for (candidate, record) in self.full_snapshot().scc_records.iter() {
            m.read::<CanonicalOperationalSccRecord>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<crate::compiler::effect_scc::OperationalSccId>(),
            )?;
            if *candidate == id {
                if found.is_some() {
                    return Err(c::Error::Duplicate("V4 topology SCC id"));
                }
                found = Some(record);
            }
        }
        let members = self.mapped_scc_members(
            found.ok_or(c::Error::Missing("V4 topology SCC dependency"))?,
            map,
            m,
        )?;
        let mut key = f::Encoder::new();
        key.tag(1, m)?;
        key.count(members.len(), m)?;
        for owner in members {
            key.bytes(owner, m)?;
        }
        Ok(key)
    }

    pub(super) fn emit_condensation_dependencies(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<usize>()?;
        for dependency in self.full_snapshot().scc_condensation_dependencies.iter() {
            m.read::<crate::compiler::effect_scc::CanonicalCondensationDependency>()?;
            let source = self.topology_scc_key(dependency.dependent, map, m)?;
            let target = self.topology_scc_key(dependency.dependency, map, m)?;
            let mut key = f::Encoder::new();
            key.tag(3, m)?;
            key.bytes(source.as_slice(), m)?;
            key.bytes(target.as_slice(), m)?;
            out.add(f::Channel::Dependencies, key, f::Encoder::new(), m)?;
        }
        Ok(())
    }
}
