//! Private V5 EA-4-B source projection over the retained typed EA-3E endpoint.

use super::*;
use kernel::{
    Completeness, Edge, EdgeKind, EdgeTarget, EncodingProfile, MayFailure, Source, Vertex,
    VertexKind,
};

const COORDINATE: &[u8] = b"loom.effect-audit.ea4-b.behavior-coordinate";
const OUTCOME: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_EA4B_ENDPOINT_OUTCOME\0V1";
const SUMMARY: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_EA4B_REFINED_SUMMARY\0V1";
const PROFILE: EncodingProfile<'static> = EncodingProfile {
    version: 2,
    schema_parts: [
        b"ea4b.completed-component.v1",
        b"ea4b.behavior-only-coordinate.v2",
        b"ea4b.completed-member.v1",
        b"ea4b.completed-reference.v1",
        b"LOOM\0EFFECT_AUDIT\0V5_EA4B_REFINED_SUMMARY\0V1\0loom.operational-summary.v1\0closed-requirement-slice.v1",
        b"", // replaced with the complete retained endpoint profile below
        b"ea4b.may-failure.v1",
        b"ea4b.direct-manifest.v1",
        b"ea4b.edge-kind.v1",
    ],
};

struct ProjectedVertex {
    kind: VertexKind,
    // These indexes are routing data only; neither enters a canonical record.
    definition_index: usize,
    row_index: usize,
    coordinate: Owned<u8>,
    definition: Option<Owned<u8>>,
    refined_summary: Owned<u8>,
    endpoint_outcome: Owned<u8>,
    completeness: Completeness,
    retained_cases: Owned<u8>,
    retained_unknown: bool,
    reconstructed_cases: Owned<u8>,
    reconstructed_unknown: bool,
}

enum ProjectedTarget {
    Vertex(usize),
    Open {
        protocol: Owned<u8>,
        disposition: u8,
    },
}
struct ProjectedEdge {
    source: usize,
    target: ProjectedTarget,
    kind: EdgeKind,
    occurrence: Owned<u8>,
    arm: Option<u32>,
    callback_path: Owned<u16>,
    order_key: Owned<u8>,
}

pub(super) struct Projection {
    endpoint_schema: Owned<u8>,
    vertices: Owned<ProjectedVertex>,
    edges: Owned<ProjectedEdge>,
}
impl Projection {
    /// C reads the real projection record before following its definition bytes.
    pub(super) fn definition_identity(&self, scope: &Scope, index: usize) -> Result<&[u8]> {
        read::<ProjectedVertex>(scope)?;
        let vertex = self
            .vertices
            .get(index)
            .ok_or(Error::Malformed("EA-4-C foreign source vertex"))?;
        if vertex.kind != VertexKind::Callable {
            return Err(Error::Malformed("EA-4-C noncallable binding"));
        }
        vertex
            .definition
            .as_ref()
            .map(|bytes| bytes.as_ref())
            .ok_or(Error::Malformed("EA-4-C missing definition"))
    }
}
impl Source for Projection {
    fn profile(&self) -> EncodingProfile<'_> {
        EncodingProfile {
            version: PROFILE.version,
            schema_parts: [
                PROFILE.schema_parts[0],
                PROFILE.schema_parts[1],
                PROFILE.schema_parts[2],
                PROFILE.schema_parts[3],
                PROFILE.schema_parts[4],
                &self.endpoint_schema,
                PROFILE.schema_parts[6],
                PROFILE.schema_parts[7],
                PROFILE.schema_parts[8],
            ],
        }
    }
    fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
    fn vertex(&self, i: usize) -> Vertex<'_> {
        let v = &self.vertices[i];
        Vertex {
            kind: v.kind,
            coordinate: &v.coordinate,
            definition: v.definition.as_ref().map(|x| x.as_ref()),
            refined_summary: &v.refined_summary,
            endpoint_outcome: &v.endpoint_outcome,
            completeness: v.completeness,
            may_failure: MayFailure {
                known_cases: &v.retained_cases,
                contains_unknown: v.retained_unknown,
            },
        }
    }
    fn edge_count(&self) -> usize {
        self.edges.len()
    }
    fn edge(&self, i: usize) -> Edge<'_> {
        let e = &self.edges[i];
        Edge {
            source: e.source,
            target: match &e.target {
                ProjectedTarget::Vertex(v) => EdgeTarget::Vertex(*v),
                ProjectedTarget::Open {
                    protocol,
                    disposition,
                } => EdgeTarget::OpenProtocol {
                    canonical_protocol: protocol,
                    disposition: *disposition,
                },
            },
            kind: e.kind,
            occurrence: &e.occurrence,
            candidate_arm: e.arm,
            callback_path: &e.callback_path,
        }
    }
    fn reconstruct_may_failure(&self, i: usize) -> MayFailure<'_> {
        let v = &self.vertices[i];
        MayFailure {
            known_cases: &v.reconstructed_cases,
            contains_unknown: v.reconstructed_unknown,
        }
    }
}

fn copy_bytes(s: &Scope, source: &[u8]) -> Result<Owned<u8>> {
    let mut out = Owned::with_capacity(s, source.len())?;
    out.append(source)?;
    Ok(out)
}
fn failure_cases(s: &Scope, bits: u8) -> Result<Owned<u8>> {
    if bits & !0x0f != 0 {
        return Err(Error::Malformed("EA-4-B may-failure bits"));
    }
    let mut out = Owned::with_capacity(s, 4)?;
    for (bit, tag) in [(1, 1), (2, 2), (4, 3), (8, 4)] {
        s.charge(COMPARE, 1)?;
        if bits & bit != 0 {
            out.append(&[tag])?;
        }
    }
    Ok(out)
}
fn completeness(value: &Value) -> Completeness {
    if value.entries.is_empty() && value.controls.is_empty() {
        if value.unknown {
            Completeness::ConservativeUnknown
        } else {
            Completeness::ExactAcyclic
        }
    } else {
        Completeness::ComponentBacked {
            unknown: value.unknown,
        }
    }
}
fn callable_coordinate(s: &Scope, owner: &[u8]) -> Result<Owned<u8>> {
    records::identity(s, COORDINATE, |out| {
        out.u16(2)?;
        out.u8(1)?;
        out.framed(owner)
    })
    .map(|i| i.bytes)
}
fn summary_bytes(s: &Scope, value: &Value) -> Result<Owned<u8>> {
    let summary = value.encode(s)?;
    v1(s, SUMMARY, |out| out.framed(&summary)).map(|i| i.bytes)
}
fn definition_outcomes(s: &Scope, def: &Definition, view: &DefinitionView) -> Result<Owned<u8>> {
    if def.records.len() != view.rows.len() {
        return Err(Error::Malformed("EA-4-B row population"));
    }
    v1(s, OUTCOME, |out| {
        out.len_field(def.records.len())?;
        for (record, row) in def.records.iter().zip(view.rows.iter()) {
            read::<Record>(s)?;
            out.len_field(record.path.len())?;
            for edge in record.path.iter() {
                read::<u16>(s)?;
                out.u16(*edge)?;
            }
            out.u8(u8::from(row.fact.may_execute))?;
            out.u8(u8::from(row.fact.may_continue))?;
            out.len_field(row.outcomes.len())?;
            for outcome in row.outcomes.iter() {
                read::<Outcome>(s)?;
                out.u8(outcome.tag)?;
                out.u8(u8::from(outcome.fact.may_execute))?;
                out.u8(u8::from(outcome.fact.may_continue))?;
                out.u8(u8::from(outcome.normal))?;
            }
        }
        Ok(())
    })
    .map(|i| i.bytes)
}

fn path_prefix(s: &Scope, prefix: &[u16], path: &[u16]) -> Result<bool> {
    if prefix.len() > path.len() {
        return Ok(false);
    }
    s.charge(
        COMPARE,
        prefix
            .len()
            .checked_mul(2 * size_of::<u16>())
            .ok_or(Error::Overflow)?,
    )?;
    Ok(prefix == &path[..prefix.len()])
}
fn control_outcomes(
    s: &Scope,
    def: &Definition,
    view: &DefinitionView,
    path: &[u16],
) -> Result<Owned<u8>> {
    let mut count = 0usize;
    for record in def.records.iter() {
        read::<Record>(s)?;
        if path_prefix(s, path, &record.path)? {
            count = count.checked_add(1).ok_or(Error::Overflow)?;
        }
    }
    v1(s, OUTCOME, |out| {
        out.len_field(count)?;
        for (record, row) in def.records.iter().zip(view.rows.iter()) {
            read::<Record>(s)?;
            if !path_prefix(s, path, &record.path)? {
                continue;
            }
            out.len_field(record.path.len())?;
            for edge in record.path.iter() {
                read::<u16>(s)?;
                out.u16(*edge)?;
            }
            out.u8(u8::from(row.fact.may_execute))?;
            out.u8(u8::from(row.fact.may_continue))?;
            out.len_field(row.outcomes.len())?;
            for outcome in row.outcomes.iter() {
                read::<Outcome>(s)?;
                out.u8(outcome.tag)?;
                out.u8(u8::from(outcome.fact.may_execute))?;
                out.u8(u8::from(outcome.fact.may_continue))?;
                out.u8(u8::from(outcome.normal))?;
            }
        }
        Ok(())
    })
    .map(|i| i.bytes)
}
fn encode_u16s(s: &Scope, out: &mut Owned<u8>, path: &[u16]) -> Result<()> {
    out.len_field(path.len())?;
    for edge in path.iter() {
        read::<u16>(s)?;
        out.u16(*edge)?;
    }
    Ok(())
}
fn control_tag(kind: control::Kind) -> u8 {
    match kind {
        control::Kind::OptionMap => 1,
        control::Kind::VectorMap => 2,
        control::Kind::Iterate => 3,
    }
}
fn control_coordinate(
    s: &Scope,
    ea2: &StageResult,
    d: usize,
    r: usize,
    equation: &control::Equation,
) -> Result<Owned<u8>> {
    let def = &ea2.definitions[d];
    let row = &def.records[r];
    let mut context = Owned::new(s);
    context.u8(control_tag(equation.kind()))?;
    match equation {
        control::Equation::Option { .. } | control::Equation::Vector { .. } => {
            let input = ea2.preparation.inputs.query(s, def.definition, &row.path)?;
            let Binding::Call {
                behavior,
                authority: CallAuthority::ProtocolUse(relation),
            } = input.binding
            else {
                return Err(Error::Malformed("EA-4-B traversal protocol"));
            };
            let callback = behavior
                .callback_component_path
                .as_deref()
                .ok_or(Error::Malformed("EA-4-B callback path"))?;
            encode_u16s(s, &mut context, callback)?;
            context.framed(relation.semantic().canonical_bytes())?;
            context.u8(1)?;
        }
        control::Equation::Iterate {
            step,
            capture_count,
            capture_kind,
            components,
            result,
            state,
        } => {
            let step_record = def
                .records
                .get(*step)
                .ok_or(Error::Malformed("EA-4-B iterate step"))?;
            if !path_prefix(s, &row.path, &step_record.path)? {
                return Err(Error::Malformed("EA-4-B iterate path"));
            }
            encode_u16s(s, &mut context, &step_record.path)?;
            encode_u16s(s, &mut context, &step_record.path[row.path.len()..])?;
            context.u16(*capture_count)?;
            context.len_field(components.len().checked_add(2).ok_or(Error::Overflow)?)?;
            for id in components.iter().copied().chain([*result, *state]) {
                let bytes = semantic_object(s, ea2, id)?;
                context.framed(&bytes)?;
            }
            context.u8(match capture_kind {
                crate::compiler::semantic_signature::IterateCaptureKind::SourceProduct => 2,
                crate::compiler::semantic_signature::IterateCaptureKind::HiddenClosureEnvironment => 3,
            })?;
        }
    }
    records::identity(s, COORDINATE, |out| {
        out.u16(2)?;
        out.u8(2)?;
        out.framed(&def.owner)?;
        encode_u16s(s, out, &row.path)?;
        out.u8(control_tag(equation.kind()))?;
        out.framed(&context)
    })
    .map(|i| i.bytes)
}

fn semantic_object(
    s: &Scope,
    ea2: &StageResult,
    root: crate::pcg::ids::SemanticObjectId,
) -> Result<Owned<u8>> {
    use crate::pcg::callable_signature::SemanticObject;
    let module = ea2.preparation.inputs.predecessor.candidate.source.module();
    let protocols = &ea2
        .preparation
        .inputs
        .predecessor
        .candidate
        .callable_source
        .core
        .predecessor
        .shadow
        .semantic
        .protocols;
    let mut pending = Owned::new(s);
    let mut active = Owned::new(s);
    let mut encoded: Owned<(crate::pcg::ids::SemanticObjectId, Owned<u8>)> = Owned::new(s);
    pending.push((root, false))?;
    while let Some((id, expanded)) = pending.pop()? {
        s.charge(LOOKUP, encoded.len())?;
        if encoded.iter().any(|(old, _)| *old == id) {
            continue;
        }
        s.charge(LOOKUP, 1)?;
        read::<SemanticObject>(s)?;
        let object = module
            .callable_signatures
            .objects
            .get(id)
            .ok_or(Error::Malformed("EA-4-B semantic object"))?;
        if !expanded {
            s.charge(
                COMPARE,
                active
                    .len()
                    .checked_mul(size_of::<crate::pcg::ids::SemanticObjectId>())
                    .ok_or(Error::Overflow)?,
            )?;
            if active.iter().any(|old| *old == id) {
                return Err(Error::Malformed("EA-4-B cyclic semantic object"));
            }
            active.push(id)?;
            pending.push((id, true))?;
            if let SemanticObject::Product(fields) | SemanticObject::Sum(fields) = object {
                for child in fields.iter().rev() {
                    read::<crate::pcg::ids::SemanticObjectId>(s)?;
                    pending.push((*child, false))?;
                }
            }
            continue;
        }
        if active.pop()? != Some(id) {
            return Err(Error::Malformed("EA-4-B semantic stack"));
        }
        let mut out = Owned::new(s);
        match object {
            SemanticObject::Unit => out.u8(1)?,
            SemanticObject::I64 => out.u8(2)?,
            SemanticObject::Bool => out.u8(3)?,
            SemanticObject::Callable(local) => {
                out.u8(4)?;
                s.charge(
                    LOOKUP,
                    protocols.len().checked_add(1).ok_or(Error::Overflow)?,
                )?;
                let canonical = protocols
                    .get(local)
                    .ok_or(Error::Malformed("EA-4-B semantic protocol"))?;
                out.framed(canonical.canonical_bytes())?;
            }
            SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                out.u8(if matches!(object, SemanticObject::Product(_)) {
                    5
                } else {
                    6
                })?;
                out.len_field(fields.len())?;
                for child in fields.iter() {
                    s.charge(LOOKUP, encoded.len())?;
                    let bytes = encoded
                        .iter()
                        .find(|(old, _)| old == child)
                        .ok_or(Error::Malformed("EA-4-B missing semantic child"))?;
                    out.framed(&bytes.1)?;
                }
            }
        }
        encoded.push((id, out))?;
    }
    s.charge(LOOKUP, encoded.len())?;
    let bytes = encoded
        .iter()
        .find(|(id, _)| *id == root)
        .ok_or(Error::Malformed("EA-4-B semantic root"))?;
    copy_bytes(s, &bytes.1)
}

fn vertex_index(
    s: &Scope,
    vertices: &[ProjectedVertex],
    d: usize,
    r: Option<usize>,
) -> Result<usize> {
    for (i, v) in vertices.iter().enumerate() {
        read::<ProjectedVertex>(s)?;
        if v.definition_index == d
            && (r.is_none() && v.kind == VertexKind::Callable
                || r == Some(v.row_index) && v.kind == VertexKind::Control)
        {
            return Ok(i);
        }
    }
    Err(Error::Malformed("EA-4-B target vertex"))
}
fn source_vertex(
    s: &Scope,
    vertices: &[ProjectedVertex],
    ea2: &StageResult,
    d: usize,
    path: &[u16],
    strict: bool,
) -> Result<usize> {
    let mut selected = vertex_index(s, vertices, d, None)?;
    let mut longest = 0usize;
    for (i, vertex) in vertices.iter().enumerate() {
        read::<ProjectedVertex>(s)?;
        if vertex.definition_index != d || vertex.kind != VertexKind::Control {
            continue;
        }
        let prefix = &ea2.definitions[d].records[vertex.row_index].path;
        if strict && prefix.len() == path.len() {
            continue;
        }
        if path_prefix(s, prefix, path)? && prefix.len() >= longest {
            selected = i;
            longest = prefix.len();
        }
    }
    Ok(selected)
}
fn occurrence(
    s: &Scope,
    owner: &[u8],
    path: &[u16],
    kind: u8,
    role: u8,
    arm: Option<u32>,
) -> Result<Owned<u8>> {
    let mut out = Owned::new(s);
    out.framed(owner)?;
    encode_u16s(s, &mut out, path)?;
    out.u8(kind)?;
    out.u8(role)?;
    match arm {
        Some(n) => {
            out.u8(1)?;
            out.u32(n)?;
        }
        None => out.u8(0)?,
    }
    Ok(out)
}
fn path_copy(s: &Scope, path: &[u16]) -> Result<Owned<u16>> {
    let mut out = Owned::with_capacity(s, path.len())?;
    for edge in path.iter() {
        read::<u16>(s)?;
        out.push(*edge)?;
    }
    Ok(out)
}
fn add_edge(
    store: &mut Store,
    edges: &mut Owned<ProjectedEdge>,
    vertices: &[ProjectedVertex],
    source: usize,
    target: ProjectedTarget,
    kind: EdgeKind,
    occurrence: Owned<u8>,
    arm: Option<u32>,
    callback_path: Owned<u16>,
) -> Result<()> {
    let s = store.scope.clone();
    store.check_population(
        BResource::SemanticEdgeRecords,
        edges.len().checked_add(1).ok_or(Error::Overflow)?,
    )?;
    let mut key = Owned::new(&s);
    key.framed(&vertices[source].coordinate)?;
    key.u8(kind as u8)?;
    match &target {
        ProjectedTarget::Vertex(i) => {
            key.u8(1)?;
            key.framed(&vertices[*i].coordinate)?;
        }
        ProjectedTarget::Open {
            protocol,
            disposition,
        } => {
            key.u8(2)?;
            key.u8(*disposition)?;
            key.framed(protocol)?;
        }
    }
    key.framed(&occurrence)?;
    match arm {
        Some(n) => {
            key.u8(1)?;
            key.u32(n)?;
        }
        None => key.u8(0)?,
    }
    encode_u16s(&s, &mut key, &callback_path)?;
    edges.push(ProjectedEdge {
        source,
        target,
        kind,
        occurrence,
        arm,
        callback_path,
        order_key: key,
    })
}

// Value.entries and Value.controls are complete typed requirements, not
// permission to add transitive entries to a direct dependency manifest. Open
// each against the retained EA-3 layout and the actual direct source graph.
fn reaches(
    s: &Scope,
    edges: &[ProjectedEdge],
    count: usize,
    source: usize,
    target: usize,
) -> Result<bool> {
    let mut seen = Owned::with_capacity(s, count)?;
    for _ in 0..count {
        seen.append(&[0])?;
    }
    let mut pending = Owned::new(s);
    pending.push(source)?;
    while let Some(current) = pending.pop()? {
        s.charge(LOOKUP, 1)?;
        if current >= count {
            return Err(Error::Malformed("EA-4-B graph vertex"));
        }
        if seen[current] != 0 {
            continue;
        }
        s.charge(WRITE, 1)?;
        seen[current] = 1;
        if current == target {
            return Ok(true);
        }
        for edge in edges.iter() {
            read::<ProjectedEdge>(s)?;
            if edge.source != current {
                continue;
            }
            if let ProjectedTarget::Vertex(next) = &edge.target {
                pending.push(*next)?;
            }
        }
    }
    Ok(false)
}
fn check_requirements(
    s: &Scope,
    endpoint: &Endpoint,
    layout: &Layout,
    vertices: &[ProjectedVertex],
    edges: &[ProjectedEdge],
) -> Result<()> {
    let ea2 = &endpoint.predecessor.predecessor;
    for (d, def) in ea2.definitions.iter().enumerate() {
        for (r, record) in def.records.iter().enumerate() {
            read::<Record>(s)?;
            let source = source_vertex(s, vertices, ea2, d, &record.path, false)?;
            let value = &endpoint.overlay.definitions[d].rows[r].value;
            for entry in value.entries.iter() {
                read::<Entry>(s)?;
                let mut found = None;
                for (index, accepted) in layout.entries.iter().enumerate() {
                    read::<Entry>(s)?;
                    s.charge(COMPARE, 2 * size_of::<Entry>())?;
                    if accepted == entry && found.replace(index).is_some() {
                        return Err(Error::Malformed("EA-4-B ambiguous entry"));
                    }
                }
                let definition = found.ok_or(Error::Malformed("EA-4-B unresolved entry"))?;
                let target = vertex_index(s, vertices, definition, None)?;
                if !reaches(s, edges, vertices.len(), source, target)? {
                    return Err(Error::Malformed("EA-4-B unreachable entry"));
                }
            }
            for control in value.controls.iter() {
                read::<control::Coordinate>(s)?;
                let target = vertex_index(s, vertices, control.definition, Some(control.row))?;
                if !reaches(s, edges, vertices.len(), source, target)? {
                    return Err(Error::Malformed("EA-4-B unreachable control"));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn project(
    store: &mut Store,
    endpoint: &Endpoint,
    independent: bool,
) -> Result<Projection> {
    project_checked(store, endpoint, independent, &mut |_| Ok(()))
}
pub(super) fn project_checked(
    store: &mut Store,
    endpoint: &Endpoint,
    independent: bool,
    checkpoint: &mut impl FnMut(FailureStage) -> Result<()>,
) -> Result<Projection> {
    let s = store.scope.clone();
    let mut endpoint_schema = Owned::new(&s);
    endpoint_schema.framed(OUTCOME)?;
    endpoint_schema.framed(&endpoint.overlay.profile)?;
    let ea2 = &endpoint.predecessor.predecessor;
    let mut vertices = Owned::new(&s);
    let mut edges = Owned::new(&s);
    let mut control_count = 0usize;
    for (d, def) in ea2.definitions.iter().enumerate() {
        for r in 0..def.records.len() {
            read::<Record>(&s)?;
            if get_row(&endpoint.predecessor.product, d, r)?
                .control
                .is_some()
            {
                control_count = control_count.checked_add(1).ok_or(Error::Overflow)?;
            }
        }
    }
    store.check_population(
        BResource::BehaviorCoordinates,
        ea2.definitions
            .len()
            .checked_add(control_count)
            .ok_or(Error::Overflow)?,
    )?;
    store.check_population(BResource::CallableVertices, ea2.definitions.len())?;
    store.check_population(BResource::ControlVertices, control_count)?;
    if ea2.definitions.len() != endpoint.overlay.definitions.len() {
        return Err(Error::Malformed("EA-4-B definition population"));
    }
    for ordinal in 0..ea2.definitions.len() {
        let d = if independent {
            ea2.definitions.len() - 1 - ordinal
        } else {
            ordinal
        };
        let def = &ea2.definitions[d];
        let view = &endpoint.overlay.definitions[d];
        read::<Definition>(&s)?;
        if def.records.is_empty() || view.rows.len() != def.records.len() {
            return Err(Error::Malformed("EA-4-B definition rows"));
        }
        let value = &view.rows[0].value;
        vertices.push(ProjectedVertex {
            kind: VertexKind::Callable,
            definition_index: d,
            row_index: 0,
            coordinate: callable_coordinate(&s, &def.owner)?,
            definition: Some(copy_bytes(&s, &def.owner)?),
            refined_summary: summary_bytes(&s, value)?,
            endpoint_outcome: definition_outcomes(&s, def, view)?,
            completeness: completeness(value),
            retained_cases: failure_cases(&s, view.may_fail.bits)?,
            retained_unknown: view.may_fail.unknown,
            reconstructed_cases: Owned::new(&s),
            reconstructed_unknown: false,
        })?;
    }
    for ordinal in 0..ea2.definitions.len() {
        let d = if independent {
            ea2.definitions.len() - 1 - ordinal
        } else {
            ordinal
        };
        let def = &ea2.definitions[d];
        for offset in 0..def.records.len() {
            let r = if independent {
                def.records.len() - 1 - offset
            } else {
                offset
            };
            let record = &def.records[r];
            read::<Record>(&s)?;
            let Some(equation) = &get_row(&endpoint.predecessor.product, d, r)?.control else {
                continue;
            };
            let value = &endpoint.overlay.definitions[d].rows[r].value;
            vertices.push(ProjectedVertex {
                kind: VertexKind::Control,
                definition_index: d,
                row_index: r,
                coordinate: control_coordinate(&s, ea2, d, r, equation)?,
                definition: None,
                refined_summary: summary_bytes(&s, value)?,
                endpoint_outcome: control_outcomes(
                    &s,
                    def,
                    &endpoint.overlay.definitions[d],
                    &record.path,
                )?,
                completeness: completeness(value),
                retained_cases: Owned::new(&s),
                retained_unknown: false,
                reconstructed_cases: Owned::new(&s),
                reconstructed_unknown: false,
            })?;
        }
    }
    record_sort(&s, &mut vertices, |a, b| {
        s.compare(&a.coordinate, &b.coordinate)
    })?;
    for pair in vertices.windows(2) {
        if s.compare(&pair[0].coordinate, &pair[1].coordinate)? == Ordering::Equal {
            return Err(Error::Malformed("EA-4-B duplicate coordinate"));
        }
    }
    let layout = layout(&s, ea2)?;
    let mut census = Census::default();
    for ordinal in 0..ea2.definitions.len() {
        let d = if independent {
            ea2.definitions.len() - 1 - ordinal
        } else {
            ordinal
        };
        let def = &ea2.definitions[d];
        for offset in 0..def.records.len() {
            let r = if independent {
                def.records.len() - 1 - offset
            } else {
                offset
            };
            let record = &def.records[r];
            read::<Record>(&s)?;
            let retained = get_row(&endpoint.predecessor.product, d, r)?;
            if let Some(equation) = &retained.control {
                let target = vertex_index(&s, &vertices, d, Some(r))?;
                let source = source_vertex(&s, &vertices, ea2, d, &record.path, true)?;
                let kind = if vertices[source].kind == VertexKind::Control {
                    EdgeKind::NestedControlRelation
                } else {
                    EdgeKind::DefinitionToControlOccurrence
                };
                let at = occurrence(
                    &s,
                    &def.owner,
                    &record.path,
                    control_tag(equation.kind()),
                    0,
                    None,
                )?;
                add_edge(
                    store,
                    &mut edges,
                    &vertices,
                    source,
                    ProjectedTarget::Vertex(target),
                    kind,
                    at,
                    None,
                    Owned::new(&s),
                )?;
                if let control::Equation::Iterate { step, .. } = equation {
                    let step_path = &def.records[*step].path;
                    if !path_prefix(&s, &record.path, step_path)? {
                        return Err(Error::Malformed("EA-4-B recurrence path"));
                    }
                    let at = occurrence(
                        &s,
                        &def.owner,
                        &record.path,
                        control_tag(equation.kind()),
                        0,
                        None,
                    )?;
                    add_edge(
                        store,
                        &mut edges,
                        &vertices,
                        target,
                        ProjectedTarget::Vertex(target),
                        EdgeKind::IterateRecurrenceBackedge,
                        at,
                        None,
                        path_copy(&s, &step_path[record.path.len()..])?,
                    )?;
                }
            }
            let Symbolic::Call {
                occurrence: call_index,
                role,
            } = record.symbolic
            else {
                continue;
            };
            let witness = &ea2
                .preparation
                .inputs
                .predecessor
                .candidate
                .behavior_witness;
            read::<BehaviorCallOccurrenceV1>(&s)?;
            let call = witness
                .occurrences
                .get(call_index)
                .ok_or(Error::Malformed("EA-4-B call occurrence"))?;
            let fresh = targets(&s, ea2, &layout, d, record, independent, &mut census)?;
            s.charge(
                COMPARE,
                retained
                    .targets
                    .len()
                    .checked_add(fresh.len())
                    .and_then(|n| n.checked_mul(size_of::<Target>()))
                    .ok_or(Error::Overflow)?,
            )?;
            if retained.targets.as_ref() != fresh.as_ref() {
                return Err(Error::Malformed("EA-4-B stale targets"));
            }
            let source = source_vertex(&s, &vertices, ea2, d, &record.path, false)?;
            for target in retained.targets.iter().copied() {
                read::<Target>(&s)?;
                let (dest, kind, arm) = match target {
                    Target::Body {
                        definition,
                        recursive,
                        arm,
                        ..
                    } => {
                        let dest = vertex_index(&s, &vertices, definition, None)?;
                        let kind = match (&retained.control, vertices[source].kind, arm, recursive)
                        {
                            (Some(eq), _, _, _) if eq.kind() == control::Kind::OptionMap => {
                                EdgeKind::OptionMapCallbackCandidate
                            }
                            (Some(eq), _, _, _) if eq.kind() == control::Kind::VectorMap => {
                                EdgeKind::VectorMapCallbackCandidate
                            }
                            (_, VertexKind::Control, _, _) => EdgeKind::IterateStepRelation,
                            (_, _, _, true) => EdgeKind::RecursiveCurrentCall,
                            (_, _, Some(_), _) => EdgeKind::ClosedIndirectCandidateArm,
                            _ => EdgeKind::DirectStaticCall,
                        };
                        (ProjectedTarget::Vertex(dest), kind, arm)
                    }
                    // P never admits an Open source. An owning Open EA-4-B edge
                    // would require a separately accepted eligibility policy.
                    Target::Open { .. } => return Err(Error::Malformed("EA-4-B unadmitted Open")),
                };
                let role_tag = match role {
                    CallRole::Invocation => 1,
                    CallRole::InitializerEntry => 2,
                    CallRole::ProtocolUse => 3,
                };
                let at = occurrence(&s, &def.owner, &record.path, call.kind.tag(), role_tag, arm)?;
                let callback = if matches!(role, CallRole::ProtocolUse) {
                    match call.callback_component_path.as_deref() {
                        Some(path) => path_copy(&s, path)?,
                        None => Owned::new(&s),
                    }
                } else {
                    Owned::new(&s)
                };
                add_edge(
                    store, &mut edges, &vertices, source, dest, kind, at, arm, callback,
                )?;
            }
        }
    }
    record_sort(&s, &mut edges, |a, b| s.compare(&a.order_key, &b.order_key))?;
    for pair in edges.windows(2) {
        if s.compare(&pair[0].order_key, &pair[1].order_key)? == Ordering::Equal {
            return Err(Error::Malformed("EA-4-B duplicate edge"));
        }
    }
    check_requirements(&s, endpoint, &layout, &vertices, &edges)?;
    bind_requirement_slices(&s, endpoint, &layout, &mut vertices)?;
    failure_closure(&s, endpoint, &mut vertices, &edges, independent, checkpoint)?;
    Ok(Projection {
        endpoint_schema,
        vertices,
        edges,
    })
}

// Routing metadata is retained beside the semantic view. Compare it too;
// matching encoded Source fields alone does not validate these owned stores.
impl Projection {
    pub(super) fn compare_routing(&self, s: &Scope, other: &Self) -> Result<()> {
        same_scalar(s, &self.vertices.len(), &other.vertices.len())?;
        same_scalar(s, &self.edges.len(), &other.edges.len())?;
        for (a, b) in self.vertices.iter().zip(other.vertices.iter()) {
            same_scalar(s, &a.definition_index, &b.definition_index)?;
            same_scalar(s, &a.row_index, &b.row_index)?;
        }
        for (a, b) in self.edges.iter().zip(other.edges.iter()) {
            same_bytes(s, &a.order_key, &b.order_key)?;
        }
        Ok(())
    }
    #[cfg(test)]
    pub(super) fn poison_routing(&mut self, kind: u8) {
        match kind {
            0 => self.vertices[0].definition_index += 1,
            1 => self.vertices[0].row_index += 1,
            _ => {
                let bytes = &mut self.edges[0].order_key;
                let n = bytes.len() - 1;
                bytes[n] ^= 1;
            }
        }
    }
}

// Preserve the exact typed inventory as local canonical input. These are
// already validated equation requirements, not additional direct call edges.
fn requirement_definition(s: &Scope, layout: &Layout, entry: &Entry) -> Result<usize> {
    let mut found = None;
    for (index, accepted) in layout.entries.iter().enumerate() {
        read::<Entry>(s)?;
        s.charge(COMPARE, 2 * size_of::<Entry>())?;
        if accepted == entry && found.replace(index).is_some() {
            return Err(Error::Malformed("EA-4-B ambiguous entry"));
        }
    }
    found.ok_or(Error::Malformed("EA-4-B unresolved entry"))
}
fn requirement_coordinates(
    s: &Scope,
    out: &mut Owned<u8>,
    vertices: &[ProjectedVertex],
    indexes: &mut Owned<usize>,
) -> Result<()> {
    sort(indexes, |a, b| {
        s.compare(&vertices[*a].coordinate, &vertices[*b].coordinate)
    })?;
    out.len_field(indexes.len())?;
    for pair in indexes.windows(2) {
        if s.compare(&vertices[pair[0]].coordinate, &vertices[pair[1]].coordinate)?
            != Ordering::Less
        {
            return Err(Error::Malformed("EA-4-B duplicate requirement"));
        }
    }
    for &index in indexes.iter() {
        read::<usize>(s)?;
        out.framed(&vertices[index].coordinate)?;
    }
    Ok(())
}
fn bind_requirement_slices(
    s: &Scope,
    endpoint: &Endpoint,
    layout: &Layout,
    vertices: &mut [ProjectedVertex],
) -> Result<()> {
    let ea2 = &endpoint.predecessor.predecessor;
    for i in 0..vertices.len() {
        read::<ProjectedVertex>(s)?;
        let vertex = &vertices[i];
        let def = &ea2.definitions[vertex.definition_index];
        let view = &endpoint.overlay.definitions[vertex.definition_index];
        let prefix = &def.records[vertex.row_index].path;
        let mut rows = Owned::new(s);
        for (r, record) in def.records.iter().enumerate() {
            read::<Record>(s)?;
            if vertex.kind == VertexKind::Callable || path_prefix(s, prefix, &record.path)? {
                rows.push(r)?;
            }
        }
        let mut slice = Owned::new(s);
        slice.framed(b"LOOM\0EFFECT_AUDIT\0V5_EA4B_CLOSED_REQUIREMENT_SLICE\0V1")?;
        slice.len_field(rows.len())?;
        for &r in rows.iter() {
            read::<usize>(s)?;
            encode_u16s(s, &mut slice, &def.records[r].path)?;
            let value = &view.rows[r].value;
            let mut targets = Owned::new(s);
            for entry in value.entries.iter() {
                let d = requirement_definition(s, layout, entry)?;
                targets.push(vertex_index(s, vertices, d, None)?)?;
            }
            slice.u8(1)?;
            requirement_coordinates(s, &mut slice, vertices, &mut targets)?;
            drop(targets);
            let mut targets = Owned::new(s);
            for control in value.controls.iter() {
                read::<control::Coordinate>(s)?;
                targets.push(vertex_index(
                    s,
                    vertices,
                    control.definition,
                    Some(control.row),
                )?)?;
            }
            slice.u8(2)?;
            requirement_coordinates(s, &mut slice, vertices, &mut targets)?;
        }
        // Existing V1 framing holds the frozen OperationalSummary. Append a
        // separately domain-tagged exact inventory; the profile names it.
        let mut summary = Owned::new(s);
        summary.append(&vertex.refined_summary)?;
        summary.framed(&slice)?;
        s.charge(WRITE, size_of::<Owned<u8>>())?;
        vertices[i].refined_summary = summary;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::super::super::super::tests::{nontrivial_chain, resolve};
    use super::*;
    #[test]
    fn i3c_ea4b_reachable_requirement_substitution_changes_local_identity() {
        // Isolated borrowed projection control, not an owning admission. Both
        // targets are already in the direct closure; only the typed inventory
        // changes. Upstream Endpoint entry validation remains mandatory.
        let mut projections = Vec::new();
        for use_leaf in [false, true] {
            let mut endpoint = resolve(nontrivial_chain()).refine().unwrap();
            let s = endpoint
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let found = (0..endpoint.overlay.definitions.len())
                .find_map(|root| {
                    let row = get_row(&endpoint.predecessor.product, root, 0).unwrap();
                    let Target::Body {
                        definition: middle, ..
                    } = *row.targets.first()?
                    else {
                        return None;
                    };
                    let next = get_row(&endpoint.predecessor.product, middle, 0).unwrap();
                    let Target::Body {
                        definition: leaf, ..
                    } = *next.targets.first()?
                    else {
                        return None;
                    };
                    Some((root, middle, leaf))
                })
                .unwrap();
            let (root, middle, leaf) = found;
            let l = layout(&s, &endpoint.predecessor.predecessor).unwrap();
            let owner = endpoint.predecessor.predecessor.definitions[root]
                .owner
                .to_vec();
            let value = &mut endpoint.overlay.definitions[root].rows[0].value;
            assert!(value.entries.is_empty());
            let raw = value.encode(&s).unwrap().to_vec();
            value
                .entries
                .push(l.entries[if use_leaf { leaf } else { middle }])
                .unwrap();
            let mut store = Store {
                scope: s,
                budget: Budget::new(Budgets::default()).unwrap(),
            };
            let p = project(&mut store, &endpoint, false).unwrap();
            let i = (0..p.vertex_count())
                .find(|&i| p.vertex(i).definition == Some(owner.as_slice()))
                .unwrap();
            let completed = kernel::complete(&p, &mut store)
                .map_err(kernel_error)
                .unwrap();
            let def = completed
                .definitions
                .iter()
                .find(|d| d.source_vertex as usize == i)
                .unwrap();
            projections.push((
                raw,
                p.vertex(i).refined_summary.to_vec(),
                def.behavior_identity.to_vec(),
                p.edge_count(),
                p.vertex(i).completeness,
            ));
        }
        assert_eq!(projections[0].0, projections[1].0);
        assert_eq!(projections[0].3, projections[1].3);
        assert_eq!(projections[0].4, projections[1].4);
        assert_ne!(projections[0].1, projections[1].1);
        assert_ne!(projections[0].2, projections[1].2);
    }
}

// The five-bit failure domain has a least finite closure. Seed only intrinsic
// structural facts, never a retained definition index or a recursive marker's
// empty body. Each row contributes to its nearest actual control occurrence;
// definition/control edges carry that contribution to enclosing consumers.
#[derive(Clone, Copy)]
pub(super) enum FailureStage {
    BeforeFirstDependency,
    AfterFirstDependency,
    Complete,
}

fn failure_union(s: &Scope, values: &mut [MayFail], edge: &ProjectedEdge) -> Result<bool> {
    // One complete dependency inspection/update is authorized before reading
    // its endpoints or either cell. The write is performed even for a fixed
    // point, so the charged write has the same boundary in both cases.
    let mut amounts = [0; 7];
    amounts[READ] = (size_of::<ProjectedEdge>() + 2 * size_of::<MayFail>()) as u64;
    amounts[COMPARE] = (2 * size_of::<MayFail>()) as u64;
    amounts[WRITE] = size_of::<MayFail>() as u64;
    amounts[VISIT] = 1;
    s.atomic(amounts, 0)?;
    let ProjectedTarget::Vertex(dependency) = edge.target else {
        return Err(Error::Malformed(
            "EA-4-B unadmitted Open failure dependency",
        ));
    };
    let before = values[edge.source];
    let mut next = before;
    next.bits |= values[dependency].bits;
    next.unknown |= values[dependency].unknown;
    values[edge.source] = next;
    Ok(next != before)
}

fn failure_closure(
    s: &Scope,
    endpoint: &Endpoint,
    vertices: &mut [ProjectedVertex],
    edges: &[ProjectedEdge],
    independent: bool,
    checkpoint: &mut impl FnMut(FailureStage) -> Result<()>,
) -> Result<()> {
    let ea2 = &endpoint.predecessor.predecessor;
    let mut values = Owned::with_capacity(s, vertices.len())?;
    for _ in vertices.iter() {
        values.push(MayFail::default())?;
    }
    for ordinal in 0..ea2.definitions.len() {
        let d = if independent {
            ea2.definitions.len() - 1 - ordinal
        } else {
            ordinal
        };
        let def = &ea2.definitions[d];
        read::<Definition>(s)?;
        for offset in 0..def.records.len() {
            let r = if independent {
                def.records.len() - 1 - offset
            } else {
                offset
            };
            let row = &def.records[r];
            read::<Record>(s)?;
            let seed = MayFail::local(s, &row.facts.intrinsic.failure.ordered_failures)?;
            let source = source_vertex(s, vertices, ea2, d, &row.path, false)?;
            s.charge(READ, 2 * size_of::<MayFail>())?;
            s.charge(WRITE, size_of::<MayFail>())?;
            values[source].bits |= seed.bits;
            values[source].unknown |= seed.unknown;
        }
    }
    let mut first = true;
    loop {
        let mut changed = false;
        for ordinal in 0..edges.len() {
            let i = if independent {
                edges.len() - 1 - ordinal
            } else {
                ordinal
            };
            if first {
                checkpoint(FailureStage::BeforeFirstDependency)?;
            }
            changed |= failure_union(s, &mut values, &edges[i])?;
            if first {
                checkpoint(FailureStage::AfterFirstDependency)?;
                first = false;
            }
        }
        if !changed {
            break;
        }
    }
    for (vertex, value) in vertices.iter_mut().zip(values.iter()) {
        read::<ProjectedVertex>(s)?;
        read::<MayFail>(s)?;
        let expected = failure_cases(s, value.bits)?;
        s.charge(WRITE, size_of::<Owned<u8>>() + size_of::<bool>())?;
        vertex.reconstructed_cases = expected;
        vertex.reconstructed_unknown = value.unknown;
        s.charge(COMPARE, 2 * size_of::<VertexKind>())?;
        if vertex.kind == VertexKind::Control {
            // EA-3E has a definition index, not a separate control index. This
            // control view is newly derived. Its independent witness is the
            // second owning projection, not equality of these two buffers.
            let retained = failure_cases(s, value.bits)?;
            s.charge(WRITE, size_of::<Owned<u8>>() + size_of::<bool>())?;
            vertex.retained_cases = retained;
            vertex.retained_unknown = value.unknown;
        }
    }
    checkpoint(FailureStage::Complete)
}

#[cfg(test)]
impl Projection {
    pub(super) fn poison_failure(
        &mut self,
        s: &Scope,
        kind: VertexKind,
        bits: u8,
        unknown: bool,
    ) -> Result<()> {
        let mut found = false;
        for v in self.vertices.iter_mut().filter(|v| v.kind == kind) {
            v.retained_cases = failure_cases(s, bits)?;
            v.reconstructed_cases = failure_cases(s, bits)?;
            v.retained_unknown = unknown;
            v.reconstructed_unknown = unknown;
            found = true;
        }
        assert!(found);
        Ok(())
    }
}

#[cfg(test)]
mod failure_accounting_tests {
    use super::*;
    #[test]
    fn i3c_ea4b_failure_dependency_exact_precharge_and_one_short_are_atomic() {
        // Isolated operation census, not owning admission or an emitted-total
        // oracle: one edge read, two cell reads, their comparison, one write,
        // and one visit. Buffers are established before the active window.
        let required = size_of::<ProjectedEdge>() + 5 * size_of::<MayFail>() + 1;
        for independent in [false, true] {
            for short in [false, true] {
                let scope = Scope::new(Limits::default()).unwrap();
                let s = if independent {
                    scope.independent()
                } else {
                    scope.clone()
                };
                let edge = ProjectedEdge {
                    source: 0,
                    target: ProjectedTarget::Vertex(1),
                    kind: EdgeKind::DirectStaticCall,
                    occurrence: Owned::new(&s),
                    arm: None,
                    callback_path: Owned::new(&s),
                    order_key: Owned::new(&s),
                };
                let mut values = [
                    MayFail::default(),
                    MayFail {
                        bits: 1,
                        unknown: true,
                    },
                ];
                let before_values = values;
                let before = s.snapshot();
                let limit = (required - usize::from(short)) as u64;
                let window = s
                    .behavior_window(if independent {
                        [u64::MAX, limit]
                    } else {
                        [limit, u64::MAX]
                    })
                    .unwrap();
                let result = failure_union(&s, &mut values, &edge);
                if short {
                    assert_eq!(
                        result,
                        Err(Error::BehaviorLimit {
                            resource: if independent {
                                BResource::ReconstructionWork
                            } else {
                                BResource::AggregateWork
                            },
                            limit: limit as usize
                        })
                    );
                    assert_eq!(values, before_values);
                    assert_eq!(s.snapshot(), before);
                    assert_eq!(window.finish(), [0, 0]);
                } else {
                    assert_eq!(result, Ok(true));
                    assert_eq!(
                        values,
                        [MayFail {
                            bits: 1,
                            unknown: true
                        }; 2]
                    );
                    assert_eq!(
                        window.finish(),
                        [
                            required as u64,
                            if independent { required as u64 } else { 0 }
                        ]
                    );
                    assert_eq!(s.snapshot().combined - before.combined, required as u64);
                }
            }
        }
    }
}

#[cfg(test)]
mod publication_access_tests {
    use super::*;
    #[test]
    fn i3c_ea4c_definition_read_exact_and_one_short_precede_inspection() {
        let b = super::super::tests::publication_scalar();
        let n = size_of::<ProjectedVertex>() as u64 + 1 + 1; // shallow read, lookup, visit
        for lane in [Lane::A, Lane::I] {
            for short in [false, true] {
                let scope = Scope::new(Limits::default()).unwrap();
                let view = if lane == Lane::I {
                    scope.independent()
                } else {
                    scope.clone()
                };
                let allowance = n - u64::from(short);
                use crate::compiler::effect_resolution::publication_rules::Resource as C;
                let resource = WorkResource::Publication(C::AggregateWork);
                let w = scope
                    .publication_window([allowance, allowance], [resource, resource])
                    .unwrap();
                let before = scope.snapshot();
                let result = b.projection.definition_identity(&view, 0);
                if short {
                    assert!(matches!(result, Err(Error::PublicationLimit { .. })));
                    assert_eq!(scope.snapshot(), before);
                    assert_eq!(w.finish(), [0, 0]);
                } else {
                    assert!(!result.unwrap().is_empty());
                    assert_eq!(w.finish(), [n, if lane == Lane::I { n } else { 0 }]);
                }
            }
        }
    }
}

#[cfg(test)]
impl Projection {
    pub(super) fn comparison_vertex(
        &self,
        index: usize,
        m: &mut crate::compiler::effect_resolution::operational_comparison::Meter,
    ) -> crate::compiler::effect_resolution::operational_comparison::Result<(
        usize,
        usize,
        VertexKind,
        &[u8],
        bool,
    )> {
        use crate::compiler::effect_resolution::operational_comparison as c;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<ProjectedVertex>()?;
        let v = self
            .vertices
            .get(index)
            .ok_or(c::Error::Missing("V5 vertex routing"))?;
        // One charged source access returns routing and the retained operands.
        // Do not call the general Source::vertex getter a second time.
        Ok((
            v.definition_index,
            v.row_index,
            v.kind,
            &v.retained_cases,
            v.retained_unknown,
        ))
    }
}

#[cfg(test)]
mod comparison_access_tests {
    use super::*;
    use crate::compiler::effect_resolution::operational_comparison as c;
    #[test]
    fn ei64_actual_projection_read_exact_and_one_short_precede_inspection() {
        let b = super::super::tests::publication_scalar();
        // The accessor reads one complete retained projected record and performs
        // one indexed lookup. This is a type/operation census, not an event sum.
        let bytes = size_of::<ProjectedVertex>() as u64;
        for index in [0, usize::MAX] {
            for short in [false, true] {
                let mut limits = c::Limits::default();
                limits.channels[0] = bytes - u64::from(short);
                limits.channels[2] = 1;
                limits.aggregate = bytes + 1;
                let mut m = c::Meter::new(limits);
                let result = b.projection.comparison_vertex(index, &mut m);
                if short {
                    assert!(matches!(
                        result,
                        Err(c::Error::Interrupted(c::Resource::SourceBytes))
                    ));
                    assert_eq!(m.used, [0, 0, 1, 0]);
                } else if index == usize::MAX {
                    assert!(matches!(
                        result,
                        Err(c::Error::Missing("V5 vertex routing"))
                    ));
                    assert_eq!(m.used, [bytes, 0, 1, 0]);
                } else {
                    let (d, r, kind, cases, unknown) = result.unwrap();
                    assert_eq!((d, r, kind), (0, 0, VertexKind::Callable));
                    assert_eq!(cases, b.projection.vertices[0].retained_cases.as_ref());
                    assert_eq!(unknown, b.projection.vertices[0].retained_unknown);
                    assert_eq!(m.used, [bytes, 0, 1, 0]);
                }
            }
        }
    }
}
