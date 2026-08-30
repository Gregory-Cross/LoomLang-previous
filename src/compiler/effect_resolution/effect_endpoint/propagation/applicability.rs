//! Private EA-3E-C explicit-bound use reconstruction and publication.
//!
//! C is the sole production owner of the provisional EA-3E typestate. It
//! consumes the complete B transaction, reconstructs declarations and actual
//! executable uses from retained source authority, replays every applicable
//! comparison, and independently validates the overlay before publication.

use super::*;
use crate::compiler::effect_preparation::effect_control::{
    CurrentControlManifest, CurrentTraversalDisposition, CurrentTraversalManifest,
    ResolvedControlEquationId,
};
use crate::compiler::effect_preparation::{
    OperationalBoundProfileV1, SealedTopologyBoundOperationalContracts,
    TopologyBoundOperationalBoundId, TopologyBoundProtocolRef,
};
use crate::compiler::effect_resolution::InvocationRegionIdentity;
use crate::pcg::callable_topology::CallableEdge;
use crate::pcg::ids::{CallableEntrySignatureId, DefId};

#[allow(dead_code)]
mod finalization;

pub(crate) use finalization::{
    EffectAuditFinalization, EffectAuditFinalizationError, EffectAuditedMonoCatProgram,
};

const DECLARATION_DOMAIN: &[u8] = b"loom.effect-audit.ea3e-c.explicit-bound-declaration";
const USE_DOMAIN: &[u8] = b"loom.effect-audit.ea3e-c.explicit-bound-use";
const PENDING_DOMAIN: &[u8] = b"loom.effect-audit.ea3e-c.pending-semantic-core";
const READINESS_DOMAIN: &[u8] = b"loom.effect-audit.ea3e-c.readiness";
const EXPRESSION_ACCESS_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.expression-access";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ExplicitBoundDeclarationId(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ExplicitBoundUseId(u32);

#[derive(Clone, Debug, PartialEq, Eq)]
struct ExplicitBoundDeclaration {
    id: ExplicitBoundDeclarationId,
    local_bound: TopologyBoundOperationalBoundId,
    protocol: TopologyBoundProtocolRef,
    contract: OperationalSummary,
    contract_bytes: Box<[u8]>,
    claim_origin: Box<[u8]>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Debug, PartialEq, Eq)]
struct ExplicitBoundDeclarationSet {
    records: Box<[ExplicitBoundDeclaration]>,
    by_local_bound: BTreeMap<u32, ExplicitBoundDeclarationId>,
    by_local_protocol: BTreeMap<u32, ExplicitBoundDeclarationId>,
    bounds_authority_bytes: Box<[u8]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ExplicitBoundUseKind {
    ClosedInvocationCandidate,
    ClosedTraversalCandidate,
    OpenInvocation,
    OpenTraversal,
}

impl ExplicitBoundUseKind {
    fn tag(self) -> u8 {
        match self {
            Self::ClosedInvocationCandidate => 0x01,
            Self::ClosedTraversalCandidate => 0x02,
            Self::OpenInvocation => 0x03,
            Self::OpenTraversal => 0x04,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TraversalUseContext {
    equation: ResolvedControlEquationId,
    callback_component_path: Box<[u16]>,
    manifest: CurrentTraversalManifest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ExplicitBoundUse {
    id: ExplicitBoundUseId,
    kind: ExplicitBoundUseKind,
    coordinate: PropagatedCoordinateId,
    stable_coordinate: StableEndpointCoordinate,
    invocation: super::super::super::InvocationRegionIdentity,
    protocol: TopologyBoundProtocolRef,
    declaration: ExplicitBoundDeclarationId,
    candidate_definition: Option<DefId>,
    candidate_identity: Option<crate::pcg::callable_topology::CanonicalDefinitionIdentity>,
    candidate_summary: Option<super::super::super::DefinitionOperationalSummaryId>,
    traversal: Option<TraversalUseContext>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Debug, PartialEq, Eq)]
struct ExplicitBoundUseSet {
    records: Box<[ExplicitBoundUse]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PendingObligationSemanticCore {
    KnownCandidateConformance {
        originating_invocation: super::super::super::InvocationRegionIdentity,
        traversal: Option<super::super::super::TraversalOperationalObligationContext>,
        candidate_definition: DefId,
        candidate: crate::pcg::callable_topology::CanonicalDefinitionIdentity,
        current_summary: OperationalSummary,
        required_equation_entries: Box<[super::super::super::OperationalEquationEntry]>,
        required_control_equations: Box<[ResolvedControlEquationId]>,
        explicit_bound: TopologyBoundOperationalBoundId,
    },
    OpenProtocolProvenance {
        originating_invocation: super::super::super::InvocationRegionIdentity,
        traversal: Option<super::super::super::TraversalOperationalObligationContext>,
        protocol: TopologyBoundProtocolRef,
        explicit_bound: TopologyBoundOperationalBoundId,
        claim_origin: Box<[u8]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ApplicablePendingObligation {
    use_id: ExplicitBoundUseId,
    core: PendingObligationSemanticCore,
    canonical_core_bytes: Box<[u8]>,
}

#[derive(Debug, PartialEq, Eq)]
struct ApplicablePendingObligations {
    records: Box<[ApplicablePendingObligation]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProvenInapplicableExplicitUse {
    use_id: ExplicitBoundUseId,
    conclusion: EndpointConclusionKey,
    proof_bytes: Box<[u8]>,
    coordinate: StableEndpointCoordinate,
}

#[derive(Debug, PartialEq, Eq)]
struct ProvenInapplicableExplicitUses {
    records: Box<[ProvenInapplicableExplicitUse]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EndpointAwareBoundUseDecision {
    ApplicableCompleteMatched { use_id: ExplicitBoundUseId },
    ApplicableEquationDependent { use_id: ExplicitBoundUseId },
    ApplicableOpenProtocol { use_id: ExplicitBoundUseId },
    ProvenInapplicable { use_id: ExplicitBoundUseId },
}

#[derive(Debug, PartialEq, Eq)]
struct EndpointAwareBoundUseDecisions {
    records: Box<[EndpointAwareBoundUseDecision]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea3eReadinessWitness {
    counts: [usize; 19],
    canonical_bytes: Box<[u8]>,
}

/// Sole provisional production publication for complete EA-3E authority.
///
/// It has no raw-parts constructor, `Clone`, `Default`, serialization boundary,
/// or downstream consumer. EA-4 remains deferred.
#[derive(Debug)]
pub(crate) struct Ea3eReadyOperationalProgram {
    propagation: EndpointPropagationTransaction,
    bound_declarations: ExplicitBoundDeclarationSet,
    bound_uses: ExplicitBoundUseSet,
    bound_use_decisions: EndpointAwareBoundUseDecisions,
    applicable_pending_obligations: ApplicablePendingObligations,
    inapplicable_uses: ProvenInapplicableExplicitUses,
    complete_matches: Box<[ExplicitBoundUseId]>,
    unused_declarations: Box<[ExplicitBoundDeclarationId]>,
    readiness: Ea3eReadinessWitness,
}

impl Ea3eReadyOperationalProgram {
    #[cfg(test)]
    fn counts(&self) -> (usize, usize, usize, usize, usize) {
        (
            self.bound_declarations.records.len(),
            self.bound_uses.records.len(),
            self.complete_matches.len(),
            self.applicable_pending_obligations.records.len(),
            self.inapplicable_uses.records.len(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ApplicabilityResource {
    ExplicitDeclarations,
    DeclarationCanonicalBytes,
    DeclarationLookupWork,
    ExplicitUses,
    UseCanonicalBytes,
    UseEnumerationWork,
    DeclarationUseRelationWork,
    ApplicabilityRecords,
    ApplicabilityProofValidationWork,
    ImmediateBoundComparisonWork,
    CandidateObligations,
    OpenProvenanceObligations,
    PendingCanonicalBytes,
    InapplicableUseRecords,
    UnusedDeclarationRecords,
    ReadinessReconstruction,
    AggregateWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ApplicabilityBudgets {
    limits: [usize; 17],
}

impl Default for ApplicabilityBudgets {
    fn default() -> Self {
        Self {
            limits: [
                65_536,
                32 * 1024 * 1024,
                1_048_576,
                262_144,
                64 * 1024 * 1024,
                2_097_152,
                2_097_152,
                262_144,
                2_097_152,
                1_048_576,
                262_144,
                262_144,
                64 * 1024 * 1024,
                262_144,
                65_536,
                2_097_152,
                128 * 1024 * 1024,
            ],
        }
    }
}

impl ApplicabilityBudgets {
    fn index(resource: ApplicabilityResource) -> usize {
        match resource {
            ApplicabilityResource::ExplicitDeclarations => 0,
            ApplicabilityResource::DeclarationCanonicalBytes => 1,
            ApplicabilityResource::DeclarationLookupWork => 2,
            ApplicabilityResource::ExplicitUses => 3,
            ApplicabilityResource::UseCanonicalBytes => 4,
            ApplicabilityResource::UseEnumerationWork => 5,
            ApplicabilityResource::DeclarationUseRelationWork => 6,
            ApplicabilityResource::ApplicabilityRecords => 7,
            ApplicabilityResource::ApplicabilityProofValidationWork => 8,
            ApplicabilityResource::ImmediateBoundComparisonWork => 9,
            ApplicabilityResource::CandidateObligations => 10,
            ApplicabilityResource::OpenProvenanceObligations => 11,
            ApplicabilityResource::PendingCanonicalBytes => 12,
            ApplicabilityResource::InapplicableUseRecords => 13,
            ApplicabilityResource::UnusedDeclarationRecords => 14,
            ApplicabilityResource::ReadinessReconstruction => 15,
            ApplicabilityResource::AggregateWork => 16,
        }
    }

    fn limit(self, resource: ApplicabilityResource) -> usize {
        self.limits[Self::index(resource)]
    }

    #[cfg(test)]
    fn with_limit(mut self, resource: ApplicabilityResource, limit: usize) -> Self {
        self.limits[Self::index(resource)] = limit;
        self
    }
}

#[derive(Clone, Debug)]
struct ApplicabilityMeter {
    budgets: ApplicabilityBudgets,
    usage: BTreeMap<ApplicabilityResource, usize>,
}

impl ApplicabilityMeter {
    fn new(budgets: ApplicabilityBudgets) -> Self {
        Self {
            budgets,
            usage: BTreeMap::new(),
        }
    }

    fn charge(
        &mut self,
        resource: ApplicabilityResource,
        amount: usize,
    ) -> Result<(), EndpointApplicabilityError> {
        let attempted = self
            .usage
            .get(&resource)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(EndpointApplicabilityError::BudgetArithmeticOverflow(
                resource,
            ))?;
        let budget = self.budgets.limit(resource);
        if attempted > budget {
            return Err(EndpointApplicabilityError::BudgetExceeded {
                resource,
                budget,
                attempted,
            });
        }
        if resource != ApplicabilityResource::AggregateWork {
            let aggregate = self
                .usage
                .get(&ApplicabilityResource::AggregateWork)
                .copied()
                .unwrap_or(0)
                .checked_add(amount)
                .ok_or(EndpointApplicabilityError::BudgetArithmeticOverflow(
                    ApplicabilityResource::AggregateWork,
                ))?;
            if aggregate > self.budgets.limit(ApplicabilityResource::AggregateWork) {
                return Err(EndpointApplicabilityError::BudgetExceeded {
                    resource: ApplicabilityResource::AggregateWork,
                    budget: self.budgets.limit(ApplicabilityResource::AggregateWork),
                    attempted: aggregate,
                });
            }
            self.usage
                .insert(ApplicabilityResource::AggregateWork, aggregate);
        }
        self.usage.insert(resource, attempted);
        Ok(())
    }

    fn aggregate(&self) -> usize {
        self.usage
            .get(&ApplicabilityResource::AggregateWork)
            .copied()
            .unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ApplicabilityFailureStage {
    RetainedBValidation,
    DeclarationInventory,
    DeclarationSealing,
    ActualUseInventory,
    UseSealing,
    DeclarationUseMatching,
    FirstApplicabilityDecision,
    FirstImmediateComparison,
    FirstCandidateObligation,
    FirstOpenProvenanceObligation,
    FirstInapplicableUse,
    PendingCanonicalization,
    ReadinessReconstruction,
    IndependentFinalValidation,
    FinalSealing,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum EndpointApplicabilityError {
    #[error("EA-3E-B construction failed: {0}")]
    Propagation(String),
    #[error("EA-3E-C retained source/bounds authority is inconsistent")]
    SourceAuthorityMismatch,
    #[error("EA-3E-C declaration inventory is incomplete or noncanonical")]
    DeclarationInventoryMismatch,
    #[error("EA-3E-C explicit-bound use inventory is incomplete or noncanonical")]
    UseInventoryMismatch,
    #[error("EA-3E-C explicit use does not resolve to exactly one declaration")]
    DeclarationUseMismatch,
    #[error("EA-3E-C explicit use references an invalid endpoint coordinate")]
    EndpointCoordinateMismatch,
    #[error("EA-3E-C explicit use references an invalid candidate")]
    CandidateMismatch,
    #[error("EA-3E-C explicit use references an invalid traversal callback")]
    TraversalMismatch,
    #[error("EA-3E-C applicable complete candidate exceeds its declared operational bound")]
    CompleteBoundMismatch,
    #[error("EA-3E-C inapplicability lacks the exact selected unreachable proof")]
    InapplicabilityProofMismatch,
    #[error("EA-3E-C pending obligation reconstruction is incomplete")]
    PendingObligationMismatch,
    #[error("EA-3E-C production semantics differ from retained EA-3D authority")]
    ProductionSemanticDrift,
    #[error("EA-3E-C readiness failed independent reconstruction")]
    ReadinessMismatch,
    #[error("EA-3E-C canonical identity arithmetic overflow")]
    CanonicalEncodingOverflow,
    #[error("EA-3E-C failure injected after {0:?}")]
    InjectedFailure(ApplicabilityFailureStage),
    #[error("EA-3E-C {resource:?} exceeded budget {budget} at charge {attempted}")]
    BudgetExceeded {
        resource: ApplicabilityResource,
        budget: usize,
        attempted: usize,
    },
    #[error("EA-3E-C {0:?} budget arithmetic overflow")]
    BudgetArithmeticOverflow(ApplicabilityResource),
}

#[derive(Debug, PartialEq, Eq)]
struct ReconstructedC {
    declarations: ExplicitBoundDeclarationSet,
    uses: ExplicitBoundUseSet,
    decisions: EndpointAwareBoundUseDecisions,
    pending: ApplicablePendingObligations,
    inapplicable: ProvenInapplicableExplicitUses,
    complete_matches: Box<[ExplicitBoundUseId]>,
    unused_declarations: Box<[ExplicitBoundDeclarationId]>,
}

pub(crate) fn resolve_ea3e(
    input: super::super::super::Ea3dReadyOperationalProgram,
) -> Result<Ea3eReadyOperationalProgram, EndpointApplicabilityError> {
    let propagation = EndpointPropagationTransaction::production(
        input,
        EndpointAnalysisBudgets::default(),
        PropagationBudgets::default(),
    )
    .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    finish(propagation, ApplicabilityBudgets::default(), None, true)
}

fn finish(
    propagation: EndpointPropagationTransaction,
    budgets: ApplicabilityBudgets,
    injected: Option<ApplicabilityFailureStage>,
    production: bool,
) -> Result<Ea3eReadyOperationalProgram, EndpointApplicabilityError> {
    if !production {
        return Err(EndpointApplicabilityError::SourceAuthorityMismatch);
    }
    propagation
        .validate_private(production)
        .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    fail_after(injected, ApplicabilityFailureStage::RetainedBValidation)?;
    let mut meter = ApplicabilityMeter::new(budgets);
    let authority = reconstruct_c(&propagation, &mut meter, injected, production)?;
    let readiness = reconstruct_readiness(&propagation, &authority, &mut meter, production)?;
    fail_after(injected, ApplicabilityFailureStage::ReadinessReconstruction)?;

    let mut independent_meter = ApplicabilityMeter::new(budgets);
    let independent = reconstruct_c(&propagation, &mut independent_meter, None, production)?;
    if authority != independent {
        return Err(EndpointApplicabilityError::ReadinessMismatch);
    }
    let independent_readiness = reconstruct_readiness(
        &propagation,
        &independent,
        &mut independent_meter,
        production,
    )?;
    if readiness != independent_readiness {
        return Err(EndpointApplicabilityError::ReadinessMismatch);
    }
    fail_after(
        injected,
        ApplicabilityFailureStage::IndependentFinalValidation,
    )?;

    let ready = Ea3eReadyOperationalProgram {
        propagation,
        bound_declarations: authority.declarations,
        bound_uses: authority.uses,
        bound_use_decisions: authority.decisions,
        applicable_pending_obligations: authority.pending,
        inapplicable_uses: authority.inapplicable,
        complete_matches: authority.complete_matches,
        unused_declarations: authority.unused_declarations,
        readiness,
    };
    fail_after(injected, ApplicabilityFailureStage::FinalSealing)?;
    Ok(ready)
}

#[cfg(test)]
#[derive(Debug)]
struct FixtureApplicabilityResult {
    propagation: EndpointPropagationTransaction,
    authority: ReconstructedC,
    readiness: Ea3eReadinessWitness,
}

#[cfg(test)]
fn finish_fixture(
    propagation: EndpointPropagationTransaction,
) -> Result<FixtureApplicabilityResult, EndpointApplicabilityError> {
    propagation
        .validate_private(false)
        .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
    let authority = reconstruct_c(&propagation, &mut meter, None, false)?;
    let readiness = reconstruct_readiness(&propagation, &authority, &mut meter, false)?;
    let mut independent_meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
    let independent = reconstruct_c(&propagation, &mut independent_meter, None, false)?;
    if authority != independent
        || readiness
            != reconstruct_readiness(&propagation, &independent, &mut independent_meter, false)?
    {
        return Err(EndpointApplicabilityError::ReadinessMismatch);
    }
    Ok(FixtureApplicabilityResult {
        propagation,
        authority,
        readiness,
    })
}

fn reconstruct_c(
    propagation: &EndpointPropagationTransaction,
    meter: &mut ApplicabilityMeter,
    injected: Option<ApplicabilityFailureStage>,
    production: bool,
) -> Result<ReconstructedC, EndpointApplicabilityError> {
    let declarations = reconstruct_declarations(propagation, meter)?;
    fail_after(injected, ApplicabilityFailureStage::DeclarationInventory)?;
    validate_declarations(propagation, &declarations, meter)?;
    fail_after(injected, ApplicabilityFailureStage::DeclarationSealing)?;
    let uses = reconstruct_uses(propagation, &declarations, meter)?;
    fail_after(injected, ApplicabilityFailureStage::ActualUseInventory)?;
    validate_uses(propagation, &declarations, &uses, meter)?;
    fail_after(injected, ApplicabilityFailureStage::UseSealing)?;
    fail_after(injected, ApplicabilityFailureStage::DeclarationUseMatching)?;
    let (decisions, pending, inapplicable, complete_matches) =
        derive_decisions(propagation, &declarations, &uses, meter, injected)?;
    if production {
        validate_pending_semantic_bijection(propagation, &pending, meter)?;
    }
    fail_after(injected, ApplicabilityFailureStage::PendingCanonicalization)?;
    let used = uses
        .records
        .iter()
        .map(|record| record.declaration)
        .collect::<BTreeSet<_>>();
    let unused_declarations = declarations
        .records
        .iter()
        .filter_map(|record| (!used.contains(&record.id)).then_some(record.id))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    meter.charge(
        ApplicabilityResource::UnusedDeclarationRecords,
        unused_declarations.len(),
    )?;
    Ok(ReconstructedC {
        declarations,
        uses,
        decisions,
        pending,
        inapplicable,
        complete_matches,
        unused_declarations,
    })
}

fn validate_reconstructed_c(
    propagation: &EndpointPropagationTransaction,
    stored: &ReconstructedC,
    budgets: ApplicabilityBudgets,
    production: bool,
) -> Result<(), EndpointApplicabilityError> {
    let mut meter = ApplicabilityMeter::new(budgets);
    if reconstruct_c(propagation, &mut meter, None, production)? != *stored {
        return Err(EndpointApplicabilityError::ReadinessMismatch);
    }
    Ok(())
}

fn retained_bounds(
    source: &super::super::super::Ea3dReadyOperationalProgram,
) -> &SealedTopologyBoundOperationalContracts {
    match &source.authority {
        super::super::super::Ea3dResolvedAuthority::PassThrough(ready) => ready.prepared.bounds(),
        super::super::super::Ea3dResolvedAuthority::ControlBearing(ready) => ready.control.bounds(),
    }
}

fn retained_materialized(
    source: &super::super::super::Ea3dReadyOperationalProgram,
) -> &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram {
    match &source.authority {
        super::super::super::Ea3dResolvedAuthority::PassThrough(ready) => ready.prepared.source(),
        super::super::super::Ea3dResolvedAuthority::ControlBearing(ready) => ready.control.source(),
    }
}

fn reconstruct_declarations(
    propagation: &EndpointPropagationTransaction,
    meter: &mut ApplicabilityMeter,
) -> Result<ExplicitBoundDeclarationSet, EndpointApplicabilityError> {
    let bounds = retained_bounds(&propagation.base.source);
    meter.charge(
        ApplicabilityResource::ExplicitDeclarations,
        bounds.records().len(),
    )?;
    let mut pending = Vec::with_capacity(bounds.records().len());
    for (local_bound, record) in bounds.records() {
        let mut bytes = Vec::new();
        put_c_bytes(&mut bytes, DECLARATION_DOMAIN)?;
        bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        put_c_bytes(
            &mut bytes,
            propagation.base.source_binding.identity.canonical_bytes(),
        )?;
        put_c_bytes(&mut bytes, bounds.canonical_bytes())?;
        bytes.extend_from_slice(&record.protocol().topology_ordinal().to_le_bytes());
        put_c_bytes(&mut bytes, record.protocol().canonical().canonical_bytes())?;
        put_c_bytes(&mut bytes, record.contract().canonical_bytes())?;
        put_c_bytes(&mut bytes, record.origin().canonical_bytes())?;
        put_c_bytes(&mut bytes, bounds.summary_schema_bytes())?;
        put_c_bytes(&mut bytes, bounds.claim_origin_schema_bytes())?;
        meter.charge(
            ApplicabilityResource::DeclarationCanonicalBytes,
            bytes.len(),
        )?;
        let bytes = bytes.into_boxed_slice();
        pending.push((
            local_bound,
            record,
            stable_fingerprint(DECLARATION_DOMAIN, &bytes),
            bytes,
        ));
    }
    pending.sort_by(|left, right| left.3.cmp(&right.3));
    if pending.windows(2).any(|pair| pair[0].3 == pair[1].3) {
        return Err(EndpointApplicabilityError::DeclarationInventoryMismatch);
    }
    let mut records = Vec::with_capacity(pending.len());
    let mut by_local_bound = BTreeMap::new();
    let mut by_local_protocol = BTreeMap::new();
    for (index, (local_bound, record, fingerprint, canonical_bytes)) in
        pending.into_iter().enumerate()
    {
        let id = ExplicitBoundDeclarationId(
            u32::try_from(index)
                .map_err(|_| EndpointApplicabilityError::CanonicalEncodingOverflow)?,
        );
        if by_local_bound.insert(local_bound.index(), id).is_some()
            || by_local_protocol
                .insert(record.protocol().local().index() as u32, id)
                .is_some()
        {
            return Err(EndpointApplicabilityError::DeclarationInventoryMismatch);
        }
        records.push(ExplicitBoundDeclaration {
            id,
            local_bound,
            protocol: record.protocol().clone(),
            contract: record.contract().summary().clone(),
            contract_bytes: record.contract().canonical_bytes().into(),
            claim_origin: record.origin().canonical_bytes().into(),
            canonical_bytes,
            fingerprint,
        });
    }
    Ok(ExplicitBoundDeclarationSet {
        records: records.into_boxed_slice(),
        by_local_bound,
        by_local_protocol,
        bounds_authority_bytes: bounds.canonical_bytes().into(),
    })
}

fn validate_declarations(
    propagation: &EndpointPropagationTransaction,
    stored: &ExplicitBoundDeclarationSet,
    meter: &mut ApplicabilityMeter,
) -> Result<(), EndpointApplicabilityError> {
    let bounds = retained_bounds(&propagation.base.source);
    if stored.bounds_authority_bytes.as_ref() != bounds.canonical_bytes()
        || stored.records.len() != bounds.records().len()
        || stored
            .records
            .windows(2)
            .any(|pair| pair[0].canonical_bytes >= pair[1].canonical_bytes)
    {
        return Err(EndpointApplicabilityError::DeclarationInventoryMismatch);
    }
    for record in stored.records.iter() {
        meter.charge(ApplicabilityResource::DeclarationLookupWork, 1)?;
        let original = bounds
            .record(record.local_bound)
            .ok_or(EndpointApplicabilityError::DeclarationInventoryMismatch)?;
        if original.protocol() != &record.protocol
            || original.contract().summary() != &record.contract
            || original.contract().canonical_bytes() != record.contract_bytes.as_ref()
            || original.origin().canonical_bytes() != record.claim_origin.as_ref()
            || stable_fingerprint(DECLARATION_DOMAIN, &record.canonical_bytes) != record.fingerprint
            || stored.by_local_bound.get(&record.local_bound.index()) != Some(&record.id)
            || stored
                .by_local_protocol
                .get(&(record.protocol.local().index() as u32))
                != Some(&record.id)
        {
            return Err(EndpointApplicabilityError::DeclarationInventoryMismatch);
        }
    }
    if reconstruct_declarations(propagation, meter)? != *stored {
        return Err(EndpointApplicabilityError::DeclarationInventoryMismatch);
    }
    Ok(())
}

fn reconstruct_uses(
    propagation: &EndpointPropagationTransaction,
    declarations: &ExplicitBoundDeclarationSet,
    meter: &mut ApplicabilityMeter,
) -> Result<ExplicitBoundUseSet, EndpointApplicabilityError> {
    let mut pending = Vec::new();
    let execution_authority = classify_invocation_execution_authority(propagation)?;
    for (relation, authority) in propagation
        .topology
        .invocations
        .iter()
        .zip(execution_authority.iter().copied())
    {
        meter.charge(ApplicabilityResource::UseEnumerationWork, 1)?;
        let (expression, _) = expression_anchor(propagation, relation.expression)?;
        let node = snapshot_expression(&propagation.base.source_binding.snapshot, expression)?;
        if authority == InvocationExecutionAuthority::DetachedCoverageOnly {
            continue;
        }
        match node {
            super::super::super::ResolvedOperationalExprNode::Invocation { invocation, target } => {
                match target {
                    super::super::super::ResolvedInvocationTarget::TopologyBound(bound) => {
                        let declaration = declaration_for_bound(declarations, *bound)?;
                        pending.push(build_use(
                            propagation,
                            declarations,
                            ExplicitBoundUseKind::OpenInvocation,
                            relation.invocation,
                            invocation.clone(),
                            declaration,
                            None,
                            None,
                            None,
                            meter,
                        )?);
                    }
                    super::super::super::ResolvedInvocationTarget::Definition(summary)
                        if invocation.dispatch_arm.is_some() =>
                    {
                        let candidate =
                            snapshot_summary(&propagation.base.source_binding.snapshot, *summary)?;
                        if let Some((protocol, traversal)) =
                            candidate_protocol(propagation, invocation, candidate.definition)?
                        {
                            if let Some(declaration) =
                                declaration_for_protocol(declarations, protocol.local())
                            {
                                pending.push(build_use(
                                    propagation,
                                    declarations,
                                    if traversal.is_some() {
                                        ExplicitBoundUseKind::ClosedTraversalCandidate
                                    } else {
                                        ExplicitBoundUseKind::ClosedInvocationCandidate
                                    },
                                    relation.invocation,
                                    invocation.clone(),
                                    declaration,
                                    Some(candidate.definition),
                                    Some(candidate.identity.clone()),
                                    traversal,
                                    meter,
                                )?);
                            }
                        }
                    }
                    _ => {}
                }
            }
            super::super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc,
                target_member,
                invocation,
            } if invocation.dispatch_arm.is_some() => {
                let candidate = recursive_candidate_summary(
                    &propagation.base.source_binding.snapshot,
                    *scc,
                    *target_member,
                )?;
                if let Some((protocol, traversal)) =
                    candidate_protocol(propagation, invocation, candidate.definition)?
                {
                    if let Some(declaration) =
                        declaration_for_protocol(declarations, protocol.local())
                    {
                        pending.push(build_use(
                            propagation,
                            declarations,
                            if traversal.is_some() {
                                ExplicitBoundUseKind::ClosedTraversalCandidate
                            } else {
                                ExplicitBoundUseKind::ClosedInvocationCandidate
                            },
                            relation.invocation,
                            invocation.clone(),
                            declaration,
                            Some(candidate.definition),
                            Some(candidate.identity.clone()),
                            traversal,
                            meter,
                        )?);
                    }
                }
            }
            _ => {}
        }
    }

    for manifest in propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
    {
        let CurrentControlManifest::Traversal(traversal) = manifest else {
            continue;
        };
        let CurrentTraversalDisposition::OpenExplicit { bound, .. } = &traversal.disposition else {
            continue;
        };
        meter.charge(ApplicabilityResource::UseEnumerationWork, 1)?;
        let declaration = declaration_for_bound(declarations, *bound)?;
        let coordinate = control_equation_coordinate(propagation, traversal.context.equation)?;
        pending.push(build_use(
            propagation,
            declarations,
            ExplicitBoundUseKind::OpenTraversal,
            coordinate,
            super::super::super::InvocationRegionIdentity {
                caller_definition: traversal.context.occurrence.owner_definition,
                call_occurrence_path: traversal.context.occurrence.structural_path.clone(),
                dispatch_arm: None,
            },
            declaration,
            None,
            None,
            Some(TraversalUseContext {
                equation: traversal.context.equation,
                callback_component_path: traversal.context.callback_component_path.clone(),
                manifest: traversal.clone(),
            }),
            meter,
        )?);
    }

    meter.charge(ApplicabilityResource::ExplicitUses, pending.len())?;
    pending.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if pending
        .windows(2)
        .any(|pair| pair[0].canonical_bytes == pair[1].canonical_bytes)
    {
        return Err(EndpointApplicabilityError::UseInventoryMismatch);
    }
    for (index, record) in pending.iter_mut().enumerate() {
        record.id = ExplicitBoundUseId(
            u32::try_from(index)
                .map_err(|_| EndpointApplicabilityError::CanonicalEncodingOverflow)?,
        );
    }
    Ok(ExplicitBoundUseSet {
        records: pending.into_boxed_slice(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InvocationExecutionAuthority {
    StructuralExecutable,
    DetachedExecutableFallback,
    DetachedCoverageOnly,
    ControlOwnedTraversal,
}

fn classify_invocation_execution_authority(
    propagation: &EndpointPropagationTransaction,
) -> Result<Box<[InvocationExecutionAuthority]>, EndpointApplicabilityError> {
    let mut structurally_reached_expressions = BTreeSet::new();
    for relation in propagation.topology.invocations.iter() {
        let (expression, access_path) = expression_anchor(propagation, relation.expression)?;
        if !is_detached_invocation_root(access_path)? {
            structurally_reached_expressions.insert(expression);
        }
    }

    let mut authority = Vec::with_capacity(propagation.topology.invocations.len());
    for relation in propagation.topology.invocations.iter() {
        let (expression, access_path) = expression_anchor(propagation, relation.expression)?;
        let node = snapshot_expression(&propagation.base.source_binding.snapshot, expression)?;
        authority.push(if relation_is_control_owned_traversal(propagation, node)? {
            InvocationExecutionAuthority::ControlOwnedTraversal
        } else if !is_detached_invocation_root(access_path)? {
            InvocationExecutionAuthority::StructuralExecutable
        } else if structurally_reached_expressions.contains(&expression) {
            InvocationExecutionAuthority::DetachedCoverageOnly
        } else {
            InvocationExecutionAuthority::DetachedExecutableFallback
        });
    }
    Ok(authority.into_boxed_slice())
}

fn is_detached_invocation_root(path: &[u8]) -> Result<bool, EndpointApplicabilityError> {
    let mut prefix = Vec::new();
    put_c_bytes(&mut prefix, EXPRESSION_ACCESS_DOMAIN)?;
    prefix.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    prefix.push(0x02);
    Ok(path.starts_with(&prefix))
}

fn relation_is_control_owned_traversal(
    propagation: &EndpointPropagationTransaction,
    node: &super::super::super::ResolvedOperationalExprNode,
) -> Result<bool, EndpointApplicabilityError> {
    let (invocation, candidate) = match node {
        super::super::super::ResolvedOperationalExprNode::Invocation {
            invocation,
            target: super::super::super::ResolvedInvocationTarget::Definition(summary),
        } => (
            invocation,
            snapshot_summary(&propagation.base.source_binding.snapshot, *summary)?.definition,
        ),
        super::super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
            scc,
            target_member,
            invocation,
        } => (
            invocation,
            recursive_candidate_summary(
                &propagation.base.source_binding.snapshot,
                *scc,
                *target_member,
            )?
            .definition,
        ),
        super::super::super::ResolvedOperationalExprNode::Invocation {
            invocation,
            target: super::super::super::ResolvedInvocationTarget::UnknownOpenProtocol(_),
        } => return Ok(maximal_control_owns_invocation(propagation, invocation)),
        _ => return Ok(false),
    };
    Ok(matching_traversal(propagation, invocation, candidate)?.is_some())
}

fn maximal_control_owns_invocation(
    propagation: &EndpointPropagationTransaction,
    invocation: &InvocationRegionIdentity,
) -> bool {
    propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
        .any(|manifest| {
            matches!(manifest, CurrentControlManifest::Traversal(traversal)
                if traversal.disposition == CurrentTraversalDisposition::MaximalUnknown
                    && traversal.context.occurrence.owner_definition
                        == invocation.caller_definition
                    && traversal.context.occurrence.structural_path
                        == invocation.call_occurrence_path)
        })
}

#[allow(clippy::too_many_arguments)]
fn build_use(
    propagation: &EndpointPropagationTransaction,
    declarations: &ExplicitBoundDeclarationSet,
    kind: ExplicitBoundUseKind,
    coordinate: PropagatedCoordinateId,
    invocation: super::super::super::InvocationRegionIdentity,
    declaration_id: ExplicitBoundDeclarationId,
    candidate_definition: Option<DefId>,
    candidate_identity: Option<crate::pcg::callable_topology::CanonicalDefinitionIdentity>,
    traversal: Option<TraversalUseContext>,
    meter: &mut ApplicabilityMeter,
) -> Result<ExplicitBoundUse, EndpointApplicabilityError> {
    let declaration = declaration_record(declarations, declaration_id)?;
    let stable_coordinate = propagation
        .topology
        .coordinates
        .get(coordinate.index())
        .ok_or(EndpointApplicabilityError::EndpointCoordinateMismatch)?
        .stable
        .clone();
    let candidate_summary = candidate_definition
        .map(|definition| {
            propagation
                .base
                .source_binding
                .snapshot
                .definition_summaries
                .iter()
                .find(|(_, summary)| summary.definition == definition)
                .map(|(id, _)| *id)
                .ok_or(EndpointApplicabilityError::CandidateMismatch)
        })
        .transpose()?;
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, USE_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    bytes.push(kind.tag());
    put_c_bytes(
        &mut bytes,
        propagation.base.source_binding.identity.canonical_bytes(),
    )?;
    put_c_bytes(&mut bytes, stable_coordinate.canonical_bytes())?;
    put_c_bytes(&mut bytes, &declaration.canonical_bytes)?;
    put_c_bytes(
        &mut bytes,
        declaration.protocol.canonical().canonical_bytes(),
    )?;
    bytes.extend_from_slice(&declaration.protocol.topology_ordinal().to_le_bytes());
    encode_invocation(
        &mut bytes,
        &propagation.base.source_binding.snapshot,
        &invocation,
    )?;
    if let Some(candidate) = candidate_identity.as_ref() {
        bytes.push(0x01);
        put_c_bytes(&mut bytes, candidate.canonical_bytes())?;
    } else {
        bytes.push(0x00);
    }
    if let Some(context) = traversal.as_ref() {
        bytes.push(0x01);
        put_u16_slice(&mut bytes, &context.callback_component_path)?;
        let control_coordinate = control_equation_coordinate(propagation, context.equation)?;
        put_c_bytes(
            &mut bytes,
            propagation.topology.coordinates[control_coordinate.index()]
                .stable
                .canonical_bytes(),
        )?;
    } else {
        bytes.push(0x00);
    }
    meter.charge(ApplicabilityResource::UseCanonicalBytes, bytes.len())?;
    let canonical_bytes = bytes.into_boxed_slice();
    Ok(ExplicitBoundUse {
        id: ExplicitBoundUseId(u32::MAX),
        kind,
        coordinate,
        stable_coordinate,
        invocation,
        protocol: declaration.protocol.clone(),
        declaration: declaration_id,
        candidate_definition,
        candidate_identity,
        candidate_summary,
        traversal,
        fingerprint: stable_fingerprint(USE_DOMAIN, &canonical_bytes),
        canonical_bytes,
    })
}

fn validate_uses(
    propagation: &EndpointPropagationTransaction,
    declarations: &ExplicitBoundDeclarationSet,
    uses: &ExplicitBoundUseSet,
    meter: &mut ApplicabilityMeter,
) -> Result<(), EndpointApplicabilityError> {
    if uses
        .records
        .windows(2)
        .any(|pair| pair[0].canonical_bytes >= pair[1].canonical_bytes)
    {
        return Err(EndpointApplicabilityError::UseInventoryMismatch);
    }
    for (index, record) in uses.records.iter().enumerate() {
        meter.charge(ApplicabilityResource::DeclarationUseRelationWork, 1)?;
        if record.id.0 as usize != index
            || declaration_record(declarations, record.declaration)?.protocol != record.protocol
            || propagation
                .topology
                .coordinates
                .get(record.coordinate.index())
                .is_none_or(|coordinate| coordinate.stable != record.stable_coordinate)
            || stable_fingerprint(USE_DOMAIN, &record.canonical_bytes) != record.fingerprint
        {
            return Err(EndpointApplicabilityError::DeclarationUseMismatch);
        }
    }
    if reconstruct_uses(propagation, declarations, meter)? != *uses {
        return Err(EndpointApplicabilityError::UseInventoryMismatch);
    }
    Ok(())
}

fn derive_decisions(
    propagation: &EndpointPropagationTransaction,
    declarations: &ExplicitBoundDeclarationSet,
    uses: &ExplicitBoundUseSet,
    meter: &mut ApplicabilityMeter,
    injected: Option<ApplicabilityFailureStage>,
) -> Result<
    (
        EndpointAwareBoundUseDecisions,
        ApplicablePendingObligations,
        ProvenInapplicableExplicitUses,
        Box<[ExplicitBoundUseId]>,
    ),
    EndpointApplicabilityError,
> {
    let mut decisions = Vec::with_capacity(uses.records.len());
    let mut pending = Vec::new();
    let mut inapplicable = Vec::new();
    let mut complete = Vec::new();
    for (ordinal, use_record) in uses.records.iter().enumerate() {
        meter.charge(ApplicabilityResource::ApplicabilityRecords, 1)?;
        let fact = propagation
            .facts
            .records
            .get(use_record.coordinate.index())
            .ok_or(EndpointApplicabilityError::EndpointCoordinateMismatch)?;
        if let PropagatedReachability::ProvenUnreachable(conclusion) = &fact.reachability {
            meter.charge(ApplicabilityResource::ApplicabilityProofValidationWork, 1)?;
            let selected = propagation
                .proofs
                .iter()
                .find(|proof| &proof.conclusion == conclusion)
                .ok_or(EndpointApplicabilityError::InapplicabilityProofMismatch)?;
            let proof_bytes = proof_authority_bytes(std::slice::from_ref(selected))
                .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
            inapplicable.push(ProvenInapplicableExplicitUse {
                use_id: use_record.id,
                conclusion: conclusion.clone(),
                proof_bytes,
                coordinate: use_record.stable_coordinate.clone(),
            });
            decisions.push(EndpointAwareBoundUseDecision::ProvenInapplicable {
                use_id: use_record.id,
            });
            meter.charge(ApplicabilityResource::InapplicableUseRecords, 1)?;
            if inapplicable.len() == 1 {
                fail_after(injected, ApplicabilityFailureStage::FirstInapplicableUse)?;
            }
        } else if matches!(
            use_record.kind,
            ExplicitBoundUseKind::OpenInvocation | ExplicitBoundUseKind::OpenTraversal
        ) {
            let declaration = declaration_record(declarations, use_record.declaration)?;
            let core = PendingObligationSemanticCore::OpenProtocolProvenance {
                originating_invocation: use_record.invocation.clone(),
                traversal: use_record
                    .traversal
                    .as_ref()
                    .map(|context| traversal_obligation_context(context, None, None)),
                protocol: use_record.protocol.clone(),
                explicit_bound: declaration.local_bound,
                claim_origin: declaration.claim_origin.clone(),
            };
            pending.push(pending_record(propagation, use_record.id, core, meter)?);
            decisions.push(EndpointAwareBoundUseDecision::ApplicableOpenProtocol {
                use_id: use_record.id,
            });
            meter.charge(ApplicabilityResource::OpenProvenanceObligations, 1)?;
            if pending
                .iter()
                .filter(|record| {
                    matches!(
                        record.core,
                        PendingObligationSemanticCore::OpenProtocolProvenance { .. }
                    )
                })
                .count()
                == 1
            {
                fail_after(
                    injected,
                    ApplicabilityFailureStage::FirstOpenProvenanceObligation,
                )?;
            }
        } else {
            let definition = use_record
                .candidate_definition
                .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
            let identity = use_record
                .candidate_identity
                .clone()
                .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
            let refined = propagation
                .refined
                .definitions
                .iter()
                .find(|record| record.definition == definition)
                .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
            let declaration = declaration_record(declarations, use_record.declaration)?;
            match &refined.completeness {
                super::super::super::OperationalProjectionCompleteness::ExactAcyclic => {
                    meter.charge(ApplicabilityResource::ImmediateBoundComparisonWork, 1)?;
                    OperationalBoundProfileV1::ExactOrMaximalUnknown
                        .accepts(&declaration.contract, &refined.operational)
                        .map_err(|_| EndpointApplicabilityError::CompleteBoundMismatch)?;
                    decisions.push(
                        EndpointAwareBoundUseDecision::ApplicableCompleteMatched {
                            use_id: use_record.id,
                        },
                    );
                    complete.push(use_record.id);
                    if complete.len() == 1 {
                        fail_after(
                            injected,
                            ApplicabilityFailureStage::FirstImmediateComparison,
                        )?;
                    }
                }
                super::super::super::OperationalProjectionCompleteness::RecursiveEquationBacked {
                    required_entries,
                    required_control_equations,
                    ..
                } => {
                    let mut controls = required_control_equations.to_vec();
                    if let Some(context) = use_record.traversal.as_ref() {
                        controls.push(context.equation);
                    }
                    controls.sort();
                    controls.dedup();
                    let core = PendingObligationSemanticCore::KnownCandidateConformance {
                        originating_invocation: use_record.invocation.clone(),
                        traversal: use_record.traversal.as_ref().map(|context| {
                            traversal_obligation_context(
                                context,
                                use_record.invocation.dispatch_arm,
                                Some(definition),
                            )
                        }),
                        candidate_definition: definition,
                        candidate: identity,
                        current_summary: refined.operational.clone(),
                        required_equation_entries: required_entries.clone(),
                        required_control_equations: controls.into_boxed_slice(),
                        explicit_bound: declaration.local_bound,
                    };
                    pending.push(pending_record(propagation, use_record.id, core, meter)?);
                    decisions.push(
                        EndpointAwareBoundUseDecision::ApplicableEquationDependent {
                            use_id: use_record.id,
                        },
                    );
                    meter.charge(ApplicabilityResource::CandidateObligations, 1)?;
                    if pending
                        .iter()
                        .filter(|record| {
                            matches!(
                                record.core,
                                PendingObligationSemanticCore::KnownCandidateConformance { .. }
                            )
                        })
                        .count()
                        == 1
                    {
                        fail_after(
                            injected,
                            ApplicabilityFailureStage::FirstCandidateObligation,
                        )?;
                    }
                }
                super::super::super::OperationalProjectionCompleteness::ConservativeUnknown => {
                    let controls: Box<[ResolvedControlEquationId]> = use_record
                        .traversal
                        .as_ref()
                        .map(|context| vec![context.equation].into_boxed_slice())
                        .unwrap_or_else(|| Box::new([]));
                    let core = PendingObligationSemanticCore::KnownCandidateConformance {
                        originating_invocation: use_record.invocation.clone(),
                        traversal: use_record.traversal.as_ref().map(|context| {
                            traversal_obligation_context(
                                context,
                                use_record.invocation.dispatch_arm,
                                Some(definition),
                            )
                        }),
                        candidate_definition: definition,
                        candidate: identity,
                        current_summary: refined.operational.clone(),
                        required_equation_entries: Box::new([]),
                        required_control_equations: controls,
                        explicit_bound: declaration.local_bound,
                    };
                    pending.push(pending_record(propagation, use_record.id, core, meter)?);
                    decisions.push(
                        EndpointAwareBoundUseDecision::ApplicableEquationDependent {
                            use_id: use_record.id,
                        },
                    );
                    meter.charge(ApplicabilityResource::CandidateObligations, 1)?;
                }
            }
        }
        if ordinal == 0 {
            fail_after(
                injected,
                ApplicabilityFailureStage::FirstApplicabilityDecision,
            )?;
        }
    }
    pending.sort_by(|left, right| left.canonical_core_bytes.cmp(&right.canonical_core_bytes));
    if pending
        .windows(2)
        .any(|pair| pair[0].canonical_core_bytes == pair[1].canonical_core_bytes)
    {
        return Err(EndpointApplicabilityError::PendingObligationMismatch);
    }
    Ok((
        EndpointAwareBoundUseDecisions {
            records: decisions.into_boxed_slice(),
        },
        ApplicablePendingObligations {
            records: pending.into_boxed_slice(),
        },
        ProvenInapplicableExplicitUses {
            records: inapplicable.into_boxed_slice(),
        },
        complete.into_boxed_slice(),
    ))
}

fn pending_record(
    propagation: &EndpointPropagationTransaction,
    use_id: ExplicitBoundUseId,
    core: PendingObligationSemanticCore,
    meter: &mut ApplicabilityMeter,
) -> Result<ApplicablePendingObligation, EndpointApplicabilityError> {
    let canonical_core_bytes = encode_pending_core(propagation, &core)?;
    meter.charge(
        ApplicabilityResource::PendingCanonicalBytes,
        canonical_core_bytes.len(),
    )?;
    Ok(ApplicablePendingObligation {
        use_id,
        core,
        canonical_core_bytes,
    })
}

fn validate_pending_semantic_bijection(
    propagation: &EndpointPropagationTransaction,
    pending: &ApplicablePendingObligations,
    meter: &mut ApplicabilityMeter,
) -> Result<(), EndpointApplicabilityError> {
    let mut old = Vec::new();
    for obligation in propagation
        .base
        .source
        .resolved()
        .pending_operational_bound_obligations()
    {
        meter.charge(ApplicabilityResource::DeclarationUseRelationWork, 1)?;
        let core = match obligation {
            super::super::super::PendingOperationalBoundObligation::KnownCandidateConformance {
                candidate_definition,
                candidate,
                candidate_summary,
                explicit_bound,
                required_equation_entries,
                required_control_equations,
                originating_invocation,
                traversal,
            } => PendingObligationSemanticCore::KnownCandidateConformance {
                originating_invocation: originating_invocation.clone(),
                traversal: traversal.clone(),
                candidate_definition: *candidate_definition,
                candidate: candidate.clone(),
                current_summary: snapshot_summary(
                    &propagation.base.source_binding.snapshot,
                    *candidate_summary,
                )?
                .operational
                .clone(),
                required_equation_entries: required_equation_entries.clone(),
                required_control_equations: required_control_equations.clone(),
                explicit_bound: *explicit_bound,
            },
            super::super::super::PendingOperationalBoundObligation::OpenProtocolProvenance {
                protocol,
                explicit_bound,
                claim_origin,
                originating_invocation,
                traversal,
            } => PendingObligationSemanticCore::OpenProtocolProvenance {
                originating_invocation: originating_invocation.clone(),
                traversal: traversal.clone(),
                protocol: protocol.clone(),
                explicit_bound: *explicit_bound,
                claim_origin: claim_origin.clone(),
            },
        };
        old.push(encode_pending_core(propagation, &core)?);
    }
    old.sort();
    let fresh = pending
        .records
        .iter()
        .map(|record| record.canonical_core_bytes.clone())
        .collect::<Vec<_>>();
    if old != fresh {
        return Err(EndpointApplicabilityError::ProductionSemanticDrift);
    }
    Ok(())
}

fn reconstruct_readiness(
    propagation: &EndpointPropagationTransaction,
    authority: &ReconstructedC,
    meter: &mut ApplicabilityMeter,
    production: bool,
) -> Result<Ea3eReadinessWitness, EndpointApplicabilityError> {
    meter.charge(ApplicabilityResource::ReadinessReconstruction, 19)?;
    let candidate_count = authority
        .pending
        .records
        .iter()
        .filter(|record| {
            matches!(
                record.core,
                PendingObligationSemanticCore::KnownCandidateConformance { .. }
            )
        })
        .count();
    let open_count = authority.pending.records.len() - candidate_count;
    let counts = [
        propagation.base.source.definition_summary_count(),
        propagation.base.source.control_equation_count(),
        propagation.witnesses.len(),
        propagation.facts.records.len(),
        propagation.support.edges.len(),
        propagation.proofs.len(),
        propagation.facts.records.len(),
        propagation.facts.records.len(),
        propagation.outcomes.records.len(),
        propagation.refined.definitions.len(),
        propagation.refined.definitions.len(),
        authority.declarations.records.len(),
        authority.uses.records.len(),
        authority.complete_matches.len(),
        candidate_count,
        open_count,
        authority.inapplicable.records.len(),
        authority.unused_declarations.len(),
        meter.aggregate(),
    ];
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, READINESS_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    for count in counts {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| EndpointApplicabilityError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    if production
        && (propagation.witnesses.len() != 0
            || !propagation.support.edges.is_empty()
            || !propagation.proofs.is_empty()
            || propagation.pruned_observations != 0
            || !authority.inapplicable.records.is_empty())
    {
        return Err(EndpointApplicabilityError::ProductionSemanticDrift);
    }
    Ok(Ea3eReadinessWitness {
        counts,
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn candidate_protocol(
    propagation: &EndpointPropagationTransaction,
    invocation: &super::super::super::InvocationRegionIdentity,
    candidate: DefId,
) -> Result<
    Option<(TopologyBoundProtocolRef, Option<TraversalUseContext>)>,
    EndpointApplicabilityError,
> {
    if let Some(traversal) = matching_traversal(propagation, invocation, candidate)? {
        return Ok(Some((
            traversal.manifest.context.protocol.clone(),
            Some(traversal),
        )));
    }
    let topology = retained_materialized(&propagation.base.source).callable_topology();
    let arm = invocation
        .dispatch_arm
        .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
    let mut found = None;
    for site in topology.call_sites().values() {
        if site.owner_definition != invocation.caller_definition
            || !topology
                .structural_occurrences()
                .at(site.owner_definition, site.node)
                .is_some_and(|paths| {
                    paths
                        .iter()
                        .any(|path| path.as_ref() == invocation.call_occurrence_path.as_ref())
                })
        {
            continue;
        }
        if let CallableEdge::Indirect {
            protocol,
            closed_candidates: Some(candidates),
        } = &site.edge
            && candidates.get(arm as usize) == Some(&candidate)
        {
            let declaration = retained_bounds(&propagation.base.source)
                .records()
                .find(|(_, record)| record.protocol().local() == *protocol)
                .map(|(_, record)| record.protocol().clone());
            if let Some(protocol) = declaration
                && found.replace(protocol).is_some()
            {
                return Err(EndpointApplicabilityError::CandidateMismatch);
            }
        }
    }
    Ok(found.map(|protocol| (protocol, None)))
}

fn matching_traversal(
    propagation: &EndpointPropagationTransaction,
    invocation: &super::super::super::InvocationRegionIdentity,
    candidate: DefId,
) -> Result<Option<TraversalUseContext>, EndpointApplicabilityError> {
    let Some(arm) = invocation.dispatch_arm else {
        return Ok(None);
    };
    let mut found = None;
    for manifest in propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
    {
        let CurrentControlManifest::Traversal(traversal) = manifest else {
            continue;
        };
        if traversal.context.occurrence.owner_definition != invocation.caller_definition
            || traversal.context.occurrence.structural_path != invocation.call_occurrence_path
        {
            continue;
        }
        if let CurrentTraversalDisposition::Closed(arms) = &traversal.disposition
            && arms.get(arm as usize).is_some_and(|entry| {
                entry.ordinal == arm && entry.candidate_definition == candidate
            })
        {
            let context = TraversalUseContext {
                equation: traversal.context.equation,
                callback_component_path: traversal.context.callback_component_path.clone(),
                manifest: traversal.clone(),
            };
            if found.replace(context).is_some() {
                return Err(EndpointApplicabilityError::TraversalMismatch);
            }
        }
    }
    Ok(found)
}

fn traversal_obligation_context(
    context: &TraversalUseContext,
    candidate_arm: Option<u32>,
    candidate_definition: Option<DefId>,
) -> super::super::super::TraversalOperationalObligationContext {
    super::super::super::TraversalOperationalObligationContext {
        occurrence: context.manifest.context.occurrence.clone(),
        callback_component_path: context.callback_component_path.clone(),
        candidate_arm,
        candidate_definition,
        control_kind: context.manifest.context.kind,
        control_equation: context.equation,
        callback_binding: context.manifest.context.binding,
    }
}

fn declaration_for_bound(
    declarations: &ExplicitBoundDeclarationSet,
    bound: TopologyBoundOperationalBoundId,
) -> Result<ExplicitBoundDeclarationId, EndpointApplicabilityError> {
    declarations
        .by_local_bound
        .get(&bound.index())
        .copied()
        .ok_or(EndpointApplicabilityError::DeclarationUseMismatch)
}

fn declaration_for_protocol(
    declarations: &ExplicitBoundDeclarationSet,
    protocol: CallableEntrySignatureId,
) -> Option<ExplicitBoundDeclarationId> {
    declarations
        .by_local_protocol
        .get(&(protocol.index() as u32))
        .copied()
}

fn declaration_record(
    declarations: &ExplicitBoundDeclarationSet,
    id: ExplicitBoundDeclarationId,
) -> Result<&ExplicitBoundDeclaration, EndpointApplicabilityError> {
    declarations
        .records
        .get(id.0 as usize)
        .ok_or(EndpointApplicabilityError::DeclarationUseMismatch)
}

fn expression_anchor(
    propagation: &EndpointPropagationTransaction,
    coordinate: PropagatedCoordinateId,
) -> Result<(super::super::super::ResolvedOperationalExprId, &[u8]), EndpointApplicabilityError> {
    match &propagation
        .topology
        .coordinates
        .get(coordinate.index())
        .ok_or(EndpointApplicabilityError::EndpointCoordinateMismatch)?
        .local
    {
        PropagatedLocalAnchor::Expression {
            expression,
            access_path,
        } => Ok((*expression, access_path)),
        _ => Err(EndpointApplicabilityError::EndpointCoordinateMismatch),
    }
}

fn snapshot_expression(
    snapshot: &Ea3dSemanticSnapshot,
    id: super::super::super::ResolvedOperationalExprId,
) -> Result<&super::super::super::ResolvedOperationalExprNode, EndpointApplicabilityError> {
    snapshot
        .resolved_expressions
        .iter()
        .find(|(candidate, _)| *candidate == id)
        .map(|(_, node)| node)
        .ok_or(EndpointApplicabilityError::SourceAuthorityMismatch)
}

fn snapshot_summary(
    snapshot: &Ea3dSemanticSnapshot,
    id: super::super::super::DefinitionOperationalSummaryId,
) -> Result<&super::super::super::DefinitionOperationalSummary, EndpointApplicabilityError> {
    snapshot
        .definition_summaries
        .iter()
        .find(|(candidate, _)| *candidate == id)
        .map(|(_, summary)| summary)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)
}

fn recursive_candidate_summary(
    snapshot: &Ea3dSemanticSnapshot,
    scc: crate::compiler::effect_scc::OperationalSccId,
    member: u32,
) -> Result<&super::super::super::DefinitionOperationalSummary, EndpointApplicabilityError> {
    let set_id = snapshot
        .equation_sets_by_scc
        .iter()
        .find(|(candidate, _)| *candidate == scc)
        .and_then(|(_, id)| *id)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
    let member_identity = snapshot
        .equation_sets
        .iter()
        .find(|(id, _)| *id == set_id)
        .and_then(|(_, set)| set.members.get(member as usize))
        .map(|member| &member.definition)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
    snapshot
        .definition_summaries
        .iter()
        .map(|(_, summary)| summary)
        .find(|summary| &summary.identity == member_identity)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)
}

fn control_equation_coordinate(
    propagation: &EndpointPropagationTransaction,
    equation: ResolvedControlEquationId,
) -> Result<PropagatedCoordinateId, EndpointApplicabilityError> {
    propagation
        .topology
        .coordinates
        .iter()
        .enumerate()
        .find_map(|(index, coordinate)| {
            matches!(&coordinate.local, PropagatedLocalAnchor::ControlEquation(value) if *value == equation)
                .then(|| PropagatedCoordinateId::new(index).ok())
                .flatten()
        })
        .ok_or(EndpointApplicabilityError::EndpointCoordinateMismatch)
}

fn encode_pending_core(
    propagation: &EndpointPropagationTransaction,
    core: &PendingObligationSemanticCore,
) -> Result<Box<[u8]>, EndpointApplicabilityError> {
    let mut bytes = Vec::new();
    put_c_bytes(&mut bytes, PENDING_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_c_bytes(
        &mut bytes,
        propagation.base.source_binding.identity.canonical_bytes(),
    )?;
    match core {
        PendingObligationSemanticCore::KnownCandidateConformance {
            originating_invocation,
            traversal,
            candidate_definition: _,
            candidate,
            current_summary,
            required_equation_entries,
            required_control_equations,
            explicit_bound,
        } => {
            bytes.push(0x01);
            encode_invocation(
                &mut bytes,
                &propagation.base.source_binding.snapshot,
                originating_invocation,
            )?;
            put_optional_traversal(&mut bytes, propagation, traversal.as_ref())?;
            put_c_bytes(&mut bytes, candidate.canonical_bytes())?;
            put_operational_summary(&mut bytes, current_summary)?;
            put_c_len(&mut bytes, required_equation_entries.len())?;
            for entry in required_equation_entries.iter() {
                encode_equation_entry(
                    &mut bytes,
                    &propagation.base.source_binding.snapshot,
                    *entry,
                )?;
            }
            put_c_len(&mut bytes, required_control_equations.len())?;
            for equation in required_control_equations.iter().copied() {
                let coordinate = control_equation_coordinate(propagation, equation)?;
                put_c_bytes(
                    &mut bytes,
                    propagation.topology.coordinates[coordinate.index()]
                        .stable
                        .canonical_bytes(),
                )?;
            }
            put_declaration_coordinate(
                &mut bytes,
                retained_bounds(&propagation.base.source),
                *explicit_bound,
            )?;
        }
        PendingObligationSemanticCore::OpenProtocolProvenance {
            originating_invocation,
            traversal,
            protocol,
            explicit_bound,
            claim_origin,
        } => {
            bytes.push(0x02);
            encode_invocation(
                &mut bytes,
                &propagation.base.source_binding.snapshot,
                originating_invocation,
            )?;
            put_optional_traversal(&mut bytes, propagation, traversal.as_ref())?;
            put_c_bytes(&mut bytes, protocol.canonical().canonical_bytes())?;
            bytes.extend_from_slice(&protocol.topology_ordinal().to_le_bytes());
            put_declaration_coordinate(
                &mut bytes,
                retained_bounds(&propagation.base.source),
                *explicit_bound,
            )?;
            put_c_bytes(&mut bytes, claim_origin)?;
        }
    }
    Ok(bytes.into_boxed_slice())
}

fn encode_invocation(
    bytes: &mut Vec<u8>,
    snapshot: &Ea3dSemanticSnapshot,
    invocation: &super::super::super::InvocationRegionIdentity,
) -> Result<(), EndpointApplicabilityError> {
    let caller = snapshot
        .definition_summaries
        .iter()
        .map(|(_, summary)| summary)
        .find(|summary| summary.definition == invocation.caller_definition)
        .ok_or(EndpointApplicabilityError::SourceAuthorityMismatch)?;
    put_c_bytes(bytes, caller.identity.canonical_bytes())?;
    put_u16_slice(bytes, &invocation.call_occurrence_path)?;
    match invocation.dispatch_arm {
        Some(arm) => {
            bytes.push(1);
            bytes.extend_from_slice(&arm.to_le_bytes());
        }
        None => bytes.push(0),
    }
    Ok(())
}

fn put_optional_traversal(
    bytes: &mut Vec<u8>,
    propagation: &EndpointPropagationTransaction,
    traversal: Option<&super::super::super::TraversalOperationalObligationContext>,
) -> Result<(), EndpointApplicabilityError> {
    let Some(traversal) = traversal else {
        bytes.push(0);
        return Ok(());
    };
    bytes.push(1);
    let definitions = stable_definition_identities(&propagation.base.source_binding.snapshot)
        .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    encode_occurrence_coordinate(bytes, &traversal.occurrence, &definitions)
        .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    put_u16_slice(bytes, &traversal.callback_component_path)?;
    match traversal.candidate_arm {
        Some(arm) => {
            bytes.push(1);
            bytes.extend_from_slice(&arm.to_le_bytes());
        }
        None => bytes.push(0),
    }
    if let Some(definition) = traversal.candidate_definition {
        bytes.push(1);
        let identity = propagation
            .base
            .source_binding
            .snapshot
            .definition_summaries
            .iter()
            .map(|(_, summary)| summary)
            .find(|summary| summary.definition == definition)
            .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
        put_c_bytes(bytes, identity.identity.canonical_bytes())?;
    } else {
        bytes.push(0);
    }
    let coordinate = control_equation_coordinate(propagation, traversal.control_equation)?;
    put_c_bytes(
        bytes,
        propagation.topology.coordinates[coordinate.index()]
            .stable
            .canonical_bytes(),
    )?;
    Ok(())
}

fn put_declaration_coordinate(
    bytes: &mut Vec<u8>,
    bounds: &SealedTopologyBoundOperationalContracts,
    id: TopologyBoundOperationalBoundId,
) -> Result<(), EndpointApplicabilityError> {
    let record = bounds
        .record(id)
        .ok_or(EndpointApplicabilityError::DeclarationUseMismatch)?;
    bytes.extend_from_slice(&record.protocol().topology_ordinal().to_le_bytes());
    put_c_bytes(bytes, record.protocol().canonical().canonical_bytes())?;
    put_c_bytes(bytes, record.contract().canonical_bytes())?;
    put_c_bytes(bytes, record.origin().canonical_bytes())?;
    Ok(())
}

fn encode_equation_entry(
    bytes: &mut Vec<u8>,
    snapshot: &Ea3dSemanticSnapshot,
    entry: super::super::super::OperationalEquationEntry,
) -> Result<(), EndpointApplicabilityError> {
    let set = snapshot
        .equation_sets
        .iter()
        .find(|(id, _)| *id == entry.equation_set)
        .map(|(_, set)| set)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
    let scc = snapshot
        .scc_records
        .iter()
        .find(|(id, _)| *id == set.scc)
        .map(|(_, record)| record)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
    put_c_bytes(bytes, &scc.canonical_bytes)?;
    let member = set
        .members
        .get(entry.entry_member as usize)
        .ok_or(EndpointApplicabilityError::CandidateMismatch)?;
    put_c_bytes(bytes, member.definition.canonical_bytes())?;
    Ok(())
}

fn put_operational_summary(
    bytes: &mut Vec<u8>,
    summary: &OperationalSummary,
) -> Result<(), EndpointApplicabilityError> {
    put_effect(bytes, &summary.effects)?;
    bytes.push(match summary.failure.totality {
        crate::compiler::effect_audit::Totality::ProvenTotal => 0x01,
        crate::compiler::effect_audit::Totality::StatusPartial => 0x02,
        crate::compiler::effect_audit::Totality::GeneralRecursive => 0x03,
        crate::compiler::effect_audit::Totality::Unknown => 0x04,
    });
    put_failure(bytes, &summary.failure.ordered_failures)?;
    put_resource(bytes, &summary.resources)?;
    Ok(())
}

fn put_effect(
    bytes: &mut Vec<u8>,
    root: &SemanticEffectExpr,
) -> Result<(), EndpointApplicabilityError> {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match node {
            SemanticEffectExpr::Empty => bytes.push(0x01),
            SemanticEffectExpr::Event(event) => {
                bytes.push(0x02);
                bytes.push(match event {
                    crate::compiler::effect_audit::SemanticEffectIdentity::StandardOutputWrite => 1,
                    crate::compiler::effect_audit::SemanticEffectIdentity::StandardErrorWrite => 2,
                    crate::compiler::effect_audit::SemanticEffectIdentity::ExternalInputRead => 3,
                    crate::compiler::effect_audit::SemanticEffectIdentity::ExternalStateMutation => 4,
                });
            }
            SemanticEffectExpr::Seq(children) | SemanticEffectExpr::Choice(children) => {
                bytes.push(if matches!(node, SemanticEffectExpr::Seq(_)) {
                    0x03
                } else {
                    0x04
                });
                put_c_len(bytes, children.len())?;
                stack.extend(children.iter().rev());
            }
            SemanticEffectExpr::Repeat(child) => {
                bytes.push(0x05);
                stack.push(child);
            }
            SemanticEffectExpr::RecursiveScc { scc, body } => {
                bytes.push(0x06);
                for lane in scc.0 {
                    bytes.extend_from_slice(&lane.to_le_bytes());
                }
                stack.push(body);
            }
            SemanticEffectExpr::UnknownOrdered => bytes.push(0x07),
        }
    }
    Ok(())
}

fn put_failure(
    bytes: &mut Vec<u8>,
    root: &OrderedFailureExpr,
) -> Result<(), EndpointApplicabilityError> {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match node {
            OrderedFailureExpr::Empty => bytes.push(0x11),
            OrderedFailureExpr::Case(case) => {
                bytes.push(0x12);
                bytes.push(failure_tag(*case));
            }
            OrderedFailureExpr::PrioritizedCases(cases) => {
                bytes.push(0x13);
                put_c_len(bytes, cases.len())?;
                for case in cases.iter() {
                    bytes.push(failure_tag(*case));
                }
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                bytes.push(if matches!(node, OrderedFailureExpr::Seq(_)) {
                    0x14
                } else {
                    0x15
                });
                put_c_len(bytes, children.len())?;
                stack.extend(children.iter().rev());
            }
            OrderedFailureExpr::Repeat(child) => {
                bytes.push(0x16);
                stack.push(child);
            }
            OrderedFailureExpr::RecursiveScc { scc, body } => {
                bytes.push(0x17);
                for lane in scc.0 {
                    bytes.extend_from_slice(&lane.to_le_bytes());
                }
                stack.push(body);
            }
            OrderedFailureExpr::UnknownOrdered => bytes.push(0x18),
        }
    }
    Ok(())
}

fn failure_tag(case: RecoverableFailureIdentity) -> u8 {
    match case {
        RecoverableFailureIdentity::IntegerOverflow => 1,
        RecoverableFailureIdentity::IntegerDivisionByZero => 2,
        RecoverableFailureIdentity::InvalidBounds => 3,
        RecoverableFailureIdentity::AllocationFailure => 4,
    }
}

fn put_resource(
    bytes: &mut Vec<u8>,
    root: &ResourceObservationExpr,
) -> Result<(), EndpointApplicabilityError> {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match node {
            ResourceObservationExpr::Empty => bytes.push(0x21),
            ResourceObservationExpr::Observe(observation) => {
                bytes.push(0x22);
                match observation {
                    crate::compiler::effect_audit::ResourceObservation::CallableEnvironmentConstruction { capture_count } => {
                        bytes.push(1);
                        bytes.extend_from_slice(&capture_count.to_le_bytes());
                    }
                    crate::compiler::effect_audit::ResourceObservation::VectorDestinationAllocationAttempt => bytes.push(2),
                    crate::compiler::effect_audit::ResourceObservation::AllocationFailure => bytes.push(3),
                    crate::compiler::effect_audit::ResourceObservation::ResultPublication => bytes.push(4),
                    crate::compiler::effect_audit::ResourceObservation::InitializedPrefixRollback => bytes.push(5),
                }
            }
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                bytes.push(if matches!(node, ResourceObservationExpr::Seq(_)) {
                    0x23
                } else {
                    0x24
                });
                put_c_len(bytes, children.len())?;
                stack.extend(children.iter().rev());
            }
            ResourceObservationExpr::Repeat(child) => {
                bytes.push(0x25);
                stack.push(child);
            }
            ResourceObservationExpr::RecursiveScc { scc, body } => {
                bytes.push(0x26);
                for lane in scc.0 {
                    bytes.extend_from_slice(&lane.to_le_bytes());
                }
                stack.push(body);
            }
            ResourceObservationExpr::UnknownOrdered => bytes.push(0x27),
        }
    }
    Ok(())
}

fn put_u16_slice(bytes: &mut Vec<u8>, values: &[u16]) -> Result<(), EndpointApplicabilityError> {
    put_c_len(bytes, values.len())?;
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn put_c_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), EndpointApplicabilityError> {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| EndpointApplicabilityError::CanonicalEncodingOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn put_c_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), EndpointApplicabilityError> {
    put_c_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn fail_after(
    injected: Option<ApplicabilityFailureStage>,
    stage: ApplicabilityFailureStage,
) -> Result<(), EndpointApplicabilityError> {
    if injected == Some(stage) {
        Err(EndpointApplicabilityError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::effect_audit::OperationalSummary;
    use crate::pcg::primitive::PrimitiveId;

    pub(super) fn identity_ready() -> super::super::super::super::Ea3dReadyOperationalProgram {
        super::super::super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::super::super::recursive_tests::materialized_ea3d_identity_program(),
        )
        .unwrap()
    }

    pub(super) fn open_ready(
        explicit: bool,
    ) -> super::super::super::super::Ea3dReadyOperationalProgram {
        let (source, protocol, _) =
            super::super::super::super::recursive_tests::materialized_ea3d_open_traversal_program(
                PrimitiveId::VectorMap,
            );
        let bound = explicit.then(OperationalSummary::total_and_observation_free);
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            bound.as_ref(),
        );
        super::super::super::super::resolve_ea3d_outcome(outcome).unwrap()
    }

    pub(super) fn known_ready() -> super::super::super::super::Ea3dReadyOperationalProgram {
        let (source, protocol) = super::super::super::super::recursive_tests::
            materialized_ea3d_recursive_traversal_candidate_program();
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        super::super::super::super::resolve_ea3d_outcome(outcome).unwrap()
    }

    pub(super) fn open_invocation_ready() -> super::super::super::super::Ea3dReadyOperationalProgram
    {
        let (source, protocol) =
            super::super::super::super::recursive_tests::materialized_ea3d_open_invocation_program(
            );
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        super::super::super::super::resolve_ea3d_outcome(outcome).unwrap()
    }

    pub(super) fn closed_invocation_ready()
    -> super::super::super::super::Ea3dReadyOperationalProgram {
        let (source, protocol) = super::super::super::super::recursive_tests::
            materialized_ea3d_closed_invocation_candidate_program();
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        super::super::super::super::resolve_ea3d_outcome(outcome).unwrap()
    }

    pub(super) fn complete_ready(
        callback_primitive: Option<PrimitiveId>,
    ) -> super::super::super::super::Ea3dReadyOperationalProgram {
        let source = super::super::super::super::recursive_tests::
            materialized_ea3d_traversal_program_for_bound_test(
                PrimitiveId::OptionMap,
                callback_primitive,
            );
        let protocol = source.callable_topology().traversal_invocations()[0].callable_protocol;
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        super::super::super::super::resolve_ea3d_outcome(outcome).unwrap()
    }

    fn production_transaction(
        ready: super::super::super::super::Ea3dReadyOperationalProgram,
    ) -> EndpointPropagationTransaction {
        EndpointPropagationTransaction::production(
            ready,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    fn unused_declaration_transaction() -> EndpointPropagationTransaction {
        let source =
            super::super::super::super::recursive_tests::materialized_ea3d_identity_program();
        let entry = source.module().entry_point.unwrap();
        let protocol = source.module().callable_signatures.by_definition[entry].unwrap();
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        production_transaction(super::super::super::super::resolve_ea3d_outcome(outcome).unwrap())
    }

    pub(super) fn inapplicable_fixture_transaction() -> EndpointPropagationTransaction {
        EndpointPropagationTransaction::fixture(
            open_ready(true),
            PropagationBudgets::default(),
            |topology| {
                let coordinate = topology.controls[0].equation;
                vec![unreachable_key(
                    &topology.coordinates[coordinate.index()].stable,
                )]
            },
        )
        .unwrap()
    }

    fn measure_c(
        transaction: &EndpointPropagationTransaction,
        budgets: ApplicabilityBudgets,
        production: bool,
    ) -> Result<ApplicabilityMeter, EndpointApplicabilityError> {
        let mut meter = ApplicabilityMeter::new(budgets);
        let authority = reconstruct_c(transaction, &mut meter, None, production)?;
        let _ = reconstruct_readiness(transaction, &authority, &mut meter, production)?;
        Ok(meter)
    }

    fn assert_budget_boundary(
        transaction: &EndpointPropagationTransaction,
        production: bool,
        resource: ApplicabilityResource,
    ) {
        let measured = measure_c(transaction, ApplicabilityBudgets::default(), production)
            .unwrap()
            .usage[&resource];
        assert!(measured > 0, "fixture must exercise {resource:?}");
        measure_c(
            transaction,
            ApplicabilityBudgets::default().with_limit(resource, measured),
            production,
        )
        .unwrap();
        assert!(matches!(
            measure_c(
                transaction,
                ApplicabilityBudgets::default().with_limit(resource, measured - 1),
                production,
            ),
            Err(EndpointApplicabilityError::BudgetExceeded {
                resource: found,
                ..
            }) if found == resource
        ));
    }

    #[test]
    fn ea3e_c_001_identity_publishes_one_empty_authority_atomically() {
        let ready = resolve_ea3e(identity_ready()).unwrap();
        assert_eq!(ready.counts(), (0, 0, 0, 0, 0));
        assert_eq!(ready.readiness.counts[11..18], [0; 7]);
    }

    #[test]
    fn ea3e_c_002_open_traversal_reconstructs_declaration_use_and_provenance() {
        let ready = resolve_ea3e(open_ready(true)).unwrap();
        assert_eq!(ready.counts(), (1, 1, 0, 1, 0));
        assert!(matches!(
            ready.bound_uses.records[0].kind,
            ExplicitBoundUseKind::OpenTraversal
        ));
        assert!(matches!(
            ready.applicable_pending_obligations.records[0].core,
            PendingObligationSemanticCore::OpenProtocolProvenance { .. }
        ));
    }

    #[test]
    fn ea3e_c_003_known_recursive_traversal_candidate_is_reconstructed_fresh() {
        let ready = resolve_ea3e(known_ready()).unwrap();
        assert_eq!(ready.counts(), (1, 1, 0, 1, 0));
        assert!(matches!(
            ready.bound_uses.records[0].kind,
            ExplicitBoundUseKind::ClosedTraversalCandidate
        ));
        assert!(matches!(
            ready.applicable_pending_obligations.records[0].core,
            PendingObligationSemanticCore::KnownCandidateConformance { .. }
        ));
    }

    #[test]
    fn ea3e_c_004_maximal_unknown_creates_no_declaration_use_or_obligation() {
        let ready = resolve_ea3e(open_ready(false)).unwrap();
        assert_eq!(ready.counts(), (0, 0, 0, 0, 0));
    }

    #[test]
    fn ea3e_c_005_unused_declaration_is_nonoperational() {
        let source =
            super::super::super::super::recursive_tests::materialized_ea3d_identity_program();
        let entry = source.module().entry_point.unwrap();
        let protocol = source.module().callable_signatures.by_definition[entry].unwrap();
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        let ready =
            resolve_ea3e(super::super::super::super::resolve_ea3d_outcome(outcome).unwrap())
                .unwrap();
        assert_eq!(ready.counts(), (1, 0, 0, 0, 0));
        assert_eq!(
            ready.unused_declarations.as_ref(),
            &[ExplicitBoundDeclarationId(0)]
        );
    }

    #[test]
    fn ea3e_c_006_production_has_zero_positive_or_pruning_authority() {
        let ready = resolve_ea3e(open_ready(true)).unwrap();
        assert_eq!(ready.propagation.witnesses.len(), 0);
        assert!(ready.propagation.support.edges.is_empty());
        assert!(ready.propagation.proofs.is_empty());
        assert_eq!(ready.propagation.pruned_observations, 0);
        assert_eq!(ready.readiness.counts[16], 0);
    }

    #[test]
    fn ea3e_c_007_fixture_unreachable_use_is_proof_backed_and_not_pending() {
        let transaction = EndpointPropagationTransaction::fixture(
            open_ready(true),
            PropagationBudgets::default(),
            |topology| {
                let coordinate = topology.controls[0].equation;
                vec![unreachable_key(
                    &topology.coordinates[coordinate.index()].stable,
                )]
            },
        )
        .unwrap();
        let result = finish_fixture(transaction).unwrap();
        assert_eq!(result.authority.uses.records.len(), 1);
        assert_eq!(result.authority.inapplicable.records.len(), 1);
        assert!(result.authority.pending.records.is_empty());
        assert!(
            !result.authority.inapplicable.records[0]
                .proof_bytes
                .is_empty()
        );
        assert_eq!(result.readiness.counts[16], 1);
    }

    #[test]
    fn ea3e_c_008_declaration_budget_fails_before_publication() {
        let transaction = production_transaction(open_ready(true));
        let error = finish(
            transaction,
            ApplicabilityBudgets::default()
                .with_limit(ApplicabilityResource::ExplicitDeclarations, 0),
            None,
            true,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            EndpointApplicabilityError::BudgetExceeded {
                resource: ApplicabilityResource::ExplicitDeclarations,
                ..
            }
        ));
    }

    #[test]
    fn ea3e_c_009_every_reachable_failure_stage_is_atomic() {
        for stage in [
            ApplicabilityFailureStage::RetainedBValidation,
            ApplicabilityFailureStage::DeclarationInventory,
            ApplicabilityFailureStage::DeclarationSealing,
            ApplicabilityFailureStage::ActualUseInventory,
            ApplicabilityFailureStage::UseSealing,
            ApplicabilityFailureStage::DeclarationUseMatching,
            ApplicabilityFailureStage::FirstApplicabilityDecision,
            ApplicabilityFailureStage::FirstOpenProvenanceObligation,
            ApplicabilityFailureStage::PendingCanonicalization,
            ApplicabilityFailureStage::ReadinessReconstruction,
            ApplicabilityFailureStage::IndependentFinalValidation,
            ApplicabilityFailureStage::FinalSealing,
        ] {
            let result = finish(
                production_transaction(open_ready(true)),
                ApplicabilityBudgets::default(),
                Some(stage),
                true,
            );
            assert!(matches!(
                result,
                Err(EndpointApplicabilityError::InjectedFailure(found)) if found == stage
            ));
        }
    }

    #[test]
    fn ea3e_c_010_canonical_use_identity_is_domain_separated_from_declaration() {
        let ready = resolve_ea3e(open_ready(true)).unwrap();
        assert_ne!(
            ready.bound_uses.records[0].canonical_bytes,
            ready.bound_declarations.records[0].canonical_bytes
        );
    }

    #[test]
    fn ea3e_c_011_only_private_ea4_owner_may_consume_ready_authority() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/compiler");
        let allowed = [
            "effect_resolution.rs",
            "effect_endpoint.rs",
            "propagation.rs",
            "applicability.rs",
        ];
        let mut stack = vec![root];
        while let Some(path) = stack.pop() {
            for entry in std::fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|value| value.to_str()) == Some("rs") {
                    let normalized = path.to_string_lossy().replace('\\', "/");
                    let private_ea4_owner = normalized
                        .ends_with("/effect_endpoint/propagation/applicability/finalization.rs")
                        || normalized
                            .contains("/effect_endpoint/propagation/applicability/finalization/");
                    if allowed.contains(&path.file_name().unwrap().to_string_lossy().as_ref())
                        || private_ea4_owner
                    {
                        continue;
                    }
                    assert!(
                        !std::fs::read_to_string(&path)
                            .unwrap()
                            .contains("Ea3eReadyOperationalProgram")
                    );
                }
            }
        }
    }

    #[test]
    fn ea3e_c_012_complete_candidate_is_replayed_and_matched() {
        let ready = resolve_ea3e(complete_ready(None)).unwrap();
        assert_eq!(ready.counts(), (1, 1, 1, 0, 0));
        assert!(matches!(
            ready.bound_use_decisions.records[0],
            EndpointAwareBoundUseDecision::ApplicableCompleteMatched { .. }
        ));
    }

    #[test]
    fn ea3e_c_013_complete_candidate_mismatch_fails_closed() {
        let mut transaction = production_transaction(complete_ready(None));
        transaction.refined.definitions[0]
            .operational
            .failure
            .totality = crate::compiler::effect_audit::Totality::StatusPartial;
        transaction.refined.definitions[0]
            .operational
            .failure
            .ordered_failures =
            OrderedFailureExpr::Case(RecoverableFailureIdentity::IntegerOverflow);
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let declarations = reconstruct_declarations(&transaction, &mut meter).unwrap();
        let uses = reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        let error =
            derive_decisions(&transaction, &declarations, &uses, &mut meter, None).unwrap_err();
        assert_eq!(error, EndpointApplicabilityError::CompleteBoundMismatch);
    }

    #[test]
    fn ea3e_c_014_canonical_records_reconstruct_across_isolated_sessions() {
        let left = resolve_ea3e(open_ready(true)).unwrap();
        let right = resolve_ea3e(open_ready(true)).unwrap();
        assert_eq!(
            left.bound_declarations.records[0].canonical_bytes,
            right.bound_declarations.records[0].canonical_bytes
        );
        assert_eq!(
            left.bound_uses.records[0].canonical_bytes,
            right.bound_uses.records[0].canonical_bytes
        );
        assert_eq!(
            left.readiness.canonical_bytes,
            right.readiness.canonical_bytes
        );
    }

    #[test]
    fn ea3e_c_015_missing_reconstructed_declaration_is_rejected() {
        let transaction = production_transaction(open_ready(true));
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let mut declarations = reconstruct_declarations(&transaction, &mut meter).unwrap();
        declarations.records = Box::new([]);
        assert_eq!(
            validate_declarations(&transaction, &declarations, &mut meter),
            Err(EndpointApplicabilityError::DeclarationInventoryMismatch)
        );
    }

    #[test]
    fn ea3e_c_016_equal_digest_with_unequal_declaration_bytes_fails_closed() {
        let transaction = production_transaction(open_ready(true));
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let mut declarations = reconstruct_declarations(&transaction, &mut meter).unwrap();
        declarations.records[0].canonical_bytes[0] ^= 1;
        assert_eq!(
            validate_declarations(&transaction, &declarations, &mut meter),
            Err(EndpointApplicabilityError::DeclarationInventoryMismatch)
        );
    }

    #[test]
    fn ea3e_c_017_wrong_use_coordinate_is_rejected() {
        let transaction = production_transaction(open_ready(true));
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let declarations = reconstruct_declarations(&transaction, &mut meter).unwrap();
        let mut uses = reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        let original = uses.records[0].stable_coordinate.clone();
        uses.records[0].stable_coordinate = transaction
            .topology
            .coordinates
            .iter()
            .find(|coordinate| coordinate.stable != original)
            .unwrap()
            .stable
            .clone();
        assert_eq!(
            validate_uses(&transaction, &declarations, &uses, &mut meter),
            Err(EndpointApplicabilityError::DeclarationUseMismatch)
        );
    }

    #[test]
    fn ea3e_c_018_fresh_pending_records_have_c_owned_use_relations() {
        let ready = resolve_ea3e(open_ready(true)).unwrap();
        assert_eq!(
            ready.applicable_pending_obligations.records[0].use_id,
            ready.bound_uses.records[0].id
        );
        assert_eq!(
            ready.applicable_pending_obligations.records.len(),
            ready
                .propagation
                .base
                .source
                .resolved()
                .pending_operational_bound_obligations()
                .len()
        );
    }

    #[test]
    fn ea3e_c_019_candidate_failure_injection_is_atomic() {
        let result = finish(
            production_transaction(known_ready()),
            ApplicabilityBudgets::default(),
            Some(ApplicabilityFailureStage::FirstCandidateObligation),
            true,
        );
        assert!(matches!(
            result,
            Err(EndpointApplicabilityError::InjectedFailure(
                ApplicabilityFailureStage::FirstCandidateObligation
            ))
        ));
    }

    #[test]
    fn ea3e_c_020_complete_comparison_failure_injection_is_atomic() {
        let result = finish(
            production_transaction(complete_ready(None)),
            ApplicabilityBudgets::default(),
            Some(ApplicabilityFailureStage::FirstImmediateComparison),
            true,
        );
        assert!(matches!(
            result,
            Err(EndpointApplicabilityError::InjectedFailure(
                ApplicabilityFailureStage::FirstImmediateComparison
            ))
        ));
    }

    #[test]
    fn ea3e_c_021_ready_publication_and_drop_fit_512_kib_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| drop(resolve_ea3e(open_ready(true)).unwrap()))
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn ea3e_c_022_late_failure_cleanup_fits_512_kib_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let result = finish(
                    production_transaction(open_ready(true)),
                    ApplicabilityBudgets::default(),
                    Some(ApplicabilityFailureStage::IndependentFinalValidation),
                    true,
                );
                assert!(result.is_err());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn ea3e_c_023_open_ordinary_invocation_is_one_exact_use() {
        let ready = resolve_ea3e(open_invocation_ready()).unwrap();
        assert_eq!(ready.counts(), (1, 1, 0, 1, 0));
        assert!(matches!(
            ready.bound_uses.records[0].kind,
            ExplicitBoundUseKind::OpenInvocation
        ));
        assert!(ready.bound_uses.records[0].traversal.is_none());
        assert!(matches!(
            ready.applicable_pending_obligations.records[0].core,
            PendingObligationSemanticCore::OpenProtocolProvenance {
                traversal: None,
                ..
            }
        ));
    }

    #[test]
    fn ea3e_c_024_closed_ordinary_candidate_arm_is_one_exact_use() {
        let ready = resolve_ea3e(closed_invocation_ready()).unwrap();
        assert_eq!(ready.bound_uses.records.len(), 1);
        assert!(matches!(
            ready.bound_uses.records[0].kind,
            ExplicitBoundUseKind::ClosedInvocationCandidate
        ));
        assert!(
            ready.bound_uses.records[0]
                .invocation
                .dispatch_arm
                .is_some()
        );
        assert!(ready.bound_uses.records[0].candidate_definition.is_some());
        assert!(ready.bound_uses.records[0].candidate_identity.is_some());
        assert!(ready.bound_uses.records[0].traversal.is_none());
    }

    #[test]
    fn ea3e_c_025_every_c_budget_has_an_exact_success_and_one_below_failure() {
        let open = production_transaction(open_ready(true));
        for resource in [
            ApplicabilityResource::ExplicitDeclarations,
            ApplicabilityResource::DeclarationCanonicalBytes,
            ApplicabilityResource::DeclarationLookupWork,
            ApplicabilityResource::ExplicitUses,
            ApplicabilityResource::UseCanonicalBytes,
            ApplicabilityResource::UseEnumerationWork,
            ApplicabilityResource::DeclarationUseRelationWork,
            ApplicabilityResource::ApplicabilityRecords,
            ApplicabilityResource::OpenProvenanceObligations,
            ApplicabilityResource::PendingCanonicalBytes,
            ApplicabilityResource::ReadinessReconstruction,
            ApplicabilityResource::AggregateWork,
        ] {
            assert_budget_boundary(&open, true, resource);
        }

        let candidate = production_transaction(known_ready());
        assert_budget_boundary(
            &candidate,
            true,
            ApplicabilityResource::CandidateObligations,
        );

        let complete = production_transaction(complete_ready(None));
        assert_budget_boundary(
            &complete,
            true,
            ApplicabilityResource::ImmediateBoundComparisonWork,
        );

        let unused = unused_declaration_transaction();
        assert_budget_boundary(
            &unused,
            true,
            ApplicabilityResource::UnusedDeclarationRecords,
        );

        let inapplicable = inapplicable_fixture_transaction();
        assert_budget_boundary(
            &inapplicable,
            false,
            ApplicabilityResource::ApplicabilityProofValidationWork,
        );
        assert_budget_boundary(
            &inapplicable,
            false,
            ApplicabilityResource::InapplicableUseRecords,
        );
    }

    #[test]
    fn ea3e_c_026_all_eleven_production_carriers_finalize_exactly() {
        let ready = super::super::tests::ea3e_b_production_identity_inputs()
            .into_iter()
            .map(resolve_ea3e)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(ready.len(), 11);
        for artifact in ready {
            assert_eq!(artifact.propagation.witnesses.len(), 0);
            assert!(artifact.propagation.support.edges.is_empty());
            assert!(artifact.propagation.proofs.is_empty());
            assert_eq!(artifact.propagation.pruned_observations, 0);
            assert!(artifact.inapplicable_uses.records.is_empty());
        }
    }

    #[test]
    fn ea3e_c_027_declaration_tampering_fails_independent_reconstruction() {
        let transaction = production_transaction(open_ready(true));
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let baseline = reconstruct_declarations(&transaction, &mut meter).unwrap();

        let mut extra = reconstruct_declarations(&transaction, &mut meter).unwrap();
        let mut records = extra.records.to_vec();
        records.push(records[0].clone());
        extra.records = records.into_boxed_slice();
        assert_eq!(
            validate_declarations(&transaction, &extra, &mut meter),
            Err(EndpointApplicabilityError::DeclarationInventoryMismatch)
        );

        let mut wrong_contract = reconstruct_declarations(&transaction, &mut meter).unwrap();
        wrong_contract.records[0].contract.failure.totality =
            crate::compiler::effect_audit::Totality::Unknown;
        assert_eq!(
            validate_declarations(&transaction, &wrong_contract, &mut meter),
            Err(EndpointApplicabilityError::DeclarationInventoryMismatch)
        );

        let mut wrong_origin = reconstruct_declarations(&transaction, &mut meter).unwrap();
        wrong_origin.records[0].claim_origin[0] ^= 1;
        assert_eq!(
            validate_declarations(&transaction, &wrong_origin, &mut meter),
            Err(EndpointApplicabilityError::DeclarationInventoryMismatch)
        );

        let mut foreign = baseline;
        foreign.bounds_authority_bytes[0] ^= 1;
        assert_eq!(
            validate_declarations(&transaction, &foreign, &mut meter),
            Err(EndpointApplicabilityError::DeclarationInventoryMismatch)
        );
    }

    #[test]
    fn ea3e_c_028_use_tampering_fails_independent_reconstruction() {
        let transaction = production_transaction(closed_invocation_ready());
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let declarations = reconstruct_declarations(&transaction, &mut meter).unwrap();

        let mut wrong_kind = reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        wrong_kind.records[0].kind = ExplicitBoundUseKind::ClosedTraversalCandidate;
        assert!(validate_uses(&transaction, &declarations, &wrong_kind, &mut meter).is_err());

        let mut wrong_candidate =
            reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        wrong_candidate.records[0].candidate_definition = None;
        assert!(validate_uses(&transaction, &declarations, &wrong_candidate, &mut meter).is_err());

        let mut duplicate = reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        let mut records = duplicate.records.to_vec();
        records.push(records[0].clone());
        duplicate.records = records.into_boxed_slice();
        assert!(validate_uses(&transaction, &declarations, &duplicate, &mut meter).is_err());

        let mut wrong_declaration =
            reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        wrong_declaration.records[0].declaration = ExplicitBoundDeclarationId(u32::MAX);
        assert!(
            validate_uses(&transaction, &declarations, &wrong_declaration, &mut meter).is_err()
        );
    }

    #[test]
    fn ea3e_c_029_pending_tampering_fails_whole_authority_reconstruction() {
        let transaction = production_transaction(open_ready(true));
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let mut authority = reconstruct_c(&transaction, &mut meter, None, true).unwrap();
        let mut records = authority.pending.records.to_vec();
        records.push(records[0].clone());
        authority.pending.records = records.into_boxed_slice();
        assert_eq!(
            validate_reconstructed_c(
                &transaction,
                &authority,
                ApplicabilityBudgets::default(),
                true,
            ),
            Err(EndpointApplicabilityError::ReadinessMismatch)
        );
    }

    #[test]
    fn ea3e_c_030_equal_canonical_protocols_retain_distinct_local_declarations() {
        let (source, first, second) = super::super::super::super::recursive_tests::
            materialized_ea3d_equal_canonical_protocol_program();
        assert_ne!(first, second);
        let first_canonical = source
            .callable_topology()
            .canonical_protocol_identity(first)
            .unwrap()
            .clone();
        let second_canonical = source
            .callable_topology()
            .canonical_protocol_identity(second)
            .unwrap()
            .clone();
        assert_eq!(first_canonical, second_canonical);
        let mut session =
            crate::compiler::effect_preparation::EffectAuditPreparationSession::begin(
                source,
                crate::compiler::effect_preparation::EffectAuditPreparationBudgets::default(),
            )
            .unwrap();
        let bound = OperationalSummary::total_and_observation_free();
        session
            .bounds_builder()
            .insert_declared_contract(first, &first_canonical, &bound)
            .unwrap();
        session
            .bounds_builder()
            .insert_declared_contract(second, &second_canonical, &bound)
            .unwrap();
        let ready = resolve_ea3e(
            super::super::super::super::resolve_ea3d_outcome(session.resolve().unwrap()).unwrap(),
        )
        .unwrap();
        assert_eq!(ready.counts(), (2, 0, 0, 0, 0));
        assert_ne!(
            ready.bound_declarations.records[0].protocol.local(),
            ready.bound_declarations.records[1].protocol.local()
        );
        assert_ne!(
            ready.bound_declarations.records[0].canonical_bytes,
            ready.bound_declarations.records[1].canonical_bytes
        );
        assert_eq!(ready.unused_declarations.len(), 2);
    }

    #[test]
    fn ea3e_c_031_equal_canonical_protocol_uses_bind_exact_local_declarations() {
        fn prepared(
            include_second_use: bool,
        ) -> (
            EndpointPropagationTransaction,
            CallableEntrySignatureId,
            CallableEntrySignatureId,
        ) {
            let (source, first, second) = super::super::super::super::recursive_tests::
                materialized_ea3d_equal_canonical_protocol_use_program(include_second_use);
            assert_ne!(first, second);
            let first_canonical = source
                .callable_topology()
                .canonical_protocol_identity(first)
                .unwrap()
                .clone();
            let second_canonical = source
                .callable_topology()
                .canonical_protocol_identity(second)
                .unwrap()
                .clone();
            assert_eq!(first_canonical, second_canonical);
            let mut session =
                crate::compiler::effect_preparation::EffectAuditPreparationSession::begin(
                    source,
                    crate::compiler::effect_preparation::EffectAuditPreparationBudgets::default(),
                )
                .unwrap();
            let bound = OperationalSummary::total_and_observation_free();
            session
                .bounds_builder()
                .insert_declared_contract(first, &first_canonical, &bound)
                .unwrap();
            session
                .bounds_builder()
                .insert_declared_contract(second, &second_canonical, &bound)
                .unwrap();
            let ready =
                super::super::super::super::resolve_ea3d_outcome(session.resolve().unwrap())
                    .unwrap();
            (production_transaction(ready), first, second)
        }

        let (transaction, first, second) = prepared(true);
        let mut meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let declarations = reconstruct_declarations(&transaction, &mut meter).unwrap();
        let uses = reconstruct_uses(&transaction, &declarations, &mut meter).unwrap();
        assert_eq!(declarations.records.len(), 2);
        assert_eq!(uses.records.len(), 2);
        let first_declaration = declaration_for_protocol(&declarations, first).unwrap();
        let second_declaration = declaration_for_protocol(&declarations, second).unwrap();
        assert_ne!(first_declaration, second_declaration);
        let first_use = uses
            .records
            .iter()
            .find(|record| record.protocol.local() == first)
            .unwrap();
        let second_use = uses
            .records
            .iter()
            .find(|record| record.protocol.local() == second)
            .unwrap();
        let first_use_index = uses
            .records
            .iter()
            .position(|record| record.protocol.local() == first)
            .unwrap();
        let second_use_index = uses
            .records
            .iter()
            .position(|record| record.protocol.local() == second)
            .unwrap();
        assert_eq!(first_use.declaration, first_declaration);
        assert_eq!(second_use.declaration, second_declaration);
        assert_ne!(first_use.canonical_bytes, second_use.canonical_bytes);

        for (index, wrong_declaration) in [
            (first_use_index, second_declaration),
            (second_use_index, first_declaration),
        ] {
            let mut cross_paired = ExplicitBoundUseSet {
                records: uses.records.to_vec().into_boxed_slice(),
            };
            cross_paired.records[index].declaration = wrong_declaration;
            let mut validation_meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
            assert_eq!(
                validate_uses(
                    &transaction,
                    &declarations,
                    &cross_paired,
                    &mut validation_meter,
                ),
                Err(EndpointApplicabilityError::DeclarationUseMismatch)
            );
        }

        let mut missing_first = ExplicitBoundDeclarationSet {
            records: declarations.records.to_vec().into_boxed_slice(),
            by_local_bound: declarations.by_local_bound.clone(),
            by_local_protocol: declarations.by_local_protocol.clone(),
            bounds_authority_bytes: declarations.bounds_authority_bytes.clone(),
        };
        missing_first
            .by_local_protocol
            .remove(&(first.index() as u32));
        assert_eq!(declaration_for_protocol(&missing_first, first), None);
        assert_eq!(
            declaration_for_protocol(&missing_first, second),
            Some(second_declaration)
        );
        let mut missing_meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        assert!(validate_declarations(&transaction, &missing_first, &mut missing_meter).is_err());

        let (asymmetric, first, second) = prepared(false);
        let mut asymmetric_meter = ApplicabilityMeter::new(ApplicabilityBudgets::default());
        let asymmetric_declarations =
            reconstruct_declarations(&asymmetric, &mut asymmetric_meter).unwrap();
        let asymmetric_uses =
            reconstruct_uses(&asymmetric, &asymmetric_declarations, &mut asymmetric_meter).unwrap();
        assert_eq!(asymmetric_uses.records.len(), 1);
        assert_eq!(asymmetric_uses.records[0].protocol.local(), first);
        let first_declaration = declaration_for_protocol(&asymmetric_declarations, first).unwrap();
        let second_declaration =
            declaration_for_protocol(&asymmetric_declarations, second).unwrap();
        assert_eq!(asymmetric_uses.records[0].declaration, first_declaration);
        assert_ne!(first_declaration, second_declaration);
        let asymmetric_ready =
            finish(asymmetric, ApplicabilityBudgets::default(), None, true).unwrap();
        assert_eq!(asymmetric_ready.counts(), (2, 1, 0, 1, 0));
        assert_eq!(
            asymmetric_ready.unused_declarations.as_ref(),
            &[second_declaration]
        );
    }
}
