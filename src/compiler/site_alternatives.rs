//! Certified site-level optimization alternatives.
//!
//! These records are the proven ground elements consumed by the laminar
//! selector. Discovery is origin-specific; this module validates the shared
//! independence, scalar-weight, and modularity obligations.

use crate::compiler::categorical_egraph::PhysicalPlanCost;
use crate::compiler::certified_matroid::MatroidWeight;
use crate::compiler::matroid_budget::OptimizationAlternativeOrigin;
use crate::compiler::optimizer_fingerprint::StableCandidateFingerprint;
use crate::compiler::site_accounting::{
    CertifiedSiteWeight, OptimizationSiteId, SiteAccountingError, SiteIndependenceCertificate,
    SiteSsaFootprint, certify_site_independence, stable_optimization_site_fingerprint,
    validate_combined_modularity, validate_site_weight, verify_site_independence_certificate,
};
use crate::pcg::ids::{DefId, MonoCatId};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ModularityEvidence {
    ProvenCompositional(StableCandidateFingerprint),
    ExhaustivelyValidatedSmallInstance,
    Unproven,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SiteOptimizationAlternativeCertificate {
    pub origin: OptimizationAlternativeOrigin,
    pub semantic_certificate: StableCandidateFingerprint,
    pub source_site: StableCandidateFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteOptimizationAlternative {
    pub site: OptimizationSiteId,
    pub function: DefId,
    pub candidate: StableCandidateFingerprint,
    /// Candidate-local handles used only for transactional materialization.
    /// They never enter stable site, scope, or tie-break identities.
    pub source_root: MonoCatId,
    pub replacement_root: MonoCatId,
    pub origin: OptimizationAlternativeOrigin,
    pub local_physical_cost: PhysicalPlanCost,
    pub modular_weight: CertifiedSiteWeight,
    pub certificate: SiteOptimizationAlternativeCertificate,
    pub footprint: SiteSsaFootprint,
    pub modularity: ModularityEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedSiteAlternativeSet {
    pub alternatives: Box<[SiteOptimizationAlternative]>,
    pub independence: Box<[SiteIndependenceCertificate]>,
}

pub fn stable_site_ground_element_fingerprint(
    site: OptimizationSiteId,
    semantic_candidate: StableCandidateFingerprint,
) -> StableCandidateFingerprint {
    let mut writer = crate::compiler::optimizer_fingerprint::StableHashWriter::new(
        "loom.optimizer.site-ground-element",
    );
    stable_optimization_site_fingerprint(site).write_canonical(&mut writer);
    semantic_candidate.write_canonical(&mut writer);
    writer.finish()
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SiteAlternativeError {
    #[error(transparent)]
    Accounting(#[from] SiteAccountingError),
    #[error("site or candidate identity is duplicated")]
    DuplicateIdentity,
    #[error("site function identity does not match the alternative owner")]
    FunctionMismatch,
    #[error("the site certificate is not bound to this origin and site")]
    CertificateMismatch,
    #[error("the site lacks admitted modularity evidence")]
    UnprovenModularity,
    #[error("two alternatives for the same function are not independent")]
    DependentSites,
    #[error("the bounded exhaustive modularity audit is too large or found a nonadditive subset")]
    ExhaustiveModularityFailed,
    #[error("one certified matroid selection instance must use exactly one scalar metric")]
    MixedModularMetrics,
}

pub fn exhaustively_validate_small_site_modularity<F>(
    alternatives: &mut [SiteOptimizationAlternative],
    baseline: u32,
    max_sites: usize,
    mut measure: F,
) -> Result<(), SiteAlternativeError>
where
    F: FnMut(&BTreeSet<StableCandidateFingerprint>) -> Result<u32, SiteAlternativeError>,
{
    if alternatives.len() > max_sites || alternatives.len() >= usize::BITS as usize {
        return Err(SiteAlternativeError::ExhaustiveModularityFailed);
    }
    for alternative in alternatives.iter() {
        validate_site_weight(&alternative.modular_weight)?;
    }
    for mask in 0_usize..(1_usize << alternatives.len()) {
        let selected = alternatives
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1_usize << index) != 0)
            .map(|(_, alternative)| alternative.candidate)
            .collect::<BTreeSet<_>>();
        let expected = alternatives
            .iter()
            .filter(|alternative| selected.contains(&alternative.candidate))
            .try_fold(0_i64, |sum, alternative| {
                sum.checked_add(alternative.modular_weight.delta.0)
            })
            .ok_or(SiteAlternativeError::ExhaustiveModularityFailed)?;
        let measured = i64::from(baseline)
            .checked_sub(i64::from(measure(&selected)?))
            .ok_or(SiteAlternativeError::ExhaustiveModularityFailed)?;
        if measured != expected {
            return Err(SiteAlternativeError::ExhaustiveModularityFailed);
        }
    }
    for alternative in alternatives.iter_mut() {
        alternative.modularity = ModularityEvidence::ExhaustivelyValidatedSmallInstance;
    }
    Ok(())
}

/// Implements `impl:OPT-SITE-ALTERNATIVE-VALIDATOR`.
/// Implements `impl:OPT-MATROID-SINGLE-METRIC`.
/// Requirements: `OPT-SITE-ALTERNATIVE-001`, `OPT-SITE-INDEPENDENCE-001`.
pub fn certify_site_alternatives(
    mut alternatives: Vec<SiteOptimizationAlternative>,
) -> Result<CertifiedSiteAlternativeSet, SiteAlternativeError> {
    alternatives.sort_by_key(|alternative| alternative.candidate);
    let mut sites = BTreeSet::new();
    let mut candidates = BTreeSet::new();
    let mut declared_metric = None;
    for alternative in alternatives.iter() {
        if alternative.function != alternative.site.function {
            return Err(SiteAlternativeError::FunctionMismatch);
        }
        let stable_site = stable_optimization_site_fingerprint(alternative.site);
        if !sites.insert(stable_site) || !candidates.insert(alternative.candidate) {
            return Err(SiteAlternativeError::DuplicateIdentity);
        }
        if alternative.certificate.origin != alternative.origin
            || alternative.certificate.source_site != stable_site
        {
            return Err(SiteAlternativeError::CertificateMismatch);
        }
        validate_site_weight(&alternative.modular_weight)?;
        if declared_metric.is_some_and(|metric| metric != alternative.modular_weight.metric) {
            return Err(SiteAlternativeError::MixedModularMetrics);
        }
        declared_metric = Some(alternative.modular_weight.metric);
        if matches!(alternative.modularity, ModularityEvidence::Unproven) {
            return Err(SiteAlternativeError::UnprovenModularity);
        }
    }
    let mut independence = Vec::new();
    for left_index in 0..alternatives.len() {
        for right_index in (left_index + 1)..alternatives.len() {
            let left = &alternatives[left_index];
            let right = &alternatives[right_index];
            if left.function != right.function {
                continue;
            }
            let certificate =
                certify_site_independence(left.site, &left.footprint, right.site, &right.footprint)
                    .map_err(|_| SiteAlternativeError::DependentSites)?;
            verify_site_independence_certificate(&certificate, &left.footprint, &right.footprint)?;
            independence.push(certificate);
        }
    }
    Ok(CertifiedSiteAlternativeSet {
        alternatives: alternatives.into_boxed_slice(),
        independence: independence.into_boxed_slice(),
    })
}

/// Implements `impl:OPT-SITE-MODULARITY-VALIDATOR`.
/// Requirement: `OPT-SITE-MODULARITY-001`.
pub fn validate_site_set_materialization(
    certified: &CertifiedSiteAlternativeSet,
    accepted: &BTreeSet<StableCandidateFingerprint>,
    measured_original: u32,
    measured_replacement: u32,
) -> Result<(), SiteAlternativeError> {
    let weights = certified
        .alternatives
        .iter()
        .filter(|alternative| accepted.contains(&alternative.candidate))
        .map(|alternative| alternative.modular_weight)
        .collect::<Vec<_>>();
    validate_combined_modularity(&weights, measured_original, measured_replacement)?;
    Ok(())
}

pub fn total_weight_by_function(
    certified: &CertifiedSiteAlternativeSet,
) -> BTreeMap<DefId, MatroidWeight> {
    let mut totals = BTreeMap::<DefId, i64>::new();
    for alternative in certified.alternatives.iter() {
        let total = totals.entry(alternative.function).or_default();
        *total = total.saturating_add(alternative.modular_weight.delta.0);
    }
    totals
        .into_iter()
        .map(|(definition, weight)| (definition, MatroidWeight(weight)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::EvidencePolicy;
    use crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy;
    use crate::compiler::optimizer_fingerprint::PlanningSemanticContextFingerprint;
    use crate::compiler::site_accounting::{
        BoundaryValueClass, BoundaryValueUse, CertifiedModularMetric,
        OptimizationOperationFingerprint, StableSourceRegionFingerprint,
    };
    use crate::compiler::target_layout::SelectedTarget;
    use cranelift_entity::EntityRef;

    fn fp(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn alternative(site_number: u64, weight: i64) -> SiteOptimizationAlternative {
        let function = DefId::new(0);
        let site = OptimizationSiteId {
            function,
            source_region: StableSourceRegionFingerprint(fp(100 + site_number)),
            operation: OptimizationOperationFingerprint(fp(200)),
        };
        let stable_site = stable_optimization_site_fingerprint(site);
        let internal = fp(1_000 + site_number);
        let shared = fp(9_000);
        SiteOptimizationAlternative {
            site,
            function,
            candidate: fp(500 + site_number),
            source_root: MonoCatId::new(0),
            replacement_root: MonoCatId::new(1),
            origin: OptimizationAlternativeOrigin::TraversalFusion,
            local_physical_cost: PhysicalPlanCost {
                backend_instructions: u32::try_from(20 - weight).unwrap(),
                ..PhysicalPlanCost::default()
            },
            modular_weight: CertifiedSiteWeight {
                site,
                metric: CertifiedModularMetric::BackendLegalInstructionReduction,
                delta: MatroidWeight(weight),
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
                source_site: stable_site,
            },
            footprint: SiteSsaFootprint {
                internal_nodes: BTreeSet::from([internal]),
                internal_definitions: BTreeSet::from([internal]),
                internal_uses: BTreeSet::new(),
                boundary_inputs: Box::new([BoundaryValueUse {
                    value: shared,
                    class: BoundaryValueClass::BorrowedUnchanged,
                }]),
                boundary_outputs: BTreeSet::from([fp(2_000 + site_number)]),
                phi_inputs: BTreeSet::new(),
                phi_destinations: BTreeSet::new(),
                control_predicates: BTreeSet::new(),
                rewritten_control_predicates: BTreeSet::new(),
                ownership_atoms: BTreeSet::new(),
                borrow_regions: BTreeSet::new(),
                cleanup_obligations: BTreeSet::new(),
                recognition_root: Some(fp(3_000 + site_number)),
                abi_before: Some(fp(4_000)),
                abi_after: Some(fp(4_000)),
            },
            modularity: ModularityEvidence::ExhaustivelyValidatedSmallInstance,
        }
    }

    #[test]
    fn three_disjoint_option_sites_form_certified_independent_alternatives() {
        let certified = certify_site_alternatives(vec![
            alternative(1, 1),
            alternative(2, 3),
            alternative(3, 2),
        ])
        .unwrap();
        assert_eq!(certified.alternatives.len(), 3);
        assert_eq!(certified.independence.len(), 3);
        assert_eq!(
            total_weight_by_function(&certified)[&DefId::new(0)],
            MatroidWeight(6)
        );
    }

    #[test]
    fn cross_site_flow_and_unproven_modularity_never_enter_the_ground_set() {
        let left = alternative(1, 2);
        let mut right = alternative(2, 2);
        right.footprint.internal_uses.insert(fp(1_001));
        assert_eq!(
            certify_site_alternatives(vec![left, right]),
            Err(SiteAlternativeError::DependentSites)
        );

        let mut unproven = alternative(3, 2);
        unproven.modularity = ModularityEvidence::Unproven;
        assert_eq!(
            certify_site_alternatives(vec![unproven]),
            Err(SiteAlternativeError::UnprovenModularity)
        );
    }

    #[test]
    fn combined_materialization_must_equal_the_certified_modular_sum() {
        let certified =
            certify_site_alternatives(vec![alternative(1, 3), alternative(2, 2)]).unwrap();
        let accepted = certified
            .alternatives
            .iter()
            .map(|alternative| alternative.candidate)
            .collect::<BTreeSet<_>>();
        validate_site_set_materialization(&certified, &accepted, 40, 35).unwrap();
        assert_eq!(
            validate_site_set_materialization(&certified, &accepted, 40, 34),
            Err(SiteAlternativeError::Accounting(
                SiteAccountingError::NonModular
            ))
        );
    }

    #[test]
    fn bounded_exhaustive_modularity_checks_every_subset() {
        let mut alternatives = vec![alternative(1, 3), alternative(2, 2)];
        for alternative in alternatives.iter_mut() {
            alternative.modularity = ModularityEvidence::Unproven;
        }
        let weights = alternatives
            .iter()
            .map(|alternative| (alternative.candidate, alternative.modular_weight.delta.0))
            .collect::<BTreeMap<_, _>>();
        exhaustively_validate_small_site_modularity(&mut alternatives, 20, 4, |selected| {
            let gain = selected
                .iter()
                .map(|candidate| weights[candidate])
                .sum::<i64>();
            Ok(u32::try_from(20_i64 - gain).unwrap())
        })
        .unwrap();
        assert!(alternatives.iter().all(|alternative| matches!(
            alternative.modularity,
            ModularityEvidence::ExhaustivelyValidatedSmallInstance
        )));
    }

    #[test]
    fn one_matroid_selection_instance_rejects_mixed_scalar_metrics() {
        let first = alternative(1, 2);
        let mut second = alternative(2, 2);
        second.modular_weight.metric = CertifiedModularMetric::TraversalPassReduction;
        assert_eq!(
            certify_site_alternatives(vec![first, second]),
            Err(SiteAlternativeError::MixedModularMetrics)
        );
    }
}
