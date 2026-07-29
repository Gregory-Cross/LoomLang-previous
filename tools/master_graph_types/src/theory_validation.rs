//! Canonicalization, type checking, and independent validation for atomic theories.
//!
//! Traceability: impl:SEM-THEORY-001, impl:SEM-OPERATION-ARITY-001,
//! impl:SEM-PROPOSITION-CLOSED-001, impl:SEM-PROPOSITION-DEPENDENCY-001,
//! impl:SEM-ALPHA-EQUIVALENCE-001, impl:SEM-OWNED-DECLARATION-BUNDLE-001.
//! The independent rebuild path is impl:SEM-MASTERGRAPH-THEORY-BUNDLE-VALIDATOR.

use crate::canonical::{
    CanonicalDomain, CanonicalEncodingError, CanonicalReader, CanonicalWriter, Sha256V1,
    StableDigestAlgorithm, StableNormalizationContractId,
};
use crate::identity::{
    DeclarationIdentityInput, IdentityLimits, SemanticContent, SemanticDeclarationDomain,
    StableDeclarationKey, StableIdentityError, StableSemanticContentFingerprint, StructuredName,
    StructuredNameSegment, content_fingerprint, declaration_key,
};
use crate::theory::*;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub(crate) enum TheoryChildDomain {
    UniverseParameter = 1,
    Sort = 2,
    Operation = 3,
    Proposition = 4,
    Law = 5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TheoryValidationError {
    Encoding(CanonicalEncodingError),
    Identity(StableIdentityError),
    DuplicateUniverseOrdinal(UniverseParameterOrdinal),
    NonDenseUniverseOrdinals,
    DuplicateSortOrdinal(TheorySortOrdinal),
    NonDenseSortOrdinals,
    DuplicateOperationOrdinal(OperationOrdinal),
    NonDenseOperationOrdinals,
    DuplicatePropositionOrdinal(PropositionOrdinal),
    NonDensePropositionOrdinals,
    DuplicateLawOrdinal(LawOrdinal),
    NonDenseLawOrdinals,
    UnknownUniverseParameter(UniverseParameterOrdinal),
    UnknownTheorySort(TheorySortOrdinal),
    UnknownOperation(OperationOrdinal),
    UnknownProposition(PropositionOrdinal),
    OperationDeclaredArityMismatch {
        operation: OperationOrdinal,
        declared: u16,
        signature: usize,
    },
    TermOperationArityMismatch {
        operation: OperationOrdinal,
        expected: usize,
        actual: usize,
    },
    TermOperationArgumentSortMismatch {
        operation: OperationOrdinal,
        argument_index: usize,
        expected: StagedTheoryValueSpaceExpr,
        actual: StagedTheoryValueSpaceExpr,
    },
    EqualityOperandSortMismatch {
        left: StagedTheoryValueSpaceExpr,
        right: StagedTheoryValueSpaceExpr,
    },
    UnboundVariable {
        index: BoundVariableIndex,
        binder_depth: usize,
    },
    BinderDepthOverflow,
    ExpressionDepthExceeded {
        maximum: u32,
    },
    DuplicateTheoryIdentity(StableDeclarationKey),
    StableHashCollision,
    LocalIdentityOverflow,
    StoredBundleMismatch,
    TypedEdgeMismatch,
    InvalidArtifactTag {
        domain: &'static str,
        tag: u64,
    },
}

impl fmt::Display for TheoryValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for TheoryValidationError {}

impl From<CanonicalEncodingError> for TheoryValidationError {
    fn from(value: CanonicalEncodingError) -> Self {
        Self::Encoding(value)
    }
}

impl From<StableIdentityError> for TheoryValidationError {
    fn from(value: StableIdentityError) -> Self {
        Self::Identity(value)
    }
}

#[derive(Clone)]
struct PreparedTheory {
    staged: StagedAlgebraicTheory,
    declaration_key: StableDeclarationKey,
    content_fingerprint: StableSemanticContentFingerprint,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Copy, Default)]
struct ArenaOffsets {
    universe_parameters: u32,
    sorts: u32,
    operations: u32,
    propositions: u32,
    laws: u32,
}

pub(crate) fn build_theory_bundles(
    staged: &[StagedAlgebraicTheory],
    limits: IdentityLimits,
) -> Result<Box<[AlgebraicTheoryBundle]>, TheoryValidationError> {
    let mut prepared = staged
        .iter()
        .map(|theory| prepare_theory(theory, limits))
        .collect::<Result<Vec<_>, _>>()?;
    prepared.sort_unstable_by(|left, right| {
        (left.declaration_key, &left.canonical_bytes)
            .cmp(&(right.declaration_key, &right.canonical_bytes))
    });
    for pair in prepared.windows(2) {
        if pair[0].declaration_key == pair[1].declaration_key {
            if pair[0].canonical_bytes != pair[1].canonical_bytes {
                return Err(TheoryValidationError::StableHashCollision);
            }
            return Err(TheoryValidationError::DuplicateTheoryIdentity(
                pair[0].declaration_key,
            ));
        }
    }
    let mut offsets = ArenaOffsets::default();
    let mut output = Vec::with_capacity(prepared.len());
    for (theory_index, prepared) in prepared.into_iter().enumerate() {
        let theory_id = AlgebraicTheoryId(
            u32::try_from(theory_index)
                .map_err(|_| TheoryValidationError::LocalIdentityOverflow)?,
        );
        let bundle = materialize(prepared, theory_id, offsets, limits)?;
        offsets.universe_parameters = checked_advance(
            offsets.universe_parameters,
            bundle.universe_parameters.len(),
        )?;
        offsets.sorts = checked_advance(offsets.sorts, bundle.sorts.len())?;
        offsets.operations = checked_advance(offsets.operations, bundle.operations.len())?;
        offsets.propositions = checked_advance(offsets.propositions, bundle.propositions.len())?;
        offsets.laws = checked_advance(offsets.laws, bundle.laws.len())?;
        output.push(bundle);
    }
    Ok(output.into_boxed_slice())
}

fn checked_advance(value: u32, count: usize) -> Result<u32, TheoryValidationError> {
    value
        .checked_add(
            u32::try_from(count).map_err(|_| TheoryValidationError::LocalIdentityOverflow)?,
        )
        .ok_or(TheoryValidationError::LocalIdentityOverflow)
}

fn prepare_theory(
    staged: &StagedAlgebraicTheory,
    limits: IdentityLimits,
) -> Result<PreparedTheory, TheoryValidationError> {
    let mut staged = staged.clone();
    sort_and_validate_ordinals(&mut staged)?;
    validate_staged_theory(&staged, limits)?;
    let canonical_bytes = encode_theory_semantics(&staged, limits)?.into_boxed_slice();
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1201,
            payload: canonical_bytes.clone(),
        },
        limits,
    )?;
    let key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::AlgebraicTheory,
            source_artifact: staged.source_artifact,
            qualified_name: staged.qualified_name.clone(),
            content_fingerprint: content.identity,
        },
        limits,
    )?;
    Ok(PreparedTheory {
        staged,
        declaration_key: key.identity,
        content_fingerprint: content.identity,
        canonical_bytes,
    })
}

fn sort_and_validate_ordinals(
    theory: &mut StagedAlgebraicTheory,
) -> Result<(), TheoryValidationError> {
    theory
        .universe_parameters
        .sort_unstable_by_key(|item| item.ordinal);
    validate_dense(
        theory.universe_parameters.iter().map(|item| item.ordinal.0),
        |ordinal| {
            TheoryValidationError::DuplicateUniverseOrdinal(UniverseParameterOrdinal(ordinal))
        },
        TheoryValidationError::NonDenseUniverseOrdinals,
    )?;
    theory.sorts.sort_unstable_by_key(|item| item.ordinal);
    validate_dense(
        theory.sorts.iter().map(|item| item.ordinal.0),
        |ordinal| TheoryValidationError::DuplicateSortOrdinal(TheorySortOrdinal(ordinal)),
        TheoryValidationError::NonDenseSortOrdinals,
    )?;
    theory.operations.sort_unstable_by_key(|item| item.ordinal);
    validate_dense(
        theory.operations.iter().map(|item| item.ordinal.0),
        |ordinal| TheoryValidationError::DuplicateOperationOrdinal(OperationOrdinal(ordinal)),
        TheoryValidationError::NonDenseOperationOrdinals,
    )?;
    theory
        .propositions
        .sort_unstable_by_key(|item| item.ordinal);
    validate_dense(
        theory.propositions.iter().map(|item| item.ordinal.0),
        |ordinal| TheoryValidationError::DuplicatePropositionOrdinal(PropositionOrdinal(ordinal)),
        TheoryValidationError::NonDensePropositionOrdinals,
    )?;
    theory.laws.sort_unstable_by_key(|item| item.ordinal);
    validate_dense(
        theory.laws.iter().map(|item| item.ordinal.0),
        |ordinal| TheoryValidationError::DuplicateLawOrdinal(LawOrdinal(ordinal)),
        TheoryValidationError::NonDenseLawOrdinals,
    )
}

fn validate_dense(
    ordinals: impl IntoIterator<Item = u16>,
    duplicate: impl Fn(u16) -> TheoryValidationError,
    non_dense: TheoryValidationError,
) -> Result<(), TheoryValidationError> {
    let values: Vec<_> = ordinals.into_iter().collect();
    let mut seen = BTreeSet::new();
    for ordinal in &values {
        if !seen.insert(*ordinal) {
            return Err(duplicate(*ordinal));
        }
    }
    if values
        .iter()
        .copied()
        .ne((0..values.len()).map(|value| value as u16))
    {
        return Err(non_dense);
    }
    Ok(())
}

fn validate_staged_theory(
    theory: &StagedAlgebraicTheory,
    limits: IdentityLimits,
) -> Result<(), TheoryValidationError> {
    for sort in &theory.sorts {
        validate_universe(&sort.universe, theory.universe_parameters.len(), limits, 0)?;
    }
    for operation in &theory.operations {
        if usize::from(operation.algebraic_arity) != operation.arguments.len() {
            return Err(TheoryValidationError::OperationDeclaredArityMismatch {
                operation: operation.ordinal,
                declared: operation.algebraic_arity,
                signature: operation.arguments.len(),
            });
        }
        for value_space in operation.arguments.iter().chain([&operation.result]) {
            validate_value_space(value_space, theory.sorts.len())?;
        }
    }
    let operations: BTreeMap<_, _> = theory
        .operations
        .iter()
        .map(|operation| (operation.ordinal, operation))
        .collect();
    for proposition in &theory.propositions {
        validate_proposition(
            &proposition.expression,
            &operations,
            theory.sorts.len(),
            &[],
            limits,
            0,
        )?;
    }
    for law in &theory.laws {
        if usize::from(law.proposition.0) >= theory.propositions.len() {
            return Err(TheoryValidationError::UnknownProposition(law.proposition));
        }
    }
    Ok(())
}

fn validate_universe(
    expression: &StagedUniverseExpr,
    parameter_count: usize,
    limits: IdentityLimits,
    depth: u32,
) -> Result<(), TheoryValidationError> {
    if depth > limits.maximum_expression_depth {
        return Err(TheoryValidationError::ExpressionDepthExceeded {
            maximum: limits.maximum_expression_depth,
        });
    }
    let next = depth
        .checked_add(1)
        .ok_or(TheoryValidationError::ExpressionDepthExceeded {
            maximum: limits.maximum_expression_depth,
        })?;
    match expression {
        StagedUniverseExpr::Zero => Ok(()),
        StagedUniverseExpr::Parameter(ordinal) => {
            if usize::from(ordinal.0) < parameter_count {
                Ok(())
            } else {
                Err(TheoryValidationError::UnknownUniverseParameter(*ordinal))
            }
        }
        StagedUniverseExpr::Successor(inner) => {
            validate_universe(inner, parameter_count, limits, next)
        }
        StagedUniverseExpr::Max { left, right }
        | StagedUniverseExpr::IMax {
            domain: left,
            codomain: right,
        } => {
            validate_universe(left, parameter_count, limits, next)?;
            validate_universe(right, parameter_count, limits, next)
        }
    }
}

fn validate_value_space(
    expression: &StagedTheoryValueSpaceExpr,
    sort_count: usize,
) -> Result<(), TheoryValidationError> {
    match expression {
        StagedTheoryValueSpaceExpr::Sort(ordinal) if usize::from(ordinal.0) >= sort_count => {
            Err(TheoryValidationError::UnknownTheorySort(*ordinal))
        }
        _ => Ok(()),
    }
}

fn validate_proposition(
    expression: &StagedPropositionExpr,
    operations: &BTreeMap<OperationOrdinal, &StagedOperationSymbol>,
    sort_count: usize,
    binders: &[StagedTheoryValueSpaceExpr],
    limits: IdentityLimits,
    depth: u32,
) -> Result<(), TheoryValidationError> {
    if depth > limits.maximum_expression_depth {
        return Err(TheoryValidationError::ExpressionDepthExceeded {
            maximum: limits.maximum_expression_depth,
        });
    }
    let next = depth
        .checked_add(1)
        .ok_or(TheoryValidationError::BinderDepthOverflow)?;
    match expression {
        StagedPropositionExpr::True | StagedPropositionExpr::False => Ok(()),
        StagedPropositionExpr::Equal { left, right } => {
            let left = validate_term(left, operations, binders, limits, next)?;
            let right = validate_term(right, operations, binders, limits, next)?;
            if left == right {
                Ok(())
            } else {
                Err(TheoryValidationError::EqualityOperandSortMismatch { left, right })
            }
        }
        StagedPropositionExpr::And { left, right }
        | StagedPropositionExpr::Or { left, right }
        | StagedPropositionExpr::Iff { left, right } => {
            validate_proposition(left, operations, sort_count, binders, limits, next)?;
            validate_proposition(right, operations, sort_count, binders, limits, next)
        }
        StagedPropositionExpr::Implies {
            premise,
            conclusion,
        } => {
            validate_proposition(premise, operations, sort_count, binders, limits, next)?;
            validate_proposition(conclusion, operations, sort_count, binders, limits, next)
        }
        StagedPropositionExpr::ForAll { variables, body }
        | StagedPropositionExpr::Exists { variables, body } => {
            binders
                .len()
                .checked_add(variables.len())
                .ok_or(TheoryValidationError::BinderDepthOverflow)?;
            let mut nested = binders.to_vec();
            for variable in variables {
                validate_value_space(&variable.value_space, sort_count)?;
                nested.push(variable.value_space.clone());
            }
            validate_proposition(body, operations, sort_count, &nested, limits, next)
        }
    }
}

fn validate_term(
    term: &StagedTermExpr,
    operations: &BTreeMap<OperationOrdinal, &StagedOperationSymbol>,
    binders: &[StagedTheoryValueSpaceExpr],
    limits: IdentityLimits,
    depth: u32,
) -> Result<StagedTheoryValueSpaceExpr, TheoryValidationError> {
    if depth > limits.maximum_expression_depth {
        return Err(TheoryValidationError::ExpressionDepthExceeded {
            maximum: limits.maximum_expression_depth,
        });
    }
    match term {
        StagedTermExpr::BoundVariable(index) => {
            let index =
                usize::try_from(index.0).map_err(|_| TheoryValidationError::UnboundVariable {
                    index: *index,
                    binder_depth: binders.len(),
                })?;
            binders
                .get(binders.len().wrapping_sub(1).wrapping_sub(index))
                .cloned()
                .ok_or(TheoryValidationError::UnboundVariable {
                    index: BoundVariableIndex(index as u32),
                    binder_depth: binders.len(),
                })
        }
        StagedTermExpr::ApplyOperation {
            operation,
            arguments,
        } => {
            let operation_record = operations
                .get(operation)
                .ok_or(TheoryValidationError::UnknownOperation(*operation))?;
            if arguments.len() != operation_record.arguments.len() {
                return Err(TheoryValidationError::TermOperationArityMismatch {
                    operation: *operation,
                    expected: operation_record.arguments.len(),
                    actual: arguments.len(),
                });
            }
            let next =
                depth
                    .checked_add(1)
                    .ok_or(TheoryValidationError::ExpressionDepthExceeded {
                        maximum: limits.maximum_expression_depth,
                    })?;
            for (argument_index, (argument, expected)) in arguments
                .iter()
                .zip(operation_record.arguments.iter())
                .enumerate()
            {
                let actual = validate_term(argument, operations, binders, limits, next)?;
                if actual != *expected {
                    return Err(TheoryValidationError::TermOperationArgumentSortMismatch {
                        operation: *operation,
                        argument_index,
                        expected: expected.clone(),
                        actual,
                    });
                }
            }
            Ok(operation_record.result.clone())
        }
    }
}

fn encode_theory_semantics(
    theory: &StagedAlgebraicTheory,
    limits: IdentityLimits,
) -> Result<Vec<u8>, TheoryValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::AlgebraicTheoryBundle,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_len(theory.universe_parameters.len())?;
    for parameter in &theory.universe_parameters {
        writer.write_u16(parameter.ordinal.0)?;
        writer.write_u16(parameter.mode as u16)?;
    }
    writer.write_len(theory.sorts.len())?;
    for sort in &theory.sorts {
        writer.write_u16(sort.ordinal.0)?;
        encode_universe(&sort.universe, &mut writer)?;
    }
    writer.write_len(theory.operations.len())?;
    for operation in &theory.operations {
        writer.write_u16(operation.ordinal.0)?;
        writer.write_u16(operation.algebraic_arity)?;
        writer.write_len(operation.arguments.len())?;
        for argument in &operation.arguments {
            encode_value_space(argument, &mut writer)?;
        }
        encode_value_space(&operation.result, &mut writer)?;
        writer.write_u16(operation.source_application as u16)?;
    }
    writer.write_len(theory.propositions.len())?;
    for proposition in &theory.propositions {
        writer.write_u16(proposition.ordinal.0)?;
        encode_proposition(&proposition.expression, &mut writer)?;
    }
    writer.write_len(theory.laws.len())?;
    for law in &theory.laws {
        writer.write_u16(law.ordinal.0)?;
        writer.write_u16(law.proposition.0)?;
        writer.write_u16(1)?;
    }
    Ok(writer.into_bytes())
}

fn encode_universe(
    expression: &StagedUniverseExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        StagedUniverseExpr::Zero => writer.write_u16(1),
        StagedUniverseExpr::Parameter(ordinal) => {
            writer.write_u16(2)?;
            writer.write_u16(ordinal.0)
        }
        StagedUniverseExpr::Successor(inner) => {
            writer.write_u16(3)?;
            encode_universe(inner, writer)
        }
        StagedUniverseExpr::Max { left, right } => {
            writer.write_u16(4)?;
            encode_universe(left, writer)?;
            encode_universe(right, writer)
        }
        StagedUniverseExpr::IMax { domain, codomain } => {
            writer.write_u16(5)?;
            encode_universe(domain, writer)?;
            encode_universe(codomain, writer)
        }
    }
}

fn encode_value_space(
    expression: &StagedTheoryValueSpaceExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        StagedTheoryValueSpaceExpr::Sort(ordinal) => {
            writer.write_u16(1)?;
            writer.write_u16(ordinal.0)
        }
        StagedTheoryValueSpaceExpr::Unit => writer.write_u16(2),
    }
}

fn encode_term(
    term: &StagedTermExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match term {
        StagedTermExpr::BoundVariable(index) => {
            writer.write_u16(1)?;
            writer.write_u32(index.0)
        }
        StagedTermExpr::ApplyOperation {
            operation,
            arguments,
        } => {
            writer.write_u16(2)?;
            writer.write_u16(operation.0)?;
            writer.write_len(arguments.len())?;
            for argument in arguments {
                encode_term(argument, writer)?;
            }
            Ok(())
        }
    }
}

fn encode_proposition(
    expression: &StagedPropositionExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        StagedPropositionExpr::True => writer.write_u16(1),
        StagedPropositionExpr::False => writer.write_u16(2),
        StagedPropositionExpr::Equal { left, right } => {
            writer.write_u16(3)?;
            encode_term(left, writer)?;
            encode_term(right, writer)
        }
        StagedPropositionExpr::And { left, right } => {
            writer.write_u16(4)?;
            encode_proposition(left, writer)?;
            encode_proposition(right, writer)
        }
        StagedPropositionExpr::Or { left, right } => {
            writer.write_u16(5)?;
            encode_proposition(left, writer)?;
            encode_proposition(right, writer)
        }
        StagedPropositionExpr::Implies {
            premise,
            conclusion,
        } => {
            writer.write_u16(6)?;
            encode_proposition(premise, writer)?;
            encode_proposition(conclusion, writer)
        }
        StagedPropositionExpr::Iff { left, right } => {
            writer.write_u16(7)?;
            encode_proposition(left, writer)?;
            encode_proposition(right, writer)
        }
        StagedPropositionExpr::ForAll { variables, body }
        | StagedPropositionExpr::Exists { variables, body } => {
            writer.write_u16(
                if matches!(expression, StagedPropositionExpr::ForAll { .. }) {
                    8
                } else {
                    9
                },
            )?;
            writer.write_len(variables.len())?;
            for variable in variables {
                encode_value_space(&variable.value_space, writer)?;
            }
            encode_proposition(body, writer)
        }
    }
}

fn materialize(
    prepared: PreparedTheory,
    theory_id: AlgebraicTheoryId,
    offsets: ArenaOffsets,
    limits: IdentityLimits,
) -> Result<AlgebraicTheoryBundle, TheoryValidationError> {
    let staged = prepared.staged;
    let universe_id = |ordinal: UniverseParameterOrdinal| {
        UniverseParameterId(offsets.universe_parameters + u32::from(ordinal.0))
    };
    let sort_id = |ordinal: TheorySortOrdinal| TheorySortId(offsets.sorts + u32::from(ordinal.0));
    let operation_id =
        |ordinal: OperationOrdinal| OperationSymbolId(offsets.operations + u32::from(ordinal.0));
    let proposition_id =
        |ordinal: PropositionOrdinal| PropositionId(offsets.propositions + u32::from(ordinal.0));
    let law_id = |ordinal: LawOrdinal| LawId(offsets.laws + u32::from(ordinal.0));

    let universe_parameters = staged
        .universe_parameters
        .iter()
        .map(|parameter| {
            Ok(UniverseParameter {
                id: universe_id(parameter.ordinal),
                theory: theory_id,
                declaration_key: child_key(
                    prepared.declaration_key,
                    TheoryChildDomain::UniverseParameter,
                    parameter.ordinal.0,
                    limits,
                )?,
                ordinal: parameter.ordinal,
                display_name: parameter.display_name.clone(),
                mode: parameter.mode,
            })
        })
        .collect::<Result<Vec<_>, TheoryValidationError>>()?;
    let sorts = staged
        .sorts
        .iter()
        .map(|sort| {
            Ok(TheorySort {
                id: sort_id(sort.ordinal),
                theory: theory_id,
                declaration_key: child_key(
                    prepared.declaration_key,
                    TheoryChildDomain::Sort,
                    sort.ordinal.0,
                    limits,
                )?,
                ordinal: sort.ordinal,
                display_name: sort.display_name.clone(),
                universe: materialize_universe(&sort.universe, &universe_id),
            })
        })
        .collect::<Result<Vec<_>, TheoryValidationError>>()?;
    let operations = staged
        .operations
        .iter()
        .map(|operation| {
            let content_bytes = encode_operation_content(operation, limits)?;
            Ok(OperationSymbol {
                id: operation_id(operation.ordinal),
                theory: theory_id,
                declaration_key: child_key(
                    prepared.declaration_key,
                    TheoryChildDomain::Operation,
                    operation.ordinal.0,
                    limits,
                )?,
                content_fingerprint: StableSemanticContentFingerprint(
                    Sha256V1.digest(&content_bytes),
                ),
                ordinal: operation.ordinal,
                display_name: operation.display_name.clone(),
                algebraic_arity: operation.algebraic_arity,
                arguments: operation
                    .arguments
                    .iter()
                    .map(|value| materialize_value_space(value, &sort_id))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                result: materialize_value_space(&operation.result, &sort_id),
                source_application: operation.source_application,
            })
        })
        .collect::<Result<Vec<_>, TheoryValidationError>>()?;
    let propositions = staged
        .propositions
        .iter()
        .map(|proposition| {
            let bytes = encode_proposition_content(proposition, limits)?;
            Ok(Proposition {
                id: proposition_id(proposition.ordinal),
                theory: theory_id,
                declaration_key: child_key(
                    prepared.declaration_key,
                    TheoryChildDomain::Proposition,
                    proposition.ordinal.0,
                    limits,
                )?,
                content_fingerprint: StableSemanticContentFingerprint(Sha256V1.digest(&bytes)),
                ordinal: proposition.ordinal,
                expression: materialize_proposition(
                    &proposition.expression,
                    &sort_id,
                    &operation_id,
                ),
            })
        })
        .collect::<Result<Vec<_>, TheoryValidationError>>()?;
    let laws = staged
        .laws
        .iter()
        .map(|law| {
            let bytes = encode_law_content(law, limits)?;
            Ok(Law {
                id: law_id(law.ordinal),
                theory: theory_id,
                declaration_key: child_key(
                    prepared.declaration_key,
                    TheoryChildDomain::Law,
                    law.ordinal.0,
                    limits,
                )?,
                content_fingerprint: StableSemanticContentFingerprint(Sha256V1.digest(&bytes)),
                ordinal: law.ordinal,
                display_name: law.display_name.clone(),
                proposition: proposition_id(law.proposition),
                evidence: LawEvidenceDisposition::DeferredToModelEvidence,
            })
        })
        .collect::<Result<Vec<_>, TheoryValidationError>>()?;
    let theory = AlgebraicTheory {
        id: theory_id,
        declaration_key: prepared.declaration_key,
        content_fingerprint: prepared.content_fingerprint,
        source_artifact: staged.source_artifact,
        qualified_name: staged.qualified_name,
        display_name: staged.display_name,
        universe_parameters: universe_parameters
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        sorts: sorts
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        operations: operations
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        propositions: propositions
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        laws: laws
            .iter()
            .map(|item| item.id)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    };
    Ok(AlgebraicTheoryBundle {
        theory,
        universe_parameters: universe_parameters.into_boxed_slice(),
        sorts: sorts.into_boxed_slice(),
        operations: operations.into_boxed_slice(),
        propositions: propositions.into_boxed_slice(),
        laws: laws.into_boxed_slice(),
        canonical_theory_bytes: prepared.canonical_bytes,
    })
}

pub(crate) fn child_key(
    theory: StableDeclarationKey,
    domain: TheoryChildDomain,
    ordinal: u16,
    limits: IdentityLimits,
) -> Result<StableDeclarationKey, TheoryValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::TheoryOwnedChild,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_digest(theory.0)?;
    writer.write_u16(domain as u16)?;
    writer.write_u16(ordinal)?;
    Ok(StableDeclarationKey(Sha256V1.digest(writer.as_bytes())))
}

fn encode_operation_content(
    operation: &StagedOperationSymbol,
    limits: IdentityLimits,
) -> Result<Vec<u8>, TheoryValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::OperationContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_u16(operation.ordinal.0)?;
    writer.write_u16(operation.algebraic_arity)?;
    writer.write_len(operation.arguments.len())?;
    for argument in &operation.arguments {
        encode_value_space(argument, &mut writer)?;
    }
    encode_value_space(&operation.result, &mut writer)?;
    writer.write_u16(operation.source_application as u16)?;
    Ok(writer.into_bytes())
}

fn encode_proposition_content(
    proposition: &StagedProposition,
    limits: IdentityLimits,
) -> Result<Vec<u8>, TheoryValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::Proposition,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_u16(proposition.ordinal.0)?;
    encode_proposition(&proposition.expression, &mut writer)?;
    Ok(writer.into_bytes())
}

fn encode_law_content(
    law: &StagedLaw,
    limits: IdentityLimits,
) -> Result<Vec<u8>, TheoryValidationError> {
    let mut writer = CanonicalWriter::semantic(
        CanonicalDomain::LawContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    writer.write_u16(law.ordinal.0)?;
    writer.write_u16(law.proposition.0)?;
    writer.write_u16(1)?;
    Ok(writer.into_bytes())
}

fn materialize_universe(
    expression: &StagedUniverseExpr,
    universe_id: &impl Fn(UniverseParameterOrdinal) -> UniverseParameterId,
) -> UniverseExpr {
    match expression {
        StagedUniverseExpr::Zero => UniverseExpr::Zero,
        StagedUniverseExpr::Parameter(ordinal) => UniverseExpr::Parameter(universe_id(*ordinal)),
        StagedUniverseExpr::Successor(inner) => {
            UniverseExpr::Successor(Box::new(materialize_universe(inner, universe_id)))
        }
        StagedUniverseExpr::Max { left, right } => UniverseExpr::Max {
            left: Box::new(materialize_universe(left, universe_id)),
            right: Box::new(materialize_universe(right, universe_id)),
        },
        StagedUniverseExpr::IMax { domain, codomain } => UniverseExpr::IMax {
            domain: Box::new(materialize_universe(domain, universe_id)),
            codomain: Box::new(materialize_universe(codomain, universe_id)),
        },
    }
}

fn materialize_value_space(
    expression: &StagedTheoryValueSpaceExpr,
    sort_id: &impl Fn(TheorySortOrdinal) -> TheorySortId,
) -> TheoryValueSpaceExpr {
    match expression {
        StagedTheoryValueSpaceExpr::Sort(ordinal) => TheoryValueSpaceExpr::Sort(sort_id(*ordinal)),
        StagedTheoryValueSpaceExpr::Unit => TheoryValueSpaceExpr::Unit,
    }
}

fn materialize_term(
    term: &StagedTermExpr,
    operation_id: &impl Fn(OperationOrdinal) -> OperationSymbolId,
) -> TermExpr {
    match term {
        StagedTermExpr::BoundVariable(index) => TermExpr::BoundVariable(*index),
        StagedTermExpr::ApplyOperation {
            operation,
            arguments,
        } => TermExpr::ApplyOperation {
            operation: operation_id(*operation),
            arguments: arguments
                .iter()
                .map(|argument| materialize_term(argument, operation_id))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        },
    }
}

fn materialize_proposition(
    expression: &StagedPropositionExpr,
    sort_id: &impl Fn(TheorySortOrdinal) -> TheorySortId,
    operation_id: &impl Fn(OperationOrdinal) -> OperationSymbolId,
) -> PropositionExpr {
    match expression {
        StagedPropositionExpr::True => PropositionExpr::True,
        StagedPropositionExpr::False => PropositionExpr::False,
        StagedPropositionExpr::Equal { left, right } => PropositionExpr::Equal {
            left: materialize_term(left, operation_id),
            right: materialize_term(right, operation_id),
        },
        StagedPropositionExpr::And { left, right } => PropositionExpr::And {
            left: Box::new(materialize_proposition(left, sort_id, operation_id)),
            right: Box::new(materialize_proposition(right, sort_id, operation_id)),
        },
        StagedPropositionExpr::Or { left, right } => PropositionExpr::Or {
            left: Box::new(materialize_proposition(left, sort_id, operation_id)),
            right: Box::new(materialize_proposition(right, sort_id, operation_id)),
        },
        StagedPropositionExpr::Implies {
            premise,
            conclusion,
        } => PropositionExpr::Implies {
            premise: Box::new(materialize_proposition(premise, sort_id, operation_id)),
            conclusion: Box::new(materialize_proposition(conclusion, sort_id, operation_id)),
        },
        StagedPropositionExpr::Iff { left, right } => PropositionExpr::Iff {
            left: Box::new(materialize_proposition(left, sort_id, operation_id)),
            right: Box::new(materialize_proposition(right, sort_id, operation_id)),
        },
        StagedPropositionExpr::ForAll { variables, body } => PropositionExpr::ForAll {
            variables: variables
                .iter()
                .map(|variable| PropositionTermParameter {
                    display_name: variable.display_name.clone(),
                    value_space: materialize_value_space(&variable.value_space, sort_id),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: Box::new(materialize_proposition(body, sort_id, operation_id)),
        },
        StagedPropositionExpr::Exists { variables, body } => PropositionExpr::Exists {
            variables: variables
                .iter()
                .map(|variable| PropositionTermParameter {
                    display_name: variable.display_name.clone(),
                    value_space: materialize_value_space(&variable.value_space, sort_id),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: Box::new(materialize_proposition(body, sort_id, operation_id)),
        },
    }
}

pub(crate) fn reconstruct_typed_edges(
    bundles: &[AlgebraicTheoryBundle],
) -> Result<TypedSemanticEdges, TheoryValidationError> {
    let mut edges = TypedSemanticEdges::default();
    let mut theory_has_sort = Vec::new();
    let mut theory_has_operation = Vec::new();
    let mut theory_has_law = Vec::new();
    let mut law_states = Vec::new();
    let mut direct = Vec::new();
    let mut closure = Vec::new();
    for bundle in bundles {
        theory_has_sort.extend(bundle.sorts.iter().map(|sort| (bundle.theory.id, sort.id)));
        theory_has_operation.extend(
            bundle
                .operations
                .iter()
                .map(|operation| (bundle.theory.id, operation.id)),
        );
        theory_has_law.extend(bundle.laws.iter().map(|law| (bundle.theory.id, law.id)));
        law_states.extend(bundle.laws.iter().map(|law| (law.id, law.proposition)));
        for proposition in &bundle.propositions {
            let mut dependencies = BTreeSet::new();
            collect_dependencies(&proposition.expression, &mut dependencies);
            let direct_dependencies: Box<[_]> = dependencies.iter().copied().collect();
            let mut closed = dependencies;
            closed.insert(SemanticDependency::Theory(bundle.theory.id));
            for dependency in direct_dependencies.iter() {
                if let SemanticDependency::Operation(operation_id) = dependency {
                    let operation = bundle
                        .operations
                        .iter()
                        .find(|operation| operation.id == *operation_id)
                        .ok_or(TheoryValidationError::StoredBundleMismatch)?;
                    for value_space in operation.arguments.iter().chain([&operation.result]) {
                        if let TheoryValueSpaceExpr::Sort(sort) = value_space {
                            closed.insert(SemanticDependency::TheorySort(*sort));
                        }
                    }
                }
            }
            direct.push((proposition.id, direct_dependencies));
            closure.push((proposition.id, closed.into_iter().collect()));
        }
    }
    edges.theory_has_sort = theory_has_sort.into_boxed_slice();
    edges.theory_has_operation = theory_has_operation.into_boxed_slice();
    edges.theory_has_law = theory_has_law.into_boxed_slice();
    edges.law_states_proposition = law_states.into_boxed_slice();
    edges.proposition_direct_dependencies = direct.into_boxed_slice();
    edges.proposition_dependency_closure = closure.into_boxed_slice();
    Ok(edges)
}

fn collect_dependencies(expression: &PropositionExpr, output: &mut BTreeSet<SemanticDependency>) {
    match expression {
        PropositionExpr::True | PropositionExpr::False => {}
        PropositionExpr::Equal { left, right } => {
            collect_term_dependencies(left, output);
            collect_term_dependencies(right, output);
        }
        PropositionExpr::And { left, right }
        | PropositionExpr::Or { left, right }
        | PropositionExpr::Iff { left, right } => {
            collect_dependencies(left, output);
            collect_dependencies(right, output);
        }
        PropositionExpr::Implies {
            premise,
            conclusion,
        } => {
            collect_dependencies(premise, output);
            collect_dependencies(conclusion, output);
        }
        PropositionExpr::ForAll { variables, body }
        | PropositionExpr::Exists { variables, body } => {
            for variable in variables {
                if let TheoryValueSpaceExpr::Sort(sort) = variable.value_space {
                    output.insert(SemanticDependency::TheorySort(sort));
                }
            }
            collect_dependencies(body, output);
        }
    }
}

fn collect_term_dependencies(term: &TermExpr, output: &mut BTreeSet<SemanticDependency>) {
    match term {
        TermExpr::BoundVariable(_) => {}
        TermExpr::ApplyOperation {
            operation,
            arguments,
        } => {
            output.insert(SemanticDependency::Operation(*operation));
            for argument in arguments {
                collect_term_dependencies(argument, output);
            }
        }
    }
}

pub(crate) fn staged_from_bundle(bundle: &AlgebraicTheoryBundle) -> StagedAlgebraicTheory {
    let universe_ordinal: BTreeMap<_, _> = bundle
        .universe_parameters
        .iter()
        .map(|item| (item.id, item.ordinal))
        .collect();
    let sort_ordinal: BTreeMap<_, _> = bundle
        .sorts
        .iter()
        .map(|item| (item.id, item.ordinal))
        .collect();
    let operation_ordinal: BTreeMap<_, _> = bundle
        .operations
        .iter()
        .map(|item| (item.id, item.ordinal))
        .collect();
    let proposition_ordinal: BTreeMap<_, _> = bundle
        .propositions
        .iter()
        .map(|item| (item.id, item.ordinal))
        .collect();
    StagedAlgebraicTheory {
        source_artifact: bundle.theory.source_artifact,
        qualified_name: bundle.theory.qualified_name.clone(),
        display_name: bundle.theory.display_name.clone(),
        universe_parameters: bundle
            .universe_parameters
            .iter()
            .map(|item| StagedUniverseParameter {
                ordinal: item.ordinal,
                display_name: item.display_name.clone(),
                mode: item.mode,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        sorts: bundle
            .sorts
            .iter()
            .map(|item| StagedTheorySort {
                ordinal: item.ordinal,
                display_name: item.display_name.clone(),
                universe: dematerialize_universe(&item.universe, &universe_ordinal),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        operations: bundle
            .operations
            .iter()
            .map(|item| StagedOperationSymbol {
                ordinal: item.ordinal,
                display_name: item.display_name.clone(),
                algebraic_arity: item.algebraic_arity,
                arguments: item
                    .arguments
                    .iter()
                    .map(|value| dematerialize_value_space(value, &sort_ordinal))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                result: dematerialize_value_space(&item.result, &sort_ordinal),
                source_application: item.source_application,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        propositions: bundle
            .propositions
            .iter()
            .map(|item| StagedProposition {
                ordinal: item.ordinal,
                expression: dematerialize_proposition(
                    &item.expression,
                    &sort_ordinal,
                    &operation_ordinal,
                ),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        laws: bundle
            .laws
            .iter()
            .map(|item| StagedLaw {
                ordinal: item.ordinal,
                display_name: item.display_name.clone(),
                proposition: proposition_ordinal[&item.proposition],
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    }
}

fn dematerialize_universe(
    expression: &UniverseExpr,
    ordinals: &BTreeMap<UniverseParameterId, UniverseParameterOrdinal>,
) -> StagedUniverseExpr {
    match expression {
        UniverseExpr::Zero => StagedUniverseExpr::Zero,
        UniverseExpr::Parameter(id) => StagedUniverseExpr::Parameter(ordinals[id]),
        UniverseExpr::Successor(inner) => {
            StagedUniverseExpr::Successor(Box::new(dematerialize_universe(inner, ordinals)))
        }
        UniverseExpr::Max { left, right } => StagedUniverseExpr::Max {
            left: Box::new(dematerialize_universe(left, ordinals)),
            right: Box::new(dematerialize_universe(right, ordinals)),
        },
        UniverseExpr::IMax { domain, codomain } => StagedUniverseExpr::IMax {
            domain: Box::new(dematerialize_universe(domain, ordinals)),
            codomain: Box::new(dematerialize_universe(codomain, ordinals)),
        },
    }
}

fn dematerialize_value_space(
    expression: &TheoryValueSpaceExpr,
    ordinals: &BTreeMap<TheorySortId, TheorySortOrdinal>,
) -> StagedTheoryValueSpaceExpr {
    match expression {
        TheoryValueSpaceExpr::Sort(id) => StagedTheoryValueSpaceExpr::Sort(ordinals[id]),
        TheoryValueSpaceExpr::Unit => StagedTheoryValueSpaceExpr::Unit,
    }
}

fn dematerialize_term(
    term: &TermExpr,
    operations: &BTreeMap<OperationSymbolId, OperationOrdinal>,
) -> StagedTermExpr {
    match term {
        TermExpr::BoundVariable(index) => StagedTermExpr::BoundVariable(*index),
        TermExpr::ApplyOperation {
            operation,
            arguments,
        } => StagedTermExpr::ApplyOperation {
            operation: operations[operation],
            arguments: arguments
                .iter()
                .map(|argument| dematerialize_term(argument, operations))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        },
    }
}

fn dematerialize_proposition(
    expression: &PropositionExpr,
    sorts: &BTreeMap<TheorySortId, TheorySortOrdinal>,
    operations: &BTreeMap<OperationSymbolId, OperationOrdinal>,
) -> StagedPropositionExpr {
    match expression {
        PropositionExpr::True => StagedPropositionExpr::True,
        PropositionExpr::False => StagedPropositionExpr::False,
        PropositionExpr::Equal { left, right } => StagedPropositionExpr::Equal {
            left: dematerialize_term(left, operations),
            right: dematerialize_term(right, operations),
        },
        PropositionExpr::And { left, right } => StagedPropositionExpr::And {
            left: Box::new(dematerialize_proposition(left, sorts, operations)),
            right: Box::new(dematerialize_proposition(right, sorts, operations)),
        },
        PropositionExpr::Or { left, right } => StagedPropositionExpr::Or {
            left: Box::new(dematerialize_proposition(left, sorts, operations)),
            right: Box::new(dematerialize_proposition(right, sorts, operations)),
        },
        PropositionExpr::Implies {
            premise,
            conclusion,
        } => StagedPropositionExpr::Implies {
            premise: Box::new(dematerialize_proposition(premise, sorts, operations)),
            conclusion: Box::new(dematerialize_proposition(conclusion, sorts, operations)),
        },
        PropositionExpr::Iff { left, right } => StagedPropositionExpr::Iff {
            left: Box::new(dematerialize_proposition(left, sorts, operations)),
            right: Box::new(dematerialize_proposition(right, sorts, operations)),
        },
        PropositionExpr::ForAll { variables, body } => StagedPropositionExpr::ForAll {
            variables: variables
                .iter()
                .map(|variable| StagedPropositionTermParameter {
                    display_name: variable.display_name.clone(),
                    value_space: dematerialize_value_space(&variable.value_space, sorts),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: Box::new(dematerialize_proposition(body, sorts, operations)),
        },
        PropositionExpr::Exists { variables, body } => StagedPropositionExpr::Exists {
            variables: variables
                .iter()
                .map(|variable| StagedPropositionTermParameter {
                    display_name: variable.display_name.clone(),
                    value_space: dematerialize_value_space(&variable.value_space, sorts),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: Box::new(dematerialize_proposition(body, sorts, operations)),
        },
    }
}

pub(crate) fn validate_theory_storage(
    bundles: &[AlgebraicTheoryBundle],
    stored_edges: &TypedSemanticEdges,
    limits: IdentityLimits,
) -> Result<(), TheoryValidationError> {
    let staged: Vec<_> = bundles.iter().map(staged_from_bundle).collect();
    let rebuilt = build_theory_bundles(&staged, limits)?;
    if rebuilt.as_ref() != bundles {
        return Err(TheoryValidationError::StoredBundleMismatch);
    }
    if reconstruct_typed_edges(&rebuilt)? != *stored_edges {
        return Err(TheoryValidationError::TypedEdgeMismatch);
    }
    Ok(())
}

pub(crate) fn encode_theory_artifact(
    staged: &StagedAlgebraicTheory,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_digest(staged.source_artifact.0)?;
    encode_structured_name(&staged.qualified_name, writer)?;
    encode_display_name(staged.display_name.as_deref(), writer)?;
    writer.write_len(staged.universe_parameters.len())?;
    for item in &staged.universe_parameters {
        writer.write_u16(item.ordinal.0)?;
        encode_display_name(item.display_name.as_deref(), writer)?;
        writer.write_u16(item.mode as u16)?;
    }
    writer.write_len(staged.sorts.len())?;
    for item in &staged.sorts {
        writer.write_u16(item.ordinal.0)?;
        encode_display_name(item.display_name.as_deref(), writer)?;
        encode_universe(&item.universe, writer)?;
    }
    writer.write_len(staged.operations.len())?;
    for item in &staged.operations {
        writer.write_u16(item.ordinal.0)?;
        encode_display_name(item.display_name.as_deref(), writer)?;
        writer.write_u16(item.algebraic_arity)?;
        writer.write_len(item.arguments.len())?;
        for argument in &item.arguments {
            encode_value_space(argument, writer)?;
        }
        encode_value_space(&item.result, writer)?;
        writer.write_u16(item.source_application as u16)?;
    }
    writer.write_len(staged.propositions.len())?;
    for item in &staged.propositions {
        writer.write_u16(item.ordinal.0)?;
        encode_proposition_artifact(&item.expression, writer)?;
    }
    writer.write_len(staged.laws.len())?;
    for item in &staged.laws {
        writer.write_u16(item.ordinal.0)?;
        encode_display_name(item.display_name.as_deref(), writer)?;
        writer.write_u16(item.proposition.0)?;
    }
    Ok(())
}

pub(crate) fn decode_theory_artifact(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedAlgebraicTheory, TheoryValidationError> {
    let source_artifact = crate::identity::StableSourceArtifactKey(reader.read_digest()?);
    let qualified_name = decode_structured_name(reader)?;
    let display_name = decode_display_name(reader)?;
    let universe_parameters = decode_sequence(reader, |reader| {
        let ordinal = UniverseParameterOrdinal(reader.read_u16()?);
        let display_name = decode_display_name(reader)?;
        let mode = match reader.read_u16()? {
            1 => UniverseBinderMode::Explicit,
            2 => UniverseBinderMode::Implicit,
            tag => {
                return Err(TheoryValidationError::InvalidArtifactTag {
                    domain: "universe binder mode",
                    tag: u64::from(tag),
                });
            }
        };
        Ok(StagedUniverseParameter {
            ordinal,
            display_name,
            mode,
        })
    })?;
    let sorts = decode_sequence(reader, |reader| {
        Ok(StagedTheorySort {
            ordinal: TheorySortOrdinal(reader.read_u16()?),
            display_name: decode_display_name(reader)?,
            universe: decode_universe(reader)?,
        })
    })?;
    let operations = decode_sequence(reader, |reader| {
        let ordinal = OperationOrdinal(reader.read_u16()?);
        let display_name = decode_display_name(reader)?;
        let algebraic_arity = reader.read_u16()?;
        let arguments = decode_sequence(reader, decode_value_space)?;
        let result = decode_value_space(reader)?;
        let source_application = match reader.read_u16()? {
            1 => SourceApplicationConvention::Curried,
            2 => SourceApplicationConvention::Tupled,
            tag => {
                return Err(TheoryValidationError::InvalidArtifactTag {
                    domain: "source application convention",
                    tag: u64::from(tag),
                });
            }
        };
        Ok(StagedOperationSymbol {
            ordinal,
            display_name,
            algebraic_arity,
            arguments,
            result,
            source_application,
        })
    })?;
    let propositions = decode_sequence(reader, |reader| {
        Ok(StagedProposition {
            ordinal: PropositionOrdinal(reader.read_u16()?),
            expression: decode_proposition_artifact(reader)?,
        })
    })?;
    let laws = decode_sequence(reader, |reader| {
        Ok(StagedLaw {
            ordinal: LawOrdinal(reader.read_u16()?),
            display_name: decode_display_name(reader)?,
            proposition: PropositionOrdinal(reader.read_u16()?),
        })
    })?;
    Ok(StagedAlgebraicTheory {
        source_artifact,
        qualified_name,
        display_name,
        universe_parameters,
        sorts,
        operations,
        propositions,
        laws,
    })
}

pub(crate) fn encode_typed_edges(
    edges: &TypedSemanticEdges,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    encode_pair_ids(&edges.theory_has_sort, writer, |id| id.0)?;
    encode_pair_ids(&edges.theory_has_operation, writer, |id| id.0)?;
    encode_pair_ids(&edges.theory_has_law, writer, |id| id.0)?;
    writer.write_len(edges.law_states_proposition.len())?;
    for (law, proposition) in &edges.law_states_proposition {
        writer.write_u32(law.0)?;
        writer.write_u32(proposition.0)?;
    }
    encode_dependency_index(&edges.proposition_direct_dependencies, writer)?;
    encode_dependency_index(&edges.proposition_dependency_closure, writer)
}

fn encode_pair_ids<T>(
    pairs: &[(AlgebraicTheoryId, T)],
    writer: &mut CanonicalWriter,
    id: impl Fn(T) -> u32,
) -> Result<(), CanonicalEncodingError>
where
    T: Copy,
{
    writer.write_len(pairs.len())?;
    for (theory, child) in pairs {
        writer.write_u32(theory.0)?;
        writer.write_u32(id(*child))?;
    }
    Ok(())
}

fn encode_dependency_index(
    index: &[(PropositionId, Box<[SemanticDependency]>)],
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_len(index.len())?;
    for (proposition, dependencies) in index {
        writer.write_u32(proposition.0)?;
        writer.write_len(dependencies.len())?;
        for dependency in dependencies {
            match dependency {
                SemanticDependency::TheorySort(id) => {
                    writer.write_u16(1)?;
                    writer.write_u32(id.0)?;
                }
                SemanticDependency::Operation(id) => {
                    writer.write_u16(2)?;
                    writer.write_u32(id.0)?;
                }
                SemanticDependency::Theory(id) => {
                    writer.write_u16(3)?;
                    writer.write_u32(id.0)?;
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn decode_typed_edges(
    reader: &mut CanonicalReader<'_>,
) -> Result<TypedSemanticEdges, TheoryValidationError> {
    let theory_has_sort = decode_sequence(reader, |reader| {
        Ok((
            AlgebraicTheoryId(reader.read_u32()?),
            TheorySortId(reader.read_u32()?),
        ))
    })?;
    let theory_has_operation = decode_sequence(reader, |reader| {
        Ok((
            AlgebraicTheoryId(reader.read_u32()?),
            OperationSymbolId(reader.read_u32()?),
        ))
    })?;
    let theory_has_law = decode_sequence(reader, |reader| {
        Ok((
            AlgebraicTheoryId(reader.read_u32()?),
            LawId(reader.read_u32()?),
        ))
    })?;
    let law_states_proposition = decode_sequence(reader, |reader| {
        Ok((LawId(reader.read_u32()?), PropositionId(reader.read_u32()?)))
    })?;
    let proposition_direct_dependencies = decode_dependency_index(reader)?;
    let proposition_dependency_closure = decode_dependency_index(reader)?;
    Ok(TypedSemanticEdges {
        theory_has_sort,
        theory_has_operation,
        theory_has_law,
        law_states_proposition,
        proposition_direct_dependencies,
        proposition_dependency_closure,
    })
}

fn decode_dependency_index(
    reader: &mut CanonicalReader<'_>,
) -> Result<Box<[(PropositionId, Box<[SemanticDependency]>)]>, TheoryValidationError> {
    decode_sequence(reader, |reader| {
        let proposition = PropositionId(reader.read_u32()?);
        let dependencies = decode_sequence(reader, |reader| match reader.read_u16()? {
            1 => Ok(SemanticDependency::TheorySort(TheorySortId(
                reader.read_u32()?,
            ))),
            2 => Ok(SemanticDependency::Operation(OperationSymbolId(
                reader.read_u32()?,
            ))),
            3 => Ok(SemanticDependency::Theory(AlgebraicTheoryId(
                reader.read_u32()?,
            ))),
            tag => Err(TheoryValidationError::InvalidArtifactTag {
                domain: "semantic dependency",
                tag: u64::from(tag),
            }),
        })?;
        Ok((proposition, dependencies))
    })
}

fn encode_display_name(
    name: Option<&str>,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match name {
        None => writer.write_u8(0),
        Some(name) => {
            writer.write_u8(1)?;
            writer.write_str(name)
        }
    }
}

fn decode_display_name(
    reader: &mut CanonicalReader<'_>,
) -> Result<Option<Box<str>>, TheoryValidationError> {
    match reader.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(reader.read_string()?)),
        tag => Err(TheoryValidationError::InvalidArtifactTag {
            domain: "optional display name",
            tag: u64::from(tag),
        }),
    }
}

fn encode_structured_name(
    name: &StructuredName,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    writer.write_len(name.segments.len())?;
    for segment in &name.segments {
        match segment {
            StructuredNameSegment::String(value) => {
                writer.write_u16(1)?;
                writer.write_str(value)?;
            }
            StructuredNameSegment::Numeric(value) => {
                writer.write_u16(2)?;
                writer.write_u64(*value)?;
            }
        }
    }
    Ok(())
}

fn decode_structured_name(
    reader: &mut CanonicalReader<'_>,
) -> Result<StructuredName, TheoryValidationError> {
    let segments = decode_sequence(reader, |reader| match reader.read_u16()? {
        1 => Ok(StructuredNameSegment::String(reader.read_string()?)),
        2 => Ok(StructuredNameSegment::Numeric(reader.read_u64()?)),
        tag => Err(TheoryValidationError::InvalidArtifactTag {
            domain: "structured name segment",
            tag: u64::from(tag),
        }),
    })?;
    Ok(StructuredName { segments })
}

fn decode_sequence<T>(
    reader: &mut CanonicalReader<'_>,
    mut decode: impl FnMut(&mut CanonicalReader<'_>) -> Result<T, TheoryValidationError>,
) -> Result<Box<[T]>, TheoryValidationError> {
    let count = reader.read_len()?;
    let mut output = Vec::with_capacity(count);
    for _ in 0..count {
        output.push(decode(reader)?);
    }
    Ok(output.into_boxed_slice())
}

fn decode_universe(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedUniverseExpr, TheoryValidationError> {
    match reader.read_u16()? {
        1 => Ok(StagedUniverseExpr::Zero),
        2 => Ok(StagedUniverseExpr::Parameter(UniverseParameterOrdinal(
            reader.read_u16()?,
        ))),
        3 => Ok(StagedUniverseExpr::Successor(Box::new(decode_universe(
            reader,
        )?))),
        4 => Ok(StagedUniverseExpr::Max {
            left: Box::new(decode_universe(reader)?),
            right: Box::new(decode_universe(reader)?),
        }),
        5 => Ok(StagedUniverseExpr::IMax {
            domain: Box::new(decode_universe(reader)?),
            codomain: Box::new(decode_universe(reader)?),
        }),
        tag => Err(TheoryValidationError::InvalidArtifactTag {
            domain: "universe expression",
            tag: u64::from(tag),
        }),
    }
}

fn decode_value_space(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedTheoryValueSpaceExpr, TheoryValidationError> {
    match reader.read_u16()? {
        1 => Ok(StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(
            reader.read_u16()?,
        ))),
        2 => Ok(StagedTheoryValueSpaceExpr::Unit),
        tag => Err(TheoryValidationError::InvalidArtifactTag {
            domain: "theory value-space expression",
            tag: u64::from(tag),
        }),
    }
}

fn decode_term(reader: &mut CanonicalReader<'_>) -> Result<StagedTermExpr, TheoryValidationError> {
    match reader.read_u16()? {
        1 => Ok(StagedTermExpr::BoundVariable(BoundVariableIndex(
            reader.read_u32()?,
        ))),
        2 => Ok(StagedTermExpr::ApplyOperation {
            operation: OperationOrdinal(reader.read_u16()?),
            arguments: decode_sequence(reader, decode_term)?,
        }),
        tag => Err(TheoryValidationError::InvalidArtifactTag {
            domain: "term expression",
            tag: u64::from(tag),
        }),
    }
}

fn encode_proposition_artifact(
    expression: &StagedPropositionExpr,
    writer: &mut CanonicalWriter,
) -> Result<(), CanonicalEncodingError> {
    match expression {
        StagedPropositionExpr::True => writer.write_u16(1),
        StagedPropositionExpr::False => writer.write_u16(2),
        StagedPropositionExpr::Equal { left, right } => {
            writer.write_u16(3)?;
            encode_term(left, writer)?;
            encode_term(right, writer)
        }
        StagedPropositionExpr::And { left, right } => {
            writer.write_u16(4)?;
            encode_proposition_artifact(left, writer)?;
            encode_proposition_artifact(right, writer)
        }
        StagedPropositionExpr::Or { left, right } => {
            writer.write_u16(5)?;
            encode_proposition_artifact(left, writer)?;
            encode_proposition_artifact(right, writer)
        }
        StagedPropositionExpr::Implies {
            premise,
            conclusion,
        } => {
            writer.write_u16(6)?;
            encode_proposition_artifact(premise, writer)?;
            encode_proposition_artifact(conclusion, writer)
        }
        StagedPropositionExpr::Iff { left, right } => {
            writer.write_u16(7)?;
            encode_proposition_artifact(left, writer)?;
            encode_proposition_artifact(right, writer)
        }
        StagedPropositionExpr::ForAll { variables, body }
        | StagedPropositionExpr::Exists { variables, body } => {
            writer.write_u16(
                if matches!(expression, StagedPropositionExpr::ForAll { .. }) {
                    8
                } else {
                    9
                },
            )?;
            writer.write_len(variables.len())?;
            for variable in variables {
                encode_display_name(variable.display_name.as_deref(), writer)?;
                encode_value_space(&variable.value_space, writer)?;
            }
            encode_proposition_artifact(body, writer)
        }
    }
}

fn decode_proposition_artifact(
    reader: &mut CanonicalReader<'_>,
) -> Result<StagedPropositionExpr, TheoryValidationError> {
    let tag = reader.read_u16()?;
    match tag {
        1 => Ok(StagedPropositionExpr::True),
        2 => Ok(StagedPropositionExpr::False),
        3 => Ok(StagedPropositionExpr::Equal {
            left: decode_term(reader)?,
            right: decode_term(reader)?,
        }),
        4 => Ok(StagedPropositionExpr::And {
            left: Box::new(decode_proposition_artifact(reader)?),
            right: Box::new(decode_proposition_artifact(reader)?),
        }),
        5 => Ok(StagedPropositionExpr::Or {
            left: Box::new(decode_proposition_artifact(reader)?),
            right: Box::new(decode_proposition_artifact(reader)?),
        }),
        6 => Ok(StagedPropositionExpr::Implies {
            premise: Box::new(decode_proposition_artifact(reader)?),
            conclusion: Box::new(decode_proposition_artifact(reader)?),
        }),
        7 => Ok(StagedPropositionExpr::Iff {
            left: Box::new(decode_proposition_artifact(reader)?),
            right: Box::new(decode_proposition_artifact(reader)?),
        }),
        8 | 9 => {
            let variables = decode_sequence(reader, |reader| {
                Ok(StagedPropositionTermParameter {
                    display_name: decode_display_name(reader)?,
                    value_space: decode_value_space(reader)?,
                })
            })?;
            let body = Box::new(decode_proposition_artifact(reader)?);
            if tag == 8 {
                Ok(StagedPropositionExpr::ForAll { variables, body })
            } else {
                Ok(StagedPropositionExpr::Exists { variables, body })
            }
        }
        tag => Err(TheoryValidationError::InvalidArtifactTag {
            domain: "proposition expression",
            tag: u64::from(tag),
        }),
    }
}
