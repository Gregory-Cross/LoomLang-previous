//! Sole EA-4-C final discharge, identity, and publication boundary.
//!
//! EA-4-A and EA-4-B remain private owning transactions. This module is the
//! only production code allowed to consume them into an EffectAudited
//! compiler typestate.

use super::*;

const FINAL_RECORD_DOMAIN: &[u8] = b"loom.effect-audit.ea4-c.final-record";
const EVIDENCE_MANIFEST_DOMAIN: &[u8] = b"loom.effect-audit.ea4-c.evidence-manifest";
const DEFINITION_BINDING_DOMAIN: &[u8] = b"loom.effect-audit.ea4-c.definition-binding";
const PROGRAM_IDENTITY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-c.program-identity";
const READINESS_DOMAIN: &[u8] = b"loom.effect-audit.ea4-c.readiness";
const EA4C_VERSION: u16 = 1;
const WHOLE_EA4_AGGREGATE_LIMIT: usize = 268_435_456;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EffectAuditUnsupportedOrigin {
    DeclaredProtocolContract,
    VerifiedCertificate,
    TrustedPrimitiveContract,
    ImportedVerifiedContract,
    ExplicitAdmission,
}

impl EffectAuditUnsupportedOrigin {
    fn from_kind(kind: OperationalBoundClaimOriginKind) -> Self {
        match kind {
            OperationalBoundClaimOriginKind::DeclaredProtocolContract => {
                Self::DeclaredProtocolContract
            }
            OperationalBoundClaimOriginKind::VerifiedCertificate => Self::VerifiedCertificate,
            OperationalBoundClaimOriginKind::TrustedPrimitiveContract(_) => {
                Self::TrustedPrimitiveContract
            }
            OperationalBoundClaimOriginKind::ImportedVerifiedContract => {
                Self::ImportedVerifiedContract
            }
            OperationalBoundClaimOriginKind::ExplicitAdmission => Self::ExplicitAdmission,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum EffectAuditFinalizationResource {
    OriginProofRecords,
    AdmissionProofRecords,
    FinalRecords,
    FinalRecordCanonicalBytes,
    EvidenceManifestCanonicalBytes,
    DefinitionBehaviorBindings,
    ProgramIdentityCanonicalBytes,
    ReadinessReconstructionWork,
    IndependentReconstructionWork,
    AggregateWork,
    WholeEa4AggregateWork,
}

impl EffectAuditFinalizationResource {
    const ALL: [Self; 11] = [
        Self::OriginProofRecords,
        Self::AdmissionProofRecords,
        Self::FinalRecords,
        Self::FinalRecordCanonicalBytes,
        Self::EvidenceManifestCanonicalBytes,
        Self::DefinitionBehaviorBindings,
        Self::ProgramIdentityCanonicalBytes,
        Self::ReadinessReconstructionWork,
        Self::IndependentReconstructionWork,
        Self::AggregateWork,
        Self::WholeEa4AggregateWork,
    ];

    fn index(self) -> usize {
        match self {
            Self::OriginProofRecords => 0,
            Self::AdmissionProofRecords => 1,
            Self::FinalRecords => 2,
            Self::FinalRecordCanonicalBytes => 3,
            Self::EvidenceManifestCanonicalBytes => 4,
            Self::DefinitionBehaviorBindings => 5,
            Self::ProgramIdentityCanonicalBytes => 6,
            Self::ReadinessReconstructionWork => 7,
            Self::IndependentReconstructionWork => 8,
            Self::AggregateWork => 9,
            Self::WholeEa4AggregateWork => 10,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EffectAuditFinalizationBudgets {
    limits: [usize; 11],
}

impl Default for EffectAuditFinalizationBudgets {
    fn default() -> Self {
        Self {
            limits: [
                262_144,
                262_144,
                262_144,
                128 * 1024 * 1024,
                128 * 1024 * 1024,
                262_144,
                128 * 1024 * 1024,
                8_388_608,
                8_388_608,
                268_435_456,
                WHOLE_EA4_AGGREGATE_LIMIT,
            ],
        }
    }
}

impl EffectAuditFinalizationBudgets {
    fn limit(self, resource: EffectAuditFinalizationResource) -> usize {
        self.limits[resource.index()]
    }

    #[cfg(test)]
    fn with_limit(mut self, resource: EffectAuditFinalizationResource, limit: usize) -> Self {
        self.limits[resource.index()] = limit;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EffectAuditFinalizationUsage {
    values: BTreeMap<EffectAuditFinalizationResource, usize>,
}

#[derive(Clone, Debug)]
struct EffectAuditFinalizationMeter {
    budgets: EffectAuditFinalizationBudgets,
    usage: EffectAuditFinalizationUsage,
}

impl EffectAuditFinalizationMeter {
    fn new(budgets: EffectAuditFinalizationBudgets) -> Self {
        Self {
            budgets,
            usage: EffectAuditFinalizationUsage {
                values: BTreeMap::new(),
            },
        }
    }

    fn charge(
        &mut self,
        resource: EffectAuditFinalizationResource,
        amount: usize,
    ) -> Result<(), EffectAuditFinalizationError> {
        let attempted = self
            .usage
            .values
            .get(&resource)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(EffectAuditFinalizationError::BudgetArithmeticOverflow(
                resource,
            ))?;
        if attempted > self.budgets.limit(resource) {
            return Err(EffectAuditFinalizationError::BudgetExceeded {
                resource,
                budget: self.budgets.limit(resource),
                attempted,
            });
        }
        if !matches!(
            resource,
            EffectAuditFinalizationResource::AggregateWork
                | EffectAuditFinalizationResource::WholeEa4AggregateWork
        ) {
            let aggregate = self
                .usage
                .values
                .get(&EffectAuditFinalizationResource::AggregateWork)
                .copied()
                .unwrap_or(0)
                .checked_add(amount)
                .ok_or(EffectAuditFinalizationError::BudgetArithmeticOverflow(
                    EffectAuditFinalizationResource::AggregateWork,
                ))?;
            if aggregate
                > self
                    .budgets
                    .limit(EffectAuditFinalizationResource::AggregateWork)
            {
                return Err(EffectAuditFinalizationError::BudgetExceeded {
                    resource: EffectAuditFinalizationResource::AggregateWork,
                    budget: self
                        .budgets
                        .limit(EffectAuditFinalizationResource::AggregateWork),
                    attempted: aggregate,
                });
            }
            self.usage
                .values
                .insert(EffectAuditFinalizationResource::AggregateWork, aggregate);
        }
        self.usage.values.insert(resource, attempted);
        Ok(())
    }

    fn aggregate(&self) -> usize {
        self.usage
            .values
            .get(&EffectAuditFinalizationResource::AggregateWork)
            .copied()
            .unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EffectAuditFinalizationStage {
    Ea4aValidation,
    Ea4bValidation,
    StructuralCompletionGate,
    FirstPolicySelection,
    FirstOriginValidation,
    FirstCompletedProfileCheck,
    FirstOperationalComparison,
    FirstFinalRecord,
    EvidenceManifestConstruction,
    DefinitionBindingConstruction,
    ProgramIdentityConstruction,
    ReadinessReconstruction,
    IndependentReconstruction,
    EffectAuditedAssembly,
    FinalPublication,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum EffectAuditFinalizationError {
    #[error("EA-4-C retained EA-4-A source authority is inconsistent")]
    Ea4aSourceAuthorityMismatch,
    #[error("EA-4-C retained EA-4-B completed behavior authority is inconsistent: {0}")]
    Ea4bSourceAuthorityMismatch(String),
    #[error("EA-4-C source is fixture authority and cannot publish production EffectAudited")]
    FixtureAuthorityInProduction,
    #[error("EA-4-C use disposition or declaration relation is inconsistent")]
    UseDispositionMismatch,
    #[error("EA-4-C origin {0:?} has no supported V1 production verifier")]
    UnsupportedInEa4V1(EffectAuditUnsupportedOrigin),
    #[error("EA-4-C open protocol admission authority is unavailable")]
    UnsupportedOpenProtocolAdmission,
    #[error("EA-4-C completed behavior cannot be represented by the retained V1 claim")]
    UnsupportedCompletedContractProfile,
    #[error("EA-4-C endpoint proof authority is inconsistent")]
    EndpointProofMismatch,
    #[error("EA-4-C final record table is incomplete, duplicated, or noncanonical")]
    FinalRecordMismatch,
    #[error("EA-4-C definition-to-behavior binding is inconsistent")]
    DefinitionBehaviorBindingMismatch,
    #[error("EA-4-C evidence manifest is inconsistent")]
    EvidenceManifestMismatch,
    #[error("EA-4-C final program identity is inconsistent")]
    ProgramIdentityMismatch,
    #[error("EA-4-C matching digest names unequal canonical bytes in {0}")]
    CanonicalDigestCollision(&'static str),
    #[error("EA-4-C independent reconstruction disagrees with staged authority")]
    IndependentReconstructionMismatch,
    #[error("EA-4-C canonical encoding arithmetic overflow")]
    CanonicalEncodingOverflow,
    #[error("EA-4-C failure injected after {0:?}")]
    InjectedFailure(EffectAuditFinalizationStage),
    #[error("EA-4-C {resource:?} exceeded budget {budget} at charge {attempted}")]
    BudgetExceeded {
        resource: EffectAuditFinalizationResource,
        budget: usize,
        attempted: usize,
    },
    #[error("EA-4-C {0:?} budget arithmetic overflow")]
    BudgetArithmeticOverflow(EffectAuditFinalizationResource),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinalRecordKind {
    CompleteMatch,
    CandidateConformance,
    OpenProtocolAdmission,
    InapplicableUse,
}

impl FinalRecordKind {
    fn tag(self) -> u8 {
        match self {
            Self::CompleteMatch => 0x01,
            Self::CandidateConformance => 0x02,
            Self::OpenProtocolAdmission => 0x03,
            Self::InapplicableUse => 0x04,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EffectAuditFinalRecord {
    kind: FinalRecordKind,
    use_bytes: Box<[u8]>,
    declaration_bytes: Box<[u8]>,
    behavior_identity_bytes: Option<Box<[u8]>>,
    proof_or_admission_bytes: Box<[u8]>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EffectAuditFinalRecordTable {
    records: Box<[EffectAuditFinalRecord]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EffectAuditEvidenceManifestIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DefinitionBehaviorBinding {
    definition: CanonicalDefinitionIdentity,
    component: CompletedOperationalComponentIdentity,
    component_entry_ordinal: u32,
    behavior: CompletedOperationalBehaviorIdentity,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DefinitionBehaviorBindings {
    records: Box<[DefinitionBehaviorBinding]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EffectAuditedProgramIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EffectAuditFinalReadiness {
    counts: [usize; 12],
    work_usage: Ea4TotalUsage,
    canonical_bytes: Box<[u8]>,
}

/// Normalized EA-4 work authority. Each predecessor meter is stage-only: A
/// contains only `Ea4aResource` charges, B only `Ea4bResource` charges, and C
/// only `EffectAuditFinalizationResource` charges. Their checked sum therefore
/// counts every retained stage charge exactly once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ea4TotalUsage {
    ea4a_stage_work: usize,
    ea4b_stage_work: usize,
    ea4c_stage_work: usize,
    total_ea4_work: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct EffectAuditFinalCore {
    final_records: EffectAuditFinalRecordTable,
    evidence_manifest: EffectAuditEvidenceManifestIdentity,
    definition_bindings: DefinitionBehaviorBindings,
    program_identity: EffectAuditedProgramIdentity,
}

/// Sole compiler-internal semantic artifact published by EA-4-C.
///
/// It deliberately has no Clone, Default, raw-parts, serialization, mutable
/// table, or optimizer-opening API.
#[derive(Debug)]
pub(crate) struct EffectAuditedMonoCatProgram {
    completed: EffectAuditBehaviorCompletionSession,
    final_records: EffectAuditFinalRecordTable,
    evidence_manifest: EffectAuditEvidenceManifestIdentity,
    definition_bindings: DefinitionBehaviorBindings,
    program_identity: EffectAuditedProgramIdentity,
    readiness: EffectAuditFinalReadiness,
    resource_usage: EffectAuditFinalizationUsage,
}

impl EffectAuditedMonoCatProgram {
    pub(crate) fn program_identity_bytes(&self) -> &[u8] {
        &self.program_identity.canonical_bytes
    }

    pub(crate) fn evidence_manifest_bytes(&self) -> &[u8] {
        &self.evidence_manifest.canonical_bytes
    }

    pub(crate) fn completed_component_count(&self) -> usize {
        self.completed.components.records.len()
    }

    pub(crate) fn definition_binding_count(&self) -> usize {
        self.definition_bindings.records.len()
    }

    pub(crate) fn final_record_count(&self) -> usize {
        self.final_records.records.len()
    }

    pub(crate) fn readiness_counts(&self) -> &[usize; 12] {
        &self.readiness.counts
    }

    pub(crate) fn aggregate_work(&self) -> usize {
        self.readiness.work_usage.total_ea4_work
    }
}

/// Sole owning production EA-4-C transition.
pub(crate) struct EffectAuditFinalization;

impl EffectAuditFinalization {
    pub(crate) fn run(
        ea3e: Ea3eReadyOperationalProgram,
    ) -> Result<EffectAuditedMonoCatProgram, EffectAuditFinalizationError> {
        run_internal(ea3e, EffectAuditFinalizationBudgets::default(), None)
    }
}

fn run_internal(
    ea3e: Ea3eReadyOperationalProgram,
    budgets: EffectAuditFinalizationBudgets,
    injected: Option<EffectAuditFinalizationStage>,
) -> Result<EffectAuditedMonoCatProgram, EffectAuditFinalizationError> {
    let ea4a = prepare_ea4a(ea3e, Ea4aBudgets::default(), None).map_err(map_a_error)?;
    fail_after_c(injected, EffectAuditFinalizationStage::Ea4aValidation)?;
    let completed = prepare_ea4b(ea4a, Ea4bBudgets::default(), None).map_err(map_b_error)?;
    validate_ea4b_session(&completed).map_err(map_b_error)?;
    fail_after_c(injected, EffectAuditFinalizationStage::Ea4bValidation)?;
    validate_production_authority(&completed)?;
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::StructuralCompletionGate,
    )?;

    let mut meter = EffectAuditFinalizationMeter::new(budgets);
    let core = derive_final_core(&completed, &mut meter, injected)?;
    let mut independent_meter = EffectAuditFinalizationMeter::new(budgets);
    let independent = derive_final_core(&completed, &mut independent_meter, None)?;
    ensure_final_digest_bytes_agree(&core, &independent)?;
    if core != independent {
        return Err(EffectAuditFinalizationError::IndependentReconstructionMismatch);
    }
    meter.charge(
        EffectAuditFinalizationResource::IndependentReconstructionWork,
        independent_meter.aggregate(),
    )?;
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::IndependentReconstruction,
    )?;
    let readiness = reconstruct_final_readiness(&completed, &core, &mut meter)?;
    let independently_reconstructed_work_usage = reconstruct_ea4_total_usage(
        &completed,
        &meter.usage,
        budgets.limit(EffectAuditFinalizationResource::WholeEa4AggregateWork),
    )?;
    if independently_reconstructed_work_usage != readiness.work_usage {
        return Err(EffectAuditFinalizationError::IndependentReconstructionMismatch);
    }
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::ReadinessReconstruction,
    )?;

    let EffectAuditFinalCore {
        final_records,
        evidence_manifest,
        definition_bindings,
        program_identity,
    } = core;
    let published = EffectAuditedMonoCatProgram {
        completed,
        final_records,
        evidence_manifest,
        definition_bindings,
        program_identity,
        readiness,
        resource_usage: meter.usage,
    };
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::EffectAuditedAssembly,
    )?;
    validate_published(&published)?;
    fail_after_c(injected, EffectAuditFinalizationStage::FinalPublication)?;
    Ok(published)
}

fn validate_production_authority(
    completed: &EffectAuditBehaviorCompletionSession,
) -> Result<(), EffectAuditFinalizationError> {
    if completed.ea4a.ea3e.propagation.profile.kind != EndpointProfileKind::ProductionV1
        || !completed.ea4a.ea3e.propagation.witnesses.records.is_empty()
        || !completed.ea4a.ea3e.propagation.proofs.is_empty()
    {
        return Err(EffectAuditFinalizationError::FixtureAuthorityInProduction);
    }
    Ok(())
}

fn derive_final_core(
    completed: &EffectAuditBehaviorCompletionSession,
    meter: &mut EffectAuditFinalizationMeter,
    injected: Option<EffectAuditFinalizationStage>,
) -> Result<EffectAuditFinalCore, EffectAuditFinalizationError> {
    let final_records = select_final_records(completed, meter, injected)?;
    let evidence_manifest = construct_evidence_manifest(completed, &final_records, meter)?;
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::EvidenceManifestConstruction,
    )?;
    let definition_bindings = construct_definition_bindings(completed, meter)?;
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::DefinitionBindingConstruction,
    )?;
    let program_identity =
        construct_program_identity(completed, &definition_bindings, &evidence_manifest, meter)?;
    fail_after_c(
        injected,
        EffectAuditFinalizationStage::ProgramIdentityConstruction,
    )?;
    Ok(EffectAuditFinalCore {
        final_records,
        evidence_manifest,
        definition_bindings,
        program_identity,
    })
}

fn select_final_records(
    completed: &EffectAuditBehaviorCompletionSession,
    meter: &mut EffectAuditFinalizationMeter,
    injected: Option<EffectAuditFinalizationStage>,
) -> Result<EffectAuditFinalRecordTable, EffectAuditFinalizationError> {
    let outcomes = &completed.ea4a.staged_policy_outcomes.records;
    if !outcomes
        .windows(2)
        .all(|pair| pair[0].canonical_use_bytes < pair[1].canonical_use_bytes)
    {
        return Err(EffectAuditFinalizationError::UseDispositionMismatch);
    }
    let mut records = Vec::with_capacity(outcomes.len());
    for outcome in outcomes.iter() {
        fail_after_c(injected, EffectAuditFinalizationStage::FirstPolicySelection)?;
        let use_record = exactly_one_use(&completed.ea4a.ea3e, outcome.use_id)?;
        let declaration = exactly_one_declaration(&completed.ea4a.ea3e, outcome.declaration)?;
        if use_record.declaration != outcome.declaration
            || use_record.canonical_bytes != outcome.canonical_use_bytes
        {
            return Err(EffectAuditFinalizationError::UseDispositionMismatch);
        }
        match &outcome.outcome {
            Ea4PolicyOutcomeKind::InapplicabilityValidatedForFinalization { proof_bytes } => {
                let inapplicable =
                    exactly_one_inapplicable(&completed.ea4a.ea3e, outcome.use_id)
                        .map_err(|_| EffectAuditFinalizationError::EndpointProofMismatch)?;
                if inapplicable.proof_bytes.as_ref() != proof_bytes.as_ref() {
                    return Err(EffectAuditFinalizationError::EndpointProofMismatch);
                }
                let record = construct_final_record(
                    FinalRecordKind::InapplicableUse,
                    &use_record.canonical_bytes,
                    &declaration.canonical_bytes,
                    None,
                    proof_bytes,
                )?;
                meter.charge(EffectAuditFinalizationResource::FinalRecords, 1)?;
                meter.charge(
                    EffectAuditFinalizationResource::FinalRecordCanonicalBytes,
                    record.canonical_bytes.len(),
                )?;
                fail_after_c(injected, EffectAuditFinalizationStage::FirstFinalRecord)?;
                records.push(record);
            }
            Ea4PolicyOutcomeKind::AdmissionAuthorityUnavailable { .. } => {
                return Err(EffectAuditFinalizationError::UnsupportedOpenProtocolAdmission);
            }
            Ea4PolicyOutcomeKind::UnsupportedOrigin { origin, .. } => {
                fail_after_c(
                    injected,
                    EffectAuditFinalizationStage::FirstOriginValidation,
                )?;
                return Err(EffectAuditFinalizationError::UnsupportedInEa4V1(
                    EffectAuditUnsupportedOrigin::from_kind(*origin),
                ));
            }
        }
    }
    records.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if records
        .windows(2)
        .any(|pair| pair[0].canonical_bytes == pair[1].canonical_bytes)
    {
        return Err(EffectAuditFinalizationError::FinalRecordMismatch);
    }
    Ok(EffectAuditFinalRecordTable {
        records: records.into_boxed_slice(),
    })
}

fn exactly_one_use(
    ea3e: &Ea3eReadyOperationalProgram,
    id: ExplicitBoundUseId,
) -> Result<&ExplicitBoundUse, EffectAuditFinalizationError> {
    let mut matches = ea3e
        .bound_uses
        .records
        .iter()
        .filter(|record| record.id == id);
    let record = matches
        .next()
        .ok_or(EffectAuditFinalizationError::UseDispositionMismatch)?;
    if matches.next().is_some() {
        return Err(EffectAuditFinalizationError::UseDispositionMismatch);
    }
    Ok(record)
}

fn exactly_one_declaration(
    ea3e: &Ea3eReadyOperationalProgram,
    id: ExplicitBoundDeclarationId,
) -> Result<&ExplicitBoundDeclaration, EffectAuditFinalizationError> {
    let mut matches = ea3e
        .bound_declarations
        .records
        .iter()
        .filter(|record| record.id == id);
    let record = matches
        .next()
        .ok_or(EffectAuditFinalizationError::UseDispositionMismatch)?;
    if matches.next().is_some() {
        return Err(EffectAuditFinalizationError::UseDispositionMismatch);
    }
    Ok(record)
}

fn construct_final_record(
    kind: FinalRecordKind,
    use_bytes: &[u8],
    declaration_bytes: &[u8],
    behavior_identity_bytes: Option<&[u8]>,
    proof_or_admission_bytes: &[u8],
) -> Result<EffectAuditFinalRecord, EffectAuditFinalizationError> {
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, FINAL_RECORD_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    bytes.push(kind.tag());
    put_c_bytes(&mut bytes, use_bytes)?;
    put_c_bytes(&mut bytes, declaration_bytes)?;
    match behavior_identity_bytes {
        Some(value) => {
            bytes.push(1);
            put_c_bytes(&mut bytes, value)?;
        }
        None => bytes.push(0),
    }
    put_c_bytes(&mut bytes, proof_or_admission_bytes)?;
    let fingerprint = stable_fingerprint(FINAL_RECORD_DOMAIN, &bytes);
    Ok(EffectAuditFinalRecord {
        kind,
        use_bytes: use_bytes.into(),
        declaration_bytes: declaration_bytes.into(),
        behavior_identity_bytes: behavior_identity_bytes.map(Into::into),
        proof_or_admission_bytes: proof_or_admission_bytes.into(),
        canonical_bytes: bytes.into_boxed_slice(),
        fingerprint,
    })
}

fn construct_evidence_manifest(
    completed: &EffectAuditBehaviorCompletionSession,
    final_records: &EffectAuditFinalRecordTable,
    meter: &mut EffectAuditFinalizationMeter,
) -> Result<EffectAuditEvidenceManifestIdentity, EffectAuditFinalizationError> {
    let ea3e = &completed.ea4a.ea3e;
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, EVIDENCE_MANIFEST_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    put_c_bytes(
        &mut bytes,
        ea3e.propagation
            .base
            .source_binding
            .identity
            .canonical_bytes(),
    )?;
    put_c_bytes(&mut bytes, &ea3e.propagation.profile.canonical_bytes)?;
    put_c_bytes(&mut bytes, &ea3e.readiness.canonical_bytes)?;
    put_c_bytes(&mut bytes, &ea3e.bound_declarations.bounds_authority_bytes)?;
    put_c_bytes(&mut bytes, &completed.ea4a.origin_registry.canonical_bytes)?;
    put_c_bytes(&mut bytes, &completed.behavior_schema.canonical_bytes)?;

    put_c_len(
        &mut bytes,
        completed.ea4a.disposition_inventory.dispositions.len(),
    )?;
    for disposition in completed.ea4a.disposition_inventory.dispositions.iter() {
        put_c_bytes(&mut bytes, &disposition.canonical_bytes)?;
    }
    put_c_len(&mut bytes, final_records.records.len())?;
    for record in final_records.records.iter() {
        put_c_bytes(&mut bytes, &record.canonical_bytes)?;
    }
    put_c_len(
        &mut bytes,
        completed.ea4a.disposition_inventory.maximal_unknown.len(),
    )?;
    for record in completed.ea4a.disposition_inventory.maximal_unknown.iter() {
        put_c_bytes(&mut bytes, &record.canonical_bytes)?;
    }
    put_c_len(
        &mut bytes,
        completed
            .ea4a
            .disposition_inventory
            .unused_declarations
            .len(),
    )?;
    for declaration in completed
        .ea4a
        .disposition_inventory
        .unused_declarations
        .iter()
    {
        put_c_bytes(
            &mut bytes,
            &exactly_one_declaration(ea3e, *declaration)?.canonical_bytes,
        )?;
    }
    put_c_len(&mut bytes, completed.components.records.len())?;
    for component in completed.components.records.iter() {
        put_c_bytes(&mut bytes, &component.identity.canonical_bytes)?;
    }
    put_c_len(&mut bytes, completed.behavior_identities.records.len())?;
    for behavior in completed.behavior_identities.records.iter() {
        put_c_bytes(&mut bytes, &behavior.canonical_bytes)?;
    }
    // Current production profile deliberately has no source witness, selected
    // endpoint proof, origin proof, admission proof, or conformance discharge.
    for count in [
        ea3e.propagation.witnesses.records.len(),
        ea3e.propagation.proofs.len(),
        0usize,
        0usize,
    ] {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| EffectAuditFinalizationError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    meter.charge(
        EffectAuditFinalizationResource::EvidenceManifestCanonicalBytes,
        bytes.len(),
    )?;
    Ok(EffectAuditEvidenceManifestIdentity {
        fingerprint: stable_fingerprint(EVIDENCE_MANIFEST_DOMAIN, &bytes),
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn construct_definition_bindings(
    completed: &EffectAuditBehaviorCompletionSession,
    meter: &mut EffectAuditFinalizationMeter,
) -> Result<DefinitionBehaviorBindings, EffectAuditFinalizationError> {
    let mut records = Vec::with_capacity(completed.definition_summaries.records.len());
    for summary in completed.definition_summaries.records.iter() {
        let mut bytes = Vec::new();
        put_c_bytes(&mut bytes, DEFINITION_BINDING_DOMAIN)?;
        bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
        put_c_bytes(&mut bytes, summary.definition.canonical_bytes())?;
        put_c_bytes(&mut bytes, &summary.component.canonical_bytes)?;
        bytes.extend_from_slice(&summary.component_entry_ordinal.to_le_bytes());
        put_c_bytes(
            &mut bytes,
            &summary.completed_behavior_identity.canonical_bytes,
        )?;
        meter.charge(
            EffectAuditFinalizationResource::DefinitionBehaviorBindings,
            1,
        )?;
        records.push(DefinitionBehaviorBinding {
            definition: summary.definition.clone(),
            component: summary.component.clone(),
            component_entry_ordinal: summary.component_entry_ordinal,
            behavior: summary.completed_behavior_identity.clone(),
            canonical_bytes: bytes.into_boxed_slice(),
        });
    }
    records.sort_by(|left, right| {
        left.definition
            .canonical_bytes()
            .cmp(right.definition.canonical_bytes())
    });
    if records.windows(2).any(|pair| {
        pair[0].definition.canonical_bytes() == pair[1].definition.canonical_bytes()
            || pair[0].canonical_bytes == pair[1].canonical_bytes
    }) {
        return Err(EffectAuditFinalizationError::DefinitionBehaviorBindingMismatch);
    }
    if records.len() != completed.definition_summaries.records.len() {
        return Err(EffectAuditFinalizationError::DefinitionBehaviorBindingMismatch);
    }
    Ok(DefinitionBehaviorBindings {
        records: records.into_boxed_slice(),
    })
}

fn construct_program_identity(
    completed: &EffectAuditBehaviorCompletionSession,
    bindings: &DefinitionBehaviorBindings,
    evidence: &EffectAuditEvidenceManifestIdentity,
    meter: &mut EffectAuditFinalizationMeter,
) -> Result<EffectAuditedProgramIdentity, EffectAuditFinalizationError> {
    let components = canonical_component_inventory(completed)?;
    construct_program_identity_from_inventory(completed, &components, bindings, evidence, meter)
}

fn canonical_component_inventory(
    completed: &EffectAuditBehaviorCompletionSession,
) -> Result<Vec<Box<[u8]>>, EffectAuditFinalizationError> {
    let mut components = completed
        .components
        .records
        .iter()
        .map(|record| record.identity.canonical_bytes.clone())
        .collect::<Vec<_>>();
    components.sort();
    if components.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(EffectAuditFinalizationError::ProgramIdentityMismatch);
    }
    Ok(components)
}

fn construct_program_identity_from_inventory(
    completed: &EffectAuditBehaviorCompletionSession,
    component_inventory: &[Box<[u8]>],
    bindings: &DefinitionBehaviorBindings,
    evidence: &EffectAuditEvidenceManifestIdentity,
    meter: &mut EffectAuditFinalizationMeter,
) -> Result<EffectAuditedProgramIdentity, EffectAuditFinalizationError> {
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, PROGRAM_IDENTITY_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    put_c_bytes(
        &mut bytes,
        completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .identity
            .canonical_bytes(),
    )?;
    put_c_bytes(
        &mut bytes,
        &completed.ea4a.ea3e.propagation.profile.canonical_bytes,
    )?;
    put_c_bytes(&mut bytes, &completed.behavior_schema.canonical_bytes)?;
    let mut components = component_inventory.to_vec();
    components.sort();
    if components.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(EffectAuditFinalizationError::ProgramIdentityMismatch);
    }
    put_c_len(&mut bytes, components.len())?;
    for component in components {
        put_c_bytes(&mut bytes, &component)?;
    }
    put_c_len(&mut bytes, bindings.records.len())?;
    for binding in bindings.records.iter() {
        put_c_bytes(&mut bytes, &binding.canonical_bytes)?;
    }
    put_c_bytes(&mut bytes, &evidence.canonical_bytes)?;
    meter.charge(
        EffectAuditFinalizationResource::ProgramIdentityCanonicalBytes,
        bytes.len(),
    )?;
    Ok(EffectAuditedProgramIdentity {
        fingerprint: stable_fingerprint(PROGRAM_IDENTITY_DOMAIN, &bytes),
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn reconstruct_final_readiness(
    completed: &EffectAuditBehaviorCompletionSession,
    core: &EffectAuditFinalCore,
    meter: &mut EffectAuditFinalizationMeter,
) -> Result<EffectAuditFinalReadiness, EffectAuditFinalizationError> {
    meter.charge(
        EffectAuditFinalizationResource::ReadinessReconstructionWork,
        completed
            .definition_summaries
            .records
            .len()
            .checked_add(core.final_records.records.len())
            .ok_or(EffectAuditFinalizationError::BudgetArithmeticOverflow(
                EffectAuditFinalizationResource::ReadinessReconstructionWork,
            ))?,
    )?;
    let work_usage = reconstruct_ea4_total_usage(
        completed,
        &meter.usage,
        meter
            .budgets
            .limit(EffectAuditFinalizationResource::WholeEa4AggregateWork),
    )?;
    meter.charge(
        EffectAuditFinalizationResource::WholeEa4AggregateWork,
        work_usage.total_ea4_work,
    )?;
    let counts = [
        completed.ea4a.ea3e.bound_declarations.records.len(),
        completed.ea4a.ea3e.bound_uses.records.len(),
        completed.ea4a.disposition_inventory.maximal_unknown.len(),
        completed
            .ea4a
            .disposition_inventory
            .unused_declarations
            .len(),
        completed.components.records.len(),
        completed.definition_summaries.records.len(),
        completed.behavior_identities.records.len(),
        core.final_records.records.len(),
        0,
        0,
        0,
        work_usage.total_ea4_work,
    ];
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, READINESS_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    put_c_bytes(&mut bytes, &completed.readiness.canonical_bytes)?;
    put_c_bytes(&mut bytes, &core.evidence_manifest.canonical_bytes)?;
    put_c_bytes(&mut bytes, &core.program_identity.canonical_bytes)?;
    for count in counts {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| EffectAuditFinalizationError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    for count in [
        work_usage.ea4a_stage_work,
        work_usage.ea4b_stage_work,
        work_usage.ea4c_stage_work,
        work_usage.total_ea4_work,
    ] {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| EffectAuditFinalizationError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    Ok(EffectAuditFinalReadiness {
        counts,
        work_usage,
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn reconstruct_ea4_total_usage(
    completed: &EffectAuditBehaviorCompletionSession,
    ea4c_usage: &EffectAuditFinalizationUsage,
    whole_limit: usize,
) -> Result<Ea4TotalUsage, EffectAuditFinalizationError> {
    let ea4a_stage_work = completed
        .ea4a
        .usage
        .values
        .get(&Ea4aResource::AggregateWork)
        .copied()
        .unwrap_or(0);
    let ea4b_stage_work = completed
        .usage
        .values
        .get(&Ea4bResource::AggregateWork)
        .copied()
        .unwrap_or(0);
    let ea4c_stage_work = ea4c_usage
        .values
        .get(&EffectAuditFinalizationResource::AggregateWork)
        .copied()
        .unwrap_or(0);
    reconstruct_ea4_total_usage_from_stage_work(
        ea4a_stage_work,
        ea4b_stage_work,
        ea4c_stage_work,
        whole_limit,
    )
}

fn reconstruct_ea4_total_usage_from_stage_work(
    ea4a_stage_work: usize,
    ea4b_stage_work: usize,
    ea4c_stage_work: usize,
    whole_limit: usize,
) -> Result<Ea4TotalUsage, EffectAuditFinalizationError> {
    let b_and_c = ea4b_stage_work.checked_add(ea4c_stage_work).ok_or(
        EffectAuditFinalizationError::BudgetArithmeticOverflow(
            EffectAuditFinalizationResource::WholeEa4AggregateWork,
        ),
    )?;
    let total_ea4_work = ea4a_stage_work.checked_add(b_and_c).ok_or(
        EffectAuditFinalizationError::BudgetArithmeticOverflow(
            EffectAuditFinalizationResource::WholeEa4AggregateWork,
        ),
    )?;
    if total_ea4_work > whole_limit {
        return Err(EffectAuditFinalizationError::BudgetExceeded {
            resource: EffectAuditFinalizationResource::WholeEa4AggregateWork,
            budget: whole_limit,
            attempted: total_ea4_work,
        });
    }
    Ok(Ea4TotalUsage {
        ea4a_stage_work,
        ea4b_stage_work,
        ea4c_stage_work,
        total_ea4_work,
    })
}

fn validate_published(
    published: &EffectAuditedMonoCatProgram,
) -> Result<(), EffectAuditFinalizationError> {
    validate_ea4b_session(&published.completed).map_err(map_b_error)?;
    validate_production_authority(&published.completed)?;
    let mut meter = EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default());
    let core = derive_final_core(&published.completed, &mut meter, None)?;
    let mut independent_meter =
        EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default());
    let independent = derive_final_core(&published.completed, &mut independent_meter, None)?;
    ensure_final_digest_bytes_agree(&core, &independent)?;
    if core != independent {
        return Err(EffectAuditFinalizationError::IndependentReconstructionMismatch);
    }
    meter.charge(
        EffectAuditFinalizationResource::IndependentReconstructionWork,
        independent_meter.aggregate(),
    )?;
    let readiness = reconstruct_final_readiness(&published.completed, &core, &mut meter)?;
    if core.final_records != published.final_records
        || core.evidence_manifest != published.evidence_manifest
        || core.definition_bindings != published.definition_bindings
        || core.program_identity != published.program_identity
        || readiness != published.readiness
        || meter.usage != published.resource_usage
    {
        return Err(EffectAuditFinalizationError::IndependentReconstructionMismatch);
    }
    Ok(())
}

fn ensure_final_digest_bytes_agree(
    left: &EffectAuditFinalCore,
    right: &EffectAuditFinalCore,
) -> Result<(), EffectAuditFinalizationError> {
    if left.evidence_manifest.fingerprint == right.evidence_manifest.fingerprint
        && left.evidence_manifest.canonical_bytes != right.evidence_manifest.canonical_bytes
    {
        return Err(EffectAuditFinalizationError::CanonicalDigestCollision(
            "evidence-manifest",
        ));
    }
    if left.program_identity.fingerprint == right.program_identity.fingerprint
        && left.program_identity.canonical_bytes != right.program_identity.canonical_bytes
    {
        return Err(EffectAuditFinalizationError::CanonicalDigestCollision(
            "program-identity",
        ));
    }
    for (left, right) in left
        .final_records
        .records
        .iter()
        .zip(right.final_records.records.iter())
    {
        if left.fingerprint == right.fingerprint && left.canonical_bytes != right.canonical_bytes {
            return Err(EffectAuditFinalizationError::CanonicalDigestCollision(
                "final-record",
            ));
        }
    }
    Ok(())
}

fn map_a_error(error: Ea4aError) -> EffectAuditFinalizationError {
    match error {
        Ea4aError::Ea3eSourceAuthorityMismatch
        | Ea4aError::OriginRegistryMismatch
        | Ea4aError::ProducerCensusMismatch
        | Ea4aError::DispositionInventoryMismatch
        | Ea4aError::ClaimClassificationMismatch
        | Ea4aError::PolicyOutcomeMismatch
        | Ea4aError::InapplicabilityProofMismatch
        | Ea4aError::PrimitiveFactAuthorityMismatch => {
            EffectAuditFinalizationError::Ea4aSourceAuthorityMismatch
        }
        Ea4aError::CanonicalDigestCollision => {
            EffectAuditFinalizationError::CanonicalDigestCollision("ea4-a")
        }
        Ea4aError::CanonicalEncodingOverflow => {
            EffectAuditFinalizationError::CanonicalEncodingOverflow
        }
        Ea4aError::InjectedFailure(_) => EffectAuditFinalizationError::Ea4aSourceAuthorityMismatch,
        Ea4aError::BudgetExceeded {
            budget, attempted, ..
        } => EffectAuditFinalizationError::BudgetExceeded {
            resource: EffectAuditFinalizationResource::AggregateWork,
            budget,
            attempted,
        },
        Ea4aError::BudgetArithmeticOverflow(_) => {
            EffectAuditFinalizationError::BudgetArithmeticOverflow(
                EffectAuditFinalizationResource::AggregateWork,
            )
        }
    }
}

fn map_b_error(error: Ea4bError) -> EffectAuditFinalizationError {
    match error {
        Ea4bError::CanonicalDigestCollision => {
            EffectAuditFinalizationError::CanonicalDigestCollision("ea4-b")
        }
        Ea4bError::CanonicalEncodingOverflow => {
            EffectAuditFinalizationError::CanonicalEncodingOverflow
        }
        Ea4bError::BudgetExceeded {
            budget, attempted, ..
        } => EffectAuditFinalizationError::BudgetExceeded {
            resource: EffectAuditFinalizationResource::AggregateWork,
            budget,
            attempted,
        },
        Ea4bError::BudgetArithmeticOverflow(_) => {
            EffectAuditFinalizationError::BudgetArithmeticOverflow(
                EffectAuditFinalizationResource::AggregateWork,
            )
        }
        other => EffectAuditFinalizationError::Ea4bSourceAuthorityMismatch(other.to_string()),
    }
}

fn put_c_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), EffectAuditFinalizationError> {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| EffectAuditFinalizationError::CanonicalEncodingOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn put_c_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), EffectAuditFinalizationError> {
    put_c_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn fail_after_c(
    injected: Option<EffectAuditFinalizationStage>,
    stage: EffectAuditFinalizationStage,
) -> Result<(), EffectAuditFinalizationError> {
    if injected == Some(stage) {
        Err(EffectAuditFinalizationError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
