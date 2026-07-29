//! Canonical construction and independent replay for the controlled BoolAndMonoid model.
//! The MG4 inventory maps this controlled specialization to the authoritative
//! model-totality, model-evidence, and trust-base implementation markers.

use crate::canonical::{
    CanonicalDomain, CanonicalReader, CanonicalWriter, Sha256V1, StableDigestAlgorithm,
    StableNormalizationContractId,
};
use crate::evidence::*;
use crate::extension::TheoryExtensionBundle;
use crate::identity::{
    DeclarationIdentityInput, IdentityLimits, SemanticContent, SemanticDeclarationDomain,
    StableDeclarationKey, StableIdentityError, StructuredName, content_fingerprint,
    declaration_key,
};
use crate::model::*;
use crate::monoid::*;
use crate::reduct::*;
use crate::theory::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoolMonoidValidationError {
    Encoding(Box<str>),
    Identity(Box<str>),
    MissingExtension(StableDeclarationKey),
    MissingParentModel(StableDeclarationKey),
    MissingBool(StableDeclarationKey),
    MissingBoolAnd(StableDeclarationKey),
    WrongParentModel,
    WrongExtensionShape,
    WrongCertificateCount,
    DuplicateCertificateSide,
    MissingCertificateSide,
    NonCanonicalRows,
    MissingRow,
    DuplicateRow,
    FalseBoolTrue,
    IncorrectConjunction,
    IncorrectIdentityResult,
    WrongCertificateBinding,
    NonEmptyAssumptions,
    WrongChecker,
    WrongEnvironment,
    ModelIdentityMismatch,
    LocalIdentityOverflow,
    InheritedEvidence(Box<str>),
    Reduct(Box<str>),
    StableHashCollision,
    TypedEdgeMismatch,
}
impl fmt::Display for BoolMonoidValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for BoolMonoidValidationError {}
impl From<crate::canonical::CanonicalEncodingError> for BoolMonoidValidationError {
    fn from(v: crate::canonical::CanonicalEncodingError) -> Self {
        Self::Encoding(format!("{v:?}").into())
    }
}
impl From<StableIdentityError> for BoolMonoidValidationError {
    fn from(v: StableIdentityError) -> Self {
        Self::Identity(format!("{v:?}").into())
    }
}
impl From<ModelReductError> for BoolMonoidValidationError {
    fn from(v: ModelReductError) -> Self {
        Self::Reduct(format!("{v:?}").into())
    }
}

pub fn bool_identity_checker_identity(
    limits: IdentityLimits,
) -> Result<EvidenceCheckerIdentity, BoolMonoidValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::FiniteIdentityCertificate,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_str("loom.mastergraph.bool-identity-exhaustive")?;
    w.write_u32(1)?;
    Ok(EvidenceCheckerIdentity {
        qualified_name: StructuredName::from_strings([
            "Loom",
            "MasterGraph",
            "BoolIdentityExhaustiveChecker",
        ]),
        version: 1,
        contract_fingerprint: StableCheckerContractFingerprint(Sha256V1.digest(w.as_bytes())),
    })
}
pub fn canonical_identity_certificate(side: IdentityLawSide) -> StagedFiniteIdentityCertificate {
    StagedFiniteIdentityCertificate {
        side,
        rows: [CanonicalBool::False, CanonicalBool::True]
            .into_iter()
            .map(|input| BoolIdentityLawRow {
                input,
                bool_true: CanonicalBool::True,
                conjunction: match side {
                    IdentityLawSide::OneMul => CanonicalBool::True.and(input),
                    IdentityLawSide::MulOne => input.and(CanonicalBool::True),
                },
                expected: input,
            })
            .collect(),
    }
}

pub fn verify_identity_certificate(
    c: &FiniteIdentityCertificate,
    checker: &EvidenceCheckerIdentity,
    environment: crate::StableDigest,
) -> Result<(), BoolMonoidValidationError> {
    if c.checker_contract != checker.contract_fingerprint {
        return Err(BoolMonoidValidationError::WrongChecker);
    }
    if c.environment != environment {
        return Err(BoolMonoidValidationError::WrongEnvironment);
    }
    if !c.assumptions.is_empty() {
        return Err(BoolMonoidValidationError::NonEmptyAssumptions);
    }
    if c.rows.len() != 2 {
        return Err(BoolMonoidValidationError::MissingRow);
    }
    let mut seen = BTreeSet::new();
    for (index, row) in c.rows.iter().enumerate() {
        let expected_input = if index == 0 {
            CanonicalBool::False
        } else {
            CanonicalBool::True
        };
        if row.input != expected_input {
            return Err(BoolMonoidValidationError::NonCanonicalRows);
        }
        if !seen.insert(row.input) {
            return Err(BoolMonoidValidationError::DuplicateRow);
        }
        if row.bool_true != CanonicalBool::True {
            return Err(BoolMonoidValidationError::FalseBoolTrue);
        }
        let expected = match c.side {
            IdentityLawSide::OneMul => CanonicalBool::True.and(row.input),
            IdentityLawSide::MulOne => row.input.and(CanonicalBool::True),
        };
        if row.conjunction != expected {
            return Err(BoolMonoidValidationError::IncorrectConjunction);
        }
        if row.expected != row.input || row.conjunction != row.expected {
            return Err(BoolMonoidValidationError::IncorrectIdentityResult);
        }
    }
    let fingerprint =
        identity_certificate_fingerprint(c, checker, environment, IdentityLimits::default())?;
    if fingerprint != c.fingerprint {
        return Err(BoolMonoidValidationError::WrongCertificateBinding);
    }
    Ok(())
}

pub(crate) fn build_bool_monoid_bundles(
    staged: &[StagedBoolAndMonoidBundle],
    extensions: &[TheoryExtensionBundle],
    theories: &[AlgebraicTheoryBundle],
    parents: &[crate::evidence::CertifiedModelBundle],
    limits: IdentityLimits,
) -> Result<Box<[BoolAndMonoidBundle]>, BoolMonoidValidationError> {
    let ext_by_key: BTreeMap<_, _> = extensions
        .iter()
        .map(|e| (e.theory.declaration_key, e))
        .collect();
    let theory_by_key: BTreeMap<_, _> = theories
        .iter()
        .map(|t| (t.theory.declaration_key, t))
        .collect();
    let model_by_key: BTreeMap<_, _> = parents
        .iter()
        .map(|m| (m.core.model.declaration_key, m))
        .collect();
    let mut output = Vec::new();
    for (index, s) in staged.iter().enumerate() {
        let ext = *ext_by_key.get(&s.extension_theory).ok_or(
            BoolMonoidValidationError::MissingExtension(s.extension_theory),
        )?;
        let parent = *model_by_key.get(&s.parent_model).ok_or(
            BoolMonoidValidationError::MissingParentModel(s.parent_model),
        )?;
        let theory = *theory_by_key
            .get(&ext.parent_declaration_key)
            .ok_or(BoolMonoidValidationError::WrongParentModel)?;
        output.push(build_one(s, ext, theory, parent, parents, index, limits)?);
    }
    output.sort_unstable_by(|a, b| {
        (a.model.declaration_key, &a.canonical_bundle_bytes)
            .cmp(&(b.model.declaration_key, &b.canonical_bundle_bytes))
    });
    for pair in output.windows(2) {
        if pair[0].model.declaration_key == pair[1].model.declaration_key {
            if pair[0].canonical_bundle_bytes != pair[1].canonical_bundle_bytes {
                return Err(BoolMonoidValidationError::StableHashCollision);
            }
        }
    }
    Ok(output.into_boxed_slice())
}

fn build_one(
    s: &StagedBoolAndMonoidBundle,
    ext: &TheoryExtensionBundle,
    parent_theory: &AlgebraicTheoryBundle,
    parent_model: &CertifiedModelBundle,
    all_parents: &[CertifiedModelBundle],
    index: usize,
    limits: IdentityLimits,
) -> Result<BoolAndMonoidBundle, BoolMonoidValidationError> {
    if ext.flattened_view.sorts.len() != 1
        || ext.flattened_view.operations.len() != 2
        || ext.flattened_view.laws.len() != 3
        || ext.local_operations.len() != 1
        || ext.local_laws.len() != 2
    {
        return Err(BoolMonoidValidationError::WrongExtensionShape);
    }
    let bool_value = find_value(parent_model, s.bool_value_space)?;
    let bool_and = find_morphism(parent_model, s.bool_and_morphism)?;
    if parent_model.core.model.theory != ext.extension.parent {
        return Err(BoolMonoidValidationError::WrongParentModel);
    }
    let bool_true = materialize_bool_true(s, bool_value, next_morphism_id(all_parents)?, limits)?;
    let model_id = AlgebraicModelId(
        next_model_id(all_parents)?
            .checked_add(
                u32::try_from(index)
                    .map_err(|_| BoolMonoidValidationError::LocalIdentityOverflow)?,
            )
            .ok_or(BoolMonoidValidationError::LocalIdentityOverflow)?,
    );
    let model_bytes = encode_model_semantics(ext, bool_value, bool_and, &bool_true, limits)?;
    let model_content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1401,
            payload: model_bytes.clone().into_boxed_slice(),
        },
        limits,
    )?;
    let model_key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::AlgebraicModel,
            source_artifact: s.source_artifact,
            qualified_name: s.qualified_name.clone(),
            content_fingerprint: model_content.identity,
        },
        limits,
    )?;
    let op_parent = ext.flattened_view.operations[0].member;
    let op_one = ext.local_operations[0].id;
    let sort = ext.flattened_view.sorts[0].member;
    let mut instantiated = Vec::new();
    for (i, prop) in ext.local_propositions.iter().enumerate() {
        let expression = instantiate_local_prop(
            &prop.expression,
            op_parent,
            bool_and.declaration_key,
            op_one,
            bool_true.declaration_key,
            bool_value.declaration_key,
        )?;
        let key = instantiated_key(
            prop.declaration_key,
            model_key.identity,
            bool_value.declaration_key,
            bool_and.declaration_key,
            bool_true.declaration_key,
            &expression,
            limits,
        )?;
        instantiated.push(InstantiatedProposition {
            id: InstantiatedPropositionId(
                next_instantiated_id(all_parents)?
                    .checked_add(
                        u32::try_from(i)
                            .map_err(|_| BoolMonoidValidationError::LocalIdentityOverflow)?,
                    )
                    .ok_or(BoolMonoidValidationError::LocalIdentityOverflow)?,
            ),
            stable_key: key,
            theory_proposition: prop.id,
            model: model_id,
            expression,
        });
    }
    let checker = bool_identity_checker_identity(limits)?;
    if s.checker != checker {
        return Err(BoolMonoidValidationError::WrongChecker);
    }
    let certificates = build_certificates(
        s,
        ext,
        bool_value,
        bool_and,
        &bool_true,
        model_key.identity,
        &instantiated,
        limits,
    )?;
    let evidence_start = next_evidence_id(all_parents)?;
    let mut evidence = Vec::new();
    for (i, ((law, prop), certificate)) in ext
        .local_laws
        .iter()
        .zip(&instantiated)
        .zip(&certificates)
        .enumerate()
    {
        let id = EvidenceId(
            evidence_start
                .checked_add(
                    u32::try_from(i)
                        .map_err(|_| BoolMonoidValidationError::LocalIdentityOverflow)?,
                )
                .ok_or(BoolMonoidValidationError::LocalIdentityOverflow)?,
        );
        evidence.push(materialize_identity_evidence(
            s,
            id,
            law,
            prop,
            model_id,
            certificate,
            limits,
        )?);
    }
    let inherited = InheritedLawEvidenceBinding {
        inherited_law: parent_model.core.model.law_evidence[0].law,
        evidence: parent_model.core.model.law_evidence[0].evidence,
        source_parent_model: parent_model.core.model.id,
    };
    validate_inherited_law_evidence(inherited, parent_model, parent_theory)?;
    let model = AlgebraicModel {
        id: model_id,
        declaration_key: model_key.identity,
        content_fingerprint: model_content.identity,
        source_artifact: s.source_artifact,
        qualified_name: s.qualified_name.clone(),
        display_name: s.display_name.clone(),
        theory: ext.theory.id,
        sort_interpretations: vec![SortInterpretation {
            sort,
            value_space: bool_value.id,
        }]
        .into_boxed_slice(),
        operation_interpretations: vec![
            OperationInterpretation {
                operation: op_parent,
                morphism: bool_and.id,
            },
            OperationInterpretation {
                operation: op_one,
                morphism: bool_true.id,
            },
        ]
        .into_boxed_slice(),
        instantiated_propositions: instantiated.iter().map(|p| p.id).collect(),
        law_evidence: std::iter::once(LawEvidenceBinding {
            law: inherited.inherited_law,
            evidence: inherited.evidence,
        })
        .chain(
            ext.local_laws
                .iter()
                .zip(&evidence)
                .map(|(l, e)| LawEvidenceBinding {
                    law: l.id,
                    evidence: e.id,
                }),
        )
        .collect(),
    };
    let projected = projection_from_existing_parent_model(parent_model, parent_theory)?;
    let reduct = derive_model_reduct(
        model.declaration_key,
        &ext.inclusion,
        parent_theory,
        &projected,
        all_parents,
        limits,
    )?;
    if reduct.resolved_existing_model != Some(parent_model.core.model.id) {
        return Err(BoolMonoidValidationError::WrongParentModel);
    }
    let bytes = encode_bundle(
        &model,
        &bool_true,
        &evidence,
        &certificates,
        &reduct,
        limits,
    )?
    .into_boxed_slice();
    Ok(BoolAndMonoidBundle {
        normalized_source: s.clone(),
        model,
        bool_true,
        instantiated_propositions: instantiated.into_boxed_slice(),
        inherited_evidence: inherited,
        local_evidence: evidence.into_boxed_slice(),
        identity_certificates: certificates,
        parent_reduct: reduct,
        canonical_bundle_bytes: bytes,
    })
}

fn find_value<'a>(
    b: &'a CertifiedModelBundle,
    key: StableDeclarationKey,
) -> Result<&'a ValueSpace, BoolMonoidValidationError> {
    b.core
        .value_spaces
        .iter()
        .find(|v| v.declaration_key == key)
        .ok_or(BoolMonoidValidationError::MissingBool(key))
}
fn find_morphism<'a>(
    b: &'a CertifiedModelBundle,
    key: StableDeclarationKey,
) -> Result<&'a Morphism, BoolMonoidValidationError> {
    b.core
        .morphisms
        .iter()
        .find(|v| v.declaration_key == key)
        .ok_or(BoolMonoidValidationError::MissingBoolAnd(key))
}
fn next_morphism_id(b: &[CertifiedModelBundle]) -> Result<MorphismId, BoolMonoidValidationError> {
    Ok(MorphismId(
        b.iter()
            .flat_map(|x| x.core.morphisms.iter())
            .map(|x| x.id.0)
            .max()
            .map_or(0, |v| v + 1),
    ))
}
fn next_model_id(b: &[CertifiedModelBundle]) -> Result<u32, BoolMonoidValidationError> {
    Ok(b.iter()
        .map(|x| x.core.model.id.0)
        .max()
        .map_or(0, |v| v + 1))
}
fn next_instantiated_id(b: &[CertifiedModelBundle]) -> Result<u32, BoolMonoidValidationError> {
    Ok(b.iter()
        .flat_map(|x| x.core.instantiated_propositions.iter())
        .map(|x| x.id.0)
        .max()
        .map_or(0, |v| v + 1))
}
fn next_evidence_id(b: &[CertifiedModelBundle]) -> Result<u32, BoolMonoidValidationError> {
    Ok(b.iter()
        .flat_map(|x| x.evidence.iter())
        .map(|x| x.id.0)
        .max()
        .map_or(0, |v| v + 1))
}
fn materialize_bool_true(
    s: &StagedBoolAndMonoidBundle,
    bool_value: &ValueSpace,
    id: MorphismId,
    limits: IdentityLimits,
) -> Result<Morphism, BoolMonoidValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::MorphismContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    crate::model_validation::encode_stable_value_space(&StableValueSpaceExpr::Unit, &mut w)
        .map_err(|e| BoolMonoidValidationError::Encoding(format!("{e:?}").into()))?;
    crate::model_validation::encode_stable_value_space(
        &StableValueSpaceExpr::Concrete(bool_value.declaration_key),
        &mut w,
    )
    .map_err(|e| BoolMonoidValidationError::Encoding(format!("{e:?}").into()))?;
    for _ in 0..4 {
        w.write_u16(1)?;
    }
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1303,
            payload: w.into_bytes().into_boxed_slice(),
        },
        limits,
    )?;
    let key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::Morphism,
            source_artifact: s.bool_true_source_artifact,
            qualified_name: s.bool_true_qualified_name.clone(),
            content_fingerprint: content.identity,
        },
        limits,
    )?;
    Ok(Morphism {
        id,
        declaration_key: key.identity,
        content_fingerprint: content.identity,
        source_artifact: s.bool_true_source_artifact,
        qualified_name: s.bool_true_qualified_name.clone(),
        display_name: s.bool_true_display_name.clone(),
        domain: ConcreteValueSpaceExpr::Unit,
        codomain: ConcreteValueSpaceExpr::Concrete(bool_value.id),
        totality: TotalityContract::Total,
        effects: EffectSignature::Pure,
        computability: ComputabilityDisposition::Executable,
        semantic_disposition: MorphismSemanticDisposition::Concrete,
    })
}
fn encode_model_semantics(
    ext: &TheoryExtensionBundle,
    b: &ValueSpace,
    and: &Morphism,
    one: &Morphism,
    limits: IdentityLimits,
) -> Result<Vec<u8>, BoolMonoidValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::AlgebraicModelContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_digest(ext.theory.declaration_key.0)?;
    w.write_digest(ext.inclusion.sort_mappings[0].target.0)?;
    w.write_digest(b.declaration_key.0)?;
    w.write_digest(ext.inclusion.operation_mappings[0].target.0)?;
    w.write_digest(and.declaration_key.0)?;
    w.write_digest(ext.local_operations[0].declaration_key.0)?;
    w.write_digest(one.declaration_key.0)?;
    Ok(w.into_bytes())
}
fn instantiate_local_prop(
    p: &PropositionExpr,
    parent_op: OperationSymbolId,
    parent_key: StableDeclarationKey,
    local_op: OperationSymbolId,
    local_key: StableDeclarationKey,
    bool_key: StableDeclarationKey,
) -> Result<InstantiatedPropositionExpr, BoolMonoidValidationError> {
    fn term(
        t: &TermExpr,
        parent_op: OperationSymbolId,
        parent_key: StableDeclarationKey,
        local_op: OperationSymbolId,
        local_key: StableDeclarationKey,
    ) -> Result<InstantiatedTermExpr, BoolMonoidValidationError> {
        match t {
            TermExpr::BoundVariable(i) => Ok(InstantiatedTermExpr::BoundVariable(*i)),
            TermExpr::ApplyOperation {
                operation,
                arguments,
            } if *operation == parent_op => Ok(InstantiatedTermExpr::ApplyMorphism {
                morphism: parent_key,
                arguments: arguments
                    .iter()
                    .map(|a| term(a, parent_op, parent_key, local_op, local_key))
                    .collect::<Result<_, _>>()?,
            }),
            TermExpr::ApplyOperation {
                operation,
                arguments,
            } if *operation == local_op => Ok(InstantiatedTermExpr::ApplyMorphism {
                morphism: local_key,
                arguments: arguments
                    .iter()
                    .map(|a| term(a, parent_op, parent_key, local_op, local_key))
                    .collect::<Result<_, _>>()?,
            }),
            _ => Err(BoolMonoidValidationError::WrongExtensionShape),
        }
    }
    match p {
        PropositionExpr::Equal { left, right } => Ok(InstantiatedPropositionExpr::Equal {
            left: term(left, parent_op, parent_key, local_op, local_key)?,
            right: term(right, parent_op, parent_key, local_op, local_key)?,
        }),
        PropositionExpr::ForAll { variables, body } => Ok(InstantiatedPropositionExpr::ForAll {
            variables: variables
                .iter()
                .map(|_| InstantiatedPropositionTermParameter {
                    value_space: StableValueSpaceExpr::Concrete(bool_key),
                })
                .collect(),
            body: Box::new(instantiate_local_prop(
                body, parent_op, parent_key, local_op, local_key, bool_key,
            )?),
        }),
        _ => Err(BoolMonoidValidationError::WrongExtensionShape),
    }
}
fn instantiated_key(
    prop: StableDeclarationKey,
    model: StableDeclarationKey,
    bool_key: StableDeclarationKey,
    and: StableDeclarationKey,
    one: StableDeclarationKey,
    expr: &InstantiatedPropositionExpr,
    limits: IdentityLimits,
) -> Result<StableInstantiatedPropositionKey, BoolMonoidValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::InstantiatedProposition,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    for k in [prop, model, bool_key, and, one] {
        w.write_digest(k.0)?;
    }
    crate::model_validation::encode_instantiated_proposition(expr, &mut w)
        .map_err(|e| BoolMonoidValidationError::Encoding(format!("{e:?}").into()))?;
    Ok(StableInstantiatedPropositionKey(
        Sha256V1.digest(w.as_bytes()),
    ))
}
fn build_certificates(
    s: &StagedBoolAndMonoidBundle,
    ext: &TheoryExtensionBundle,
    b: &ValueSpace,
    and: &Morphism,
    one: &Morphism,
    model: StableDeclarationKey,
    props: &[InstantiatedProposition],
    limits: IdentityLimits,
) -> Result<Box<[FiniteIdentityCertificate]>, BoolMonoidValidationError> {
    if s.identity_certificates.len() != 2 {
        return Err(BoolMonoidValidationError::WrongCertificateCount);
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for staged in &s.identity_certificates {
        if !seen.insert(staged.side) {
            return Err(BoolMonoidValidationError::DuplicateCertificateSide);
        }
        let index = match staged.side {
            IdentityLawSide::OneMul => 0,
            IdentityLawSide::MulOne => 1,
        };
        let mut c = FiniteIdentityCertificate {
            side: staged.side,
            bool_value_space: b.declaration_key,
            bool_and_morphism: and.declaration_key,
            bool_true_morphism: one.declaration_key,
            theory: ext.theory.declaration_key,
            law: ext.local_laws[index].declaration_key,
            model,
            instantiated_proposition: props[index].stable_key,
            checker_contract: s.checker.contract_fingerprint,
            environment: s.environment,
            assumptions: Box::new([]),
            rows: staged.rows.clone(),
            fingerprint: StableCertificateFingerprint(crate::StableDigest::ZERO),
        };
        c.fingerprint = identity_certificate_fingerprint(&c, &s.checker, s.environment, limits)?;
        verify_identity_certificate(&c, &s.checker, s.environment)?;
        out.push(c);
    }
    if seen.len() != 2 {
        return Err(BoolMonoidValidationError::MissingCertificateSide);
    }
    out.sort_unstable_by_key(|c| c.side);
    Ok(out.into_boxed_slice())
}
fn identity_certificate_fingerprint(
    c: &FiniteIdentityCertificate,
    checker: &EvidenceCheckerIdentity,
    environment: crate::StableDigest,
    limits: IdentityLimits,
) -> Result<StableCertificateFingerprint, BoolMonoidValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::FiniteIdentityCertificate,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_u16(match c.side {
        IdentityLawSide::OneMul => 1,
        IdentityLawSide::MulOne => 2,
    })?;
    for k in [
        c.bool_value_space,
        c.bool_and_morphism,
        c.bool_true_morphism,
        c.theory,
        c.law,
        c.model,
    ] {
        w.write_digest(k.0)?;
    }
    w.write_digest(c.instantiated_proposition.0)?;
    w.write_digest(checker.contract_fingerprint.0)?;
    w.write_digest(environment)?;
    w.write_len(c.assumptions.len())?;
    w.write_len(c.rows.len())?;
    for r in &c.rows {
        for v in [r.input, r.bool_true, r.conjunction, r.expected] {
            w.write_u8(v as u8)?;
        }
    }
    Ok(StableCertificateFingerprint(Sha256V1.digest(w.as_bytes())))
}
fn materialize_identity_evidence(
    s: &StagedBoolAndMonoidBundle,
    id: EvidenceId,
    law: &Law,
    prop: &InstantiatedProposition,
    model: AlgebraicModelId,
    c: &FiniteIdentityCertificate,
    limits: IdentityLimits,
) -> Result<Evidence, BoolMonoidValidationError> {
    let suffix = match c.side {
        IdentityLawSide::OneMul => "one_mul_evidence",
        IdentityLawSide::MulOne => "mul_one_evidence",
    };
    let mut q = s.qualified_name.segments.to_vec();
    q.push(crate::identity::StructuredNameSegment::String(
        suffix.into(),
    ));
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::EvidenceContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_digest(law.declaration_key.0)?;
    w.write_digest(prop.stable_key.0)?;
    w.write_digest(c.fingerprint.0)?;
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1402,
            payload: w.into_bytes().into_boxed_slice(),
        },
        limits,
    )?;
    let key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::Evidence,
            source_artifact: s.source_artifact,
            qualified_name: StructuredName::new(q),
            content_fingerprint: content.identity,
        },
        limits,
    )?;
    Ok(Evidence {
        id,
        declaration_key: key.identity,
        content_fingerprint: content.identity,
        source_artifact: s.source_artifact,
        qualified_name: key_name(s, suffix),
        display_name: Some(suffix.into()),
        proposition: law.proposition,
        instantiated_proposition: prop.stable_key,
        model,
        law: law.id,
        proof_disposition: ProofDisposition::AlwaysErased,
        verification: EvidenceVerificationRecord::LoomCertificateChecked {
            checker: s.checker.clone(),
            certificate: c.fingerprint,
            environment: s.environment,
            assumptions: Box::new([]),
        },
    })
}
fn key_name(s: &StagedBoolAndMonoidBundle, suffix: &str) -> StructuredName {
    let mut q = s.qualified_name.segments.to_vec();
    q.push(crate::identity::StructuredNameSegment::String(
        suffix.into(),
    ));
    StructuredName::new(q)
}
fn encode_bundle(
    model: &AlgebraicModel,
    one: &Morphism,
    evidence: &[Evidence],
    certs: &[FiniteIdentityCertificate],
    reduct: &ModelReduct,
    limits: IdentityLimits,
) -> Result<Vec<u8>, BoolMonoidValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::ConcreteModelBundle,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_digest(model.declaration_key.0)?;
    w.write_digest(one.declaration_key.0)?;
    w.write_len(evidence.len())?;
    for e in evidence {
        w.write_digest(e.declaration_key.0)?;
    }
    w.write_len(certs.len())?;
    for c in certs {
        w.write_digest(c.fingerprint.0)?;
    }
    w.write_digest(reduct.identity.0)?;
    Ok(w.into_bytes())
}

pub(crate) fn reconstruct_monoid_model_edges(
    b: &[BoolAndMonoidBundle],
) -> MonoidModelTypedSemanticEdges {
    MonoidModelTypedSemanticEdges {
        model_interprets_theory: b.iter().map(|x| (x.model.id, x.model.theory)).collect(),
        model_maps_sort: b
            .iter()
            .flat_map(|x| {
                x.model
                    .sort_interpretations
                    .iter()
                    .map(move |m| (x.model.id, m.sort, m.value_space))
            })
            .collect(),
        model_maps_operation: b
            .iter()
            .flat_map(|x| {
                x.model
                    .operation_interpretations
                    .iter()
                    .map(move |m| (x.model.id, m.operation, m.morphism))
            })
            .collect(),
        model_discharges_law: b
            .iter()
            .flat_map(|x| {
                x.model
                    .law_evidence
                    .iter()
                    .map(move |m| (x.model.id, m.law, m.evidence))
            })
            .collect(),
        model_reduces_to_parent_model: b
            .iter()
            .filter_map(|x| {
                x.parent_reduct
                    .resolved_existing_model
                    .map(|p| (x.model.id, p))
            })
            .collect(),
        evidence_proves_proposition: b
            .iter()
            .flat_map(|x| x.local_evidence.iter().map(|e| (e.id, e.proposition)))
            .collect(),
        evidence_supports_model: b
            .iter()
            .flat_map(|x| x.local_evidence.iter().map(|e| (e.id, e.model)))
            .collect(),
    }
}

pub(crate) fn validate_bool_monoid_storage(
    bundles: &[BoolAndMonoidBundle],
    extensions: &[TheoryExtensionBundle],
    theories: &[AlgebraicTheoryBundle],
    parents: &[CertifiedModelBundle],
    edges: &MonoidModelTypedSemanticEdges,
    limits: IdentityLimits,
) -> Result<(), BoolMonoidValidationError> {
    let staged: Vec<_> = bundles
        .iter()
        .map(|b| b.normalized_source.clone())
        .collect();
    let rebuilt = build_bool_monoid_bundles(&staged, extensions, theories, parents, limits)?;
    if rebuilt.as_ref() != bundles {
        return Err(BoolMonoidValidationError::ModelIdentityMismatch);
    }
    if reconstruct_monoid_model_edges(bundles) != *edges {
        return Err(BoolMonoidValidationError::TypedEdgeMismatch);
    }
    for bundle in bundles {
        for c in &bundle.identity_certificates {
            verify_identity_certificate(
                c,
                &bundle.normalized_source.checker,
                bundle.normalized_source.environment,
            )?;
        }
    }
    Ok(())
}

pub(crate) fn encode_bool_monoid_artifact(
    s: &StagedBoolAndMonoidBundle,
    w: &mut CanonicalWriter,
) -> Result<(), BoolMonoidValidationError> {
    w.write_u16(1)?;
    w.write_digest(s.source_artifact.0)?;
    encode_name(&s.qualified_name, w)?;
    encode_opt(s.display_name.as_deref(), w)?;
    for k in [
        s.extension_theory,
        s.parent_model,
        s.bool_value_space,
        s.bool_and_morphism,
    ] {
        w.write_digest(k.0)?;
    }
    w.write_digest(s.bool_true_source_artifact.0)?;
    encode_name(&s.bool_true_qualified_name, w)?;
    encode_opt(s.bool_true_display_name.as_deref(), w)?;
    encode_name(&s.checker.qualified_name, w)?;
    w.write_u32(s.checker.version)?;
    w.write_digest(s.checker.contract_fingerprint.0)?;
    w.write_digest(s.environment)?;
    w.write_len(s.identity_certificates.len())?;
    for c in &s.identity_certificates {
        w.write_u16(match c.side {
            IdentityLawSide::OneMul => 1,
            IdentityLawSide::MulOne => 2,
        })?;
        w.write_len(c.rows.len())?;
        for r in &c.rows {
            for v in [r.input, r.bool_true, r.conjunction, r.expected] {
                w.write_u8(v as u8)?;
            }
        }
    }
    Ok(())
}
pub(crate) fn decode_bool_monoid_artifact(
    r: &mut CanonicalReader<'_>,
) -> Result<StagedBoolAndMonoidBundle, BoolMonoidValidationError> {
    let tag = r.read_u16()?;
    if tag != 1 {
        return Err(BoolMonoidValidationError::WrongCertificateBinding);
    }
    let source_artifact = crate::identity::StableSourceArtifactKey(r.read_digest()?);
    let qualified_name = decode_name(r)?;
    let display_name = decode_opt(r)?;
    let extension_theory = StableDeclarationKey(r.read_digest()?);
    let parent_model = StableDeclarationKey(r.read_digest()?);
    let bool_value_space = StableDeclarationKey(r.read_digest()?);
    let bool_and_morphism = StableDeclarationKey(r.read_digest()?);
    let bool_true_source_artifact = crate::identity::StableSourceArtifactKey(r.read_digest()?);
    let bool_true_qualified_name = decode_name(r)?;
    let bool_true_display_name = decode_opt(r)?;
    let checker = EvidenceCheckerIdentity {
        qualified_name: decode_name(r)?,
        version: r.read_u32()?,
        contract_fingerprint: StableCheckerContractFingerprint(r.read_digest()?),
    };
    let environment = r.read_digest()?;
    let mut certificates = Vec::with_capacity(r.read_len()?);
    for _ in 0..certificates.capacity() {
        let side = match r.read_u16()? {
            1 => IdentityLawSide::OneMul,
            2 => IdentityLawSide::MulOne,
            _ => return Err(BoolMonoidValidationError::WrongCertificateBinding),
        };
        let mut rows = Vec::with_capacity(r.read_len()?);
        for _ in 0..rows.capacity() {
            rows.push(BoolIdentityLawRow {
                input: decode_bool(r)?,
                bool_true: decode_bool(r)?,
                conjunction: decode_bool(r)?,
                expected: decode_bool(r)?,
            });
        }
        certificates.push(StagedFiniteIdentityCertificate {
            side,
            rows: rows.into_boxed_slice(),
        });
    }
    Ok(StagedBoolAndMonoidBundle {
        source_artifact,
        qualified_name,
        display_name,
        extension_theory,
        parent_model,
        bool_value_space,
        bool_and_morphism,
        bool_true_source_artifact,
        bool_true_qualified_name,
        bool_true_display_name,
        checker,
        environment,
        identity_certificates: certificates.into_boxed_slice(),
    })
}
fn encode_name(
    n: &StructuredName,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    w.write_len(n.segments.len())?;
    for s in &n.segments {
        match s {
            crate::identity::StructuredNameSegment::String(v) => {
                w.write_u16(1)?;
                w.write_str(v)?;
            }
            crate::identity::StructuredNameSegment::Numeric(v) => {
                w.write_u16(2)?;
                w.write_u64(*v)?;
            }
        }
    }
    Ok(())
}
fn decode_name(r: &mut CanonicalReader<'_>) -> Result<StructuredName, BoolMonoidValidationError> {
    let mut s = Vec::with_capacity(r.read_len()?);
    for _ in 0..s.capacity() {
        s.push(match r.read_u16()? {
            1 => crate::identity::StructuredNameSegment::String(r.read_string()?.into()),
            2 => crate::identity::StructuredNameSegment::Numeric(r.read_u64()?),
            _ => return Err(BoolMonoidValidationError::WrongCertificateBinding),
        });
    }
    Ok(StructuredName::new(s))
}
fn encode_opt(
    v: Option<&str>,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    match v {
        None => w.write_u8(0),
        Some(v) => {
            w.write_u8(1)?;
            w.write_str(v)
        }
    }
}
fn decode_opt(r: &mut CanonicalReader<'_>) -> Result<Option<Box<str>>, BoolMonoidValidationError> {
    match r.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(r.read_string()?.into())),
        _ => Err(BoolMonoidValidationError::WrongCertificateBinding),
    }
}
fn decode_bool(r: &mut CanonicalReader<'_>) -> Result<CanonicalBool, BoolMonoidValidationError> {
    match r.read_u8()? {
        0 => Ok(CanonicalBool::False),
        1 => Ok(CanonicalBool::True),
        _ => Err(BoolMonoidValidationError::IncorrectIdentityResult),
    }
}

pub(crate) fn encode_monoid_edges(
    e: &MonoidModelTypedSemanticEdges,
    w: &mut CanonicalWriter,
) -> Result<(), BoolMonoidValidationError> {
    w.write_len(e.model_interprets_theory.len())?;
    for (m, t) in &e.model_interprets_theory {
        w.write_u32(m.0)?;
        w.write_u32(t.0)?;
    }
    w.write_len(e.model_maps_sort.len())?;
    for (m, s, v) in &e.model_maps_sort {
        w.write_u32(m.0)?;
        w.write_u32(s.0)?;
        w.write_u32(v.0)?;
    }
    w.write_len(e.model_maps_operation.len())?;
    for (m, o, f) in &e.model_maps_operation {
        w.write_u32(m.0)?;
        w.write_u32(o.0)?;
        w.write_u32(f.0)?;
    }
    w.write_len(e.model_discharges_law.len())?;
    for (m, l, proof) in &e.model_discharges_law {
        w.write_u32(m.0)?;
        w.write_u32(l.0)?;
        w.write_u32(proof.0)?;
    }
    w.write_len(e.model_reduces_to_parent_model.len())?;
    for (m, p) in &e.model_reduces_to_parent_model {
        w.write_u32(m.0)?;
        w.write_u32(p.0)?;
    }
    w.write_len(e.evidence_proves_proposition.len())?;
    for (proof, p) in &e.evidence_proves_proposition {
        w.write_u32(proof.0)?;
        w.write_u32(p.0)?;
    }
    w.write_len(e.evidence_supports_model.len())?;
    for (proof, m) in &e.evidence_supports_model {
        w.write_u32(proof.0)?;
        w.write_u32(m.0)?;
    }
    Ok(())
}
pub(crate) fn decode_monoid_edges(
    r: &mut CanonicalReader<'_>,
) -> Result<MonoidModelTypedSemanticEdges, BoolMonoidValidationError> {
    let mut interprets = Vec::with_capacity(r.read_len()?);
    for _ in 0..interprets.capacity() {
        interprets.push((
            AlgebraicModelId(r.read_u32()?),
            AlgebraicTheoryId(r.read_u32()?),
        ));
    }
    let mut sorts = Vec::with_capacity(r.read_len()?);
    for _ in 0..sorts.capacity() {
        sorts.push((
            AlgebraicModelId(r.read_u32()?),
            TheorySortId(r.read_u32()?),
            ValueSpaceId(r.read_u32()?),
        ));
    }
    let mut operations = Vec::with_capacity(r.read_len()?);
    for _ in 0..operations.capacity() {
        operations.push((
            AlgebraicModelId(r.read_u32()?),
            OperationSymbolId(r.read_u32()?),
            MorphismId(r.read_u32()?),
        ));
    }
    let mut laws = Vec::with_capacity(r.read_len()?);
    for _ in 0..laws.capacity() {
        laws.push((
            AlgebraicModelId(r.read_u32()?),
            LawId(r.read_u32()?),
            EvidenceId(r.read_u32()?),
        ));
    }
    let mut reducts = Vec::with_capacity(r.read_len()?);
    for _ in 0..reducts.capacity() {
        reducts.push((
            AlgebraicModelId(r.read_u32()?),
            AlgebraicModelId(r.read_u32()?),
        ));
    }
    let mut proves = Vec::with_capacity(r.read_len()?);
    for _ in 0..proves.capacity() {
        proves.push((EvidenceId(r.read_u32()?), PropositionId(r.read_u32()?)));
    }
    let mut supports = Vec::with_capacity(r.read_len()?);
    for _ in 0..supports.capacity() {
        supports.push((EvidenceId(r.read_u32()?), AlgebraicModelId(r.read_u32()?)));
    }
    Ok(MonoidModelTypedSemanticEdges {
        model_interprets_theory: interprets.into_boxed_slice(),
        model_maps_sort: sorts.into_boxed_slice(),
        model_maps_operation: operations.into_boxed_slice(),
        model_discharges_law: laws.into_boxed_slice(),
        model_reduces_to_parent_model: reducts.into_boxed_slice(),
        evidence_proves_proposition: proves.into_boxed_slice(),
        evidence_supports_model: supports.into_boxed_slice(),
    })
}
