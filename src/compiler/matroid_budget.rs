//! Certified function-level optimization budgeting.
//!
//! Each eligible whole-function alternative belongs to one function partition;
//! rank truncation limits the number of optimized functions. Only exact positive
//! backend-instruction reductions enter the modular objective.

use crate::compiler::categorical_egraph::{FunctionOptimizationReport, PhysicalPlanCost};
use crate::compiler::certified_matroid::{
    CertifiedPartition, MatroidConstructionCertificate, MatroidSelectionCertificate,
    MatroidSelectionError, MatroidWeight, ModularObjectiveCertificate, PartitionMatroidCertificate,
    WeightedMatroidElement, maximum_weight_independent_set, stable_ground_set_fingerprint,
    verify_matroid_selection_certificate,
};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::pcg::ids::DefId;
use crate::pcg::module::MonoCatModule;
use cranelift_entity::SecondaryMap;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OptimizationAlternativeOrigin {
    CategoricalEGraph,
    AssociativeSchedule,
    TraversalFusion,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OptimizationAlternativeCertificate {
    CategoricalEGraph {
        certificate_hash: u64,
    },
    AssociativeSchedule,
    TraversalFusion {
        certificate_fingerprint: StableCandidateFingerprint,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionOptimizationAlternative {
    pub function: DefId,
    pub function_name: String,
    pub partition: StableCandidateFingerprint,
    pub candidate: StableCandidateFingerprint,
    pub origin: OptimizationAlternativeOrigin,
    pub original_physical_cost: PhysicalPlanCost,
    pub physical_cost: PhysicalPlanCost,
    pub modular_weight: MatroidWeight,
    pub certificate: OptimizationAlternativeCertificate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MatroidBudgetDecision {
    pub definition_name: String,
    pub candidate: StableCandidateFingerprint,
    pub origin: OptimizationAlternativeOrigin,
    pub backend_instruction_reduction: i64,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MatroidBudgetSelectionReport {
    pub requested_rank: u32,
    pub effective_rank: u32,
    pub eligible_candidates: usize,
    pub decisions: Box<[MatroidBudgetDecision]>,
    pub certificate: MatroidSelectionCertificate,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MatroidBudgetError {
    #[error(transparent)]
    Selection(#[from] MatroidSelectionError),
    #[error("the budget certificate objective does not match exact physical planning")]
    PhysicalObjectiveMismatch,
    #[error("the budget certificate partition does not match function ownership")]
    PhysicalConstructionMismatch,
}

fn function_partition_fingerprint(definition_name: &str) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.function-partition");
    writer.write_str(definition_name);
    writer.finish()
}

fn budget_element_fingerprint(
    partition: StableCandidateFingerprint,
    candidate: StableCandidateFingerprint,
    origin: OptimizationAlternativeOrigin,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.function-budget-element");
    partition.write_canonical(&mut writer);
    candidate.write_canonical(&mut writer);
    writer.write_u8(match origin {
        OptimizationAlternativeOrigin::CategoricalEGraph => 0,
        OptimizationAlternativeOrigin::AssociativeSchedule => 1,
        OptimizationAlternativeOrigin::TraversalFusion => 2,
    });
    writer.finish()
}

#[cfg(feature = "traversal-fusion-pilot")]
fn traversal_certificate_fingerprint(
    certificate: &crate::compiler::option_fusion::TraversalFusionCertificate,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.validated-traversal-certificate");
    certificate.source_hash.write_canonical(&mut writer);
    certificate.target_hash.write_canonical(&mut writer);
    certificate.functor_model.0.write_canonical(&mut writer);
    certificate.map_operation.0.write_canonical(&mut writer);
    certificate.fusion_evidence.0.write_canonical(&mut writer);
    certificate.outer_function.0.write_canonical(&mut writer);
    certificate.inner_function.0.write_canonical(&mut writer);
    certificate.source_contract.0.write_canonical(&mut writer);
    certificate.target_contract.0.write_canonical(&mut writer);
    certificate
        .resource_semantics
        .0
        .write_canonical(&mut writer);
    certificate.input_hash.write_canonical(&mut writer);
    writer.finish()
}

fn exact_profitable_categorical_alternative(
    definition: DefId,
    definition_name: &str,
    report: &FunctionOptimizationReport,
) -> Option<FunctionOptimizationAlternative> {
    if report.regions.len() != 1 {
        return None;
    }
    #[cfg(feature = "categorical-egraph-pilot")]
    if !report.associative_regions.is_empty() {
        return None;
    }
    #[cfg(feature = "traversal-fusion-pilot")]
    if !report.option_fusion_regions.is_empty() {
        return None;
    }
    let region = &report.regions[0];
    if region.selected_candidate_index == 0 || region.replacement_root.is_none() {
        return None;
    }
    let original = region.candidates.first()?;
    let selected = region.candidates.get(region.selected_candidate_index)?;
    if original.failure.is_some() || selected.failure.is_some() || !selected.selected {
        return None;
    }
    let original_cost = original.physical_cost?;
    let selected_cost = selected.physical_cost?;
    let reduction = i64::from(original_cost.backend_instructions)
        .checked_sub(i64::from(selected_cost.backend_instructions))?;
    if reduction <= 0 {
        return None;
    }
    let _original_fingerprint =
        StableCandidateFingerprint::from_hexadecimal(original.stable_fingerprint.as_deref()?)?;
    let semantic_candidate =
        StableCandidateFingerprint::from_hexadecimal(selected.stable_fingerprint.as_deref()?)?;
    let partition = function_partition_fingerprint(definition_name);
    Some(FunctionOptimizationAlternative {
        function: definition,
        function_name: definition_name.to_owned(),
        partition,
        candidate: budget_element_fingerprint(
            partition,
            semantic_candidate,
            OptimizationAlternativeOrigin::CategoricalEGraph,
        ),
        origin: OptimizationAlternativeOrigin::CategoricalEGraph,
        original_physical_cost: original_cost,
        physical_cost: selected_cost,
        modular_weight: MatroidWeight(reduction),
        certificate: OptimizationAlternativeCertificate::CategoricalEGraph {
            certificate_hash: region.certificate_hash?,
        },
    })
}

#[cfg(feature = "traversal-fusion-pilot")]
fn exact_profitable_traversal_alternative(
    definition: DefId,
    definition_name: &str,
    report: &FunctionOptimizationReport,
) -> Option<FunctionOptimizationAlternative> {
    // Until independently materialized mixed-stage variants exist, a traversal
    // alternative is admitted only when it is the sole transformation of the
    // function. This keeps rollback transactional and exact.
    if !report.regions.is_empty() || !report.associative_regions.is_empty() {
        return None;
    }
    if report.option_fusion_regions.len() != 1 {
        return None;
    }
    let region = &report.option_fusion_regions[0];
    if !region.selected_fused || !region.certificate_validated || region.fused_root.is_none() {
        return None;
    }
    let original = region.candidates.iter().find(|candidate| {
        candidate.kind == crate::compiler::option_fusion::OptionFusionCandidateKind::Original
    })?;
    let selected = region.candidates.iter().find(|candidate| {
        candidate.kind == crate::compiler::option_fusion::OptionFusionCandidateKind::Fused
            && candidate.selected
    })?;
    if original.failure.is_some() || selected.failure.is_some() {
        return None;
    }
    let original_cost = original.physical_cost?;
    let selected_cost = selected.physical_cost?;
    let reduction = i64::from(original_cost.backend_instructions)
        .checked_sub(i64::from(selected_cost.backend_instructions))?;
    if reduction <= 0 {
        return None;
    }
    let _original_fingerprint =
        StableCandidateFingerprint::from_hexadecimal(&original.stable_fingerprint)?;
    let semantic_candidate =
        StableCandidateFingerprint::from_hexadecimal(&selected.stable_fingerprint)?;
    let partition = function_partition_fingerprint(definition_name);
    Some(FunctionOptimizationAlternative {
        function: definition,
        function_name: definition_name.to_owned(),
        partition,
        candidate: budget_element_fingerprint(
            partition,
            semantic_candidate,
            OptimizationAlternativeOrigin::TraversalFusion,
        ),
        origin: OptimizationAlternativeOrigin::TraversalFusion,
        original_physical_cost: original_cost,
        physical_cost: selected_cost,
        modular_weight: MatroidWeight(reduction),
        certificate: OptimizationAlternativeCertificate::TraversalFusion {
            certificate_fingerprint: traversal_certificate_fingerprint(
                region.certificate.as_ref()?,
            ),
        },
    })
}

fn exact_profitable_alternatives(
    definition: DefId,
    definition_name: &str,
    report: &FunctionOptimizationReport,
) -> Vec<FunctionOptimizationAlternative> {
    let mut alternatives = Vec::new();
    if let Some(alternative) =
        exact_profitable_categorical_alternative(definition, definition_name, report)
    {
        alternatives.push(alternative);
    }
    #[cfg(feature = "traversal-fusion-pilot")]
    if let Some(alternative) =
        exact_profitable_traversal_alternative(definition, definition_name, report)
    {
        alternatives.push(alternative);
    }
    alternatives
}

fn build_budget_certificate(
    alternatives: &[FunctionOptimizationAlternative],
    requested_rank: u32,
) -> Result<MatroidSelectionCertificate, MatroidSelectionError> {
    let elements = alternatives
        .iter()
        .map(|alternative| alternative.candidate)
        .collect::<Vec<_>>();
    let mut elements_by_partition = BTreeMap::<_, Vec<_>>::new();
    for alternative in alternatives {
        elements_by_partition
            .entry(alternative.partition)
            .or_default()
            .push(alternative.candidate);
    }
    let parts = elements_by_partition
        .into_iter()
        .map(|(id, mut elements)| {
            elements.sort();
            CertifiedPartition {
                id,
                capacity: 1,
                elements: elements.into_boxed_slice(),
            }
        })
        .collect::<Vec<_>>();
    let effective_rank = requested_rank.min(u32::try_from(parts.len()).unwrap_or(u32::MAX));
    let construction = MatroidConstructionCertificate::Truncation {
        base: Box::new(MatroidConstructionCertificate::Partition(
            PartitionMatroidCertificate {
                ground_set: stable_ground_set_fingerprint(&elements),
                parts: parts.into_boxed_slice(),
            },
        )),
        rank: effective_rank,
    };
    let objective = ModularObjectiveCertificate {
        elements: alternatives
            .iter()
            .map(|alternative| WeightedMatroidElement {
                candidate: alternative.candidate,
                weight: alternative.modular_weight,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    };
    maximum_weight_independent_set(construction, objective)
}

/// Implements `impl:OPT-MATROID-BUDGET-VALIDATOR`.
/// Implements `impl:OPT-MATROID-FUSION-BUDGET-VALIDATOR`.
/// Requirements: `OPT-MATROID-BUDGET-001`, `OPT-MATROID-FUSION-BUDGET-001`.
pub(crate) fn validate_budget_certificate_against_physical_costs(
    certificate: &MatroidSelectionCertificate,
    alternatives: &[FunctionOptimizationAlternative],
) -> Result<(), MatroidBudgetError> {
    verify_matroid_selection_certificate(certificate)?;
    let expected_certificate = build_budget_certificate(alternatives, certificate.rank_limit)?;
    if certificate.ground_set != expected_certificate.ground_set
        || certificate.construction != expected_certificate.construction
    {
        return Err(MatroidBudgetError::PhysicalConstructionMismatch);
    }
    if alternatives.iter().any(|alternative| {
        i64::from(alternative.original_physical_cost.backend_instructions)
            .checked_sub(i64::from(alternative.physical_cost.backend_instructions))
            != Some(alternative.modular_weight.0)
            || alternative.modular_weight.0 <= 0
    }) {
        return Err(MatroidBudgetError::PhysicalObjectiveMismatch);
    }
    let expected = alternatives
        .iter()
        .map(|alternative| (alternative.candidate, alternative.modular_weight))
        .collect::<BTreeMap<_, _>>();
    let actual = certificate
        .objective
        .elements
        .iter()
        .map(|element| (element.candidate, element.weight))
        .collect::<BTreeMap<_, _>>();
    if expected != actual {
        return Err(MatroidBudgetError::PhysicalObjectiveMismatch);
    }
    Ok(())
}

/// Implements `impl:OPT-MATROID-BUDGET`.
/// Implements `impl:OPT-MATROID-FUSION-BUDGET`.
/// Requirements: `OPT-MATROID-BUDGET-001`, `OPT-MATROID-FUSION-BUDGET-001`.
pub fn apply_partition_matroid_budget(
    original: &MonoCatModule,
    optimized: &mut MonoCatModule,
    reports: &mut SecondaryMap<DefId, Option<FunctionOptimizationReport>>,
    requested_rank: u32,
) -> Result<MatroidBudgetSelectionReport, MatroidBudgetError> {
    let mut alternatives = original
        .definitions
        .iter()
        .flat_map(|(definition, original_definition)| {
            let report = reports.get(definition)?.as_ref()?;
            Some(exact_profitable_alternatives(
                definition,
                &original_definition.name,
                report,
            ))
        })
        .flatten()
        .collect::<Vec<_>>();
    alternatives.sort_by(|left, right| left.candidate.cmp(&right.candidate));

    let certificate = build_budget_certificate(&alternatives, requested_rank)?;
    validate_budget_certificate_against_physical_costs(&certificate, &alternatives)?;
    let accepted = certificate
        .accepted
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let selected_definitions = alternatives
        .iter()
        .filter(|alternative| accepted.contains(&alternative.candidate))
        .map(|alternative| alternative.function)
        .collect::<BTreeSet<_>>();

    for (definition, original_definition) in original.definitions.iter() {
        let selected = selected_definitions.contains(&definition);
        if !selected {
            optimized.definitions[definition].root = original_definition.root;
        }
        if let Some(report) = reports.get_mut(definition).and_then(Option::as_mut) {
            report.matroid_budget_selected = Some(selected);
        }
    }

    let decisions = alternatives
        .iter()
        .map(|alternative| MatroidBudgetDecision {
            definition_name: alternative.function_name.clone(),
            candidate: alternative.candidate,
            origin: alternative.origin,
            backend_instruction_reduction: alternative.modular_weight.0,
            selected: accepted.contains(&alternative.candidate),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Ok(MatroidBudgetSelectionReport {
        requested_rank,
        effective_rank: certificate.rank_limit,
        eligible_candidates: alternatives.len(),
        decisions,
        certificate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::categorical_egraph::{
        CandidatePlanningReport, PhysicalOptimizationProfile, PhysicalPlanCost,
        RegionOptimizationReport, SemanticCandidateCost,
    };
    #[cfg(feature = "traversal-fusion-pilot")]
    use crate::compiler::categorical_egraph::{
        OptionFusionCandidatePlanningReport, OptionFusionRegionOptimizationReport,
    };
    #[cfg(feature = "traversal-fusion-pilot")]
    use crate::compiler::optimizer_fingerprint::{
        ModelSemanticFingerprint, ResolvedOperationFingerprint,
        ResourceFailureSemanticsFingerprint, StableCallableFingerprint,
        TraversalExecutionContractFingerprint, TraversalFusionEvidenceFingerprint,
    };
    #[cfg(feature = "traversal-fusion-pilot")]
    use crate::compiler::option_fusion::{OptionFusionCandidateKind, TraversalFusionCertificate};
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;

    fn fingerprint(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn alternative(partition: u64, candidate: u64, weight: i64) -> FunctionOptimizationAlternative {
        alternative_with_origin(
            partition,
            candidate,
            weight,
            OptimizationAlternativeOrigin::CategoricalEGraph,
        )
    }

    fn alternative_with_origin(
        partition: u64,
        candidate: u64,
        weight: i64,
        origin: OptimizationAlternativeOrigin,
    ) -> FunctionOptimizationAlternative {
        FunctionOptimizationAlternative {
            function: DefId::from_u32(partition as u32),
            function_name: format!("function_{partition}"),
            partition: fingerprint(100 + partition),
            candidate: fingerprint(candidate),
            origin,
            original_physical_cost: PhysicalPlanCost {
                backend_instructions: u32::try_from(weight.saturating_mul(2)).unwrap_or_default(),
                ..PhysicalPlanCost::default()
            },
            physical_cost: PhysicalPlanCost {
                backend_instructions: u32::try_from(weight).unwrap_or_default(),
                ..PhysicalPlanCost::default()
            },
            modular_weight: MatroidWeight(weight),
            certificate: OptimizationAlternativeCertificate::CategoricalEGraph {
                certificate_hash: candidate,
            },
        }
    }

    #[test]
    fn four_functions_rank_two_selects_two_largest_improvements() {
        let alternatives = [
            alternative(0, 1, 2),
            alternative(1, 2, 9),
            alternative(2, 3, 4),
            alternative(3, 4, 7),
        ];
        let certificate = build_budget_certificate(&alternatives, 2).unwrap();
        assert_eq!(
            certificate.accepted.as_ref(),
            &[fingerprint(2), fingerprint(4)]
        );
    }

    #[test]
    fn traversal_fusion_budget_ranks_zero_one_two_and_all_are_exact() {
        let alternatives = [
            alternative_with_origin(0, 1, 2, OptimizationAlternativeOrigin::TraversalFusion),
            alternative_with_origin(1, 2, 9, OptimizationAlternativeOrigin::TraversalFusion),
            alternative_with_origin(2, 3, 4, OptimizationAlternativeOrigin::TraversalFusion),
            alternative_with_origin(3, 4, 7, OptimizationAlternativeOrigin::TraversalFusion),
        ];
        assert!(
            build_budget_certificate(&alternatives, 0)
                .unwrap()
                .accepted
                .is_empty()
        );
        assert_eq!(
            build_budget_certificate(&alternatives, 1)
                .unwrap()
                .accepted
                .as_ref(),
            &[fingerprint(2)]
        );
        assert_eq!(
            build_budget_certificate(&alternatives, 2)
                .unwrap()
                .accepted
                .as_ref(),
            &[fingerprint(2), fingerprint(4)]
        );
        assert_eq!(
            build_budget_certificate(&alternatives, 99)
                .unwrap()
                .accepted
                .len(),
            4
        );
    }

    #[test]
    fn one_function_partition_selects_at_most_one_alternative() {
        let alternatives = [
            alternative_with_origin(0, 1, 2, OptimizationAlternativeOrigin::CategoricalEGraph),
            alternative_with_origin(0, 2, 9, OptimizationAlternativeOrigin::TraversalFusion),
            alternative_with_origin(0, 3, 7, OptimizationAlternativeOrigin::AssociativeSchedule),
        ];
        let certificate = build_budget_certificate(&alternatives, 3).unwrap();
        assert_eq!(certificate.accepted.as_ref(), &[fingerprint(2)]);
    }

    #[test]
    fn insertion_order_and_rank_extremes_are_deterministic() {
        let forward = [
            alternative(0, 1, 2),
            alternative(1, 2, 9),
            alternative(2, 3, 4),
        ];
        let reverse = [
            alternative(2, 3, 4),
            alternative(1, 2, 9),
            alternative(0, 1, 2),
        ];
        let first = build_budget_certificate(&forward, 2).unwrap();
        let second = build_budget_certificate(&reverse, 2).unwrap();
        assert_eq!(first.accepted, second.accepted);
        assert!(
            build_budget_certificate(&forward, 0)
                .unwrap()
                .accepted
                .is_empty()
        );
        assert_eq!(
            build_budget_certificate(&forward, 99)
                .unwrap()
                .accepted
                .len(),
            3
        );
    }

    #[test]
    fn tampered_physical_weight_is_rejected() {
        let alternatives = [alternative(0, 1, 2), alternative(1, 2, 9)];
        let mut certificate = build_budget_certificate(&alternatives, 1).unwrap();
        certificate.objective.elements[0].weight = MatroidWeight(3);
        assert_eq!(
            validate_budget_certificate_against_physical_costs(&certificate, &alternatives),
            Err(MatroidBudgetError::PhysicalObjectiveMismatch)
        );
    }

    #[test]
    fn tampered_alternative_weight_and_partition_are_rejected() {
        let mut alternatives = [alternative(0, 1, 2), alternative(1, 2, 9)];
        let certificate = build_budget_certificate(&alternatives, 1).unwrap();
        alternatives[0].modular_weight = MatroidWeight(3);
        assert_eq!(
            validate_budget_certificate_against_physical_costs(&certificate, &alternatives),
            Err(MatroidBudgetError::PhysicalObjectiveMismatch)
        );

        let alternatives = [alternative(0, 1, 2), alternative(1, 2, 9)];
        let mut certificate = build_budget_certificate(&alternatives, 1).unwrap();
        let MatroidConstructionCertificate::Truncation { base, .. } = &mut certificate.construction
        else {
            panic!("expected truncation");
        };
        let MatroidConstructionCertificate::Partition(partition) = base.as_mut() else {
            panic!("expected partition");
        };
        partition.parts[0].id = fingerprint(9999);
        assert_eq!(
            validate_budget_certificate_against_physical_costs(&certificate, &alternatives),
            Err(MatroidBudgetError::PhysicalConstructionMismatch)
        );
    }

    fn planning_report(
        fingerprint: StableCandidateFingerprint,
        backend_instructions: Option<u32>,
        selected: bool,
    ) -> CandidatePlanningReport {
        CandidatePlanningReport {
            stable_hash: fingerprint.tie_break(),
            stable_fingerprint: Some(fingerprint.hexadecimal()),
            semantic_cost: SemanticCandidateCost::default(),
            physical_cost: backend_instructions.map(|backend_instructions| PhysicalPlanCost {
                backend_instructions,
                ..PhysicalPlanCost::default()
            }),
            failure: None,
            selected,
            planning_micros: 0,
            representation_cache_hits: None,
            representation_cache_misses: None,
            layout_cache_hits: None,
            layout_cache_misses: None,
            abi_cache_hits: None,
            abi_cache_misses: None,
            effect_cache_hits: None,
            effect_cache_misses: None,
            evidence_cache_hits: None,
            evidence_cache_misses: None,
            primitive_cache_hits: None,
            primitive_cache_misses: None,
            representation_classification_micros: 0,
            ssa_lowering_micros: 0,
            ownership_validation_micros: 0,
            storage_legalization_micros: 0,
        }
    }

    fn function_report(
        original_root: crate::pcg::ids::MonoCatId,
        replacement_root: crate::pcg::ids::MonoCatId,
        original_instructions: Option<u32>,
        selected_instructions: Option<u32>,
    ) -> FunctionOptimizationReport {
        FunctionOptimizationReport {
            regions: vec![RegionOptimizationReport {
                original_root,
                replacement_root: Some(replacement_root),
                original_nodes: 1,
                optimized_nodes: 1,
                peak_egraph_nodes: 1,
                peak_egraph_classes: 1,
                certificate_steps: 1,
                elapsed_micros: 0,
                fallback: None,
                certificate_hash: Some(1),
                candidate_count: 2,
                valid_candidate_count: usize::from(selected_instructions.is_some()) + 1,
                physical_frontier_size: 1,
                selected_candidate_hash: Some(replacement_root.as_u32().into()),
                selected_candidate_fingerprint: Some(
                    fingerprint(1000 + u64::from(replacement_root.as_u32())).hexadecimal(),
                ),
                selected_candidate_index: 1,
                selected_profile: PhysicalOptimizationProfile::Balanced,
                candidate_generation_micros: 0,
                candidate_planning_micros: 0,
                selection_micros: 0,
                candidates: vec![
                    planning_report(
                        fingerprint(10 + u64::from(original_root.as_u32())),
                        original_instructions,
                        false,
                    ),
                    planning_report(
                        fingerprint(1000 + u64::from(replacement_root.as_u32())),
                        selected_instructions,
                        true,
                    ),
                ],
            }],
            associative_regions: Vec::new(),
            matroid_budget_selected: None,
            #[cfg(feature = "traversal-fusion-pilot")]
            option_fusion_regions: Vec::new(),
        }
    }

    #[cfg(feature = "traversal-fusion-pilot")]
    fn traversal_certificate(seed: u64) -> TraversalFusionCertificate {
        TraversalFusionCertificate {
            source_hash: fingerprint(seed),
            target_hash: fingerprint(seed + 1),
            functor_model: ModelSemanticFingerprint(fingerprint(seed + 2)),
            map_operation: ResolvedOperationFingerprint(fingerprint(seed + 3)),
            fusion_evidence: TraversalFusionEvidenceFingerprint(fingerprint(seed + 4)),
            outer_function: StableCallableFingerprint(fingerprint(seed + 5)),
            inner_function: StableCallableFingerprint(fingerprint(seed + 6)),
            source_contract: TraversalExecutionContractFingerprint(fingerprint(seed + 7)),
            target_contract: TraversalExecutionContractFingerprint(fingerprint(seed + 7)),
            resource_semantics: ResourceFailureSemanticsFingerprint(fingerprint(seed + 8)),
            input_hash: fingerprint(seed + 9),
        }
    }

    #[cfg(feature = "traversal-fusion-pilot")]
    fn traversal_function_report(
        original_root: crate::pcg::ids::MonoCatId,
        fused_root: crate::pcg::ids::MonoCatId,
        original_instructions: u32,
        fused_instructions: u32,
        certificate_validated: bool,
    ) -> FunctionOptimizationReport {
        let original_fingerprint = fingerprint(400 + u64::from(original_root.as_u32()));
        let fused_fingerprint = fingerprint(800 + u64::from(fused_root.as_u32()));
        FunctionOptimizationReport {
            regions: Vec::new(),
            associative_regions: Vec::new(),
            matroid_budget_selected: None,
            option_fusion_regions: vec![OptionFusionRegionOptimizationReport {
                original_root,
                fused_root: Some(fused_root),
                selected_fused: true,
                selected_fingerprint: fused_fingerprint.hexadecimal(),
                certificate_validated,
                certificate: Some(traversal_certificate(1000)),
                candidates: vec![
                    OptionFusionCandidatePlanningReport {
                        kind: OptionFusionCandidateKind::Original,
                        stable_fingerprint: original_fingerprint.hexadecimal(),
                        physical_cost: Some(PhysicalPlanCost {
                            backend_instructions: original_instructions,
                            ..PhysicalPlanCost::default()
                        }),
                        failure: None,
                        selected: false,
                        planning_micros: 0,
                        planning_cache: Default::default(),
                    },
                    OptionFusionCandidatePlanningReport {
                        kind: OptionFusionCandidateKind::Fused,
                        stable_fingerprint: fused_fingerprint.hexadecimal(),
                        physical_cost: Some(PhysicalPlanCost {
                            backend_instructions: fused_instructions,
                            ..PhysicalPlanCost::default()
                        }),
                        failure: None,
                        selected: true,
                        planning_micros: 0,
                        planning_cache: Default::default(),
                    },
                ],
                #[cfg(feature = "laminar-matroid-pilot")]
                site: None,
                #[cfg(feature = "laminar-matroid-pilot")]
                site_footprint: None,
            }],
        }
    }

    #[cfg(feature = "traversal-fusion-pilot")]
    #[test]
    fn valid_traversal_fusion_enters_budget_with_exact_physical_weight() {
        let mut graph = MonoCatGraph::new();
        let original_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let fused_root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let report = traversal_function_report(original_root, fused_root, 11, 4, true);
        let alternatives =
            exact_profitable_alternatives(DefId::from_u32(0), "option_fusion", &report);
        assert_eq!(alternatives.len(), 1);
        assert_eq!(
            alternatives[0].origin,
            OptimizationAlternativeOrigin::TraversalFusion
        );
        assert_eq!(alternatives[0].modular_weight, MatroidWeight(7));
        assert!(matches!(
            alternatives[0].certificate,
            OptimizationAlternativeCertificate::TraversalFusion { .. }
        ));
    }

    #[cfg(feature = "traversal-fusion-pilot")]
    #[test]
    fn invalid_traversal_fusion_evidence_never_enters_ground_set() {
        let mut graph = MonoCatGraph::new();
        let original_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let fused_root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let report = traversal_function_report(original_root, fused_root, 11, 4, false);
        assert!(
            exact_profitable_alternatives(DefId::from_u32(0), "invalid_option_fusion", &report,)
                .is_empty()
        );
    }

    #[test]
    fn invalid_physical_candidate_never_enters_ground_set_and_is_rolled_back() {
        let mut graph = MonoCatGraph::new();
        let original_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let replacement_root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let mut original = MonoCatModule::new(graph);
        let definition = original.definitions.push(MonoCatDefinition {
            name: "invalid_candidate".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: original_root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        let mut optimized = original.clone();
        optimized.definitions[definition].root = replacement_root;
        let mut reports = SecondaryMap::new();
        reports[definition] = Some(function_report(
            original_root,
            replacement_root,
            Some(2),
            None,
        ));
        let report =
            apply_partition_matroid_budget(&original, &mut optimized, &mut reports, 1).unwrap();
        assert_eq!(report.eligible_candidates, 0);
        assert_eq!(optimized.definitions[definition].root, original_root);
        assert_eq!(
            reports[definition]
                .as_ref()
                .unwrap()
                .matroid_budget_selected,
            Some(false)
        );
    }
}
