//! Certified function-level optimization budgeting.
//!
//! Each eligible whole-function alternative belongs to one function partition;
//! rank truncation limits the number of optimized functions. Only exact positive
//! backend-instruction reductions enter the modular objective.

use crate::compiler::categorical_egraph::FunctionOptimizationReport;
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FunctionCandidateAlternative {
    pub definition: DefId,
    pub definition_name: String,
    pub partition: StableCandidateFingerprint,
    pub candidate: StableCandidateFingerprint,
    pub weight: MatroidWeight,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MatroidBudgetDecision {
    pub definition_name: String,
    pub candidate: StableCandidateFingerprint,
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
}

fn function_partition_fingerprint(
    definition_name: &str,
    original: StableCandidateFingerprint,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.function-partition");
    writer.write_str(definition_name);
    original.write_canonical(&mut writer);
    writer.finish()
}

fn budget_element_fingerprint(
    partition: StableCandidateFingerprint,
    candidate: StableCandidateFingerprint,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.function-budget-element");
    partition.write_canonical(&mut writer);
    candidate.write_canonical(&mut writer);
    writer.finish()
}

fn exact_profitable_alternative(
    definition: DefId,
    definition_name: &str,
    report: &FunctionOptimizationReport,
) -> Option<FunctionCandidateAlternative> {
    if report.regions.len() != 1 {
        return None;
    }
    #[cfg(feature = "categorical-egraph-pilot")]
    if !report.associative_regions.is_empty() {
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
    let original_fingerprint =
        StableCandidateFingerprint::from_hexadecimal(original.stable_fingerprint.as_deref()?)?;
    let semantic_candidate =
        StableCandidateFingerprint::from_hexadecimal(selected.stable_fingerprint.as_deref()?)?;
    let partition = function_partition_fingerprint(definition_name, original_fingerprint);
    Some(FunctionCandidateAlternative {
        definition,
        definition_name: definition_name.to_owned(),
        partition,
        candidate: budget_element_fingerprint(partition, semantic_candidate),
        weight: MatroidWeight(reduction),
    })
}

fn build_budget_certificate(
    alternatives: &[FunctionCandidateAlternative],
    requested_rank: u32,
) -> Result<MatroidSelectionCertificate, MatroidSelectionError> {
    let elements = alternatives
        .iter()
        .map(|alternative| alternative.candidate)
        .collect::<Vec<_>>();
    let parts = alternatives
        .iter()
        .map(|alternative| CertifiedPartition {
            id: alternative.partition,
            capacity: 1,
            elements: Box::new([alternative.candidate]),
        })
        .collect::<Vec<_>>();
    let effective_rank = requested_rank.min(u32::try_from(alternatives.len()).unwrap_or(u32::MAX));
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
                weight: alternative.weight,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    };
    maximum_weight_independent_set(construction, objective)
}

/// Implements `impl:OPT-MATROID-BUDGET-VALIDATOR`.
/// Requirements: `OPT-MATROID-BUDGET-001`.
pub(crate) fn validate_budget_certificate_against_physical_costs(
    certificate: &MatroidSelectionCertificate,
    alternatives: &[FunctionCandidateAlternative],
) -> Result<(), MatroidBudgetError> {
    verify_matroid_selection_certificate(certificate)?;
    let expected = alternatives
        .iter()
        .map(|alternative| (alternative.candidate, alternative.weight))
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
/// Requirements: `OPT-MATROID-BUDGET-001`.
pub fn apply_partition_matroid_budget(
    original: &MonoCatModule,
    optimized: &mut MonoCatModule,
    reports: &mut SecondaryMap<DefId, Option<FunctionOptimizationReport>>,
    requested_rank: u32,
) -> Result<MatroidBudgetSelectionReport, MatroidBudgetError> {
    let mut alternatives = original
        .definitions
        .iter()
        .filter_map(|(definition, original_definition)| {
            let report = reports.get(definition)?.as_ref()?;
            exact_profitable_alternative(definition, &original_definition.name, report)
        })
        .collect::<Vec<_>>();
    alternatives.sort_by(|left, right| left.candidate.cmp(&right.candidate));

    let certificate = build_budget_certificate(&alternatives, requested_rank)?;
    validate_budget_certificate_against_physical_costs(&certificate, &alternatives)?;
    let accepted = certificate
        .accepted
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let by_definition = alternatives
        .iter()
        .map(|alternative| (alternative.definition, alternative.candidate))
        .collect::<BTreeMap<_, _>>();

    for (definition, original_definition) in original.definitions.iter() {
        let selected = by_definition
            .get(&definition)
            .is_some_and(|candidate| accepted.contains(candidate));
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
            definition_name: alternative.definition_name.clone(),
            candidate: alternative.candidate,
            backend_instruction_reduction: alternative.weight.0,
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
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;

    fn fingerprint(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn alternative(partition: u64, candidate: u64, weight: i64) -> FunctionCandidateAlternative {
        FunctionCandidateAlternative {
            definition: DefId::from_u32(partition as u32),
            definition_name: format!("function_{partition}"),
            partition: fingerprint(100 + partition),
            candidate: fingerprint(candidate),
            weight: MatroidWeight(weight),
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
    fn one_function_partition_selects_at_most_one_alternative() {
        let mut alternatives = [
            alternative(0, 1, 2),
            alternative(0, 2, 9),
            alternative(0, 3, 7),
        ];
        for alternative in &mut alternatives {
            alternative.partition = fingerprint(100);
        }
        let elements = alternatives
            .iter()
            .map(|item| item.candidate)
            .collect::<Vec<_>>();
        let construction = MatroidConstructionCertificate::Truncation {
            base: Box::new(MatroidConstructionCertificate::Partition(
                PartitionMatroidCertificate {
                    ground_set: stable_ground_set_fingerprint(&elements),
                    parts: Box::new([CertifiedPartition {
                        id: fingerprint(100),
                        capacity: 1,
                        elements: elements.into_boxed_slice(),
                    }]),
                },
            )),
            rank: 1,
        };
        let objective = ModularObjectiveCertificate {
            elements: alternatives
                .iter()
                .map(|item| WeightedMatroidElement {
                    candidate: item.candidate,
                    weight: item.weight,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        };
        let certificate = maximum_weight_independent_set(construction, objective).unwrap();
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
        }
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
