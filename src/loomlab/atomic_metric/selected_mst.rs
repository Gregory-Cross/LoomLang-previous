use crate::loomlab::atomic_metric::{CanonicalEdgeId, TspExecutorInstance};
use crate::loomlab::fingerprint::{StableArtifactHash, StableFingerprint, semantic_identity};
use crate::loomlab::metrics::WorkUnits;
use crate::loomlab::representation::MinimumSpanningTree;
use crate::loomlab::tsp::{graph_from_matrix, minimum_spanning_tree};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct StableAlgorithmId(pub StableFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct StableTieBreakRuleId(pub StableFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepresentativeDependence {
    IsomorphismInvariant,
    DeterministicRepresentativeDependent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct SelectedMstProvenance {
    pub artifact_fingerprint: StableArtifactHash,
    pub construction_algorithm: StableAlgorithmId,
    pub tie_break_rule: StableTieBreakRuleId,
    pub representative_dependence: RepresentativeDependence,
}

impl SelectedMstProvenance {
    pub fn current_prim(artifact_fingerprint: StableArtifactHash) -> Self {
        Self {
            artifact_fingerprint,
            construction_algorithm: StableAlgorithmId(semantic_identity(
                "loom.lab.algorithm",
                "deterministic-selected-prim-v1",
            )),
            tie_break_rule: StableTieBreakRuleId(semantic_identity(
                "loom.lab.tie-break",
                "edge-weight-left-city-right-city-v1",
            )),
            representative_dependence:
                RepresentativeDependence::DeterministicRepresentativeDependent,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DensePairTable<T> {
    city_count: u16,
    values: Box<[T]>,
}

impl<T> DensePairTable<T> {
    pub fn get(&self, left: u16, right: u16) -> Option<&T> {
        let n = usize::from(self.city_count);
        let left = usize::from(left);
        let right = usize::from(right);
        (left < n && right < n).then(|| &self.values[left * n + right])
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SelectedMstPathIndex {
    pub path_weight: DensePairTable<u64>,
    pub path_hops: DensePairTable<u16>,
    pub maximum_edge_weight: DensePairTable<u64>,
    pub selected_edge: DensePairTable<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeterministicSelectedMinimumSpanningTree {
    pub instance: crate::loomlab::fingerprint::StableExecutorInstanceFingerprint,
    pub tree: MinimumSpanningTree,
    pub provenance: SelectedMstProvenance,
    pub paths: SelectedMstPathIndex,
    pub construction_work: WorkUnits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SelectedMstError {
    #[error("selected MST names a different instance or city count")]
    InstanceMismatch,
    #[error("selected MST edge set is not one connected acyclic spanning tree")]
    InvalidTree,
    #[error("selected MST edge weight does not match the source distance matrix")]
    EdgeWeightMismatch,
    #[error("selected MST total or path arithmetic overflowed")]
    WeightOverflow,
    #[error("selected tree violates the MST cycle property")]
    MinimumPropertyViolation,
    #[error("an isomorphism-invariant representative failed its relabeling audit")]
    RelabelingInvariantViolation,
}

/// Implements `impl:LAB-ATOMIC-SELECTED-MST-PROVENANCE` and
/// `impl:LAB-ATOMIC-SELECTED-MST-PATH-INDEX`.
impl DeterministicSelectedMinimumSpanningTree {
    pub fn current_prim(instance: &TspExecutorInstance) -> Result<Self, SelectedMstError> {
        let tree = minimum_spanning_tree(&graph_from_matrix(&instance.matrix))
            .map_err(|_| SelectedMstError::InvalidTree)?;
        let provenance = SelectedMstProvenance::current_prim(tree.content_hash);
        Self::build(instance, tree, provenance)
    }

    pub(crate) fn build(
        instance: &TspExecutorInstance,
        tree: MinimumSpanningTree,
        provenance: SelectedMstProvenance,
    ) -> Result<Self, SelectedMstError> {
        let n = instance.city_count();
        if usize::from(tree.city_count) != n
            || tree.edges.len() + 1 != n
            || provenance.artifact_fingerprint != tree.content_hash
        {
            return Err(SelectedMstError::InstanceMismatch);
        }
        let mut adjacency = vec![Vec::<(usize, u64)>::new(); n];
        let mut selected = vec![false; n * n];
        let mut total = 0_u64;
        let mut work = 0_u64;
        for edge in &tree.edges {
            work += 1;
            let left = usize::from(edge.left);
            let right = usize::from(edge.right);
            if left >= n || right >= n || left == right || selected[left * n + right] {
                return Err(SelectedMstError::InvalidTree);
            }
            if instance.edge_cost(
                CanonicalEdgeId::new(edge.left, edge.right).ok_or(SelectedMstError::InvalidTree)?,
            ) != Some(edge.weight)
            {
                return Err(SelectedMstError::EdgeWeightMismatch);
            }
            total = total
                .checked_add(edge.weight)
                .ok_or(SelectedMstError::WeightOverflow)?;
            selected[left * n + right] = true;
            selected[right * n + left] = true;
            adjacency[left].push((right, edge.weight));
            adjacency[right].push((left, edge.weight));
        }
        if total != tree.total_weight {
            return Err(SelectedMstError::WeightOverflow);
        }

        let mut path_weight = vec![0_u64; n * n];
        let mut path_hops = vec![0_u16; n * n];
        let mut maximum_edge_weight = vec![0_u64; n * n];
        for source in 0..n {
            let mut visited = vec![false; n];
            let mut stack = vec![(source, source, 0_u64, 0_u16, 0_u64)];
            while let Some((node, parent, weight, hops, maximum)) = stack.pop() {
                work += 1;
                if visited[node] {
                    return Err(SelectedMstError::InvalidTree);
                }
                visited[node] = true;
                path_weight[source * n + node] = weight;
                path_hops[source * n + node] = hops;
                maximum_edge_weight[source * n + node] = maximum;
                for &(next, edge_weight) in &adjacency[node] {
                    if next == parent {
                        continue;
                    }
                    stack.push((
                        next,
                        node,
                        weight
                            .checked_add(edge_weight)
                            .ok_or(SelectedMstError::WeightOverflow)?,
                        hops.checked_add(1)
                            .ok_or(SelectedMstError::WeightOverflow)?,
                        maximum.max(edge_weight),
                    ));
                }
            }
            if visited.iter().any(|visited| !visited) {
                return Err(SelectedMstError::InvalidTree);
            }
        }
        for edge in &instance.canonical_edges {
            work += 1;
            let weight = instance
                .edge_cost(*edge)
                .ok_or(SelectedMstError::InvalidTree)?;
            let maximum = maximum_edge_weight[usize::from(edge.left) * n + usize::from(edge.right)];
            if weight < maximum {
                return Err(SelectedMstError::MinimumPropertyViolation);
            }
        }
        Ok(Self {
            instance: instance.stable_fingerprint,
            tree,
            provenance,
            paths: SelectedMstPathIndex {
                path_weight: DensePairTable {
                    city_count: n as u16,
                    values: path_weight.into_boxed_slice(),
                },
                path_hops: DensePairTable {
                    city_count: n as u16,
                    values: path_hops.into_boxed_slice(),
                },
                maximum_edge_weight: DensePairTable {
                    city_count: n as u16,
                    values: maximum_edge_weight.into_boxed_slice(),
                },
                selected_edge: DensePairTable {
                    city_count: n as u16,
                    values: selected.into_boxed_slice(),
                },
            },
            construction_work: WorkUnits(work),
        })
    }

    pub fn audit_relabeling_claim(&self, equivariant: bool) -> Result<(), SelectedMstError> {
        if self.provenance.representative_dependence
            == RepresentativeDependence::IsomorphismInvariant
            && !equivariant
        {
            return Err(SelectedMstError::RelabelingInvariantViolation);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;
    use crate::loomlab::tsp::{graph_from_matrix, minimum_spanning_tree};

    fn instance() -> TspExecutorInstance {
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            upper_triangle: Box::new([1, 1, 2, 1, 2, 1]),
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "selected-mst")),
        })
        .unwrap()
    }

    #[test]
    fn selected_mst_path_index_is_exact_and_records_representative_dependence() {
        let instance = instance();
        let tree = minimum_spanning_tree(&graph_from_matrix(&instance.matrix)).unwrap();
        let selected = DeterministicSelectedMinimumSpanningTree::build(
            &instance,
            tree.clone(),
            SelectedMstProvenance::current_prim(tree.content_hash),
        )
        .unwrap();
        assert_eq!(
            selected.provenance.representative_dependence,
            RepresentativeDependence::DeterministicRepresentativeDependent
        );
        assert_eq!(selected.paths.path_hops.get(1, 3), Some(&3));
        assert_eq!(selected.paths.path_weight.get(1, 3), Some(&3));
        assert_eq!(selected.paths.maximum_edge_weight.get(1, 3), Some(&1));
        assert!(selected.construction_work.0 > 0);
        selected.audit_relabeling_claim(false).unwrap();
    }

    #[test]
    fn invalid_tree_weight_and_minimum_property_fail_closed() {
        let instance = instance();
        let tree = minimum_spanning_tree(&graph_from_matrix(&instance.matrix)).unwrap();
        let mut wrong_weight = tree.clone();
        wrong_weight.edges[0].weight += 1;
        assert_eq!(
            DeterministicSelectedMinimumSpanningTree::build(
                &instance,
                wrong_weight,
                SelectedMstProvenance::current_prim(tree.content_hash),
            ),
            Err(SelectedMstError::EdgeWeightMismatch)
        );

        let mut nonminimum = tree.clone();
        nonminimum.edges = Box::new([
            crate::loomlab::representation::WeightedEdge {
                left: 0,
                right: 3,
                weight: 2,
            },
            crate::loomlab::representation::WeightedEdge {
                left: 1,
                right: 2,
                weight: 1,
            },
            crate::loomlab::representation::WeightedEdge {
                left: 2,
                right: 3,
                weight: 1,
            },
        ]);
        nonminimum.total_weight = 4;
        nonminimum.content_hash = crate::loomlab::tsp::hash_graph(4, &nonminimum.edges);
        assert_eq!(
            DeterministicSelectedMinimumSpanningTree::build(
                &instance,
                nonminimum.clone(),
                SelectedMstProvenance::current_prim(nonminimum.content_hash),
            ),
            Err(SelectedMstError::MinimumPropertyViolation)
        );
    }
}
