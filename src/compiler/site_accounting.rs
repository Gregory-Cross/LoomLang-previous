//! Certified accounting for independently selectable optimization sites.
//!
//! Site accounting is deliberately independent of any particular selector.
//! It proves one scalar modular benefit, def-use separation, and semantic
//! variant-dispatch changes before an alternative may enter a matroid ground
//! set.

use crate::compiler::certified_matroid::MatroidWeight;
use crate::compiler::optimizer_fingerprint::{
    PlanningSemanticContextFingerprint, StableCandidateFingerprint, StableHashWriter,
};
use crate::pcg::ids::DefId;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StableSourceRegionFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct OptimizationOperationFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StableFootprintFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StableSiteIndependenceFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OptimizationSiteId {
    pub function: DefId,
    pub source_region: StableSourceRegionFingerprint,
    pub operation: OptimizationOperationFingerprint,
}

pub fn stable_optimization_site_fingerprint(
    site: OptimizationSiteId,
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.site");
    // `DefId` is deliberately excluded: it is local to the owning module.
    site.source_region.0.write_canonical(&mut writer);
    site.operation.0.write_canonical(&mut writer);
    writer.finish()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CertifiedModularMetric {
    BackendLegalInstructionReduction,
    LirInstructionReduction,
    OptionDispatchReduction,
    HeapAllocationReduction,
    RcTrafficReduction,
    TraversalPassReduction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CertifiedSiteWeight {
    pub site: OptimizationSiteId,
    pub metric: CertifiedModularMetric,
    pub delta: MatroidWeight,
    pub original_region: StableSourceRegionFingerprint,
    pub replacement_region: StableSourceRegionFingerprint,
    pub original_metric: u32,
    pub replacement_metric: u32,
    pub planning_context: PlanningSemanticContextFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryValueClass {
    Trivial,
    ImmortalStatic,
    BorrowedUnchanged,
    ManagedOwned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct BoundaryValueUse {
    pub value: StableCandidateFingerprint,
    pub class: BoundaryValueClass,
}

impl PartialOrd for BoundaryValueClass {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BoundaryValueClass {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (*self as u8).cmp(&(*other as u8))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SiteSsaFootprint {
    pub internal_nodes: BTreeSet<StableCandidateFingerprint>,
    pub internal_definitions: BTreeSet<StableCandidateFingerprint>,
    pub internal_uses: BTreeSet<StableCandidateFingerprint>,
    pub boundary_inputs: Box<[BoundaryValueUse]>,
    pub boundary_outputs: BTreeSet<StableCandidateFingerprint>,
    pub phi_inputs: BTreeSet<StableCandidateFingerprint>,
    pub phi_destinations: BTreeSet<StableCandidateFingerprint>,
    pub control_predicates: BTreeSet<StableCandidateFingerprint>,
    pub rewritten_control_predicates: BTreeSet<StableCandidateFingerprint>,
    pub ownership_atoms: BTreeSet<StableCandidateFingerprint>,
    pub borrow_regions: BTreeSet<StableCandidateFingerprint>,
    pub cleanup_obligations: BTreeSet<StableCandidateFingerprint>,
    pub recognition_root: Option<StableCandidateFingerprint>,
    pub abi_before: Option<StableCandidateFingerprint>,
    pub abi_after: Option<StableCandidateFingerprint>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteIndependenceCertificate {
    pub left: OptimizationSiteId,
    pub right: OptimizationSiteId,
    pub internal_nodes_disjoint: bool,
    pub no_cross_site_def_use: bool,
    pub no_cross_site_phi_flow: bool,
    pub shared_inputs_read_only: bool,
    pub control_structure_stable: bool,
    pub ownership_disjoint: bool,
    pub cleanup_disjoint: bool,
    pub recognition_stable: bool,
    pub abi_stable: bool,
    pub left_footprint_hash: StableFootprintFingerprint,
    pub right_footprint_hash: StableFootprintFingerprint,
    pub fingerprint: StableSiteIndependenceFingerprint,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct VariantDispatchMetrics {
    pub option_discriminant_loads: u32,
    pub option_tag_tests: u32,
    pub option_variant_dispatches: u32,
    pub conditional_branch_instructions: u32,
    pub branchless_select_instructions: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SiteAccountingError {
    #[error("the site weight is not the exact positive reduction in its declared scalar metric")]
    InvalidWeight,
    #[error("the site footprints are not independent")]
    DependentSites,
    #[error("the site independence certificate does not replay")]
    CertificateMismatch,
    #[error("the combined physical reduction is not the certified modular sum")]
    NonModular,
}

fn set_intersects(
    left: &BTreeSet<StableCandidateFingerprint>,
    right: &BTreeSet<StableCandidateFingerprint>,
) -> bool {
    left.iter().any(|value| right.contains(value))
}

fn footprint_fingerprint(footprint: &SiteSsaFootprint) -> StableFootprintFingerprint {
    fn write_set(writer: &mut StableHashWriter, values: &BTreeSet<StableCandidateFingerprint>) {
        writer.write_len(values.len());
        for value in values {
            value.write_canonical(writer);
        }
    }
    let mut writer = StableHashWriter::new("loom.optimizer.site-ssa-footprint");
    for values in [
        &footprint.internal_nodes,
        &footprint.internal_definitions,
        &footprint.internal_uses,
        &footprint.boundary_outputs,
        &footprint.phi_inputs,
        &footprint.phi_destinations,
        &footprint.control_predicates,
        &footprint.rewritten_control_predicates,
        &footprint.ownership_atoms,
        &footprint.borrow_regions,
        &footprint.cleanup_obligations,
    ] {
        write_set(&mut writer, values);
    }
    let mut boundary_inputs = footprint.boundary_inputs.to_vec();
    boundary_inputs.sort();
    writer.write_len(boundary_inputs.len());
    for input in boundary_inputs {
        input.value.write_canonical(&mut writer);
        writer.write_u8(input.class as u8);
    }
    for value in [
        footprint.recognition_root,
        footprint.abi_before,
        footprint.abi_after,
    ] {
        match value {
            Some(value) => {
                writer.write_u8(1);
                value.write_canonical(&mut writer);
            }
            None => writer.write_u8(0),
        }
    }
    StableFootprintFingerprint(writer.finish())
}

fn shared_inputs_are_read_only(left: &SiteSsaFootprint, right: &SiteSsaFootprint) -> bool {
    let left_inputs = left
        .boundary_inputs
        .iter()
        .map(|input| (input.value, input.class))
        .collect::<BTreeMap<_, _>>();
    right.boundary_inputs.iter().all(|right_input| {
        left_inputs
            .get(&right_input.value)
            .is_none_or(|left_class| {
                *left_class == right_input.class
                    && matches!(
                        right_input.class,
                        BoundaryValueClass::Trivial
                            | BoundaryValueClass::ImmortalStatic
                            | BoundaryValueClass::BorrowedUnchanged
                    )
            })
    })
}

fn compute_independence_certificate(
    left_id: OptimizationSiteId,
    left: &SiteSsaFootprint,
    right_id: OptimizationSiteId,
    right: &SiteSsaFootprint,
) -> SiteIndependenceCertificate {
    let internal_nodes_disjoint = !set_intersects(&left.internal_nodes, &right.internal_nodes);
    let no_cross_site_def_use = !set_intersects(&left.internal_definitions, &right.internal_uses)
        && !set_intersects(&right.internal_definitions, &left.internal_uses)
        && !set_intersects(&left.boundary_outputs, &right.internal_uses)
        && !set_intersects(&right.boundary_outputs, &left.internal_uses);
    let no_cross_site_phi_flow = !set_intersects(&left.phi_destinations, &right.phi_destinations)
        && !set_intersects(&left.phi_destinations, &right.phi_inputs)
        && !set_intersects(&right.phi_destinations, &left.phi_inputs);
    let shared_inputs_read_only = shared_inputs_are_read_only(left, right);
    let control_structure_stable = !set_intersects(
        &left.rewritten_control_predicates,
        &right.control_predicates,
    ) && !set_intersects(
        &right.rewritten_control_predicates,
        &left.control_predicates,
    );
    let ownership_disjoint = !set_intersects(&left.ownership_atoms, &right.ownership_atoms)
        && !set_intersects(&left.borrow_regions, &right.borrow_regions);
    let cleanup_disjoint = !set_intersects(&left.cleanup_obligations, &right.cleanup_obligations);
    let recognition_stable = left.recognition_root.is_some()
        && right.recognition_root.is_some()
        && left.recognition_root != right.recognition_root
        && left
            .recognition_root
            .is_none_or(|root| !right.internal_nodes.contains(&root))
        && right
            .recognition_root
            .is_none_or(|root| !left.internal_nodes.contains(&root));
    let abi_stable = left.abi_before.is_some()
        && left.abi_before == left.abi_after
        && right.abi_before.is_some()
        && right.abi_before == right.abi_after;
    let left_footprint_hash = footprint_fingerprint(left);
    let right_footprint_hash = footprint_fingerprint(right);
    let mut writer = StableHashWriter::new("loom.optimizer.site-independence");
    left_id.source_region.0.write_canonical(&mut writer);
    left_id.operation.0.write_canonical(&mut writer);
    right_id.source_region.0.write_canonical(&mut writer);
    right_id.operation.0.write_canonical(&mut writer);
    left_footprint_hash.0.write_canonical(&mut writer);
    right_footprint_hash.0.write_canonical(&mut writer);
    for flag in [
        internal_nodes_disjoint,
        no_cross_site_def_use,
        no_cross_site_phi_flow,
        shared_inputs_read_only,
        control_structure_stable,
        ownership_disjoint,
        cleanup_disjoint,
        recognition_stable,
        abi_stable,
    ] {
        writer.write_u8(u8::from(flag));
    }
    SiteIndependenceCertificate {
        left: left_id,
        right: right_id,
        internal_nodes_disjoint,
        no_cross_site_def_use,
        no_cross_site_phi_flow,
        shared_inputs_read_only,
        control_structure_stable,
        ownership_disjoint,
        cleanup_disjoint,
        recognition_stable,
        abi_stable,
        left_footprint_hash,
        right_footprint_hash,
        fingerprint: StableSiteIndependenceFingerprint(writer.finish()),
    }
}

/// Implements `impl:OPT-SITE-SSA-INDEPENDENCE-VALIDATOR`.
/// Requirements: `OPT-SITE-SSA-INDEPENDENCE-001`, `OPT-SITE-SHARED-INPUT-001`.
pub fn certify_site_independence(
    left_id: OptimizationSiteId,
    left: &SiteSsaFootprint,
    right_id: OptimizationSiteId,
    right: &SiteSsaFootprint,
) -> Result<SiteIndependenceCertificate, SiteAccountingError> {
    let certificate = compute_independence_certificate(left_id, left, right_id, right);
    if !certificate.internal_nodes_disjoint
        || !certificate.no_cross_site_def_use
        || !certificate.no_cross_site_phi_flow
        || !certificate.shared_inputs_read_only
        || !certificate.control_structure_stable
        || !certificate.ownership_disjoint
        || !certificate.cleanup_disjoint
        || !certificate.recognition_stable
        || !certificate.abi_stable
    {
        return Err(SiteAccountingError::DependentSites);
    }
    Ok(certificate)
}

pub fn verify_site_independence_certificate(
    certificate: &SiteIndependenceCertificate,
    left: &SiteSsaFootprint,
    right: &SiteSsaFootprint,
) -> Result<(), SiteAccountingError> {
    let expected =
        compute_independence_certificate(certificate.left, left, certificate.right, right);
    if certificate != &expected {
        return Err(SiteAccountingError::CertificateMismatch);
    }
    certify_site_independence(certificate.left, left, certificate.right, right).map(|_| ())
}

/// Implements `impl:OPT-SITE-WEIGHT-VALIDATOR`.
/// Requirement: `OPT-SITE-WEIGHT-001`.
pub fn validate_site_weight(weight: &CertifiedSiteWeight) -> Result<(), SiteAccountingError> {
    let exact = i64::from(weight.original_metric)
        .checked_sub(i64::from(weight.replacement_metric))
        .ok_or(SiteAccountingError::InvalidWeight)?;
    if exact <= 0 || weight.delta.0 != exact {
        return Err(SiteAccountingError::InvalidWeight);
    }
    Ok(())
}

pub fn validate_combined_modularity(
    weights: &[CertifiedSiteWeight],
    measured_original: u32,
    measured_replacement: u32,
) -> Result<MatroidWeight, SiteAccountingError> {
    for weight in weights {
        validate_site_weight(weight)?;
    }
    let certified = weights
        .iter()
        .try_fold(0_i64, |total, weight| total.checked_add(weight.delta.0));
    let measured = i64::from(measured_original).checked_sub(i64::from(measured_replacement));
    match (certified, measured) {
        (Some(certified), Some(measured)) if certified == measured && certified > 0 => {
            Ok(MatroidWeight(certified))
        }
        _ => Err(SiteAccountingError::NonModular),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy;
    use crate::compiler::target_layout::SelectedTarget;

    fn fp(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn site(value: u64) -> OptimizationSiteId {
        OptimizationSiteId {
            function: DefId::from_u32(0),
            source_region: StableSourceRegionFingerprint(fp(value)),
            operation: OptimizationOperationFingerprint(fp(100 + value)),
        }
    }

    fn footprint(root: u64, input: BoundaryValueUse) -> SiteSsaFootprint {
        SiteSsaFootprint {
            internal_nodes: BTreeSet::from([fp(root)]),
            boundary_inputs: Box::new([input]),
            recognition_root: Some(fp(root)),
            abi_before: Some(fp(900)),
            abi_after: Some(fp(900)),
            ..SiteSsaFootprint::default()
        }
    }

    #[test]
    fn shared_trivial_and_immutable_borrowed_inputs_remain_independent() {
        for class in [
            BoundaryValueClass::Trivial,
            BoundaryValueClass::BorrowedUnchanged,
        ] {
            let input = BoundaryValueUse {
                value: fp(1),
                class,
            };
            let left = footprint(10, input);
            let right = footprint(20, input);
            let certificate = certify_site_independence(site(10), &left, site(20), &right).unwrap();
            verify_site_independence_certificate(&certificate, &left, &right).unwrap();
        }
    }

    #[test]
    fn cross_site_def_use_phi_and_owned_input_fail_closed() {
        let input = BoundaryValueUse {
            value: fp(1),
            class: BoundaryValueClass::Trivial,
        };
        let mut left = footprint(10, input);
        let mut right = footprint(20, input);
        left.internal_definitions.insert(fp(77));
        right.internal_uses.insert(fp(77));
        assert_eq!(
            certify_site_independence(site(10), &left, site(20), &right),
            Err(SiteAccountingError::DependentSites)
        );

        let mut left = footprint(10, input);
        let mut right = footprint(20, input);
        left.phi_destinations.insert(fp(88));
        right.phi_destinations.insert(fp(88));
        assert_eq!(
            certify_site_independence(site(10), &left, site(20), &right),
            Err(SiteAccountingError::DependentSites)
        );

        let owned = BoundaryValueUse {
            value: fp(2),
            class: BoundaryValueClass::ManagedOwned,
        };
        left = footprint(10, owned);
        right = footprint(20, owned);
        assert_eq!(
            certify_site_independence(site(10), &left, site(20), &right),
            Err(SiteAccountingError::DependentSites)
        );
    }

    #[test]
    fn modular_weight_is_scalar_exact_and_combined_additivity_is_checked() {
        let context = PlanningSemanticContextFingerprint::new(
            &SelectedTarget::bootstrap_host(),
            crate::compiler::evidence::EvidencePolicy::Standard,
            FloatingPointOptimizationPolicy::STRICT_IEEE,
        );
        let make = |ordinal, original, replacement| CertifiedSiteWeight {
            site: site(ordinal),
            metric: CertifiedModularMetric::BackendLegalInstructionReduction,
            delta: MatroidWeight(i64::from(original - replacement)),
            original_region: StableSourceRegionFingerprint(fp(ordinal)),
            replacement_region: StableSourceRegionFingerprint(fp(1000 + ordinal)),
            original_metric: original,
            replacement_metric: replacement,
            planning_context: context,
        };
        let weights = [make(1, 8, 6), make(2, 9, 7)];
        assert_eq!(
            validate_combined_modularity(&weights, 20, 16),
            Ok(MatroidWeight(4))
        );
        assert_eq!(
            validate_combined_modularity(&weights, 20, 15),
            Err(SiteAccountingError::NonModular)
        );
    }
}
