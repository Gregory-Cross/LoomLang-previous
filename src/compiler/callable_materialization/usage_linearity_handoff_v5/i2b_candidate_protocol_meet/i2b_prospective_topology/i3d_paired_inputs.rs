//! Explicit EA assumptions plus separate fixture/source entrances and shared routes.
//! A successful visit binds inputs and final owners; the consumer decides which
//! operational channels to compare. A rejected route is never a missing zero.
use super::*;
use crate::compiler::callable_materialization::CallableMaterialization;
use crate::compiler::effect_audit::{
    FailureAndTotalitySummary, OperationalSummary, OrderedFailureExpr, RecoverableFailureIdentity,
    ResourceObservation, ResourceObservationExpr, SemanticEffectExpr, SemanticEffectIdentity,
    Totality,
};
use crate::compiler::effect_preparation::{
    EffectAuditPreparationBudgets, EffectAuditPreparationSession, OperationalBoundClaimOriginKind,
    private_v5_kernel,
};
use crate::compiler::effect_resolution::{
    EffectAuditFinalization, EffectAuditedMonoCatProgram, resolve_ea3d_outcome, resolve_ea3e,
};
use crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
};
use crate::pcg::ids::{CallableEntrySignatureId, MonoCatId, SemanticObjectId};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
use smallvec::smallvec;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OperationalProfile {
    // Registry, local-node profile, operational-summary schema, origin schema.
    pub identities: [Vec<u8>; 4],
    pub bound_profile: u8,
}
impl OperationalProfile {
    pub(super) fn selected() -> Self {
        let kernel = private_v5_kernel::Kernel::reconstruct().expect("selected EA-1 authority");
        kernel.check().expect("selected EA-1 executable census");
        Self::observed(kernel.identities(), 1)
    }
    fn observed(identities: [&[u8]; 4], bound_profile: u8) -> Self {
        Self {
            identities: identities.map(<[u8]>::to_vec),
            bound_profile,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DeclaredClaim {
    // This is an association in the cloned RAW recipe, never a V4 bound ID.
    pub protocol: CallableEntrySignatureId,
    pub summary: OperationalSummary,
    pub origin: OperationalBoundClaimOriginKind,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ClaimRequest {
    NoExplicitClaims,
    Declared(Vec<DeclaredClaim>),
}
impl ClaimRequest {
    fn explicit(&self) -> bool {
        matches!(self, Self::Declared(_))
    }
    fn count(&self) -> usize {
        match self {
            Self::NoExplicitClaims => 0,
            Self::Declared(claims) => claims.len(),
        }
    }
}

#[derive(Clone)]
pub(super) struct PairedInput {
    pub case: &'static str,
    pub module: MonoCatModule,
    pub ordinals: Vec<(DefId, u32)>,
    pub profile: OperationalProfile,
    pub claims: ClaimRequest,
    pub v4_preparation_budgets: EffectAuditPreparationBudgets,
    pub v5_limits: Limits,
    // Fixture source mode, initializer-entry family and C compatibility are
    // independent selections. Neither selected profile grants source authority.
    pub entry_v1: bool,
    pub invocation_v2: bool,
}
impl PairedInput {
    pub(super) fn new(
        case: &'static str,
        module: MonoCatModule,
        ordinals: Vec<(DefId, u32)>,
    ) -> Self {
        Self {
            case,
            module,
            ordinals,
            profile: OperationalProfile::selected(),
            claims: ClaimRequest::NoExplicitClaims,
            v4_preparation_budgets: EffectAuditPreparationBudgets::default(),
            v5_limits: Limits::default(),
            entry_v1: false,
            invocation_v2: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InstalledClaim {
    pub raw_protocol: CallableEntrySignatureId,
    pub canonical_protocol: Vec<u8>,
    pub canonical_contract: Vec<u8>,
    pub canonical_origin: Vec<u8>,
    pub summary: OperationalSummary,
    pub origin: OperationalBoundClaimOriginKind,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PreparationObservation {
    pub profile: OperationalProfile,
    pub claims_sealed: bool,
    pub installed_claims: Vec<InstalledClaim>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PreparationPair {
    pub v4: PreparationObservation,
    pub v5: PreparationObservation,
}

#[derive(Debug)]
pub(super) struct CaseObservation {
    pub case: &'static str,
    pub v4_error: Option<RouteError>,
    pub v5_error: Option<RouteError>,
    pub v4_preparation: Option<PreparationObservation>,
    pub v5_preparation: Option<PreparationObservation>,
    pub binding_error: Option<String>,
    pub paired: bool,
    pub consumer_error: Option<String>,
}

fn v4(
    request: PairedInput,
    observed: &mut Option<PreparationObservation>,
) -> std::result::Result<(EffectAuditedMonoCatProgram, ComparisonBridge), RouteError> {
    let typed = super::paired_dimension_acquisition::typed_preserving_original(request.module);
    finalize_v4(
        typed,
        &request.claims,
        request.v4_preparation_budgets,
        observed,
    )
}

/// Consumes the independently acquired typed owner. This never fixture-types it.
pub(super) fn finalize_v4(
    typed: SemanticallyTypedMonoCatProgram,
    claims: &ClaimRequest,
    budgets: EffectAuditPreparationBudgets,
    observed: &mut Option<PreparationObservation>,
) -> std::result::Result<(EffectAuditedMonoCatProgram, ComparisonBridge), RouteError> {
    let ids = typed
        .module()
        .definitions
        .iter()
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    let materialized = CallableMaterialization::run(typed)
        .map_err(|e| ("CallableMaterialization", format!("{e:?}")))?;
    let topology = materialized.callable_topology();
    let definitions = ids
        .into_iter()
        .map(|id| {
            topology
                .canonical_definition_identity(id)
                .map(|identity| (id, identity.canonical_bytes().to_vec()))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(("V4.bridge", "missing canonical definition identity".into()))?;
    let bridge = ComparisonBridge {
        topology: topology.canonical_bytes().to_vec(),
        definitions,
    };
    // Resolve each raw protocol association in this actual owning topology.
    let associated = match claims {
        ClaimRequest::NoExplicitClaims => Vec::new(),
        ClaimRequest::Declared(claims) => claims
            .iter()
            .map(|claim| {
                topology
                    .canonical_protocol_identity(claim.protocol)
                    .cloned()
                    .map(|canonical| (claim, canonical))
                    .ok_or((
                        "EffectPreparation.claim-association",
                        "missing raw protocol association".into(),
                    ))
            })
            .collect::<std::result::Result<Vec<_>, RouteError>>()?,
    };
    let mut preparation = EffectAuditPreparationSession::begin(materialized, budgets)
        .map_err(|e| ("EffectPreparation.begin", format!("{e:?}")))?;
    let (identities, profile) = preparation.i3d_comparison_profile();
    *observed = Some(PreparationObservation {
        profile: OperationalProfile::observed(identities, profile),
        claims_sealed: false,
        installed_claims: Vec::new(),
    });
    for (claim, canonical) in associated {
        match claim.origin {
            OperationalBoundClaimOriginKind::DeclaredProtocolContract => {
                preparation
                    .bounds_builder()
                    .insert_declared_contract(claim.protocol, &canonical, &claim.summary)
                    .map_err(|e| ("EffectPreparation.insert-declared", format!("{e:?}")))?;
            }
            _ => {
                return Err((
                    "harness.claim-kind",
                    "only declared claims are supplied by this corpus".into(),
                ));
            }
        }
    }
    let sealed = preparation
        .seal_bounds()
        .map_err(|e| ("EffectPreparation.seal", format!("{e:?}")))?;
    observed.as_mut().unwrap().installed_claims = sealed
        .records()
        .map(|(_, record)| InstalledClaim {
            raw_protocol: record.protocol().local(),
            canonical_protocol: record.protocol().canonical().canonical_bytes().to_vec(),
            canonical_contract: record.contract().canonical_bytes().to_vec(),
            canonical_origin: record.origin().canonical_bytes().to_vec(),
            summary: record.contract().summary().clone(),
            origin: record.origin().kind(),
        })
        .collect();
    observed.as_mut().unwrap().claims_sealed = true;
    let outcome = preparation
        .resolve()
        .map_err(|e| ("EffectPreparation.resolve", format!("{e:?}")))?;
    let ea3d = resolve_ea3d_outcome(outcome).map_err(|e| ("EA-3D", format!("{e:?}")))?;
    let ea3e = resolve_ea3e(ea3d).map_err(|e| ("EA-3E", format!("{e:?}")))?;
    let finalized = EffectAuditFinalization::run(ea3e).map_err(|e| ("EA-4", format!("{e:?}")))?;
    Ok((finalized, bridge))
}

fn v5(
    request: PairedInput,
    observed: &mut Option<PreparationObservation>,
) -> std::result::Result<Finalized, RouteError> {
    let typed = super::paired_dimension_acquisition::typed_preserving_original(request.module);
    let mut p = PrivateI2paConstructionSessionV1::fixture(
        typed,
        request.ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    if request.entry_v1 {
        p.derivation_profile =
            super::paired_dimension_acquisition::complete::SelectedProfile::entry();
    }
    if request.invocation_v2 {
        p.derivation_profile = p.derivation_profile.with_invocation_v2();
    }
    finalize_v5(p, &request.claims, request.v5_limits, observed)
}

// Test-only: this module is a child of publication::comparison_tests. Read the
// returned B owner without rerunning a writer, changing a budget, or consuming
// it. These observations are not expected-counter oracles for acceptance.
fn ei80_ea4_diagnostic(b: &super::super::super::Session, outcome: &str) {
    let a = &b.predecessor;
    let endpoint = &a.predecessor;
    let ea3 = &endpoint.predecessor;
    let ea2 = &ea3.predecessor;
    let preparation = &ea2.preparation;
    let i3a = &preparation.inputs.predecessor;
    let candidate = &i3a.candidate;
    let (Some(a_budget), Some(b_budget)) = (
        endpoint.finalization_budget.as_ref(),
        a.behavior_budget.as_ref(),
    ) else {
        eprintln!("EI80_EA4_DIAGNOSTIC outcome={outcome} missing_retained_budget=true");
        return;
    };
    let cap = a_budget.limits.limit(
        crate::compiler::effect_resolution::finalization_rules::Ea4aResource::IndependentReconstructionWork,
    );
    // B and C first-entry validate_a invoke the same deterministic operation
    // sequence on the same retained A. C's own publication has not run yet.
    let complete_a_entry_requirement = a_budget.work[1] as u128 + 2 * b_budget.entry_work as u128;
    // Conservative bound for one complete identity encode+check: ordinary
    // append/hash/check <= 5N+3D+1; geometric relocation <4N; <=65 grows.
    // Granting deletion of EVERY affected endpoint/transaction operation is
    // more favorable than deleting transport alone. A bound above cap rules
    // out transport-only success; a lower value does not prove success.
    let pair_upper = |n: usize, domain: usize| -> u128 { 9 * n as u128 + 3 * domain as u128 + 66 };
    let endpoint_pair_upper = pair_upper(
        endpoint.identity.bytes.len(),
        endpoint.identity.domain.len(),
    );
    let transaction_pair_upper = pair_upper(a.identity.bytes.len(), a.identity.domain.len());
    let no_transport_extreme_lower_bound = complete_a_entry_requirement
        .saturating_sub(6 * endpoint_pair_upper + 5 * transaction_pair_upper);
    eprintln!(
        "EI80_EA4_DIAGNOSTIC outcome={outcome} a_independent_cap={cap} a_work={:?} b_work={:?} b_entry_work={} c_work={:?} c_entry_work={:?} predicted_c_a_entry={} predicted_complete_a_independent={} no_transport_extreme_lower_bound={}",
        a_budget.work,
        b_budget.work,
        b_budget.entry_work,
        b.publication_budget.as_ref().map(|budget| budget.work),
        b.publication_budget
            .as_ref()
            .map(|budget| budget.entry_work),
        b_budget.entry_work,
        complete_a_entry_requirement,
        no_transport_extreme_lower_bound,
    );
    eprintln!(
        "EI80_EA4_WIDTHS outcome={outcome} transport_present={} transport={} x={} p_binding={} i3_source_binding={} preparation={} ea2={} ea3={} endpoint={} a_transaction={} endpoint_domain={} a_transaction_domain={} registry={} inventory={} definitions={} occurrences={}",
        candidate.exact_witness.source_transport.is_some(),
        candidate
            .exact_witness
            .source_transport
            .as_deref()
            .map_or(0, |bytes| bytes.len()),
        candidate.exact_witness.identity.canonical_bytes().len(),
        candidate
            .source_behavior_binding
            .identity
            .canonical_bytes()
            .len(),
        i3a.source_binding.bytes.len(),
        preparation.envelope.bytes.len(),
        ea2.identity.bytes.len(),
        ea3.identity.bytes.len(),
        endpoint.identity.bytes.len(),
        a.identity.bytes.len(),
        endpoint.identity.domain.len(),
        a.identity.domain.len(),
        a.core.registry.bytes.len(),
        a.core.inventory.bytes.len(),
        candidate.source.module().definitions.len(),
        candidate.behavior_witness.occurrences.len(),
    );
    eprintln!(
        "EI80_EA4_COUNTERS outcome={outcome} a_named={:?} b_named={:?} c_named={:?} shared_scope={:?}",
        a_budget.counts,
        b_budget.counts,
        b.publication_budget.as_ref().map(|budget| &budget.counts),
        endpoint.accounting(),
    );
}

/// Preserves the caller's source mode and Baseline/Entry/C selections.
pub(super) fn finalize_v5(
    p: PrivateI2paConstructionSessionV1,
    claims: &ClaimRequest,
    limits: Limits,
    observed: &mut Option<PreparationObservation>,
) -> std::result::Result<Finalized, RouteError> {
    let candidate = match p.prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => commit_private_candidate(prepared),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            return Err((
                "P.prepare",
                format!("{:?}: {:?}", failure.stage, failure.error),
            ));
        }
    };
    let prepared = prepare_private_i3a_v3(candidate, limits)
        .map_err(|f| ("I3-A", format!("{:?}: {:?}", f.stage, f.error)))?;
    let inputs =
        Inputs::begin(prepared, limits).map_err(|(_, e)| ("EA-inputs", format!("{e:?}")))?;
    // Retain the complete claim in PairedInput. The actual V5 API only accepts
    // presence/absence and rejects explicit presence. Never drop it to proceed.
    let bound_request = match claims {
        ClaimRequest::NoExplicitClaims => BoundRequest::NoExplicitClaims,
        ClaimRequest::Declared(_) => BoundRequest::ExplicitClaimsSupplied,
    };
    let preparation = Preparation::begin(inputs, bound_request, limits)
        .map_err(|f| ("EA-preparation", format!("{:?}", f.error)))?;
    let (identities, profile, installed_claim_count) = preparation
        .i3d_comparison_profile()
        .map_err(|e| ("EA-preparation.observation", e.into()))?;
    if installed_claim_count != 0 || claims.explicit() {
        return Err((
            "EA-preparation.observation",
            "explicit V5 claims need an installed association API".into(),
        ));
    }
    *observed = Some(PreparationObservation {
        profile: OperationalProfile::observed(identities, profile),
        claims_sealed: true,
        installed_claims: Vec::new(),
    });
    let ea2 = preparation
        .build()
        .map_err(|f| ("EA-2.build", format!("{:?}: {:?}", f.phase, f.error)))?;
    let resolved = ea2
        .resolve(limits)
        .map_err(|f| ("EA-3.resolve", format!("{:?}: {:?}", f.phase, f.error)))?;
    let endpoint = resolved
        .refine()
        .map_err(|f| ("EA-3E", format!("{:?}", f.error)))?;
    let a = endpoint
        .begin_finalization()
        .map_err(|f| ("EA-4-A", format!("{:?}", f.error)))?;
    let b = a
        .complete_behavior()
        .map_err(|f| ("EA-4-B", format!("{:?}", f.error)))?;
    match b.finalize() {
        Ok(finalized) => {
            ei80_ea4_diagnostic(&finalized.predecessor, "success");
            Ok(finalized)
        }
        Err(failure) => {
            ei80_ea4_diagnostic(&failure.predecessor, "failure");
            Err(("EA-4-C", format!("{:?}", failure.error)))
        }
    }
}

fn binds_request(request: &PairedInput, actual: &PreparationObservation) -> bool {
    preparation_matches(&request.profile, &request.claims, actual)
}

pub(super) fn preparation_matches(
    profile: &OperationalProfile,
    claims: &ClaimRequest,
    actual: &PreparationObservation,
) -> bool {
    if &actual.profile != profile {
        return false;
    }
    // A rejected insertion has not installed a different claim policy. Preserve
    // its first route error instead of mislabeling a partial observation.
    if !actual.claims_sealed {
        return true;
    }
    match claims {
        ClaimRequest::NoExplicitClaims => actual.installed_claims.is_empty(),
        ClaimRequest::Declared(claims) => {
            if actual.installed_claims.len() != claims.len() {
                return false;
            }
            claims.iter().all(|claim| {
                actual
                    .installed_claims
                    .iter()
                    .filter(|installed| {
                        installed.raw_protocol == claim.protocol
                            && installed.summary == claim.summary
                            && installed.origin == claim.origin
                    })
                    .count()
                    == 1
            })
        }
    }
}

/// Each visitor receives independently finalized owners and their input binding.
/// Rejections remain in the returned corpus observations. Nothing here labels a
/// visited pair equivalent; comparator interruptions remain separate observations.
pub(super) fn visit_successful_pairs(
    visitor: impl FnMut(
        &PairedInput,
        &EffectAuditedMonoCatProgram,
        &Finalized,
        &ComparisonBridge,
        &PreparationPair,
    ) -> std::result::Result<(), String>,
) -> Vec<CaseObservation> {
    visit_requests(corpus(), visitor)
}

pub(super) fn visit_requests(
    requests: impl IntoIterator<Item = PairedInput>,
    mut visitor: impl FnMut(
        &PairedInput,
        &EffectAuditedMonoCatProgram,
        &Finalized,
        &ComparisonBridge,
        &PreparationPair,
    ) -> std::result::Result<(), String>,
) -> Vec<CaseObservation> {
    let mut observations = Vec::new();
    for request in requests {
        println!(
            "I3D66_INPUT case={} raw=cloned_fixture explicit={} claims={} bound_profile={} invocation_v2={} entry_v1={}",
            request.case,
            request.claims.explicit(),
            request.claims.count(),
            request.profile.bound_profile,
            request.invocation_v2,
            request.entry_v1
        );
        let mut v4_preparation = None;
        let mut v5_preparation = None;
        let left = v4(request.clone(), &mut v4_preparation);
        let right = v5(request.clone(), &mut v5_preparation);
        for (route, error) in [("V4", left.as_ref().err()), ("V5", right.as_ref().err())] {
            match error {
                None => println!(
                    "I3D66_ROUTE case={} route={route} state=finalized",
                    request.case
                ),
                Some((stage, detail)) => println!(
                    "I3D66_ROUTE case={} route={route} state=rejected stage={stage} error={detail}",
                    request.case
                ),
            }
        }
        let mut observation = CaseObservation {
            case: request.case,
            v4_error: left.as_ref().err().cloned(),
            v5_error: right.as_ref().err().cloned(),
            v4_preparation: v4_preparation.clone(),
            v5_preparation: v5_preparation.clone(),
            binding_error: None,
            paired: false,
            consumer_error: None,
        };
        // Validate whatever was actually reached, even when a later stage failed.
        for (route, actual) in [("V4", &v4_preparation), ("V5", &v5_preparation)] {
            if let Some(actual) = actual {
                let agrees = binds_request(&request, actual);
                println!(
                    "I3D66_PREPARATION case={} route={route} input_match={agrees} installed_claims={}",
                    request.case,
                    actual.installed_claims.len()
                );
                if !agrees {
                    observation.binding_error =
                        Some(format!("{route}: actual preparation differs from request"));
                }
            }
        }
        if let (Ok((v4, bridge)), Ok(v5)) = (left, right) {
            if let (Some(v4_preparation), Some(v5_preparation)) = (v4_preparation, v5_preparation) {
                let pair = PreparationPair {
                    v4: v4_preparation,
                    v5: v5_preparation,
                };
                if !pair.v4.claims_sealed || !pair.v5.claims_sealed || pair.v4 != pair.v5 {
                    observation.binding_error =
                        Some("actual V4/V5 preparation inputs differ".into());
                }
                if observation.binding_error.is_none() {
                    // Supplied declaration ordinals omit derived helpers; the
                    // full raw definition table is the shared owner census.
                    assert_eq!(
                        v4.definition_binding_count(),
                        request.module.definitions.len()
                    );
                    assert_eq!(v5.core.bindings.len(), request.module.definitions.len());
                    let left_program = v4.program_identity_bytes().to_vec();
                    let left_manifest = v4.evidence_manifest_bytes().to_vec();
                    let left_work = v4.aggregate_work();
                    let right_program = v5.program_identity().to_vec();
                    let right_manifest = v5.evidence_manifest().to_vec();
                    let right_work = v5.readiness.work;
                    let scope = v5
                        .predecessor
                        .predecessor
                        .predecessor
                        .predecessor
                        .predecessor
                        .resolution_scope
                        .as_ref()
                        .unwrap()
                        .clone();
                    let live = scope.snapshot().live;
                    observation.paired = true;
                    observation.consumer_error = visitor(&request, &v4, &v5, &bridge, &pair).err();
                    assert_eq!(v4.program_identity_bytes(), left_program);
                    assert_eq!(v4.evidence_manifest_bytes(), left_manifest);
                    assert_eq!(v4.aggregate_work(), left_work);
                    assert_eq!(v5.program_identity(), right_program);
                    assert_eq!(v5.evidence_manifest(), right_manifest);
                    assert_eq!(v5.readiness.work, right_work);
                    assert_eq!(scope.snapshot().live, live);
                }
            } else {
                observation.binding_error =
                    Some("finalized route omitted preparation observation".into());
            }
        }
        println!(
            "I3D66_PAIR case={} bound={} binding_error={:?} consumer_error={:?}",
            observation.case,
            observation.paired,
            observation.binding_error,
            observation.consumer_error
        );
        observations.push(observation);
    }
    observations
}

/// A fresh owned pair for deliberate test corruption. Only RAW input is cloned;
/// finalized owners remain linear and are consumed/dropped by each test.
pub(super) fn i3d67_owned_pair_for_test(
    case: &str,
) -> (EffectAuditedMonoCatProgram, Finalized, ComparisonBridge) {
    let request = if case == "ordinary_acyclic" {
        let mut graph = MonoCatGraph::new();
        let body = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let args = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::from_u32(0),
                args,
            },
            SourceAnchor::Synthetic,
        );
        graph.application_argument_counts[root] = Some(1);
        let mut module = MonoCatModule::new(graph);
        let target = add_definition(&mut module, body, 1);
        let caller = add_definition(&mut module, root, 1);
        module.definitions[target].name = "i3d67.acyclic.callee".into();
        module.definitions[caller].name = "i3d67.acyclic.caller".into();
        assert_ne!(
            module.definitions[target].name,
            module.definitions[caller].name
        );
        module.exports.push(caller);
        module.entry_point = Some(caller);
        let item = module.callable_signatures.objects.push(SemanticObject::I64);
        declare(&mut module, target, item, item);
        declare(&mut module, caller, item, item);
        for node in [body, args, root] {
            annotate(&mut module, node, item, item);
        }
        PairedInput::new("ordinary_acyclic", module, vec![(target, 1), (caller, 2)])
    } else {
        corpus()
            .into_iter()
            .find(|request| request.case == case)
            .expect("named native-mutation recipe")
    };
    let mut left_observation = None;
    let mut right_observation = None;
    let (left, bridge) =
        v4(request.clone(), &mut left_observation).expect("native-mutation V4 route finalized");
    let right =
        v5(request.clone(), &mut right_observation).expect("native-mutation V5 route finalized");
    let left_preparation = left_observation.expect("V4 preparation observation");
    let right_preparation = right_observation.expect("V5 preparation observation");
    assert!(binds_request(&request, &left_preparation));
    assert!(binds_request(&request, &right_preparation));
    assert!(left_preparation.claims_sealed && right_preparation.claims_sealed);
    assert_eq!(left_preparation, right_preparation);
    assert_eq!(
        left.definition_binding_count(),
        request.module.definitions.len()
    );
    assert_eq!(right.core.bindings.len(), request.module.definitions.len());
    (left, right, bridge)
}

fn add_definition(module: &mut MonoCatModule, root: MonoCatId, arity: u16) -> DefId {
    module.graph.mark_as_root(root);
    module.definitions.push(MonoCatDefinition {
        name: "i3d66.owner".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: arity,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    })
}
fn declare(
    module: &mut MonoCatModule,
    definition: DefId,
    domain: SemanticObjectId,
    codomain: SemanticObjectId,
) {
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain,
        codomain,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[definition] = Some(protocol);
    module.callable_signatures.outputs_by_definition[definition] = Some(codomain);
}
fn annotate(
    module: &mut MonoCatModule,
    node: MonoCatId,
    source: SemanticObjectId,
    target: SemanticObjectId,
) {
    module.node_semantic_signatures[node] = Some(SemanticMorphismSignature { source, target });
}
fn division_source() -> (MonoCatModule, Vec<(DefId, u32)>) {
    let mut graph = MonoCatGraph::new();
    let root = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64DivChecked,
            arity: PrimitiveId::I64DivChecked.semantic_arity(),
        },
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let owner = add_definition(&mut module, root, 2);
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let pair = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![i64_object, i64_object]));
    declare(&mut module, owner, pair, i64_object);
    annotate(&mut module, root, pair, i64_object);
    module.exports.push(owner);
    module.entry_point = Some(owner);
    // Independent semantic discriminator, before either owning route.
    let facts =
        crate::compiler::effect_audit::EffectAudit::local_facts(&module.graph.nodes[root]).unwrap();
    assert_eq!(facts.intrinsic.failure.totality, Totality::StatusPartial);
    assert_eq!(
        facts.intrinsic.failure.ordered_failures,
        OrderedFailureExpr::PrioritizedCases(
            [
                RecoverableFailureIdentity::IntegerDivisionByZero,
                RecoverableFailureIdentity::IntegerOverflow
            ]
            .into()
        )
    );
    (module, vec![(owner, 1)])
}

/// Raw form of the accepted EI65 seed_route_tests::bound_with_control recipe.
/// It intentionally contains BOTH a TopologyBound candidate invocation and an
/// Iterate dependency. Actual P admission and EA outcomes are observed later.
fn bound_iterate_source() -> (MonoCatModule, Vec<(DefId, u32)>, DeclaredClaim) {
    let mut graph = MonoCatGraph::new();
    let opaque = graph.add_node(
        MonoCatNode::CatConstant("ei65.bound.callback".into()),
        SourceAnchor::Synthetic,
    );
    let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let invocation = graph.add_node(
        MonoCatNode::CatEval {
            closure: opaque,
            arguments: smallvec![argument],
        },
        SourceAnchor::Synthetic,
    );
    let step_local = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64NegChecked,
            arity: 1,
        },
        SourceAnchor::Synthetic,
    );
    let inr = graph.add_node(MonoCatNode::CatInr, SourceAnchor::Synthetic);
    let step = graph.add_node(
        MonoCatNode::CatCompose {
            inner: step_local,
            outer: inr,
        },
        SourceAnchor::Synthetic,
    );
    let iterate = graph.add_node(
        MonoCatNode::CatIterate {
            step,
            capture_components: 0,
        },
        SourceAnchor::Synthetic,
    );
    let root = graph.add_node(
        MonoCatNode::CatCompose {
            inner: invocation,
            outer: iterate,
        },
        SourceAnchor::Synthetic,
    );
    let mut module = MonoCatModule::new(graph);
    let owner = add_definition(&mut module, root, 1);
    module.exports.push(owner);
    module.entry_point = Some(owner);
    let state = module.callable_signatures.objects.push(SemanticObject::I64);
    let sum = module
        .callable_signatures
        .objects
        .push(SemanticObject::Sum(smallvec![state, state]));
    let bound_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: state,
        codomain: state,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    declare(&mut module, owner, state, state);
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(bound_protocol));
    annotate(&mut module, opaque, state, callable);
    for node in [argument, invocation, step_local, iterate, root] {
        annotate(&mut module, node, state, state);
    }
    for node in [inr, step] {
        annotate(&mut module, node, state, sum);
    }
    let summary = OperationalSummary {
        effects: SemanticEffectExpr::Seq(
            vec![
                SemanticEffectExpr::Event(SemanticEffectIdentity::StandardOutputWrite),
                SemanticEffectExpr::Event(SemanticEffectIdentity::ExternalInputRead),
            ]
            .into_boxed_slice(),
        ),
        failure: FailureAndTotalitySummary {
            totality: Totality::StatusPartial,
            ordered_failures: OrderedFailureExpr::Case(RecoverableFailureIdentity::InvalidBounds),
        },
        resources: ResourceObservationExpr::Seq(
            vec![
                ResourceObservationExpr::Observe(ResourceObservation::ResultPublication),
                ResourceObservationExpr::Observe(ResourceObservation::InitializedPrefixRollback),
            ]
            .into_boxed_slice(),
        ),
    };
    (
        module,
        vec![(owner, 1)],
        DeclaredClaim {
            protocol: bound_protocol,
            summary,
            origin: OperationalBoundClaimOriginKind::DeclaredProtocolContract,
        },
    )
}

#[test]
fn c4s3_r1_id_native_product_dump() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let requests = corpus();
            assert_eq!(requests.len(), 10);
            let names: std::collections::BTreeSet<_> =
                requests.iter().map(|request| request.case).collect();
            assert_eq!(names.len(), 10);
            for request in requests {
                println!(
                    "C4S3_ID_INPUT case={} entry_v1={} invocation_v2={} claims={:?}",
                    request.case, request.entry_v1, request.invocation_v2, request.claims,
                );
                super::paired_dimension_acquisition::complete::c4_id_products(
                    request.case,
                    &request.module,
                    &request.ordinals,
                    request.entry_v1,
                    request.invocation_v2,
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn c4s3_r2_explicit_bound_source_population_and_named_refusal() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let request = corpus()
                .into_iter()
                .find(|r| r.case == "explicit_bound_iterate")
                .unwrap();
            assert!(!request.entry_v1);
            assert!(request.invocation_v2);
            assert!(matches!(&request.claims, ClaimRequest::Declared(claims) if claims.len() == 1));
            println!(
                "C4S3_ID_INPUT case={} entry_v1={} invocation_v2={} claims={:?}",
                request.case, request.entry_v1, request.invocation_v2, request.claims
            );
            super::paired_dimension_acquisition::complete::c4_r2_explicit_bound_sheet(
                &request.module,
                &request.ordinals,
                request.entry_v1,
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

// Each exact test retains one corpus member's first failure independently.
// These native sheets do not install or waive its EA operational claims.
macro_rules! c4s3_id_sheets {
    ($($(#[$attribute:meta])* $test:ident => $case:literal),+ $(,)?) => {$(
        #[test]
        $(#[$attribute])*
        fn $test() {
            std::thread::Builder::new()
                .stack_size(64 * 1024 * 1024)
                .spawn(|| {
                    let request = corpus().into_iter().find(|r| r.case == $case).unwrap();
                    println!(
                        "C4S3_ID_INPUT case={} entry_v1={} invocation_v2={} claims={:?}",
                        request.case, request.entry_v1, request.invocation_v2, request.claims,
                    );
                    super::paired_dimension_acquisition::complete::c4_id_sheet(
                        request.case, &request.module, &request.ordinals, request.entry_v1,
                    );
                })
                .unwrap()
                .join()
                .unwrap();
        }
    )+};
}

c4s3_id_sheets! {
    c4s3_r1_id_sheet_empty => "empty",
    c4s3_r1_id_sheet_checked_cycle => "checked_cycle",
    c4s3_r1_id_sheet_checked_cycle_with_caller => "checked_cycle_with_caller",
    c4s3_r1_id_sheet_recursive_option => "recursive_option",
    c4s3_r1_id_sheet_recursive_vector => "recursive_vector",
    c4s3_r1_id_sheet_wrapping_option => "wrapping_option",
    c4s3_r1_id_sheet_wrapping_vector => "wrapping_vector",
    c4s3_r1_id_sheet_iterate_no_capture => "iterate_no_capture",
    c4s3_r1_id_sheet_checked_division => "checked_division",
    #[ignore = "C4 Slice 3 R1 NONPASS: CandidateFlowShapeMismatch; R2 covers the refusal"]
    c4s3_r1_id_sheet_explicit_bound_iterate => "explicit_bound_iterate",
}

fn corpus() -> Vec<PairedInput> {
    let mut cases = vec![PairedInput::new(
        "empty",
        MonoCatModule::new(MonoCatGraph::new()),
        vec![],
    )];
    for with_caller in [false, true] {
        let (module, ordinals) = super::super::super::tests::checked_cycle_source(with_caller);
        cases.push(PairedInput::new(
            if with_caller {
                "checked_cycle_with_caller"
            } else {
                "checked_cycle"
            },
            module,
            ordinals,
        ));
    }
    for option in [true, false] {
        // RC1 R6 (D1): the single-owner recursive traversal.
        let (module, ordinals) = super::super::super::super::super::tests::traversal_source(
            option, false, true, false, false,
        );
        cases.push(PairedInput::new(
            if option {
                "recursive_option"
            } else {
                "recursive_vector"
            },
            module,
            ordinals,
        ));
        let (module, ordinals) = super::wrapping_control_source(option);
        cases.push(PairedInput::new(
            if option {
                "wrapping_option"
            } else {
                "wrapping_vector"
            },
            module,
            ordinals,
        ));
    }
    let (module, ordinals) = super::super::super::super::super::tests::iteration_source(false);
    cases.push(PairedInput::new("iterate_no_capture", module, ordinals));
    let (module, ordinals) = division_source();
    cases.push(PairedInput::new("checked_division", module, ordinals));
    let (module, ordinals, claim) = bound_iterate_source();
    let mut request = PairedInput::new("explicit_bound_iterate", module, ordinals);
    request.claims = ClaimRequest::Declared(vec![claim]);
    cases.push(request);
    cases
}

// SOURCE: T32 R1 literals are fixed from the written grammar/primitive contract,
// independently of either finalized adapter and their shared EA-1 producer.
use crate::compiler::effect_resolution::operational_comparison::{self as t32c, full as t32f};

fn i3d_t32_stack512(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(body)
        .unwrap()
        .join()
        .unwrap();
}

fn i3d_t32_empty_encoding() -> Vec<u8> {
    let mut expected = 34u64.to_le_bytes().to_vec();
    expected.extend_from_slice(b"LOOM_I3D_OPERATIONAL_PROJECTION_V1");
    for tag in 0u8..15 {
        expected.push(tag);
        expected.extend_from_slice(&0u64.to_le_bytes());
    }
    assert_eq!(expected.len(), 177);
    expected
}

fn i3d_t32_request(case: &'static str) -> PairedInput {
    match case {
        "empty" => PairedInput::new(case, MonoCatModule::new(MonoCatGraph::new()), vec![]),
        "checked_division" => {
            let (module, ordinals) = division_source();
            PairedInput::new(case, module, ordinals)
        }
        _ => panic!("unexpected T32 request"),
    }
}

fn i3d_t32_assert_projection(case: &str, projection: &t32f::Projection) {
    assert!(projection.gaps.is_empty(), "{case}: {:?}", projection.gaps);
    if case == "empty" {
        assert!(projection.records.is_empty());
        return;
    }
    assert_eq!(case, "checked_division");
    let literals: [(t32f::Channel, &[u8]); 5] = [
        (t32f::Channel::Effects, &[0]),
        (
            t32f::Channel::OrderedFailures,
            &[2, 2, 0, 0, 0, 0, 0, 0, 0, 2, 1],
        ),
        (t32f::Channel::Resources, &[0]),
        (t32f::Channel::Totality, &[2]),
        (t32f::Channel::Membership, &[3, 0]),
    ];
    for (channel, expected) in literals {
        let mut records = projection.records.iter().filter(|r| r.channel == channel);
        let record = records.next().expect("one scalar semantic record");
        assert_eq!(record.value.as_slice(), expected, "{channel:?}");
        assert!(records.next().is_none(), "duplicate scalar semantic record");
    }
    for (channel, expected) in [
        (t32f::Channel::Definitions, 1),
        (t32f::Channel::Calls, 0),
        (t32f::Channel::ControlEquations, 0),
        (t32f::Channel::Applicability, 0),
        (t32f::Channel::FinalDisposition, 0),
    ] {
        assert_eq!(
            projection
                .records
                .iter()
                .filter(|r| r.channel == channel)
                .count(),
            expected,
            "{channel:?} recipe census"
        );
    }
}

fn i3d_t32_compare(
    case: &str,
    v4: &EffectAuditedMonoCatProgram,
    v5: &Finalized,
    bridge: &ComparisonBridge,
    reverse: bool,
    empty_literal: &[u8],
) {
    let view = V5View::new(v5, bridge);
    let mut meter = t32c::Meter::new(t32c::Limits::default());
    let relation = t32f::Correspondence::from_v5(&view, &mut meter).unwrap();
    let mut left = v4.full_projection(&relation, &mut meter).unwrap();
    let mut right = view.full_projection(&relation, &mut meter).unwrap();
    for projection in [&left, &right] {
        i3d_t32_assert_projection(case, projection);
        if case == "empty" {
            assert_eq!(
                projection.canonical(&mut meter).unwrap().as_slice(),
                empty_literal
            );
        }
    }
    let report = if reverse {
        t32f::compare(&mut right, &mut left, &mut meter).unwrap()
    } else {
        t32f::compare(&mut left, &mut right, &mut meter).unwrap()
    };
    assert_eq!(report.counts[0], report.counts[1]);
    if case == "empty" {
        assert_eq!(report.counts, [[0; 15]; 2]);
    }
    assert_eq!(report.differences, [0; 15]);
    assert!(report.first.is_none());
    assert_eq!(report.gaps, [0, 0]);
    assert!(report.canonical_equal);
    assert!(report.equivalent);
    println!(
        "T32_COMPARE case={case} reverse={reverse} counts={:?} differences={:?} gaps={:?} canonical_equal={} equivalent={}",
        report.counts, report.differences, report.gaps, report.canonical_equal, report.equivalent
    );
}

fn i3d_t32_assert_observation(
    observation: &CaseObservation,
    case: &str,
    consumer_error: Option<&str>,
) {
    assert_eq!(observation.case, case);
    assert!(observation.paired);
    assert!(observation.v4_error.is_none());
    assert!(observation.v5_error.is_none());
    assert!(observation.binding_error.is_none());
    assert_eq!(observation.consumer_error.as_deref(), consumer_error);
    let left = observation.v4_preparation.as_ref().unwrap();
    let right = observation.v5_preparation.as_ref().unwrap();
    assert_eq!(left, right);
    assert!(left.claims_sealed);
    assert!(left.installed_claims.is_empty());
}

#[test]
fn i3d_t32_empty_pair_has_independent_complete_encoding_512k() {
    i3d_t32_stack512(|| {
        let empty_literal = i3d_t32_empty_encoding();
        let mut callbacks = 0;
        let observations = visit_requests([i3d_t32_request("empty")], |r, v4, v5, bridge, _| {
            callbacks += 1;
            for reverse in [false, true] {
                i3d_t32_compare(r.case, v4, v5, bridge, reverse, &empty_literal);
            }
            Ok(())
        });
        assert_eq!(callbacks, 1);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "empty", None);
    });
}

#[test]
fn i3d_t32_checked_division_literal_oracles_compare_both_directions_512k() {
    i3d_t32_stack512(|| {
        let empty_literal = i3d_t32_empty_encoding();
        let mut callbacks = 0;
        let observations = visit_requests(
            [i3d_t32_request("checked_division")],
            |r, v4, v5, bridge, _| {
                callbacks += 1;
                for reverse in [false, true] {
                    i3d_t32_compare(r.case, v4, v5, bridge, reverse, &empty_literal);
                }
                Ok(())
            },
        );
        assert_eq!(callbacks, 1);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "checked_division", None);
    });
}

#[test]
fn i3d_t32_borrowed_denial_and_consumer_error_release_owners_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: bind before either observed drop, never from a post-drop sample.
        let retained_ledger_baseline = METER_PAYLOAD;
        let empty_literal = i3d_t32_empty_encoding();
        let mut callbacks = Vec::new();
        let mut observers = Vec::new();
        let mut denials = 0;
        let observations = visit_requests(
            [
                i3d_t32_request("empty"),
                i3d_t32_request("checked_division"),
            ],
            |r, v4, v5, bridge, _| {
                callbacks.push(r.case);
                let scope = v5
                    .predecessor
                    .predecessor
                    .predecessor
                    .predecessor
                    .predecessor
                    .resolution_scope
                    .as_ref()
                    .unwrap()
                    .clone();
                let before = scope.snapshot();
                let v4_program = v4.program_identity_bytes().to_vec();
                let v4_manifest = v4.evidence_manifest_bytes().to_vec();
                let v4_work = v4.aggregate_work();
                let v5_program = v5.program_identity().to_vec();
                let v5_manifest = v5.evidence_manifest().to_vec();
                let v5_work = v5.readiness.work;
                let unchanged = || {
                    assert_eq!(v4.program_identity_bytes(), v4_program);
                    assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                    assert_eq!(v4.aggregate_work(), v4_work);
                    assert_eq!(v5.program_identity(), v5_program);
                    assert_eq!(v5.evidence_manifest(), v5_manifest);
                    assert_eq!(v5.readiness.work, v5_work);
                    assert_eq!(scope.snapshot(), before);
                };
                let view = V5View::new(v5, bridge);
                let mut preparation_meter = t32c::Meter::new(t32c::Limits::default());
                let relation =
                    t32f::Correspondence::from_v5(&view, &mut preparation_meter).unwrap();
                for side in [0, 1] {
                    for aggregate in [false, true] {
                        let mut limits = t32c::Limits::default();
                        let expected = if aggregate {
                            limits.aggregate = 0;
                            t32c::Error::AggregateInterrupted
                        } else {
                            limits.channels[0] = 0;
                            t32c::Error::Interrupted(t32c::Resource::SourceBytes)
                        };
                        let mut refused = t32c::Meter::new(limits);
                        let result = if side == 0 {
                            v4.full_projection(&relation, &mut refused)
                        } else {
                            view.full_projection(&relation, &mut refused)
                        };
                        match result {
                            Err(error) => assert_eq!(error, expected),
                            Ok(_) => panic!("T32 first-read denial was not reached"),
                        }
                        assert_eq!(refused.used, [0; 4]);
                        assert_eq!(refused.aggregate, 0);
                        denials += 1;
                        unchanged();
                        for reverse in [false, true] {
                            i3d_t32_compare(r.case, v4, v5, bridge, reverse, &empty_literal);
                        }
                        unchanged();
                        println!(
                            "T32_DENIAL case={} side={side} aggregate={aggregate} expected={expected:?} used={:?} total={}",
                            r.case, refused.used, refused.aggregate
                        );
                    }
                }
                observers.push((r.case, scope.clone(), before.work, before.combined));
                unchanged();
                if r.case == "checked_division" {
                    Err("T32_INTENTIONAL_CONSUMER_INTERRUPT".into())
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(callbacks, ["empty", "checked_division"]);
        assert_eq!(denials, 8);
        assert_eq!(observations.len(), 2);
        i3d_t32_assert_observation(&observations[0], "empty", None);
        i3d_t32_assert_observation(
            &observations[1],
            "checked_division",
            Some("T32_INTENTIONAL_CONSUMER_INTERRUPT"),
        );
        assert_eq!(observers.len(), 2);
        for (case, observer, work, combined) in observers {
            let after = observer.snapshot();
            assert_eq!(after.live, retained_ledger_baseline);
            assert_eq!(after.work, work);
            assert_eq!(after.combined, combined);
            println!(
                "T32_DROP case={case} raw_live={} retained_ledger_baseline={retained_ledger_baseline} sticky_combined={combined}",
                after.live
            );
            // SOURCE: the observer is still alive here; final meter retirement
            // follows the last strong Scope drop, without a readable zero sample.
        }
    });
}

#[test]
fn i3d_t32_owning_empty_full_comparison_source_bytes_exact_and_one_short_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: the independent grammar emits177 bytes per empty operand.
        // Its SourceBytes census includes15 covered-bool reads per operand:
        // 2 * (8 + 34 + 15 * (1 + 1 + 8)) =384, across94 debits.
        let empty_literal = i3d_t32_empty_encoding();
        let retained_ledger_baseline = METER_PAYLOAD;
        let mut callbacks = 0;
        let mut exact_passes = 0;
        let mut denials = 0;
        let mut observer = None;
        let observations = visit_requests([i3d_t32_request("empty")], |r, v4, v5, bridge, _| {
            callbacks += 1;
            let scope = v5
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let v4_program = v4.program_identity_bytes().to_vec();
            let v4_manifest = v4.evidence_manifest_bytes().to_vec();
            let v4_work = v4.aggregate_work();
            let v5_program = v5.program_identity().to_vec();
            let v5_manifest = v5.evidence_manifest().to_vec();
            let v5_work = v5.readiness.work;
            let unchanged = || {
                assert_eq!(v4.program_identity_bytes(), v4_program);
                assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                assert_eq!(v4.aggregate_work(), v4_work);
                assert_eq!(v5.program_identity(), v5_program);
                assert_eq!(v5.evidence_manifest(), v5_manifest);
                assert_eq!(v5.readiness.work, v5_work);
                assert_eq!(scope.snapshot(), before);
            };
            for reverse in [false, true] {
                for allowance in [384, 383] {
                    // SOURCE: D330-N01 separates all setup and literal validation
                    // from the fresh meter controlling only full::compare.
                    let view = V5View::new(v5, bridge);
                    let mut setup = t32c::Meter::new(t32c::Limits::default());
                    let relation = t32f::Correspondence::from_v5(&view, &mut setup).unwrap();
                    let mut left = v4.full_projection(&relation, &mut setup).unwrap();
                    let mut right = view.full_projection(&relation, &mut setup).unwrap();
                    for projection in [&left, &right] {
                        i3d_t32_assert_projection(r.case, projection);
                        assert_eq!(
                            projection.canonical(&mut setup).unwrap().as_slice(),
                            empty_literal
                        );
                    }
                    unchanged();
                    let mut limits = t32c::Limits::default();
                    limits.channels[0] = allowance;
                    let mut controlled = t32c::Meter::new(limits);
                    assert_eq!(controlled.used, [0; 4]);
                    assert_eq!(controlled.aggregate, 0);
                    let result = if reverse {
                        t32f::compare(&mut right, &mut left, &mut controlled)
                    } else {
                        t32f::compare(&mut left, &mut right, &mut controlled)
                    };
                    if allowance == 384 {
                        let report = result.expect("exact SourceBytes comparison allowance");
                        assert_eq!(report.counts, [[0; 15]; 2]);
                        assert_eq!(report.differences, [0; 15]);
                        assert!(report.first.is_none());
                        assert_eq!(report.gaps, [0, 0]);
                        assert!(report.canonical_equal);
                        assert!(report.equivalent);
                        assert_eq!(controlled.used[0], 384);
                        assert_eq!(controlled.used[2], 0);
                        assert_eq!(controlled.used[3], 354);
                        exact_passes += 1;
                    } else {
                        match result {
                            Err(error) => assert_eq!(
                                error,
                                t32c::Error::Interrupted(t32c::Resource::SourceBytes)
                            ),
                            Ok(_) => panic!("late SourceBytes refusal was not reached"),
                        }
                        // SOURCE: debit94, the second operand's Dependencies
                        // count, proposes376+8. Its denied debit commits nothing;
                        // successful earlier Records/aggregate charges stay spent.
                        assert_eq!(controlled.used[0], 376);
                        assert_eq!(controlled.used[2], 0);
                        assert_eq!(controlled.used[3], 0);
                        denials += 1;
                        unchanged();
                        let refused_used = controlled.used;
                        let refused_aggregate = controlled.aggregate;
                        // SOURCE: lawful reuse reprojects the same owners on new
                        // default meters in both directions, without a refund.
                        for reuse_reverse in [false, true] {
                            i3d_t32_compare(r.case, v4, v5, bridge, reuse_reverse, &empty_literal);
                        }
                        assert_eq!(controlled.used, refused_used);
                        assert_eq!(controlled.aggregate, refused_aggregate);
                    }
                    unchanged();
                    println!(
                        "T32_SOURCE_BYTES reverse={reverse} allowance={allowance} used={:?} aggregate={}",
                        controlled.used, controlled.aggregate
                    );
                }
            }
            observer = Some((scope.clone(), before.work, before.combined));
            unchanged();
            Ok(())
        });
        assert_eq!(callbacks, 1);
        assert_eq!(exact_passes, 2);
        assert_eq!(denials, 2);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "empty", None);
        let (observer, work, combined) = observer.unwrap();
        let after = observer.snapshot();
        assert_eq!(after.live, retained_ledger_baseline);
        assert_eq!(after.work, work);
        assert_eq!(after.combined, combined);
        // SOURCE: retained Scope ledger bytes and SourceBytes376 are different
        // quantities; this live observer is not a final-retirement measurement.
        println!(
            "T32_SOURCE_BYTES_DROP raw_live={} retained_ledger_baseline={retained_ledger_baseline} sticky_combined={combined}",
            after.live
        );
    });
}

#[test]
fn i3d_t32_owning_empty_full_comparison_records_exact_and_one_short_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: independently priced for pinned GNU1.96.1 Vec/RawVec.
        // Each empty operand copies177 bytes and precharges growth Records
        // 16+92+210+415+840=1573 at stored capacities8,42,84,168,336.
        // Two operands cost2*(177+1573)=3500 across74 Records debits.
        // SourceBytes384 has94 debits; final equality costs354 ComparedBytes.
        let empty_literal = i3d_t32_empty_encoding();
        let retained_ledger_baseline = METER_PAYLOAD;
        let mut callbacks = 0;
        let mut exact_passes = 0;
        let mut denials = 0;
        let mut observer = None;
        let observations = visit_requests([i3d_t32_request("empty")], |r, v4, v5, bridge, _| {
            callbacks += 1;
            let scope = v5
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let v4_program = v4.program_identity_bytes().to_vec();
            let v4_manifest = v4.evidence_manifest_bytes().to_vec();
            let v4_work = v4.aggregate_work();
            let v5_program = v5.program_identity().to_vec();
            let v5_manifest = v5.evidence_manifest().to_vec();
            let v5_work = v5.readiness.work;
            let v5_counts = v5.readiness.counts;
            let unchanged = || {
                assert_eq!(v4.program_identity_bytes(), v4_program);
                assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                assert_eq!(v4.aggregate_work(), v4_work);
                assert_eq!(v5.program_identity(), v5_program);
                assert_eq!(v5.evidence_manifest(), v5_manifest);
                assert_eq!(v5.readiness.work, v5_work);
                assert_eq!(v5.readiness.counts, v5_counts);
                assert_eq!(scope.snapshot(), before);
            };
            for reverse in [false, true] {
                for allowance in [3500, 3499] {
                    // SOURCE: D330-N01 separates all setup and literal validation
                    // from the fresh meter controlling only full::compare.
                    let view = V5View::new(v5, bridge);
                    let mut setup = t32c::Meter::new(t32c::Limits::default());
                    let relation = t32f::Correspondence::from_v5(&view, &mut setup).unwrap();
                    let mut left = v4.full_projection(&relation, &mut setup).unwrap();
                    let mut right = view.full_projection(&relation, &mut setup).unwrap();
                    for projection in [&left, &right] {
                        i3d_t32_assert_projection(r.case, projection);
                        assert_eq!(
                            projection.canonical(&mut setup).unwrap().as_slice(),
                            empty_literal
                        );
                    }
                    unchanged();
                    let mut limits = t32c::Limits::default();
                    limits.channels[1] = allowance;
                    let mut controlled = t32c::Meter::new(limits);
                    assert_eq!(controlled.used, [0; 4]);
                    assert_eq!(controlled.aggregate, 0);
                    let result = if reverse {
                        t32f::compare(&mut right, &mut left, &mut controlled)
                    } else {
                        t32f::compare(&mut left, &mut right, &mut controlled)
                    };
                    if allowance == 3500 {
                        let report = result.expect("exact Records comparison allowance");
                        assert_eq!(report.counts, [[0; 15]; 2]);
                        assert_eq!(report.differences, [0; 15]);
                        assert!(report.first.is_none());
                        assert_eq!(report.gaps, [0, 0]);
                        assert!(report.canonical_equal);
                        assert!(report.equivalent);
                        assert_eq!(controlled.used, [384, 3500, 0, 354]);
                        assert_eq!(controlled.aggregate, 4238);
                        println!(
                            "T32_RECORDS_COMPARE reverse={reverse} counts={:?} differences={:?} gaps={:?} canonical_equal={} equivalent={}",
                            report.counts,
                            report.differences,
                            report.gaps,
                            report.canonical_equal,
                            report.equivalent
                        );
                        exact_passes += 1;
                    } else {
                        match result {
                            Err(error) => {
                                assert_eq!(error, t32c::Error::Interrupted(t32c::Resource::Records))
                            }
                            Ok(_) => panic!("late Records refusal was not reached"),
                        }
                        // SOURCE: Records debit74/event168, second operand's
                        // Dependencies raw8, proposes3492+8. SourceBytes384 has
                        // already committed. Denial adds nothing and retains
                        // prior Records3492/aggregate3876 before final equality.
                        assert_eq!(controlled.used, [384, 3492, 0, 0]);
                        assert_eq!(controlled.aggregate, 3876);
                        denials += 1;
                        unchanged();
                        let refused_used = controlled.used;
                        let refused_aggregate = controlled.aggregate;
                        // SOURCE: lawful reuse reprojects the same owners on new
                        // default meters in both directions, without a refund.
                        for reuse_reverse in [false, true] {
                            i3d_t32_compare(r.case, v4, v5, bridge, reuse_reverse, &empty_literal);
                        }
                        assert_eq!(controlled.used, refused_used);
                        assert_eq!(controlled.aggregate, refused_aggregate);
                    }
                    unchanged();
                    println!(
                        "T32_RECORDS reverse={reverse} allowance={allowance} used={:?} aggregate={}",
                        controlled.used, controlled.aggregate
                    );
                }
            }
            observer = Some((scope.clone(), before.work, before.combined));
            unchanged();
            Ok(())
        });
        assert_eq!(callbacks, 1);
        assert_eq!(exact_passes, 2);
        assert_eq!(denials, 2);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "empty", None);
        let (observer, work, combined) = observer.unwrap();
        let after = observer.snapshot();
        assert_eq!(after.live, retained_ledger_baseline);
        assert_eq!(after.work, work);
        assert_eq!(after.combined, combined);
        // SOURCE: retained Scope ledger bytes and comparison counters are
        // distinct; this live observer is not a final-retirement measurement.
        println!(
            "T32_RECORDS_DROP raw_live={} retained_ledger_baseline={retained_ledger_baseline} sticky_combined={combined}",
            after.live
        );
    });
}

#[test]
fn i3d_t32_owning_empty_full_comparison_aggregate_exact_and_one_short_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: reviewed empty-grammar expectations under pinned GNU 1.96.1.
        // SourceBytes 384 + Records 3500 + Lookups 0 + ComparedBytes 354 = 4238.
        // Aggregate 4237 refuses final equality, after 168 debits spend 3884.
        let empty_literal = i3d_t32_empty_encoding();
        let retained_ledger_baseline = METER_PAYLOAD;
        let mut callbacks = 0;
        let mut exact_passes = 0;
        let mut denials = 0;
        let mut reuse_passes = 0;
        let mut observer = None;
        let observations = visit_requests([i3d_t32_request("empty")], |r, v4, v5, bridge, _| {
            callbacks += 1;
            let scope = v5
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let v4_program = v4.program_identity_bytes().to_vec();
            let v4_manifest = v4.evidence_manifest_bytes().to_vec();
            let v4_work = v4.aggregate_work();
            let v5_program = v5.program_identity().to_vec();
            let v5_manifest = v5.evidence_manifest().to_vec();
            let v5_work = v5.readiness.work;
            let v5_counts = v5.readiness.counts;
            let unchanged = || {
                assert_eq!(v4.program_identity_bytes(), v4_program);
                assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                assert_eq!(v4.aggregate_work(), v4_work);
                assert_eq!(v5.program_identity(), v5_program);
                assert_eq!(v5.evidence_manifest(), v5_manifest);
                assert_eq!(v5.readiness.work, v5_work);
                assert_eq!(v5.readiness.counts, v5_counts);
                assert_eq!(scope.snapshot(), before);
            };
            for reverse in [false, true] {
                for allowance in [4238, 4237] {
                    // SOURCE: setup and independent literal validation are
                    // separate from the fresh compare-only controlled meter.
                    let view = V5View::new(v5, bridge);
                    let mut setup = t32c::Meter::new(t32c::Limits::default());
                    let relation = t32f::Correspondence::from_v5(&view, &mut setup).unwrap();
                    let mut left = v4.full_projection(&relation, &mut setup).unwrap();
                    let mut right = view.full_projection(&relation, &mut setup).unwrap();
                    for projection in [&left, &right] {
                        i3d_t32_assert_projection(r.case, projection);
                        assert_eq!(
                            projection.canonical(&mut setup).unwrap().as_slice(),
                            empty_literal
                        );
                    }
                    unchanged();
                    let mut limits = t32c::Limits::default();
                    limits.aggregate = allowance;
                    assert_eq!(limits.channels, t32c::Limits::default().channels);
                    let mut controlled = t32c::Meter::new(limits);
                    assert_eq!(controlled.used, [0; 4]);
                    assert_eq!(controlled.aggregate, 0);
                    let result = if reverse {
                        t32f::compare(&mut right, &mut left, &mut controlled)
                    } else {
                        t32f::compare(&mut left, &mut right, &mut controlled)
                    };
                    if allowance == 4238 {
                        let report = result.expect("exact aggregate comparison allowance");
                        assert_eq!(report.counts, [[0; 15]; 2]);
                        assert_eq!(report.differences, [0; 15]);
                        assert!(report.first.is_none());
                        assert_eq!(report.gaps, [0, 0]);
                        assert!(report.canonical_equal);
                        assert!(report.equivalent);
                        assert_eq!(controlled.used, [384, 3500, 0, 354]);
                        assert_eq!(controlled.aggregate, 4238);
                        println!(
                            "T32_AGGREGATE_COMPARE reverse={reverse} counts={:?} differences={:?} gaps={:?} canonical_equal={} equivalent={}",
                            report.counts,
                            report.differences,
                            report.gaps,
                            report.canonical_equal,
                            report.equivalent
                        );
                        exact_passes += 1;
                    } else {
                        match result {
                            Err(error) => assert_eq!(error, t32c::Error::AggregateInterrupted),
                            Ok(_) => panic!("late aggregate refusal was not reached"),
                        }
                        // SOURCE: debit 169 proposes the full 354-byte equality
                        // charge after both canonical buffers and a local report
                        // exist. Prior 3884 stays spent; no successful report
                        // returns, and the denied debit is not partially spent.
                        assert_eq!(controlled.used, [384, 3500, 0, 0]);
                        assert_eq!(controlled.aggregate, 3884);
                        denials += 1;
                        unchanged();
                        let refused_used = controlled.used;
                        let refused_aggregate = controlled.aggregate;
                        // SOURCE: fresh lawful projections on the same owners
                        // yield two reuse reports; the refused meter is retained.
                        for reuse_reverse in [false, true] {
                            i3d_t32_compare(r.case, v4, v5, bridge, reuse_reverse, &empty_literal);
                            reuse_passes += 1;
                        }
                        assert_eq!(controlled.used, refused_used);
                        assert_eq!(controlled.aggregate, refused_aggregate);
                    }
                    unchanged();
                    println!(
                        "T32_AGGREGATE reverse={reverse} allowance={allowance} used={:?} aggregate={}",
                        controlled.used, controlled.aggregate
                    );
                }
            }
            observer = Some((scope.clone(), before.work, before.combined));
            unchanged();
            Ok(())
        });
        assert_eq!(callbacks, 1);
        assert_eq!(exact_passes, 2);
        assert_eq!(denials, 2);
        assert_eq!(reuse_passes, 4);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "empty", None);
        println!(
            "T32_AGGREGATE_COUNTS callbacks={callbacks} observations={} exact_passes={exact_passes} denials={denials} reuse_passes={reuse_passes}",
            observations.len()
        );
        let (observer, work, combined) = observer.unwrap();
        let after = observer.snapshot();
        assert_eq!(after.live, retained_ledger_baseline);
        assert_eq!(after.work, work);
        assert_eq!(after.combined, combined);
        // SOURCE: observer-held Scope payload and sticky work are distinct from
        // compare-only accounting, final retirement and V4 physical cleanup.
        println!(
            "T32_AGGREGATE_DROP raw_live={} retained_ledger_baseline={retained_ledger_baseline} sticky_combined={combined}",
            after.live
        );
    });
}

#[test]
fn i3d_t32_owning_empty_full_comparison_compared_bytes_exact_and_one_short_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: reviewed empty-grammar expectations under pinned GNU 1.96.1.
        // Two independent 177-byte literals require ComparedBytes 354.
        // Cap 353 refuses final equality after 168 debits spend 3884.
        let empty_literal = i3d_t32_empty_encoding();
        let retained_ledger_baseline = METER_PAYLOAD;
        let mut callbacks = 0;
        let mut exact_passes = 0;
        let mut denials = 0;
        let mut reuse_passes = 0;
        let mut observer = None;
        let observations = visit_requests([i3d_t32_request("empty")], |r, v4, v5, bridge, _| {
            callbacks += 1;
            let scope = v5
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let v4_program = v4.program_identity_bytes().to_vec();
            let v4_manifest = v4.evidence_manifest_bytes().to_vec();
            let v4_work = v4.aggregate_work();
            let v5_program = v5.program_identity().to_vec();
            let v5_manifest = v5.evidence_manifest().to_vec();
            let v5_work = v5.readiness.work;
            let v5_counts = v5.readiness.counts;
            let unchanged = || {
                assert_eq!(v4.program_identity_bytes(), v4_program);
                assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                assert_eq!(v4.aggregate_work(), v4_work);
                assert_eq!(v5.program_identity(), v5_program);
                assert_eq!(v5.evidence_manifest(), v5_manifest);
                assert_eq!(v5.readiness.work, v5_work);
                assert_eq!(v5.readiness.counts, v5_counts);
                assert_eq!(scope.snapshot(), before);
            };
            for reverse in [false, true] {
                for allowance in [354, 353] {
                    // SOURCE: setup and independent literal validation are
                    // separate from the fresh compare-only controlled meter.
                    let view = V5View::new(v5, bridge);
                    let mut setup = t32c::Meter::new(t32c::Limits::default());
                    let relation = t32f::Correspondence::from_v5(&view, &mut setup).unwrap();
                    let mut left = v4.full_projection(&relation, &mut setup).unwrap();
                    let mut right = view.full_projection(&relation, &mut setup).unwrap();
                    for projection in [&left, &right] {
                        i3d_t32_assert_projection(r.case, projection);
                        assert_eq!(
                            projection.canonical(&mut setup).unwrap().as_slice(),
                            empty_literal
                        );
                    }
                    unchanged();
                    let mut limits = t32c::Limits::default();
                    limits.channels[3] = allowance;
                    assert_eq!(limits.channels[..3], t32c::Limits::default().channels[..3]);
                    assert_eq!(limits.aggregate, t32c::Limits::default().aggregate);
                    let mut controlled = t32c::Meter::new(limits);
                    assert_eq!(controlled.used, [0; 4]);
                    assert_eq!(controlled.aggregate, 0);
                    let result = if reverse {
                        t32f::compare(&mut right, &mut left, &mut controlled)
                    } else {
                        t32f::compare(&mut left, &mut right, &mut controlled)
                    };
                    if allowance == 354 {
                        let report = result.expect("exact ComparedBytes comparison allowance");
                        assert_eq!(report.counts, [[0; 15]; 2]);
                        assert_eq!(report.differences, [0; 15]);
                        assert!(report.first.is_none());
                        assert_eq!(report.gaps, [0, 0]);
                        assert!(report.canonical_equal);
                        assert!(report.equivalent);
                        assert_eq!(controlled.used, [384, 3500, 0, 354]);
                        assert_eq!(controlled.aggregate, 4238);
                        println!(
                            "T32_COMPARED_BYTES_COMPARE reverse={reverse} counts={:?} differences={:?} gaps={:?} canonical_equal={} equivalent={}",
                            report.counts,
                            report.differences,
                            report.gaps,
                            report.canonical_equal,
                            report.equivalent
                        );
                        exact_passes += 1;
                    } else {
                        match result {
                            Err(error) => assert_eq!(
                                error,
                                t32c::Error::Interrupted(t32c::Resource::ComparedBytes)
                            ),
                            Ok(_) => panic!("late ComparedBytes refusal was not reached"),
                        }
                        // SOURCE: debit 169 proposes the full 354-byte equality
                        // charge after both canonical buffers and a local report
                        // exist. Channel denial precedes the default aggregate guard.
                        // Prior 3884 stays spent; no successful report
                        // returns, and the denied debit is not partially spent.
                        assert_eq!(controlled.used, [384, 3500, 0, 0]);
                        assert_eq!(controlled.aggregate, 3884);
                        denials += 1;
                        unchanged();
                        let refused_used = controlled.used;
                        let refused_aggregate = controlled.aggregate;
                        // SOURCE: fresh lawful projections on the same owners
                        // yield two reuse reports; the refused meter is retained.
                        for reuse_reverse in [false, true] {
                            i3d_t32_compare(r.case, v4, v5, bridge, reuse_reverse, &empty_literal);
                            reuse_passes += 1;
                        }
                        assert_eq!(controlled.used, refused_used);
                        assert_eq!(controlled.aggregate, refused_aggregate);
                    }
                    unchanged();
                    println!(
                        "T32_COMPARED_BYTES reverse={reverse} allowance={allowance} used={:?} aggregate={}",
                        controlled.used, controlled.aggregate
                    );
                }
            }
            observer = Some((scope.clone(), before.work, before.combined));
            unchanged();
            Ok(())
        });
        assert_eq!(callbacks, 1);
        assert_eq!(exact_passes, 2);
        assert_eq!(denials, 2);
        assert_eq!(reuse_passes, 4);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "empty", None);
        println!(
            "T32_COMPARED_BYTES_COUNTS callbacks={callbacks} observations={} exact_passes={exact_passes} denials={denials} reuse_passes={reuse_passes}",
            observations.len()
        );
        let (observer, work, combined) = observer.unwrap();
        let after = observer.snapshot();
        assert_eq!(after.live, retained_ledger_baseline);
        assert_eq!(after.work, work);
        assert_eq!(after.combined, combined);
        // SOURCE: observer-held Scope payload and sticky work are distinct from
        // compare-only accounting, final retirement and V4 physical cleanup.
        println!(
            "T32_COMPARED_BYTES_DROP raw_live={} retained_ledger_baseline={retained_ledger_baseline} sticky_combined={combined}",
            after.live
        );
    });
}

#[test]
fn i3d_t32_owning_empty_full_comparison_compared_bytes_aggregate_priority_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: two independent 177-byte encodings require a final debit354.
        // Pinned successful Vec capacities give prefix[384,3500,0,0]/3884.
        // PROPOSED: regress the existing channel-before-aggregate guard order.
        let empty_literal = i3d_t32_empty_encoding();
        let retained_ledger_baseline = METER_PAYLOAD;
        let mut callbacks = 0;
        let mut exact_passes = 0;
        let mut channel_denials = 0;
        let mut aggregate_denials = 0;
        let mut denials = 0;
        let mut reuse_passes = 0;
        let mut observer = None;
        let observations = visit_requests([i3d_t32_request("empty")], |r, v4, v5, bridge, _| {
            callbacks += 1;
            let scope = v5
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap()
                .clone();
            let before = scope.snapshot();
            let v4_program = v4.program_identity_bytes().to_vec();
            let v4_manifest = v4.evidence_manifest_bytes().to_vec();
            let v4_work = v4.aggregate_work();
            let v5_program = v5.program_identity().to_vec();
            let v5_manifest = v5.evidence_manifest().to_vec();
            let v5_work = v5.readiness.work;
            let v5_counts = v5.readiness.counts;
            let unchanged = || {
                assert_eq!(v4.program_identity_bytes(), v4_program);
                assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                assert_eq!(v4.aggregate_work(), v4_work);
                assert_eq!(v5.program_identity(), v5_program);
                assert_eq!(v5.evidence_manifest(), v5_manifest);
                assert_eq!(v5.readiness.work, v5_work);
                assert_eq!(v5.readiness.counts, v5_counts);
                assert_eq!(scope.snapshot(), before);
            };
            for reverse in [false, true] {
                for compared_cap in [354, 353] {
                    for aggregate_cap in [4238, 4237] {
                        // SOURCE: setup and both complete literal checks use a
                        // distinct default meter before the controlled call.
                        let view = V5View::new(v5, bridge);
                        let mut setup = t32c::Meter::new(t32c::Limits::default());
                        let relation = t32f::Correspondence::from_v5(&view, &mut setup).unwrap();
                        let mut left = v4.full_projection(&relation, &mut setup).unwrap();
                        let mut right = view.full_projection(&relation, &mut setup).unwrap();
                        for projection in [&left, &right] {
                            i3d_t32_assert_projection(r.case, projection);
                            assert_eq!(
                                projection.canonical(&mut setup).unwrap().as_slice(),
                                empty_literal
                            );
                        }
                        unchanged();
                        let mut limits = t32c::Limits::default();
                        limits.channels[3] = compared_cap;
                        limits.aggregate = aggregate_cap;
                        assert_eq!(limits.channels[..3], t32c::Limits::default().channels[..3]);
                        assert_eq!(limits.channels[3], compared_cap);
                        assert_eq!(limits.aggregate, aggregate_cap);
                        let mut controlled = t32c::Meter::new(limits);
                        assert_eq!(controlled.used, [0; 4]);
                        assert_eq!(controlled.aggregate, 0);
                        let result = if reverse {
                            t32f::compare(&mut right, &mut left, &mut controlled)
                        } else {
                            t32f::compare(&mut left, &mut right, &mut controlled)
                        };
                        if compared_cap == 354 && aggregate_cap == 4238 {
                            let report = result.expect("exact joint comparison allowances");
                            assert_eq!(report.counts, [[0; 15]; 2]);
                            assert_eq!(report.differences, [0; 15]);
                            assert!(report.first.is_none());
                            assert_eq!(report.gaps, [0, 0]);
                            assert!(report.canonical_equal);
                            assert!(report.equivalent);
                            assert_eq!(controlled.used, [384, 3500, 0, 354]);
                            assert_eq!(controlled.aggregate, 4238);
                            exact_passes += 1;
                            println!(
                                "T32_JOINT_COMPARE reverse={reverse} counts={:?} differences={:?} gaps={:?} canonical_equal={} equivalent={}",
                                report.counts,
                                report.differences,
                                report.gaps,
                                report.canonical_equal,
                                report.equivalent
                            );
                        } else {
                            let expected = if compared_cap == 353 {
                                t32c::Error::Interrupted(t32c::Resource::ComparedBytes)
                            } else {
                                assert_eq!(compared_cap, 354);
                                assert_eq!(aggregate_cap, 4237);
                                t32c::Error::AggregateInterrupted
                            };
                            match result {
                                Err(error) => assert_eq!(error, expected),
                                Ok(_) => panic!("joint final comparison refusal was not reached"),
                            }
                            // SOURCE: both buffers/local report exist before
                            // debit169. Both-short must choose the channel;
                            // neither refusal commits any of the final354.
                            assert_eq!(controlled.used, [384, 3500, 0, 0]);
                            assert_eq!(controlled.aggregate, 3884);
                            if compared_cap == 353 {
                                channel_denials += 1;
                            } else {
                                aggregate_denials += 1;
                            }
                            denials += 1;
                            unchanged();
                            let refused_used = controlled.used;
                            let refused_aggregate = controlled.aggregate;
                            // SOURCE: helper returns unit after asserting its
                            // full report; count only completed lawful returns.
                            for reuse_reverse in [false, true] {
                                i3d_t32_compare(
                                    r.case,
                                    v4,
                                    v5,
                                    bridge,
                                    reuse_reverse,
                                    &empty_literal,
                                );
                                reuse_passes += 1;
                                unchanged();
                            }
                            assert_eq!(controlled.used, refused_used);
                            assert_eq!(controlled.aggregate, refused_aggregate);
                        }
                        unchanged();
                        println!(
                            "T32_JOINT reverse={reverse} compared_cap={compared_cap} aggregate_cap={aggregate_cap} used={:?} aggregate={}",
                            controlled.used, controlled.aggregate
                        );
                    }
                }
            }
            observer = Some((scope.clone(), before.work, before.combined));
            unchanged();
            Ok(())
        });
        assert_eq!(callbacks, 1);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "empty", None);
        assert_eq!(exact_passes, 2);
        assert_eq!(channel_denials, 4);
        assert_eq!(aggregate_denials, 2);
        assert_eq!(denials, 6);
        assert_eq!(reuse_passes, 12);
        println!(
            "T32_JOINT_COUNTS callbacks={callbacks} observations={} exact_passes={exact_passes} channel_denials={channel_denials} aggregate_denials={aggregate_denials} denials={denials} reuse_passes={reuse_passes}",
            observations.len()
        );
        let (observer, work, combined) = observer.unwrap();
        let after = observer.snapshot();
        assert_eq!(after.live, retained_ledger_baseline);
        assert_eq!(after.work, work);
        assert_eq!(after.combined, combined);
        // SOURCE: live observer retains symbolic Scope payload/sticky work.
        // This checks no peak reset, final retirement or physical V4 cleanup.
        println!(
            "T32_JOINT_DROP raw_live={} retained_ledger_baseline={retained_ledger_baseline} sticky_combined={combined}",
            after.live
        );
    });
}

#[test]
fn i3d_t32_owning_checked_division_priority_swap_is_a_difference_512k() {
    i3d_t32_stack512(|| {
        // SOURCE: PrioritizedCases tag2, count2, DivisionByZero2, Overflow1.
        // The independent literals do not call either projection encoder.
        let original = [2u8, 2, 0, 0, 0, 0, 0, 0, 0, 2, 1];
        let swapped = [2u8, 2, 0, 0, 0, 0, 0, 0, 0, 1, 2];
        // SOURCE: includes both SCC roles and the closed unknown=false sentinel.
        let expected_counts: [usize; 15] = [1, 0, 2, 1, 1, 1, 1, 1, 1, 0, 1, 4, 0, 0, 1];
        let empty_literal = i3d_t32_empty_encoding();
        let mut callbacks = 0;
        let mut direct_calls = 0;
        let mut equal_reports = 0;
        let mut different_reports = 0;
        let mut reuse_passes = 0;
        let mut observer = None;
        let observations = visit_requests(
            [i3d_t32_request("checked_division")],
            |r, v4, v5, bridge, _| {
                callbacks += 1;
                let scope = v5
                    .predecessor
                    .predecessor
                    .predecessor
                    .predecessor
                    .predecessor
                    .resolution_scope
                    .as_ref()
                    .unwrap()
                    .clone();
                let before = scope.snapshot();
                let v4_program = v4.program_identity_bytes().to_vec();
                let v4_manifest = v4.evidence_manifest_bytes().to_vec();
                let v4_work = v4.aggregate_work();
                let v5_program = v5.program_identity().to_vec();
                let v5_manifest = v5.evidence_manifest().to_vec();
                let v5_work = v5.readiness.work;
                let v5_counts = v5.readiness.counts;
                let unchanged = || {
                    assert_eq!(v4.program_identity_bytes(), v4_program);
                    assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                    assert_eq!(v4.aggregate_work(), v4_work);
                    assert_eq!(v5.program_identity(), v5_program);
                    assert_eq!(v5.evidence_manifest(), v5_manifest);
                    assert_eq!(v5.readiness.work, v5_work);
                    assert_eq!(v5.readiness.counts, v5_counts);
                    assert_eq!(scope.snapshot(), before);
                };
                for reverse in [false, true] {
                    // SOURCE: side0 is unchanged, side1 V4, side2 V5, before reversal.
                    for mutation_side in [0u8, 1, 2] {
                        let view = V5View::new(v5, bridge);
                        let mut setup = t32c::Meter::new(t32c::Limits::default());
                        let relation = t32f::Correspondence::from_v5(&view, &mut setup).unwrap();
                        let mut left = v4.full_projection(&relation, &mut setup).unwrap();
                        let mut right = view.full_projection(&relation, &mut setup).unwrap();
                        for projection in [&left, &right] {
                            i3d_t32_assert_projection(r.case, projection);
                            assert!(projection.gaps.is_empty());
                            assert_eq!(projection.records.len(), 15);
                            let mut census = [0usize; 15];
                            for record in &projection.records {
                                census[record.channel as usize] += 1;
                            }
                            assert_eq!(census, expected_counts);
                        }
                        assert_eq!(
                            left.records
                                .iter()
                                .find(|record| record.channel == t32f::Channel::OrderedFailures)
                                .unwrap()
                                .key,
                            right
                                .records
                                .iter()
                                .find(|record| record.channel == t32f::Channel::OrderedFailures)
                                .unwrap()
                                .key
                        );
                        // SOURCE: test snapshots are outside the comparison meter/Scope.
                        let left_records = left
                            .records
                            .iter()
                            .map(|record| {
                                (record.channel, record.key.clone(), record.value.clone())
                            })
                            .collect::<Vec<_>>();
                        let right_records = right
                            .records
                            .iter()
                            .map(|record| {
                                (record.channel, record.key.clone(), record.value.clone())
                            })
                            .collect::<Vec<_>>();
                        unchanged();
                        if mutation_side != 0 {
                            let projection = if mutation_side == 1 {
                                &mut left
                            } else {
                                &mut right
                            };
                            let record = projection
                                .records
                                .iter_mut()
                                .find(|record| record.channel == t32f::Channel::OrderedFailures)
                                .unwrap();
                            assert_eq!(record.value.as_slice(), original.as_slice());
                            record.value.swap(9, 10);
                            assert_eq!(record.value.as_slice(), swapped.as_slice());
                        }
                        for (side, projection, saved) in
                            [(1u8, &left, &left_records), (2u8, &right, &right_records)]
                        {
                            assert_eq!(projection.records.len(), saved.len());
                            for (record, old) in projection.records.iter().zip(saved.iter()) {
                                assert_eq!(record.channel, old.0);
                                assert_eq!(record.key.as_slice(), old.1.as_slice());
                                if side == mutation_side
                                    && record.channel == t32f::Channel::OrderedFailures
                                {
                                    assert_eq!(record.value.as_slice(), swapped.as_slice());
                                } else {
                                    assert_eq!(record.value.as_slice(), old.2.as_slice());
                                }
                            }
                            for (channel, value) in [
                                (t32f::Channel::Membership, &[3u8, 0][..]),
                                (t32f::Channel::Totality, &[2u8][..]),
                            ] {
                                assert_eq!(
                                    projection
                                        .records
                                        .iter()
                                        .find(|record| record.channel == channel)
                                        .unwrap()
                                        .value
                                        .as_slice(),
                                    value
                                );
                            }
                        }
                        unchanged();
                        let limits = t32c::Limits::default();
                        assert_eq!(
                            limits.channels,
                            [134_217_728, 8_388_608, 8_388_608, 268_435_456]
                        );
                        assert_eq!(limits.aggregate, 536_870_912);
                        let mut compared = t32c::Meter::new(limits);
                        assert_eq!(compared.used, [0; 4]);
                        assert_eq!(compared.aggregate, 0);
                        let report = if reverse {
                            t32f::compare(&mut right, &mut left, &mut compared)
                        } else {
                            t32f::compare(&mut left, &mut right, &mut compared)
                        }
                        .expect("T32 priority swap requires a complete Ok comparison report");
                        assert_eq!(report.counts, [expected_counts; 2]);
                        let changed = mutation_side != 0;
                        let mut differences = [0usize; 15];
                        differences[t32f::Channel::OrderedFailures as usize] = usize::from(changed);
                        assert_eq!(report.differences, differences);
                        assert_eq!(
                            report.first,
                            if changed {
                                Some(t32f::FullDifference {
                                    channel: t32f::Channel::OrderedFailures,
                                    left: Some(4),
                                    right: Some(4),
                                })
                            } else {
                                None
                            }
                        );
                        assert_eq!(report.gaps, [0, 0]);
                        assert_eq!(report.canonical_equal, !changed);
                        assert_eq!(report.equivalent, !changed);
                        direct_calls += 1;
                        unchanged();
                        println!(
                            "T32_PRIORITY_COMPARE reverse={reverse} mutation_side={mutation_side} counts={:?} differences={:?} first={:?} gaps={:?} canonical_equal={} equivalent={}",
                            report.counts,
                            report.differences,
                            report.first,
                            report.gaps,
                            report.canonical_equal,
                            report.equivalent
                        );
                        if changed {
                            different_reports += 1;
                            let saved_used = compared.used;
                            let saved_aggregate = compared.aggregate;
                            for reuse_reverse in [false, true] {
                                i3d_t32_compare(
                                    r.case,
                                    v4,
                                    v5,
                                    bridge,
                                    reuse_reverse,
                                    &empty_literal,
                                );
                                reuse_passes += 1;
                                unchanged();
                            }
                            assert_eq!(compared.used, saved_used);
                            assert_eq!(compared.aggregate, saved_aggregate);
                        } else {
                            equal_reports += 1;
                        }
                        unchanged();
                    }
                }
                observer = Some((scope.clone(), before.work, before.combined));
                unchanged();
                Ok(())
            },
        );
        assert_eq!(callbacks, 1);
        assert_eq!(observations.len(), 1);
        i3d_t32_assert_observation(&observations[0], "checked_division", None);
        assert_eq!(direct_calls, 6);
        assert_eq!(equal_reports, 2);
        assert_eq!(different_reports, 4);
        assert_eq!(reuse_passes, 8);
        println!(
            "T32_PRIORITY_COUNTS callbacks={callbacks} observations={} direct_calls={direct_calls} equal_reports={equal_reports} different_reports={different_reports} reuse_passes={reuse_passes}",
            observations.len()
        );
        let (observer, work, combined) = observer.unwrap();
        let after = observer.snapshot();
        assert_eq!(after.live, METER_PAYLOAD);
        assert_eq!(after.work, work);
        assert_eq!(after.combined, combined);
        // SOURCE: observer-held ledger only; no physical peak/funding or final-zero claim.
        println!(
            "T32_PRIORITY_DROP raw_live={} retained_ledger_baseline={} sticky_combined={combined}",
            after.live, METER_PAYLOAD
        );
    });
}

// C4 Slice 4 E4-5, the remaining slots: the ten raw ID requests of `corpus()`
// and the real-inferred initializer entrance of i3d_source_entry_tests.rs:794+.
// The S4 probe (i2p_c4_slice4_probe_tests.rs) cannot name this module, so these
// observations use its collector here, with its collection checks copied from
// i2p_c4_slice4_probe_tests.rs:66-74, 145-293, 494-534 and 568-682. Only P is
// observed; later stages print NOT_RUN, or NOT_REACHED after a P refusal. No
// outcome is pinned: expected values are UNKNOWN until measured.
#[cfg(test)]
mod c4s4_e45_slots {
    use super::*;
    use crate::compiler::callable_materialization::s4_probe::{
        self as probe, Knowledge, RunResult, Snapshot, Step, UseOutcome, UseStage,
    };
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::semantic_authority_parts_preserved_for_test;
    use crate::structure_graph::StructureGraph;
    use std::collections::BTreeSet;

    /// The ten raw ID requests of `corpus()`, in its order.
    const RAW_ID_CASES: [&str; 10] = [
        "empty",
        "checked_cycle",
        "checked_cycle_with_caller",
        "recursive_option",
        "wrapping_option",
        "recursive_vector",
        "wrapping_vector",
        "iterate_no_capture",
        "checked_division",
        "explicit_bound_iterate",
    ];

    /// The stages after P on the fixture route (`finalize_v5`, :368-418).
    const LATER: &str = "I3-A,EA-inputs,EA-preparation,EA-preparation.observation,\
                         EA-2.build,EA-3.resolve,EA-3E,EA-4-A,EA-4-B,EA-4-C";

    fn on_large_stack(name: &'static str, body: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .name(name.into())
            .stack_size(64 * 1024 * 1024)
            .spawn(body)
            .unwrap()
            .join()
            .unwrap();
    }

    /// As i2p_c4_slice4_probe_tests.rs:148-152.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Reach {
        Required,
        Optional,
    }

    /// As i2p_c4_slice4_probe_tests.rs:155-162.
    fn attempted_step(entry: &probe::OrdinaryUse) -> Option<bool> {
        match entry.stage {
            UseStage::TransportProbe => Some(entry.transport == Step::Attempted),
            UseStage::Construction => Some(entry.construction == Step::Attempted),
            UseStage::NodeProtocol => Some(entry.node_signature == Step::Attempted),
            _ => None,
        }
    }

    /// As i2p_c4_slice4_probe_tests.rs:164-168.
    fn has_attempted(entry: &probe::OrdinaryUse) -> bool {
        entry.transport == Step::Attempted
            || entry.construction == Step::Attempted
            || entry.node_signature == Step::Attempted
    }

    /// The probe's collection checks, as i2p_c4_slice4_probe_tests.rs:170-275.
    fn assert_complete(label: &str, snapshot: &Snapshot, reach: Reach) -> bool {
        assert!(snapshot.enabled, "{label}: collected while enabled");
        assert_eq!(
            snapshot.overflow,
            probe::Overflow::default(),
            "{label}: no overflow, orphan step or busy seam"
        );
        let uses: Vec<_> = snapshot.uses.iter().flatten().collect();
        let mut partial = false;
        let mut runs = 0;
        for (index, run) in snapshot.runs.iter().enumerate() {
            let Some(run) = run else { continue };
            runs += 1;
            let mine: Vec<_> = uses
                .iter()
                .filter(|entry| entry.run == Some(index))
                .collect();
            match &run.result {
                RunResult::Entered => {
                    assert!(
                        !run.entry_charged && mine.is_empty(),
                        "{label}: run {index} either exited or refused at its entry debit"
                    );
                    assert!(reach == Reach::Optional, "{label}: run {index} completes");
                }
                RunResult::Completed { invocations } => {
                    assert!(run.entry_charged, "{label}: run {index} entry debit");
                    assert!(
                        mine.iter()
                            .all(|entry| entry.outcome != UseOutcome::Entered),
                        "{label}: completed run {index} finished every use"
                    );
                    let recorded: BTreeSet<_> = mine
                        .iter()
                        .filter(|entry| matches!(entry.outcome, UseOutcome::Recorded { .. }))
                        .map(|entry| (entry.owner, entry.path, entry.path_len))
                        .collect();
                    assert_eq!(
                        recorded.len(),
                        *invocations,
                        "{label}: run {index} recorded uses reconcile with its invocations"
                    );
                }
                RunResult::Refused(text) => {
                    partial |= text.truncated;
                    assert!(reach == Reach::Optional, "{label}: run {index} completes");
                    let unfinished: Vec<_> = mine
                        .iter()
                        .enumerate()
                        .filter(|(_, entry)| entry.outcome == UseOutcome::Entered)
                        .collect();
                    assert!(
                        unfinished.len() <= 1,
                        "{label}: run {index} one unfinished use"
                    );
                    if let Some((position, entry)) = unfinished.first() {
                        assert_eq!(*position + 1, mine.len(), "{label}: unfinished use is last");
                        assert_ne!(entry.stage, UseStage::Done, "{label}: unfinished stage");
                        if let Some(attempted) = attempted_step(entry) {
                            assert!(attempted, "{label}: a begun step that refused is Attempted");
                        }
                    }
                }
            }
        }
        for (position, entry) in uses.iter().enumerate() {
            assert!(
                entry.run.is_some_and(|run| snapshot.runs[run].is_some()),
                "{label}: use {position} names a recorded run"
            );
            if entry.outcome != UseOutcome::Entered {
                assert!(entry.declared.is_some(), "{label}: use {position} declared");
                assert!(
                    !has_attempted(entry),
                    "{label}: use {position} no Attempted step"
                );
            }
            if let UseOutcome::Recorded { knowledge, .. } = entry.outcome {
                assert_eq!(entry.stage, UseStage::Done, "{label}: use {position} done");
                if let Knowledge::Closed { truncated, .. } = knowledge {
                    partial |= truncated;
                }
            }
        }
        if reach == Reach::Required {
            assert!(runs > 0, "{label}: the native ordinary replay was reached");
        }
        partial
    }

    /// As i2p_c4_slice4_probe_tests.rs:277-293.
    fn assert_off(label: &str) {
        let off = probe::snapshot();
        assert!(!off.enabled, "{label}: collector off");
        assert!(
            off.frames.iter().all(Option::is_none)
                && off.runs.iter().all(Option::is_none)
                && off.uses.iter().all(Option::is_none)
                && off.edges.iter().all(Option::is_none),
            "{label}: nothing collected while off"
        );
        assert_eq!(
            off.overflow,
            probe::Overflow::default(),
            "{label}: off counters"
        );
    }

    /// One owning P preparation as the probe's typed projection, as
    /// i2p_c4_slice4_probe_tests.rs:487-534.
    fn project(
        result: PrivateI2paPrepareResultV1,
        before: &MonoCatModule,
        structures: &StructureGraph,
    ) -> (impl PartialEq + std::fmt::Debug + use<>, bool, bool) {
        match result {
            PrivateI2paPrepareResultV1::Prepared(prepared) => {
                let custody = semantic_authority_parts_preserved_for_test(
                    before,
                    structures,
                    prepared.source.module(),
                    prepared.source.structures(),
                );
                let projection = Ok((
                    prepared.eligible.identity.clone(),
                    prepared.exact_witness.identity.clone(),
                    prepared.binding.behavior.clone(),
                    prepared.binding.identity.clone(),
                    prepared.adjuncts.derived_indexes.identity.clone(),
                    prepared.adjuncts.reconstruction.identity.clone(),
                    prepared.adjuncts.readiness.identity.clone(),
                    prepared.adjuncts.readiness.counters,
                ));
                (projection, custody, true)
            }
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                let custody = semantic_authority_parts_preserved_for_test(
                    before,
                    structures,
                    failure.source.module(),
                    failure.source.structures(),
                );
                let blocked = failure
                    .blocked
                    .as_ref()
                    .map(|blocked| blocked.identity.clone());
                let projection = Err((failure.stage, failure.error, blocked));
                (projection, custody, false)
            }
        }
    }

    fn print_request(id: &str, fields: &str) {
        println!("C4S4_E45_REQUEST id={id} {fields}");
    }

    /// As i2p_c4_slice4_probe_tests.rs:572-646.
    fn print_observations(id: &str, snapshot: &Snapshot) {
        let mut runs = 0;
        for (index, run) in snapshot.runs.iter().enumerate() {
            let Some(run) = run else { continue };
            runs += 1;
            let result = match &run.result {
                RunResult::Entered => "Entered(refused at the entry debit)".to_string(),
                RunResult::Completed { invocations } => {
                    format!("Completed invocations={invocations}")
                }
                RunResult::Refused(text) => {
                    format!("Refused({}) truncated={}", text.as_str(), text.truncated)
                }
            };
            println!(
                "C4S4_E45_RUN subject={id} run={index} order={} totals={} entry_charged={} result={result}",
                if run.reverse { "Reverse" } else { "Forward" },
                run.totals,
                run.entry_charged
            );
        }
        if runs == 0 {
            println!("C4S4_E45_RUN subject={id} native ordinary replay NOT REACHED");
        }
        for entry in snapshot.uses.iter().flatten() {
            println!(
                "C4S4_E45_USE subject={id} run={:?} owner={:?} path={:?} eval={:?} closure={:?} \
                 transport={:?} construction={:?} node_signature={:?} declared={:?} \
                 bootstrap={:?} stage={:?} outcome={:?}",
                entry.run,
                entry.owner,
                &entry.path[..entry.path_len.min(probe::PATH_CAPACITY)],
                entry.eval,
                entry.closure,
                entry.transport,
                entry.construction,
                entry.node_signature,
                entry.declared,
                entry.bootstrap,
                entry.stage,
                entry.outcome
            );
        }
        for edge in snapshot.edges.iter().flatten() {
            let protocol_rule = if edge.transport.is_some() {
                "transport"
            } else if edge.construction.is_some() {
                "construction"
            } else if edge.node_signature.is_some() {
                "node-signature"
            } else {
                "inferred"
            };
            let target_rule = if edge.construction.is_some() {
                "construction"
            } else if edge.transport.is_some() {
                "transport"
            } else {
                "none"
            };
            println!(
                "C4S4_E45_V4EDGE subject={id} owner={:?} eval={:?} closure={:?} protocol={:?} \
                 transport={:?} construction={:?} node_signature={:?} \
                 protocol_rule=transport-first:{protocol_rule} \
                 target_rule=construction-first:{target_rule}",
                edge.owner,
                edge.eval,
                edge.closure,
                edge.protocol,
                edge.transport,
                edge.construction,
                edge.node_signature
            );
        }
    }

    /// As i2p_c4_slice4_probe_tests.rs:648-682, with two additions: the
    /// collected values print (C4S4_E45_COLLECTED, then the RUN, USE and
    /// V4EDGE lines) before any check, so a failing check keeps the
    /// observation; and the Prepared flag is returned for C4S4_E45_LATER.
    fn observe<R: PartialEq + std::fmt::Debug>(
        id: &str,
        run: impl Fn() -> (R, bool, bool),
    ) -> (Snapshot, bool) {
        let session = probe::enable();
        let (with_value, with_custody, reached) = run();
        let snapshot = probe::snapshot();
        drop(session);
        let (without_value, without_custody, _) = run();
        println!(
            "C4S4_E45_COLLECTED subject={id} prepared={reached} custody={with_custody}/{without_custody} \
             equal={} runs={} uses={} v4_edges={} projection={with_value:?}",
            with_value == without_value,
            snapshot.runs.iter().flatten().count(),
            snapshot.uses.iter().flatten().count(),
            snapshot.edges.iter().flatten().count()
        );
        print_observations(id, &snapshot);
        assert_off(id);
        let reach = if reached {
            Reach::Required
        } else {
            Reach::Optional
        };
        let partial = assert_complete(id, &snapshot, reach);
        println!(
            "C4S4_E45_OUTCOME subject={id} projection={with_value:?} custody={with_custody}/{without_custody} \
             reach={reach:?} partial_payload={partial} runs={} uses={} v4_edges={}",
            snapshot.runs.iter().flatten().count(),
            snapshot.uses.iter().flatten().count(),
            snapshot.edges.iter().flatten().count()
        );
        assert!(
            with_value == without_value,
            "{id}: equal typed projections with and without collection"
        );
        assert!(with_custody && without_custody, "{id}: source custody");
        (snapshot, reached)
    }

    fn print_config(id: &str, session: &PrivateI2paConstructionSessionV1) {
        println!(
            "C4S4_E45_CONFIG subject={id} profile={:?} limits={:?}",
            session.derivation_profile, session.limits
        );
    }

    fn print_later(id: &str, prepared: bool, claims: usize) {
        let status = if prepared {
            "NOT_RUN reason=this-probe-observes-P-only"
        } else {
            "NOT_REACHED reason=P-refused"
        };
        println!(
            "C4S4_E45_LATER subject={id} after=P.prepare stages={LATER} status={status} \
             supplied_claims={claims} claims_enter=EA-preparation(i3d_paired_inputs.rs:374-379)"
        );
    }

    /// The V5 fixture entrance of `v5` (:249-262), up to its `finalize_v5` call:
    /// the same ordinals, P limits, `entry_v1` and `invocation_v2` selections.
    fn fixture_entrance(
        typed: SemanticallyTypedMonoCatProgram,
        request: &PairedInput,
    ) -> PrivateI2paConstructionSessionV1 {
        let mut p = PrivateI2paConstructionSessionV1::fixture(
            typed,
            request.ordinals.clone().into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        if request.entry_v1 {
            p.derivation_profile =
                super::super::paired_dimension_acquisition::complete::SelectedProfile::entry();
        }
        if request.invocation_v2 {
            p.derivation_profile = p.derivation_profile.with_invocation_v2();
        }
        p
    }

    fn raw_id(case: &'static str) {
        let requests = corpus();
        let index = requests
            .iter()
            .position(|request| request.case == case)
            .unwrap_or_else(|| panic!("{case}: a corpus() request"));
        let request = requests.into_iter().nth(index).unwrap();
        let id = format!("ID-raw/{case}");
        let claims = match &request.claims {
            ClaimRequest::NoExplicitClaims => Vec::new(),
            ClaimRequest::Declared(claims) => claims.clone(),
        };
        print_request(
            &id,
            &format!(
                "label=raw source=i3d_paired_inputs.rs:931-981(corpus()[{index}]) mode=Fixture \
                 entrance=i3d_paired_inputs.rs:245-264(v5:typed_preserving_original+\
                 PrivateI2paConstructionSessionV1::fixture(ordinals,I2paLimitsV1::default,None)) \
                 entry_v1={} invocation_v2={} derivation=entry_v1:{}+invocation_v2:{} \
                 claims_supplied={} claims_explicit={} v5_limits_after_p={:?} \
                 operational_profile_bound={} definitions={} original_topology={} ordinals={:?} \
                 (profile and limits at P: C4S4_E45_CONFIG)",
                request.entry_v1,
                request.invocation_v2,
                if request.entry_v1 {
                    "SelectedProfile::entry"
                } else {
                    "fixture-default"
                },
                if request.invocation_v2 {
                    "with_invocation_v2"
                } else {
                    "unchanged"
                },
                claims.len(),
                matches!(request.claims, ClaimRequest::Declared(_)),
                request.v5_limits,
                request.profile.bound_profile,
                request.module.definitions.len(),
                if request.module.callable_topology.is_some() {
                    "Some"
                } else {
                    "None"
                },
                request.ordinals
            ),
        );
        for (position, claim) in claims.iter().enumerate() {
            println!(
                "C4S4_E45_CLAIM subject={id} index={position} protocol={:?} origin={:?} summary={:?}",
                claim.protocol, claim.origin, claim.summary
            );
        }
        // One acquisition, cloned for each run, as the probe's W1 (:838-842).
        let typed = super::super::paired_dimension_acquisition::typed_preserving_original(
            request.module.clone(),
        );
        let (_, prepared) = observe(&id, || {
            let session = fixture_entrance(typed.clone(), &request);
            print_config(&id, &session);
            project(session.prepare(), typed.module(), typed.structures())
        });
        print_later(&id, prepared, claims.len());
    }

    #[test]
    fn c4s4_e45_raw_id_corpus_binding() {
        on_large_stack("c4s4_e45_raw_id_corpus_binding", || {
            let cases: Vec<_> = corpus().iter().map(|request| request.case).collect();
            println!(
                "C4S4_E45_RAW_ID_CORPUS count={} cases={cases:?}",
                cases.len()
            );
            assert_eq!(cases, RAW_ID_CASES, "corpus() names and order");
        });
    }

    // Each exact test observes one corpus() request independently.
    macro_rules! raw_id_observations {
        ($($test:ident => $case:literal),+ $(,)?) => {$(
            #[test]
            fn $test() {
                on_large_stack(stringify!($test), || raw_id($case));
            }
        )+};
    }

    raw_id_observations! {
        c4s4_e45_raw_id_empty => "empty",
        c4s4_e45_raw_id_checked_cycle => "checked_cycle",
        c4s4_e45_raw_id_checked_cycle_with_caller => "checked_cycle_with_caller",
        c4s4_e45_raw_id_recursive_option => "recursive_option",
        c4s4_e45_raw_id_wrapping_option => "wrapping_option",
        c4s4_e45_raw_id_recursive_vector => "recursive_vector",
        c4s4_e45_raw_id_wrapping_vector => "wrapping_vector",
        c4s4_e45_raw_id_iterate_no_capture => "iterate_no_capture",
        c4s4_e45_raw_id_checked_division => "checked_division",
        c4s4_e45_raw_id_explicit_bound_iterate => "explicit_bound_iterate",
    }

    /// The real-inferred initializer entrance of i3d_source_entry_tests.rs:794-817:
    /// its source fixture, and the V5 session `run_pair` builds for it there
    /// (:644, `selected_entry(source, Some(ordinals))` at :429-468), with
    /// `selected_entry`'s own mode and compatibility checks; no explicit claims
    /// (`run_pair`, :631).
    #[test]
    fn c4s4_e45_real_inferred_initializer_entry() {
        on_large_stack("c4s4_e45_real_inferred_initializer_entry", || {
            use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::tests::entry_v1_real_direct_source;
            let id = "ID-genuine/initializer";
            let (source, ordinals, initializer, _) = entry_v1_real_direct_source(1, false);
            print_request(
                id,
                &format!(
                    "label=genuine source=i2b_prospective_topology.rs:22361(tests::\
                     entry_v1_real_direct_source(1,false)) mode=Fixture \
                     entrance=i3d_source_entry_tests.rs:443-458(selected_entry(source,Some(ordinals))) \
                     derivation=EntryV1 compatibility=V2 claims_supplied=0 claims_explicit=false \
                     v5_limits_after_p={:?} initializer={initializer:?} \
                     source_declaration_authority={} source_identity_context={} \
                     initializer_entry={} initializer_signature={} definitions={} ordinals={ordinals:?} \
                     (profile and limits at P: C4S4_E45_CONFIG)",
                    Limits::default(),
                    source.module().has_source_declaration_authority(),
                    if source.module().source_identity_context.is_some() {
                        "Some"
                    } else {
                        "None"
                    },
                    source.initializer_entry(initializer).is_some(),
                    source.module().callable_signatures.by_definition[initializer].is_some(),
                    source.module().definitions.len()
                ),
            );
            let (_, prepared) = observe(id, || {
                let mut session = PrivateI2paConstructionSessionV1::fixture(
                    source.clone(),
                    ordinals.clone().into_iter().collect(),
                    I2paLimitsV1::default(),
                    None,
                );
                session.derivation_profile =
                    super::super::paired_dimension_acquisition::complete::SelectedProfile::entry();
                assert!(matches!(
                    &session.source_mode,
                    PrivateI2paSourceModeV1::Fixture(_)
                ));
                session.derivation_profile = session.derivation_profile.with_invocation_v2();
                assert_eq!(
                    session.derivation_profile.mode(),
                    EntryDerivationModeV1::EntryV1
                );
                assert_eq!(
                    session.derivation_profile.meet_rule(),
                    InvocationCompatibilityRule::V2
                );
                print_config(id, &session);
                project(session.prepare(), source.module(), source.structures())
            });
            print_later(id, prepared, 0);
        });
    }
}
