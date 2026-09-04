use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{
    AlgebraicTheoryId, CallableEntrySignatureId, DefId, DictionarySchemaId, EvidenceId, ModelId,
    StructureId,
};
use crate::pcg::module::StaticOperationEvidenceSelection;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::PrimaryMap;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum EvidenceStatus {
    FormallyVerified,
    CertificateChecked,
    TrustedBuiltin,
    TestedOnly,
    Assumed,
}

/// Build-session trust policy. Evidence kinds are intentionally classified by
/// an explicit acceptance table instead of a misleading numeric ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum EvidencePolicy {
    Bootstrap,
    Standard,
    Certified,
    FullyVerified,
}

impl EvidencePolicy {
    pub const fn accepts(self, status: EvidenceStatus) -> bool {
        match self {
            Self::Bootstrap => true,
            Self::Standard => matches!(
                status,
                EvidenceStatus::TrustedBuiltin
                    | EvidenceStatus::CertificateChecked
                    | EvidenceStatus::FormallyVerified
            ),
            Self::Certified => matches!(
                status,
                EvidenceStatus::CertificateChecked | EvidenceStatus::FormallyVerified
            ),
            Self::FullyVerified => matches!(status, EvidenceStatus::FormallyVerified),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheoryOperation {
    pub name: String,
    pub signature: ConcreteMorphismSignature,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheoryLaw {
    /// Stable theorem name. Proof terms/certificates live in the proof layer;
    /// this is never lowered as a nullary Boolean function.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgebraicTheory {
    pub name: String,
    pub sort_count: u16,
    pub operations: Box<[TheoryOperation]>,
    pub laws: Box<[TheoryLaw]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolvedOperation {
    Intrinsic {
        primitive: PrimitiveId,
        signature: ConcreteMorphismSignature,
        arity: u16,
    },
    Function {
        definition: DefId,
        signature: ConcreteMorphismSignature,
        entry_signature: CallableEntrySignatureId,
    },
    ConstantI64 {
        value: i64,
        signature: ConcreteMorphismSignature,
    },
}

impl ResolvedOperation {
    fn signature(&self) -> &ConcreteMorphismSignature {
        match self {
            Self::Intrinsic { signature, .. }
            | Self::Function { signature, .. }
            | Self::ConstantI64 { signature, .. } => signature,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgebraicModel {
    pub name: String,
    pub theory: AlgebraicTheoryId,
    pub sort_mapping: Box<[StructureId]>,
    pub operations: Box<[ResolvedOperation]>,
    /// Canonical models participate in implicit lookup. Named lookup can select
    /// any registered model, including non-canonical alternatives.
    pub canonical: bool,
    pub evidence: EvidenceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRecord {
    pub model: ModelId,
    pub law_statuses: Box<[EvidenceStatus]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceResolution {
    Static {
        model: ModelId,
        evidence: EvidenceId,
    },
    Runtime {
        representation: RepresentationId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceDisposition {
    Static {
        model: ModelId,
        evidence: EvidenceId,
    },
    Runtime {
        theory: AlgebraicTheoryId,
        dictionary_schema: DictionarySchemaId,
    },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EvidenceError {
    #[error("theory {0:?} is not registered")]
    UnknownTheory(AlgebraicTheoryId),
    #[error("model {0:?} is not registered")]
    UnknownModel(ModelId),
    #[error("evidence {0:?} is not registered")]
    UnknownEvidence(EvidenceId),
    #[error("model '{model}' supplies {actual} law statuses; theory requires {expected}")]
    LawEvidenceCount {
        model: String,
        expected: usize,
        actual: usize,
    },
    #[error("model '{model}' has {actual} sort mappings; theory requires {expected}")]
    SortMappingCount {
        model: String,
        expected: usize,
        actual: usize,
    },
    #[error("model '{model}' has {actual} operations; theory requires {expected}")]
    IncompleteOperationMapping {
        model: String,
        expected: usize,
        actual: usize,
    },
    #[error("operation {operation} in model '{model}' has an incompatible signature")]
    OperationSignatureMismatch { model: String, operation: usize },
    #[error("no canonical model resolves theory {theory:?} for the requested sorts")]
    MissingModel {
        theory: AlgebraicTheoryId,
        sorts: Box<[StructureId]>,
    },
    #[error("model resolution for theory {theory:?} is ambiguous: {candidates:?}")]
    AmbiguousModelResolution {
        theory: AlgebraicTheoryId,
        candidates: Box<[ModelId]>,
    },
    #[error("explicit model {model:?} does not match the requested theory or sorts")]
    ExplicitModelMismatch { model: ModelId },
    #[error("evidence operation {operation} is out of range for model {model:?}")]
    UnknownOperation { model: ModelId, operation: u16 },
    #[error("static evidence node {node} reached callable materialization")]
    StaticEvidenceReachedCallableMaterialization { node: u32 },
    #[error(
        "model {model:?} has insufficient evidence for law '{law}' under {required_policy:?}: {actual_status:?}"
    )]
    InsufficientEvidenceQuality {
        theory: AlgebraicTheoryId,
        model: ModelId,
        law: String,
        required_policy: EvidencePolicy,
        actual_status: EvidenceStatus,
    },
}

#[derive(Clone, Default)]
pub struct EvidenceRegistry {
    theories: PrimaryMap<AlgebraicTheoryId, AlgebraicTheory>,
    models: PrimaryMap<ModelId, AlgebraicModel>,
    evidence: PrimaryMap<EvidenceId, EvidenceRecord>,
}

impl EvidenceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_theory(&mut self, theory: AlgebraicTheory) -> AlgebraicTheoryId {
        self.theories.push(theory)
    }

    pub fn register_model(
        &mut self,
        name: impl Into<String>,
        theory: AlgebraicTheoryId,
        sort_mapping: Box<[StructureId]>,
        operations: Box<[ResolvedOperation]>,
        canonical: bool,
        status: EvidenceStatus,
    ) -> Result<ModelId, EvidenceError> {
        let law_count = self
            .theories
            .get(theory)
            .ok_or(EvidenceError::UnknownTheory(theory))?
            .laws
            .len();
        self.register_model_with_law_statuses(
            name,
            theory,
            sort_mapping,
            operations,
            canonical,
            vec![status; law_count].into_boxed_slice(),
        )
    }

    pub fn register_model_with_law_statuses(
        &mut self,
        name: impl Into<String>,
        theory: AlgebraicTheoryId,
        sort_mapping: Box<[StructureId]>,
        operations: Box<[ResolvedOperation]>,
        canonical: bool,
        law_statuses: Box<[EvidenceStatus]>,
    ) -> Result<ModelId, EvidenceError> {
        let name = name.into();
        let declaration = self
            .theories
            .get(theory)
            .ok_or(EvidenceError::UnknownTheory(theory))?;
        if sort_mapping.len() != usize::from(declaration.sort_count) {
            return Err(EvidenceError::SortMappingCount {
                model: name,
                expected: usize::from(declaration.sort_count),
                actual: sort_mapping.len(),
            });
        }
        if operations.len() != declaration.operations.len() {
            return Err(EvidenceError::IncompleteOperationMapping {
                model: name,
                expected: declaration.operations.len(),
                actual: operations.len(),
            });
        }
        if law_statuses.len() != declaration.laws.len() {
            return Err(EvidenceError::LawEvidenceCount {
                model: name,
                expected: declaration.laws.len(),
                actual: law_statuses.len(),
            });
        }
        for (index, (expected, actual)) in declaration
            .operations
            .iter()
            .zip(operations.iter())
            .enumerate()
        {
            if &expected.signature != actual.signature() {
                return Err(EvidenceError::OperationSignatureMismatch {
                    model: name,
                    operation: index,
                });
            }
        }

        // Evidence and its model refer to one another, so reserve the stable
        // IDs before populating the two arenas.
        let model_id = self.models.next_key();
        let evidence_id = self.evidence.next_key();
        let pushed_evidence = self.evidence.push(EvidenceRecord {
            model: model_id,
            law_statuses,
        });
        debug_assert_eq!(pushed_evidence, evidence_id);
        let pushed_model = self.models.push(AlgebraicModel {
            name,
            theory,
            sort_mapping,
            operations,
            canonical,
            evidence: evidence_id,
        });
        debug_assert_eq!(pushed_model, model_id);
        Ok(model_id)
    }

    pub fn resolve(
        &self,
        theory: AlgebraicTheoryId,
        sorts: &[StructureId],
        explicit: Option<ModelId>,
    ) -> Result<EvidenceResolution, EvidenceError> {
        self.resolve_with_policy(theory, sorts, explicit, EvidencePolicy::Bootstrap)
    }

    pub fn resolve_with_policy(
        &self,
        theory: AlgebraicTheoryId,
        sorts: &[StructureId],
        explicit: Option<ModelId>,
        policy: EvidencePolicy,
    ) -> Result<EvidenceResolution, EvidenceError> {
        self.theories
            .get(theory)
            .ok_or(EvidenceError::UnknownTheory(theory))?;
        if let Some(model_id) = explicit {
            let model = self
                .models
                .get(model_id)
                .ok_or(EvidenceError::UnknownModel(model_id))?;
            if model.theory != theory || model.sort_mapping.as_ref() != sorts {
                return Err(EvidenceError::ExplicitModelMismatch { model: model_id });
            }
            self.validate_evidence_policy(theory, model_id, policy)?;
            return Ok(EvidenceResolution::Static {
                model: model_id,
                evidence: model.evidence,
            });
        }

        let candidates = self
            .models
            .iter()
            .filter_map(|(id, model)| {
                (model.canonical && model.theory == theory && model.sort_mapping.as_ref() == sorts)
                    .then_some(id)
            })
            .collect::<Vec<_>>();
        match candidates.as_slice() {
            [] => Err(EvidenceError::MissingModel {
                theory,
                sorts: sorts.into(),
            }),
            [model] => {
                self.validate_evidence_policy(theory, *model, policy)?;
                Ok(EvidenceResolution::Static {
                    model: *model,
                    evidence: self.models[*model].evidence,
                })
            }
            _ => Err(EvidenceError::AmbiguousModelResolution {
                theory,
                candidates: candidates.into_boxed_slice(),
            }),
        }
    }

    fn validate_evidence_policy(
        &self,
        theory_id: AlgebraicTheoryId,
        model_id: ModelId,
        policy: EvidencePolicy,
    ) -> Result<(), EvidenceError> {
        let theory = self
            .theories
            .get(theory_id)
            .ok_or(EvidenceError::UnknownTheory(theory_id))?;
        let model = self
            .models
            .get(model_id)
            .ok_or(EvidenceError::UnknownModel(model_id))?;
        let evidence = self
            .evidence
            .get(model.evidence)
            .ok_or(EvidenceError::UnknownEvidence(model.evidence))?;
        for (law, status) in theory.laws.iter().zip(evidence.law_statuses.iter()) {
            if !policy.accepts(*status) {
                return Err(EvidenceError::InsufficientEvidenceQuality {
                    theory: theory_id,
                    model: model_id,
                    law: law.name.clone(),
                    required_policy: policy,
                    actual_status: *status,
                });
            }
        }
        Ok(())
    }

    pub fn model(&self, model: ModelId) -> Result<&AlgebraicModel, EvidenceError> {
        self.models
            .get(model)
            .ok_or(EvidenceError::UnknownModel(model))
    }

    pub fn theory(&self, theory: AlgebraicTheoryId) -> Result<&AlgebraicTheory, EvidenceError> {
        self.theories
            .get(theory)
            .ok_or(EvidenceError::UnknownTheory(theory))
    }

    pub fn evidence(&self, evidence: EvidenceId) -> Result<&EvidenceRecord, EvidenceError> {
        self.evidence
            .get(evidence)
            .ok_or(EvidenceError::UnknownEvidence(evidence))
    }
}

/// Semantic metadata that exists only before evidence erasure. Static evidence
/// is deliberately not represented by graph values.
pub struct EvidenceResolvedModule {
    pub program: MonomorphizedMonoCatProgram,
    pub static_parameters: HashMap<DefId, Box<[EvidenceId]>>,
    pub static_captures: HashMap<DefId, Box<[EvidenceId]>>,
}

pub(crate) struct EvidencePassAccess {
    _private: (),
}

impl EvidencePassAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct EvidenceValidationCertificate {
    _private: (),
}

impl EvidenceValidationCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct EvidenceRewriteCertificate {
    _private: (),
}

impl EvidenceRewriteCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

impl EvidenceErasedMonoCatProgram {
    /// Implements `impl:EVID-STATIC-ERASURE-VALIDATOR`.
    /// Requirements: `EVID-STATIC-ERASURE-001`.
    pub fn validate(program: MonomorphizedMonoCatProgram) -> Result<Self, EvidenceError> {
        let (module, structures) = program.open_for_evidence_pass(EvidencePassAccess::new());
        validate_no_static_evidence(&module)?;
        Ok(Self::publish_validated(
            module,
            structures,
            EvidenceValidationCertificate::new(),
        ))
    }
}

pub(crate) fn validate_no_static_evidence(
    module: &crate::pcg::module::MonoCatModule,
) -> Result<(), EvidenceError> {
    if let Some((node, _)) = module
        .graph
        .nodes
        .iter()
        .find(|(_, node)| matches!(node, MonoCatNode::CatEvidenceOperation { .. }))
    {
        return Err(
            EvidenceError::StaticEvidenceReachedCallableMaterialization {
                node: node.as_u32(),
            },
        );
    }
    Ok(())
}

pub struct EvidenceErasure;

impl EvidenceErasure {
    /// Implements `impl:EVID-STATIC-ERASURE`.
    /// Requirements: `EVID-STATIC-ERASURE-001`.
    pub fn run(
        resolved: EvidenceResolvedModule,
        registry: &EvidenceRegistry,
    ) -> Result<EvidenceErasedMonoCatProgram, EvidenceError> {
        let EvidenceResolvedModule {
            program,
            static_parameters,
            static_captures,
        } = resolved;
        let (mut module, structures) = program.open_for_evidence_pass(EvidencePassAccess::new());
        let evidence_nodes = module
            .graph
            .nodes
            .iter()
            .filter_map(|(id, node)| match node {
                MonoCatNode::CatEvidenceOperation {
                    evidence,
                    operation,
                } => Some((id, *evidence, *operation)),
                _ => None,
            })
            .collect::<Vec<_>>();

        for (node, evidence_id, operation) in evidence_nodes {
            let evidence = registry.evidence(evidence_id)?;
            let model = registry.model(evidence.model)?;
            let selected = model.operations.get(usize::from(operation)).ok_or(
                EvidenceError::UnknownOperation {
                    model: evidence.model,
                    operation,
                },
            )?;
            let replacement = match selected {
                ResolvedOperation::Intrinsic {
                    primitive, arity, ..
                } => MonoCatNode::CatPrimitive {
                    primitive: *primitive,
                    arity: usize::from(*arity),
                },
                ResolvedOperation::ConstantI64 { value, .. } => {
                    MonoCatNode::CatConstant(value.to_string())
                }
                ResolvedOperation::Function { definition, .. } => {
                    let input = module.graph.add_node(
                        MonoCatNode::CatIdentity,
                        SourceAnchor::Derived {
                            old_id: node.as_u32(),
                            rule: "static evidence erasure",
                        },
                    );
                    MonoCatNode::CatApplyStatic {
                        callee: *definition,
                        args: input,
                    }
                }
            };
            module.graph.nodes[node] = replacement;
            if matches!(module.graph.nodes[node], MonoCatNode::CatApplyStatic { .. }) {
                // Static evidence erasure synthesizes one explicit argument:
                // the current categorical input. Preserve that construction
                // boundary rather than asking the selected callee later.
                module.graph.set_application_argument_count(node, 1);
            }
            module.static_operation_evidence[node] = Some(StaticOperationEvidenceSelection {
                model: evidence.model,
                evidence: evidence_id,
                operation_ordinal: operation,
            });
        }

        // Dropping these tables is the erasure step. They have never been
        // ValueBundles and cannot leak into captures, ownership, LIR, or ABI.
        drop(static_parameters);
        drop(static_captures);
        validate_no_static_evidence(&module)?;
        Ok(EvidenceErasedMonoCatProgram::publish_rewritten(
            module,
            structures,
            EvidenceRewriteCertificate::new(),
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MonomorphicFunctionKey {
    pub generic_definition: DefId,
    pub object_substitutions: Box<[StructureId]>,
    pub resolved_models: Box<[ModelId]>,
    pub resolved_evidence: Box<[EvidenceId]>,
    pub resource_failure_semantics:
        crate::compiler::operational_semantics::ResourceFailureSemantics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialI64Models {
    pub equality_theory: AlgebraicTheoryId,
    pub order_theory: AlgebraicTheoryId,
    pub monoid_theory: AlgebraicTheoryId,
    pub group_theory: AlgebraicTheoryId,
    pub equality: ModelId,
    pub signed_order: ModelId,
    pub additive_monoid: ModelId,
    pub multiplicative_monoid: ModelId,
    pub additive_group: ModelId,
}

/// Registers the minimal trusted-builtin catalog used to bootstrap Phase 9A.
/// Both I64 monoids are canonical on purpose: an unqualified `Monoid<I64>`
/// request is ambiguous and must name the intended model.
pub fn register_initial_i64_models(
    registry: &mut EvidenceRegistry,
    unit: StructureId,
    pair_i64_i64: StructureId,
    i64_structure: StructureId,
    bool_structure: StructureId,
) -> Result<InitialI64Models, EvidenceError> {
    let unary_i64 = ConcreteMorphismSignature {
        source: i64_structure,
        target: i64_structure,
    };
    let binary_i64 = ConcreteMorphismSignature {
        source: pair_i64_i64,
        target: i64_structure,
    };
    let predicate_i64 = ConcreteMorphismSignature {
        source: pair_i64_i64,
        target: bool_structure,
    };
    let unit_i64 = ConcreteMorphismSignature {
        source: unit,
        target: i64_structure,
    };
    let operation = |name: &str, signature: &ConcreteMorphismSignature| TheoryOperation {
        name: name.into(),
        signature: signature.clone(),
    };
    let intrinsic =
        |primitive, signature: &ConcreteMorphismSignature, arity| ResolvedOperation::Intrinsic {
            primitive,
            signature: signature.clone(),
            arity,
        };
    let constant = |value, signature: &ConcreteMorphismSignature| ResolvedOperation::ConstantI64 {
        value,
        signature: signature.clone(),
    };

    let equality_theory = registry.register_theory(AlgebraicTheory {
        name: "Equality".into(),
        sort_count: 1,
        operations: vec![
            operation("eq", &predicate_i64),
            operation("neq", &predicate_i64),
        ]
        .into_boxed_slice(),
        laws: ["reflexive", "symmetric", "transitive"]
            .map(|name| TheoryLaw { name: name.into() })
            .into(),
    });
    let equality = registry.register_model(
        "EqualityI64",
        equality_theory,
        Box::new([i64_structure]),
        vec![
            intrinsic(PrimitiveId::I64Eq, &predicate_i64, 2),
            intrinsic(PrimitiveId::I64Ne, &predicate_i64, 2),
        ]
        .into_boxed_slice(),
        true,
        EvidenceStatus::TrustedBuiltin,
    )?;

    let order_theory = registry.register_theory(AlgebraicTheory {
        name: "SignedOrder".into(),
        sort_count: 1,
        operations: ["lt", "le", "gt", "ge"]
            .map(|name| operation(name, &predicate_i64))
            .into(),
        laws: ["total", "transitive", "antisymmetric"]
            .map(|name| TheoryLaw { name: name.into() })
            .into(),
    });
    let signed_order = registry.register_model(
        "SignedOrderI64",
        order_theory,
        Box::new([i64_structure]),
        [
            PrimitiveId::I64Lt,
            PrimitiveId::I64Le,
            PrimitiveId::I64Gt,
            PrimitiveId::I64Ge,
        ]
        .map(|primitive| intrinsic(primitive, &predicate_i64, 2))
        .into(),
        true,
        EvidenceStatus::TrustedBuiltin,
    )?;

    let monoid_theory = registry.register_theory(AlgebraicTheory {
        name: "Monoid".into(),
        sort_count: 1,
        operations: vec![
            operation("combine", &binary_i64),
            operation("unit", &unit_i64),
        ]
        .into_boxed_slice(),
        laws: ["associative", "left_identity", "right_identity"]
            .map(|name| TheoryLaw { name: name.into() })
            .into(),
    });
    let additive_monoid = registry.register_model(
        "AdditiveMonoidI64",
        monoid_theory,
        Box::new([i64_structure]),
        vec![
            intrinsic(PrimitiveId::I64AddWrapping, &binary_i64, 2),
            constant(0, &unit_i64),
        ]
        .into_boxed_slice(),
        true,
        EvidenceStatus::TrustedBuiltin,
    )?;
    let multiplicative_monoid = registry.register_model(
        "MultiplicativeMonoidI64",
        monoid_theory,
        Box::new([i64_structure]),
        vec![
            intrinsic(PrimitiveId::I64MulWrapping, &binary_i64, 2),
            constant(1, &unit_i64),
        ]
        .into_boxed_slice(),
        true,
        EvidenceStatus::TrustedBuiltin,
    )?;

    let group_theory = registry.register_theory(AlgebraicTheory {
        name: "AdditiveGroup".into(),
        sort_count: 1,
        operations: vec![
            operation("combine", &binary_i64),
            operation("unit", &unit_i64),
            operation("inverse", &unary_i64),
        ]
        .into_boxed_slice(),
        laws: [
            "associative",
            "left_identity",
            "right_identity",
            "left_inverse",
            "right_inverse",
        ]
        .map(|name| TheoryLaw { name: name.into() })
        .into(),
    });
    let additive_group = registry.register_model(
        "AdditiveGroupI64",
        group_theory,
        Box::new([i64_structure]),
        vec![
            intrinsic(PrimitiveId::I64AddWrapping, &binary_i64, 2),
            constant(0, &unit_i64),
            intrinsic(PrimitiveId::I64NegWrapping, &unary_i64, 1),
        ]
        .into_boxed_slice(),
        true,
        EvidenceStatus::TrustedBuiltin,
    )?;

    Ok(InitialI64Models {
        equality_theory,
        order_theory,
        monoid_theory,
        group_theory,
        equality,
        signed_order,
        additive_monoid,
        multiplicative_monoid,
        additive_group,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    use cranelift_entity::{EntityRef, PrimaryMap};
    use std::collections::{HashMap, HashSet};

    fn fixture() -> (EvidenceRegistry, InitialI64Models, StructureId) {
        let unit = StructureId::new(0);
        let pair_i64_i64 = StructureId::new(1);
        let i64_structure = StructureId::new(2);
        let bool_structure = StructureId::new(3);
        let mut registry = EvidenceRegistry::new();
        let models = register_initial_i64_models(
            &mut registry,
            unit,
            pair_i64_i64,
            i64_structure,
            bool_structure,
        )
        .unwrap();
        (registry, models, i64_structure)
    }

    #[test]
    fn resolves_unique_static_i64_equality_model() {
        let (registry, models, i64_structure) = fixture();
        assert_eq!(
            registry
                .resolve(models.equality_theory, &[i64_structure], None)
                .unwrap(),
            EvidenceResolution::Static {
                model: models.equality,
                evidence: registry.model(models.equality).unwrap().evidence,
            }
        );
    }

    #[test]
    fn overlapping_i64_monoids_are_ambiguous_without_explicit_selection() {
        let (registry, models, i64_structure) = fixture();
        let error = registry
            .resolve(models.monoid_theory, &[i64_structure], None)
            .unwrap_err();
        assert_eq!(
            error,
            EvidenceError::AmbiguousModelResolution {
                theory: models.monoid_theory,
                candidates: Box::new([models.additive_monoid, models.multiplicative_monoid]),
            }
        );
        assert!(
            registry
                .resolve(
                    models.monoid_theory,
                    &[i64_structure],
                    Some(models.multiplicative_monoid),
                )
                .is_ok()
        );
    }

    #[test]
    fn missing_model_is_structured_and_fail_closed() {
        let (registry, models, _) = fixture();
        let unknown_carrier = StructureId::new(99);
        assert_eq!(
            registry
                .resolve(models.equality_theory, &[unknown_carrier], None)
                .unwrap_err(),
            EvidenceError::MissingModel {
                theory: models.equality_theory,
                sorts: Box::new([unknown_carrier]),
            }
        );
    }

    #[test]
    fn erasure_rewrites_static_method_and_preserves_only_optimizer_metadata() {
        let (registry, models, _) = fixture();
        let evidence = registry.model(models.equality).unwrap().evidence;
        let mut graph = MonoCatGraph::new();
        let operation = graph.add_node(
            MonoCatNode::CatEvidenceOperation {
                evidence,
                operation: 0,
            },
            SourceAnchor::Synthetic,
        );
        let module = MonoCatModule::new(graph);
        let erased = EvidenceErasure::run(
            EvidenceResolvedModule {
                program: MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new()),
                static_parameters: HashMap::new(),
                static_captures: HashMap::new(),
            },
            &registry,
        )
        .unwrap();
        let erased = erased.module();
        assert_eq!(
            erased.graph.get_node(operation),
            Some(&MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64Eq,
                arity: 2,
            })
        );
        assert!(
            erased
                .graph
                .nodes
                .values()
                .all(|node| !matches!(node, MonoCatNode::CatEvidenceOperation { .. }))
        );
        assert_eq!(
            erased.static_operation_evidence[operation],
            Some(StaticOperationEvidenceSelection {
                model: models.equality,
                evidence,
                operation_ordinal: 0,
            })
        );
    }

    #[test]
    fn callable_materialization_rejects_unerased_static_evidence() {
        let (registry, models, _) = fixture();
        let mut graph = MonoCatGraph::new();
        let node = graph.add_node(
            MonoCatNode::CatEvidenceOperation {
                evidence: registry.model(models.equality).unwrap().evidence,
                operation: 0,
            },
            SourceAnchor::Synthetic,
        );
        let error =
            EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
                MonoCatModule::new(graph),
                StructureGraph::new(),
            ))
            .unwrap_err();
        assert_eq!(
            error,
            EvidenceError::StaticEvidenceReachedCallableMaterialization {
                node: node.as_u32(),
            }
        );
    }

    #[test]
    fn specialization_identity_includes_resolved_model_and_evidence() {
        let (registry, models, i64_structure) = fixture();
        let make_key = |model| MonomorphicFunctionKey {
            generic_definition: DefId::new(7),
            object_substitutions: Box::new([i64_structure]),
            resolved_models: Box::new([model]),
            resolved_evidence: Box::new([registry.model(model).unwrap().evidence]),
            resource_failure_semantics:
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
        };
        let additive = make_key(models.additive_monoid);
        let multiplicative = make_key(models.multiplicative_monoid);
        assert_ne!(additive, multiplicative);
        assert_eq!(HashSet::from([additive, multiplicative]).len(), 2);
    }

    #[test]
    fn specialization_identity_includes_resource_failure_semantics() {
        let (registry, models, i64_structure) = fixture();
        let exact = MonomorphicFunctionKey {
            generic_definition: DefId::new(7),
            object_substitutions: Box::new([i64_structure]),
            resolved_models: Box::new([models.additive_monoid]),
            resolved_evidence: Box::new([registry.model(models.additive_monoid).unwrap().evidence]),
            resource_failure_semantics:
                crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT,
        };
        let relaxed = MonomorphicFunctionKey {
            resource_failure_semantics:
                crate::compiler::operational_semantics::ResourceFailureSemantics {
                    allocation_failure: crate::compiler::operational_semantics::ResourceFailureObservability::OutsideContextualEquivalence,
                    ..crate::compiler::operational_semantics::ResourceFailureSemantics::EXACT
                },
            ..exact.clone()
        };
        assert_ne!(exact, relaxed);
    }

    #[test]
    fn registered_i64_models_select_inline_primitives_and_constants() {
        let (registry, models, _) = fixture();
        let additive = registry.model(models.additive_monoid).unwrap();
        let multiplicative = registry.model(models.multiplicative_monoid).unwrap();
        assert!(matches!(
            additive.operations[0],
            ResolvedOperation::Intrinsic {
                primitive: PrimitiveId::I64AddWrapping,
                ..
            }
        ));
        assert!(matches!(
            additive.operations[1],
            ResolvedOperation::ConstantI64 { value: 0, .. }
        ));
        assert!(matches!(
            multiplicative.operations[0],
            ResolvedOperation::Intrinsic {
                primitive: PrimitiveId::I64MulWrapping,
                ..
            }
        ));
        assert!(matches!(
            multiplicative.operations[1],
            ResolvedOperation::ConstantI64 { value: 1, .. }
        ));
    }

    #[test]
    fn compound_evidence_operation_erases_to_direct_static_application() {
        let carrier = StructureId::new(0);
        let signature = ConcreteMorphismSignature {
            source: carrier,
            target: carrier,
        };
        let mut registry = EvidenceRegistry::new();
        let theory = registry.register_theory(AlgebraicTheory {
            name: "Normalize".into(),
            sort_count: 1,
            operations: Box::new([TheoryOperation {
                name: "normalize".into(),
                signature: signature.clone(),
            }]),
            laws: Box::new([TheoryLaw {
                name: "idempotent".into(),
            }]),
        });
        let helper = DefId::new(4);
        let model = registry
            .register_model(
                "NormalizeI64",
                theory,
                Box::new([carrier]),
                Box::new([ResolvedOperation::Function {
                    definition: helper,
                    signature,
                    entry_signature: CallableEntrySignatureId::new(9),
                }]),
                true,
                EvidenceStatus::Assumed,
            )
            .unwrap();
        let evidence = registry.model(model).unwrap().evidence;
        let mut graph = MonoCatGraph::new();
        let operation = graph.add_node(
            MonoCatNode::CatEvidenceOperation {
                evidence,
                operation: 0,
            },
            SourceAnchor::Synthetic,
        );
        let erased = EvidenceErasure::run(
            EvidenceResolvedModule {
                program: MonomorphizedMonoCatProgram::from_parts(
                    MonoCatModule::new(graph),
                    StructureGraph::new(),
                ),
                static_parameters: HashMap::new(),
                static_captures: HashMap::new(),
            },
            &registry,
        )
        .unwrap();
        let erased = erased.module();
        let Some(MonoCatNode::CatApplyStatic { callee, args }) = erased.graph.get_node(operation)
        else {
            panic!("compound evidence operation did not become CallStatic")
        };
        assert_eq!(*callee, helper);
        assert_eq!(
            erased.graph.get_node(*args),
            Some(&MonoCatNode::CatIdentity)
        );
    }

    #[test]
    fn evidence_status_is_recorded_per_law_not_as_runtime_boolean() {
        let (registry, models, _) = fixture();
        let evidence = registry
            .evidence(registry.model(models.additive_monoid).unwrap().evidence)
            .unwrap();
        assert_eq!(
            evidence.law_statuses.as_ref(),
            [
                EvidenceStatus::TrustedBuiltin,
                EvidenceStatus::TrustedBuiltin,
                EvidenceStatus::TrustedBuiltin,
            ]
        );
    }

    #[test]
    fn certified_policy_rejects_the_specific_tested_only_law() {
        let carrier = StructureId::new(0);
        let signature = ConcreteMorphismSignature {
            source: carrier,
            target: carrier,
        };
        let mut registry = EvidenceRegistry::new();
        let theory = registry.register_theory(AlgebraicTheory {
            name: "CertifiedExample".into(),
            sort_count: 1,
            operations: Box::new([TheoryOperation {
                name: "operation".into(),
                signature: signature.clone(),
            }]),
            laws: ["first", "tested_gap", "third"]
                .map(|name| TheoryLaw { name: name.into() })
                .into(),
        });
        let model = registry
            .register_model_with_law_statuses(
                "MixedQualityModel",
                theory,
                Box::new([carrier]),
                Box::new([ResolvedOperation::Intrinsic {
                    primitive: PrimitiveId::I64NegWrapping,
                    signature,
                    arity: 1,
                }]),
                true,
                Box::new([
                    EvidenceStatus::CertificateChecked,
                    EvidenceStatus::TestedOnly,
                    EvidenceStatus::FormallyVerified,
                ]),
            )
            .unwrap();
        assert_eq!(
            registry
                .resolve_with_policy(theory, &[carrier], Some(model), EvidencePolicy::Certified,)
                .unwrap_err(),
            EvidenceError::InsufficientEvidenceQuality {
                theory,
                model,
                law: "tested_gap".into(),
                required_policy: EvidencePolicy::Certified,
                actual_status: EvidenceStatus::TestedOnly,
            }
        );
        assert!(
            registry
                .resolve_with_policy(theory, &[carrier], Some(model), EvidencePolicy::Bootstrap,)
                .is_ok()
        );
    }

    #[test]
    fn trust_basis_is_classified_by_policy_not_numeric_order() {
        assert!(EvidencePolicy::Standard.accepts(EvidenceStatus::TrustedBuiltin));
        assert!(!EvidencePolicy::Certified.accepts(EvidenceStatus::TrustedBuiltin));
        assert!(!EvidencePolicy::Standard.accepts(EvidenceStatus::TestedOnly));
        assert!(EvidencePolicy::FullyVerified.accepts(EvidenceStatus::FormallyVerified));
        assert!(!EvidencePolicy::FullyVerified.accepts(EvidenceStatus::CertificateChecked));
    }

    #[test]
    fn equality_evidence_erases_to_inline_lir_with_no_call_or_dictionary() {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let bool_structure = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
        let pair_i64_i64 = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![i64_structure, i64_structure],
        });
        let mut registry = EvidenceRegistry::new();
        let models = register_initial_i64_models(
            &mut registry,
            unit,
            pair_i64_i64,
            i64_structure,
            bool_structure,
        )
        .unwrap();
        let evidence = registry.model(models.equality).unwrap().evidence;

        let mut graph = MonoCatGraph::new();
        let operation = graph.add_node(
            MonoCatNode::CatEvidenceOperation {
                evidence,
                operation: 0,
            },
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(operation);
        let mut module = MonoCatModule::new(graph);
        module.definitions = PrimaryMap::new();
        let definition = module.definitions.push(MonoCatDefinition {
            name: "equality_i64_consumer".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 2,
            root: operation,
            signature: Some(ConcreteMorphismSignature {
                source: pair_i64_i64,
                target: bool_structure,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        module.exports.push(definition);
        module.entry_point = Some(definition);

        let erased = EvidenceErasure::run(
            EvidenceResolvedModule {
                program: MonomorphizedMonoCatProgram::from_parts(module, structures.clone()),
                static_parameters: HashMap::from([(definition, vec![evidence].into_boxed_slice())]),
                static_captures: HashMap::new(),
            },
            &registry,
        )
        .unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        let optimized =
            crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                materialized,
                crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                    enabled: false,
                    ..Default::default()
                },
            )
            .unwrap();
        let signed =
            crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(
                optimized,
            )
            .unwrap();
        let lowerable =
            crate::compiler::representation_classifier::RepresentationClassifier::classify(signed)
                .unwrap();
        let lir = crate::compiler::ssa_lowerer::SSALowerer::lower(lowerable).unwrap();
        let (entry, function) = lir
            .functions
            .iter()
            .find(|(_, function)| {
                matches!(
                    function.origin,
                    crate::lir::function::FunctionOrigin::Source(source) if source == definition
                )
            })
            .unwrap();
        let instructions = function
            .blocks
            .values()
            .flat_map(|block| {
                block
                    .instructions
                    .iter()
                    .map(|id| &function.instructions[*id].operation)
            })
            .collect::<Vec<_>>();
        assert!(
            instructions.iter().any(|instruction| matches!(
                instruction,
                crate::lir::inst::Instruction::ICmp { .. }
            ))
        );
        assert!(!instructions.iter().any(|instruction| matches!(
            instruction,
            crate::lir::inst::Instruction::CallStatic { .. }
                | crate::lir::inst::Instruction::CallIndirect { .. }
        )));
        assert!(function.abi_signature.params.iter().all(|parameter| {
            !matches!(
                parameter.role,
                crate::lir::types::AbiParameterRole::HiddenEnvironment
            )
        }));

        let mut interpreter = crate::lir::interpreter::Interpreter::validate(&lir).unwrap();
        let interpreted = interpreter
            .call(
                entry,
                &[
                    crate::lir::interpreter::RuntimeValue::I64(41),
                    crate::lir::interpreter::RuntimeValue::I64(41),
                ],
            )
            .unwrap();
        assert_eq!(
            interpreted.as_slice(),
            &[crate::lir::interpreter::RuntimeValue::I64(1)]
        );
        drop(interpreter);

        let target = lir.selected_target.clone();
        let legal = crate::compiler::storage_legalizer::legalize_storage(
            crate::lir::validated::OwnershipValidatedLirModule::validate(lir).unwrap(),
            &target,
        )
        .unwrap();
        let artifact = crate::codegen::native_jit::compile(legal).unwrap();
        assert_eq!(
            artifact
                .invoke(
                    entry,
                    &[
                        crate::codegen::native_jit::NativeScalar::I64(41),
                        crate::codegen::native_jit::NativeScalar::I64(41),
                    ],
                )
                .unwrap(),
            crate::codegen::native_jit::ExecutionOutcome::Returned(vec![
                crate::codegen::native_jit::NativeScalar::Bool(true),
            ])
        );
        let audit = artifact.audit(entry).unwrap();
        assert_eq!(audit.static_calls, 0);
        assert_eq!(audit.indirect_calls, 0);
    }
}
