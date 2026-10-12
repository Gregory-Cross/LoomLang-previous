// Draft to integrate inside finalization/behavior.rs.  The existing V4 source
// reconstruction remains authoritative; this adapter delegates all SCC,
// completed-reference, component, and definition identity construction to the
// shared completed_behavior kernel.
use super::*;
use crate::compiler::effect_resolution::completed_behavior as kernel;
use std::ops::{Deref, DerefMut};

struct V4KernelSource<'a> {
    ea3e: &'a Ea3eReadyOperationalProgram,
    vertices: &'a [BehaviorVertex],
    edges: &'a [CompletedSemanticEdge],
    endpoints: Vec<(usize, Option<usize>)>,
    stored_failure_cases: Vec<Box<[u8]>>,
    fresh_failure_cases: Vec<Box<[u8]>>,
    fresh_unknown: Vec<bool>,
}

impl<'a> V4KernelSource<'a> {
    fn new(
        ea3e: &'a Ea3eReadyOperationalProgram,
        vertices: &'a [BehaviorVertex],
        edges: &'a [CompletedSemanticEdge],
        meter: &mut Ea4bMeter,
    ) -> Result<Self, Ea4bError> {
        let by_coordinate = vertices
            .iter()
            .enumerate()
            .map(|(i, v)| (v.coordinate.canonical_bytes.as_ref(), i))
            .collect::<BTreeMap<_, _>>();
        if by_coordinate.len() != vertices.len() {
            return Err(Ea4bError::CompletedMemberCoordinateCollision);
        }
        let mut endpoints = Vec::with_capacity(edges.len());
        for edge in edges {
            let source = *by_coordinate
                .get(edge.source.canonical_bytes.as_ref())
                .ok_or(Ea4bError::SemanticEdgeMismatch)?;
            let target = match &edge.target {
                SemanticEdgeTarget::Vertex(target) => Some(
                    *by_coordinate
                        .get(target.canonical_bytes.as_ref())
                        .ok_or(Ea4bError::SemanticEdgeMismatch)?,
                ),
                SemanticEdgeTarget::OpenProtocol { .. } => None,
            };
            endpoints.push((source, target));
        }
        let failures = reconstruct_failure_closure(ea3e, meter, true)?;
        let control_failures = control_failure::reconstruct(ea3e, meter, true)?;
        let mut stored_failure_cases = Vec::with_capacity(vertices.len());
        let mut fresh_failure_cases = Vec::with_capacity(vertices.len());
        let mut fresh_unknown = Vec::with_capacity(vertices.len());
        for vertex in vertices {
            // The fresh value is computed from the retained typed EA-3E source,
            // never from the staged index on BehaviorVertex.
            let closure = match vertex.local {
                BehaviorLocalAnchor::Callable(_) => &failures,
                BehaviorLocalAnchor::Control(_) => control_failures
                    .as_ref()
                    .ok_or(Ea4bError::MayFailureIndexMismatch)?,
            };
            let fresh = failure_index(closure, vertex.local, meter)?;
            stored_failure_cases.push(failure_bytes(&vertex.may_failure));
            fresh_failure_cases.push(failure_bytes(&fresh));
            fresh_unknown.push(fresh.contains_unknown);
        }
        Ok(Self {
            ea3e,
            vertices,
            edges,
            endpoints,
            stored_failure_cases,
            fresh_failure_cases,
            fresh_unknown,
        })
    }
}

fn failure_bytes(index: &DefinitionMayFailureIndex) -> Box<[u8]> {
    index
        .known_cases
        .iter()
        .copied()
        .map(failure_tag)
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

fn kernel_edge_kind(kind: CompletedOperationalEdgeKind) -> kernel::EdgeKind {
    match kind {
        CompletedOperationalEdgeKind::DirectStaticCall => kernel::EdgeKind::DirectStaticCall,
        CompletedOperationalEdgeKind::RecursiveCurrentCall => {
            kernel::EdgeKind::RecursiveCurrentCall
        }
        CompletedOperationalEdgeKind::ClosedIndirectCandidateArm => {
            kernel::EdgeKind::ClosedIndirectCandidateArm
        }
        CompletedOperationalEdgeKind::DefinitionToControlOccurrence => {
            kernel::EdgeKind::DefinitionToControlOccurrence
        }
        CompletedOperationalEdgeKind::OptionMapCallbackCandidate => {
            kernel::EdgeKind::OptionMapCallbackCandidate
        }
        CompletedOperationalEdgeKind::VectorMapCallbackCandidate => {
            kernel::EdgeKind::VectorMapCallbackCandidate
        }
        CompletedOperationalEdgeKind::IterateStepRelation => kernel::EdgeKind::IterateStepRelation,
        CompletedOperationalEdgeKind::IterateRecurrenceBackedge => {
            kernel::EdgeKind::IterateRecurrenceBackedge
        }
        CompletedOperationalEdgeKind::NestedControlRelation => {
            kernel::EdgeKind::NestedControlRelation
        }
        CompletedOperationalEdgeKind::CallableMemberRequirement => {
            kernel::EdgeKind::CallableMemberRequirement
        }
        CompletedOperationalEdgeKind::ControlEquationRequirement => {
            kernel::EdgeKind::ControlEquationRequirement
        }
        CompletedOperationalEdgeKind::OpenExplicitProtocolTerminal => {
            kernel::EdgeKind::OpenExplicitProtocolTerminal
        }
        CompletedOperationalEdgeKind::MaximalUnknownProtocolTerminal => {
            kernel::EdgeKind::MaximalUnknownProtocolTerminal
        }
    }
}

impl kernel::Source for V4KernelSource<'_> {
    fn profile(&self) -> kernel::EncodingProfile<'_> {
        kernel::EncodingProfile::V4
    }
    fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
    fn vertex(&self, i: usize) -> kernel::Vertex<'_> {
        let v = &self.vertices[i];
        let (kind, definition) = match &v.coordinate.kind {
            CompletedBehaviorCoordinateKind::CallableDefinition {
                canonical_definition,
            } => (
                kernel::VertexKind::Callable,
                Some(canonical_definition.canonical_bytes()),
            ),
            CompletedBehaviorCoordinateKind::ControlEquation { .. } => {
                (kernel::VertexKind::Control, None)
            }
        };
        kernel::Vertex {
            kind,
            coordinate: &v.coordinate.canonical_bytes,
            definition,
            refined_summary: &v.refined_summary_bytes,
            endpoint_outcome: &v.endpoint_outcome_bytes,
            completeness: match v.completeness {
                CompletedProjectionCompleteness::ExactAcyclic => kernel::Completeness::ExactAcyclic,
                CompletedProjectionCompleteness::ComponentBacked {
                    contains_conservative_unknown,
                } => kernel::Completeness::ComponentBacked {
                    unknown: contains_conservative_unknown,
                },
                CompletedProjectionCompleteness::ConservativeUnknown => {
                    kernel::Completeness::ConservativeUnknown
                }
            },
            may_failure: kernel::MayFailure {
                known_cases: &self.stored_failure_cases[i],
                contains_unknown: v.may_failure.contains_unknown,
            },
        }
    }
    fn edge_count(&self) -> usize {
        self.edges.len()
    }
    fn edge(&self, i: usize) -> kernel::Edge<'_> {
        let edge = &self.edges[i];
        let (source, target) = self.endpoints[i];
        let target = match &edge.target {
            SemanticEdgeTarget::Vertex(_) => {
                kernel::EdgeTarget::Vertex(target.expect("validated vertex target"))
            }
            SemanticEdgeTarget::OpenProtocol {
                protocol,
                disposition,
            } => kernel::EdgeTarget::OpenProtocol {
                canonical_protocol: protocol.canonical_bytes(),
                disposition: match disposition {
                    OpenProtocolDisposition::OpenExplicit => 1,
                    OpenProtocolDisposition::MaximalUnknown => 2,
                },
            },
        };
        kernel::Edge {
            source,
            target,
            kind: kernel_edge_kind(edge.kind),
            occurrence: &edge.occurrence_bytes,
            candidate_arm: edge.candidate_arm,
            callback_path: &edge.callback_component_path,
        }
    }
    fn reconstruct_may_failure(&self, i: usize) -> kernel::MayFailure<'_> {
        let _typed_source = self.ea3e; // the cached value above came from this exact source
        kernel::MayFailure {
            known_cases: &self.fresh_failure_cases[i],
            contains_unknown: self.fresh_unknown[i],
        }
    }
}

struct V4Buffer<T>(Vec<T>);
#[cfg(test)]
impl<T> Drop for V4Buffer<T> {
    fn drop(&mut self) {
        crate::compiler::backend_regression::cap_attrib::buffer_pointer_drop(
            "Sequence",
            std::mem::size_of::<T>(),
            self.0.as_ptr() as usize,
            self.0.len(),
            self.0.capacity(),
        );
    }
}
impl<T> Deref for V4Buffer<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
impl<T> DerefMut for V4Buffer<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}
impl<T> kernel::Sequence<T> for V4Buffer<T> {
    type Error = Ea4bError;
    fn push(&mut self, value: T) -> Result<(), Self::Error> {
        #[cfg(test)]
        let _g2_before = (self.0.as_ptr() as usize, self.0.capacity());
        self.0
            .try_reserve(1)
            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        self.0.push(value);
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::buffer_pointer_update(
                "Sequence",
                std::mem::size_of::<T>(),
                _g2_before.0,
                _g2_before.1,
                self.0.as_ptr() as usize,
                self.0.len(),
                self.0.capacity(),
                0,
            );
        }
        Ok(())
    }
    fn pop(&mut self) -> Result<Option<T>, Self::Error> {
        Ok(self.0.pop())
    }
}
struct V4Bytes(Vec<u8>);
#[cfg(test)]
impl Drop for V4Bytes {
    fn drop(&mut self) {
        crate::compiler::backend_regression::cap_attrib::buffer_pointer_drop(
            "Bytes",
            1,
            self.0.as_ptr() as usize,
            self.0.len(),
            self.0.capacity(),
        );
    }
}
impl Deref for V4Bytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
impl kernel::Bytes for V4Bytes {
    type Error = Ea4bError;
    fn append(&mut self, bytes: &[u8]) -> Result<(), Self::Error> {
        #[cfg(test)]
        let _g2_before = (self.0.as_ptr() as usize, self.0.capacity());
        self.0
            .try_reserve(bytes.len())
            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        self.0.extend_from_slice(bytes);
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::buffer_pointer_update(
                "Bytes",
                1,
                _g2_before.0,
                _g2_before.1,
                self.0.as_ptr() as usize,
                self.0.len(),
                self.0.capacity(),
                bytes.len(),
            );
        }
        Ok(())
    }
}

struct V4Backend<'a> {
    meter: &'a mut Ea4bMeter,
}
impl kernel::Backend for V4Backend<'_> {
    type Error = Ea4bError;
    type Buffer<T> = V4Buffer<T>;
    type ByteBuffer = V4Bytes;
    type Digest = EndpointFingerprint;
    fn buffer<T>(&mut self, capacity: usize) -> Result<Self::Buffer<T>, Self::Error> {
        let mut values = Vec::new();
        values
            .try_reserve(capacity)
            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        #[cfg(test)]
        crate::compiler::backend_regression::cap_attrib::buffer_new(
            "Sequence",
            capacity,
            values.capacity(),
            std::mem::size_of::<T>(),
            values.as_ptr() as usize,
        );
        Ok(V4Buffer(values))
    }
    fn bytes(&mut self, capacity: usize) -> Result<Self::ByteBuffer, Self::Error> {
        let mut bytes = Vec::new();
        bytes
            .try_reserve(capacity)
            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        #[cfg(test)]
        crate::compiler::backend_regression::cap_attrib::buffer_new(
            "Bytes",
            capacity,
            bytes.capacity(),
            1,
            bytes.as_ptr() as usize,
        );
        Ok(V4Bytes(bytes))
    }
    fn charge(&mut self, resource: kernel::Resource, amount: usize) -> Result<(), Self::Error> {
        // These V4 projection resources were already charged before complete().
        // The kernel remains responsible for the SCC/component/identity charges.
        if matches!(
            resource,
            kernel::Resource::BehaviorCoordinates
                | kernel::Resource::CallableVertices
                | kernel::Resource::ControlVertices
                | kernel::Resource::SemanticEdgeRecords
                | kernel::Resource::BehaviorSchemaBytes
                | kernel::Resource::ReconstructionWork
        ) {
            return Ok(());
        }
        self.meter
            .charge(Ea4bResource::ALL[resource.index()], amount)
    }
    fn compare(&mut self, left: &[u8], right: &[u8]) -> Result<std::cmp::Ordering, Self::Error> {
        Ok(left.cmp(right))
    }
    fn compare_u32(&mut self, left: u32, right: u32) -> Result<std::cmp::Ordering, Self::Error> {
        Ok(left.cmp(&right))
    }
    fn compare_digest(
        &mut self,
        a: &EndpointFingerprint,
        b: &EndpointFingerprint,
    ) -> Result<std::cmp::Ordering, Self::Error> {
        Ok(if a == b {
            std::cmp::Ordering::Equal
        } else {
            std::cmp::Ordering::Less
        })
    }
    fn fingerprint(&mut self, domain: &[u8], bytes: &[u8]) -> Result<Self::Digest, Self::Error> {
        Ok(stable_fingerprint(domain, bytes))
    }
    fn visit_source(&mut self, _visits: usize) -> Result<(), Self::Error> {
        // The frozen V4 meter has no physical read counter. Its source
        // reconstruction already charges the logical inventory resources.
        Ok(())
    }
    fn swap<T>(&mut self, items: &mut [T], left: usize, right: usize) -> Result<(), Self::Error> {
        items.swap(left, right);
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::scheduler_swap();
        }
        Ok(())
    }
}

fn v4_kernel_error(error: kernel::Error<Ea4bError>) -> Ea4bError {
    match error {
        kernel::Error::Backend(error) => error,
        kernel::Error::Semantic(error) => match error {
            kernel::SemanticError::Overflow => Ea4bError::CanonicalEncodingOverflow,
            kernel::SemanticError::MalformedVertex | kernel::SemanticError::DuplicateDefinition => {
                Ea4bError::VertexInventoryMismatch
            }
            kernel::SemanticError::MalformedEdge
            | kernel::SemanticError::DuplicateEdge
            | kernel::SemanticError::MissingVertex => Ea4bError::SemanticEdgeMismatch,
            kernel::SemanticError::DuplicateCoordinate => {
                Ea4bError::CompletedMemberCoordinateCollision
            }
            kernel::SemanticError::DuplicateReference => Ea4bError::CompletedReferenceMismatch,
            kernel::SemanticError::Partition => Ea4bError::SccPartitionMismatch,
            kernel::SemanticError::DependencyOrder => Ea4bError::CondensationOrderMismatch,
            kernel::SemanticError::OrphanControl => Ea4bError::OrphanCompletedAuthority,
            kernel::SemanticError::DigestCollision => Ea4bError::CanonicalDigestCollision,
            kernel::SemanticError::MayFailureMismatch => Ea4bError::MayFailureIndexMismatch,
        },
    }
}

fn v4_reference(
    completed: &kernel::Completion<V4Backend<'_>>,
    reference: &kernel::Reference<V4Backend<'_>>,
    edges: &[CompletedSemanticEdge],
) -> Result<CompletedOperationalReference, Ea4bError> {
    let edge = edges
        .get(reference.source_edge as usize)
        .ok_or(Ea4bError::CompletedReferenceMismatch)?;
    let canonical_bytes = reference.canonical.to_vec().into_boxed_slice();
    let occurrence_bytes = edge.occurrence_bytes.clone();
    let callback_component_path = edge.callback_component_path.clone();
    Ok(match reference.target {
        kernel::ReferenceTarget::Internal(target_member_ordinal) => {
            CompletedOperationalReference::Internal {
                edge_kind: edge.kind,
                target_member_ordinal,
                occurrence_bytes,
                candidate_arm: edge.candidate_arm,
                callback_component_path,
                canonical_bytes,
            }
        }
        kernel::ReferenceTarget::External { component, entry } => {
            let target = completed
                .components
                .get(component as usize)
                .ok_or(Ea4bError::CompletedReferenceMismatch)?;
            CompletedOperationalReference::External {
                edge_kind: edge.kind,
                target_component: CompletedOperationalComponentIdentity {
                    canonical_bytes: target.identity.to_vec().into_boxed_slice(),
                    fingerprint: target.fingerprint,
                },
                target_entry_ordinal: entry,
                occurrence_bytes,
                candidate_arm: edge.candidate_arm,
                callback_component_path,
                canonical_bytes,
            }
        }
        kernel::ReferenceTarget::Open(disposition) => {
            let SemanticEdgeTarget::OpenProtocol { protocol, .. } = &edge.target else {
                return Err(Ea4bError::CompletedReferenceMismatch);
            };
            CompletedOperationalReference::OpenProtocol {
                protocol: protocol.clone(),
                disposition: match disposition {
                    1 => OpenProtocolDisposition::OpenExplicit,
                    2 => OpenProtocolDisposition::MaximalUnknown,
                    _ => return Err(Ea4bError::CompletedReferenceMismatch),
                },
                occurrence_bytes,
                callback_component_path,
                canonical_bytes,
            }
        }
    })
}

fn v4_core_from_completion(
    behavior_schema: CompletedBehaviorSchemaIdentity,
    coordinates: BehaviorCoordinateMap,
    vertices: Box<[BehaviorVertex]>,
    semantic_edges: Box<[CompletedSemanticEdge]>,
    completed: kernel::Completion<V4Backend<'_>>,
) -> Result<Ea4bCoreAuthority, Ea4bError> {
    if behavior_schema.canonical_bytes.as_ref() != &*completed.schema {
        return Err(Ea4bError::CompletedComponentMismatch);
    }
    let mut records = Vec::with_capacity(completed.components.len());
    for component in completed.components.iter() {
        let identity = CompletedOperationalComponentIdentity {
            canonical_bytes: component.identity.to_vec().into_boxed_slice(),
            fingerprint: component.fingerprint,
        };
        let mut members = Vec::with_capacity(component.members.len());
        for member in component.members.iter() {
            let vertex = vertices
                .get(member.source_vertex as usize)
                .ok_or(Ea4bError::CompletedComponentMismatch)?;
            let references = member
                .references
                .iter()
                .map(|reference| v4_reference(&completed, reference, &semantic_edges))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice();
            let direct_dependency_manifest = CompletedDirectDependencyManifest {
                records: references.clone(),
                canonical_bytes: member.direct_manifest.to_vec().into_boxed_slice(),
            };
            members.push(CompletedOperationalMember {
                ordinal: member.ordinal,
                behavior_coordinate: vertex.coordinate.clone(),
                local: vertex.local,
                refined_summary_bytes: vertex.refined_summary_bytes.clone(),
                endpoint_outcome_bytes: vertex.endpoint_outcome_bytes.clone(),
                completeness: vertex.completeness,
                completed_may_failure_index: vertex.may_failure.clone(),
                body_references: references,
                direct_dependency_manifest,
                canonical_bytes: member.canonical.to_vec().into_boxed_slice(),
            });
        }
        let direct_external_dependencies = component
            .external_dependencies
            .iter()
            .map(|&index| {
                let target = completed
                    .components
                    .get(index as usize)
                    .ok_or(Ea4bError::CompletedReferenceMismatch)?;
                Ok(CompletedOperationalComponentIdentity {
                    canonical_bytes: target.identity.to_vec().into_boxed_slice(),
                    fingerprint: target.fingerprint,
                })
            })
            .collect::<Result<Vec<_>, Ea4bError>>()?
            .into_boxed_slice();
        records.push(CompletedOperationalComponent {
            schema_identity: behavior_schema.clone(),
            members: members.into_boxed_slice(),
            direct_external_dependencies,
            identity,
            canonical_bytes: component.canonical.to_vec().into_boxed_slice(),
        });
    }
    let components = CompletedOperationalComponents {
        records: records.into_boxed_slice(),
    };
    let mut component_index = vertices
        .iter()
        .enumerate()
        .map(|(source, vertex)| {
            let entry = completed
                .entry_by_source_vertex
                .get(source)
                .ok_or(Ea4bError::CompletedComponentMismatch)?;
            Ok(CompletedComponentIndexEntry {
                coordinate: vertex.coordinate.clone(),
                component: entry.component,
                member_ordinal: entry.ordinal,
            })
        })
        .collect::<Result<Vec<_>, Ea4bError>>()?;
    component_index.sort_by(|a, b| {
        a.coordinate
            .canonical_bytes
            .cmp(&b.coordinate.canonical_bytes)
    });
    let component_index = CompletedComponentIndex {
        records: component_index.into_boxed_slice(),
    };
    let mut summaries = Vec::with_capacity(completed.definitions.len());
    let mut identities = Vec::with_capacity(completed.definitions.len());
    for definition in completed.definitions.iter() {
        let vertex = vertices
            .get(definition.source_vertex as usize)
            .ok_or(Ea4bError::CompletedDefinitionSummaryMismatch)?;
        let CompletedBehaviorCoordinateKind::CallableDefinition {
            canonical_definition,
        } = &vertex.coordinate.kind
        else {
            return Err(Ea4bError::CompletedDefinitionSummaryMismatch);
        };
        let component = components
            .records
            .get(definition.entry.component as usize)
            .ok_or(Ea4bError::DefinitionBehaviorBindingMismatch)?;
        let member = component
            .members
            .get(definition.entry.ordinal as usize)
            .ok_or(Ea4bError::DefinitionBehaviorBindingMismatch)?;
        if member.behavior_coordinate != vertex.coordinate {
            return Err(Ea4bError::DefinitionBehaviorBindingMismatch);
        }
        let identity = CompletedOperationalBehaviorIdentity {
            definition: canonical_definition.clone(),
            component: component.identity.clone(),
            entry_ordinal: definition.entry.ordinal,
            canonical_bytes: definition.behavior_identity.to_vec().into_boxed_slice(),
            fingerprint: definition.fingerprint,
        };
        summaries.push(CompletedDefinitionOperationalSummary {
            definition: canonical_definition.clone(),
            refined_summary_bytes: vertex.refined_summary_bytes.clone(),
            endpoint_outcome_bytes: vertex.endpoint_outcome_bytes.clone(),
            completeness: vertex.completeness,
            component: component.identity.clone(),
            component_entry_ordinal: definition.entry.ordinal,
            direct_dependency_manifest: member.direct_dependency_manifest.clone(),
            completed_may_failure_index: vertex.may_failure.clone(),
            completed_behavior_identity: identity.clone(),
            canonical_bytes: definition.canonical_summary.to_vec().into_boxed_slice(),
        });
        identities.push(identity);
    }
    let definition_summaries = CompletedDefinitionOperationalSummaries {
        records: summaries.into_boxed_slice(),
    };
    let behavior_identities = CompletedOperationalBehaviorIdentities {
        records: identities.into_boxed_slice(),
    };

    // Project the kernel's SCC partition into the retained V4 graph view.
    // This never recomputes SCC membership or dependency order.
    let mut by_record = vec![Vec::<u32>::new(); components.records.len()];
    for (i, entry) in completed.entry_by_source_vertex.iter().enumerate() {
        by_record
            .get_mut(entry.component as usize)
            .ok_or(Ea4bError::SccPartitionMismatch)?
            .push(u32::try_from(i).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?);
    }
    if by_record.iter().any(Vec::is_empty) {
        return Err(Ea4bError::SccPartitionMismatch);
    }
    let mut raw_order = (0..by_record.len()).collect::<Vec<_>>();
    raw_order.sort_by(|&a, &b| {
        vertices[by_record[a][0] as usize]
            .coordinate
            .canonical_bytes
            .cmp(
                &vertices[by_record[b][0] as usize]
                    .coordinate
                    .canonical_bytes,
            )
    });
    let mut raw_by_record = vec![u32::MAX; by_record.len()];
    let mut graph_components = Vec::with_capacity(by_record.len());
    for (raw, record) in raw_order.into_iter().enumerate() {
        raw_by_record[record] =
            u32::try_from(raw).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        graph_components.push(by_record[record].clone().into_boxed_slice());
    }
    let mut component_by_vertex = Vec::with_capacity(vertices.len());
    for entry in completed.entry_by_source_vertex.iter() {
        component_by_vertex.push(
            *raw_by_record
                .get(entry.component as usize)
                .ok_or(Ea4bError::SccPartitionMismatch)?,
        );
    }
    let by_coordinate = vertices
        .iter()
        .enumerate()
        .map(|(i, vertex)| (vertex.coordinate.canonical_bytes.as_ref(), i))
        .collect::<BTreeMap<_, _>>();
    let mut adjacency = BTreeSet::new();
    for edge in semantic_edges.iter() {
        let SemanticEdgeTarget::Vertex(target) = &edge.target else {
            continue;
        };
        let source = *by_coordinate
            .get(edge.source.canonical_bytes.as_ref())
            .ok_or(Ea4bError::SemanticEdgeMismatch)?;
        let target = *by_coordinate
            .get(target.canonical_bytes.as_ref())
            .ok_or(Ea4bError::SemanticEdgeMismatch)?;
        adjacency.insert((
            u32::try_from(source).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
            u32::try_from(target).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
        ));
    }
    let graph = CompletedOperationalDependencyGraph {
        coordinates,
        vertices,
        semantic_edges,
        adjacency: adjacency.into_iter().collect::<Vec<_>>().into_boxed_slice(),
        component_by_vertex: component_by_vertex.into_boxed_slice(),
        components: graph_components.into_boxed_slice(),
        dependency_first_components: raw_by_record.into_boxed_slice(),
    };
    Ok(Ea4bCoreAuthority {
        behavior_schema,
        graph,
        components,
        component_index,
        definition_summaries,
        behavior_identities,
    })
}

// Replace derive_behavior_core's decompose_graph/canonicalize_components/
// reconstruct_definition_summaries/graph-validation tail with this call.
pub(super) fn derive_behavior_core_shared(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<Ea4bCoreAuthority, Ea4bError> {
    #[cfg(test)]
    let _g2_span = crate::compiler::backend_regression::cap_attrib::span(
        "native-v4:shared-core",
        ea3e as *const _ as usize,
    );
    let behavior_schema = construct_behavior_schema(meter)?;
    let coordinates = reconstruct_behavior_coordinates(ea3e, meter)?;
    fail_after_b(injected, Ea4bFailureStage::BehaviorCoordinateConstruction)?;
    let vertices = reconstruct_vertices(ea3e, &coordinates, meter, injected)?;
    let semantic_edges = reconstruct_semantic_edges(ea3e, &coordinates, meter, injected)?;
    fail_after_b(injected, Ea4bFailureStage::CompletedEdgeCensus)?;
    let source = V4KernelSource::new(ea3e, &vertices, &semantic_edges, meter)?;
    let mut backend = V4Backend { meter };
    let mut checkpoint = |stage| {
        let old = match stage {
            kernel::Stage::SccDecomposition => Ea4bFailureStage::SccDecomposition,
            kernel::Stage::CondensationOrdering => Ea4bFailureStage::CondensationOrdering,
            kernel::Stage::ComponentReservation => Ea4bFailureStage::FirstComponentReservation,
            kernel::Stage::FirstReference => Ea4bFailureStage::FirstCompletedReference,
            kernel::Stage::FirstComponentCanonicalization => {
                Ea4bFailureStage::FirstComponentCanonicalization
            }
            kernel::Stage::FirstBehaviorIdentity => Ea4bFailureStage::FirstBehaviorIdentity,
            kernel::Stage::FirstCompletedSummary => {
                Ea4bFailureStage::FirstCompletedDefinitionSummary
            }
        };
        fail_after_b(injected, old)
    };
    let completed = kernel::complete_with_checkpoint(&source, &mut backend, &mut checkpoint)
        .map_err(v4_kernel_error)?;
    v4_core_from_completion(
        behavior_schema,
        coordinates,
        vertices,
        semantic_edges,
        completed,
    )
}

#[cfg(test)]
mod closure_tests {
    use super::*;
    use crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit;
    use crate::compiler::effect_resolution::{recursive_tests, resolve_ea3e};
    use crate::pcg::primitive::PrimitiveId;

    #[test]
    fn ei63_v4_kernel_reconstructs_instead_of_trusting_staged_failure_membership() {
        let (module, _, _) =
            recursive_tests::mutual_recursive(Some(PrimitiveId::I64NegChecked), None, 0);
        let materialized = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        let ea3e =
            resolve_ea3e(recursive_tests::resolve_ea3d_fixture(materialized).unwrap()).unwrap();
        for mode in 0..4 {
            let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
            let coordinates = reconstruct_behavior_coordinates(&ea3e, &mut meter).unwrap();
            let mut vertices = reconstruct_vertices(&ea3e, &coordinates, &mut meter, None).unwrap();
            let edges = reconstruct_semantic_edges(&ea3e, &coordinates, &mut meter, None).unwrap();
            let vertex = vertices
                .iter_mut()
                .find(|v| matches!(v.local, BehaviorLocalAnchor::Callable(_)))
                .unwrap();
            assert_eq!(
                vertex.may_failure.known_cases.as_ref(),
                &[RecoverableFailureIdentity::IntegerOverflow]
            );
            match mode {
                0 => {}
                1 => vertex.may_failure.known_cases = Box::new([]),
                2 => {
                    vertex.may_failure.known_cases = vec![
                        RecoverableFailureIdentity::IntegerOverflow,
                        RecoverableFailureIdentity::InvalidBounds,
                    ]
                    .into_boxed_slice()
                }
                3 => vertex.may_failure.contains_unknown = true,
                _ => unreachable!(),
            }
            // This boundary is after vertex reconstruction: entry validation
            // cannot accidentally satisfy this negative test. The adapter's
            // retained view encodes the altered vertex; its expected view comes
            // independently from the source equations in the EA-3E owner.
            let source = V4KernelSource::new(&ea3e, &vertices, &edges, &mut meter).unwrap();
            let mut backend = V4Backend { meter: &mut meter };
            let result = kernel::complete(&source, &mut backend).map_err(v4_kernel_error);
            if mode == 0 {
                assert!(result.is_ok());
            } else {
                assert!(matches!(result, Err(Ea4bError::MayFailureIndexMismatch)));
            }
        }
    }
    fn ei65_kernel_control_fixture(
        open: bool,
        primitive: PrimitiveId,
    ) -> Ea3eReadyOperationalProgram {
        let materialized = if open {
            recursive_tests::materialized_ea3d_open_traversal_program(primitive).0
        } else {
            recursive_tests::materialized_ea3d_traversal_program(primitive)
        };
        resolve_ea3e(recursive_tests::resolve_ea3d_fixture(materialized).unwrap()).unwrap()
    }

    #[test]
    fn ei65_v4_kernel_control_failure_membership_uses_fresh_source_after_vertex_reconstruction() {
        // Mode 0 is the unaltered positive control. The other modes alter only the
        // staged control vertex, after its reconstruction from the accepted EA-3E
        // source. No typed source fact or callable index is changed.
        const UNCHANGED: u8 = 0;
        const DELETE_ALLOCATION: u8 = 1;
        const ADD_OVERFLOW: u8 = 2;
        const ADD_UNKNOWN: u8 = 3;
        const DELETE_UNKNOWN: u8 = 4;
        for (open, primitive, modes) in [
            (
                false,
                PrimitiveId::OptionMap,
                &[UNCHANGED, ADD_OVERFLOW, ADD_UNKNOWN][..],
            ),
            (
                false,
                PrimitiveId::VectorMap,
                &[UNCHANGED, DELETE_ALLOCATION][..],
            ),
            (
                true,
                PrimitiveId::OptionMap,
                &[UNCHANGED, DELETE_UNKNOWN][..],
            ),
            (
                true,
                PrimitiveId::VectorMap,
                &[UNCHANGED, DELETE_UNKNOWN][..],
            ),
        ] {
            let ea3e = ei65_kernel_control_fixture(open, primitive);
            for &mode in modes {
                let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
                let coordinates = reconstruct_behavior_coordinates(&ea3e, &mut meter).unwrap();
                let mut vertices =
                    reconstruct_vertices(&ea3e, &coordinates, &mut meter, None).unwrap();
                let edges =
                    reconstruct_semantic_edges(&ea3e, &coordinates, &mut meter, None).unwrap();
                let controls = vertices
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| matches!(v.local, BehaviorLocalAnchor::Control(_)))
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>();
                assert_eq!(controls.len(), 1, "one control in each traversal fixture");
                let control = controls[0];
                let baseline = vertices[control].may_failure.clone();
                let expected_cases: &[RecoverableFailureIdentity] = match primitive {
                    PrimitiveId::OptionMap => &[],
                    PrimitiveId::VectorMap => &[RecoverableFailureIdentity::AllocationFailure],
                    _ => unreachable!(),
                };
                assert_eq!(baseline.known_cases.as_ref(), expected_cases);
                assert_eq!(baseline.contains_unknown, open);
                let other_vertices = vertices
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != control)
                    .map(|(i, v)| (i, v.clone()))
                    .collect::<Vec<_>>();
                let control_summary = vertices[control].refined_summary_bytes.clone();
                let control_endpoint = vertices[control].endpoint_outcome_bytes.clone();
                let control_coordinate = vertices[control].coordinate.clone();
                match mode {
                    UNCHANGED => {}
                    DELETE_ALLOCATION => {
                        assert!(!open && primitive == PrimitiveId::VectorMap);
                        vertices[control].may_failure.known_cases = Box::new([]);
                    }
                    ADD_OVERFLOW => {
                        assert!(!open && primitive == PrimitiveId::OptionMap);
                        // IntegerOverflow is absent from this control's source.
                        vertices[control].may_failure.known_cases =
                            vec![RecoverableFailureIdentity::IntegerOverflow].into_boxed_slice();
                    }
                    ADD_UNKNOWN => {
                        assert!(!baseline.contains_unknown);
                        vertices[control].may_failure.contains_unknown = true;
                    }
                    DELETE_UNKNOWN => {
                        assert!(baseline.contains_unknown);
                        vertices[control].may_failure.contains_unknown = false;
                    }
                    _ => unreachable!(),
                }
                for (i, original) in other_vertices {
                    assert_eq!(
                        vertices[i], original,
                        "callable and other vertices unchanged"
                    );
                }
                assert_eq!(vertices[control].refined_summary_bytes, control_summary);
                assert_eq!(vertices[control].endpoint_outcome_bytes, control_endpoint);
                assert_eq!(vertices[control].coordinate, control_coordinate);
                // A fresh view is derived by V4KernelSource from the original EA-3E
                // equations. The retained view uses the tampered reconstructed row.
                let source = V4KernelSource::new(&ea3e, &vertices, &edges, &mut meter).unwrap();
                let mut backend = V4Backend { meter: &mut meter };
                let result = kernel::complete(&source, &mut backend).map_err(v4_kernel_error);
                if mode == UNCHANGED {
                    assert!(result.is_ok(), "untampered control must complete");
                } else {
                    assert!(matches!(result, Err(Ea4bError::MayFailureIndexMismatch)));
                }
            }
        }
    }
}

#[cfg(test)]
mod g2_geometry_tests {
    use super::*;
    #[test]
    fn passive_buffer_hooks_preserve_original_wrapper_geometry() {
        assert_eq!(
            std::mem::size_of::<V4Bytes>(),
            std::mem::size_of::<Vec<u8>>()
        );
        assert_eq!(
            std::mem::align_of::<V4Bytes>(),
            std::mem::align_of::<Vec<u8>>()
        );
        assert_eq!(
            std::mem::size_of::<V4Buffer<u32>>(),
            std::mem::size_of::<Vec<u32>>()
        );
        assert_eq!(
            std::mem::align_of::<V4Buffer<u32>>(),
            std::mem::align_of::<Vec<u32>>()
        );
        assert_eq!(
            std::mem::size_of::<V4Buffer<V4Bytes>>(),
            std::mem::size_of::<Vec<V4Bytes>>()
        );
    }
}

#[cfg(test)]
mod p0_s1_failure_bytes_tests {
    use super::*;

    #[test]
    fn old_failure_bytes_and_unknown_flag_are_preserved() {
        use RecoverableFailureIdentity as F;
        let index = DefinitionMayFailureIndex {
            known_cases: vec![
                F::IntegerOverflow,
                F::IntegerDivisionByZero,
                F::InvalidBounds,
                F::AllocationFailure,
            ]
            .into_boxed_slice(),
            contains_unknown: true,
        };
        assert_eq!(failure_bytes(&index).as_ref(), &[1, 2, 3, 4]);
        assert!(index.contains_unknown);
        assert_eq!(index.known_cases.len(), 4);
    }

    #[test]
    fn unsupported_failure_is_propagated_without_a_fabricated_byte() {
        // R4's fifth production failure case has been removed. Refusal now
        // occurs at the typed source gate, before this four-case EA serializer.
        use crate::pcg::private_p0_s1::{PrivateP0BindingIdentity, PrivateP0S1Operation};
        let mut bound = crate::pcg::arena::BoundGraph::new();
        let id = bound.add_node(
            crate::pcg::bound_node::BoundNode::HIR(crate::pcg::types::Intrinsic::PrivateP0(
                PrivateP0BindingIdentity::Resolved(PrivateP0S1Operation::NewZero),
            )),
            crate::pcg::arena::SourceAnchor::Synthetic,
        );
        bound.mark_as_root(id);
        let error = crate::compiler::private_p0_s1::check_production_bound(&bound).unwrap_err();
        assert!(
            error
                .downcast_ref::<crate::compiler::errors::PrivateP0ProductionGateError>()
                .is_some()
        );
        let index = DefinitionMayFailureIndex {
            known_cases: vec![
                RecoverableFailureIdentity::IntegerOverflow,
                RecoverableFailureIdentity::AllocationFailure,
            ]
            .into_boxed_slice(),
            contains_unknown: false,
        };
        assert_eq!(failure_bytes(&index).as_ref(), &[1, 4]);
        assert!(!index.contains_unknown);
    }
}
