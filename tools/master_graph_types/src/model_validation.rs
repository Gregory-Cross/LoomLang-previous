//! Canonical concrete-model construction and exact first-order substitution.
//! Traceability: impl:SEM-MODEL-TOTALITY-001.

use crate::canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalWriter, Sha256V1, StableDigestAlgorithm,
    StableNormalizationContractId,
};
use crate::identity::{
    DeclarationIdentityInput, IdentityLimits, SemanticContent, SemanticDeclarationDomain,
    StableIdentityError, content_fingerprint, declaration_key,
};
use crate::model::*;
use crate::theory::{
    AlgebraicTheoryBundle, OperationSymbol, PropositionExpr, TermExpr, TheoryValueSpaceExpr,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelValidationError {
    Encoding(CanonicalEncodingError),
    Identity(StableIdentityError),
    UnknownTheory(crate::identity::StableDeclarationKey),
    DuplicateValueSpaceOrdinal(ValueSpaceOrdinal),
    NonDenseValueSpaceOrdinals,
    DuplicateMorphismOrdinal(MorphismOrdinal),
    NonDenseMorphismOrdinals,
    UnknownValueSpace(ValueSpaceOrdinal),
    UnknownMorphism(MorphismOrdinal),
    MissingSortInterpretation(u16),
    DuplicateSortInterpretation(u16),
    ExtraSortInterpretation(u16),
    MissingOperationInterpretation(u16),
    DuplicateOperationInterpretation(u16),
    ExtraOperationInterpretation(u16),
    MorphismDomainMismatch { operation_ordinal: u16 },
    MorphismCodomainMismatch { operation_ordinal: u16 },
    NonTotalMorphism { operation_ordinal: u16 },
    EffectfulMorphism { operation_ordinal: u16 },
    MissingSubstitution,
    LocalIdentityOverflow,
}

impl fmt::Display for ModelValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for ModelValidationError {}

impl From<CanonicalEncodingError> for ModelValidationError {
    fn from(value: CanonicalEncodingError) -> Self {
        Self::Encoding(value)
    }
}

impl From<StableIdentityError> for ModelValidationError {
    fn from(value: StableIdentityError) -> Self {
        Self::Identity(value)
    }
}

pub(crate) fn prepare_concrete_model_core(
    staged: &StagedConcreteModelCore,
    theories: &[AlgebraicTheoryBundle],
    limits: IdentityLimits,
) -> Result<PreparedConcreteModelCore, ModelValidationError> {
    let theory = theories
        .iter()
        .find(|bundle| bundle.theory.declaration_key == staged.model.theory)
        .ok_or(ModelValidationError::UnknownTheory(staged.model.theory))?;

    let mut staged = staged.clone();
    staged
        .value_spaces
        .sort_unstable_by_key(|value| value.ordinal);
    validate_dense(
        staged.value_spaces.iter().map(|value| value.ordinal.0),
        |ordinal| ModelValidationError::DuplicateValueSpaceOrdinal(ValueSpaceOrdinal(ordinal)),
        ModelValidationError::NonDenseValueSpaceOrdinals,
    )?;
    staged.morphisms.sort_unstable_by_key(|value| value.ordinal);
    validate_dense(
        staged.morphisms.iter().map(|value| value.ordinal.0),
        |ordinal| ModelValidationError::DuplicateMorphismOrdinal(MorphismOrdinal(ordinal)),
        ModelValidationError::NonDenseMorphismOrdinals,
    )?;

    let value_spaces = staged
        .value_spaces
        .iter()
        .enumerate()
        .map(|(index, value)| materialize_value_space(index, value, limits))
        .collect::<Result<Vec<_>, _>>()?;
    let value_key = |ordinal: ValueSpaceOrdinal| {
        value_spaces
            .get(usize::from(ordinal.0))
            .map(|value| value.declaration_key)
            .ok_or(ModelValidationError::UnknownValueSpace(ordinal))
    };
    let value_id = |ordinal: ValueSpaceOrdinal| {
        value_spaces
            .get(usize::from(ordinal.0))
            .map(|value| value.id)
            .ok_or(ModelValidationError::UnknownValueSpace(ordinal))
    };

    let morphisms = staged
        .morphisms
        .iter()
        .enumerate()
        .map(|(index, morphism)| {
            materialize_morphism(index, morphism, &value_key, &value_id, limits)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let morphism_key = |ordinal: MorphismOrdinal| {
        morphisms
            .get(usize::from(ordinal.0))
            .map(|value| value.declaration_key)
            .ok_or(ModelValidationError::UnknownMorphism(ordinal))
    };
    let morphism_id = |ordinal: MorphismOrdinal| {
        morphisms
            .get(usize::from(ordinal.0))
            .map(|value| value.id)
            .ok_or(ModelValidationError::UnknownMorphism(ordinal))
    };

    let sort_map = validate_sort_mappings(&staged.model, theory, &value_key, &value_id)?;
    let operation_map = validate_operation_mappings(
        &staged.model,
        theory,
        &morphisms,
        &morphism_key,
        &morphism_id,
        &sort_map,
    )?;
    let canonical_model_bytes =
        encode_model_content(staged.model.theory, &sort_map, &operation_map, limits)?;
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1301,
            payload: canonical_model_bytes.clone().into_boxed_slice(),
        },
        limits,
    )?;
    let model_key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::AlgebraicModel,
            source_artifact: staged.model.source_artifact,
            qualified_name: staged.model.qualified_name.clone(),
            content_fingerprint: content.identity,
        },
        limits,
    )?;
    let model_id = AlgebraicModelId(0);
    let instantiated_propositions = theory
        .propositions
        .iter()
        .enumerate()
        .map(|(index, proposition)| {
            let expression = instantiate_proposition(
                &proposition.expression,
                theory,
                &sort_map,
                &operation_map,
            )?;
            let stable_key = instantiated_proposition_key(
                proposition.declaration_key,
                model_key.identity,
                &sort_map,
                &operation_map,
                &expression,
                limits,
            )?;
            Ok(InstantiatedProposition {
                id: InstantiatedPropositionId(
                    u32::try_from(index)
                        .map_err(|_| ModelValidationError::LocalIdentityOverflow)?,
                ),
                stable_key,
                theory_proposition: proposition.id,
                model: model_id,
                expression,
            })
        })
        .collect::<Result<Vec<_>, ModelValidationError>>()?;
    let model = AlgebraicModel {
        id: model_id,
        declaration_key: model_key.identity,
        content_fingerprint: content.identity,
        source_artifact: staged.model.source_artifact,
        qualified_name: staged.model.qualified_name,
        display_name: staged.model.display_name,
        theory: theory.theory.id,
        sort_interpretations: sort_map
            .iter()
            .map(|(sort, _, value_space, _)| SortInterpretation {
                sort: *sort,
                value_space: *value_space,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        operation_interpretations: operation_map
            .iter()
            .map(|(operation, _, morphism, _)| OperationInterpretation {
                operation: *operation,
                morphism: *morphism,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        instantiated_propositions: instantiated_propositions
            .iter()
            .map(|proposition| proposition.id)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        law_evidence: Box::new([]),
    };
    Ok(PreparedConcreteModelCore {
        value_spaces: value_spaces.into_boxed_slice(),
        morphisms: morphisms.into_boxed_slice(),
        model,
        instantiated_propositions: instantiated_propositions.into_boxed_slice(),
        canonical_model_bytes: canonical_model_bytes.into_boxed_slice(),
    })
}

type StableSortMap = Vec<(
    crate::theory::TheorySortId,
    crate::identity::StableDeclarationKey,
    ValueSpaceId,
    crate::identity::StableDeclarationKey,
)>;
type StableOperationMap = Vec<(
    crate::theory::OperationSymbolId,
    crate::identity::StableDeclarationKey,
    MorphismId,
    crate::identity::StableDeclarationKey,
)>;

fn validate_sort_mappings(
    model: &StagedAlgebraicModel,
    theory: &AlgebraicTheoryBundle,
    value_key: &impl Fn(
        ValueSpaceOrdinal,
    ) -> Result<crate::identity::StableDeclarationKey, ModelValidationError>,
    value_id: &impl Fn(ValueSpaceOrdinal) -> Result<ValueSpaceId, ModelValidationError>,
) -> Result<StableSortMap, ModelValidationError> {
    let mut by_ordinal = BTreeMap::new();
    for mapping in &model.sort_interpretations {
        if by_ordinal
            .insert(mapping.sort_ordinal, mapping.value_space)
            .is_some()
        {
            return Err(ModelValidationError::DuplicateSortInterpretation(
                mapping.sort_ordinal,
            ));
        }
    }
    for ordinal in by_ordinal.keys() {
        if usize::from(*ordinal) >= theory.sorts.len() {
            return Err(ModelValidationError::ExtraSortInterpretation(*ordinal));
        }
    }
    theory
        .sorts
        .iter()
        .map(|sort| {
            let ordinal = sort.ordinal.0;
            let value = *by_ordinal
                .get(&ordinal)
                .ok_or(ModelValidationError::MissingSortInterpretation(ordinal))?;
            Ok((
                sort.id,
                sort.declaration_key,
                value_id(value)?,
                value_key(value)?,
            ))
        })
        .collect()
}

fn validate_operation_mappings(
    model: &StagedAlgebraicModel,
    theory: &AlgebraicTheoryBundle,
    morphisms: &[Morphism],
    morphism_key: &impl Fn(
        MorphismOrdinal,
    ) -> Result<crate::identity::StableDeclarationKey, ModelValidationError>,
    morphism_id: &impl Fn(MorphismOrdinal) -> Result<MorphismId, ModelValidationError>,
    sort_map: &StableSortMap,
) -> Result<StableOperationMap, ModelValidationError> {
    let mut by_ordinal = BTreeMap::new();
    for mapping in &model.operation_interpretations {
        if by_ordinal
            .insert(mapping.operation_ordinal, mapping.morphism)
            .is_some()
        {
            return Err(ModelValidationError::DuplicateOperationInterpretation(
                mapping.operation_ordinal,
            ));
        }
    }
    for ordinal in by_ordinal.keys() {
        if usize::from(*ordinal) >= theory.operations.len() {
            return Err(ModelValidationError::ExtraOperationInterpretation(*ordinal));
        }
    }
    theory
        .operations
        .iter()
        .map(|operation| {
            let ordinal = operation.ordinal.0;
            let staged_morphism = *by_ordinal.get(&ordinal).ok_or(
                ModelValidationError::MissingOperationInterpretation(ordinal),
            )?;
            let morphism = morphisms
                .get(usize::from(staged_morphism.0))
                .ok_or(ModelValidationError::UnknownMorphism(staged_morphism))?;
            let expected_domain = operation_domain(operation, sort_map)?;
            let expected_codomain = substitute_value_space(&operation.result, sort_map)?;
            let actual_domain = stable_expr_from_concrete(&morphism.domain, morphisms, sort_map)?;
            let actual_codomain =
                stable_expr_from_concrete(&morphism.codomain, morphisms, sort_map)?;
            if actual_domain != expected_domain {
                return Err(ModelValidationError::MorphismDomainMismatch {
                    operation_ordinal: ordinal,
                });
            }
            if actual_codomain != expected_codomain {
                return Err(ModelValidationError::MorphismCodomainMismatch {
                    operation_ordinal: ordinal,
                });
            }
            if morphism.totality != TotalityContract::Total {
                return Err(ModelValidationError::NonTotalMorphism {
                    operation_ordinal: ordinal,
                });
            }
            if morphism.effects != EffectSignature::Pure {
                return Err(ModelValidationError::EffectfulMorphism {
                    operation_ordinal: ordinal,
                });
            }
            Ok((
                operation.id,
                operation.declaration_key,
                morphism_id(staged_morphism)?,
                morphism_key(staged_morphism)?,
            ))
        })
        .collect()
}

fn operation_domain(
    operation: &OperationSymbol,
    sort_map: &StableSortMap,
) -> Result<StableValueSpaceExpr, ModelValidationError> {
    let mut arguments = operation
        .arguments
        .iter()
        .map(|argument| substitute_value_space(argument, sort_map));
    let Some(first) = arguments.next() else {
        return Ok(StableValueSpaceExpr::Unit);
    };
    arguments.try_fold(first?, |left, right| {
        Ok(StableValueSpaceExpr::Product {
            left: Box::new(left),
            right: Box::new(right?),
        })
    })
}

fn substitute_value_space(
    expression: &TheoryValueSpaceExpr,
    sort_map: &StableSortMap,
) -> Result<StableValueSpaceExpr, ModelValidationError> {
    match expression {
        TheoryValueSpaceExpr::Unit => Ok(StableValueSpaceExpr::Unit),
        TheoryValueSpaceExpr::Sort(sort) => sort_map
            .iter()
            .find(|(candidate, ..)| candidate == sort)
            .map(|(_, _, _, key)| StableValueSpaceExpr::Concrete(*key))
            .ok_or(ModelValidationError::MissingSubstitution),
    }
}

fn stable_expr_from_concrete(
    expression: &ConcreteValueSpaceExpr,
    _morphisms: &[Morphism],
    sort_map: &StableSortMap,
) -> Result<StableValueSpaceExpr, ModelValidationError> {
    match expression {
        ConcreteValueSpaceExpr::Concrete(id) => sort_map
            .iter()
            .find(|(_, _, candidate, _)| candidate == id)
            .map(|(_, _, _, key)| StableValueSpaceExpr::Concrete(*key))
            .ok_or(ModelValidationError::MissingSubstitution),
        ConcreteValueSpaceExpr::Product { left, right } => Ok(StableValueSpaceExpr::Product {
            left: Box::new(stable_expr_from_concrete(left, _morphisms, sort_map)?),
            right: Box::new(stable_expr_from_concrete(right, _morphisms, sort_map)?),
        }),
        ConcreteValueSpaceExpr::Unit => Ok(StableValueSpaceExpr::Unit),
    }
}

fn materialize_value_space(
    index: usize,
    staged: &StagedValueSpace,
    limits: IdentityLimits,
) -> Result<ValueSpace, ModelValidationError> {
    let bytes = encode_value_space_content(staged.kind, limits)?;
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1302,
            payload: bytes.into_boxed_slice(),
        },
        limits,
    )?;
    let key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::ValueSpace,
            source_artifact: staged.source_artifact,
            qualified_name: staged.qualified_name.clone(),
            content_fingerprint: content.identity,
        },
        limits,
    )?;
    Ok(ValueSpace {
        id: ValueSpaceId(
            u32::try_from(index).map_err(|_| ModelValidationError::LocalIdentityOverflow)?,
        ),
        declaration_key: key.identity,
        content_fingerprint: content.identity,
        source_artifact: staged.source_artifact,
        qualified_name: staged.qualified_name.clone(),
        display_name: staged.display_name.clone(),
        kind: staged.kind,
    })
}

fn materialize_morphism(
    index: usize,
    staged: &StagedMorphism,
    value_key: &impl Fn(
        ValueSpaceOrdinal,
    ) -> Result<crate::identity::StableDeclarationKey, ModelValidationError>,
    value_id: &impl Fn(ValueSpaceOrdinal) -> Result<ValueSpaceId, ModelValidationError>,
    limits: IdentityLimits,
) -> Result<Morphism, ModelValidationError> {
    let stable_domain = stable_expr(&staged.domain, value_key)?;
    let stable_codomain = stable_expr(&staged.codomain, value_key)?;
    let bytes = encode_morphism_content(staged, &stable_domain, &stable_codomain, limits)?;
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1303,
            payload: bytes.into_boxed_slice(),
        },
        limits,
    )?;
    let key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::Morphism,
            source_artifact: staged.source_artifact,
            qualified_name: staged.qualified_name.clone(),
            content_fingerprint: content.identity,
        },
        limits,
    )?;
    Ok(Morphism {
        id: MorphismId(
            u32::try_from(index).map_err(|_| ModelValidationError::LocalIdentityOverflow)?,
        ),
        declaration_key: key.identity,
        content_fingerprint: content.identity,
        source_artifact: staged.source_artifact,
        qualified_name: staged.qualified_name.clone(),
        display_name: staged.display_name.clone(),
        domain: concrete_expr(&staged.domain, value_id)?,
        codomain: concrete_expr(&staged.codomain, value_id)?,
        totality: staged.totality,
        effects: staged.effects,
        computability: staged.computability,
        semantic_disposition: staged.semantic_disposition,
    })
}

fn instantiate_proposition(
    proposition: &PropositionExpr,
    theory: &AlgebraicTheoryBundle,
    sort_map: &StableSortMap,
    operation_map: &StableOperationMap,
) -> Result<InstantiatedPropositionExpr, ModelValidationError> {
    Ok(match proposition {
        PropositionExpr::True => InstantiatedPropositionExpr::True,
        PropositionExpr::False => InstantiatedPropositionExpr::False,
        PropositionExpr::Equal { left, right } => InstantiatedPropositionExpr::Equal {
            left: instantiate_term(left, operation_map)?,
            right: instantiate_term(right, operation_map)?,
        },
        PropositionExpr::And { left, right } => InstantiatedPropositionExpr::And {
            left: Box::new(instantiate_proposition(
                left,
                theory,
                sort_map,
                operation_map,
            )?),
            right: Box::new(instantiate_proposition(
                right,
                theory,
                sort_map,
                operation_map,
            )?),
        },
        PropositionExpr::Or { left, right } => InstantiatedPropositionExpr::Or {
            left: Box::new(instantiate_proposition(
                left,
                theory,
                sort_map,
                operation_map,
            )?),
            right: Box::new(instantiate_proposition(
                right,
                theory,
                sort_map,
                operation_map,
            )?),
        },
        PropositionExpr::Implies {
            premise,
            conclusion,
        } => InstantiatedPropositionExpr::Implies {
            premise: Box::new(instantiate_proposition(
                premise,
                theory,
                sort_map,
                operation_map,
            )?),
            conclusion: Box::new(instantiate_proposition(
                conclusion,
                theory,
                sort_map,
                operation_map,
            )?),
        },
        PropositionExpr::Iff { left, right } => InstantiatedPropositionExpr::Iff {
            left: Box::new(instantiate_proposition(
                left,
                theory,
                sort_map,
                operation_map,
            )?),
            right: Box::new(instantiate_proposition(
                right,
                theory,
                sort_map,
                operation_map,
            )?),
        },
        PropositionExpr::ForAll { variables, body } => InstantiatedPropositionExpr::ForAll {
            variables: variables
                .iter()
                .map(|variable| {
                    Ok(InstantiatedPropositionTermParameter {
                        value_space: substitute_value_space(&variable.value_space, sort_map)?,
                    })
                })
                .collect::<Result<Vec<_>, ModelValidationError>>()?
                .into_boxed_slice(),
            body: Box::new(instantiate_proposition(
                body,
                theory,
                sort_map,
                operation_map,
            )?),
        },
        PropositionExpr::Exists { variables, body } => InstantiatedPropositionExpr::Exists {
            variables: variables
                .iter()
                .map(|variable| {
                    Ok(InstantiatedPropositionTermParameter {
                        value_space: substitute_value_space(&variable.value_space, sort_map)?,
                    })
                })
                .collect::<Result<Vec<_>, ModelValidationError>>()?
                .into_boxed_slice(),
            body: Box::new(instantiate_proposition(
                body,
                theory,
                sort_map,
                operation_map,
            )?),
        },
    })
}

fn instantiate_term(
    term: &TermExpr,
    operation_map: &StableOperationMap,
) -> Result<InstantiatedTermExpr, ModelValidationError> {
    Ok(match term {
        TermExpr::BoundVariable(index) => InstantiatedTermExpr::BoundVariable(*index),
        TermExpr::ApplyOperation {
            operation,
            arguments,
        } => {
            let morphism = operation_map
                .iter()
                .find(|(candidate, ..)| candidate == operation)
                .map(|(_, _, _, key)| *key)
                .ok_or(ModelValidationError::MissingSubstitution)?;
            InstantiatedTermExpr::ApplyMorphism {
                morphism,
                arguments: arguments
                    .iter()
                    .map(|argument| instantiate_term(argument, operation_map))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            }
        }
    })
}

fn instantiated_proposition_key(
    proposition: crate::identity::StableDeclarationKey,
    model: crate::identity::StableDeclarationKey,
    sort_map: &StableSortMap,
    operation_map: &StableOperationMap,
    expression: &InstantiatedPropositionExpr,
    limits: IdentityLimits,
) -> Result<StableInstantiatedPropositionKey, ModelValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::InstantiatedProposition,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(proposition.0)?;
    writer.write_digest(model.0)?;
    writer.write_len(sort_map.len())?;
    for (_, sort, _, value) in sort_map {
        writer.write_digest(sort.0)?;
        writer.write_digest(value.0)?;
    }
    writer.write_len(operation_map.len())?;
    for (_, operation, _, morphism) in operation_map {
        writer.write_digest(operation.0)?;
        writer.write_digest(morphism.0)?;
    }
    encode_instantiated_proposition(expression, &mut writer)?;
    Ok(StableInstantiatedPropositionKey(
        Sha256V1.digest(writer.as_bytes()),
    ))
}

fn validate_dense(
    values: impl IntoIterator<Item = u16>,
    duplicate: impl Fn(u16) -> ModelValidationError,
    non_dense: ModelValidationError,
) -> Result<(), ModelValidationError> {
    let values: Vec<_> = values.into_iter().collect();
    let mut seen = BTreeSet::new();
    for value in &values {
        if !seen.insert(*value) {
            return Err(duplicate(*value));
        }
    }
    if values
        .iter()
        .copied()
        .ne((0..values.len()).map(|v| v as u16))
    {
        return Err(non_dense);
    }
    Ok(())
}

fn encode_value_space_content(
    kind: ValueSpaceKind,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ModelValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::ValueSpaceContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_u16(match kind {
        ValueSpaceKind::Bool => 1,
    })?;
    Ok(writer.into_bytes())
}

fn encode_morphism_content(
    staged: &StagedMorphism,
    domain: &StableValueSpaceExpr,
    codomain: &StableValueSpaceExpr,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ModelValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::MorphismContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    encode_stable_value_space(domain, &mut writer)?;
    encode_stable_value_space(codomain, &mut writer)?;
    writer.write_u16(staged.totality as u16 + 1)?;
    writer.write_u16(staged.effects as u16 + 1)?;
    writer.write_u16(staged.computability as u16 + 1)?;
    writer.write_u16(staged.semantic_disposition as u16 + 1)?;
    Ok(writer.into_bytes())
}

fn encode_model_content(
    theory: crate::identity::StableDeclarationKey,
    sort_map: &StableSortMap,
    operation_map: &StableOperationMap,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ModelValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::AlgebraicModelContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(theory.0)?;
    writer.write_len(sort_map.len())?;
    for (_, sort, _, value) in sort_map {
        writer.write_digest(sort.0)?;
        writer.write_digest(value.0)?;
    }
    writer.write_len(operation_map.len())?;
    for (_, operation, _, morphism) in operation_map {
        writer.write_digest(operation.0)?;
        writer.write_digest(morphism.0)?;
    }
    Ok(writer.into_bytes())
}

fn stable_expr(
    expression: &StagedConcreteValueSpaceExpr,
    key: &impl Fn(
        ValueSpaceOrdinal,
    ) -> Result<crate::identity::StableDeclarationKey, ModelValidationError>,
) -> Result<StableValueSpaceExpr, ModelValidationError> {
    Ok(match expression {
        StagedConcreteValueSpaceExpr::Concrete(ordinal) => {
            StableValueSpaceExpr::Concrete(key(*ordinal)?)
        }
        StagedConcreteValueSpaceExpr::Product { left, right } => StableValueSpaceExpr::Product {
            left: Box::new(stable_expr(left, key)?),
            right: Box::new(stable_expr(right, key)?),
        },
        StagedConcreteValueSpaceExpr::Unit => StableValueSpaceExpr::Unit,
    })
}

fn concrete_expr(
    expression: &StagedConcreteValueSpaceExpr,
    id: &impl Fn(ValueSpaceOrdinal) -> Result<ValueSpaceId, ModelValidationError>,
) -> Result<ConcreteValueSpaceExpr, ModelValidationError> {
    Ok(match expression {
        StagedConcreteValueSpaceExpr::Concrete(ordinal) => {
            ConcreteValueSpaceExpr::Concrete(id(*ordinal)?)
        }
        StagedConcreteValueSpaceExpr::Product { left, right } => ConcreteValueSpaceExpr::Product {
            left: Box::new(concrete_expr(left, id)?),
            right: Box::new(concrete_expr(right, id)?),
        },
        StagedConcreteValueSpaceExpr::Unit => ConcreteValueSpaceExpr::Unit,
    })
}

pub(crate) fn encode_stable_value_space(
    expression: &StableValueSpaceExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        StableValueSpaceExpr::Concrete(key) => {
            writer.write_u16(1)?;
            writer.write_digest(key.0)
        }
        StableValueSpaceExpr::Product { left, right } => {
            writer.write_u16(2)?;
            encode_stable_value_space(left, writer)?;
            encode_stable_value_space(right, writer)
        }
        StableValueSpaceExpr::Unit => writer.write_u16(3),
    }
}

fn encode_instantiated_term(
    term: &InstantiatedTermExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match term {
        InstantiatedTermExpr::BoundVariable(index) => {
            writer.write_u16(1)?;
            writer.write_u32(index.0)
        }
        InstantiatedTermExpr::ApplyMorphism {
            morphism,
            arguments,
        } => {
            writer.write_u16(2)?;
            writer.write_digest(morphism.0)?;
            writer.write_len(arguments.len())?;
            for argument in arguments {
                encode_instantiated_term(argument, writer)?;
            }
            Ok(())
        }
    }
}

pub(crate) fn encode_instantiated_proposition(
    proposition: &InstantiatedPropositionExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match proposition {
        InstantiatedPropositionExpr::True => writer.write_u16(1),
        InstantiatedPropositionExpr::False => writer.write_u16(2),
        InstantiatedPropositionExpr::Equal { left, right } => {
            writer.write_u16(3)?;
            encode_instantiated_term(left, writer)?;
            encode_instantiated_term(right, writer)
        }
        InstantiatedPropositionExpr::And { left, right }
        | InstantiatedPropositionExpr::Or { left, right }
        | InstantiatedPropositionExpr::Iff { left, right } => {
            writer.write_u16(match proposition {
                InstantiatedPropositionExpr::And { .. } => 4,
                InstantiatedPropositionExpr::Or { .. } => 5,
                _ => 7,
            })?;
            encode_instantiated_proposition(left, writer)?;
            encode_instantiated_proposition(right, writer)
        }
        InstantiatedPropositionExpr::Implies {
            premise,
            conclusion,
        } => {
            writer.write_u16(6)?;
            encode_instantiated_proposition(premise, writer)?;
            encode_instantiated_proposition(conclusion, writer)
        }
        InstantiatedPropositionExpr::ForAll { variables, body }
        | InstantiatedPropositionExpr::Exists { variables, body } => {
            writer.write_u16(
                if matches!(proposition, InstantiatedPropositionExpr::ForAll { .. }) {
                    8
                } else {
                    9
                },
            )?;
            writer.write_len(variables.len())?;
            for variable in variables {
                encode_stable_value_space(&variable.value_space, writer)?;
            }
            encode_instantiated_proposition(body, writer)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{
        IdentityLimits, SourceArtifactIdentity, StableSourceArtifactKey, StructuredName,
        source_artifact_key,
    };
    use crate::theory::*;
    use crate::theory_validation::build_theory_bundles;

    fn source(byte: u8) -> StableSourceArtifactKey {
        source_artifact_key(
            &SourceArtifactIdentity {
                ecosystem: "fixture".into(),
                package_name: "mg3".into(),
                package_version: "1".into(),
                module_name: StructuredName::from_strings(["Fixture"]),
                source_content_hash: crate::StableDigest([byte; 32]),
                producer_version: "mg3".into(),
                environment_fingerprint: crate::StableDigest([1; 32]),
            },
            IdentityLimits::default(),
        )
        .unwrap()
        .identity
    }

    fn theory() -> AlgebraicTheoryBundle {
        build_theory_bundles(
            &[StagedAlgebraicTheory {
                source_artifact: source(1),
                qualified_name: StructuredName::from_strings(["Semigroup"]),
                display_name: None,
                universe_parameters: vec![StagedUniverseParameter {
                    ordinal: UniverseParameterOrdinal(0),
                    display_name: None,
                    mode: UniverseBinderMode::Implicit,
                }]
                .into_boxed_slice(),
                sorts: vec![StagedTheorySort {
                    ordinal: TheorySortOrdinal(0),
                    display_name: None,
                    universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
                }]
                .into_boxed_slice(),
                operations: vec![StagedOperationSymbol {
                    ordinal: OperationOrdinal(0),
                    display_name: None,
                    algebraic_arity: 2,
                    arguments: vec![
                        StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                        StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                    ]
                    .into_boxed_slice(),
                    result: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                    source_application: SourceApplicationConvention::Curried,
                }]
                .into_boxed_slice(),
                propositions: vec![StagedProposition {
                    ordinal: PropositionOrdinal(0),
                    expression: StagedPropositionExpr::ForAll {
                        variables: vec![
                            StagedPropositionTermParameter {
                                display_name: None,
                                value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0))
                            };
                            3
                        ]
                        .into_boxed_slice(),
                        body: Box::new(StagedPropositionExpr::True),
                    },
                }]
                .into_boxed_slice(),
                laws: vec![StagedLaw {
                    ordinal: LawOrdinal(0),
                    display_name: None,
                    proposition: PropositionOrdinal(0),
                }]
                .into_boxed_slice(),
            }],
            IdentityLimits::default(),
        )
        .unwrap()
        .into_vec()
        .remove(0)
    }

    fn core(theory: &AlgebraicTheoryBundle) -> StagedConcreteModelCore {
        StagedConcreteModelCore {
            value_spaces: vec![StagedValueSpace {
                ordinal: ValueSpaceOrdinal(0),
                source_artifact: source(2),
                qualified_name: StructuredName::from_strings(["Loom", "Bool"]),
                display_name: None,
                kind: ValueSpaceKind::Bool,
            }]
            .into_boxed_slice(),
            morphisms: vec![StagedMorphism {
                ordinal: MorphismOrdinal(0),
                source_artifact: source(3),
                qualified_name: StructuredName::from_strings(["BoolAnd"]),
                display_name: None,
                domain: StagedConcreteValueSpaceExpr::Product {
                    left: Box::new(StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0))),
                    right: Box::new(StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0))),
                },
                codomain: StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0)),
                totality: TotalityContract::Total,
                effects: EffectSignature::Pure,
                computability: ComputabilityDisposition::Executable,
                semantic_disposition: MorphismSemanticDisposition::Concrete,
            }]
            .into_boxed_slice(),
            model: StagedAlgebraicModel {
                source_artifact: source(4),
                qualified_name: StructuredName::from_strings(["BoolAndSemigroup"]),
                display_name: None,
                theory: theory.theory.declaration_key,
                sort_interpretations: vec![StagedSortInterpretation {
                    sort_ordinal: 0,
                    value_space: ValueSpaceOrdinal(0),
                }]
                .into_boxed_slice(),
                operation_interpretations: vec![StagedOperationInterpretation {
                    operation_ordinal: 0,
                    morphism: MorphismOrdinal(0),
                }]
                .into_boxed_slice(),
            },
        }
    }

    #[test]
    fn concrete_model_substitution_is_total_and_signature_checked() {
        let theory = theory();
        let prepared = prepare_concrete_model_core(
            &core(&theory),
            std::slice::from_ref(&theory),
            IdentityLimits::default(),
        )
        .unwrap();
        assert_eq!(prepared.value_spaces.len(), 1);
        assert_eq!(prepared.morphisms.len(), 1);
        assert_eq!(prepared.model.sort_interpretations.len(), 1);
        assert_eq!(prepared.model.operation_interpretations.len(), 1);
        assert_eq!(prepared.instantiated_propositions.len(), 1);
    }

    #[test]
    fn missing_mapping_and_signature_mismatch_fail_closed() {
        let theory = theory();
        let mut missing = core(&theory);
        missing.model.sort_interpretations = Box::new([]);
        assert!(matches!(
            prepare_concrete_model_core(
                &missing,
                std::slice::from_ref(&theory),
                IdentityLimits::default()
            ),
            Err(ModelValidationError::MissingSortInterpretation(0))
        ));
        let mut mismatch = core(&theory);
        mismatch.morphisms[0].domain = StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0));
        assert!(matches!(
            prepare_concrete_model_core(
                &mismatch,
                std::slice::from_ref(&theory),
                IdentityLimits::default()
            ),
            Err(ModelValidationError::MorphismDomainMismatch { .. })
        ));
    }
}
