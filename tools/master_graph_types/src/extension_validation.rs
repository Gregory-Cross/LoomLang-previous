//! Validation and canonicalization for explicit theory extensions.
//! Traceability: impl:SEM-THEORY-MORPHISM-001,
//! impl:SEM-THEORY-EXTENSION-001, impl:SEM-THEORY-FLATTENING-001,
//! impl:SEM-THEORY-MORPHISM-VARIANCE-001,
//! impl:SEM-THEORY-EXTENSION-COHERENCE-001.

use crate::canonical::{
    CanonicalDomain, CanonicalReader, CanonicalWriter, StableNormalizationContractId,
};
use crate::extension::*;
use crate::identity::{
    DeclarationIdentityInput, IdentityLimits, SemanticContent, SemanticDeclarationDomain,
    StableDeclarationKey, StableIdentityError, content_fingerprint, declaration_key,
};
use crate::theory::*;
use crate::theory_validation::child_key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtensionValidationError {
    Identity(Box<str>),
    Encoding(Box<str>),
    MissingParent(StableDeclarationKey),
    DuplicateExtension(StableDeclarationKey),
    InvalidDirection,
    IncompleteMapping {
        domain: TheoryMemberDomain,
    },
    DuplicateMapping {
        domain: TheoryMemberDomain,
    },
    ForeignMapping {
        domain: TheoryMemberDomain,
    },
    NonIdentityInheritedMapping {
        domain: TheoryMemberDomain,
    },
    NonDenseLocalOperationOrdinals,
    NonDenseLocalPropositionOrdinals,
    NonDenseLocalLawOrdinals,
    InvalidInheritedSort(TheorySortOrdinal),
    InvalidInheritedOperation(OperationOrdinal),
    InvalidLocalOperation(OperationOrdinal),
    InvalidLocalProposition(PropositionOrdinal),
    OperationArityMismatch {
        operation: OperationOrdinal,
        expected: u16,
        actual: usize,
    },
    TermOperationArityMismatch {
        expected: usize,
        actual: usize,
    },
    TermOperationArgumentSortMismatch,
    EqualityOperandSortMismatch,
    UnboundVariable(BoundVariableIndex),
    BinderDepthOverflow,
    LocalIdentityOverflow,
    StableHashCollision,
    FlattenedViewMismatch,
    TypedEdgeMismatch,
    IncoherentDiamond {
        domain: TheoryMemberDomain,
        source: StableDeclarationKey,
    },
    IncompleteDiamondPath {
        domain: TheoryMemberDomain,
        source: StableDeclarationKey,
    },
    ArtifactTag(u64),
}

impl fmt::Display for ExtensionValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ExtensionValidationError {}

impl From<crate::canonical::CanonicalEncodingError> for ExtensionValidationError {
    fn from(value: crate::canonical::CanonicalEncodingError) -> Self {
        Self::Encoding(format!("{value:?}").into())
    }
}
impl From<StableIdentityError> for ExtensionValidationError {
    fn from(value: StableIdentityError) -> Self {
        Self::Identity(format!("{value:?}").into())
    }
}

pub(crate) fn build_extension_bundles(
    staged: &[StagedTheoryExtension],
    parents: &[AlgebraicTheoryBundle],
    limits: IdentityLimits,
) -> Result<Box<[TheoryExtensionBundle]>, ExtensionValidationError> {
    let parents_by_key: BTreeMap<_, _> = parents
        .iter()
        .map(|b| (b.theory.declaration_key, b))
        .collect();
    let mut prepared = staged
        .iter()
        .map(|s| {
            let parent = parents_by_key
                .get(&s.parent)
                .copied()
                .ok_or(ExtensionValidationError::MissingParent(s.parent))?;
            prepare_extension(s, parent, limits)
        })
        .collect::<Result<Vec<_>, _>>()?;
    prepared.sort_unstable_by(|a, b| (a.key, &a.bytes).cmp(&(b.key, &b.bytes)));
    for pair in prepared.windows(2) {
        if pair[0].key == pair[1].key {
            if pair[0].bytes != pair[1].bytes {
                return Err(ExtensionValidationError::StableHashCollision);
            }
            return Err(ExtensionValidationError::DuplicateExtension(pair[0].key));
        }
    }
    let mut next_operation = parents
        .iter()
        .flat_map(|b| b.operations.iter())
        .map(|v| v.id.0)
        .max()
        .map_or(0, |v| v + 1);
    let mut next_proposition = parents
        .iter()
        .flat_map(|b| b.propositions.iter())
        .map(|v| v.id.0)
        .max()
        .map_or(0, |v| v + 1);
    let mut next_law = parents
        .iter()
        .flat_map(|b| b.laws.iter())
        .map(|v| v.id.0)
        .max()
        .map_or(0, |v| v + 1);
    let base_theory_count = u32::try_from(parents.len())
        .map_err(|_| ExtensionValidationError::LocalIdentityOverflow)?;
    let mut output = Vec::with_capacity(prepared.len());
    for (index, p) in prepared.into_iter().enumerate() {
        let child = AlgebraicTheoryId(
            base_theory_count
                .checked_add(
                    u32::try_from(index)
                        .map_err(|_| ExtensionValidationError::LocalIdentityOverflow)?,
                )
                .ok_or(ExtensionValidationError::LocalIdentityOverflow)?,
        );
        let bundle = materialize(
            p,
            child,
            TheoryMorphismId(
                u32::try_from(index)
                    .map_err(|_| ExtensionValidationError::LocalIdentityOverflow)?,
            ),
            TheoryExtensionId(
                u32::try_from(index)
                    .map_err(|_| ExtensionValidationError::LocalIdentityOverflow)?,
            ),
            &mut next_operation,
            &mut next_proposition,
            &mut next_law,
            limits,
        )?;
        output.push(bundle);
    }
    Ok(output.into_boxed_slice())
}

struct Prepared<'a> {
    staged: StagedTheoryExtension,
    parent: &'a AlgebraicTheoryBundle,
    key: StableDeclarationKey,
    content: crate::identity::StableSemanticContentFingerprint,
    bytes: Box<[u8]>,
}

fn prepare_extension<'a>(
    staged: &StagedTheoryExtension,
    parent: &'a AlgebraicTheoryBundle,
    limits: IdentityLimits,
) -> Result<Prepared<'a>, ExtensionValidationError> {
    let mut staged = staged.clone();
    staged.local_operations.sort_unstable_by_key(|v| v.ordinal);
    staged
        .local_propositions
        .sort_unstable_by_key(|v| v.ordinal);
    staged.local_laws.sort_unstable_by_key(|v| v.ordinal);
    validate_dense(
        staged.local_operations.iter().map(|v| v.ordinal.0),
        ExtensionValidationError::NonDenseLocalOperationOrdinals,
    )?;
    validate_dense(
        staged.local_propositions.iter().map(|v| v.ordinal.0),
        ExtensionValidationError::NonDenseLocalPropositionOrdinals,
    )?;
    validate_dense(
        staged.local_laws.iter().map(|v| v.ordinal.0),
        ExtensionValidationError::NonDenseLocalLawOrdinals,
    )?;
    validate_inclusion(&staged.inclusion, parent)?;
    validate_local(&staged, parent, limits)?;
    let bytes = encode_extension_semantics(&staged, limits)?.into_boxed_slice();
    let content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1204,
            payload: bytes.clone(),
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
    Ok(Prepared {
        staged,
        parent,
        key: key.identity,
        content: content.identity,
        bytes,
    })
}

fn validate_dense(
    values: impl Iterator<Item = u16>,
    error: ExtensionValidationError,
) -> Result<(), ExtensionValidationError> {
    if values.enumerate().all(|(i, v)| usize::from(v) == i) {
        Ok(())
    } else {
        Err(error)
    }
}

fn validate_inclusion(
    inclusion: &StagedTheoryMorphism,
    parent: &AlgebraicTheoryBundle,
) -> Result<(), ExtensionValidationError> {
    if inclusion.direction != TheoryMorphismDirection::ParentToChild {
        return Err(ExtensionValidationError::InvalidDirection);
    }
    validate_identity_map(
        &inclusion.sort_mappings,
        parent.sorts.iter().map(|v| v.declaration_key),
        TheoryMemberDomain::Sort,
    )?;
    validate_identity_map(
        &inclusion.operation_mappings,
        parent.operations.iter().map(|v| v.declaration_key),
        TheoryMemberDomain::Operation,
    )?;
    validate_identity_map(
        &inclusion.law_mappings,
        parent.laws.iter().map(|v| v.declaration_key),
        TheoryMemberDomain::Law,
    )?;
    validate_identity_map(
        &inclusion.relation_mappings,
        std::iter::empty(),
        TheoryMemberDomain::Relation,
    )
}

fn validate_identity_map(
    map: &[StableTheoryMemberMapping],
    expected: impl Iterator<Item = StableDeclarationKey>,
    domain: TheoryMemberDomain,
) -> Result<(), ExtensionValidationError> {
    let expected: BTreeSet<_> = expected.collect();
    let mut seen = BTreeSet::new();
    for item in map {
        if !seen.insert(item.source) {
            return Err(ExtensionValidationError::DuplicateMapping { domain });
        }
        if !expected.contains(&item.source) {
            return Err(ExtensionValidationError::ForeignMapping { domain });
        }
        if item.source != item.target {
            return Err(ExtensionValidationError::NonIdentityInheritedMapping { domain });
        }
    }
    if seen != expected {
        return Err(ExtensionValidationError::IncompleteMapping { domain });
    }
    Ok(())
}

fn validate_local(
    staged: &StagedTheoryExtension,
    parent: &AlgebraicTheoryBundle,
    limits: IdentityLimits,
) -> Result<(), ExtensionValidationError> {
    for op in &staged.local_operations {
        if usize::from(op.algebraic_arity) != op.arguments.len() {
            return Err(ExtensionValidationError::OperationArityMismatch {
                operation: op.ordinal,
                expected: op.algebraic_arity,
                actual: op.arguments.len(),
            });
        }
        for value in op.arguments.iter().chain([&op.result]) {
            validate_value(value, parent)?;
        }
    }
    for proposition in &staged.local_propositions {
        validate_prop(&proposition.expression, &[], staged, parent, limits)?;
    }
    for law in &staged.local_laws {
        if usize::from(law.proposition.0) >= staged.local_propositions.len() {
            return Err(ExtensionValidationError::InvalidLocalProposition(
                law.proposition,
            ));
        }
    }
    Ok(())
}

fn validate_value(
    value: &StagedExtensionValueSpaceExpr,
    parent: &AlgebraicTheoryBundle,
) -> Result<(), ExtensionValidationError> {
    match value {
        StagedExtensionValueSpaceExpr::InheritedSort(o)
            if usize::from(o.0) < parent.sorts.len() =>
        {
            Ok(())
        }
        StagedExtensionValueSpaceExpr::InheritedSort(o) => {
            Err(ExtensionValidationError::InvalidInheritedSort(*o))
        }
        StagedExtensionValueSpaceExpr::Unit => Ok(()),
    }
}

fn validate_prop(
    expr: &StagedExtensionPropositionExpr,
    stack: &[StagedExtensionValueSpaceExpr],
    staged: &StagedTheoryExtension,
    parent: &AlgebraicTheoryBundle,
    limits: IdentityLimits,
) -> Result<(), ExtensionValidationError> {
    match expr {
        StagedExtensionPropositionExpr::Equal { left, right } => {
            let l = validate_term(left, stack, staged, parent)?;
            let r = validate_term(right, stack, staged, parent)?;
            if l != r {
                return Err(ExtensionValidationError::EqualityOperandSortMismatch);
            }
        }
        StagedExtensionPropositionExpr::ForAll { variables, body } => {
            let _ = u32::try_from(stack.len())
                .ok()
                .and_then(|d| d.checked_add(u32::try_from(variables.len()).ok()?))
                .ok_or(ExtensionValidationError::BinderDepthOverflow)?;
            let mut next = stack.to_vec();
            for v in variables {
                validate_value(&v.value_space, parent)?;
                next.push(v.value_space.clone());
            }
            if next.len() as u64 > limits.encoding.maximum_sequence_length {
                return Err(ExtensionValidationError::BinderDepthOverflow);
            }
            validate_prop(body, &next, staged, parent, limits)?;
        }
    }
    Ok(())
}

fn validate_term(
    term: &StagedExtensionTermExpr,
    stack: &[StagedExtensionValueSpaceExpr],
    staged: &StagedTheoryExtension,
    parent: &AlgebraicTheoryBundle,
) -> Result<StagedExtensionValueSpaceExpr, ExtensionValidationError> {
    match term {
        StagedExtensionTermExpr::BoundVariable(index) => stack
            .get(
                stack
                    .len()
                    .checked_sub(1 + index.0 as usize)
                    .ok_or(ExtensionValidationError::UnboundVariable(*index))?,
            )
            .cloned()
            .ok_or(ExtensionValidationError::UnboundVariable(*index)),
        StagedExtensionTermExpr::ApplyInheritedOperation {
            operation,
            arguments,
        } => {
            let op = parent.operations.get(usize::from(operation.0)).ok_or(
                ExtensionValidationError::InvalidInheritedOperation(*operation),
            )?;
            validate_application(arguments, &op.arguments, &op.result, stack, staged, parent)
        }
        StagedExtensionTermExpr::ApplyLocalOperation {
            operation,
            arguments,
        } => {
            let op = staged
                .local_operations
                .get(usize::from(operation.0))
                .ok_or(ExtensionValidationError::InvalidLocalOperation(*operation))?;
            if arguments.len() != op.arguments.len() {
                return Err(ExtensionValidationError::TermOperationArityMismatch {
                    expected: op.arguments.len(),
                    actual: arguments.len(),
                });
            }
            for (arg, expected) in arguments.iter().zip(&op.arguments) {
                if validate_term(arg, stack, staged, parent)? != *expected {
                    return Err(ExtensionValidationError::TermOperationArgumentSortMismatch);
                }
            }
            Ok(op.result.clone())
        }
    }
}

fn stable_parent_value(
    value: &TheoryValueSpaceExpr,
    parent: &AlgebraicTheoryBundle,
) -> StagedExtensionValueSpaceExpr {
    match value {
        TheoryValueSpaceExpr::Sort(id) => StagedExtensionValueSpaceExpr::InheritedSort(
            parent.sorts.iter().find(|s| s.id == *id).unwrap().ordinal,
        ),
        TheoryValueSpaceExpr::Unit => StagedExtensionValueSpaceExpr::Unit,
    }
}
fn validate_application(
    arguments: &[StagedExtensionTermExpr],
    expected: &[TheoryValueSpaceExpr],
    result: &TheoryValueSpaceExpr,
    stack: &[StagedExtensionValueSpaceExpr],
    staged: &StagedTheoryExtension,
    parent: &AlgebraicTheoryBundle,
) -> Result<StagedExtensionValueSpaceExpr, ExtensionValidationError> {
    if arguments.len() != expected.len() {
        return Err(ExtensionValidationError::TermOperationArityMismatch {
            expected: expected.len(),
            actual: arguments.len(),
        });
    }
    for (arg, expected) in arguments.iter().zip(expected) {
        if validate_term(arg, stack, staged, parent)? != stable_parent_value(expected, parent) {
            return Err(ExtensionValidationError::TermOperationArgumentSortMismatch);
        }
    }
    Ok(stable_parent_value(result, parent))
}

fn encode_extension_semantics(
    staged: &StagedTheoryExtension,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ExtensionValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::TheoryExtensionBundle,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_digest(staged.parent.0)?;
    encode_morphism_staged(&staged.inclusion, &mut w)?;
    w.write_len(staged.local_operations.len())?;
    for op in &staged.local_operations {
        w.write_u16(op.ordinal.0)?;
        w.write_u16(op.algebraic_arity)?;
        w.write_len(op.arguments.len())?;
        for a in &op.arguments {
            encode_ext_value(a, &mut w)?;
        }
        encode_ext_value(&op.result, &mut w)?;
        w.write_u16(op.source_application as u16)?;
    }
    w.write_len(staged.local_propositions.len())?;
    for p in &staged.local_propositions {
        w.write_u16(p.ordinal.0)?;
        encode_ext_prop(&p.expression, &mut w)?;
    }
    w.write_len(staged.local_laws.len())?;
    for l in &staged.local_laws {
        w.write_u16(l.ordinal.0)?;
        w.write_u16(l.proposition.0)?;
    }
    Ok(w.into_bytes())
}
fn encode_ext_value(
    v: &StagedExtensionValueSpaceExpr,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    match v {
        StagedExtensionValueSpaceExpr::InheritedSort(o) => {
            w.write_u16(1)?;
            w.write_u16(o.0)
        }
        StagedExtensionValueSpaceExpr::Unit => w.write_u16(2),
    }
}
fn encode_ext_term(
    t: &StagedExtensionTermExpr,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    match t {
        StagedExtensionTermExpr::BoundVariable(i) => {
            w.write_u16(1)?;
            w.write_u32(i.0)
        }
        StagedExtensionTermExpr::ApplyInheritedOperation {
            operation,
            arguments,
        } => {
            w.write_u16(2)?;
            w.write_u16(operation.0)?;
            w.write_len(arguments.len())?;
            for a in arguments {
                encode_ext_term(a, w)?;
            }
            Ok(())
        }
        StagedExtensionTermExpr::ApplyLocalOperation {
            operation,
            arguments,
        } => {
            w.write_u16(3)?;
            w.write_u16(operation.0)?;
            w.write_len(arguments.len())?;
            for a in arguments {
                encode_ext_term(a, w)?;
            }
            Ok(())
        }
    }
}
fn encode_ext_prop(
    p: &StagedExtensionPropositionExpr,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    match p {
        StagedExtensionPropositionExpr::Equal { left, right } => {
            w.write_u16(1)?;
            encode_ext_term(left, w)?;
            encode_ext_term(right, w)
        }
        StagedExtensionPropositionExpr::ForAll { variables, body } => {
            w.write_u16(2)?;
            w.write_len(variables.len())?;
            for v in variables {
                encode_ext_value(&v.value_space, w)?;
            }
            encode_ext_prop(body, w)
        }
    }
}
fn encode_morphism_staged(
    m: &StagedTheoryMorphism,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    w.write_u16(1)?;
    for list in [
        &m.sort_mappings,
        &m.operation_mappings,
        &m.relation_mappings,
        &m.law_mappings,
    ] {
        w.write_len(list.len())?;
        for x in list.iter() {
            w.write_digest(x.source.0)?;
            w.write_digest(x.target.0)?;
        }
    }
    Ok(())
}

fn materialize(
    p: Prepared<'_>,
    child: AlgebraicTheoryId,
    morphism_id: TheoryMorphismId,
    extension_id: TheoryExtensionId,
    next_op: &mut u32,
    next_prop: &mut u32,
    next_law: &mut u32,
    limits: IdentityLimits,
) -> Result<TheoryExtensionBundle, ExtensionValidationError> {
    let parent = p.parent;
    let parent_id = parent.theory.id;
    let mut operations = Vec::new();
    for op in &p.staged.local_operations {
        let id = OperationSymbolId(*next_op);
        *next_op = next_op
            .checked_add(1)
            .ok_or(ExtensionValidationError::LocalIdentityOverflow)?;
        let key = child_key(
            p.key,
            crate::theory_validation::TheoryChildDomain::Operation,
            op.ordinal.0,
            limits,
        )
        .map_err(|e| ExtensionValidationError::Identity(format!("{e:?}").into()))?;
        let content = content_fingerprint(
            &SemanticContent::Atom {
                semantic_tag: 0x1205,
                payload: encode_local_operation(op, limits)?.into_boxed_slice(),
            },
            limits,
        )?;
        operations.push(OperationSymbol {
            id,
            theory: child,
            declaration_key: key,
            content_fingerprint: content.identity,
            ordinal: op.ordinal,
            display_name: op.display_name.clone(),
            algebraic_arity: op.algebraic_arity,
            arguments: op
                .arguments
                .iter()
                .map(|v| materialize_value(v, parent))
                .collect(),
            result: materialize_value(&op.result, parent),
            source_application: op.source_application,
        });
    }
    let mut propositions = Vec::new();
    for prop in &p.staged.local_propositions {
        let id = PropositionId(*next_prop);
        *next_prop = next_prop
            .checked_add(1)
            .ok_or(ExtensionValidationError::LocalIdentityOverflow)?;
        let key = child_key(
            p.key,
            crate::theory_validation::TheoryChildDomain::Proposition,
            prop.ordinal.0,
            limits,
        )
        .map_err(|e| ExtensionValidationError::Identity(format!("{e:?}").into()))?;
        let bytes = encode_local_prop(prop, limits)?;
        let content = content_fingerprint(
            &SemanticContent::Atom {
                semantic_tag: 0x1206,
                payload: bytes.into_boxed_slice(),
            },
            limits,
        )?;
        propositions.push(Proposition {
            id,
            theory: child,
            declaration_key: key,
            content_fingerprint: content.identity,
            ordinal: prop.ordinal,
            expression: materialize_prop(&prop.expression, parent, &operations),
        });
    }
    let mut laws = Vec::new();
    for law in &p.staged.local_laws {
        let id = LawId(*next_law);
        *next_law = next_law
            .checked_add(1)
            .ok_or(ExtensionValidationError::LocalIdentityOverflow)?;
        let key = child_key(
            p.key,
            crate::theory_validation::TheoryChildDomain::Law,
            law.ordinal.0,
            limits,
        )
        .map_err(|e| ExtensionValidationError::Identity(format!("{e:?}").into()))?;
        let content = content_fingerprint(
            &SemanticContent::Atom {
                semantic_tag: 0x1207,
                payload: [law.ordinal.0.to_le_bytes(), law.proposition.0.to_le_bytes()]
                    .concat()
                    .into_boxed_slice(),
            },
            limits,
        )?;
        laws.push(Law {
            id,
            theory: child,
            declaration_key: key,
            content_fingerprint: content.identity,
            ordinal: law.ordinal,
            display_name: law.display_name.clone(),
            proposition: propositions[usize::from(law.proposition.0)].id,
            evidence: LawEvidenceDisposition::DeferredToModelEvidence,
        });
    }
    let theory = AlgebraicTheory {
        id: child,
        declaration_key: p.key,
        content_fingerprint: p.content,
        source_artifact: p.staged.source_artifact,
        qualified_name: p.staged.qualified_name.clone(),
        display_name: p.staged.display_name.clone(),
        universe_parameters: Box::new([]),
        sorts: Box::new([]),
        operations: operations.iter().map(|v| v.id).collect(),
        propositions: propositions.iter().map(|v| v.id).collect(),
        laws: laws.iter().map(|v| v.id).collect(),
    };
    let morph_bytes = encode_morphism_bytes(
        parent.theory.declaration_key,
        p.key,
        &p.staged.inclusion,
        limits,
    )?;
    let morph_content = content_fingerprint(
        &SemanticContent::Atom {
            semantic_tag: 0x1208,
            payload: morph_bytes.into_boxed_slice(),
        },
        limits,
    )?;
    let morph_key = declaration_key(
        &DeclarationIdentityInput {
            domain: SemanticDeclarationDomain::TheoryMorphism,
            source_artifact: p.staged.source_artifact,
            qualified_name: append_name(&p.staged.qualified_name, "inclusion"),
            content_fingerprint: morph_content.identity,
        },
        limits,
    )?;
    let inclusion = TheoryMorphism {
        id: morphism_id,
        declaration_key: morph_key.identity,
        content_fingerprint: morph_content.identity,
        source: parent_id,
        target: child,
        direction: TheoryMorphismDirection::ParentToChild,
        sort_mappings: p.staged.inclusion.sort_mappings.clone(),
        operation_mappings: p.staged.inclusion.operation_mappings.clone(),
        relation_mappings: p.staged.inclusion.relation_mappings.clone(),
        law_mappings: p.staged.inclusion.law_mappings.clone(),
    };
    let extension = TheoryExtension {
        id: extension_id,
        child,
        parent: parent_id,
        inclusion: morphism_id,
    };
    let flattened_view = reconstruct_flattened_view(parent, &theory, &operations, &laws);
    Ok(TheoryExtensionBundle {
        parent_declaration_key: parent.theory.declaration_key,
        theory,
        local_operations: operations.into_boxed_slice(),
        local_propositions: propositions.into_boxed_slice(),
        local_laws: laws.into_boxed_slice(),
        inclusion,
        extension,
        flattened_view,
        canonical_extension_bytes: p.bytes,
    })
}

// TheoryChildDomain is intentionally private in MG2. Its serialized tags are stable;
// MG4 constructs the same owner-relative category through this narrow helper.
fn append_name(
    name: &crate::identity::StructuredName,
    suffix: &str,
) -> crate::identity::StructuredName {
    let mut s = name.segments.to_vec();
    s.push(crate::identity::StructuredNameSegment::String(
        suffix.into(),
    ));
    crate::identity::StructuredName::new(s)
}
fn materialize_value(
    v: &StagedExtensionValueSpaceExpr,
    parent: &AlgebraicTheoryBundle,
) -> TheoryValueSpaceExpr {
    match v {
        StagedExtensionValueSpaceExpr::InheritedSort(o) => {
            TheoryValueSpaceExpr::Sort(parent.sorts[usize::from(o.0)].id)
        }
        StagedExtensionValueSpaceExpr::Unit => TheoryValueSpaceExpr::Unit,
    }
}
fn materialize_term(
    t: &StagedExtensionTermExpr,
    parent: &AlgebraicTheoryBundle,
    local: &[OperationSymbol],
) -> TermExpr {
    match t {
        StagedExtensionTermExpr::BoundVariable(i) => TermExpr::BoundVariable(*i),
        StagedExtensionTermExpr::ApplyInheritedOperation {
            operation,
            arguments,
        } => TermExpr::ApplyOperation {
            operation: parent.operations[usize::from(operation.0)].id,
            arguments: arguments
                .iter()
                .map(|a| materialize_term(a, parent, local))
                .collect(),
        },
        StagedExtensionTermExpr::ApplyLocalOperation {
            operation,
            arguments,
        } => TermExpr::ApplyOperation {
            operation: local[usize::from(operation.0)].id,
            arguments: arguments
                .iter()
                .map(|a| materialize_term(a, parent, local))
                .collect(),
        },
    }
}
fn materialize_prop(
    p: &StagedExtensionPropositionExpr,
    parent: &AlgebraicTheoryBundle,
    local: &[OperationSymbol],
) -> PropositionExpr {
    match p {
        StagedExtensionPropositionExpr::Equal { left, right } => PropositionExpr::Equal {
            left: materialize_term(left, parent, local),
            right: materialize_term(right, parent, local),
        },
        StagedExtensionPropositionExpr::ForAll { variables, body } => PropositionExpr::ForAll {
            variables: variables
                .iter()
                .map(|v| PropositionTermParameter {
                    display_name: v.display_name.clone(),
                    value_space: materialize_value(&v.value_space, parent),
                })
                .collect(),
            body: Box::new(materialize_prop(body, parent, local)),
        },
    }
}
fn reconstruct_flattened_view(
    parent: &AlgebraicTheoryBundle,
    child: &AlgebraicTheory,
    ops: &[OperationSymbol],
    laws: &[Law],
) -> FlattenedTheoryView {
    FlattenedTheoryView {
        sorts: parent
            .sorts
            .iter()
            .map(|v| EffectiveTheoryMember {
                member: v.id,
                origin: TheoryMemberOrigin::Inherited {
                    parent: parent.theory.id,
                },
            })
            .collect(),
        operations: parent
            .operations
            .iter()
            .map(|v| EffectiveTheoryMember {
                member: v.id,
                origin: TheoryMemberOrigin::Inherited {
                    parent: parent.theory.id,
                },
            })
            .chain(ops.iter().map(|v| EffectiveTheoryMember {
                member: v.id,
                origin: TheoryMemberOrigin::Local { child: child.id },
            }))
            .collect(),
        laws: parent
            .laws
            .iter()
            .map(|v| EffectiveTheoryMember {
                member: v.id,
                origin: TheoryMemberOrigin::Inherited {
                    parent: parent.theory.id,
                },
            })
            .chain(laws.iter().map(|v| EffectiveTheoryMember {
                member: v.id,
                origin: TheoryMemberOrigin::Local { child: child.id },
            }))
            .collect(),
    }
}
fn encode_local_operation(
    op: &StagedExtensionOperation,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ExtensionValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::OperationContent,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_u16(op.ordinal.0)?;
    w.write_u16(op.algebraic_arity)?;
    w.write_len(op.arguments.len())?;
    for v in &op.arguments {
        encode_ext_value(v, &mut w)?;
    }
    encode_ext_value(&op.result, &mut w)?;
    w.write_u16(op.source_application as u16)?;
    Ok(w.into_bytes())
}
fn encode_local_prop(
    p: &StagedExtensionProposition,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ExtensionValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::Proposition,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_u16(p.ordinal.0)?;
    encode_ext_prop(&p.expression, &mut w)?;
    Ok(w.into_bytes())
}
fn encode_morphism_bytes(
    parent: StableDeclarationKey,
    child: StableDeclarationKey,
    m: &StagedTheoryMorphism,
    limits: IdentityLimits,
) -> Result<Vec<u8>, ExtensionValidationError> {
    let mut w = CanonicalWriter::semantic(
        CanonicalDomain::TheoryMorphism,
        StableNormalizationContractId::MASTERGRAPH_V1_2,
        limits.encoding,
    )?;
    w.write_digest(parent.0)?;
    w.write_digest(child.0)?;
    encode_morphism_staged(m, &mut w)?;
    Ok(w.into_bytes())
}

pub(crate) fn reconstruct_extension_edges(
    bundles: &[TheoryExtensionBundle],
) -> ExtensionTypedSemanticEdges {
    ExtensionTypedSemanticEdges {
        theory_extends_theory: bundles
            .iter()
            .map(|b| (b.theory.id, b.extension.parent))
            .collect(),
        theory_morphism_maps_sort: bundles
            .iter()
            .flat_map(|b| {
                b.inclusion
                    .sort_mappings
                    .iter()
                    .map(move |m| (b.inclusion.id, *m))
            })
            .collect(),
        theory_morphism_maps_operation: bundles
            .iter()
            .flat_map(|b| {
                b.inclusion
                    .operation_mappings
                    .iter()
                    .map(move |m| (b.inclusion.id, *m))
            })
            .collect(),
        theory_morphism_maps_law: bundles
            .iter()
            .flat_map(|b| {
                b.inclusion
                    .law_mappings
                    .iter()
                    .map(move |m| (b.inclusion.id, *m))
            })
            .collect(),
    }
}
pub(crate) fn encode_extension_edges(
    edges: &ExtensionTypedSemanticEdges,
    w: &mut CanonicalWriter,
) -> Result<(), ExtensionValidationError> {
    w.write_len(edges.theory_extends_theory.len())?;
    for (child, parent) in &edges.theory_extends_theory {
        w.write_u32(child.0)?;
        w.write_u32(parent.0)?;
    }
    for list in [
        &edges.theory_morphism_maps_sort,
        &edges.theory_morphism_maps_operation,
        &edges.theory_morphism_maps_law,
    ] {
        w.write_len(list.len())?;
        for (morphism, mapping) in list.iter() {
            w.write_u32(morphism.0)?;
            w.write_digest(mapping.source.0)?;
            w.write_digest(mapping.target.0)?;
        }
    }
    Ok(())
}
pub(crate) fn decode_extension_edges(
    r: &mut CanonicalReader<'_>,
) -> Result<ExtensionTypedSemanticEdges, ExtensionValidationError> {
    let mut extends = Vec::with_capacity(r.read_len()?);
    for _ in 0..extends.capacity() {
        extends.push((
            AlgebraicTheoryId(r.read_u32()?),
            AlgebraicTheoryId(r.read_u32()?),
        ));
    }
    let mut lists = Vec::new();
    for _ in 0..3 {
        let mut list = Vec::with_capacity(r.read_len()?);
        for _ in 0..list.capacity() {
            list.push((
                TheoryMorphismId(r.read_u32()?),
                StableTheoryMemberMapping {
                    source: StableDeclarationKey(r.read_digest()?),
                    target: StableDeclarationKey(r.read_digest()?),
                },
            ));
        }
        lists.push(list.into_boxed_slice());
    }
    Ok(ExtensionTypedSemanticEdges {
        theory_extends_theory: extends.into_boxed_slice(),
        theory_morphism_maps_sort: lists.remove(0),
        theory_morphism_maps_operation: lists.remove(0),
        theory_morphism_maps_law: lists.remove(0),
    })
}
pub(crate) fn validate_extension_storage(
    bundles: &[TheoryExtensionBundle],
    parents: &[AlgebraicTheoryBundle],
    edges: &ExtensionTypedSemanticEdges,
    limits: IdentityLimits,
) -> Result<(), ExtensionValidationError> {
    let by_key: BTreeMap<_, _> = parents
        .iter()
        .map(|p| (p.theory.declaration_key, p))
        .collect();
    let staged: Vec<_> = bundles
        .iter()
        .map(|b| {
            staged_from_extension_bundle(
                b,
                *by_key.get(&b.parent_declaration_key).ok_or(
                    ExtensionValidationError::MissingParent(b.parent_declaration_key),
                )?,
            )
        })
        .collect::<Result<_, _>>()?;
    let rebuilt = build_extension_bundles(&staged, parents, limits)?;
    if rebuilt.as_ref() != bundles {
        return Err(ExtensionValidationError::FlattenedViewMismatch);
    }
    if reconstruct_extension_edges(bundles) != *edges {
        return Err(ExtensionValidationError::TypedEdgeMismatch);
    }
    Ok(())
}
pub(crate) fn staged_from_extension_bundle(
    b: &TheoryExtensionBundle,
    parent: &AlgebraicTheoryBundle,
) -> Result<StagedTheoryExtension, ExtensionValidationError> {
    let local_ops: BTreeMap<_, _> = b
        .local_operations
        .iter()
        .map(|o| (o.id, o.ordinal))
        .collect();
    let parent_ops: BTreeMap<_, _> = parent
        .operations
        .iter()
        .map(|o| (o.id, o.ordinal))
        .collect();
    Ok(StagedTheoryExtension {
        source_artifact: b.theory.source_artifact,
        qualified_name: b.theory.qualified_name.clone(),
        display_name: b.theory.display_name.clone(),
        parent: b.parent_declaration_key,
        inclusion: StagedTheoryMorphism {
            direction: b.inclusion.direction,
            sort_mappings: b.inclusion.sort_mappings.clone(),
            operation_mappings: b.inclusion.operation_mappings.clone(),
            relation_mappings: b.inclusion.relation_mappings.clone(),
            law_mappings: b.inclusion.law_mappings.clone(),
        },
        local_operations: b
            .local_operations
            .iter()
            .map(|o| {
                Ok(StagedExtensionOperation {
                    ordinal: o.ordinal,
                    display_name: o.display_name.clone(),
                    algebraic_arity: o.algebraic_arity,
                    arguments: o
                        .arguments
                        .iter()
                        .map(|v| dematerialize_value(v, parent))
                        .collect::<Result<_, _>>()?,
                    result: dematerialize_value(&o.result, parent)?,
                    source_application: o.source_application,
                })
            })
            .collect::<Result<_, ExtensionValidationError>>()?,
        local_propositions: b
            .local_propositions
            .iter()
            .map(|p| {
                Ok(StagedExtensionProposition {
                    ordinal: p.ordinal,
                    expression: dematerialize_prop(&p.expression, parent, &parent_ops, &local_ops)?,
                })
            })
            .collect::<Result<_, ExtensionValidationError>>()?,
        local_laws: b
            .local_laws
            .iter()
            .map(|l| {
                let proposition = b
                    .local_propositions
                    .iter()
                    .find(|p| p.id == l.proposition)
                    .ok_or(ExtensionValidationError::InvalidLocalProposition(
                        PropositionOrdinal(u16::MAX),
                    ))?;
                Ok(StagedExtensionLaw {
                    ordinal: l.ordinal,
                    display_name: l.display_name.clone(),
                    proposition: proposition.ordinal,
                })
            })
            .collect::<Result<_, ExtensionValidationError>>()?,
    })
}
fn dematerialize_value(
    v: &TheoryValueSpaceExpr,
    parent: &AlgebraicTheoryBundle,
) -> Result<StagedExtensionValueSpaceExpr, ExtensionValidationError> {
    match v {
        TheoryValueSpaceExpr::Unit => Ok(StagedExtensionValueSpaceExpr::Unit),
        TheoryValueSpaceExpr::Sort(id) => parent
            .sorts
            .iter()
            .find(|s| s.id == *id)
            .map(|s| StagedExtensionValueSpaceExpr::InheritedSort(s.ordinal))
            .ok_or(ExtensionValidationError::InvalidInheritedSort(
                TheorySortOrdinal(u16::MAX),
            )),
    }
}
fn dematerialize_term(
    t: &TermExpr,
    parent: &AlgebraicTheoryBundle,
    parent_ops: &BTreeMap<OperationSymbolId, OperationOrdinal>,
    local_ops: &BTreeMap<OperationSymbolId, OperationOrdinal>,
) -> Result<StagedExtensionTermExpr, ExtensionValidationError> {
    match t {
        TermExpr::BoundVariable(i) => Ok(StagedExtensionTermExpr::BoundVariable(*i)),
        TermExpr::ApplyOperation {
            operation,
            arguments,
        } => {
            let arguments = arguments
                .iter()
                .map(|a| dematerialize_term(a, parent, parent_ops, local_ops))
                .collect::<Result<_, _>>()?;
            if let Some(o) = parent_ops.get(operation) {
                Ok(StagedExtensionTermExpr::ApplyInheritedOperation {
                    operation: *o,
                    arguments,
                })
            } else if let Some(o) = local_ops.get(operation) {
                Ok(StagedExtensionTermExpr::ApplyLocalOperation {
                    operation: *o,
                    arguments,
                })
            } else {
                let _ = parent;
                Err(ExtensionValidationError::InvalidLocalOperation(
                    OperationOrdinal(u16::MAX),
                ))
            }
        }
    }
}
fn dematerialize_prop(
    p: &PropositionExpr,
    parent: &AlgebraicTheoryBundle,
    parent_ops: &BTreeMap<OperationSymbolId, OperationOrdinal>,
    local_ops: &BTreeMap<OperationSymbolId, OperationOrdinal>,
) -> Result<StagedExtensionPropositionExpr, ExtensionValidationError> {
    match p {
        PropositionExpr::Equal { left, right } => Ok(StagedExtensionPropositionExpr::Equal {
            left: dematerialize_term(left, parent, parent_ops, local_ops)?,
            right: dematerialize_term(right, parent, parent_ops, local_ops)?,
        }),
        PropositionExpr::ForAll { variables, body } => Ok(StagedExtensionPropositionExpr::ForAll {
            variables: variables
                .iter()
                .map(|v| {
                    Ok(StagedExtensionTermParameter {
                        display_name: v.display_name.clone(),
                        value_space: dematerialize_value(&v.value_space, parent)?,
                    })
                })
                .collect::<Result<_, ExtensionValidationError>>()?,
            body: Box::new(dematerialize_prop(body, parent, parent_ops, local_ops)?),
        }),
        _ => Err(ExtensionValidationError::ArtifactTag(u64::MAX)),
    }
}

pub fn compose_theory_mappings(
    left: &ComposedTheoryMappings,
    right: &ComposedTheoryMappings,
) -> Result<ComposedTheoryMappings, ExtensionValidationError> {
    Ok(ComposedTheoryMappings {
        sorts: compose_domain(&left.sorts, &right.sorts, TheoryMemberDomain::Sort)?,
        operations: compose_domain(
            &left.operations,
            &right.operations,
            TheoryMemberDomain::Operation,
        )?,
        relations: compose_domain(
            &left.relations,
            &right.relations,
            TheoryMemberDomain::Relation,
        )?,
        laws: compose_domain(&left.laws, &right.laws, TheoryMemberDomain::Law)?,
    })
}
fn compose_domain(
    left: &[StableTheoryMemberMapping],
    right: &[StableTheoryMemberMapping],
    domain: TheoryMemberDomain,
) -> Result<Box<[StableTheoryMemberMapping]>, ExtensionValidationError> {
    let r: BTreeMap<_, _> = right.iter().map(|m| (m.source, m.target)).collect();
    left.iter()
        .map(|m| {
            Ok(StableTheoryMemberMapping {
                source: m.source,
                target: *r.get(&m.target).ok_or(
                    ExtensionValidationError::IncompleteDiamondPath {
                        domain,
                        source: m.source,
                    },
                )?,
            })
        })
        .collect()
}
pub fn validate_diamond_coherence(
    left: &ComposedTheoryMappings,
    right: &ComposedTheoryMappings,
) -> Result<(), ExtensionValidationError> {
    for (domain, a, b) in [
        (TheoryMemberDomain::Sort, &left.sorts, &right.sorts),
        (
            TheoryMemberDomain::Operation,
            &left.operations,
            &right.operations,
        ),
        (
            TheoryMemberDomain::Relation,
            &left.relations,
            &right.relations,
        ),
        (TheoryMemberDomain::Law, &left.laws, &right.laws),
    ] {
        let a: BTreeMap<_, _> = a.iter().map(|m| (m.source, m.target)).collect();
        let b: BTreeMap<_, _> = b.iter().map(|m| (m.source, m.target)).collect();
        for source in a.keys().chain(b.keys()) {
            if a.get(source) != b.get(source) {
                return Err(ExtensionValidationError::IncoherentDiamond {
                    domain,
                    source: *source,
                });
            }
        }
    }
    Ok(())
}

pub(crate) fn encode_extension_artifact(
    staged: &StagedTheoryExtension,
    w: &mut CanonicalWriter,
) -> Result<(), ExtensionValidationError> {
    w.write_u16(1)?;
    w.write_digest(staged.source_artifact.0)?;
    encode_structured_name(&staged.qualified_name, w)?;
    encode_opt_str(staged.display_name.as_deref(), w)?;
    w.write_digest(staged.parent.0)?;
    encode_morphism_staged(&staged.inclusion, w)?;
    w.write_len(staged.local_operations.len())?;
    for op in &staged.local_operations {
        w.write_u16(op.ordinal.0)?;
        encode_opt_str(op.display_name.as_deref(), w)?;
        w.write_u16(op.algebraic_arity)?;
        w.write_len(op.arguments.len())?;
        for v in &op.arguments {
            encode_ext_value(v, w)?;
        }
        encode_ext_value(&op.result, w)?;
        w.write_u16(op.source_application as u16)?;
    }
    w.write_len(staged.local_propositions.len())?;
    for p in &staged.local_propositions {
        w.write_u16(p.ordinal.0)?;
        encode_ext_prop_artifact(&p.expression, w)?;
    }
    w.write_len(staged.local_laws.len())?;
    for l in &staged.local_laws {
        w.write_u16(l.ordinal.0)?;
        encode_opt_str(l.display_name.as_deref(), w)?;
        w.write_u16(l.proposition.0)?;
    }
    Ok(())
}
pub(crate) fn decode_extension_artifact(
    r: &mut CanonicalReader<'_>,
) -> Result<StagedTheoryExtension, ExtensionValidationError> {
    let tag = r.read_u16()?;
    if tag != 1 {
        return Err(ExtensionValidationError::ArtifactTag(u64::from(tag)));
    }
    let source_artifact = crate::identity::StableSourceArtifactKey(r.read_digest()?);
    let qualified_name = decode_structured_name(r)?;
    let display_name = decode_opt_str(r)?;
    let parent = StableDeclarationKey(r.read_digest()?);
    let inclusion = decode_morphism_staged(r)?;
    let mut local_operations = Vec::with_capacity(r.read_len()?);
    for _ in 0..local_operations.capacity() {
        let ordinal = OperationOrdinal(r.read_u16()?);
        let display_name = decode_opt_str(r)?;
        let algebraic_arity = r.read_u16()?;
        let mut arguments = Vec::with_capacity(r.read_len()?);
        for _ in 0..arguments.capacity() {
            arguments.push(decode_ext_value(r)?);
        }
        let result = decode_ext_value(r)?;
        let source_application = match r.read_u16()? {
            1 => SourceApplicationConvention::Curried,
            2 => SourceApplicationConvention::Tupled,
            v => return Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
        };
        local_operations.push(StagedExtensionOperation {
            ordinal,
            display_name,
            algebraic_arity,
            arguments: arguments.into_boxed_slice(),
            result,
            source_application,
        });
    }
    let mut local_propositions = Vec::with_capacity(r.read_len()?);
    for _ in 0..local_propositions.capacity() {
        local_propositions.push(StagedExtensionProposition {
            ordinal: PropositionOrdinal(r.read_u16()?),
            expression: decode_ext_prop(r)?,
        });
    }
    let mut local_laws = Vec::with_capacity(r.read_len()?);
    for _ in 0..local_laws.capacity() {
        local_laws.push(StagedExtensionLaw {
            ordinal: LawOrdinal(r.read_u16()?),
            display_name: decode_opt_str(r)?,
            proposition: PropositionOrdinal(r.read_u16()?),
        });
    }
    Ok(StagedTheoryExtension {
        source_artifact,
        qualified_name,
        display_name,
        parent,
        inclusion,
        local_operations: local_operations.into_boxed_slice(),
        local_propositions: local_propositions.into_boxed_slice(),
        local_laws: local_laws.into_boxed_slice(),
    })
}
fn encode_structured_name(
    n: &crate::identity::StructuredName,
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
fn encode_opt_str(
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
fn decode_structured_name(
    r: &mut CanonicalReader<'_>,
) -> Result<crate::identity::StructuredName, ExtensionValidationError> {
    let mut segments = Vec::with_capacity(r.read_len()?);
    for _ in 0..segments.capacity() {
        segments.push(match r.read_u16()? {
            1 => crate::identity::StructuredNameSegment::String(r.read_string()?.into()),
            2 => crate::identity::StructuredNameSegment::Numeric(r.read_u64()?),
            v => return Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
        });
    }
    Ok(crate::identity::StructuredName::new(segments))
}
fn decode_opt_str(
    r: &mut CanonicalReader<'_>,
) -> Result<Option<Box<str>>, ExtensionValidationError> {
    match r.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(r.read_string()?.into())),
        v => Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
    }
}
fn decode_ext_value(
    r: &mut CanonicalReader<'_>,
) -> Result<StagedExtensionValueSpaceExpr, ExtensionValidationError> {
    match r.read_u16()? {
        1 => Ok(StagedExtensionValueSpaceExpr::InheritedSort(
            TheorySortOrdinal(r.read_u16()?),
        )),
        2 => Ok(StagedExtensionValueSpaceExpr::Unit),
        v => Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
    }
}
fn decode_ext_term(
    r: &mut CanonicalReader<'_>,
) -> Result<StagedExtensionTermExpr, ExtensionValidationError> {
    match r.read_u16()? {
        1 => Ok(StagedExtensionTermExpr::BoundVariable(BoundVariableIndex(
            r.read_u32()?,
        ))),
        node_tag @ (2 | 3) => {
            let operation = OperationOrdinal(r.read_u16()?);
            let mut args = Vec::with_capacity(r.read_len()?);
            for _ in 0..args.capacity() {
                args.push(decode_ext_term(r)?);
            }
            if node_tag == 2 {
                Ok(StagedExtensionTermExpr::ApplyInheritedOperation {
                    operation,
                    arguments: args.into_boxed_slice(),
                })
            } else {
                Ok(StagedExtensionTermExpr::ApplyLocalOperation {
                    operation,
                    arguments: args.into_boxed_slice(),
                })
            }
        }
        v => Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
    }
}
fn encode_ext_prop_artifact(
    p: &StagedExtensionPropositionExpr,
    w: &mut CanonicalWriter,
) -> Result<(), crate::canonical::CanonicalEncodingError> {
    match p {
        StagedExtensionPropositionExpr::Equal { left, right } => {
            w.write_u16(1)?;
            encode_ext_term(left, w)?;
            encode_ext_term(right, w)
        }
        StagedExtensionPropositionExpr::ForAll { variables, body } => {
            w.write_u16(2)?;
            w.write_len(variables.len())?;
            for v in variables {
                encode_opt_str(v.display_name.as_deref(), w)?;
                encode_ext_value(&v.value_space, w)?;
            }
            encode_ext_prop_artifact(body, w)
        }
    }
}
fn decode_ext_prop(
    r: &mut CanonicalReader<'_>,
) -> Result<StagedExtensionPropositionExpr, ExtensionValidationError> {
    match r.read_u16()? {
        1 => Ok(StagedExtensionPropositionExpr::Equal {
            left: decode_ext_term(r)?,
            right: decode_ext_term(r)?,
        }),
        2 => {
            let mut variables = Vec::with_capacity(r.read_len()?);
            for _ in 0..variables.capacity() {
                variables.push(StagedExtensionTermParameter {
                    display_name: decode_opt_str(r)?,
                    value_space: decode_ext_value(r)?,
                });
            }
            Ok(StagedExtensionPropositionExpr::ForAll {
                variables: variables.into_boxed_slice(),
                body: Box::new(decode_ext_prop(r)?),
            })
        }
        v => Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
    }
}
fn decode_morphism_staged(
    r: &mut CanonicalReader<'_>,
) -> Result<StagedTheoryMorphism, ExtensionValidationError> {
    let direction = match r.read_u16()? {
        1 => TheoryMorphismDirection::ParentToChild,
        v => return Err(ExtensionValidationError::ArtifactTag(u64::from(v))),
    };
    let mut lists = Vec::new();
    for _ in 0..4 {
        let mut list = Vec::with_capacity(r.read_len()?);
        for _ in 0..list.capacity() {
            list.push(StableTheoryMemberMapping {
                source: StableDeclarationKey(r.read_digest()?),
                target: StableDeclarationKey(r.read_digest()?),
            });
        }
        lists.push(list.into_boxed_slice());
    }
    Ok(StagedTheoryMorphism {
        direction,
        sort_mappings: lists.remove(0),
        operation_mappings: lists.remove(0),
        relation_mappings: lists.remove(0),
        law_mappings: lists.remove(0),
    })
}

// Exposed for snapshot root binding without making the flattened view authoritative.
pub(crate) fn extension_semantic_bytes(bundle: &TheoryExtensionBundle) -> &[u8] {
    &bundle.canonical_extension_bytes
}
