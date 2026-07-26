use crate::loomlab::error::RepresentationError;
use crate::loomlab::fingerprint::{
    StableArtifactHash, StableFingerprint, StableHashWriter, StableRepresentationGraphHash,
    StableRepresentationHash, StableRepresentationSchemaFingerprint,
};
use crate::loomlab::ids::{RepresentationEdgeId, RepresentationInstanceId, RepresentationSchemaId};
use crate::loomlab::representation::artifact::RepresentationArtifactRef;
use crate::loomlab::representation::relation::{RepresentationEdge, RepresentationRelation};
use crate::loomlab::representation::schema::{ObjectiveDefinition, OptimizationProblemDescriptor};
use crate::loomlab::representation::witness::{
    ProvenanceInputKind, RepresentationAdmission, RepresentationProvenance, RepresentationWitness,
};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepresentationInstance {
    pub schema: RepresentationSchemaId,
    pub schema_fingerprint: StableRepresentationSchemaFingerprint,
    pub artifact: RepresentationArtifactRef,
    pub artifact_hash: StableArtifactHash,
    pub stable_hash: StableRepresentationHash,
    pub admission: RepresentationAdmission,
    pub provenance: RepresentationProvenance,
}

impl RepresentationInstance {
    pub fn canonical_hash(
        schema: StableRepresentationSchemaFingerprint,
        artifact: StableArtifactHash,
        admission: &RepresentationAdmission,
    ) -> StableRepresentationHash {
        let mut writer = crate::loomlab::fingerprint::writer("loom.lab.representation-instance");
        schema.0.write_canonical(&mut writer);
        artifact.0.write_canonical(&mut writer);
        write_admission(admission, &mut writer);
        StableRepresentationHash(writer.finish())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepresentationGraphBudget {
    pub max_views: usize,
    pub max_edges: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepresentationSearchStopReason {
    CatalogFixpointReached,
    ViewBudgetReached,
    EdgeBudgetReached,
    AdapterExecutionBudgetReached,
    DepthBudgetReached,
    ElapsedLimitReached,
}

/// Implements `impl:LAB-REP-GRAPH`.
pub struct RepresentationGraph {
    pub problem: OptimizationProblemDescriptor,
    pub views: PrimaryMap<RepresentationInstanceId, RepresentationInstance>,
    pub edges: PrimaryMap<RepresentationEdgeId, RepresentationEdge>,
    pub outgoing: SecondaryMap<RepresentationInstanceId, SmallVec<[RepresentationEdgeId; 4]>>,
    pub incoming: SecondaryMap<RepresentationInstanceId, SmallVec<[RepresentationEdgeId; 4]>>,
    dedup: BTreeMap<
        (StableRepresentationSchemaFingerprint, StableArtifactHash),
        RepresentationInstanceId,
    >,
}

impl RepresentationGraph {
    pub fn new(problem: OptimizationProblemDescriptor) -> Self {
        Self {
            problem,
            views: PrimaryMap::new(),
            edges: PrimaryMap::new(),
            outgoing: SecondaryMap::new(),
            incoming: SecondaryMap::new(),
            dedup: BTreeMap::new(),
        }
    }

    /// Implements `impl:LAB-REP-BUDGET`.
    pub fn insert_view(
        &mut self,
        view: RepresentationInstance,
        budget: RepresentationGraphBudget,
    ) -> Result<(RepresentationInstanceId, bool), RepresentationSearchStopReason> {
        if let Some(existing) = self
            .dedup
            .get(&(view.schema_fingerprint, view.artifact_hash))
        {
            return Ok((*existing, false));
        }
        if self.views.len() >= budget.max_views {
            return Err(RepresentationSearchStopReason::ViewBudgetReached);
        }
        let id = self.views.push(view);
        let inserted = &self.views[id];
        self.dedup
            .insert((inserted.schema_fingerprint, inserted.artifact_hash), id);
        self.outgoing[id] = SmallVec::new();
        self.incoming[id] = SmallVec::new();
        Ok((id, true))
    }

    pub fn insert_edge(
        &mut self,
        edge: RepresentationEdge,
        budget: RepresentationGraphBudget,
    ) -> Result<RepresentationEdgeId, RepresentationError> {
        if self.edges.len() >= budget.max_edges {
            return Err(RepresentationError::AdapterValidation {
                adapter: edge.adapter_fingerprint,
                reason: "edge budget reached".into(),
            });
        }
        if self.views.get(edge.source).is_none() || self.views.get(edge.target).is_none() {
            return Err(RepresentationError::MissingEndpoint);
        }
        validate_relation(&edge.relation, &edge.witness)?;
        let source = edge.source;
        let target = edge.target;
        let id = self.edges.push(edge);
        self.outgoing[source].push(id);
        self.incoming[target].push(id);
        Ok(id)
    }

    /// Implements `impl:LAB-REP-DETERMINISM`.
    pub fn stable_hash(&self) -> StableRepresentationGraphHash {
        let mut writer = crate::loomlab::fingerprint::writer("loom.lab.representation-graph");
        self.problem
            .family_fingerprint
            .0
            .write_canonical(&mut writer);
        self.problem.instance_hash.0.write_canonical(&mut writer);
        self.problem
            .instance_schema_fingerprint
            .0
            .write_canonical(&mut writer);
        self.problem
            .feasible_solution_schema_fingerprint
            .0
            .write_canonical(&mut writer);
        write_objective(&self.problem.objective, &mut writer);
        let mut views = self
            .views
            .values()
            .map(|view| view.stable_hash)
            .collect::<Vec<_>>();
        views.sort_unstable();
        writer.write_len(views.len());
        for view in views {
            view.0.write_canonical(&mut writer);
        }
        let mut edges = self.edges.values().map(edge_hash).collect::<Vec<_>>();
        edges.sort_unstable();
        writer.write_len(edges.len());
        for edge in edges {
            edge.write_canonical(&mut writer);
        }
        StableRepresentationGraphHash(writer.finish())
    }

    pub fn validate(&self) -> Result<(), RepresentationError> {
        let known = self
            .views
            .values()
            .map(|view| view.stable_hash)
            .collect::<BTreeSet<_>>();
        for (id, view) in self.views.iter() {
            if view.stable_hash
                != RepresentationInstance::canonical_hash(
                    view.schema_fingerprint,
                    view.artifact_hash,
                    &view.admission,
                )
            {
                return Err(RepresentationError::InvalidStableFingerprint);
            }
            if view
                .provenance
                .inputs
                .iter()
                .any(|input| input.kind == ProvenanceInputKind::OracleOnly)
            {
                return Err(RepresentationError::OracleDataLeak);
            }
            for parent in &view.provenance.parents {
                if !known.contains(parent) {
                    return Err(RepresentationError::MissingProvenanceParent(*parent));
                }
            }
            for edge in &self.outgoing[id] {
                if self.edges.get(*edge).is_none_or(|edge| edge.source != id) {
                    return Err(RepresentationError::MalformedAdjacency);
                }
            }
            for edge in &self.incoming[id] {
                if self.edges.get(*edge).is_none_or(|edge| edge.target != id) {
                    return Err(RepresentationError::MalformedAdjacency);
                }
            }
        }
        for edge in self.edges.values() {
            validate_relation(&edge.relation, &edge.witness)?;
        }
        Ok(())
    }
}

fn validate_relation(
    relation: &RepresentationRelation,
    witness: &RepresentationWitness,
) -> Result<(), RepresentationError> {
    match (relation, witness) {
        (
            RepresentationRelation::ExactIsomorphism { .. },
            RepresentationWitness::RoundTrip { .. },
        )
        | (
            RepresentationRelation::LosslessEmbedding { .. },
            RepresentationWitness::Reconstruction { .. },
        )
        | (RepresentationRelation::Enrichment { .. }, RepresentationWitness::LawSet { .. })
        | (
            RepresentationRelation::DerivedView { .. },
            RepresentationWitness::Construction { .. },
        )
        | (RepresentationRelation::Relaxation { .. }, RepresentationWitness::Construction { .. })
        | (
            RepresentationRelation::ApproximateEmbedding { .. },
            RepresentationWitness::Distortion { .. },
        )
        | (
            RepresentationRelation::SolutionSpaceView { .. },
            RepresentationWitness::SolutionCorrespondence { .. },
        ) => {}
        (RepresentationRelation::ExactIsomorphism { .. }, _) => {
            return Err(RepresentationError::MissingInverseWitness);
        }
        (RepresentationRelation::LosslessEmbedding { .. }, _) => {
            return Err(RepresentationError::MissingReconstructionWitness);
        }
        (RepresentationRelation::ApproximateEmbedding { .. }, _) => {
            return Err(RepresentationError::MissingDistortionWitness);
        }
        (RepresentationRelation::SolutionSpaceView { .. }, _) => {
            return Err(RepresentationError::MissingCorrespondenceWitness);
        }
        (_, _) => {
            return Err(RepresentationError::AdapterValidation {
                adapter: crate::loomlab::fingerprint::StableAdapterFingerprint(StableFingerprint(
                    [0; 4],
                )),
                reason: "relation and witness kinds differ".into(),
            });
        }
    }
    if matches!(
        relation,
        RepresentationRelation::Relaxation {
            forgotten_constraints,
            ..
        } if forgotten_constraints.is_empty()
    ) {
        return Err(RepresentationError::EmptyRelaxation);
    }
    Ok(())
}

fn edge_hash(edge: &RepresentationEdge) -> StableFingerprint {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.representation-edge");
    edge.source_hash.0.write_canonical(&mut writer);
    edge.target_hash.0.write_canonical(&mut writer);
    edge.adapter_fingerprint.0.write_canonical(&mut writer);
    write_relation(&edge.relation, &mut writer);
    write_witness(&edge.witness, &mut writer);
    writer.finish()
}

fn write_objective(objective: &ObjectiveDefinition, writer: &mut StableHashWriter) {
    match objective {
        ObjectiveDefinition::MinimizeTourCost => writer.write_u8(0),
        ObjectiveDefinition::MinimizeNamedIntegerMeasure { name } => {
            writer.write_u8(1);
            writer.write_str(name);
        }
    }
}

fn write_admission(admission: &RepresentationAdmission, writer: &mut StableHashWriter) {
    writer.write_str(&format!("{admission:?}"));
}

fn write_relation(relation: &RepresentationRelation, writer: &mut StableHashWriter) {
    match relation {
        RepresentationRelation::ExactIsomorphism {
            inverse_adapter_fingerprint,
            ..
        } => {
            writer.write_u8(0);
            inverse_adapter_fingerprint.0.write_canonical(writer);
        }
        RepresentationRelation::LosslessEmbedding {
            reconstruction_adapter_fingerprint,
            ..
        } => {
            writer.write_u8(1);
            reconstruction_adapter_fingerprint.0.write_canonical(writer);
        }
        RepresentationRelation::Enrichment { added_properties } => {
            writer.write_u8(2);
            write_named_ids(added_properties, writer);
        }
        RepresentationRelation::DerivedView {
            derived_properties,
            forgotten_constraints,
        } => {
            writer.write_u8(3);
            write_named_ids(derived_properties, writer);
            write_named_ids(forgotten_constraints, writer);
        }
        RepresentationRelation::Relaxation {
            preserved_constraints,
            forgotten_constraints,
            bound_direction,
        } => {
            writer.write_u8(4);
            write_named_ids(preserved_constraints, writer);
            write_named_ids(forgotten_constraints, writer);
            writer.write_u8(match bound_direction {
                crate::loomlab::representation::relation::BoundDirection::LowerBound => 0,
                crate::loomlab::representation::relation::BoundDirection::UpperBound => 1,
            });
        }
        RepresentationRelation::ApproximateEmbedding {
            preserved_properties,
            distortion_witness,
        } => {
            writer.write_u8(5);
            write_named_ids(preserved_properties, writer);
            distortion_witness.0.write_canonical(writer);
        }
        RepresentationRelation::SolutionSpaceView {
            correspondence_witness,
        } => {
            writer.write_u8(6);
            correspondence_witness.0.write_canonical(writer);
        }
    }
}

fn write_named_ids<I>(items: &[(I, String)], writer: &mut StableHashWriter) {
    let mut names = items.iter().map(|(_, name)| name).collect::<Vec<_>>();
    names.sort_unstable();
    writer.write_len(names.len());
    for name in names {
        writer.write_str(name);
    }
}

fn write_witness(witness: &RepresentationWitness, writer: &mut StableHashWriter) {
    writer.write_str(&format!("{witness:?}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::*;
    use crate::loomlab::ids::*;
    use crate::loomlab::representation::artifact::ArtifactKind;
    use crate::loomlab::representation::schema::RepresentationSemanticRole;
    use crate::loomlab::representation::witness::RepresentationEvidence;
    use cranelift_entity::EntityRef;

    use crate::loomlab::representation::schema::RepresentationSchema;

    fn fp(domain: &'static str, name: &str) -> StableFingerprint {
        semantic_identity(domain, name)
    }

    fn problem(objective: ObjectiveDefinition) -> OptimizationProblemDescriptor {
        OptimizationProblemDescriptor {
            family: ProblemFamilyId::new(0),
            family_fingerprint: StableProblemFamilyFingerprint(fp("test.family", "tsp")),
            instance_hash: StableProblemHash(fp("test.problem", "matrix")),
            instance_schema: RepresentationSchemaId::new(0),
            instance_schema_fingerprint: StableRepresentationSchemaFingerprint(fp(
                "test.schema",
                "problem",
            )),
            feasible_solution_schema: RepresentationSchemaId::new(1),
            feasible_solution_schema_fingerprint: StableRepresentationSchemaFingerprint(fp(
                "test.schema",
                "tour",
            )),
            objective,
        }
    }

    fn view(schema_index: usize, schema_name: &str, artifact_name: &str) -> RepresentationInstance {
        let schema = StableRepresentationSchemaFingerprint(fp("test.schema", schema_name));
        let artifact = StableArtifactHash(fp("test.artifact", artifact_name));
        let admission = RepresentationAdmission::Admitted {
            evidence: RepresentationEvidence::ConstructionChecked,
        };
        RepresentationInstance {
            schema: RepresentationSchemaId::new(schema_index),
            schema_fingerprint: schema,
            artifact: RepresentationArtifactRef::DistanceMatrix(DistanceMatrixArtifactId::new(
                schema_index,
            )),
            artifact_hash: artifact,
            stable_hash: RepresentationInstance::canonical_hash(schema, artifact, &admission),
            admission,
            provenance: RepresentationProvenance::root(),
        }
    }

    #[test]
    fn exact_isomorphism_requires_an_inverse_round_trip_witness() {
        let relation = RepresentationRelation::ExactIsomorphism {
            inverse_adapter: RepresentationAdapterId::new(1),
            inverse_adapter_fingerprint: StableAdapterFingerprint(fp("test.adapter", "inverse")),
        };
        assert_eq!(
            validate_relation(
                &relation,
                &RepresentationWitness::Construction {
                    hash: StableWitnessHash(fp("test.witness", "wrong")),
                },
            ),
            Err(RepresentationError::MissingInverseWitness)
        );
    }

    #[test]
    fn relaxation_requires_named_forgotten_constraints() {
        let relation = RepresentationRelation::Relaxation {
            preserved_constraints: Box::new([]),
            forgotten_constraints: Box::new([]),
            bound_direction: crate::loomlab::representation::relation::BoundDirection::LowerBound,
        };
        assert_eq!(
            validate_relation(
                &relation,
                &RepresentationWitness::Construction {
                    hash: StableWitnessHash(fp("test.witness", "relax")),
                },
            ),
            Err(RepresentationError::EmptyRelaxation)
        );
    }

    #[test]
    fn approximation_requires_distortion_witness() {
        let relation = RepresentationRelation::ApproximateEmbedding {
            preserved_properties: Box::new([]),
            distortion_witness: StableWitnessHash(fp("test.witness", "distortion")),
        };
        assert_eq!(
            validate_relation(
                &relation,
                &RepresentationWitness::Construction {
                    hash: StableWitnessHash(fp("test.witness", "wrong")),
                },
            ),
            Err(RepresentationError::MissingDistortionWitness)
        );
    }

    #[test]
    fn duplicate_views_are_content_addressed_and_budget_failure_is_transactional() {
        let mut graph = RepresentationGraph::new(problem(ObjectiveDefinition::MinimizeTourCost));
        let budget = RepresentationGraphBudget {
            max_views: 1,
            max_edges: 0,
        };
        let first = graph
            .insert_view(view(0, "matrix", "same"), budget)
            .unwrap();
        let duplicate = graph
            .insert_view(view(99, "matrix", "same"), budget)
            .unwrap();
        assert_eq!(first.0, duplicate.0);
        assert!(!duplicate.1);
        assert_eq!(
            graph.insert_view(view(1, "graph", "other"), budget),
            Err(RepresentationSearchStopReason::ViewBudgetReached)
        );
        assert_eq!(graph.views.len(), 1);
        graph.validate().unwrap();
    }

    #[test]
    fn graph_hash_excludes_local_ids_and_insertion_order() {
        let budget = RepresentationGraphBudget {
            max_views: 4,
            max_edges: 4,
        };
        let mut left = RepresentationGraph::new(problem(ObjectiveDefinition::MinimizeTourCost));
        left.insert_view(view(0, "matrix", "a"), budget).unwrap();
        left.insert_view(view(1, "graph", "b"), budget).unwrap();
        let mut right = RepresentationGraph::new(problem(ObjectiveDefinition::MinimizeTourCost));
        right.insert_view(view(77, "graph", "b"), budget).unwrap();
        right.insert_view(view(99, "matrix", "a"), budget).unwrap();
        assert_eq!(left.stable_hash(), right.stable_hash());
    }

    #[test]
    fn problem_root_distinguishes_objective_over_identical_instance_data() {
        let tsp = RepresentationGraph::new(problem(ObjectiveDefinition::MinimizeTourCost));
        let mst =
            RepresentationGraph::new(problem(ObjectiveDefinition::MinimizeNamedIntegerMeasure {
                name: "spanning-tree-weight".into(),
            }));
        assert_ne!(tsp.stable_hash(), mst.stable_hash());
    }

    #[test]
    fn semantic_schema_and_rust_artifact_kind_are_independent() {
        let matrix = RepresentationSchema {
            stable_id: StableRepresentationSchemaFingerprint(fp("test.schema", "matrix")),
            name: "SymmetricDistanceMatrix".into(),
            value_space: ValueSpaceId::new(0),
            artifact_kind: ArtifactKind::DistanceMatrix,
            semantic_role: RepresentationSemanticRole::InstanceDataView,
            required_properties: Box::new(["symmetric".into()]),
        };
        let metric = RepresentationSchema {
            stable_id: StableRepresentationSchemaFingerprint(fp("test.schema", "metric")),
            name: "FiniteMetricSpace".into(),
            value_space: ValueSpaceId::new(0),
            artifact_kind: ArtifactKind::DistanceMatrix,
            semantic_role: RepresentationSemanticRole::EnrichedStructure,
            required_properties: Box::new(["triangle-inequality".into()]),
        };
        assert_eq!(matrix.artifact_kind, metric.artifact_kind);
        assert_ne!(matrix.stable_id, metric.stable_id);
    }

    #[test]
    fn oracle_provenance_and_forged_fingerprints_fail_closed() {
        let mut graph = RepresentationGraph::new(problem(ObjectiveDefinition::MinimizeTourCost));
        let budget = RepresentationGraphBudget {
            max_views: 2,
            max_edges: 0,
        };
        let mut leaked = view(0, "matrix", "a");
        leaked.provenance.inputs =
            Box::new([crate::loomlab::representation::witness::ProvenanceInput {
                kind: ProvenanceInputKind::OracleOnly,
                fingerprint: StableWitnessHash(fp("test.input", "oracle")),
            }]);
        graph.insert_view(leaked, budget).unwrap();
        assert_eq!(graph.validate(), Err(RepresentationError::OracleDataLeak));
    }
}
