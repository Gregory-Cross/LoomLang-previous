//! Hierarchical module/function/site optimization budgets.
//!
//! Selection is theorem-backed only for certified independent site alternatives
//! and one scalar modular objective. Materialization remains a separate exact
//! transaction and may roll back a selected function if downstream measurement
//! contradicts its local modular summaries.

use crate::compiler::certified_matroid::{
    ModularObjectiveCertificate, WeightedMatroidElement, stable_ground_set_fingerprint,
};
use crate::compiler::evidence::EvidenceErasedModule;
use crate::compiler::laminar_matroid::{
    CertifiedLaminarScope, LaminarMatroidCertificate, LaminarMatroidError, LaminarScopeId,
    LaminarSelectionCertificate, StableLaminarConstructionFingerprint,
    maximum_weight_laminar_independent_set, stable_laminar_construction_fingerprint,
    stable_laminar_scope_fingerprint, verify_laminar_selection_certificate,
};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use crate::compiler::site_alternatives::{
    CertifiedSiteAlternativeSet, SiteAlternativeError, validate_site_set_materialization,
};
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaminarOptimizationBudget {
    pub module_capacity: u32,
    pub default_function_capacity: u32,
    pub function_capacities: BTreeMap<StableCandidateFingerprint, u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaminarBudgetDecision {
    pub candidate: StableCandidateFingerprint,
    pub function_scope: StableCandidateFingerprint,
    pub site_scope: StableCandidateFingerprint,
    pub weight: i64,
    pub selected: bool,
    pub committed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaminarBudgetSelectionReport {
    pub module_capacity: u32,
    pub ground_set_size: usize,
    pub scope_count: usize,
    pub hierarchy_depth: u32,
    pub decisions: Box<[LaminarBudgetDecision]>,
    pub certificate: LaminarSelectionCertificate,
    pub rolled_back_functions: Box<[StableCandidateFingerprint]>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LaminarBudgetError {
    #[error(transparent)]
    Matroid(#[from] LaminarMatroidError),
    #[error(transparent)]
    Site(#[from] SiteAlternativeError),
    #[error("a site alternative names a missing function")]
    MissingFunction,
    #[error("the function-name map is incomplete or stale")]
    FunctionIdentityMismatch,
    #[error("the canonical laminar hierarchy does not match the alternatives")]
    HierarchyMismatch,
    #[error("transactional site materialization failed")]
    Materialization,
}

pub fn stable_function_budget_fingerprint(name: &str) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.laminar-function-scope");
    writer.write_str(name);
    writer.finish()
}

fn stable_site_scope_fingerprint(site: StableCandidateFingerprint) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.laminar-site-scope");
    site.write_canonical(&mut writer);
    writer.finish()
}

fn build_hierarchy(
    alternatives: &CertifiedSiteAlternativeSet,
    function_names: &BTreeMap<DefId, String>,
    budget: &LaminarOptimizationBudget,
) -> Result<LaminarMatroidCertificate, LaminarBudgetError> {
    let mut elements = alternatives
        .alternatives
        .iter()
        .map(|alternative| alternative.candidate)
        .collect::<Vec<_>>();
    elements.sort();
    let mut by_function = BTreeMap::<StableCandidateFingerprint, Vec<_>>::new();
    for alternative in alternatives.alternatives.iter() {
        let name = function_names
            .get(&alternative.function)
            .ok_or(LaminarBudgetError::MissingFunction)?;
        by_function
            .entry(stable_function_budget_fingerprint(name))
            .or_default()
            .push(alternative);
    }
    let mut scopes = Vec::new();
    scopes.push(CertifiedLaminarScope {
        id: LaminarScopeId(0),
        semantic_identity: stable_laminar_scope_fingerprint("module"),
        parent: None,
        capacity: budget
            .module_capacity
            .min(u32::try_from(elements.len()).unwrap_or(u32::MAX)),
        members: elements.clone().into_boxed_slice(),
    });
    for (function_scope, mut function_alternatives) in by_function {
        function_alternatives.sort_by_key(|alternative| alternative.candidate);
        let function_id = LaminarScopeId(u32::try_from(scopes.len()).unwrap_or(u32::MAX));
        let function_members = function_alternatives
            .iter()
            .map(|alternative| alternative.candidate)
            .collect::<Vec<_>>();
        let capacity = budget
            .function_capacities
            .get(&function_scope)
            .copied()
            .unwrap_or(budget.default_function_capacity)
            .min(u32::try_from(function_members.len()).unwrap_or(u32::MAX));
        scopes.push(CertifiedLaminarScope {
            id: function_id,
            semantic_identity: crate::compiler::laminar_matroid::StableLaminarScopeFingerprint(
                function_scope,
            ),
            parent: Some(LaminarScopeId(0)),
            capacity,
            members: function_members.into_boxed_slice(),
        });
        for alternative in function_alternatives {
            let site = crate::compiler::site_accounting::stable_optimization_site_fingerprint(
                alternative.site,
            );
            let site_scope = stable_site_scope_fingerprint(site);
            scopes.push(CertifiedLaminarScope {
                id: LaminarScopeId(u32::try_from(scopes.len()).unwrap_or(u32::MAX)),
                semantic_identity: crate::compiler::laminar_matroid::StableLaminarScopeFingerprint(
                    site_scope,
                ),
                parent: Some(function_id),
                capacity: 1,
                members: Box::new([alternative.candidate]),
            });
        }
    }
    let mut certificate = LaminarMatroidCertificate {
        ground_set: stable_ground_set_fingerprint(&elements),
        scopes: scopes.into_boxed_slice(),
        root: LaminarScopeId(0),
        construction_fingerprint: StableLaminarConstructionFingerprint(StableCandidateFingerprint(
            [0; 4],
        )),
    };
    certificate.construction_fingerprint = stable_laminar_construction_fingerprint(&certificate)?;
    Ok(certificate)
}

/// Implements `impl:OPT-LAMINAR-BUDGET`.
/// Requirement: `OPT-LAMINAR-BUDGET-001`.
pub fn select_laminar_optimization_budget(
    alternatives: &CertifiedSiteAlternativeSet,
    function_names: &BTreeMap<DefId, String>,
    budget: &LaminarOptimizationBudget,
) -> Result<LaminarBudgetSelectionReport, LaminarBudgetError> {
    let construction = build_hierarchy(alternatives, function_names, budget)?;
    let objective = ModularObjectiveCertificate {
        elements: alternatives
            .alternatives
            .iter()
            .map(|alternative| WeightedMatroidElement {
                candidate: alternative.candidate,
                weight: alternative.modular_weight.delta,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    };
    let certificate = maximum_weight_laminar_independent_set(construction, objective)?;
    verify_laminar_budget_certificate(&certificate, alternatives, function_names, budget)?;
    let accepted = certificate
        .accepted
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let decisions = alternatives
        .alternatives
        .iter()
        .map(|alternative| {
            let function_name = &function_names[&alternative.function];
            let function_scope = stable_function_budget_fingerprint(function_name);
            let site = crate::compiler::site_accounting::stable_optimization_site_fingerprint(
                alternative.site,
            );
            LaminarBudgetDecision {
                candidate: alternative.candidate,
                function_scope,
                site_scope: stable_site_scope_fingerprint(site),
                weight: alternative.modular_weight.delta.0,
                selected: accepted.contains(&alternative.candidate),
                committed: false,
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Ok(LaminarBudgetSelectionReport {
        module_capacity: budget.module_capacity,
        ground_set_size: alternatives.alternatives.len(),
        scope_count: certificate.construction.scopes.len(),
        hierarchy_depth: 3,
        decisions,
        certificate,
        rolled_back_functions: Box::new([]),
    })
}

/// Implements `impl:OPT-LAMINAR-MODULARITY-CHECK`.
/// Requirements: `OPT-LAMINAR-MODULARITY-CHECK-001`.
pub fn verify_laminar_budget_certificate(
    certificate: &LaminarSelectionCertificate,
    alternatives: &CertifiedSiteAlternativeSet,
    function_names: &BTreeMap<DefId, String>,
    budget: &LaminarOptimizationBudget,
) -> Result<(), LaminarBudgetError> {
    verify_laminar_selection_certificate(certificate)?;
    let expected = build_hierarchy(alternatives, function_names, budget)?;
    if certificate.construction != expected {
        return Err(LaminarBudgetError::HierarchyMismatch);
    }
    let expected_objective = alternatives
        .alternatives
        .iter()
        .map(|alternative| (alternative.candidate, alternative.modular_weight.delta))
        .collect::<BTreeMap<_, _>>();
    let actual_objective = certificate
        .objective
        .elements
        .iter()
        .map(|element| (element.candidate, element.weight))
        .collect::<BTreeMap<_, _>>();
    if expected_objective != actual_objective {
        return Err(LaminarBudgetError::HierarchyMismatch);
    }
    Ok(())
}

fn replace_children(node: &MonoCatNode, children: &[MonoCatId]) -> Option<MonoCatNode> {
    Some(match (node, children) {
        (MonoCatNode::CatCompose { .. }, [outer, inner]) => MonoCatNode::CatCompose {
            outer: *outer,
            inner: *inner,
        },
        (MonoCatNode::CatFanout { .. }, [left, right]) => MonoCatNode::CatFanout {
            left: *left,
            right: *right,
        },
        (MonoCatNode::CatCase { .. }, [left, right]) => MonoCatNode::CatCase {
            left: *left,
            right: *right,
        },
        _ if children.is_empty() => node.clone(),
        _ => return None,
    })
}

fn rebuild_selected_sites(
    transaction: &mut MonoCatModule,
    original: &MonoCatModule,
    node: MonoCatId,
    replacements: &HashMap<MonoCatId, MonoCatId>,
    memo: &mut HashMap<MonoCatId, MonoCatId>,
) -> Result<MonoCatId, LaminarBudgetError> {
    if let Some(replacement) = replacements.get(&node) {
        return Ok(*replacement);
    }
    if let Some(rebuilt) = memo.get(&node) {
        return Ok(*rebuilt);
    }
    let mut old_children = Vec::new();
    original.graph.nodes[node].visit_children(|child| old_children.push(child));
    let new_children = old_children
        .iter()
        .map(|child| rebuild_selected_sites(transaction, original, *child, replacements, memo))
        .collect::<Result<Vec<_>, _>>()?;
    if old_children == new_children {
        memo.insert(node, node);
        return Ok(node);
    }
    let rebuilt_node = replace_children(&original.graph.nodes[node], &new_children)
        .ok_or(LaminarBudgetError::Materialization)?;
    let rebuilt = transaction
        .graph
        .add_node(rebuilt_node, original.graph.provenance[node].clone());
    transaction.node_signatures[rebuilt] =
        original.node_signatures.get(node).and_then(Clone::clone);
    transaction.node_semantic_signatures[rebuilt] = original
        .node_semantic_signatures
        .get(node)
        .copied()
        .flatten();
    memo.insert(node, rebuilt);
    Ok(rebuilt)
}

pub fn materialize_site_subset(
    original: &MonoCatModule,
    working: &MonoCatModule,
    alternatives: &[crate::compiler::site_alternatives::SiteOptimizationAlternative],
    selected: &BTreeSet<StableCandidateFingerprint>,
) -> Result<MonoCatModule, LaminarBudgetError> {
    let mut transaction = working.clone();
    for (definition, original_definition) in original.definitions.iter() {
        let replacements = alternatives
            .iter()
            .filter(|alternative| {
                alternative.function == definition && selected.contains(&alternative.candidate)
            })
            .map(|alternative| (alternative.source_root, alternative.replacement_root))
            .collect::<HashMap<_, _>>();
        transaction.definitions[definition].root = if replacements.is_empty() {
            original_definition.root
        } else {
            rebuild_selected_sites(
                &mut transaction,
                original,
                original_definition.root,
                &replacements,
                &mut HashMap::new(),
            )?
        };
    }
    Ok(transaction)
}

/// Implements `impl:OPT-SITE-TRANSACTION`.
/// Implements `impl:OPT-LAMINAR-COMPILER-INTEGRATION`.
/// Requirements: `OPT-SITE-TRANSACTION-001`, `OPT-LAMINAR-COMPILER-INTEGRATION-001`.
pub fn apply_laminar_budget_transactionally<F>(
    original: &MonoCatModule,
    working: &mut MonoCatModule,
    alternatives: &CertifiedSiteAlternativeSet,
    function_names: &BTreeMap<DefId, String>,
    budget: &LaminarOptimizationBudget,
    mut measure: F,
) -> Result<LaminarBudgetSelectionReport, LaminarBudgetError>
where
    F: FnMut(&MonoCatModule, DefId) -> Result<u32, LaminarBudgetError>,
{
    let mut report = select_laminar_optimization_budget(alternatives, function_names, budget)?;
    let accepted = report
        .certificate
        .accepted
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let mut rolled_back = BTreeSet::new();
    for (definition, original_definition) in original.definitions.iter() {
        if !alternatives
            .alternatives
            .iter()
            .any(|alternative| alternative.function == definition)
        {
            continue;
        }
        let selected = alternatives
            .alternatives
            .iter()
            .filter(|alternative| {
                alternative.function == definition && accepted.contains(&alternative.candidate)
            })
            .collect::<Vec<_>>();
        if selected.is_empty() {
            working.definitions[definition].root = original_definition.root;
            continue;
        }
        let replacements = selected
            .iter()
            .map(|alternative| (alternative.source_root, alternative.replacement_root))
            .collect::<HashMap<_, _>>();
        let mut transaction = working.clone();
        let rebuilt = rebuild_selected_sites(
            &mut transaction,
            original,
            original_definition.root,
            &replacements,
            &mut HashMap::new(),
        )?;
        transaction.definitions[definition].root = rebuilt;
        if EvidenceErasedModule::validate(transaction.clone()).is_err() {
            rolled_back.insert(stable_function_budget_fingerprint(
                &original_definition.name,
            ));
            working.definitions[definition].root = original_definition.root;
            continue;
        }
        let original_measurement = measure(original, definition)?;
        let replacement_measurement = measure(&transaction, definition)?;
        let selected_candidates = selected
            .iter()
            .map(|alternative| alternative.candidate)
            .collect::<BTreeSet<_>>();
        if validate_site_set_materialization(
            alternatives,
            &selected_candidates,
            original_measurement,
            replacement_measurement,
        )
        .is_err()
        {
            rolled_back.insert(stable_function_budget_fingerprint(
                &original_definition.name,
            ));
            working.definitions[definition].root = original_definition.root;
            continue;
        }
        *working = transaction;
        for decision in report.decisions.iter_mut() {
            if selected_candidates.contains(&decision.candidate) {
                decision.committed = true;
            }
        }
    }
    report.rolled_back_functions = rolled_back
        .into_iter()
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::categorical_egraph::PhysicalPlanCost;
    use crate::compiler::evidence::EvidencePolicy;
    use crate::compiler::matroid_budget::OptimizationAlternativeOrigin;
    use crate::compiler::optimizer_fingerprint::{
        FloatingPointOptimizationPolicy, PlanningSemanticContextFingerprint,
    };
    use crate::compiler::site_accounting::{
        BoundaryValueClass, BoundaryValueUse, CertifiedModularMetric, CertifiedSiteWeight,
        OptimizationOperationFingerprint, OptimizationSiteId, SiteSsaFootprint,
        StableSourceRegionFingerprint, stable_optimization_site_fingerprint,
    };
    use crate::compiler::site_alternatives::{
        ModularityEvidence, SiteOptimizationAlternative, SiteOptimizationAlternativeCertificate,
        certify_site_alternatives,
    };
    use crate::compiler::target_layout::SelectedTarget;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::structure_graph::{ConcreteStructure, StructureGraph};
    use cranelift_entity::EntityRef;

    fn fp(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn alternative(function: DefId, site_number: u64, weight: i64) -> SiteOptimizationAlternative {
        let site = OptimizationSiteId {
            function,
            source_region: StableSourceRegionFingerprint(fp(100 + site_number)),
            operation: OptimizationOperationFingerprint(fp(200)),
        };
        SiteOptimizationAlternative {
            site,
            function,
            candidate: fp(500 + site_number),
            source_root: MonoCatId::new(0),
            replacement_root: MonoCatId::new(1),
            origin: OptimizationAlternativeOrigin::TraversalFusion,
            local_physical_cost: PhysicalPlanCost::default(),
            modular_weight: CertifiedSiteWeight {
                site,
                metric: CertifiedModularMetric::BackendLegalInstructionReduction,
                delta: crate::compiler::certified_matroid::MatroidWeight(weight),
                original_region: site.source_region,
                replacement_region: StableSourceRegionFingerprint(fp(300 + site_number)),
                original_metric: 20,
                replacement_metric: u32::try_from(20 - weight).unwrap(),
                planning_context: PlanningSemanticContextFingerprint::new(
                    &SelectedTarget::bootstrap_host(),
                    EvidencePolicy::Standard,
                    FloatingPointOptimizationPolicy::STRICT_IEEE,
                ),
            },
            certificate: SiteOptimizationAlternativeCertificate {
                origin: OptimizationAlternativeOrigin::TraversalFusion,
                semantic_certificate: fp(700 + site_number),
                source_site: stable_optimization_site_fingerprint(site),
            },
            footprint: SiteSsaFootprint {
                internal_nodes: BTreeSet::from([fp(1_000 + site_number)]),
                boundary_inputs: Box::new([BoundaryValueUse {
                    value: fp(9_000),
                    class: BoundaryValueClass::BorrowedUnchanged,
                }]),
                recognition_root: Some(fp(3_000 + site_number)),
                abi_before: Some(fp(4_000)),
                abi_after: Some(fp(4_000)),
                ..SiteSsaFootprint::default()
            },
            modularity: ModularityEvidence::ExhaustivelyValidatedSmallInstance,
        }
    }

    fn three_sites() -> (CertifiedSiteAlternativeSet, BTreeMap<DefId, String>) {
        let function = DefId::new(0);
        let alternatives = certify_site_alternatives(vec![
            alternative(function, 1, 1),
            alternative(function, 2, 3),
            alternative(function, 3, 2),
        ])
        .unwrap();
        (alternatives, BTreeMap::from([(function, "f".into())]))
    }

    #[test]
    fn function_capacities_select_the_highest_weight_sites() {
        let (alternatives, names) = three_sites();
        for (capacity, expected) in [(0, 0), (1, 1), (2, 2), (3, 3)] {
            let report = select_laminar_optimization_budget(
                &alternatives,
                &names,
                &LaminarOptimizationBudget {
                    module_capacity: 3,
                    default_function_capacity: capacity,
                    function_capacities: BTreeMap::new(),
                },
            )
            .unwrap();
            assert_eq!(report.certificate.accepted.len(), expected);
            if capacity == 2 {
                assert_eq!(report.certificate.total_weight, 5);
            }
        }
    }

    #[test]
    fn module_capacity_selects_the_global_best_sites_across_functions() {
        let first = DefId::new(0);
        let second = DefId::new(1);
        let alternatives = certify_site_alternatives(vec![
            alternative(first, 1, 2),
            alternative(first, 2, 5),
            alternative(second, 3, 4),
            alternative(second, 4, 1),
        ])
        .unwrap();
        let names = BTreeMap::from([(first, "a".into()), (second, "b".into())]);
        let report = select_laminar_optimization_budget(
            &alternatives,
            &names,
            &LaminarOptimizationBudget {
                module_capacity: 2,
                default_function_capacity: 2,
                function_capacities: BTreeMap::new(),
            },
        )
        .unwrap();
        assert_eq!(report.certificate.total_weight, 9);
        assert_eq!(report.certificate.accepted.len(), 2);

        let none = select_laminar_optimization_budget(
            &alternatives,
            &names,
            &LaminarOptimizationBudget {
                module_capacity: 0,
                default_function_capacity: 2,
                function_capacities: BTreeMap::new(),
            },
        )
        .unwrap();
        assert!(none.certificate.accepted.is_empty());
    }

    #[test]
    fn candidate_order_and_function_capacity_overrides_are_deterministic() {
        let first = DefId::new(0);
        let second = DefId::new(1);
        let input = vec![
            alternative(first, 1, 2),
            alternative(first, 2, 5),
            alternative(second, 3, 4),
        ];
        let forward = certify_site_alternatives(input.clone()).unwrap();
        let reverse = certify_site_alternatives(input.into_iter().rev().collect()).unwrap();
        let names = BTreeMap::from([(first, "a".into()), (second, "b".into())]);
        let first_scope = stable_function_budget_fingerprint("a");
        let budget = LaminarOptimizationBudget {
            module_capacity: 3,
            default_function_capacity: 2,
            function_capacities: BTreeMap::from([(first_scope, 0)]),
        };
        let forward_report = select_laminar_optimization_budget(&forward, &names, &budget).unwrap();
        let reverse_report = select_laminar_optimization_budget(&reverse, &names, &budget).unwrap();
        assert_eq!(forward_report.certificate, reverse_report.certificate);
        assert_eq!(forward_report.certificate.accepted.as_ref(), &[fp(503)]);
    }

    #[test]
    fn hierarchy_and_weight_tampering_fail_closed() {
        let (alternatives, names) = three_sites();
        let budget = LaminarOptimizationBudget {
            module_capacity: 2,
            default_function_capacity: 2,
            function_capacities: BTreeMap::new(),
        };
        let mut report =
            select_laminar_optimization_budget(&alternatives, &names, &budget).unwrap();
        report.certificate.construction.scopes[0].capacity = 3;
        assert!(
            verify_laminar_budget_certificate(&report.certificate, &alternatives, &names, &budget)
                .is_err()
        );
    }

    #[test]
    fn nonadditive_transaction_rolls_back_the_function() {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let mut original = MonoCatModule::new(MonoCatGraph::new());
        let source = original
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        original.node_signatures[source] = Some(ConcreteMorphismSignature {
            source: unit,
            target: unit,
        });
        let function = original.definitions.push(MonoCatDefinition {
            name: "f".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: source,
            signature: Some(ConcreteMorphismSignature {
                source: unit,
                target: unit,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        let mut working = original.clone();
        let replacement = working
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        working.node_signatures[replacement] = Some(ConcreteMorphismSignature {
            source: unit,
            target: unit,
        });
        let mut alternative = alternative(function, 1, 2);
        alternative.source_root = source;
        alternative.replacement_root = replacement;
        let alternatives = certify_site_alternatives(vec![alternative]).unwrap();
        let names = BTreeMap::from([(function, "f".into())]);
        let report = apply_laminar_budget_transactionally(
            &original,
            &mut working,
            &alternatives,
            &names,
            &LaminarOptimizationBudget {
                module_capacity: 1,
                default_function_capacity: 1,
                function_capacities: BTreeMap::new(),
            },
            |module, definition| {
                Ok(if module.definitions[definition].root == source {
                    10
                } else {
                    9
                })
            },
        )
        .unwrap();
        assert_eq!(working.definitions[function].root, source);
        assert_eq!(report.rolled_back_functions.len(), 1);
        assert!(!report.decisions[0].committed);
    }

    #[test]
    fn exact_transaction_commits_the_selected_site() {
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let mut original = MonoCatModule::new(MonoCatGraph::new());
        let source = original
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        original.node_signatures[source] = Some(ConcreteMorphismSignature {
            source: unit,
            target: unit,
        });
        let function = original.definitions.push(MonoCatDefinition {
            name: "f".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root: source,
            signature: Some(ConcreteMorphismSignature {
                source: unit,
                target: unit,
            }),
            provenance: SourceAnchor::Synthetic,
        });
        let mut working = original.clone();
        let replacement = working
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        working.node_signatures[replacement] = Some(ConcreteMorphismSignature {
            source: unit,
            target: unit,
        });
        let mut alternative = alternative(function, 1, 2);
        alternative.source_root = source;
        alternative.replacement_root = replacement;
        let alternatives = certify_site_alternatives(vec![alternative]).unwrap();
        let names = BTreeMap::from([(function, "f".into())]);
        let report = apply_laminar_budget_transactionally(
            &original,
            &mut working,
            &alternatives,
            &names,
            &LaminarOptimizationBudget {
                module_capacity: 1,
                default_function_capacity: 1,
                function_capacities: BTreeMap::new(),
            },
            |module, definition| {
                Ok(if module.definitions[definition].root == source {
                    10
                } else {
                    8
                })
            },
        )
        .unwrap();
        assert_eq!(working.definitions[function].root, replacement);
        assert!(report.rolled_back_functions.is_empty());
        assert!(report.decisions[0].committed);
    }
}
