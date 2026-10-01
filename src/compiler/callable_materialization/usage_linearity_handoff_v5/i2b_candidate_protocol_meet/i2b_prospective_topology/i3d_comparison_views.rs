//! Fixture-ingress correspondence plus borrowed finalized V5 operands.
//! The V5 owner deliberately contains no V4 topology. The bridge belongs to
//! the controlled same-raw-input harness, never to a V5 semantic identity.
use super::*;
use crate::compiler::effect_resolution::operational_comparison as c;
use crate::pcg::ids::DefId;

pub(super) struct ComparisonBridge {
    pub(super) topology: Vec<u8>,
    pub(super) definitions: Vec<(DefId, Vec<u8>)>,
}
pub(super) struct V5View<'a> {
    owner: &'a Finalized,
    bridge: &'a ComparisonBridge,
}
impl<'a> V5View<'a> {
    pub(super) fn new(owner: &'a Finalized, bridge: &'a ComparisonBridge) -> Self {
        Self { owner, bridge }
    }
    fn historical(&self, definition: DefId, m: &mut c::Meter) -> c::Result<&'a [u8]> {
        let mut found = None;
        for (local, bytes) in &self.bridge.definitions {
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<(DefId, Vec<u8>)>()?;
            if *local == definition {
                if found.replace(bytes.as_slice()).is_some() {
                    return Err(c::Error::Duplicate("ingress definition"));
                }
            }
        }
        found.ok_or(c::Error::Missing("ingress definition"))
    }
}
impl c::Source for V5View<'_> {
    fn historical_topology<'a>(&'a self, m: &mut c::Meter) -> c::Result<&'a [u8]> {
        m.read::<Vec<u8>>()?;
        Ok(&self.bridge.topology)
    }
    fn definition_count(&self, m: &mut c::Meter) -> c::Result<usize> {
        m.read::<usize>()?;
        Ok(self
            .owner
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .definitions
            .len())
    }
    fn definition<'a>(&'a self, i: usize, m: &mut c::Meter) -> c::Result<c::Definition<'a>> {
        let ea2 = &self
            .owner
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Definition>()?;
        let d = ea2
            .definitions
            .get(i)
            .ok_or(c::Error::Missing("V5 definition"))?;
        // Check the retained typed association, not an assumed table ordinal.
        let owners = &ea2
            .preparation
            .inputs
            .predecessor
            .candidate
            .callable_source
            .core
            .predecessor
            .shadow
            .owners;
        m.charge(c::Resource::Lookups, owners.len())?;
        m.charge(
            c::Resource::SourceBytes,
            owners
                .len()
                .checked_mul(std::mem::size_of::<DefId>())
                .ok_or(c::Error::Overflow)?,
        )?;
        let owner = owners
            .get(&d.definition)
            .ok_or(c::Error::Missing("V5 retained owner association"))?;
        if !m.bytes_equal(owner.canonical_bytes(), &d.owner)? {
            return Err(c::Error::DifferentUniverse("V5 retained owner association"));
        }
        Ok(c::Definition {
            historical: self.historical(d.definition, m)?,
            stable_owner: Some(&d.owner),
        })
    }
    fn vertex_count(&self, m: &mut c::Meter) -> c::Result<usize> {
        m.read::<usize>()?;
        Ok(kernel::Source::vertex_count(
            &self.owner.predecessor.projection,
        ))
    }
    fn vertex<'a>(&'a self, i: usize, m: &mut c::Meter) -> c::Result<c::Vertex<'a>> {
        let p = &self.owner.predecessor.projection;
        let (d, r, kind, cases, unknown) = p.comparison_vertex(i, m)?;
        let definition = self.definition(d, m)?;
        let endpoint = &self.owner.predecessor.predecessor.predecessor;
        let ea2 = &endpoint.predecessor.predecessor;
        m.charge(c::Resource::Lookups, 2)?;
        m.read::<Record>()?;
        let row = ea2
            .definitions
            .get(d)
            .and_then(|d| d.records.get(r))
            .ok_or(c::Error::Missing("V5 vertex row"))?;
        let (path, role) = match kind {
            kernel::VertexKind::Callable => (&[][..], 0),
            kernel::VertexKind::Control => {
                m.charge(c::Resource::Lookups, 2)?;
                m.read::<Row>()?;
                let resolved = endpoint
                    .predecessor
                    .product
                    .definitions
                    .get(d)
                    .and_then(|d| d.as_ref())
                    .and_then(|d| d.rows.get(r))
                    .and_then(|r| r.as_ref())
                    .ok_or(c::Error::Missing("V5 control row"))?;
                let kind = resolved
                    .control
                    .as_ref()
                    .ok_or(c::Error::Missing("V5 control equation"))?
                    .kind();
                (
                    row.path.as_ref(),
                    match kind {
                        control::Kind::OptionMap => 1,
                        control::Kind::VectorMap => 2,
                        control::Kind::Iterate => 3,
                    },
                )
            }
        };
        Ok(c::Vertex {
            definition: definition.historical,
            path,
            role,
            cases: c::Cases::V5(cases),
            unknown,
        })
    }
}

#[path = "full_v5.rs"]
mod full_v5;
