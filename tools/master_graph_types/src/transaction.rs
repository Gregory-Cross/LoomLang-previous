//! Bounded staged transactions and stale-base-safe snapshot publication.

use crate::canonical::CanonicalEncodingLimits;
use crate::evidence::StagedCertifiedModelBundle;
use crate::evidence_validation::build_certified_model_bundles;
use crate::extension::StagedTheoryExtension;
use crate::extension_validation::build_extension_bundles;
use crate::identity::{
    IdentityLimits, NormalizedDeclarationGroup, StableDeclarationKey, StableMasterGraphRoot,
};
use crate::monoid::StagedBoolAndMonoidBundle;
use crate::monoid_validation::build_bool_monoid_bundles;
use crate::snapshot::{DeclarationRecordInput, MasterGraphSnapshot, SnapshotValidationError};
use crate::theory::StagedAlgebraicTheory;
use crate::theory_validation::build_theory_bundles;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use std::sync::{Arc, RwLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MasterGraphTransactionLimits {
    pub max_staged_entities: u64,
    pub max_group_members: u32,
    pub max_expression_depth: u32,
    pub max_sequence_length: u32,
    pub max_dependency_edges: u64,
    pub max_canonical_bytes: u64,
}

impl Default for MasterGraphTransactionLimits {
    fn default() -> Self {
        Self {
            max_staged_entities: 1_000_000,
            max_group_members: 100_000,
            max_expression_depth: 1_024,
            max_sequence_length: 1_000_000,
            max_dependency_edges: 10_000_000,
            max_canonical_bytes: 64 * 1024 * 1024,
        }
    }
}

impl MasterGraphTransactionLimits {
    pub fn identity_limits(self) -> IdentityLimits {
        IdentityLimits {
            encoding: CanonicalEncodingLimits {
                maximum_bytes: self.max_canonical_bytes,
                maximum_sequence_length: u64::from(self.max_sequence_length),
            },
            maximum_expression_depth: self.max_expression_depth,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasterGraphTransactionPhase {
    Open,
    Normalized,
    ReferencesResolved,
    LocallyValidated,
    Canonicalized,
    Sealed,
    Aborted,
    Committed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MasterGraphTransactionError {
    InvalidPhase {
        expected: MasterGraphTransactionPhase,
        actual: MasterGraphTransactionPhase,
    },
    StagedEntityLimitExceeded {
        requested: u64,
        maximum: u64,
    },
    GroupMemberLimitExceeded {
        requested: u64,
        maximum: u32,
    },
    DependencyEdgeLimitExceeded {
        requested: u64,
        maximum: u64,
    },
    CounterOverflow,
    UnresolvedDependency(StableDeclarationKey),
    Snapshot(SnapshotValidationError),
    BaseSnapshotChanged {
        expected: StableMasterGraphRoot,
        actual: StableMasterGraphRoot,
    },
    StableRootCollision(StableMasterGraphRoot),
    StoreLockPoisoned,
}

impl fmt::Display for MasterGraphTransactionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for MasterGraphTransactionError {}

impl From<SnapshotValidationError> for MasterGraphTransactionError {
    fn from(value: SnapshotValidationError) -> Self {
        Self::Snapshot(value)
    }
}

pub struct MasterGraphTransaction {
    base: Arc<MasterGraphSnapshot>,
    base_root: StableMasterGraphRoot,
    base_artifact_hash: crate::identity::StableSnapshotByteHash,
    limits: MasterGraphTransactionLimits,
    staged_declarations: Vec<DeclarationRecordInput>,
    staged_groups: Vec<NormalizedDeclarationGroup>,
    staged_theories: Vec<StagedAlgebraicTheory>,
    staged_models: Vec<StagedCertifiedModelBundle>,
    staged_extensions: Vec<StagedTheoryExtension>,
    staged_bool_monoids: Vec<StagedBoolAndMonoidBundle>,
    candidate: Option<Arc<MasterGraphSnapshot>>,
    phase: MasterGraphTransactionPhase,
}

impl MasterGraphTransaction {
    pub fn new(base: Arc<MasterGraphSnapshot>, limits: MasterGraphTransactionLimits) -> Self {
        Self {
            base_root: base.semantic_root,
            base_artifact_hash: base.artifact_byte_hash,
            base,
            limits,
            staged_declarations: Vec::new(),
            staged_groups: Vec::new(),
            staged_theories: Vec::new(),
            staged_models: Vec::new(),
            staged_extensions: Vec::new(),
            staged_bool_monoids: Vec::new(),
            candidate: None,
            phase: MasterGraphTransactionPhase::Open,
        }
    }

    pub fn phase(&self) -> MasterGraphTransactionPhase {
        self.phase
    }

    pub fn stage_declaration(
        &mut self,
        declaration: DeclarationRecordInput,
    ) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        self.staged_declarations.push(declaration);
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            Err(error)
        } else {
            Ok(())
        }
    }

    pub fn stage_group(
        &mut self,
        group: NormalizedDeclarationGroup,
    ) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        self.staged_groups.push(group);
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            Err(error)
        } else {
            Ok(())
        }
    }

    pub fn stage_theory(
        &mut self,
        theory: StagedAlgebraicTheory,
    ) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        self.staged_theories.push(theory);
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            Err(error)
        } else {
            Ok(())
        }
    }

    pub fn stage_certified_model(
        &mut self,
        model: StagedCertifiedModelBundle,
    ) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        self.staged_models.push(model);
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            Err(error)
        } else {
            Ok(())
        }
    }

    pub fn stage_theory_extension(
        &mut self,
        extension: StagedTheoryExtension,
    ) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        self.staged_extensions.push(extension);
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            Err(error)
        } else {
            Ok(())
        }
    }
    pub fn stage_bool_monoid_model(
        &mut self,
        model: StagedBoolAndMonoidBundle,
    ) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        self.staged_bool_monoids.push(model);
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            Err(error)
        } else {
            Ok(())
        }
    }

    pub fn normalize(&mut self) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Open)?;
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            return Err(error);
        }
        self.phase = MasterGraphTransactionPhase::Normalized;
        Ok(())
    }

    pub fn resolve_references(&mut self) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Normalized)?;
        let identity_limits = self.limits.identity_limits();
        let delta = match MasterGraphSnapshot::build(
            &self.staged_declarations,
            &self.staged_groups,
            identity_limits,
        ) {
            Ok(delta) => delta,
            Err(error) => {
                self.abort();
                return Err(error.into());
            }
        };
        let mut known = BTreeSet::new();
        for declaration in self
            .base
            .declarations
            .iter()
            .chain(delta.declarations.iter())
        {
            known.insert(declaration.declaration_key);
        }
        for group in self
            .base
            .declaration_groups
            .iter()
            .chain(delta.declaration_groups.iter())
        {
            known.extend(group.member_keys.iter().copied());
        }
        for dependency in self
            .staged_declarations
            .iter()
            .flat_map(|declaration| declaration.dependencies.iter())
        {
            if !known.contains(dependency) {
                let error = MasterGraphTransactionError::UnresolvedDependency(*dependency);
                self.abort();
                return Err(error);
            }
        }
        self.phase = MasterGraphTransactionPhase::ReferencesResolved;
        Ok(())
    }

    pub fn validate_locally(&mut self) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::ReferencesResolved)?;
        if let Err(error) = self.validate_resource_limits() {
            self.abort();
            return Err(error);
        }
        if let Err(error) = MasterGraphSnapshot::build(
            &self.staged_declarations,
            &self.staged_groups,
            self.limits.identity_limits(),
        ) {
            self.abort();
            return Err(error.into());
        }
        if let Err(error) =
            build_theory_bundles(&self.staged_theories, self.limits.identity_limits())
        {
            self.abort();
            return Err(MasterGraphTransactionError::Snapshot(
                SnapshotValidationError::Theory(error),
            ));
        }
        if let Err(error) = build_certified_model_bundles(
            &self.staged_models,
            &self.base.theory_bundles,
            self.limits.identity_limits(),
        ) {
            self.abort();
            return Err(MasterGraphTransactionError::Snapshot(
                SnapshotValidationError::Evidence(error),
            ));
        }
        if let Err(error) = build_extension_bundles(
            &self.staged_extensions,
            &self.base.theory_bundles,
            self.limits.identity_limits(),
        ) {
            self.abort();
            return Err(MasterGraphTransactionError::Snapshot(
                SnapshotValidationError::Extension(error),
            ));
        }
        if let Err(error) = build_bool_monoid_bundles(
            &self.staged_bool_monoids,
            &self.base.theory_extension_bundles,
            &self.base.theory_bundles,
            &self.base.certified_model_bundles,
            self.limits.identity_limits(),
        ) {
            self.abort();
            return Err(MasterGraphTransactionError::Snapshot(
                SnapshotValidationError::BoolMonoid(error),
            ));
        }
        self.phase = MasterGraphTransactionPhase::LocallyValidated;
        Ok(())
    }

    pub fn canonicalize(&mut self) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::LocallyValidated)?;
        let candidate = match self.base.extend(
            &self.staged_declarations,
            &self.staged_groups,
            self.limits.identity_limits(),
        ) {
            Ok(candidate) => candidate,
            Err(error) => {
                self.abort();
                return Err(error.into());
            }
        };
        let candidate =
            match candidate.extend_theories(&self.staged_theories, self.limits.identity_limits()) {
                Ok(candidate) => candidate,
                Err(error) => {
                    self.abort();
                    return Err(error.into());
                }
            };
        let candidate = match candidate
            .extend_certified_models(&self.staged_models, self.limits.identity_limits())
        {
            Ok(candidate) => candidate,
            Err(error) => {
                self.abort();
                return Err(error.into());
            }
        };
        let candidate = match candidate
            .extend_bool_monoid_models(&self.staged_bool_monoids, self.limits.identity_limits())
        {
            Ok(candidate) => candidate,
            Err(error) => {
                self.abort();
                return Err(error.into());
            }
        };
        let candidate = match candidate
            .extend_theory_extensions(&self.staged_extensions, self.limits.identity_limits())
        {
            Ok(candidate) => candidate,
            Err(error) => {
                self.abort();
                return Err(error.into());
            }
        };
        self.candidate = Some(Arc::new(candidate));
        self.phase = MasterGraphTransactionPhase::Canonicalized;
        Ok(())
    }

    pub fn seal(&mut self) -> Result<(), MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Canonicalized)?;
        let candidate = self
            .candidate
            .as_ref()
            .expect("canonicalized transaction has a candidate");
        if let Err(error) = candidate.validate(self.limits.identity_limits()) {
            self.abort();
            return Err(error.into());
        }
        self.phase = MasterGraphTransactionPhase::Sealed;
        Ok(())
    }

    pub fn prepare(&mut self) -> Result<(), MasterGraphTransactionError> {
        self.normalize()?;
        self.resolve_references()?;
        self.validate_locally()?;
        self.canonicalize()?;
        self.seal()
    }

    pub fn abort(&mut self) {
        self.staged_declarations.clear();
        self.staged_groups.clear();
        self.staged_theories.clear();
        self.staged_models.clear();
        self.staged_extensions.clear();
        self.staged_bool_monoids.clear();
        self.candidate = None;
        self.phase = MasterGraphTransactionPhase::Aborted;
    }

    pub fn commit(
        &mut self,
        store: &MasterGraphStore,
    ) -> Result<Arc<MasterGraphSnapshot>, MasterGraphTransactionError> {
        self.require_phase(MasterGraphTransactionPhase::Sealed)?;
        let candidate = self
            .candidate
            .as_ref()
            .expect("sealed transaction has a candidate")
            .clone();
        let published = match store.publish_compare_and_swap(
            self.base_root,
            self.base_artifact_hash,
            candidate,
            self.limits.identity_limits(),
        ) {
            Ok(published) => published,
            Err(error) => {
                self.abort();
                return Err(error);
            }
        };
        self.phase = MasterGraphTransactionPhase::Committed;
        Ok(published)
    }

    fn require_phase(
        &self,
        expected: MasterGraphTransactionPhase,
    ) -> Result<(), MasterGraphTransactionError> {
        if self.phase == expected {
            Ok(())
        } else {
            Err(MasterGraphTransactionError::InvalidPhase {
                expected,
                actual: self.phase,
            })
        }
    }

    fn validate_resource_limits(&self) -> Result<(), MasterGraphTransactionError> {
        let declaration_count = u64::try_from(self.staged_declarations.len())
            .map_err(|_| MasterGraphTransactionError::CounterOverflow)?;
        let group_count = u64::try_from(self.staged_groups.len())
            .map_err(|_| MasterGraphTransactionError::CounterOverflow)?;
        let member_count = self.staged_groups.iter().try_fold(0_u64, |sum, group| {
            let members = u64::try_from(group.members.len())
                .map_err(|_| MasterGraphTransactionError::CounterOverflow)?;
            if members > u64::from(self.limits.max_group_members) {
                return Err(MasterGraphTransactionError::GroupMemberLimitExceeded {
                    requested: members,
                    maximum: self.limits.max_group_members,
                });
            }
            sum.checked_add(members)
                .ok_or(MasterGraphTransactionError::CounterOverflow)
        })?;
        let theory_entity_count = self.staged_theories.iter().try_fold(0_u64, |sum, theory| {
            let count = 1_usize
                .checked_add(theory.universe_parameters.len())
                .and_then(|value| value.checked_add(theory.sorts.len()))
                .and_then(|value| value.checked_add(theory.operations.len()))
                .and_then(|value| value.checked_add(theory.propositions.len()))
                .and_then(|value| value.checked_add(theory.laws.len()))
                .ok_or(MasterGraphTransactionError::CounterOverflow)?;
            sum.checked_add(
                u64::try_from(count).map_err(|_| MasterGraphTransactionError::CounterOverflow)?,
            )
            .ok_or(MasterGraphTransactionError::CounterOverflow)
        })?;
        let model_entity_count = self.staged_models.iter().try_fold(0_u64, |sum, bundle| {
            let count = 1_usize
                .checked_add(bundle.core.value_spaces.len())
                .and_then(|value| value.checked_add(bundle.core.morphisms.len()))
                .and_then(|value| value.checked_add(bundle.core.model.sort_interpretations.len()))
                .and_then(|value| {
                    value.checked_add(bundle.core.model.operation_interpretations.len())
                })
                .and_then(|value| value.checked_add(bundle.law_evidence.len()))
                .ok_or(MasterGraphTransactionError::CounterOverflow)?;
            sum.checked_add(
                u64::try_from(count).map_err(|_| MasterGraphTransactionError::CounterOverflow)?,
            )
            .ok_or(MasterGraphTransactionError::CounterOverflow)
        })?;
        let extension_entity_count = self.staged_extensions.iter().try_fold(0_u64, |sum, e| {
            let count = 3usize
                .checked_add(e.local_operations.len())
                .and_then(|v| v.checked_add(e.local_propositions.len()))
                .and_then(|v| v.checked_add(e.local_laws.len()))
                .ok_or(MasterGraphTransactionError::CounterOverflow)?;
            sum.checked_add(
                u64::try_from(count).map_err(|_| MasterGraphTransactionError::CounterOverflow)?,
            )
            .ok_or(MasterGraphTransactionError::CounterOverflow)
        })?;
        let monoid_entity_count = self.staged_bool_monoids.iter().try_fold(0_u64, |sum, m| {
            sum.checked_add(
                u64::try_from(
                    5usize
                        .checked_add(m.identity_certificates.len())
                        .ok_or(MasterGraphTransactionError::CounterOverflow)?,
                )
                .map_err(|_| MasterGraphTransactionError::CounterOverflow)?,
            )
            .ok_or(MasterGraphTransactionError::CounterOverflow)
        })?;
        let staged_entities = declaration_count
            .checked_add(group_count)
            .and_then(|value| value.checked_add(member_count))
            .and_then(|value| value.checked_add(theory_entity_count))
            .and_then(|value| value.checked_add(model_entity_count))
            .and_then(|value| value.checked_add(extension_entity_count))
            .and_then(|value| value.checked_add(monoid_entity_count))
            .ok_or(MasterGraphTransactionError::CounterOverflow)?;
        if staged_entities > self.limits.max_staged_entities {
            return Err(MasterGraphTransactionError::StagedEntityLimitExceeded {
                requested: staged_entities,
                maximum: self.limits.max_staged_entities,
            });
        }
        let dependency_count =
            self.staged_declarations
                .iter()
                .try_fold(0_u64, |sum, declaration| {
                    let count = u64::try_from(declaration.dependencies.len())
                        .map_err(|_| MasterGraphTransactionError::CounterOverflow)?;
                    sum.checked_add(count)
                        .ok_or(MasterGraphTransactionError::CounterOverflow)
                })?;
        if dependency_count > self.limits.max_dependency_edges {
            return Err(MasterGraphTransactionError::DependencyEdgeLimitExceeded {
                requested: dependency_count,
                maximum: self.limits.max_dependency_edges,
            });
        }
        Ok(())
    }
}

pub struct MasterGraphStore {
    current: RwLock<Arc<MasterGraphSnapshot>>,
}

impl MasterGraphStore {
    pub fn new(
        initial: Arc<MasterGraphSnapshot>,
        limits: IdentityLimits,
    ) -> Result<Self, MasterGraphTransactionError> {
        initial.validate(limits)?;
        Ok(Self {
            current: RwLock::new(initial),
        })
    }

    pub fn current(&self) -> Result<Arc<MasterGraphSnapshot>, MasterGraphTransactionError> {
        self.current
            .read()
            .map(|snapshot| snapshot.clone())
            .map_err(|_| MasterGraphTransactionError::StoreLockPoisoned)
    }

    pub fn begin(
        &self,
        limits: MasterGraphTransactionLimits,
    ) -> Result<MasterGraphTransaction, MasterGraphTransactionError> {
        Ok(MasterGraphTransaction::new(self.current()?, limits))
    }

    fn publish_compare_and_swap(
        &self,
        expected_root: StableMasterGraphRoot,
        expected_artifact_hash: crate::identity::StableSnapshotByteHash,
        candidate: Arc<MasterGraphSnapshot>,
        limits: IdentityLimits,
    ) -> Result<Arc<MasterGraphSnapshot>, MasterGraphTransactionError> {
        candidate.validate(limits)?;
        let mut current = self
            .current
            .write()
            .map_err(|_| MasterGraphTransactionError::StoreLockPoisoned)?;
        if current.semantic_root != expected_root {
            return Err(MasterGraphTransactionError::BaseSnapshotChanged {
                expected: expected_root,
                actual: current.semantic_root,
            });
        }
        if current.artifact_byte_hash != expected_artifact_hash {
            return Err(MasterGraphTransactionError::StableRootCollision(
                expected_root,
            ));
        }
        *current = candidate.clone();
        Ok(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TheoryValidationError;
    use crate::identity::{
        SemanticContent, SemanticDeclarationDomain, SourceArtifactIdentity, StructuredName,
        StructuredNameSegment, source_artifact_key,
    };
    use crate::theory::*;

    fn declaration(name: &str, tag: u16) -> DeclarationRecordInput {
        DeclarationRecordInput {
            domain: SemanticDeclarationDomain::ValueSpace,
            source_artifact: source_artifact_key(
                &SourceArtifactIdentity {
                    ecosystem: "fixture".into(),
                    package_name: "mastergraph".into(),
                    package_version: "1".into(),
                    module_name: StructuredName::new([StructuredNameSegment::String(
                        "transaction".into(),
                    )]),
                    source_content_hash: crate::StableDigest([2; 32]),
                    producer_version: "1".into(),
                    environment_fingerprint: crate::StableDigest([3; 32]),
                },
                IdentityLimits::default(),
            )
            .unwrap()
            .identity,
            qualified_name: StructuredName::new([StructuredNameSegment::String(name.into())]),
            content: SemanticContent::Atom {
                semantic_tag: tag,
                payload: vec![tag as u8].into_boxed_slice(),
            },
            dependencies: Box::new([]),
        }
    }

    fn store() -> MasterGraphStore {
        let limits = MasterGraphTransactionLimits::default();
        let empty = Arc::new(MasterGraphSnapshot::empty(limits.identity_limits()).unwrap());
        MasterGraphStore::new(empty, limits.identity_limits()).unwrap()
    }

    fn atomic_theory() -> StagedAlgebraicTheory {
        StagedAlgebraicTheory {
            source_artifact: declaration("theory-source", 9).source_artifact,
            qualified_name: StructuredName::from_strings(["Fixture", "UnaryTheory"]),
            display_name: Some("UnaryTheory".into()),
            universe_parameters: vec![StagedUniverseParameter {
                ordinal: UniverseParameterOrdinal(0),
                display_name: Some("u".into()),
                mode: UniverseBinderMode::Implicit,
            }]
            .into_boxed_slice(),
            sorts: vec![StagedTheorySort {
                ordinal: TheorySortOrdinal(0),
                display_name: Some("A".into()),
                universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
            }]
            .into_boxed_slice(),
            operations: vec![StagedOperationSymbol {
                ordinal: OperationOrdinal(0),
                display_name: Some("id".into()),
                algebraic_arity: 1,
                arguments: vec![StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0))]
                    .into_boxed_slice(),
                result: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                source_application: SourceApplicationConvention::Curried,
            }]
            .into_boxed_slice(),
            propositions: vec![StagedProposition {
                ordinal: PropositionOrdinal(0),
                expression: StagedPropositionExpr::ForAll {
                    variables: vec![StagedPropositionTermParameter {
                        display_name: Some("a".into()),
                        value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                    }]
                    .into_boxed_slice(),
                    body: Box::new(StagedPropositionExpr::Equal {
                        left: StagedTermExpr::ApplyOperation {
                            operation: OperationOrdinal(0),
                            arguments: vec![StagedTermExpr::BoundVariable(BoundVariableIndex(0))]
                                .into_boxed_slice(),
                        },
                        right: StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
                    }),
                },
            }]
            .into_boxed_slice(),
            laws: vec![StagedLaw {
                ordinal: LawOrdinal(0),
                display_name: Some("id_eq".into()),
                proposition: PropositionOrdinal(0),
            }]
            .into_boxed_slice(),
        }
    }

    #[test]
    fn prepared_transaction_publishes_atomically() {
        let store = store();
        let mut transaction = store
            .begin(MasterGraphTransactionLimits::default())
            .unwrap();
        transaction.stage_declaration(declaration("a", 1)).unwrap();
        transaction.prepare().unwrap();
        let published = transaction.commit(&store).unwrap();
        assert_eq!(transaction.phase(), MasterGraphTransactionPhase::Committed);
        assert_eq!(published.declarations.len(), 1);
        assert_eq!(
            store.current().unwrap().semantic_root,
            published.semantic_root
        );
    }

    #[test]
    fn aborted_transaction_leaves_root_unchanged() {
        let store = store();
        let original = store.current().unwrap().semantic_root;
        let mut transaction = store
            .begin(MasterGraphTransactionLimits::default())
            .unwrap();
        transaction.stage_declaration(declaration("a", 1)).unwrap();
        transaction.abort();
        assert!(matches!(
            transaction.commit(&store),
            Err(MasterGraphTransactionError::InvalidPhase {
                actual: MasterGraphTransactionPhase::Aborted,
                ..
            })
        ));
        assert_eq!(store.current().unwrap().semantic_root, original);
    }

    #[test]
    fn stale_base_commit_fails_without_overwrite() {
        let store = store();
        let limits = MasterGraphTransactionLimits::default();
        let mut first = store.begin(limits).unwrap();
        let mut second = store.begin(limits).unwrap();
        first.stage_declaration(declaration("first", 1)).unwrap();
        second.stage_declaration(declaration("second", 2)).unwrap();
        first.prepare().unwrap();
        second.prepare().unwrap();
        let first_root = first.commit(&store).unwrap().semantic_root;
        assert!(matches!(
            second.commit(&store),
            Err(MasterGraphTransactionError::BaseSnapshotChanged { .. })
        ));
        assert_eq!(second.phase(), MasterGraphTransactionPhase::Aborted);
        assert_eq!(store.current().unwrap().semantic_root, first_root);
    }

    #[test]
    fn resource_limit_aborts_before_canonicalization() {
        let store = store();
        let limits = MasterGraphTransactionLimits {
            max_staged_entities: 0,
            ..MasterGraphTransactionLimits::default()
        };
        let mut transaction = store.begin(limits).unwrap();
        assert!(matches!(
            transaction.stage_declaration(declaration("a", 1)),
            Err(MasterGraphTransactionError::StagedEntityLimitExceeded { .. })
        ));
        assert_eq!(transaction.phase(), MasterGraphTransactionPhase::Aborted);
        assert!(store.current().unwrap().declarations.is_empty());
    }

    #[test]
    fn unresolved_dependency_fails_closed() {
        let store = store();
        let mut input = declaration("a", 1);
        input.dependencies =
            vec![StableDeclarationKey(crate::StableDigest([9; 32]))].into_boxed_slice();
        let mut transaction = store
            .begin(MasterGraphTransactionLimits::default())
            .unwrap();
        transaction.stage_declaration(input).unwrap();
        transaction.normalize().unwrap();
        assert!(matches!(
            transaction.resolve_references(),
            Err(MasterGraphTransactionError::UnresolvedDependency(_))
        ));
        assert_eq!(transaction.phase(), MasterGraphTransactionPhase::Aborted);
    }

    #[test]
    fn complete_theory_bundle_publishes_and_round_trips_atomically() {
        let store = store();
        let limits = MasterGraphTransactionLimits::default();
        let mut transaction = store.begin(limits).unwrap();
        transaction.stage_theory(atomic_theory()).unwrap();
        transaction.prepare().unwrap();
        let snapshot = transaction.commit(&store).unwrap();
        assert_eq!(snapshot.theory_bundles.len(), 1);
        assert_eq!(snapshot.typed_semantic_edges.theory_has_sort.len(), 1);
        assert_eq!(
            MasterGraphSnapshot::from_canonical_bytes(
                &snapshot
                    .to_canonical_bytes(limits.identity_limits())
                    .unwrap(),
                limits.identity_limits(),
            )
            .unwrap(),
            *snapshot
        );
    }

    #[test]
    fn invalid_theory_aborts_without_publishing_children() {
        let store = store();
        let root = store.current().unwrap().semantic_root;
        let limits = MasterGraphTransactionLimits::default();
        let mut theory = atomic_theory();
        theory.operations[0].algebraic_arity = 2;
        let mut transaction = store.begin(limits).unwrap();
        transaction.stage_theory(theory).unwrap();
        assert!(transaction.prepare().is_err());
        assert_eq!(transaction.phase(), MasterGraphTransactionPhase::Aborted);
        let current = store.current().unwrap();
        assert_eq!(current.semantic_root, root);
        assert!(current.theory_bundles.is_empty());
        assert!(current.typed_semantic_edges.theory_has_sort.is_empty());
    }

    #[test]
    fn tampered_typed_edges_fail_independent_validation() {
        let limits = MasterGraphTransactionLimits::default();
        let snapshot = MasterGraphSnapshot::empty(limits.identity_limits())
            .unwrap()
            .extend_theories(&[atomic_theory()], limits.identity_limits())
            .unwrap();
        let mut tampered = snapshot.clone();
        tampered.typed_semantic_edges.theory_has_operation = Box::new([]);
        assert!(matches!(
            tampered.validate(limits.identity_limits()),
            Err(SnapshotValidationError::Theory(
                TheoryValidationError::TypedEdgeMismatch
            ))
        ));
    }
}
