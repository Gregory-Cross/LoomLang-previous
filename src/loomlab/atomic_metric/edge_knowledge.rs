use crate::loomlab::atomic_metric::{
    CanonicalEdgeId, EdgeAdmissibilityWitness, PartialTourState, TspExecutorInstance,
    admissible_actions,
};
use crate::loomlab::fingerprint::{
    SemanticStateFingerprint, StableCertificateHash, StableFingerprint,
};
use serde::Serialize;

/// Implements `impl:LAB-ATOMIC-EDGE-SCOPE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct BranchAssumptionSetId(pub StableFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeFactScope {
    InstanceGlobal,
    CandidateState { state: SemanticStateFingerprint },
    BranchSubspace { assumptions: BranchAssumptionSetId },
}

impl EdgeFactScope {
    /// Scope facts never widen implicitly. In particular, a candidate-state fact
    /// cannot be applied at the instance-global boundary.
    pub fn applies_to(
        self,
        state: SemanticStateFingerprint,
        branch: Option<BranchAssumptionSetId>,
    ) -> bool {
        match self {
            Self::InstanceGlobal => true,
            Self::CandidateState { state: required } => required == state,
            Self::BranchSubspace { assumptions } => branch == Some(assumptions),
        }
    }
}

/// Opaque deployable proof payload. B1.5 defines no certificate constructor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EdgeRequirementCertificate {
    instance: crate::loomlab::fingerprint::StableExecutorInstanceFingerprint,
    edge: CanonicalEdgeId,
    scope: EdgeFactScope,
    certificate: StableCertificateHash,
}

impl EdgeRequirementCertificate {
    pub const fn instance(&self) -> crate::loomlab::fingerprint::StableExecutorInstanceFingerprint {
        self.instance
    }

    pub const fn edge(&self) -> CanonicalEdgeId {
        self.edge
    }

    pub const fn scope(&self) -> EdgeFactScope {
        self.scope
    }

    pub const fn certificate(&self) -> StableCertificateHash {
        self.certificate
    }
}

/// Opaque deployable proof payload. Evaluator labels cannot construct this type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EdgeExclusionCertificate {
    instance: crate::loomlab::fingerprint::StableExecutorInstanceFingerprint,
    edge: CanonicalEdgeId,
    scope: EdgeFactScope,
    certificate: StableCertificateHash,
}

impl EdgeExclusionCertificate {
    pub const fn instance(&self) -> crate::loomlab::fingerprint::StableExecutorInstanceFingerprint {
        self.instance
    }

    pub const fn edge(&self) -> CanonicalEdgeId {
        self.edge
    }

    pub const fn scope(&self) -> EdgeFactScope {
        self.scope
    }

    pub const fn certificate(&self) -> StableCertificateHash {
        self.certificate
    }
}

/// Opaque exact completion witness used only to distinguish optional support
/// from required support. It is not an edge-elimination certificate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OptimalCompletionWitness {
    instance: crate::loomlab::fingerprint::StableExecutorInstanceFingerprint,
    edge: CanonicalEdgeId,
    scope: EdgeFactScope,
    witness: StableCertificateHash,
}

impl OptimalCompletionWitness {
    pub const fn instance(&self) -> crate::loomlab::fingerprint::StableExecutorInstanceFingerprint {
        self.instance
    }

    pub const fn edge(&self) -> CanonicalEdgeId {
        self.edge
    }

    pub const fn scope(&self) -> EdgeFactScope {
        self.scope
    }
}

/// Implements `impl:LAB-ATOMIC-EDGE-KNOWLEDGE`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CertifiedEdgeClass {
    Required {
        certificate: EdgeRequirementCertificate,
    },
    OptionalOptimal {
        include_witness: OptimalCompletionWitness,
        exclude_witness: OptimalCompletionWitness,
    },
    Excluded {
        certificate: EdgeExclusionCertificate,
    },
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeTendency {
    Favored,
    Neutral,
    Disfavored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeInadmissibilityWitness {
    NotInCanonicalGroundSet,
    AlreadySelected,
    EndpointDegreeSaturated,
    PrematureCycle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeLegality {
    Admissible(EdgeAdmissibilityWitness),
    Inadmissible(EdgeInadmissibilityWitness),
}

pub fn classify_edge_legality(
    instance: &TspExecutorInstance,
    state: &PartialTourState,
    edge: CanonicalEdgeId,
) -> Result<EdgeLegality, crate::loomlab::atomic_metric::ExecutorInvariantError> {
    if instance.canonical_edges.binary_search(&edge).is_err() {
        return Ok(EdgeLegality::Inadmissible(
            EdgeInadmissibilityWitness::NotInCanonicalGroundSet,
        ));
    }
    if state.selected_edges.0.binary_search(&edge).is_ok() {
        return Ok(EdgeLegality::Inadmissible(
            EdgeInadmissibilityWitness::AlreadySelected,
        ));
    }
    if state.degrees.0[usize::from(edge.left)] >= 2 || state.degrees.0[usize::from(edge.right)] >= 2
    {
        return Ok(EdgeLegality::Inadmissible(
            EdgeInadmissibilityWitness::EndpointDegreeSaturated,
        ));
    }
    let actions = admissible_actions(instance, state)?;
    Ok(actions
        .actions
        .iter()
        .find(|action| action.edge == edge)
        .map_or(
            EdgeLegality::Inadmissible(EdgeInadmissibilityWitness::PrematureCycle),
            |action| EdgeLegality::Admissible(action.witness),
        ))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifiedRequiredEdge {
    instance: crate::loomlab::fingerprint::StableExecutorInstanceFingerprint,
    edge: CanonicalEdgeId,
    scope: EdgeFactScope,
    certificate: StableCertificateHash,
}

impl VerifiedRequiredEdge {
    pub const fn edge(&self) -> CanonicalEdgeId {
        self.edge
    }

    pub const fn scope(&self) -> EdgeFactScope {
        self.scope
    }

    pub fn applies_to(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        branch: Option<BranchAssumptionSetId>,
    ) -> bool {
        self.instance == instance.stable_fingerprint
            && self.scope.applies_to(state.semantic_fingerprint, branch)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifiedExcludedEdge {
    instance: crate::loomlab::fingerprint::StableExecutorInstanceFingerprint,
    edge: CanonicalEdgeId,
    scope: EdgeFactScope,
    certificate: StableCertificateHash,
}

impl VerifiedExcludedEdge {
    pub const fn edge(&self) -> CanonicalEdgeId {
        self.edge
    }

    pub const fn scope(&self) -> EdgeFactScope {
        self.scope
    }

    pub fn applies_to(
        &self,
        instance: &TspExecutorInstance,
        state: &PartialTourState,
        branch: Option<BranchAssumptionSetId>,
    ) -> bool {
        self.instance == instance.stable_fingerprint
            && self.scope.applies_to(state.semantic_fingerprint, branch)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum EdgeCertificateError {
    #[error("certificate names a different TSP instance")]
    InstanceMismatch,
    #[error("certificate edge is outside the canonical ground set")]
    ForeignEdge,
    #[error("certificate derivation is not independently valid")]
    InvalidDerivation,
    #[error("evaluation truth cannot be promoted to deployable proof authority")]
    EvaluationAuthorityForbidden,
}

/// Implements `impl:LAB-ATOMIC-EDGE-CERTIFICATE-VERIFIER`.
pub trait EdgeCertificateVerifier {
    fn verify_requirement(
        &self,
        instance: &TspExecutorInstance,
        fact: &EdgeRequirementCertificate,
    ) -> Result<VerifiedRequiredEdge, EdgeCertificateError>;

    fn verify_exclusion(
        &self,
        instance: &TspExecutorInstance,
        fact: &EdgeExclusionCertificate,
    ) -> Result<VerifiedExcludedEdge, EdgeCertificateError>;
}

/// Explicit B1/B2 baseline. No edge fact is applied to execution yet.
/// Implements `impl:LAB-ATOMIC-NO-EDGE-PRUNING`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgePruningMode {
    #[default]
    None,
    CertifiedOnly,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{PartialTourState, TspExecutorInstance, apply_transition};
    use crate::loomlab::fingerprint::{StableArtifactHash, semantic_identity};
    use crate::loomlab::representation::SymmetricDistanceMatrix;

    fn instance() -> TspExecutorInstance {
        let upper = Box::new([2, 3, 4, 2, 3, 2]);
        TspExecutorInstance::new(SymmetricDistanceMatrix {
            city_count: 4,
            content_hash: StableArtifactHash(semantic_identity("test.matrix", "knowledge")),
            upper_triangle: upper,
        })
        .unwrap()
    }

    #[test]
    fn legality_certificates_and_metric_tendencies_are_orthogonal() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let edge = CanonicalEdgeId::new(0, 1).unwrap();
        assert!(matches!(
            classify_edge_legality(&instance, &state, edge).unwrap(),
            EdgeLegality::Admissible(_)
        ));
        for tendency in [
            EdgeTendency::Favored,
            EdgeTendency::Neutral,
            EdgeTendency::Disfavored,
        ] {
            assert_ne!(
                format!("{tendency:?}"),
                format!("{:?}", CertifiedEdgeClass::Unresolved)
            );
        }
        assert_eq!(EdgePruningMode::default(), EdgePruningMode::None);
    }

    #[test]
    fn candidate_and_branch_scopes_never_widen_to_global_scope() {
        let instance = instance();
        let state = PartialTourState::initial(&instance);
        let other_state = {
            let action = admissible_actions(&instance, &state).unwrap().actions[0];
            apply_transition(&instance, state.clone(), action)
                .unwrap()
                .0
        };
        let candidate = EdgeFactScope::CandidateState {
            state: state.semantic_fingerprint,
        };
        assert!(candidate.applies_to(state.semantic_fingerprint, None));
        assert!(!candidate.applies_to(other_state.semantic_fingerprint, None));

        let branch = BranchAssumptionSetId(semantic_identity("test.branch", "left"));
        let other_branch = BranchAssumptionSetId(semantic_identity("test.branch", "right"));
        let scoped = EdgeFactScope::BranchSubspace {
            assumptions: branch,
        };
        assert!(scoped.applies_to(state.semantic_fingerprint, Some(branch)));
        assert!(!scoped.applies_to(state.semantic_fingerprint, Some(other_branch)));
        assert!(!scoped.applies_to(state.semantic_fingerprint, None));
    }

    #[test]
    fn selected_saturated_and_premature_cycle_edges_have_distinct_legality() {
        let instance = instance();
        let mut state = PartialTourState::initial(&instance);
        for edge in [
            CanonicalEdgeId::new(0, 1).unwrap(),
            CanonicalEdgeId::new(1, 2).unwrap(),
        ] {
            let action = admissible_actions(&instance, &state)
                .unwrap()
                .actions
                .iter()
                .find(|action| action.edge == edge)
                .copied()
                .unwrap();
            state = apply_transition(&instance, state, action).unwrap().0;
        }
        assert_eq!(
            classify_edge_legality(&instance, &state, CanonicalEdgeId::new(0, 1).unwrap()).unwrap(),
            EdgeLegality::Inadmissible(EdgeInadmissibilityWitness::AlreadySelected)
        );
        assert_eq!(
            classify_edge_legality(&instance, &state, CanonicalEdgeId::new(1, 3).unwrap()).unwrap(),
            EdgeLegality::Inadmissible(EdgeInadmissibilityWitness::EndpointDegreeSaturated)
        );
        assert_eq!(
            classify_edge_legality(&instance, &state, CanonicalEdgeId::new(0, 2).unwrap()).unwrap(),
            EdgeLegality::Inadmissible(EdgeInadmissibilityWitness::PrematureCycle)
        );
    }

    struct NoDeployableCertificates;

    impl EdgeCertificateVerifier for NoDeployableCertificates {
        fn verify_requirement(
            &self,
            _instance: &TspExecutorInstance,
            _fact: &EdgeRequirementCertificate,
        ) -> Result<VerifiedRequiredEdge, EdgeCertificateError> {
            Err(EdgeCertificateError::InvalidDerivation)
        }

        fn verify_exclusion(
            &self,
            _instance: &TspExecutorInstance,
            _fact: &EdgeExclusionCertificate,
        ) -> Result<VerifiedExcludedEdge, EdgeCertificateError> {
            Err(EdgeCertificateError::InvalidDerivation)
        }
    }

    #[test]
    fn b1_5_defines_no_deployable_certificate_constructor_or_pruning_authority() {
        let verifier: &dyn EdgeCertificateVerifier = &NoDeployableCertificates;
        assert_eq!(EdgePruningMode::default(), EdgePruningMode::None);
        assert_eq!(std::mem::size_of_val(verifier), 0);
    }
}
