//! Independent finite-certificate replay and certified-model materialization.
//!
//! Traceability: impl:SEM-MODEL-EVIDENCE-001,
//! impl:SEM-EVIDENCE-VERIFICATION-METHOD-001, impl:SEM-EVIDENCE-TRUST-BASE-001,
//! impl:SEM-EVIDENCE-ASSUMPTIONS-001, impl:SEM-EVIDENCE-ERASURE-001.
//! Independent replay: impl:SEM-MASTERGRAPH-CERTIFIED-MODEL-VALIDATOR.

use crate::canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalReader, CanonicalWriter, Sha256V1,
    StableDigest, StableDigestAlgorithm, StableNormalizationContractId,
};
use crate::evidence::*;
use crate::identity::{
    DeclarationIdentityInput, IdentityLimits, SemanticContent, SemanticDeclarationDomain,
    StableDeclarationKey, StableIdentityError, StructuredName, content_fingerprint,
    declaration_key,
};
use crate::model::*;
use crate::model_validation::{ModelValidationError, prepare_concrete_model_core};
use crate::theory::AlgebraicTheoryBundle;
use std::collections::BTreeMap;
use std::fmt;

const MODEL_ARTIFACT_TAG: u16 = 0x1303;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceValidationError {
    Encoding(CanonicalEncodingError),
    Identity(StableIdentityError),
    Model(ModelValidationError),
    MissingLawEvidence(u16),
    DuplicateLawEvidence(u16),
    ExtraLawEvidence(u16),
    UnsupportedEvidenceMethod,
    UnknownChecker,
    WrongCheckerContract,
    NonemptyAssumptions,
    CertificateBindingMismatch(&'static str),
    CertificateTruthTable,
    CertificateRowCount { expected: usize, actual: usize },
    CertificateRow { index: usize },
    CertificateFingerprint,
    ModelStorageMismatch,
    ModelTypedEdgesMismatch,
    DuplicateModelConflict(StableDeclarationKey),
    LocalIdentityOverflow,
    InvalidArtifactTag(u16),
}

impl fmt::Display for EvidenceValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for EvidenceValidationError {}

impl From<CanonicalEncodingError> for EvidenceValidationError {
    fn from(value: CanonicalEncodingError) -> Self {
        Self::Encoding(value)
    }
}
impl From<StableIdentityError> for EvidenceValidationError {
    fn from(value: StableIdentityError) -> Self {
        Self::Identity(value)
    }
}
impl From<ModelValidationError> for EvidenceValidationError {
    fn from(value: ModelValidationError) -> Self {
        Self::Model(value)
    }
}

pub fn bool_associativity_checker_identity(
    limits: IdentityLimits,
) -> Result<EvidenceCheckerIdentity, EvidenceValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::FiniteCertificate,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_str("loom.mastergraph.bool-and-associativity")?;
    writer.write_u32(1)?;
    writer.write_str("false,true;lexicographic triples;exact BoolAnd replay")?;
    Ok(EvidenceCheckerIdentity {
        qualified_name: StructuredName::from_strings([
            "Loom",
            "MasterGraph",
            "BoolAndAssociativityChecker",
        ]),
        version: 1,
        contract_fingerprint: StableCheckerContractFingerprint(Sha256V1.digest(writer.as_bytes())),
    })
}

pub fn bool_finite_environment_fingerprint() -> StableDigest {
    StableDigest([
        0x42, 0x4f, 0x4f, 0x4c, 0x2d, 0x46, 0x49, 0x4e, 0x49, 0x54, 0x45, 0x2d, 0x56, 0x31, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
    ])
}

pub fn canonical_bool_and_certificate() -> StagedFiniteAssociativityCertificate {
    let values = [CanonicalBool::False, CanonicalBool::True];
    let mut truth_table = Vec::with_capacity(4);
    let mut rows = Vec::with_capacity(8);
    for left in values {
        for right in values {
            truth_table.push(BoolAndTruthTableRow {
                left,
                right,
                result: left.and(right),
            });
        }
    }
    for a in values {
        for b in values {
            for c in values {
                rows.push(BoolAssociativityRow {
                    a,
                    b,
                    c,
                    left_result: a.and(b).and(c),
                    right_result: a.and(b.and(c)),
                });
            }
        }
    }
    StagedFiniteAssociativityCertificate {
        truth_table: truth_table.into_boxed_slice(),
        rows: rows.into_boxed_slice(),
    }
}

pub(crate) fn build_certified_model_bundles(
    staged: &[StagedCertifiedModelBundle],
    theories: &[AlgebraicTheoryBundle],
    limits: IdentityLimits,
) -> Result<Box<[CertifiedModelBundle]>, EvidenceValidationError> {
    let mut prepared = staged
        .iter()
        .map(|bundle| {
            Ok((
                prepare_concrete_model_core(&bundle.core, theories, limits)?,
                bundle.law_evidence.clone(),
            ))
        })
        .collect::<Result<Vec<_>, EvidenceValidationError>>()?;
    prepared.sort_unstable_by(|left, right| {
        (left.0.model.declaration_key, &left.0.canonical_model_bytes).cmp(&(
            right.0.model.declaration_key,
            &right.0.canonical_model_bytes,
        ))
    });
    for pair in prepared.windows(2) {
        if pair[0].0.model.declaration_key == pair[1].0.model.declaration_key
            && pair[0].0 != pair[1].0
        {
            return Err(EvidenceValidationError::DuplicateModelConflict(
                pair[0].0.model.declaration_key,
            ));
        }
    }
    prepared.dedup_by(|left, right| left == right);
    let mut output = Vec::with_capacity(prepared.len());
    let mut value_offset = 0_u32;
    let mut morphism_offset = 0_u32;
    let mut proposition_offset = 0_u32;
    let mut evidence_offset = 0_u32;
    for (model_index, (mut core, staged_evidence)) in prepared.into_iter().enumerate() {
        rebase_core(
            &mut core,
            value_offset,
            morphism_offset,
            u32::try_from(model_index)
                .map_err(|_| EvidenceValidationError::LocalIdentityOverflow)?,
            proposition_offset,
        )?;
        let theory = theories
            .iter()
            .find(|candidate| candidate.theory.id == core.model.theory)
            .ok_or(EvidenceValidationError::ModelStorageMismatch)?;
        let (evidence, certificates) =
            build_evidence(&core, theory, &staged_evidence, evidence_offset, limits)?;
        core.model.law_evidence = evidence
            .iter()
            .map(|item| LawEvidenceBinding {
                law: item.law,
                evidence: item.id,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let canonical_bundle_bytes =
            encode_bundle_semantics(&core, &evidence, &certificates, limits)?;
        value_offset = value_offset
            .checked_add(
                u32::try_from(core.value_spaces.len())
                    .map_err(|_| EvidenceValidationError::LocalIdentityOverflow)?,
            )
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
        morphism_offset = morphism_offset
            .checked_add(
                u32::try_from(core.morphisms.len())
                    .map_err(|_| EvidenceValidationError::LocalIdentityOverflow)?,
            )
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
        proposition_offset = proposition_offset
            .checked_add(
                u32::try_from(core.instantiated_propositions.len())
                    .map_err(|_| EvidenceValidationError::LocalIdentityOverflow)?,
            )
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
        evidence_offset = evidence_offset
            .checked_add(
                u32::try_from(evidence.len())
                    .map_err(|_| EvidenceValidationError::LocalIdentityOverflow)?,
            )
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
        output.push(CertifiedModelBundle {
            core,
            evidence: evidence.into_boxed_slice(),
            certificates: certificates.into_boxed_slice(),
            canonical_bundle_bytes: canonical_bundle_bytes.into_boxed_slice(),
        });
    }
    Ok(output.into_boxed_slice())
}

fn build_evidence(
    core: &PreparedConcreteModelCore,
    theory: &AlgebraicTheoryBundle,
    staged: &[StagedLawEvidence],
    evidence_offset: u32,
    limits: IdentityLimits,
) -> Result<(Vec<Evidence>, Vec<FiniteAssociativityCertificate>), EvidenceValidationError> {
    let mut by_law = BTreeMap::new();
    for item in staged {
        if by_law.insert(item.law_ordinal, item).is_some() {
            return Err(EvidenceValidationError::DuplicateLawEvidence(
                item.law_ordinal,
            ));
        }
    }
    for ordinal in by_law.keys() {
        if usize::from(*ordinal) >= theory.laws.len() {
            return Err(EvidenceValidationError::ExtraLawEvidence(*ordinal));
        }
    }
    let mut evidence = Vec::with_capacity(theory.laws.len());
    let mut certificates = Vec::with_capacity(theory.laws.len());
    for law in &theory.laws {
        let staged = by_law
            .get(&law.ordinal.0)
            .ok_or(EvidenceValidationError::MissingLawEvidence(law.ordinal.0))?;
        let proposition = theory
            .propositions
            .iter()
            .find(|item| item.id == law.proposition)
            .ok_or(EvidenceValidationError::ModelStorageMismatch)?;
        let instantiated = core
            .instantiated_propositions
            .iter()
            .find(|item| item.theory_proposition == proposition.id)
            .ok_or(EvidenceValidationError::ModelStorageMismatch)?;
        let StagedEvidenceVerificationRecord::LoomCertificateChecked {
            checker,
            environment,
            assumptions,
            certificate,
        } = &staged.verification
        else {
            return Err(EvidenceValidationError::UnsupportedEvidenceMethod);
        };
        let expected_checker = bool_associativity_checker_identity(limits)?;
        if checker.qualified_name != expected_checker.qualified_name
            || checker.version != expected_checker.version
        {
            return Err(EvidenceValidationError::UnknownChecker);
        }
        if checker.contract_fingerprint != expected_checker.contract_fingerprint {
            return Err(EvidenceValidationError::WrongCheckerContract);
        }
        if !assumptions.is_empty() {
            return Err(EvidenceValidationError::NonemptyAssumptions);
        }
        let value_space = core
            .value_spaces
            .first()
            .ok_or(EvidenceValidationError::ModelStorageMismatch)?;
        let morphism = core
            .morphisms
            .first()
            .ok_or(EvidenceValidationError::ModelStorageMismatch)?;
        let mut certificate = FiniteAssociativityCertificate {
            bool_value_space: value_space.declaration_key,
            bool_and_morphism: morphism.declaration_key,
            theory: theory.theory.declaration_key,
            law: law.declaration_key,
            model: core.model.declaration_key,
            instantiated_proposition: instantiated.stable_key,
            checker_contract: checker.contract_fingerprint,
            environment: *environment,
            truth_table: certificate.truth_table.clone(),
            rows: certificate.rows.clone(),
            fingerprint: StableCertificateFingerprint(StableDigest::ZERO),
        };
        certificate.fingerprint = certificate_fingerprint(&certificate, limits)?;
        verify_bool_associativity_certificate(
            &certificate,
            value_space.declaration_key,
            morphism.declaration_key,
            theory.theory.declaration_key,
            law.declaration_key,
            core.model.declaration_key,
            instantiated.stable_key,
            checker,
            *environment,
            limits,
        )?;
        let verification = EvidenceVerificationRecord::LoomCertificateChecked {
            checker: checker.clone(),
            certificate: certificate.fingerprint,
            environment: *environment,
            assumptions: assumptions.clone(),
        };
        let bytes = encode_evidence_content(
            proposition.declaration_key,
            instantiated.stable_key,
            core.model.declaration_key,
            law.declaration_key,
            &verification,
            limits,
        )?;
        let content = content_fingerprint(
            &SemanticContent::Atom {
                semantic_tag: 0x1304,
                payload: bytes.into_boxed_slice(),
            },
            limits,
        )?;
        let key = declaration_key(
            &DeclarationIdentityInput {
                domain: SemanticDeclarationDomain::Evidence,
                source_artifact: staged.source_artifact,
                qualified_name: staged.qualified_name.clone(),
                content_fingerprint: content.identity,
            },
            limits,
        )?;
        let id = EvidenceId(
            evidence_offset
                .checked_add(
                    u32::try_from(evidence.len())
                        .map_err(|_| EvidenceValidationError::LocalIdentityOverflow)?,
                )
                .ok_or(EvidenceValidationError::LocalIdentityOverflow)?,
        );
        evidence.push(Evidence {
            id,
            declaration_key: key.identity,
            content_fingerprint: content.identity,
            source_artifact: staged.source_artifact,
            qualified_name: staged.qualified_name.clone(),
            display_name: staged.display_name.clone(),
            proposition: proposition.id,
            instantiated_proposition: instantiated.stable_key,
            model: core.model.id,
            law: law.id,
            proof_disposition: ProofDisposition::AlwaysErased,
            verification,
        });
        certificates.push(certificate);
    }
    Ok((evidence, certificates))
}

pub fn verify_bool_associativity_certificate(
    certificate: &FiniteAssociativityCertificate,
    bool_key: StableDeclarationKey,
    morphism_key: StableDeclarationKey,
    theory_key: StableDeclarationKey,
    law_key: StableDeclarationKey,
    model_key: StableDeclarationKey,
    proposition_key: StableInstantiatedPropositionKey,
    checker: &EvidenceCheckerIdentity,
    environment: StableDigest,
    limits: IdentityLimits,
) -> Result<(), EvidenceValidationError> {
    let bindings = [
        (certificate.bool_value_space == bool_key, "Bool value space"),
        (
            certificate.bool_and_morphism == morphism_key,
            "BoolAnd morphism",
        ),
        (certificate.theory == theory_key, "theory"),
        (certificate.law == law_key, "law"),
        (certificate.model == model_key, "model"),
        (
            certificate.instantiated_proposition == proposition_key,
            "proposition",
        ),
        (
            certificate.checker_contract == checker.contract_fingerprint,
            "checker",
        ),
        (certificate.environment == environment, "environment"),
    ];
    if let Some((_, name)) = bindings.into_iter().find(|(valid, _)| !valid) {
        return Err(EvidenceValidationError::CertificateBindingMismatch(name));
    }
    let expected = canonical_bool_and_certificate();
    if certificate.truth_table != expected.truth_table {
        return Err(EvidenceValidationError::CertificateTruthTable);
    }
    if certificate.rows.len() != expected.rows.len() {
        return Err(EvidenceValidationError::CertificateRowCount {
            expected: expected.rows.len(),
            actual: certificate.rows.len(),
        });
    }
    for (index, (actual, expected)) in certificate
        .rows
        .iter()
        .zip(expected.rows.iter())
        .enumerate()
    {
        if actual != expected
            || actual.left_result != actual.a.and(actual.b).and(actual.c)
            || actual.right_result != actual.a.and(actual.b.and(actual.c))
        {
            return Err(EvidenceValidationError::CertificateRow { index });
        }
    }
    if certificate.fingerprint != certificate_fingerprint(certificate, limits)? {
        return Err(EvidenceValidationError::CertificateFingerprint);
    }
    Ok(())
}

fn certificate_fingerprint(
    certificate: &FiniteAssociativityCertificate,
    limits: IdentityLimits,
) -> Result<StableCertificateFingerprint, EvidenceValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::FiniteCertificate,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    encode_certificate_payload(certificate, &mut writer)?;
    Ok(StableCertificateFingerprint(
        Sha256V1.digest(writer.as_bytes()),
    ))
}

fn encode_certificate_payload(
    certificate: &FiniteAssociativityCertificate,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_digest(certificate.bool_value_space.0)?;
    writer.write_digest(certificate.bool_and_morphism.0)?;
    writer.write_digest(certificate.theory.0)?;
    writer.write_digest(certificate.law.0)?;
    writer.write_digest(certificate.model.0)?;
    writer.write_digest(certificate.instantiated_proposition.0)?;
    writer.write_digest(certificate.checker_contract.0)?;
    writer.write_digest(certificate.environment)?;
    writer.write_len(certificate.truth_table.len())?;
    for row in &certificate.truth_table {
        writer.write_u8(row.left as u8)?;
        writer.write_u8(row.right as u8)?;
        writer.write_u8(row.result as u8)?;
    }
    writer.write_len(certificate.rows.len())?;
    for row in &certificate.rows {
        writer.write_u8(row.a as u8)?;
        writer.write_u8(row.b as u8)?;
        writer.write_u8(row.c as u8)?;
        writer.write_u8(row.left_result as u8)?;
        writer.write_u8(row.right_result as u8)?;
    }
    Ok(())
}

fn encode_evidence_content(
    proposition: StableDeclarationKey,
    instantiated: StableInstantiatedPropositionKey,
    model: StableDeclarationKey,
    law: StableDeclarationKey,
    verification: &EvidenceVerificationRecord,
    limits: IdentityLimits,
) -> Result<Vec<u8>, EvidenceValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::EvidenceContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(proposition.0)?;
    writer.write_digest(instantiated.0)?;
    writer.write_digest(model.0)?;
    writer.write_digest(law.0)?;
    writer.write_u16(ProofDisposition::AlwaysErased as u16 + 1)?;
    encode_verification(verification, &mut writer)?;
    Ok(writer.into_bytes())
}

fn encode_verification(
    record: &EvidenceVerificationRecord,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match record {
        EvidenceVerificationRecord::Assumed { assumptions } => {
            writer.write_u16(1)?;
            encode_assumptions(assumptions, writer)
        }
        EvidenceVerificationRecord::Tested { test_manifest } => {
            writer.write_u16(2)?;
            writer.write_digest(*test_manifest)
        }
        EvidenceVerificationRecord::LoomCertificateChecked {
            checker,
            certificate,
            environment,
            assumptions,
        } => {
            writer.write_u16(3)?;
            encode_checker(checker, writer)?;
            writer.write_digest(certificate.0)?;
            writer.write_digest(*environment)?;
            encode_assumptions(assumptions, writer)
        }
    }
}

fn encode_checker(
    checker: &EvidenceCheckerIdentity,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    encode_name(&checker.qualified_name, writer)?;
    writer.write_u32(checker.version)?;
    writer.write_digest(checker.contract_fingerprint.0)
}

fn encode_assumptions(
    assumptions: &[AssumptionKey],
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_len(assumptions.len())?;
    for assumption in assumptions {
        writer.write_digest(assumption.0)?;
    }
    Ok(())
}

fn encode_bundle_semantics(
    core: &PreparedConcreteModelCore,
    evidence: &[Evidence],
    certificates: &[FiniteAssociativityCertificate],
    limits: IdentityLimits,
) -> Result<Vec<u8>, EvidenceValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::ConcreteModelBundle,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_bytes(&core.canonical_model_bytes)?;
    writer.write_len(core.value_spaces.len())?;
    for value in &core.value_spaces {
        writer.write_digest(value.declaration_key.0)?;
        writer.write_digest(value.content_fingerprint.0)?;
    }
    writer.write_len(core.morphisms.len())?;
    for morphism in &core.morphisms {
        writer.write_digest(morphism.declaration_key.0)?;
        writer.write_digest(morphism.content_fingerprint.0)?;
    }
    writer.write_len(evidence.len())?;
    for item in evidence {
        writer.write_digest(item.declaration_key.0)?;
        writer.write_digest(item.content_fingerprint.0)?;
    }
    writer.write_len(certificates.len())?;
    for certificate in certificates {
        writer.write_digest(certificate.fingerprint.0)?;
    }
    Ok(writer.into_bytes())
}

fn rebase_core(
    core: &mut PreparedConcreteModelCore,
    value_offset: u32,
    morphism_offset: u32,
    model_id: u32,
    proposition_offset: u32,
) -> Result<(), EvidenceValidationError> {
    for value in &mut core.value_spaces {
        value.id.0 = value
            .id
            .0
            .checked_add(value_offset)
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
    }
    for morphism in &mut core.morphisms {
        morphism.id.0 = morphism
            .id
            .0
            .checked_add(morphism_offset)
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
        shift_value_expr(&mut morphism.domain, value_offset)?;
        shift_value_expr(&mut morphism.codomain, value_offset)?;
    }
    core.model.id = AlgebraicModelId(model_id);
    for mapping in &mut core.model.sort_interpretations {
        mapping.value_space.0 = mapping
            .value_space
            .0
            .checked_add(value_offset)
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
    }
    for mapping in &mut core.model.operation_interpretations {
        mapping.morphism.0 = mapping
            .morphism
            .0
            .checked_add(morphism_offset)
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
    }
    for proposition in &mut core.instantiated_propositions {
        proposition.id.0 = proposition
            .id
            .0
            .checked_add(proposition_offset)
            .ok_or(EvidenceValidationError::LocalIdentityOverflow)?;
        proposition.model = core.model.id;
    }
    core.model.instantiated_propositions = core
        .instantiated_propositions
        .iter()
        .map(|value| value.id)
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Ok(())
}

fn shift_value_expr(
    expression: &mut ConcreteValueSpaceExpr,
    offset: u32,
) -> Result<(), EvidenceValidationError> {
    match expression {
        ConcreteValueSpaceExpr::Concrete(id) => {
            id.0 =
                id.0.checked_add(offset)
                    .ok_or(EvidenceValidationError::LocalIdentityOverflow)?
        }
        ConcreteValueSpaceExpr::Product { left, right } => {
            shift_value_expr(left, offset)?;
            shift_value_expr(right, offset)?;
        }
        ConcreteValueSpaceExpr::Unit => {}
    }
    Ok(())
}

pub(crate) fn reconstruct_model_edges(bundles: &[CertifiedModelBundle]) -> ModelTypedSemanticEdges {
    let mut edges = ModelTypedSemanticEdges::default();
    let mut theory = Vec::new();
    let mut sorts = Vec::new();
    let mut operations = Vec::new();
    let mut laws = Vec::new();
    let mut propositions = Vec::new();
    let mut supports = Vec::new();
    let mut domains = Vec::new();
    let mut codomains = Vec::new();
    for bundle in bundles {
        let model = bundle.core.model.id;
        theory.push((model, bundle.core.model.theory));
        for mapping in &bundle.core.model.sort_interpretations {
            sorts.push((model, mapping.sort, mapping.value_space));
        }
        for mapping in &bundle.core.model.operation_interpretations {
            operations.push((model, mapping.operation, mapping.morphism));
        }
        for binding in &bundle.core.model.law_evidence {
            laws.push((model, binding.law, binding.evidence));
        }
        for item in &bundle.evidence {
            propositions.push((item.id, item.proposition));
            supports.push((item.id, item.model));
        }
        for morphism in &bundle.core.morphisms {
            domains.push((morphism.id, morphism.domain.clone()));
            codomains.push((morphism.id, morphism.codomain.clone()));
        }
    }
    theory.sort_unstable();
    sorts.sort_unstable();
    operations.sort_unstable();
    laws.sort_unstable();
    propositions.sort_unstable();
    supports.sort_unstable();
    domains.sort_unstable();
    codomains.sort_unstable();
    edges.model_interprets_theory = theory.into_boxed_slice();
    edges.model_maps_sort = sorts.into_boxed_slice();
    edges.model_maps_operation = operations.into_boxed_slice();
    edges.model_discharges_law = laws.into_boxed_slice();
    edges.evidence_proves_proposition = propositions.into_boxed_slice();
    edges.evidence_supports_model = supports.into_boxed_slice();
    edges.morphism_has_domain = domains.into_boxed_slice();
    edges.morphism_has_codomain = codomains.into_boxed_slice();
    edges
}

pub(crate) fn validate_model_storage(
    bundles: &[CertifiedModelBundle],
    theories: &[AlgebraicTheoryBundle],
    edges: &ModelTypedSemanticEdges,
    limits: IdentityLimits,
) -> Result<(), EvidenceValidationError> {
    let staged = bundles
        .iter()
        .map(staged_from_certified_bundle)
        .collect::<Result<Vec<_>, _>>()?;
    let rebuilt = build_certified_model_bundles(&staged, theories, limits)?;
    if rebuilt.as_ref() != bundles {
        return Err(EvidenceValidationError::ModelStorageMismatch);
    }
    if reconstruct_model_edges(&rebuilt) != *edges {
        return Err(EvidenceValidationError::ModelTypedEdgesMismatch);
    }
    Ok(())
}

pub(crate) fn staged_from_certified_bundle(
    bundle: &CertifiedModelBundle,
) -> Result<StagedCertifiedModelBundle, EvidenceValidationError> {
    let values = bundle
        .core
        .value_spaces
        .iter()
        .enumerate()
        .map(|(ordinal, value)| StagedValueSpace {
            ordinal: ValueSpaceOrdinal(ordinal as u16),
            source_artifact: value.source_artifact,
            qualified_name: value.qualified_name.clone(),
            display_name: value.display_name.clone(),
            kind: value.kind,
        })
        .collect::<Vec<_>>();
    let value_ordinal = |id: ValueSpaceId| {
        bundle
            .core
            .value_spaces
            .iter()
            .position(|value| value.id == id)
            .map(|index| ValueSpaceOrdinal(index as u16))
            .ok_or(EvidenceValidationError::ModelStorageMismatch)
    };
    let morphisms = bundle
        .core
        .morphisms
        .iter()
        .enumerate()
        .map(|(ordinal, morphism)| {
            Ok(StagedMorphism {
                ordinal: MorphismOrdinal(ordinal as u16),
                source_artifact: morphism.source_artifact,
                qualified_name: morphism.qualified_name.clone(),
                display_name: morphism.display_name.clone(),
                domain: dematerialize_expr(&morphism.domain, &value_ordinal)?,
                codomain: dematerialize_expr(&morphism.codomain, &value_ordinal)?,
                totality: morphism.totality,
                effects: morphism.effects,
                computability: morphism.computability,
                semantic_disposition: morphism.semantic_disposition,
            })
        })
        .collect::<Result<Vec<_>, EvidenceValidationError>>()?;
    let morphism_ordinal = |id: MorphismId| {
        bundle
            .core
            .morphisms
            .iter()
            .position(|value| value.id == id)
            .map(|index| MorphismOrdinal(index as u16))
            .ok_or(EvidenceValidationError::ModelStorageMismatch)
    };
    let theory = bundle.core.model.theory;
    let law_evidence = bundle.evidence.iter().map(|item| {
        let certificate = bundle.certificates.iter().find(|candidate| matches!(&item.verification, EvidenceVerificationRecord::LoomCertificateChecked { certificate, .. } if *certificate == candidate.fingerprint)).ok_or(EvidenceValidationError::ModelStorageMismatch)?;
        let verification = match &item.verification {
            EvidenceVerificationRecord::LoomCertificateChecked { checker, environment, assumptions, .. } => StagedEvidenceVerificationRecord::LoomCertificateChecked { checker: checker.clone(), environment: *environment, assumptions: assumptions.clone(), certificate: StagedFiniteAssociativityCertificate { truth_table: certificate.truth_table.clone(), rows: certificate.rows.clone() } },
            EvidenceVerificationRecord::Assumed { assumptions } => StagedEvidenceVerificationRecord::Assumed { assumptions: assumptions.clone() },
            EvidenceVerificationRecord::Tested { test_manifest } => StagedEvidenceVerificationRecord::Tested { test_manifest: *test_manifest },
        };
        let law_ordinal = bundle.core.model.law_evidence.iter().position(|binding| binding.law == item.law).ok_or(EvidenceValidationError::ModelStorageMismatch)? as u16;
        Ok(StagedLawEvidence { source_artifact: item.source_artifact, qualified_name: item.qualified_name.clone(), display_name: item.display_name.clone(), law_ordinal, verification })
    }).collect::<Result<Vec<_>, EvidenceValidationError>>()?;
    Ok(StagedCertifiedModelBundle {
        core: StagedConcreteModelCore {
            value_spaces: values.into_boxed_slice(),
            morphisms: morphisms.into_boxed_slice(),
            model: StagedAlgebraicModel {
                source_artifact: bundle.core.model.source_artifact,
                qualified_name: bundle.core.model.qualified_name.clone(),
                display_name: bundle.core.model.display_name.clone(),
                theory: find_theory_key(theory, bundle)?,
                sort_interpretations: bundle
                    .core
                    .model
                    .sort_interpretations
                    .iter()
                    .enumerate()
                    .map(|(ordinal, mapping)| {
                        Ok(StagedSortInterpretation {
                            sort_ordinal: ordinal as u16,
                            value_space: value_ordinal(mapping.value_space)?,
                        })
                    })
                    .collect::<Result<Vec<_>, EvidenceValidationError>>()?
                    .into_boxed_slice(),
                operation_interpretations: bundle
                    .core
                    .model
                    .operation_interpretations
                    .iter()
                    .enumerate()
                    .map(|(ordinal, mapping)| {
                        Ok(StagedOperationInterpretation {
                            operation_ordinal: ordinal as u16,
                            morphism: morphism_ordinal(mapping.morphism)?,
                        })
                    })
                    .collect::<Result<Vec<_>, EvidenceValidationError>>()?
                    .into_boxed_slice(),
            },
        },
        law_evidence: law_evidence.into_boxed_slice(),
    })
}

fn find_theory_key(
    _theory: crate::theory::AlgebraicTheoryId,
    bundle: &CertifiedModelBundle,
) -> Result<StableDeclarationKey, EvidenceValidationError> {
    bundle
        .certificates
        .first()
        .map(|certificate| certificate.theory)
        .ok_or(EvidenceValidationError::ModelStorageMismatch)
}

fn dematerialize_expr(
    expression: &ConcreteValueSpaceExpr,
    ordinal: &impl Fn(ValueSpaceId) -> Result<ValueSpaceOrdinal, EvidenceValidationError>,
) -> Result<StagedConcreteValueSpaceExpr, EvidenceValidationError> {
    Ok(match expression {
        ConcreteValueSpaceExpr::Concrete(id) => {
            StagedConcreteValueSpaceExpr::Concrete(ordinal(*id)?)
        }
        ConcreteValueSpaceExpr::Product { left, right } => StagedConcreteValueSpaceExpr::Product {
            left: Box::new(dematerialize_expr(left, ordinal)?),
            right: Box::new(dematerialize_expr(right, ordinal)?),
        },
        ConcreteValueSpaceExpr::Unit => StagedConcreteValueSpaceExpr::Unit,
    })
}

pub(crate) fn encode_model_artifact(
    bundle: &StagedCertifiedModelBundle,
    writer: &mut CanonicalWriter,
) -> Result<(), EvidenceValidationError> {
    writer.write_u16(MODEL_ARTIFACT_TAG)?;
    writer.write_len(bundle.core.value_spaces.len())?;
    for value in &bundle.core.value_spaces {
        writer.write_u16(value.ordinal.0)?;
        writer.write_digest(value.source_artifact.0)?;
        encode_name(&value.qualified_name, writer)?;
        encode_optional_string(value.display_name.as_deref(), writer)?;
        writer.write_u16(match value.kind {
            ValueSpaceKind::Bool => 1,
        })?;
    }
    writer.write_len(bundle.core.morphisms.len())?;
    for morphism in &bundle.core.morphisms {
        writer.write_u16(morphism.ordinal.0)?;
        writer.write_digest(morphism.source_artifact.0)?;
        encode_name(&morphism.qualified_name, writer)?;
        encode_optional_string(morphism.display_name.as_deref(), writer)?;
        encode_staged_value_expr(&morphism.domain, writer)?;
        encode_staged_value_expr(&morphism.codomain, writer)?;
        writer.write_u16(1)?;
        writer.write_u16(1)?;
        writer.write_u16(1)?;
        writer.write_u16(1)?;
    }
    let model = &bundle.core.model;
    writer.write_digest(model.source_artifact.0)?;
    encode_name(&model.qualified_name, writer)?;
    encode_optional_string(model.display_name.as_deref(), writer)?;
    writer.write_digest(model.theory.0)?;
    writer.write_len(model.sort_interpretations.len())?;
    for mapping in &model.sort_interpretations {
        writer.write_u16(mapping.sort_ordinal)?;
        writer.write_u16(mapping.value_space.0)?;
    }
    writer.write_len(model.operation_interpretations.len())?;
    for mapping in &model.operation_interpretations {
        writer.write_u16(mapping.operation_ordinal)?;
        writer.write_u16(mapping.morphism.0)?;
    }
    writer.write_len(bundle.law_evidence.len())?;
    for evidence in &bundle.law_evidence {
        writer.write_digest(evidence.source_artifact.0)?;
        encode_name(&evidence.qualified_name, writer)?;
        encode_optional_string(evidence.display_name.as_deref(), writer)?;
        writer.write_u16(evidence.law_ordinal)?;
        encode_staged_verification(&evidence.verification, writer)?;
    }
    Ok(())
}

pub(crate) fn decode_model_artifact(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedCertifiedModelBundle, EvidenceValidationError> {
    let tag = reader.read_u16()?;
    if tag != MODEL_ARTIFACT_TAG {
        return Err(EvidenceValidationError::InvalidArtifactTag(tag));
    }
    let value_count = reader.read_len()?;
    let mut value_spaces = Vec::with_capacity(value_count);
    for _ in 0..value_count {
        let ordinal = ValueSpaceOrdinal(reader.read_u16()?);
        let source_artifact = crate::identity::StableSourceArtifactKey(reader.read_digest()?);
        let qualified_name = decode_name(reader)?;
        let display_name = decode_optional_string(reader)?;
        let kind = match reader.read_u16()? {
            1 => ValueSpaceKind::Bool,
            tag => return Err(EvidenceValidationError::InvalidArtifactTag(tag)),
        };
        value_spaces.push(StagedValueSpace {
            ordinal,
            source_artifact,
            qualified_name,
            display_name,
            kind,
        });
    }
    let morphism_count = reader.read_len()?;
    let mut morphisms = Vec::with_capacity(morphism_count);
    for _ in 0..morphism_count {
        let ordinal = MorphismOrdinal(reader.read_u16()?);
        let source_artifact = crate::identity::StableSourceArtifactKey(reader.read_digest()?);
        let qualified_name = decode_name(reader)?;
        let display_name = decode_optional_string(reader)?;
        let domain = decode_staged_value_expr(reader)?;
        let codomain = decode_staged_value_expr(reader)?;
        for _ in 0..4 {
            require_tag(reader.read_u16()?, 1)?;
        }
        morphisms.push(StagedMorphism {
            ordinal,
            source_artifact,
            qualified_name,
            display_name,
            domain,
            codomain,
            totality: TotalityContract::Total,
            effects: EffectSignature::Pure,
            computability: ComputabilityDisposition::Executable,
            semantic_disposition: MorphismSemanticDisposition::Concrete,
        });
    }
    let source_artifact = crate::identity::StableSourceArtifactKey(reader.read_digest()?);
    let qualified_name = decode_name(reader)?;
    let display_name = decode_optional_string(reader)?;
    let theory = StableDeclarationKey(reader.read_digest()?);
    let sort_count = reader.read_len()?;
    let mut sort_interpretations = Vec::with_capacity(sort_count);
    for _ in 0..sort_count {
        sort_interpretations.push(StagedSortInterpretation {
            sort_ordinal: reader.read_u16()?,
            value_space: ValueSpaceOrdinal(reader.read_u16()?),
        });
    }
    let operation_count = reader.read_len()?;
    let mut operation_interpretations = Vec::with_capacity(operation_count);
    for _ in 0..operation_count {
        operation_interpretations.push(StagedOperationInterpretation {
            operation_ordinal: reader.read_u16()?,
            morphism: MorphismOrdinal(reader.read_u16()?),
        });
    }
    let evidence_count = reader.read_len()?;
    let mut law_evidence = Vec::with_capacity(evidence_count);
    for _ in 0..evidence_count {
        law_evidence.push(StagedLawEvidence {
            source_artifact: crate::identity::StableSourceArtifactKey(reader.read_digest()?),
            qualified_name: decode_name(reader)?,
            display_name: decode_optional_string(reader)?,
            law_ordinal: reader.read_u16()?,
            verification: decode_staged_verification(reader)?,
        });
    }
    Ok(StagedCertifiedModelBundle {
        core: StagedConcreteModelCore {
            value_spaces: value_spaces.into_boxed_slice(),
            morphisms: morphisms.into_boxed_slice(),
            model: StagedAlgebraicModel {
                source_artifact,
                qualified_name,
                display_name,
                theory,
                sort_interpretations: sort_interpretations.into_boxed_slice(),
                operation_interpretations: operation_interpretations.into_boxed_slice(),
            },
        },
        law_evidence: law_evidence.into_boxed_slice(),
    })
}

pub(crate) fn encode_model_edges(
    edges: &ModelTypedSemanticEdges,
    writer: &mut CanonicalWriter,
) -> Result<(), EvidenceValidationError> {
    writer.write_len(edges.model_interprets_theory.len())?;
    for (model, theory) in &edges.model_interprets_theory {
        writer.write_u32(model.0)?;
        writer.write_u32(theory.0)?;
    }
    writer.write_len(edges.model_maps_sort.len())?;
    for (model, sort, value) in &edges.model_maps_sort {
        writer.write_u32(model.0)?;
        writer.write_u32(sort.0)?;
        writer.write_u32(value.0)?;
    }
    writer.write_len(edges.model_maps_operation.len())?;
    for (model, operation, morphism) in &edges.model_maps_operation {
        writer.write_u32(model.0)?;
        writer.write_u32(operation.0)?;
        writer.write_u32(morphism.0)?;
    }
    writer.write_len(edges.model_discharges_law.len())?;
    for (model, law, evidence) in &edges.model_discharges_law {
        writer.write_u32(model.0)?;
        writer.write_u32(law.0)?;
        writer.write_u32(evidence.0)?;
    }
    writer.write_len(edges.evidence_proves_proposition.len())?;
    for (evidence, proposition) in &edges.evidence_proves_proposition {
        writer.write_u32(evidence.0)?;
        writer.write_u32(proposition.0)?;
    }
    writer.write_len(edges.evidence_supports_model.len())?;
    for (evidence, model) in &edges.evidence_supports_model {
        writer.write_u32(evidence.0)?;
        writer.write_u32(model.0)?;
    }
    writer.write_len(edges.morphism_has_domain.len())?;
    for (morphism, domain) in &edges.morphism_has_domain {
        writer.write_u32(morphism.0)?;
        encode_concrete_value_expr(domain, writer)?;
    }
    writer.write_len(edges.morphism_has_codomain.len())?;
    for (morphism, codomain) in &edges.morphism_has_codomain {
        writer.write_u32(morphism.0)?;
        encode_concrete_value_expr(codomain, writer)?;
    }
    Ok(())
}

pub(crate) fn decode_model_edges(
    reader: &mut CanonicalReader<'_>,
) -> Result<ModelTypedSemanticEdges, EvidenceValidationError> {
    Ok(ModelTypedSemanticEdges {
        model_interprets_theory: decode_sequence(reader, |reader| {
            Ok((
                AlgebraicModelId(reader.read_u32()?),
                crate::theory::AlgebraicTheoryId(reader.read_u32()?),
            ))
        })?,
        model_maps_sort: decode_sequence(reader, |reader| {
            Ok((
                AlgebraicModelId(reader.read_u32()?),
                crate::theory::TheorySortId(reader.read_u32()?),
                ValueSpaceId(reader.read_u32()?),
            ))
        })?,
        model_maps_operation: decode_sequence(reader, |reader| {
            Ok((
                AlgebraicModelId(reader.read_u32()?),
                crate::theory::OperationSymbolId(reader.read_u32()?),
                MorphismId(reader.read_u32()?),
            ))
        })?,
        model_discharges_law: decode_sequence(reader, |reader| {
            Ok((
                AlgebraicModelId(reader.read_u32()?),
                crate::theory::LawId(reader.read_u32()?),
                EvidenceId(reader.read_u32()?),
            ))
        })?,
        evidence_proves_proposition: decode_sequence(reader, |reader| {
            Ok((
                EvidenceId(reader.read_u32()?),
                crate::theory::PropositionId(reader.read_u32()?),
            ))
        })?,
        evidence_supports_model: decode_sequence(reader, |reader| {
            Ok((
                EvidenceId(reader.read_u32()?),
                AlgebraicModelId(reader.read_u32()?),
            ))
        })?,
        morphism_has_domain: decode_sequence(reader, |reader| {
            Ok((
                MorphismId(reader.read_u32()?),
                decode_concrete_value_expr(reader)?,
            ))
        })?,
        morphism_has_codomain: decode_sequence(reader, |reader| {
            Ok((
                MorphismId(reader.read_u32()?),
                decode_concrete_value_expr(reader)?,
            ))
        })?,
    })
}

fn encode_staged_verification(
    record: &StagedEvidenceVerificationRecord,
    writer: &mut CanonicalWriter,
) -> Result<(), EvidenceValidationError> {
    match record {
        StagedEvidenceVerificationRecord::Assumed { assumptions } => {
            writer.write_u16(1)?;
            encode_assumptions(assumptions, writer)?;
        }
        StagedEvidenceVerificationRecord::Tested { test_manifest } => {
            writer.write_u16(2)?;
            writer.write_digest(*test_manifest)?;
        }
        StagedEvidenceVerificationRecord::LoomCertificateChecked {
            checker,
            environment,
            assumptions,
            certificate,
        } => {
            writer.write_u16(3)?;
            encode_checker(checker, writer)?;
            writer.write_digest(*environment)?;
            encode_assumptions(assumptions, writer)?;
            writer.write_len(certificate.truth_table.len())?;
            for row in &certificate.truth_table {
                writer.write_u8(row.left as u8)?;
                writer.write_u8(row.right as u8)?;
                writer.write_u8(row.result as u8)?;
            }
            writer.write_len(certificate.rows.len())?;
            for row in &certificate.rows {
                writer.write_u8(row.a as u8)?;
                writer.write_u8(row.b as u8)?;
                writer.write_u8(row.c as u8)?;
                writer.write_u8(row.left_result as u8)?;
                writer.write_u8(row.right_result as u8)?;
            }
        }
    }
    Ok(())
}

fn decode_staged_verification(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedEvidenceVerificationRecord, EvidenceValidationError> {
    Ok(match reader.read_u16()? {
        1 => StagedEvidenceVerificationRecord::Assumed {
            assumptions: decode_assumptions(reader)?,
        },
        2 => StagedEvidenceVerificationRecord::Tested {
            test_manifest: reader.read_digest()?,
        },
        3 => {
            let checker = decode_checker(reader)?;
            let environment = reader.read_digest()?;
            let assumptions = decode_assumptions(reader)?;
            let truth_table = decode_sequence(reader, |reader| {
                Ok(BoolAndTruthTableRow {
                    left: decode_bool(reader.read_u8()?)?,
                    right: decode_bool(reader.read_u8()?)?,
                    result: decode_bool(reader.read_u8()?)?,
                })
            })?;
            let rows = decode_sequence(reader, |reader| {
                Ok(BoolAssociativityRow {
                    a: decode_bool(reader.read_u8()?)?,
                    b: decode_bool(reader.read_u8()?)?,
                    c: decode_bool(reader.read_u8()?)?,
                    left_result: decode_bool(reader.read_u8()?)?,
                    right_result: decode_bool(reader.read_u8()?)?,
                })
            })?;
            StagedEvidenceVerificationRecord::LoomCertificateChecked {
                checker,
                environment,
                assumptions,
                certificate: StagedFiniteAssociativityCertificate { truth_table, rows },
            }
        }
        tag => return Err(EvidenceValidationError::InvalidArtifactTag(tag)),
    })
}

fn encode_staged_value_expr(
    expression: &StagedConcreteValueSpaceExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        StagedConcreteValueSpaceExpr::Concrete(ordinal) => {
            writer.write_u16(1)?;
            writer.write_u16(ordinal.0)
        }
        StagedConcreteValueSpaceExpr::Product { left, right } => {
            writer.write_u16(2)?;
            encode_staged_value_expr(left, writer)?;
            encode_staged_value_expr(right, writer)
        }
        StagedConcreteValueSpaceExpr::Unit => writer.write_u16(3),
    }
}

fn decode_staged_value_expr(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedConcreteValueSpaceExpr, EvidenceValidationError> {
    Ok(match reader.read_u16()? {
        1 => StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(reader.read_u16()?)),
        2 => StagedConcreteValueSpaceExpr::Product {
            left: Box::new(decode_staged_value_expr(reader)?),
            right: Box::new(decode_staged_value_expr(reader)?),
        },
        3 => StagedConcreteValueSpaceExpr::Unit,
        tag => return Err(EvidenceValidationError::InvalidArtifactTag(tag)),
    })
}

fn encode_concrete_value_expr(
    expression: &ConcreteValueSpaceExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        ConcreteValueSpaceExpr::Concrete(id) => {
            writer.write_u16(1)?;
            writer.write_u32(id.0)
        }
        ConcreteValueSpaceExpr::Product { left, right } => {
            writer.write_u16(2)?;
            encode_concrete_value_expr(left, writer)?;
            encode_concrete_value_expr(right, writer)
        }
        ConcreteValueSpaceExpr::Unit => writer.write_u16(3),
    }
}

fn decode_concrete_value_expr(
    reader: &mut CanonicalReader<'_>,
) -> Result<ConcreteValueSpaceExpr, EvidenceValidationError> {
    Ok(match reader.read_u16()? {
        1 => ConcreteValueSpaceExpr::Concrete(ValueSpaceId(reader.read_u32()?)),
        2 => ConcreteValueSpaceExpr::Product {
            left: Box::new(decode_concrete_value_expr(reader)?),
            right: Box::new(decode_concrete_value_expr(reader)?),
        },
        3 => ConcreteValueSpaceExpr::Unit,
        tag => return Err(EvidenceValidationError::InvalidArtifactTag(tag)),
    })
}

fn decode_sequence<T>(
    reader: &mut CanonicalReader<'_>,
    mut decode: impl FnMut(&mut CanonicalReader<'_>) -> Result<T, EvidenceValidationError>,
) -> Result<Box<[T]>, EvidenceValidationError> {
    let count = reader.read_len()?;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        values.push(decode(reader)?);
    }
    Ok(values.into_boxed_slice())
}

fn require_tag(actual: u16, expected: u16) -> Result<(), EvidenceValidationError> {
    if actual == expected {
        Ok(())
    } else {
        Err(EvidenceValidationError::InvalidArtifactTag(actual))
    }
}

fn decode_bool(value: u8) -> Result<CanonicalBool, EvidenceValidationError> {
    match value {
        0 => Ok(CanonicalBool::False),
        1 => Ok(CanonicalBool::True),
        other => Err(EvidenceValidationError::InvalidArtifactTag(u16::from(
            other,
        ))),
    }
}

fn encode_optional_string(
    value: Option<&str>,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match value {
        None => writer.write_u8(0),
        Some(value) => {
            writer.write_u8(1)?;
            writer.write_str(value)
        }
    }
}

fn decode_optional_string(
    reader: &mut CanonicalReader<'_>,
) -> Result<Option<Box<str>>, EvidenceValidationError> {
    match reader.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(reader.read_string()?)),
        other => Err(EvidenceValidationError::InvalidArtifactTag(u16::from(
            other,
        ))),
    }
}

fn decode_assumptions(
    reader: &mut CanonicalReader<'_>,
) -> Result<Box<[AssumptionKey]>, EvidenceValidationError> {
    decode_sequence(reader, |reader| Ok(AssumptionKey(reader.read_digest()?)))
}

fn decode_checker(
    reader: &mut CanonicalReader<'_>,
) -> Result<EvidenceCheckerIdentity, EvidenceValidationError> {
    Ok(EvidenceCheckerIdentity {
        qualified_name: decode_name(reader)?,
        version: reader.read_u32()?,
        contract_fingerprint: StableCheckerContractFingerprint(reader.read_digest()?),
    })
}

fn decode_name(
    reader: &mut CanonicalReader<'_>,
) -> Result<StructuredName, EvidenceValidationError> {
    let count = reader.read_len()?;
    let mut segments = Vec::with_capacity(count);
    for _ in 0..count {
        segments.push(match reader.read_u16()? {
            1 => crate::identity::StructuredNameSegment::String(reader.read_string()?),
            2 => crate::identity::StructuredNameSegment::Numeric(reader.read_u64()?),
            tag => return Err(EvidenceValidationError::InvalidArtifactTag(tag)),
        });
    }
    Ok(StructuredName::new(segments))
}

fn encode_name(
    name: &StructuredName,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_len(name.segments.len())?;
    for segment in &name.segments {
        match segment {
            crate::identity::StructuredNameSegment::String(value) => {
                writer.write_u16(1)?;
                writer.write_str(value)?;
            }
            crate::identity::StructuredNameSegment::Numeric(value) => {
                writer.write_u16(2)?;
                writer.write_u64(*value)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8) -> StableDeclarationKey {
        StableDeclarationKey(StableDigest([byte; 32]))
    }

    fn certificate() -> (
        FiniteAssociativityCertificate,
        EvidenceCheckerIdentity,
        StableInstantiatedPropositionKey,
    ) {
        let limits = IdentityLimits::default();
        let checker = bool_associativity_checker_identity(limits).unwrap();
        let staged = canonical_bool_and_certificate();
        let proposition = StableInstantiatedPropositionKey(StableDigest([7; 32]));
        let mut certificate = FiniteAssociativityCertificate {
            bool_value_space: key(1),
            bool_and_morphism: key(2),
            theory: key(3),
            law: key(4),
            model: key(5),
            instantiated_proposition: proposition,
            checker_contract: checker.contract_fingerprint,
            environment: bool_finite_environment_fingerprint(),
            truth_table: staged.truth_table,
            rows: staged.rows,
            fingerprint: StableCertificateFingerprint(StableDigest::ZERO),
        };
        certificate.fingerprint = certificate_fingerprint(&certificate, limits).unwrap();
        (certificate, checker, proposition)
    }

    fn verify(
        certificate: &FiniteAssociativityCertificate,
        checker: &EvidenceCheckerIdentity,
        proposition: StableInstantiatedPropositionKey,
    ) -> Result<(), EvidenceValidationError> {
        verify_bool_associativity_certificate(
            certificate,
            key(1),
            key(2),
            key(3),
            key(4),
            key(5),
            proposition,
            checker,
            bool_finite_environment_fingerprint(),
            IdentityLimits::default(),
        )
    }

    #[test]
    fn finite_bool_associativity_certificate_replays_all_eight_rows() {
        let (certificate, checker, proposition) = certificate();
        assert_eq!(certificate.truth_table.len(), 4);
        assert_eq!(certificate.rows.len(), 8);
        verify(&certificate, &checker, proposition).unwrap();
    }

    #[test]
    fn certificate_row_order_result_and_binding_tampering_fail_closed() {
        let (certificate, checker, proposition) = certificate();
        let mut reordered = certificate.clone();
        reordered.rows.swap(0, 1);
        reordered.fingerprint =
            certificate_fingerprint(&reordered, IdentityLimits::default()).unwrap();
        assert!(matches!(
            verify(&reordered, &checker, proposition),
            Err(EvidenceValidationError::CertificateRow { .. })
        ));

        let mut result = certificate.clone();
        result.rows[0].left_result = CanonicalBool::True;
        result.fingerprint = certificate_fingerprint(&result, IdentityLimits::default()).unwrap();
        assert!(matches!(
            verify(&result, &checker, proposition),
            Err(EvidenceValidationError::CertificateRow { .. })
        ));

        let mut binding = certificate;
        binding.model = key(9);
        binding.fingerprint = certificate_fingerprint(&binding, IdentityLimits::default()).unwrap();
        assert!(matches!(
            verify(&binding, &checker, proposition),
            Err(EvidenceValidationError::CertificateBindingMismatch("model"))
        ));
    }
}
