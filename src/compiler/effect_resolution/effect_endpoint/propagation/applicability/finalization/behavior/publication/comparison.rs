//! Borrowed migration view of actual V4 final-owner failure membership.
use super::*;
use crate::compiler::effect_resolution::operational_comparison as c;

mod full_v4;

impl c::Source for EffectAuditedMonoCatProgram {
    fn historical_topology<'a>(&'a self, m: &mut c::Meter) -> c::Result<&'a [u8]> {
        m.read::<Box<[u8]>>()?;
        Ok(&self
            .completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .source_topology_bytes)
    }
    fn definition_count(&self, m: &mut c::Meter) -> c::Result<usize> {
        m.read::<usize>()?;
        Ok(self
            .completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .definition_summaries
            .len())
    }
    fn definition<'a>(&'a self, i: usize, m: &mut c::Meter) -> c::Result<c::Definition<'a>> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<crate::compiler::effect_resolution::DefinitionOperationalSummary>()?;
        let (_, d) = self
            .completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .definition_summaries
            .get(i)
            .ok_or(c::Error::Missing("V4 definition"))?;
        Ok(c::Definition {
            historical: d.identity.canonical_bytes(),
            stable_owner: None,
        })
    }
    fn vertex_count(&self, m: &mut c::Meter) -> c::Result<usize> {
        m.read::<usize>()?;
        Ok(self.completed.graph.vertices.len())
    }
    fn vertex<'a>(&'a self, i: usize, m: &mut c::Meter) -> c::Result<c::Vertex<'a>> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<BehaviorVertex>()?;
        let v = self
            .completed
            .graph
            .vertices
            .get(i)
            .ok_or(c::Error::Missing("V4 vertex"))?;
        let (definition, path, role) = match &v.coordinate.kind {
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
        Ok(c::Vertex {
            definition,
            path,
            role,
            cases: c::Cases::V4(&v.may_failure.known_cases),
            unknown: v.may_failure.contains_unknown,
        })
    }
}
