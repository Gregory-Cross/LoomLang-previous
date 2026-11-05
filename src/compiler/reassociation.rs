//! Operational authorization for changing the evaluation tree of an exact
//! algebraic operation. Algebraic associativity is necessary but deliberately
//! insufficient: status, traps, allocation, ownership, representation, target,
//! and floating-point policy are validated independently.

use crate::compiler::evidence::{
    EvidenceError, EvidencePolicy, EvidenceRegistry, ResolvedOperation,
};
use crate::compiler::optimizer_fingerprint::{
    EvidenceSemanticFingerprint, FloatingPointOptimizationPolicy, ModelSemanticFingerprint,
    OperationalReassociationEvidenceFingerprint, RepresentationSemanticFingerprint,
    ResolvedOperationFingerprint, StableHashWriter, fingerprint_evidence, fingerprint_model,
    fingerprint_resolved_operation, fingerprint_structure,
};
use crate::compiler::target_layout::TargetLayoutFingerprint;
use crate::egraph::typed_pilot::LawId;
use crate::pcg::ids::{EvidenceId, ModelId, OperationalReassociationEvidenceId};
use crate::pcg::primitive::PrimitiveId;
use crate::structure_graph::{ScalarStructure, StructureGraph};
use cranelift_entity::PrimaryMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignedInterpretation {
    SignedTwosComplement,
    Unsigned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntegerOverflowSemantics {
    WrapModulo2N,
    CheckedStatus,
    Trap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IntegerOperationSemanticsFingerprint {
    pub bit_width: u16,
    pub signed_interpretation: SignedInterpretation,
    pub overflow: IntegerOverflowSemantics,
    pub intermediate_width: u16,
    pub result_width: u16,
}

impl IntegerOperationSemanticsFingerprint {
    pub const WRAPPING_I64: Self = Self {
        bit_width: 64,
        signed_interpretation: SignedInterpretation::SignedTwosComplement,
        overflow: IntegerOverflowSemantics::WrapModulo2N,
        intermediate_width: 64,
        result_width: 64,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConcreteOperationSemantics {
    Integer(IntegerOperationSemanticsFingerprint),
    IeeeF32,
    IeeeF64,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReassociationStatusBehavior {
    Neutral,
    ObservableIntermediateFailure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReassociationTrapBehavior {
    NonTrapping,
    ObservableTrap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReassociationAllocationBehavior {
    AllocationFree,
    ObservableAllocation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReassociationOwnershipBehavior {
    OwnershipNeutral,
    OwnershipSensitive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FloatingPointOptimizationPolicyRequirement {
    pub require_reassociation: bool,
    pub require_ignore_signed_zero: bool,
    pub require_assume_no_nan: bool,
    pub require_ignore_fp_exceptions: bool,
}

impl FloatingPointOptimizationPolicyRequirement {
    pub const NONE: Self = Self {
        require_reassociation: false,
        require_ignore_signed_zero: false,
        require_assume_no_nan: false,
        require_ignore_fp_exceptions: false,
    };

    fn accepted_by(self, policy: FloatingPointOptimizationPolicy) -> bool {
        (!self.require_reassociation || policy.allow_reassociation)
            && (!self.require_ignore_signed_zero || policy.ignore_signed_zero)
            && (!self.require_assume_no_nan || policy.assume_no_nan)
            && (!self.require_ignore_fp_exceptions || policy.ignore_fp_exceptions)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationalReassociationEvidence {
    pub model: ModelId,
    pub operation_ordinal: u16,
    pub operation: ResolvedOperation,
    pub operation_fingerprint: ResolvedOperationFingerprint,
    pub representation: RepresentationSemanticFingerprint,
    pub target: TargetLayoutFingerprint,
    pub associativity_law: LawId,
    pub associativity_evidence: EvidenceId,
    pub evidence_policy: EvidencePolicy,
    pub operation_semantics: ConcreteOperationSemantics,
    pub status_behavior: ReassociationStatusBehavior,
    pub trap_behavior: ReassociationTrapBehavior,
    pub allocation_behavior: ReassociationAllocationBehavior,
    pub ownership_behavior: ReassociationOwnershipBehavior,
    pub floating_policy_requirement: FloatingPointOptimizationPolicyRequirement,
    pub active_floating_policy: FloatingPointOptimizationPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedOperationalReassociationEvidence {
    pub evidence: OperationalReassociationEvidence,
    pub model_fingerprint: ModelSemanticFingerprint,
    pub evidence_fingerprint: EvidenceSemanticFingerprint,
    pub fingerprint: OperationalReassociationEvidenceFingerprint,
}

#[derive(Clone, Debug, Default)]
pub struct OperationalReassociationEvidenceRegistry {
    entries:
        PrimaryMap<OperationalReassociationEvidenceId, ValidatedOperationalReassociationEvidence>,
}

impl OperationalReassociationEvidenceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Implements `impl:OPT-REASSOCIATION-AUTH`.
    /// Requirements: `OPT-REASSOCIATION-AUTH-001`, `OPT-FP-REASSOCIATION-001`,
    /// `OPT-REASSOCIATION-WIDTH-001`.
    pub fn register_validated(
        &mut self,
        candidate: OperationalReassociationEvidence,
        algebra: &EvidenceRegistry,
        structures: &StructureGraph,
    ) -> Result<OperationalReassociationEvidenceId, ReassociationAuthorizationError> {
        let validated = validate_operational_reassociation(candidate, algebra, structures)?;
        Ok(self.entries.push(validated))
    }

    pub fn get(
        &self,
        id: OperationalReassociationEvidenceId,
    ) -> Option<&ValidatedOperationalReassociationEvidence> {
        self.entries.get(id)
    }

    pub fn find(
        &self,
        model: ModelId,
        evidence: EvidenceId,
        operation_ordinal: u16,
    ) -> Option<(
        OperationalReassociationEvidenceId,
        &ValidatedOperationalReassociationEvidence,
    )> {
        self.entries.iter().find(|(_, entry)| {
            entry.evidence.model == model
                && entry.evidence.associativity_evidence == evidence
                && entry.evidence.operation_ordinal == operation_ordinal
        })
    }

    pub fn find_any(
        &self,
    ) -> Option<(
        OperationalReassociationEvidenceId,
        &ValidatedOperationalReassociationEvidence,
    )> {
        self.entries.iter().next()
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReassociationAuthorizationError {
    #[error(transparent)]
    Evidence(#[from] EvidenceError),
    #[error("the operation ordinal is not mapped by the selected model")]
    UnknownOperation,
    #[error("operational evidence names an operation different from the model mapping")]
    OperationMismatch,
    #[error("operational evidence names evidence from a different model")]
    ModelMismatch,
    #[error("the selected theory does not declare the required associativity law")]
    MissingAssociativityLaw,
    #[error("the associativity evidence is insufficient under the active policy")]
    InsufficientEvidenceQuality,
    #[error("the representation fingerprint does not match the model carrier")]
    RepresentationMismatch,
    #[error("the resolved-operation fingerprint is invalid")]
    OperationFingerprintMismatch,
    #[error("status semantics make reassociation observable")]
    ObservableStatus,
    #[error("trap semantics make reassociation observable")]
    ObservableTrap,
    #[error("allocation semantics make reassociation observable")]
    ObservableAllocation,
    #[error("ownership semantics make reassociation observable")]
    OwnershipSensitive,
    #[error("strict floating-point policy forbids reassociation")]
    FloatingPointPolicyRejected,
    #[error("the operation does not have exact-width wrapping I64 semantics")]
    IntegerWidthOrOverflowMismatch,
    #[error("only concrete intrinsic I64 add and multiply are currently authorized")]
    UnsupportedOperation,
}

/// Implements `impl:OPT-REASSOCIATION-AUTH-VALIDATOR`.
/// Implements `impl:OPT-FP-REASSOCIATION-VALIDATOR`.
/// Implements `impl:OPT-REASSOCIATION-WIDTH-VALIDATOR`.
/// Requirements: `OPT-REASSOCIATION-AUTH-001`, `OPT-FP-REASSOCIATION-001`,
/// `OPT-REASSOCIATION-WIDTH-001`.
pub fn validate_operational_reassociation(
    candidate: OperationalReassociationEvidence,
    algebra: &EvidenceRegistry,
    structures: &StructureGraph,
) -> Result<ValidatedOperationalReassociationEvidence, ReassociationAuthorizationError> {
    let model = algebra.model(candidate.model)?;
    if model.evidence != candidate.associativity_evidence {
        return Err(ReassociationAuthorizationError::ModelMismatch);
    }
    let operation = model
        .operations
        .get(usize::from(candidate.operation_ordinal))
        .ok_or(ReassociationAuthorizationError::UnknownOperation)?;
    if operation != &candidate.operation {
        return Err(ReassociationAuthorizationError::OperationMismatch);
    }
    let computed_operation = fingerprint_resolved_operation(operation, structures);
    if computed_operation != candidate.operation_fingerprint {
        return Err(ReassociationAuthorizationError::OperationFingerprintMismatch);
    }

    let carrier = *model
        .sort_mapping
        .first()
        .ok_or(ReassociationAuthorizationError::RepresentationMismatch)?;
    if RepresentationSemanticFingerprint(fingerprint_structure(carrier, structures))
        != candidate.representation
    {
        return Err(ReassociationAuthorizationError::RepresentationMismatch);
    }

    let theory = algebra.theory(model.theory)?;
    if candidate.associativity_law != LawId::MonoidAssociativity {
        return Err(ReassociationAuthorizationError::MissingAssociativityLaw);
    }
    let law_index = theory
        .laws
        .iter()
        .position(|law| law.name == "associative" || law.name == "associativity")
        .ok_or(ReassociationAuthorizationError::MissingAssociativityLaw)?;
    let evidence = algebra.evidence(candidate.associativity_evidence)?;
    if evidence.model != candidate.model {
        return Err(ReassociationAuthorizationError::ModelMismatch);
    }
    if !candidate
        .evidence_policy
        .accepts(evidence.law_statuses[law_index])
    {
        return Err(ReassociationAuthorizationError::InsufficientEvidenceQuality);
    }

    match candidate.status_behavior {
        ReassociationStatusBehavior::Neutral => {}
        ReassociationStatusBehavior::ObservableIntermediateFailure => {
            return Err(ReassociationAuthorizationError::ObservableStatus);
        }
    }
    if candidate.trap_behavior != ReassociationTrapBehavior::NonTrapping {
        return Err(ReassociationAuthorizationError::ObservableTrap);
    }
    if candidate.allocation_behavior != ReassociationAllocationBehavior::AllocationFree {
        return Err(ReassociationAuthorizationError::ObservableAllocation);
    }
    if candidate.ownership_behavior != ReassociationOwnershipBehavior::OwnershipNeutral {
        return Err(ReassociationAuthorizationError::OwnershipSensitive);
    }

    if matches!(
        candidate.operation_semantics,
        ConcreteOperationSemantics::IeeeF32 | ConcreteOperationSemantics::IeeeF64
    ) && (!candidate.active_floating_policy.allow_reassociation
        || !candidate
            .floating_policy_requirement
            .accepted_by(candidate.active_floating_policy))
    {
        return Err(ReassociationAuthorizationError::FloatingPointPolicyRejected);
    }

    let ResolvedOperation::Intrinsic {
        primitive,
        signature,
        arity,
    } = operation
    else {
        return Err(ReassociationAuthorizationError::UnsupportedOperation);
    };
    if *arity != 2 || !is_supported_wrapping_associative_primitive(*primitive) {
        return Err(ReassociationAuthorizationError::UnsupportedOperation);
    }
    if candidate.operation_semantics
        != ConcreteOperationSemantics::Integer(IntegerOperationSemanticsFingerprint::WRAPPING_I64)
    {
        return Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch);
    }
    validate_wrapping_i64_intrinsic_signature(carrier, signature, structures)?;

    let (model_fingerprint, evidence_fingerprint) =
        algebraic_fingerprints(&candidate, algebra, structures)?;
    let fingerprint = fingerprint_operational_evidence_from_parts(
        &candidate,
        model_fingerprint,
        evidence_fingerprint,
    );
    Ok(ValidatedOperationalReassociationEvidence {
        evidence: candidate,
        model_fingerprint,
        evidence_fingerprint,
        fingerprint,
    })
}

const fn is_supported_wrapping_associative_primitive(primitive: PrimitiveId) -> bool {
    matches!(
        primitive,
        PrimitiveId::I64AddWrapping | PrimitiveId::I64MulWrapping
    )
}

fn validate_wrapping_i64_intrinsic_signature(
    carrier: crate::pcg::ids::StructureId,
    signature: &crate::lir::types::ConcreteMorphismSignature,
    structures: &StructureGraph,
) -> Result<(), ReassociationAuthorizationError> {
    use crate::structure_graph::ConcreteStructure;
    validate_wrapping_i64_carrier(carrier, structures)?;
    let Some(ConcreteStructure::Scalar(carrier_scalar)) = structures.nodes.get(carrier) else {
        return Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch);
    };
    let Some(ConcreteStructure::Product { fields }) = structures.nodes.get(signature.source) else {
        return Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch);
    };
    // The allowed carrier is scalar: compare exact value spaces, not arena
    // IDs, digests or realizations. Equivalent separately allocated nodes,
    // however each is realized, remain valid.
    let same_scalar = |id| {
        matches!(structures.nodes.get(id),
        Some(ConcreteStructure::Scalar(actual)) if actual == carrier_scalar)
    };
    if fields.len() != 2
        || !fields.iter().copied().all(same_scalar)
        || !same_scalar(signature.target)
    {
        return Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch);
    }
    Ok(())
}

pub fn fingerprint_operational_evidence(
    candidate: &OperationalReassociationEvidence,
    algebra: &EvidenceRegistry,
    structures: &StructureGraph,
) -> Result<OperationalReassociationEvidenceFingerprint, ReassociationAuthorizationError> {
    let (model_fingerprint, evidence_fingerprint) =
        algebraic_fingerprints(candidate, algebra, structures)?;
    Ok(fingerprint_operational_evidence_from_parts(
        candidate,
        model_fingerprint,
        evidence_fingerprint,
    ))
}

fn algebraic_fingerprints(
    candidate: &OperationalReassociationEvidence,
    algebra: &EvidenceRegistry,
    structures: &StructureGraph,
) -> Result<(ModelSemanticFingerprint, EvidenceSemanticFingerprint), ReassociationAuthorizationError>
{
    let model = algebra.model(candidate.model).expect("validated model");
    let theory = algebra.theory(model.theory).expect("validated theory");
    let evidence = algebra
        .evidence(candidate.associativity_evidence)
        .expect("validated evidence");
    let sorts = model
        .sort_mapping
        .iter()
        .map(|sort| fingerprint_structure(*sort, structures))
        .collect::<Vec<_>>();
    let model_fp = fingerprint_model(&theory.name, &model.name, &sorts, &model.operations)
        .map_err(|_| ReassociationAuthorizationError::UnsupportedOperation)?;
    let laws = theory
        .laws
        .iter()
        .zip(evidence.law_statuses.iter())
        .map(|(law, status)| (law.name.as_str(), *status))
        .collect::<Vec<_>>();
    let evidence_fp = fingerprint_evidence(model_fp, &laws);
    Ok((model_fp, evidence_fp))
}

fn fingerprint_operational_evidence_from_parts(
    candidate: &OperationalReassociationEvidence,
    model_fp: ModelSemanticFingerprint,
    evidence_fp: EvidenceSemanticFingerprint,
) -> OperationalReassociationEvidenceFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.operational-reassociation");
    model_fp.0.write_canonical(&mut writer);
    evidence_fp.0.write_canonical(&mut writer);
    candidate
        .operation_fingerprint
        .0
        .write_canonical(&mut writer);
    candidate.representation.0.write_canonical(&mut writer);
    writer.write_u64(candidate.target.0);
    writer.write_u16(candidate.operation_ordinal);
    writer.write_u8(candidate.evidence_policy as u8);
    writer.write_bool(candidate.active_floating_policy.allow_reassociation);
    writer.write_bool(candidate.active_floating_policy.allow_reciprocal);
    writer.write_bool(candidate.active_floating_policy.allow_fma_contraction);
    writer.write_bool(candidate.active_floating_policy.ignore_signed_zero);
    writer.write_bool(candidate.active_floating_policy.assume_no_nan);
    writer.write_bool(candidate.active_floating_policy.assume_no_infinity);
    writer.write_bool(candidate.active_floating_policy.ignore_fp_exceptions);
    write_operation_semantics(candidate.operation_semantics, &mut writer);
    OperationalReassociationEvidenceFingerprint(writer.finish())
}

fn write_operation_semantics(value: ConcreteOperationSemantics, writer: &mut StableHashWriter) {
    match value {
        ConcreteOperationSemantics::Integer(integer) => {
            writer.write_u8(0);
            writer.write_u16(integer.bit_width);
            writer.write_u8(integer.signed_interpretation as u8);
            writer.write_u8(integer.overflow as u8);
            writer.write_u16(integer.intermediate_width);
            writer.write_u16(integer.result_width);
        }
        ConcreteOperationSemantics::IeeeF32 => writer.write_u8(1),
        ConcreteOperationSemantics::IeeeF64 => writer.write_u8(2),
        ConcreteOperationSemantics::Other => writer.write_u8(3),
    }
}

/// Confirms that the semantic carrier really is the 64-bit integer value
/// space named by operational evidence. This reads meaning only: how the
/// value space is realized is bound and checked at target signing, and is
/// never inferred from emitted machine mnemonics.
pub fn validate_wrapping_i64_carrier(
    carrier: crate::pcg::ids::StructureId,
    structures: &StructureGraph,
) -> Result<(), ReassociationAuthorizationError> {
    match structures.nodes.get(carrier) {
        Some(crate::structure_graph::ConcreteStructure::Scalar(ScalarStructure::I64)) => Ok(()),
        _ => Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::{
        AlgebraicTheory, EvidenceStatus, TheoryLaw, TheoryOperation, register_initial_i64_models,
    };
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::ids::StructureId;
    use crate::structure_graph::ConcreteStructure;
    use cranelift_entity::EntityRef;

    /// A scalar fixture leaf: a value space with the realization it is pushed
    /// with. `MachineI64` is the I64 value space realized as the target's
    /// machine integer (the split's form of the former MachineI64 node).
    #[derive(Clone, Copy, Debug)]
    enum Leaf {
        I64,
        Bool,
        MachineI64,
    }

    impl Leaf {
        fn push(self, structures: &mut StructureGraph) -> StructureId {
            match self {
                Self::I64 => structures
                    .nodes
                    .push(ConcreteStructure::Scalar(ScalarStructure::I64)),
                Self::Bool => structures
                    .nodes
                    .push(ConcreteStructure::Scalar(ScalarStructure::Bool)),
                Self::MachineI64 => structures.push_i64_realized_as_machine_integer_for_test(),
            }
        }
    }

    fn fixture() -> (
        EvidenceRegistry,
        StructureGraph,
        ModelId,
        crate::pcg::ids::EvidenceId,
        ResolvedOperation,
    ) {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let bool_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
        let pair = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![i64_structure, i64_structure],
        });
        let mut registry = EvidenceRegistry::new();
        let models =
            register_initial_i64_models(&mut registry, unit, pair, i64_structure, bool_structure)
                .unwrap();
        let model = registry.model(models.additive_monoid).unwrap();
        (
            registry.clone(),
            structures,
            models.additive_monoid,
            model.evidence,
            model.operations[0].clone(),
        )
    }

    fn valid_candidate(
        registry: &EvidenceRegistry,
        structures: &StructureGraph,
        model: ModelId,
        evidence: EvidenceId,
        operation: ResolvedOperation,
    ) -> OperationalReassociationEvidence {
        let carrier = registry.model(model).unwrap().sort_mapping[0];
        OperationalReassociationEvidence {
            model,
            operation_ordinal: 0,
            operation_fingerprint: fingerprint_resolved_operation(&operation, structures),
            operation,
            representation: RepresentationSemanticFingerprint(fingerprint_structure(
                carrier, structures,
            )),
            target: TargetLayoutFingerprint(7),
            associativity_law: LawId::MonoidAssociativity,
            associativity_evidence: evidence,
            evidence_policy: EvidencePolicy::Standard,
            operation_semantics: ConcreteOperationSemantics::Integer(
                IntegerOperationSemanticsFingerprint::WRAPPING_I64,
            ),
            status_behavior: ReassociationStatusBehavior::Neutral,
            trap_behavior: ReassociationTrapBehavior::NonTrapping,
            allocation_behavior: ReassociationAllocationBehavior::AllocationFree,
            ownership_behavior: ReassociationOwnershipBehavior::OwnershipNeutral,
            floating_policy_requirement: FloatingPointOptimizationPolicyRequirement::NONE,
            active_floating_policy: FloatingPointOptimizationPolicy::STRICT_IEEE,
        }
    }

    fn custom_fixture(
        carrier_scalar: Leaf,
        source_fields: &[Leaf],
        product_source: bool,
        target_scalar: Leaf,
        primitive: PrimitiveId,
    ) -> (
        EvidenceRegistry,
        StructureGraph,
        OperationalReassociationEvidence,
    ) {
        let mut structures = StructureGraph::new();
        // Equal structures intentionally have distinct arena identities.
        let carrier = carrier_scalar.push(&mut structures);
        let source = if product_source {
            let fields = source_fields
                .iter()
                .map(|scalar| scalar.push(&mut structures))
                .collect();
            structures.nodes.push(ConcreteStructure::Product { fields })
        } else {
            source_fields[0].push(&mut structures)
        };
        let target = target_scalar.push(&mut structures);
        let signature = ConcreteMorphismSignature { source, target };
        let mut registry = EvidenceRegistry::new();
        let theory = registry.register_theory(AlgebraicTheory {
            name: "ForgedMonoid".into(),
            sort_count: 1,
            operations: Box::new([TheoryOperation {
                name: "combine".into(),
                signature: signature.clone(),
            }]),
            laws: Box::new([TheoryLaw {
                name: "associative".into(),
            }]),
        });
        let model = registry
            .register_model(
                "ForgedModel",
                theory,
                Box::new([carrier]),
                Box::new([ResolvedOperation::Intrinsic {
                    primitive,
                    signature,
                    arity: 2,
                }]),
                true,
                EvidenceStatus::TrustedBuiltin,
            )
            .unwrap();
        let registered = registry.model(model).unwrap();
        let candidate = valid_candidate(
            &registry,
            &structures,
            model,
            registered.evidence,
            registered.operations[0].clone(),
        );
        (registry, structures, candidate)
    }

    #[test]
    fn forged_carrier_and_intrinsic_signature_are_rejected() {
        for (carrier, signature_scalar) in [(Leaf::Bool, Leaf::Bool), (Leaf::I64, Leaf::Bool)] {
            let fields = [signature_scalar, signature_scalar];
            let (algebra, structures, candidate) = custom_fixture(
                carrier,
                &fields,
                true,
                signature_scalar,
                PrimitiveId::I64AddWrapping,
            );
            assert_eq!(
                OperationalReassociationEvidenceRegistry::new().register_validated(
                    candidate,
                    &algebra,
                    &structures
                ),
                Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch)
            );
        }
    }

    #[test]
    fn equivalent_distinct_i64_signature_nodes_are_accepted() {
        // The last row mixes two realizations of the one I64 value space. It
        // was refused while realizations were node kinds; the law reads
        // meaning, and target signing checks each realization on its own.
        for (carrier, fields, target) in [
            (Leaf::I64, [Leaf::I64, Leaf::I64], Leaf::I64),
            (
                Leaf::MachineI64,
                [Leaf::MachineI64, Leaf::MachineI64],
                Leaf::MachineI64,
            ),
            (Leaf::I64, [Leaf::MachineI64, Leaf::I64], Leaf::I64),
        ] {
            for primitive in [PrimitiveId::I64AddWrapping, PrimitiveId::I64MulWrapping] {
                let (algebra, structures, candidate) =
                    custom_fixture(carrier, &fields, true, target, primitive);
                let carrier = algebra.model(candidate.model).unwrap().sort_mapping[0];
                let ResolvedOperation::Intrinsic { signature, .. } = &candidate.operation else {
                    unreachable!()
                };
                let ConcreteStructure::Product { fields } = &structures.nodes[signature.source]
                else {
                    unreachable!()
                };
                assert_ne!(signature.target, carrier);
                assert!(
                    fields
                        .iter()
                        .all(|f| *f != carrier && *f != signature.target)
                );
                assert!(
                    OperationalReassociationEvidenceRegistry::new()
                        .register_validated(candidate, &algebra, &structures)
                        .is_ok()
                );
            }
        }
    }

    #[test]
    fn malformed_wrapping_i64_signatures_are_rejected() {
        use Leaf::{Bool, I64};
        for (fields, product, target) in [
            (vec![I64, I64], true, Bool),
            (vec![I64], true, I64),
            (vec![], true, I64),
            (vec![I64, I64, I64], true, I64),
            (vec![I64], false, I64),
            (vec![Bool, I64], true, I64),
            (vec![I64, Bool], true, I64),
        ] {
            let (algebra, structures, candidate) =
                custom_fixture(I64, &fields, product, target, PrimitiveId::I64AddWrapping);
            assert_eq!(
                OperationalReassociationEvidenceRegistry::new().register_validated(
                    candidate,
                    &algebra,
                    &structures
                ),
                Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch)
            );
        }
    }

    #[test]
    fn checked_and_saturating_add_mul_fail_through_registration() {
        for primitive in [
            PrimitiveId::I64AddChecked,
            PrimitiveId::I64AddSaturating,
            PrimitiveId::I64MulChecked,
            PrimitiveId::I64MulSaturating,
        ] {
            let (algebra, structures, candidate) = custom_fixture(
                Leaf::I64,
                &[Leaf::I64, Leaf::I64],
                true,
                Leaf::I64,
                primitive,
            );
            assert_eq!(
                OperationalReassociationEvidenceRegistry::new().register_validated(
                    candidate,
                    &algebra,
                    &structures
                ),
                Err(ReassociationAuthorizationError::UnsupportedOperation)
            );
        }
    }

    #[test]
    fn authorized_total_integer_operation_is_validated() {
        let (registry, structures, model, evidence, operation) = fixture();
        let candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        assert!(validate_operational_reassociation(candidate, &registry, &structures).is_ok());
    }

    #[test]
    fn only_explicit_wrapping_integer_identities_are_reassociation_candidates() {
        assert!(is_supported_wrapping_associative_primitive(
            PrimitiveId::I64AddWrapping
        ));
        assert!(is_supported_wrapping_associative_primitive(
            PrimitiveId::I64MulWrapping
        ));
        for rejected in [
            PrimitiveId::I64AddChecked,
            PrimitiveId::I64AddSaturating,
            PrimitiveId::I64MulChecked,
            PrimitiveId::I64MulSaturating,
        ] {
            assert!(!is_supported_wrapping_associative_primitive(rejected));
        }
    }

    #[test]
    fn incompatible_status_and_width_semantics_fail_closed() {
        let (registry, structures, model, evidence, operation) = fixture();
        let mut candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        candidate.status_behavior = ReassociationStatusBehavior::ObservableIntermediateFailure;
        assert_eq!(
            validate_operational_reassociation(candidate.clone(), &registry, &structures),
            Err(ReassociationAuthorizationError::ObservableStatus)
        );
        candidate.status_behavior = ReassociationStatusBehavior::Neutral;
        candidate.operation_semantics =
            ConcreteOperationSemantics::Integer(IntegerOperationSemanticsFingerprint {
                intermediate_width: 128,
                ..IntegerOperationSemanticsFingerprint::WRAPPING_I64
            });
        assert_eq!(
            validate_operational_reassociation(candidate, &registry, &structures),
            Err(ReassociationAuthorizationError::IntegerWidthOrOverflowMismatch)
        );
    }

    #[test]
    fn strict_ieee_rejects_floating_reassociation() {
        let (registry, structures, model, evidence, operation) = fixture();
        let mut candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        candidate.operation_semantics = ConcreteOperationSemantics::IeeeF64;
        candidate.floating_policy_requirement = FloatingPointOptimizationPolicyRequirement {
            require_reassociation: true,
            ..FloatingPointOptimizationPolicyRequirement::NONE
        };
        assert_eq!(
            validate_operational_reassociation(candidate, &registry, &structures),
            Err(ReassociationAuthorizationError::FloatingPointPolicyRejected)
        );
    }

    #[test]
    fn model_operation_policy_and_tamper_mismatches_are_rejected() {
        let (registry, structures, model, evidence, operation) = fixture();
        let mut candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        candidate.model = ModelId::new(model.as_u32() as usize + 1);
        assert!(validate_operational_reassociation(candidate, &registry, &structures).is_err());

        let (registry, structures, model, evidence, operation) = fixture();
        let mut candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        candidate.operation = ResolvedOperation::Intrinsic {
            primitive: PrimitiveId::I64MulWrapping,
            signature: ConcreteMorphismSignature {
                source: StructureId::new(3),
                target: StructureId::new(1),
            },
            arity: 2,
        };
        assert_eq!(
            validate_operational_reassociation(candidate, &registry, &structures),
            Err(ReassociationAuthorizationError::OperationMismatch)
        );

        let (registry, structures, model, evidence, operation) = fixture();
        let mut candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        candidate.evidence_policy = EvidencePolicy::Certified;
        assert_eq!(
            validate_operational_reassociation(candidate, &registry, &structures),
            Err(ReassociationAuthorizationError::InsufficientEvidenceQuality)
        );

        let (registry, structures, model, evidence, operation) = fixture();
        let mut candidate = valid_candidate(&registry, &structures, model, evidence, operation);
        candidate.operation_fingerprint = ResolvedOperationFingerprint(
            crate::compiler::optimizer_fingerprint::StableCandidateFingerprint([9; 4]),
        );
        assert_eq!(
            validate_operational_reassociation(candidate, &registry, &structures),
            Err(ReassociationAuthorizationError::OperationFingerprintMismatch)
        );
    }

    #[test]
    fn floating_policy_changes_operational_evidence_fingerprint() {
        let (registry, structures, model, evidence, operation) = fixture();
        let strict = valid_candidate(&registry, &structures, model, evidence, operation);
        let mut relaxed = strict.clone();
        relaxed.active_floating_policy.allow_reassociation = true;
        assert_ne!(
            fingerprint_operational_evidence(&strict, &registry, &structures),
            fingerprint_operational_evidence(&relaxed, &registry, &structures)
        );
    }
}
