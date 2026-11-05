//! Private UL-CM-I2-P-A production-shaped CallableTopology V5 candidate.
//!
//! This module deliberately has no production caller. It proves the owning
//! transition and exact/behavior witness split while production remains V4.
#![allow(dead_code)]

use super::*;
#[cfg(test)]
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::physical as neutral_physical;
#[cfg(test)]
#[path = "physical_census_tests.rs"]
mod physical_census_tests;
use crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram;
use crate::pcg::callable_topology::CallableTopology;
#[cfg(test)]
use crate::pcg::ids::DefId;
use crate::pcg::module::MonoCatModule;
#[cfg(test)]
use crate::structure_graph::StructureGraph;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

#[cfg(test)]
#[path = "i2p_neutral_diagnostic.rs"]
mod neutral_meter;
#[cfg(test)]
#[path = "i2p_neutral_session_tests.rs"]
mod neutral_session_tests;

#[path = "i3a_private_adapter.rs"]
mod i3a_private_adapter;

#[cfg(test)]
#[path = "i2p_n13_probe_tests.rs"]
mod n13_probe_tests;
#[cfg(test)]
#[path = "i2p_c4_relationship_layout_tests.rs"]
mod relationship_layout_tests;
#[path = "i2p_c4_relationship_types.rs"]
mod relationship_types;
use relationship_types::C12ErrorV1;

#[cfg(test)]
#[path = "i2p_capacity_diagnostic.rs"]
mod capacity_diagnostic;

#[cfg(test)]
#[path = "i2p_source_eligibility.rs"]
mod source_eligibility;

#[path = "i2p_b12_boundary.rs"]
mod b12_boundary;
#[path = "i2p_dimension_acquisition.rs"]
mod dimension_acquisition;

#[path = "i2p_generated_forms.rs"]
mod generated_forms;
#[path = "i2p_source_transport.rs"]
mod source_transport;
#[path = "i2p_source_transport_encoding_account.rs"]
mod source_transport_encoding_account;
#[path = "i2p_source_transport_encoding_integration.rs"]
mod source_transport_encoding_integration;
use source_transport_encoding_integration::*;

#[path = "i2p_capped_arithmetic.rs"]
mod capped_arithmetic;

#[cfg(test)]
include!("i2p_c4_actual_peak_ledger.rs");

stable_identity_type!(
    StableExactCallableTopologyV5SourceWitnessIdentityV1,
    b"LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1"
);
stable_identity_type!(
    StableCallableBehaviorTopologyWitnessIdentityV1,
    b"LOOM\0CALLABLE_BEHAVIOR_TOPOLOGY_WITNESS\0V1"
);
stable_identity_type!(
    StableCallableSourceBehaviorBindingIdentityV1,
    b"LOOM\0CALLABLE_SOURCE_BEHAVIOR_BINDING\0V1"
);
stable_identity_type!(
    StablePrivateI2paDerivedIndexesIdentityV1,
    b"LOOM\0PRIVATE_I2PA_DERIVED_INDEXES\0V1"
);
stable_identity_type!(
    StablePrivateI2paReconstructionWitnessIdentityV1,
    b"LOOM\0PRIVATE_I2PA_RECONSTRUCTION_WITNESS\0V1"
);
stable_identity_type!(
    StablePrivateI2paReadinessIdentityV1,
    b"LOOM\0PRIVATE_I2PA_READINESS\0V1"
);

// Preserve the current observer's first resource failure without recording a
// semantic source refusal in its sticky cell.
fn c4_static_evidence_survived(
    observer: &AuthorityObservationV1,
    owner: crate::pcg::ids::DefId,
    node: crate::pcg::ids::MonoCatId,
) -> I2paErrorV1 {
    observed_i2pa_error(
        observer,
        I2paErrorV1::SourceRelationship(C12ErrorV1::StaticEvidenceSurvived { owner, node }),
    )
}

// Shared by the actual frozen_try route and its typed adapter control.
// The caller reads failure once and keeps its existing neutral attribution.
fn frozen_source_failure(
    observation_failure: Option<AuthorityObservationFailureV1>,
    error: I2paErrorV1,
) -> (I2paFailureStageV1, I2paErrorV1) {
    (
        I2paFailureStageV1::FrozenSourceDerivation,
        observation_failure
            .map(i2pa_error_from_observation)
            .unwrap_or(error),
    )
}

fn authorize_b12_stage(reservation: usize) -> Result<(), I2paErrorV1> {
    if reservation > I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT {
        return Err(I2paErrorV1::ResourceLimitExceeded {
            resource: "B12-S early stage reservation",
            limit: I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT,
        });
    }
    Ok(())
}

const EXACT_WITNESS_SCHEMA: u32 = 1;
const BEHAVIOR_WITNESS_SCHEMA: u32 = 1;
const SOURCE_TOPOLOGY_SCHEMA: u32 = 5;
const BEHAVIOR_PROJECTION_RULE: u8 = 1;
const BINDING_SCHEMA: u32 = 1;
const INDEX_SCHEMA: u32 = 1;
const RECONSTRUCTION_SCHEMA: u32 = 1;
const READINESS_SCHEMA: u32 = 1;
const READINESS_PAYLOAD_BYTES: usize = 132;
const READINESS_RECONSTRUCTION_PRECHARGE: usize = 133;
const READINESS_AGGREGATE_PRECHARGE: usize = 266;

#[path = "i2p_initializer_roots.rs"]
mod initializer_roots;
use initializer_roots::*;
#[path = "i2p_initializer_accounting.rs"]
mod initializer_accounting;
use initializer_accounting::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum I2paFailureStageV1 {
    FrozenSourceDerivation = 1,
    EligibilityValidation = 2,
    SuccessfulSourceValidation = 3,
    ExactWitnessConstruction = 4,
    BehaviorOwnerProjection = 5,
    BehaviorOccurrenceProjection = 6,
    BehaviorRelationProjection = 7,
    BehaviorIterationProjection = 8,
    BehaviorGraphValidation = 9,
    BehaviorSccValidation = 10,
    BehaviorWitnessConstruction = 11,
    SourceBehaviorBinding = 12,
    DerivedIndexConstruction = 13,
    IndependentReconstruction = 14,
    ReadinessSealing = 15,
    PrivateCandidateCommitPreparation = 16,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum I2paErrorV1 {
    AcquisitionCandidate(dimension_acquisition::FailureKind),
    B12CountMismatch {
        owner: Option<crate::pcg::ids::DefId>,
        mode: &'static str,
    },
    ReservationUniverseViolation {
        owner: crate::pcg::ids::DefId,
        arm: u32,
        origin: usize,
    },
    InjectedFailure(I2paFailureStageV1),
    BlockedSource,
    FrozenSourceFailure,
    SourceProgramMismatch,
    MissingRecord,
    ExtraRecord,
    ForeignRecord,
    DuplicateRecord,
    NonCanonicalOrder,
    InvalidDenseCandidateOrdinals,
    CallKindOrRelationMismatch,
    GraphMismatch,
    SccOrCondensationMismatch,
    BehaviorPurityViolation,
    ExactWitnessMismatch,
    BehaviorWitnessMismatch,
    SourceBehaviorBindingMismatch,
    DerivedIndexMismatch,
    ReconstructionMismatch,
    ReadinessMismatch,
    B12CensusMismatch {
        array: dimension_acquisition::b12::CensusPart,
        owner: Option<crate::pcg::ids::DefId>,
        expected: usize,
        actual: usize,
    },
    B12WeightViolation {
        field: b12_boundary::WeightField,
        owner: Option<crate::pcg::ids::DefId>,
        ordinary: bool,
        use_ordinal: Option<usize>,
        arm: Option<u32>,
        expected: u64,
        actual: u64,
    },
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    StableDigestCollision,
    PreparedCommitMismatch,
    CallableMaterialization(CallableMaterializationError),
    SourceAuthority(I1Error),
    SourceRelationship(C12ErrorV1),
    ProspectiveTopology(I2bDTopologyError),
}

impl From<I1Error> for I2paErrorV1 {
    fn from(error: I1Error) -> Self {
        match error {
            I1Error::CanonicalLengthOverflow => Self::CanonicalLengthOverflow,
            I1Error::StableDigestCollision => Self::StableDigestCollision,
            other => Self::SourceAuthority(other),
        }
    }
}

impl From<I2bDTopologyError> for I2paErrorV1 {
    fn from(error: I2bDTopologyError) -> Self {
        Self::ProspectiveTopology(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I2paLimitsV1 {
    source_records: usize,
    source_canonical_bytes: usize,
    owners: usize,
    occurrences: usize,
    concrete_relations: usize,
    open_dependencies: usize,
    iterations: usize,
    path_components: usize,
    scc_records: usize,
    scc_references: usize,
    derived_index_entries: usize,
    canonical_output_bytes: usize,
    canonical_ordering_work: usize,
    reconstruction_work: usize,
    aggregate_work: usize,
    peak_live_authority_records: usize,
}

// The admission reservation is an implementation-wide pre-construction
// ceiling. It deliberately remains separate from the caller-selectable
// canonical peak-live census limit and from the readiness counter.
const I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT: usize = 12_582_912;

impl Default for I2paLimitsV1 {
    fn default() -> Self {
        Self {
            source_records: 4_194_304,
            source_canonical_bytes: 4_294_967_296,
            owners: 1_048_576,
            occurrences: 4_194_304,
            concrete_relations: 1_048_576,
            open_dependencies: 1_048_576,
            iterations: 1_048_576,
            path_components: 16_777_216,
            scc_records: 1_048_576,
            scc_references: 4_194_304,
            derived_index_entries: 16_777_216,
            canonical_output_bytes: 4_294_967_296,
            canonical_ordering_work: 134_217_728,
            reconstruction_work: 4_294_967_296,
            aggregate_work: 17_179_869_184,
            peak_live_authority_records: 12_582_912,
        }
    }
}

#[cfg(test)]
impl I2paLimitsV1 {
    /// This limit struct as it was before LIMITS-DEFAULTS-32X. It restores this
    /// struct only, not P's identity session or any predecessor limit. The EI40
    /// bracket and the 16,384-definition observation are pinned to it.
    fn pre_32x_for_test() -> Self {
        Self {
            source_canonical_bytes: 134_217_728,
            canonical_output_bytes: 134_217_728,
            reconstruction_work: 134_217_728,
            aggregate_work: 536_870_912,
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct I2paReadinessCountersV1 {
    source_records: usize,
    source_canonical_bytes: usize,
    owners: usize,
    occurrences: usize,
    concrete_relations: usize,
    open_dependencies: usize,
    iterations: usize,
    path_components: usize,
    scc_records: usize,
    scc_references: usize,
    derived_index_entries: usize,
    canonical_output_bytes: usize,
    canonical_ordering_work: usize,
    reconstruction_work: usize,
    aggregate_work: usize,
    peak_live_authority_records: usize,
}

impl I2paReadinessCountersV1 {
    fn values(self) -> [usize; 16] {
        [
            self.source_records,
            self.source_canonical_bytes,
            self.owners,
            self.occurrences,
            self.concrete_relations,
            self.open_dependencies,
            self.iterations,
            self.path_components,
            self.scc_records,
            self.scc_references,
            self.derived_index_entries,
            self.canonical_output_bytes,
            self.canonical_ordering_work,
            self.reconstruction_work,
            self.aggregate_work,
            self.peak_live_authority_records,
        ]
    }
}

#[derive(Clone, Copy, Debug)]
enum I2paMeteredResourceV1 {
    SourceRecords,
    SourceCanonicalBytes,
    Owners,
    Occurrences,
    ConcreteRelations,
    OpenDependencies,
    Iterations,
    PathComponents,
    SccRecords,
    SccReferences,
    DerivedIndexEntries,
    CanonicalOutputBytes,
    CanonicalOrderingWork,
    ReconstructionWork,
}

#[derive(Debug)]
struct I2paMeterV1 {
    #[cfg(test)]
    neutral: Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::Handle>,
    limits: I2paLimitsV1,
    counters: I2paReadinessCountersV1,
    entry_root_cost: EntryRootCostV1,
    source_transport_cost: SourceTransportCostV1,
    source_transport_encoding_census_cost: SourceTransportCostV1,
    source_transport_peak_census_cost: SourceTransportPeakCensusCostV1,
    source_transport_peak_plan: Option<SourceTransportPeakPlanV1>,
    #[cfg(test)]
    terminal: Option<Rc<RefCell<Option<I2paReadinessCountersV1>>>>,
    #[cfg(test)]
    reservation_trace: Option<Rc<RefCell<dimension_acquisition::complete::Trace>>>,
}

#[cfg(test)]
impl Drop for I2paMeterV1 {
    fn drop(&mut self) {
        if let Some(h) = &self.neutral {
            h.snapshot(8, &neutral_meter::vector(self.counters));
            h.owner_event(2, 2);
        }
        if let Some(terminal) = &self.terminal {
            *terminal.borrow_mut() = Some(self.snapshot());
        }
    }
}

impl I2paMeterV1 {
    fn new(limits: I2paLimitsV1) -> Self {
        Self {
            limits,
            counters: I2paReadinessCountersV1::default(),
            #[cfg(test)]
            neutral: None,
            entry_root_cost: EntryRootCostV1::default(),
            source_transport_cost: SourceTransportCostV1::default(),
            source_transport_encoding_census_cost: SourceTransportCostV1::default(),
            source_transport_peak_census_cost: SourceTransportPeakCensusCostV1::default(),
            source_transport_peak_plan: None,
            #[cfg(test)]
            terminal: None,
            #[cfg(test)]
            reservation_trace: None,
        }
    }

    fn resource_state(&self, resource: I2paMeteredResourceV1) -> (usize, usize, &'static str) {
        match resource {
            I2paMeteredResourceV1::SourceRecords => (
                self.counters.source_records,
                self.limits.source_records,
                "I2-P-A source records",
            ),
            I2paMeteredResourceV1::SourceCanonicalBytes => (
                self.counters.source_canonical_bytes,
                self.limits.source_canonical_bytes,
                "I2-P-A source canonical bytes",
            ),
            I2paMeteredResourceV1::Owners => {
                (self.counters.owners, self.limits.owners, "I2-P-A owners")
            }
            I2paMeteredResourceV1::Occurrences => (
                self.counters.occurrences,
                self.limits.occurrences,
                "I2-P-A occurrences",
            ),
            I2paMeteredResourceV1::ConcreteRelations => (
                self.counters.concrete_relations,
                self.limits.concrete_relations,
                "I2-P-A concrete relations",
            ),
            I2paMeteredResourceV1::OpenDependencies => (
                self.counters.open_dependencies,
                self.limits.open_dependencies,
                "I2-P-A open dependencies",
            ),
            I2paMeteredResourceV1::Iterations => (
                self.counters.iterations,
                self.limits.iterations,
                "I2-P-A Iterate records",
            ),
            I2paMeteredResourceV1::PathComponents => (
                self.counters.path_components,
                self.limits.path_components,
                "I2-P-A path components",
            ),
            I2paMeteredResourceV1::SccRecords => (
                self.counters.scc_records,
                self.limits.scc_records,
                "I2-P-A SCC records",
            ),
            I2paMeteredResourceV1::SccReferences => (
                self.counters.scc_references,
                self.limits.scc_references,
                "I2-P-A SCC references",
            ),
            I2paMeteredResourceV1::DerivedIndexEntries => (
                self.counters.derived_index_entries,
                self.limits.derived_index_entries,
                "I2-P-A derived-index entries",
            ),
            I2paMeteredResourceV1::CanonicalOutputBytes => (
                self.counters.canonical_output_bytes,
                self.limits.canonical_output_bytes,
                "I2-P-A canonical output bytes",
            ),
            I2paMeteredResourceV1::CanonicalOrderingWork => (
                self.counters.canonical_ordering_work,
                self.limits.canonical_ordering_work,
                "I2-P-A canonical ordering work",
            ),
            I2paMeteredResourceV1::ReconstructionWork => (
                self.counters.reconstruction_work,
                self.limits.reconstruction_work,
                "I2-P-A reconstruction work",
            ),
        }
    }

    fn set_resource(&mut self, resource: I2paMeteredResourceV1, value: usize) {
        match resource {
            I2paMeteredResourceV1::SourceRecords => self.counters.source_records = value,
            I2paMeteredResourceV1::SourceCanonicalBytes => {
                self.counters.source_canonical_bytes = value
            }
            I2paMeteredResourceV1::Owners => self.counters.owners = value,
            I2paMeteredResourceV1::Occurrences => self.counters.occurrences = value,
            I2paMeteredResourceV1::ConcreteRelations => self.counters.concrete_relations = value,
            I2paMeteredResourceV1::OpenDependencies => self.counters.open_dependencies = value,
            I2paMeteredResourceV1::Iterations => self.counters.iterations = value,
            I2paMeteredResourceV1::PathComponents => self.counters.path_components = value,
            I2paMeteredResourceV1::SccRecords => self.counters.scc_records = value,
            I2paMeteredResourceV1::SccReferences => self.counters.scc_references = value,
            I2paMeteredResourceV1::DerivedIndexEntries => {
                self.counters.derived_index_entries = value
            }
            I2paMeteredResourceV1::CanonicalOutputBytes => {
                self.counters.canonical_output_bytes = value
            }
            I2paMeteredResourceV1::CanonicalOrderingWork => {
                self.counters.canonical_ordering_work = value
            }
            I2paMeteredResourceV1::ReconstructionWork => self.counters.reconstruction_work = value,
        }
    }

    fn charge(
        &mut self,
        resource: I2paMeteredResourceV1,
        amount: usize,
    ) -> Result<(), I2paErrorV1> {
        #[cfg(test)]
        let before = self
            .neutral
            .as_ref()
            .map(|_| neutral_meter::vector(self.counters));
        let result = self.charge_native(resource, amount);
        #[cfg(test)]
        if let (Some(handle), Some(before)) = (self.neutral.as_ref(), before) {
            neutral_meter::tap(
                handle,
                neutral_meter::kind(resource),
                amount,
                &before,
                self.counters,
                &result,
            );
        }
        result
    }

    fn charge_native(
        &mut self,
        resource: I2paMeteredResourceV1,
        amount: usize,
    ) -> Result<(), I2paErrorV1> {
        let (current, limit, label) = self.resource_state(resource);
        let next = current
            .checked_add(amount)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(label))?;
        if next > limit {
            return Err(I2paErrorV1::ResourceLimitExceeded {
                resource: label,
                limit,
            });
        }
        let aggregate = self.counters.aggregate_work.checked_add(amount).ok_or(
            I2paErrorV1::ResourceCounterOverflow("I2-P-A aggregate work"),
        )?;
        if aggregate > self.limits.aggregate_work {
            return Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A aggregate work",
                limit: self.limits.aggregate_work,
            });
        }
        self.set_resource(resource, next);
        self.counters.aggregate_work = aggregate;
        Ok(())
    }

    fn charge_aggregate_only(&mut self, amount: usize) -> Result<(), I2paErrorV1> {
        #[cfg(test)]
        let before = self
            .neutral
            .as_ref()
            .map(|_| neutral_meter::vector(self.counters));
        let result = self.charge_aggregate_only_native(amount);
        #[cfg(test)]
        if let (Some(handle), Some(before)) = (self.neutral.as_ref(), before) {
            neutral_meter::tap(
                handle,
                neutral_meter::nd::Primitive::AggregateOnly,
                amount,
                &before,
                self.counters,
                &result,
            );
        }
        result
    }

    fn charge_aggregate_only_native(&mut self, amount: usize) -> Result<(), I2paErrorV1> {
        let next = self.counters.aggregate_work.checked_add(amount).ok_or(
            I2paErrorV1::ResourceCounterOverflow("I2-P-A aggregate work"),
        )?;
        if next > self.limits.aggregate_work {
            return Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A aggregate work",
                limit: self.limits.aggregate_work,
            });
        }
        self.counters.aggregate_work = next;
        Ok(())
    }

    fn precharge_sort(&mut self, len: usize) -> Result<(), I2paErrorV1> {
        self.charge(
            I2paMeteredResourceV1::CanonicalOrderingWork,
            sort_work(len)?,
        )
    }

    fn observe_peak(&mut self, census: usize) -> Result<(), I2paErrorV1> {
        #[cfg(test)]
        let before = self
            .neutral
            .as_ref()
            .map(|_| neutral_meter::vector(self.counters));
        let result = self.observe_peak_native(census);
        #[cfg(test)]
        if let (Some(handle), Some(before)) = (self.neutral.as_ref(), before) {
            neutral_meter::tap(
                handle,
                neutral_meter::nd::Primitive::Peak,
                census,
                &before,
                self.counters,
                &result,
            );
        }
        result
    }

    fn observe_peak_native(&mut self, census: usize) -> Result<(), I2paErrorV1> {
        if census > self.limits.peak_live_authority_records {
            return Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A peak live authority records",
                limit: self.limits.peak_live_authority_records,
            });
        }
        self.counters.peak_live_authority_records =
            self.counters.peak_live_authority_records.max(census);
        Ok(())
    }

    /// Authorizes a conservative pre-construction capacity bound without
    /// publishing that allowance as the canonical lifecycle census.
    fn authorize_peak_reservation(&self, reservation: usize) -> Result<(), I2paErrorV1> {
        #[cfg(test)]
        if let Some(h) = &self.neutral {
            h.dimension(
                17,
                &[
                    reservation as u64,
                    I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT as u64,
                    u64::from(reservation <= I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT),
                ],
            );
        }
        #[cfg(test)]
        if let Some(trace) = &self.reservation_trace {
            trace.borrow_mut().authorizer_operand = Some(reservation);
        }
        if reservation > I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT {
            return Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A predecessor admission reservation",
                limit: I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT,
            });
        }
        Ok(())
    }

    fn authorize_b12_reservation(&self, reservation: usize) -> Result<(), I2paErrorV1> {
        #[cfg(test)]
        if let Some(h) = &self.neutral {
            h.dimension(
                18,
                &[
                    reservation as u64,
                    I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT as u64,
                    u64::from(reservation <= I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT),
                ],
            );
        }
        #[cfg(test)]
        if let Some(trace) = &self.reservation_trace {
            trace.borrow_mut().b12_authorizer_operand = Some(reservation);
        }
        authorize_b12_stage(reservation)
    }

    fn snapshot(&self) -> I2paReadinessCountersV1 {
        self.counters
    }
}

fn i2pa_observation_resource(work: AuthorityWorkV1) -> I2paMeteredResourceV1 {
    match work {
        AuthorityWorkV1::RecordVisit | AuthorityWorkV1::RecordReservation => {
            I2paMeteredResourceV1::SourceRecords
        }
        AuthorityWorkV1::CanonicalByteRead => I2paMeteredResourceV1::SourceCanonicalBytes,
        AuthorityWorkV1::CanonicalByteWrite => I2paMeteredResourceV1::CanonicalOutputBytes,
        AuthorityWorkV1::Ordering => I2paMeteredResourceV1::CanonicalOrderingWork,
        AuthorityWorkV1::Operation | AuthorityWorkV1::PathMember => {
            I2paMeteredResourceV1::ReconstructionWork
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct I2paFrozenObservationCensusV1 {
    source_records: usize,
    source_canonical_bytes: usize,
    canonical_output_bytes: usize,
    canonical_ordering_work: usize,
    reconstruction_work: usize,
    aggregate_work: usize,
}

impl I2paFrozenObservationCensusV1 {
    fn charge(
        &mut self,
        resource: I2paMeteredResourceV1,
        amount: usize,
    ) -> Result<(), AuthorityObservationFailureV1> {
        let slot = match resource {
            I2paMeteredResourceV1::SourceRecords => &mut self.source_records,
            I2paMeteredResourceV1::SourceCanonicalBytes => &mut self.source_canonical_bytes,
            I2paMeteredResourceV1::CanonicalOutputBytes => &mut self.canonical_output_bytes,
            I2paMeteredResourceV1::CanonicalOrderingWork => &mut self.canonical_ordering_work,
            I2paMeteredResourceV1::ReconstructionWork => &mut self.reconstruction_work,
            _ => {
                return Err(AuthorityObservationFailureV1::Overflow {
                    resource: "I2-P-A frozen observation category",
                });
            }
        };
        *slot = slot
            .checked_add(amount)
            .ok_or(AuthorityObservationFailureV1::Overflow {
                resource: "I2-P-A frozen observation census",
            })?;
        self.aggregate_work = self.aggregate_work.checked_add(amount).ok_or(
            AuthorityObservationFailureV1::Overflow {
                resource: "I2-P-A frozen observation aggregate",
            },
        )?;
        Ok(())
    }

    fn matches(self, counters: I2paReadinessCountersV1) -> bool {
        self.source_records == counters.source_records
            && self.source_canonical_bytes == counters.source_canonical_bytes
            && self.canonical_output_bytes == counters.canonical_output_bytes
            && self.canonical_ordering_work == counters.canonical_ordering_work
            && self.reconstruction_work == counters.reconstruction_work
            && self.aggregate_work == counters.aggregate_work
    }
}

fn neutral_observation_failure(error: I2paErrorV1) -> AuthorityObservationFailureV1 {
    match error {
        I2paErrorV1::ResourceLimitExceeded { resource, limit } => {
            AuthorityObservationFailureV1::Limit { resource, limit }
        }
        I2paErrorV1::ResourceCounterOverflow(resource) => {
            AuthorityObservationFailureV1::Overflow { resource }
        }
        _ => AuthorityObservationFailureV1::Overflow {
            resource: "I2-P-A authority observation",
        },
    }
}

pub(super) fn i2pa_error_from_observation(failure: AuthorityObservationFailureV1) -> I2paErrorV1 {
    match failure {
        AuthorityObservationFailureV1::Limit { resource, limit } => {
            I2paErrorV1::ResourceLimitExceeded { resource, limit }
        }
        AuthorityObservationFailureV1::Overflow { resource } => {
            I2paErrorV1::ResourceCounterOverflow(resource)
        }
    }
}

pub(super) fn observed_i2pa_error(
    observer: &AuthorityObservationV1,
    frozen_error: I2paErrorV1,
) -> I2paErrorV1 {
    match observer.failure() {
        Some(failure) => {
            #[cfg(test)]
            if let Some(cause) = observer.neutral_cause() {
                // This native branch selects the observer's matching sticky
                // failure. Empty/same frame attachment is exact; a competing
                // local cause stays provisional and invalidates this edge.
                neutral_diagnostic::ea_context::attach_selected_observer(cause, 0x5511);
            }
            i2pa_error_from_observation(failure)
        }
        None => frozen_error,
    }
}

// Finite owning-I1 controls use the real roomy P meter and AO adapter on both
// sides. This is not an original prepare route or a replacement for its limits.
#[cfg(test)]
pub(in super::super::super) fn with_nd16_roomy_i1_observer<T>(
    handle: Option<neutral_diagnostic::Handle>,
    native: impl FnOnce(&AuthorityObservationV1) -> T,
) -> (T, [u64; 16]) {
    let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
    if let Some(h) = &handle {
        h.owner_event(2, 1);
        meter.neutral = Some(h.clone());
    }
    let meter = Rc::new(RefCell::new(meter));
    let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
    let observer = i2pa_authority_observer(&meter, &census);
    let result = native(&observer);
    assert!(
        observer.failure().is_none(),
        "owning control must reach the local I1 boundary"
    );
    let counters = meter.borrow().snapshot();
    assert!(census.borrow().matches(counters));
    let values = neutral_meter::vector(counters);
    drop(observer);
    drop(census);
    drop(meter);
    (result, values)
}

fn i2pa_authority_observer(
    meter: &Rc<RefCell<I2paMeterV1>>,
    independent: &Rc<RefCell<I2paFrozenObservationCensusV1>>,
) -> AuthorityObservationV1 {
    let meter = Rc::clone(meter);
    let independent = Rc::clone(independent);
    #[cfg(test)]
    let neutral = meter.borrow().neutral.clone();
    #[cfg(test)]
    let callback_neutral = neutral.clone();
    let observer = AuthorityObservationV1::new(move |work, amount| {
        #[cfg(test)]
        let request = callback_neutral.as_ref().and_then(|handle| {
            handle.active_request(neutral_meter::work_code(work), amount as u64)
        });
        let amount = if work == AuthorityWorkV1::Ordering {
            sort_work(amount).map_err(|error| {
                #[cfg(test)]
                if let (Some(handle), Some(request)) = (&callback_neutral, request) {
                    let actual = neutral_meter::vector(meter.borrow().counters);
                    handle.normalization_failure(
                        request,
                        neutral_meter::error_identity(&error, amount),
                        &actual,
                    );
                }
                neutral_observation_failure(error)
            })?
        } else {
            amount
        };
        let resource = i2pa_observation_resource(work);
        #[cfg(test)]
        if let (Some(handle), Some(request)) = (&callback_neutral, request) {
            handle.request_operand(request, neutral_meter::kind(resource), amount as u64);
        }
        meter
            .borrow_mut()
            .charge(resource, amount)
            .map_err(neutral_observation_failure)?;
        let mut census = independent.borrow_mut();
        #[cfg(test)]
        let before = neutral_meter::census_vector(*census);
        let result = census.charge(resource, amount);
        #[cfg(test)]
        let after = neutral_meter::census_vector(*census);
        drop(census);
        #[cfg(test)]
        if let (Some(handle), Some(request), Err(error)) = (&callback_neutral, request, &result) {
            handle.mirror_failure(
                request,
                neutral_meter::observation_error(*error, amount),
                &before,
                &after,
            );
        }
        result
    });
    #[cfg(test)]
    let observer = match neutral {
        Some(handle) => observer.with_neutral(handle),
        None => observer,
    };
    observer
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct I2paLiveAuthorityCensusV1 {
    source_program_records: usize,
    frozen_d_semantic_records: usize,
    frozen_d_validation_records: usize,
    sealed_source_wrappers: usize,
    exact_witness_records: usize,
    behavior_projection_records: usize,
    behavior_witness_records: usize,
    binding_records: usize,
    derived_index_entries: usize,
    derived_index_records: usize,
    independent_comparison_records: usize,
    readiness_records: usize,
    reconstruction_records: usize,
    v4_correspondence_records: usize,
    owning_session_records: usize,
    validation_wrapper_records: usize,
    prepared_token_records: usize,
    committed_candidate_records: usize,
}

impl I2paLiveAuthorityCensusV1 {
    fn total(self) -> Result<usize, I2paErrorV1> {
        checked_sum(
            "I2-P-A peak live authority records",
            [
                self.source_program_records,
                self.frozen_d_semantic_records,
                self.frozen_d_validation_records,
                self.sealed_source_wrappers,
                self.exact_witness_records,
                self.behavior_projection_records,
                self.behavior_witness_records,
                self.binding_records,
                self.derived_index_entries,
                self.derived_index_records,
                self.independent_comparison_records,
                self.readiness_records,
                self.reconstruction_records,
                self.v4_correspondence_records,
                self.owning_session_records,
                self.validation_wrapper_records,
                self.prepared_token_records,
                self.committed_candidate_records,
            ],
        )
    }
}

#[derive(Debug)]
struct ExactCallableTopologyV5SourceWitnessV1 {
    source_identity: EligibleTopologyRootV1,
    source_transport: Option<Box<[u8]>>,
    generated_forms: Option<Box<[u8]>>,
    identity: ExactSourceWitnessRootV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorCallOccurrenceV1 {
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    structural_path: Box<[u16]>,
    kind: CallableLanguageCallSiteKindV5,
    callback_component_path: Option<Box<[u16]>>,
    source_identity: StableLanguageCallOccurrenceIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorDirectRelationV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    source_identity: StableConcreteDirectCallEdgeIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorCandidateRelationV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    ordinal: u32,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    source_identity: StableConcreteCandidateCallEdgeIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorOpenDependencyV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
    kind: CallableLanguageCallSiteKindV5,
    source_identity: StableOpenCallableDependencyIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorIterationV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    occurrence_path: Box<[u16]>,
    capture_components: u16,
    source_identity: StableCallableIterationIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorSccRecordProjectionV1 {
    completeness: CallTopologyCompletenessV5,
    members: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    internal_references: Box<[InternalCallableSccReferenceV5]>,
    external_references: Box<[ExternalCallableSccReferenceV5]>,
    open_references: Box<[OpenCallableSccReferenceV5]>,
    source_identity: StableCanonicalCallableSccRecordIdentityV5,
}

#[derive(Debug)]
struct CallableBehaviorTopologyWitnessV1 {
    owners: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    occurrences: Box<[BehaviorCallOccurrenceV1]>,
    direct_relations: Box<[BehaviorDirectRelationV1]>,
    candidate_relations: Box<[BehaviorCandidateRelationV1]>,
    open_dependencies: Box<[BehaviorOpenDependencyV1]>,
    iterations: Box<[BehaviorIterationV1]>,
    graph: StableLanguageCallGraphIdentityV5,
    scc_records: Box<[BehaviorSccRecordProjectionV1]>,
    condensation: CondensationAuthorityV5,
    scc_authority: StableCallableSccAuthorityIdentityV5,
    identity: StableCallableBehaviorTopologyWitnessIdentityV1,
}

#[derive(Debug)]
struct CallableSourceBehaviorBindingV1 {
    exact_source: ExactSourceWitnessRootV1,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    identity: SourceBehaviorBindingRootV1,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct I2paDerivedIndexEntryV1 {
    section: u8,
    key: Box<[u8]>,
    values: Box<[Box<[u8]>]>,
}

#[derive(Debug)]
struct PrivateI2paDerivedIndexesV1 {
    entries: Box<[I2paDerivedIndexEntryV1]>,
    identity: StablePrivateI2paDerivedIndexesIdentityV1,
}

#[derive(Debug)]
struct PrivateI2paReadinessRecordV1 {
    counters: I2paReadinessCountersV1,
    identity: StablePrivateI2paReadinessIdentityV1,
}

#[derive(Debug)]
struct PrivateI2paReconstructionWitnessV1 {
    source: EligibleTopologyRootV1,
    exact: ExactSourceWitnessRootV1,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    binding: SourceBehaviorBindingRootV1,
    indexes: StablePrivateI2paDerivedIndexesIdentityV1,
    frozen_reconstruction: ReconstructionWitnessRootV1,
    frozen_v4: V4CorrespondenceRootV1,
    identity: PrivateI2paReconstructionRootV1,
}

#[derive(Debug)]
struct SealedEligibleCallableTopologyV5AuthorityV1 {
    core: PrivateCallableTopologyV5AssemblyCore,
    eligibility_profile: CallableTopologyEligibilityProfileV1,
    identity: EligibleTopologyRootV1,
}

#[derive(Debug)]
struct SealedBlockedCallableTopologyV5AuthorityV1 {
    core: PrivateCallableTopologyV5AssemblyCore,
    eligibility_profile: CallableTopologyEligibilityProfileV1,
    blockers: Box<[CallableTopologyBlockerV1]>,
    identity: BlockedTopologyRootV1,
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    reconstruction: IndependentReconstructionReportV1,
    v4_correspondence: V4CorrespondenceReportV1,
}

#[derive(Debug)]
struct PrivateI2paValidationAdjunctsV1 {
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    frozen_reconstruction: IndependentReconstructionReportV1,
    frozen_v4_correspondence: V4CorrespondenceReportV1,
    derived_indexes: PrivateI2paDerivedIndexesV1,
    readiness: PrivateI2paReadinessRecordV1,
    reconstruction: PrivateI2paReconstructionWitnessV1,
}

#[derive(Debug)]
struct PreparedPrivateCallableMaterializedV5CommitV1 {
    source: SemanticallyTypedMonoCatProgram,
    eligible: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    binding: CallableSourceBehaviorBindingV1,
    adjuncts: PrivateI2paValidationAdjunctsV1,
}

#[derive(Debug)]
struct PrivateCallableMaterializedV5CandidateV1 {
    source: SemanticallyTypedMonoCatProgram,
    callable_source: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    source_behavior_binding: CallableSourceBehaviorBindingV1,
    validation: PrivateI2paValidationAdjunctsV1,
}

#[derive(Debug)]
struct PrivateI2paFailureV1 {
    source: SemanticallyTypedMonoCatProgram,
    stage: I2paFailureStageV1,
    error: I2paErrorV1,
    blocked: Option<SealedBlockedCallableTopologyV5AuthorityV1>,
}

#[derive(Debug)]
enum PrivateI2paPrepareResultV1 {
    Prepared(PreparedPrivateCallableMaterializedV5CommitV1),
    Rejected(PrivateI2paFailureV1),
}

#[derive(Debug)]
enum PrivateI2paSourceModeV1 {
    Production,
    #[cfg(test)]
    Fixture(BTreeMap<DefId, u32>),
}

#[derive(Debug, PartialEq, Eq)]
struct FrozenI2paSourceInputsV1 {
    sources: Box<SourceOwnerAuthoritySetV1>,
    shadow: Box<ShadowCallableUsageAuthorityV1>,
    traversal: Box<PrivateCandidateOriginReplayV1>,
    ordinary: Box<PrivateOrdinaryOriginReplayV1>,
    subjects: Box<PrivateSubjectRequirementDerivationV1>,
    meets: Box<PrivateCandidateProtocolMeetDerivationV1>,
    // Struct fields drop in declaration order. Keep the test sentinel last so
    // its event follows destruction of every owned input field, not merely a
    // source marker next to drop(inputs). It is not allocator telemetry.
    #[cfg(test)]
    drop_sentinel: capacity_diagnostic::FrozenInputsDropSentinelV1,
}

#[derive(Debug)]
struct PrivateI2paConstructionSessionV1 {
    #[cfg(test)]
    neutral: Option<neutral_meter::nd::Handle>,
    source: SemanticallyTypedMonoCatProgram,
    source_mode: PrivateI2paSourceModeV1,
    derivation_profile: dimension_acquisition::complete::SelectedProfile,
    limits: I2paLimitsV1,
    injected_failure: Option<I2paFailureStageV1>,
    #[cfg(test)]
    diagnostic: Option<Rc<RefCell<capacity_diagnostic::PrepareDiagnosticV1>>>,
    #[cfg(test)]
    terminal: Option<Rc<RefCell<Option<I2paReadinessCountersV1>>>>,
    #[cfg(test)]
    acquisition: Option<dimension_acquisition::Probe>,
    #[cfg(test)]
    reservation: Option<dimension_acquisition::complete::Options>,
    #[cfg(test)]
    reservation_observation: Option<Rc<RefCell<dimension_acquisition::complete::Trace>>>,
}

impl PrivateI2paConstructionSessionV1 {
    #[cfg(test)]
    fn with_neutral(mut self, handle: neutral_meter::nd::Handle) -> Self {
        self.neutral = Some(handle);
        self
    }

    fn entry(source: SemanticallyTypedMonoCatProgram) -> Self {
        let mut session = Self::new(source);
        session.derivation_profile = dimension_acquisition::complete::SelectedProfile::entry();
        session
    }

    fn new(source: SemanticallyTypedMonoCatProgram) -> Self {
        Self {
            source,
            source_mode: PrivateI2paSourceModeV1::Production,
            derivation_profile: dimension_acquisition::complete::SelectedProfile::default(),
            limits: I2paLimitsV1::default(),
            injected_failure: None,
            #[cfg(test)]
            diagnostic: None,
            #[cfg(test)]
            neutral: None,
            #[cfg(test)]
            terminal: None,
            #[cfg(test)]
            acquisition: None,
            #[cfg(test)]
            reservation: None,
            #[cfg(test)]
            reservation_observation: None,
        }
    }

    #[cfg(test)]
    fn fixture(
        source: SemanticallyTypedMonoCatProgram,
        ordinals: BTreeMap<DefId, u32>,
        limits: I2paLimitsV1,
        injected_failure: Option<I2paFailureStageV1>,
    ) -> Self {
        Self {
            source,
            source_mode: PrivateI2paSourceModeV1::Fixture(ordinals),
            derivation_profile: dimension_acquisition::complete::SelectedProfile::default(),
            limits,
            injected_failure,
            diagnostic: None,
            neutral: None,
            terminal: None,
            acquisition: None,
            reservation: None,
            reservation_observation: None,
        }
    }
}

#[derive(Debug)]
struct PreparedAuthorityWithoutSourceV1 {
    eligible: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    binding: CallableSourceBehaviorBindingV1,
    adjuncts: PrivateI2paValidationAdjunctsV1,
}

#[derive(Debug)]
struct RejectedAuthorityWithoutSourceV1 {
    stage: I2paFailureStageV1,
    error: I2paErrorV1,
    // One moved authority, not a second owner population. Keep the uncommon
    // blocked payload off every Result error slot in the staged constructors.
    // The original outer rejection representation is restored on return.
    blocked: Option<Box<SealedBlockedCallableTopologyV5AuthorityV1>>,
}

fn append_len(bytes: &mut Vec<u8>, len: usize) -> Result<(), I2paErrorV1> {
    bytes.extend_from_slice(
        &u64::try_from(len)
            .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn append_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), I2paErrorV1> {
    append_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn reconstruction_append(
    bytes: &mut Vec<u8>,
    value: &[u8],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn reconstruction_push(
    bytes: &mut Vec<u8>,
    value: u8,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    bytes.push(value);
    Ok(())
}

fn reconstruction_len(
    bytes: &mut Vec<u8>,
    len: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let encoded = u64::try_from(len)
        .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
        .to_le_bytes();
    reconstruction_append(bytes, &encoded, meter)
}

fn reconstruction_bytes(
    bytes: &mut Vec<u8>,
    value: &[u8],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    reconstruction_len(bytes, value.len(), meter)?;
    reconstruction_append(bytes, value, meter)
}

fn framed_size(value: &[u8]) -> Result<usize, I2paErrorV1> {
    8usize
        .checked_add(value.len())
        .ok_or(I2paErrorV1::CanonicalLengthOverflow)
}

fn identity_set_size<T>(
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A canonical output bytes",
        std::iter::once(8).chain(
            values
                .iter()
                .map(|value| framed_size(identity(value)))
                .collect::<Result<Vec<_>, _>>()?,
        ),
    )
}

fn exact_source_payload_size(
    source: &EligibleTopologyRootV1,
    transport: Option<&[u8]>,
    forms: Option<&[u8]>,
) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A canonical output bytes",
        [
            4,
            4,
            1,
            framed_size(source.canonical_bytes())?,
            transport.map(framed_size).transpose()?.unwrap_or(0),
            forms.map(framed_size).transpose()?.unwrap_or(0),
        ],
    )
}

fn checked_sum(
    resource: &'static str,
    values: impl IntoIterator<Item = usize>,
) -> Result<usize, I2paErrorV1> {
    values.into_iter().try_fold(0usize, |total, value| {
        total
            .checked_add(value)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(resource))
    })
}

fn sort_work(len: usize) -> Result<usize, I2paErrorV1> {
    if len < 2 {
        return Ok(len);
    }
    let rounds = usize::BITS as usize - (len - 1).leading_zeros() as usize;
    len.checked_mul(rounds)
        .and_then(|value| value.checked_add(len))
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A canonical ordering work",
        ))
}

fn i2pa_identity_session() -> I1Session {
    I1Session::new(I1Limits {
        protocol_declarations: 1_048_576,
        protocol_references: 1_048_576,
        parameter_entries: 2_097_152,
        capture_records: 1_048_576,
        canonical_identity_work: 16_777_216,
        aggregate_work: 67_108_864,
        canonical_bytes: 4_294_967_296,
        semantic_depth: 256,
    })
}

fn ensure_strict_identity_order<T>(
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
) -> Result<(), I2paErrorV1> {
    if values
        .windows(2)
        .any(|pair| identity(&pair[0]) >= identity(&pair[1]))
    {
        return Err(I2paErrorV1::NonCanonicalOrder);
    }
    Ok(())
}

fn encode_identity_set<T>(
    bytes: &mut Vec<u8>,
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
) -> Result<(), I2paErrorV1> {
    ensure_strict_identity_order(values, &identity)?;
    append_len(bytes, values.len())?;
    for value in values {
        append_bytes(bytes, identity(value))?;
    }
    Ok(())
}

fn exact_source_payload(
    source: &EligibleTopologyRootV1,
    transport: Option<&[u8]>,
    forms: Option<&[u8]>,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = if forms.is_some() {
        Vec::with_capacity(exact_source_payload_size(source, transport, forms)?)
    } else {
        Vec::new()
    };
    payload.extend_from_slice(&selected_p_schema(source.mode()).to_le_bytes());
    payload.extend_from_slice(&SOURCE_TOPOLOGY_SCHEMA.to_le_bytes());
    payload.push(1 + u8::from(transport.is_some()) + 2 * u8::from(forms.is_some()));
    append_bytes(&mut payload, source.canonical_bytes())?;
    if let Some(bytes) = transport {
        append_bytes(&mut payload, bytes)?;
    }
    if let Some(bytes) = forms {
        append_bytes(&mut payload, bytes)?;
    }
    Ok(payload)
}

fn exact_source_payload_observed(
    source: &EligibleTopologyRootV1,
    transport: Option<&[u8]>,
    forms: Option<&[u8]>,
    meter: &mut I2paMeterV1,
) -> Result<Vec<u8>, I2paErrorV1> {
    if forms.is_some() {
        meter.charge(I2paMeteredResourceV1::ReconstructionWork, 16)?;
    }
    let size = exact_source_payload_size(source, transport, forms)?;
    meter.charge(I2paMeteredResourceV1::CanonicalOutputBytes, size)?;
    meter.charge_aggregate_only(1)?;
    entry_root_read(source.mode(), source.canonical_bytes().len(), meter)?;
    if let Some(forms) = forms {
        meter.charge(I2paMeteredResourceV1::SourceCanonicalBytes, forms.len())?;
        // A distinct buffer from the generated-form projection: authorize its
        // single exact allocation and cleanup before the payload writer runs.
        meter.charge(
            I2paMeteredResourceV1::ReconstructionWork,
            size.checked_mul(2)
                .ok_or(I2paErrorV1::CanonicalLengthOverflow)?,
        )?;
    }
    exact_source_payload(source, transport, forms)
}

fn reconstruct_transport_for_x(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    phase: SourceTransportPeakPhaseV1,
    meter: &mut I2paMeterV1,
) -> Result<Option<Box<[u8]>>, I2paErrorV1> {
    precharge_source_transport_phase(module, eligible, phase, meter)?;
    #[allow(unused_mut)]
    let mut native = || {
        let shadow = &eligible.core.predecessor.shadow;
        let mut observation_failure = None;
        #[allow(unused_mut)]
        let mut project = || {
            source_transport::source_transport_projection_observed(
                module,
                &shadow.owners,
                &shadow.relations.constructions,
                &mut |work, amount| {
                    source_transport_charge(meter, work, amount).map_err(|error| {
                        if observation_failure.is_none() {
                            observation_failure = Some(error);
                        }
                    })
                },
            )
        };
        #[cfg(test)]
        let result = neutral_front_window::mapped_error(
            neutral_front_window::Site::PProjectionChild,
            neutral_front_window::Site::PProjectionChildReturn,
            project,
        );
        #[cfg(not(test))]
        let result = project();
        #[cfg(test)]
        match &result {
            Ok(Some(bytes)) => eprintln!(
                "EI80_P_TRANSPORT phase={phase:?} result=Present bytes={}",
                bytes.len(),
            ),
            Ok(None) => eprintln!("EI80_P_TRANSPORT phase={phase:?} result=Absent"),
            Err(error) => {
                eprintln!("EI80_P_TRANSPORT phase={phase:?} result=Rejected binding={error:?}")
            }
        }
        if let Some(error) = observation_failure {
            return Err(error);
        }
        result.map_err(|error| match error {
            source_transport::BindingError::Overflow => {
                I2paErrorV1::ResourceCounterOverflow("EI80 source transport projection")
            }
            _ => I2paErrorV1::ExactWitnessMismatch,
        })
    };
    #[cfg(test)]
    {
        neutral_front_window::mapped_error(
            neutral_front_window::Site::PProjectionCall,
            neutral_front_window::Site::PProjectionReturn,
            native,
        )
    }
    #[cfg(not(test))]
    {
        native()
    }
}

fn compare_transport_for_x(
    stored: Option<&[u8]>,
    expected: Option<&[u8]>,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    match (stored, expected) {
        (None, None) => Ok(()),
        (Some(stored), Some(expected)) => {
            let amount = checked_sum(
                "EI80 adjunct comparison",
                [1, stored.len().max(expected.len())],
            )?;
            let next = meter
                .source_transport_cost
                .comparison_work
                .checked_add(amount)
                .ok_or(I2paErrorV1::ResourceCounterOverflow(
                    "EI80 adjunct comparison",
                ))?;
            independently_compare_bytes(
                stored,
                expected,
                meter,
                I2paErrorV1::ExactWitnessMismatch,
            )?;
            meter.source_transport_cost.comparison_work = next;
            Ok(())
        }
        _ => Err(I2paErrorV1::ExactWitnessMismatch),
    }
}

fn derive_exact_source_witness(
    module: &MonoCatModule,
    source: &SealedEligibleCallableTopologyV5AuthorityV1,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<ExactCallableTopologyV5SourceWitnessV1, I2paErrorV1> {
    #[cfg(test)]
    let source_transport = neutral_front_window::mapped_error(
        neutral_front_window::Site::PExactTransportCall,
        neutral_front_window::Site::PExactTransportReturn,
        || reconstruct_transport_for_x(module, source, SourceTransportPeakPhaseV1::Exact, meter),
    )?;
    #[cfg(not(test))]
    let source_transport =
        reconstruct_transport_for_x(module, source, SourceTransportPeakPhaseV1::Exact, meter)?;
    let generated_forms = generated_forms::project(module, meter)?;
    let mode = source.core.identity.mode();
    entry_root_validate_precharge(
        mode,
        source.identity.mode(),
        EligibleTopologyRootV1::domain(mode),
        source.identity.canonical_bytes(),
        meter,
    )?;
    source
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;
    entry_root_work(
        mode,
        checked_sum(
            "EntryV1 exact remint input",
            [
                framed_size(source.eligibility_profile.identity.canonical_bytes())?,
                framed_size(source.core.identity.canonical_bytes())?,
                source.eligibility_profile.identity.canonical_bytes().len(),
                source.core.identity.canonical_bytes().len(),
            ],
        )?,
        meter,
    )?;
    let mut expected_source = Vec::new();
    append_bytes(
        &mut expected_source,
        source.eligibility_profile.identity.canonical_bytes(),
    )?;
    append_bytes(&mut expected_source, source.core.identity.canonical_bytes())?;
    let expected_source = match mode {
        EntryDerivationModeV1::Baseline => {
            EligibleTopologyRootV1::mint_session_selected(session, expected_source, mode)?
        }
        EntryDerivationModeV1::EntryV1 => EligibleTopologyRootV1::mint_session_with_meter(
            session,
            expected_source,
            mode,
            entry_root_mint_callback(meter, true, false),
        )?,
    };
    let equality = expected_source
        .canonical_bytes()
        .len()
        .max(source.identity.canonical_bytes().len());
    entry_root_work(
        mode,
        checked_sum("EntryV1 exact root comparison", [equality, equality])?,
        meter,
    )?;
    if expected_source != source.identity
        || expected_source.canonical_bytes() != source.identity.canonical_bytes()
    {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    let payload = exact_source_payload_observed(
        &source.identity,
        source_transport.as_deref(),
        generated_forms.as_deref(),
        meter,
    )?;
    let identity = ExactSourceWitnessRootV1::mint_metered(session, payload, mode, meter, false)?;
    entry_root_copy(mode, source.identity.canonical_bytes().len(), meter)?;
    Ok(ExactCallableTopologyV5SourceWitnessV1 {
        source_identity: source.identity.clone(),
        source_transport,
        generated_forms,
        identity,
    })
}

fn project_owners(
    core: &PrivateCallableTopologyV5AssemblyCore,
    meter: &mut I2paMeterV1,
) -> Result<Box<[StableCallableOwnerDefinitionIdentityV5]>, I2paErrorV1> {
    #[cfg(test)]
    if let Some(h) = &meter.neutral {
        h.producer(4);
    }
    meter.charge(
        I2paMeteredResourceV1::Owners,
        core.predecessor.shadow.owners.len(),
    )?;
    meter.precharge_sort(core.predecessor.shadow.owners.len())?;
    let mut owners = core
        .predecessor
        .shadow
        .owners
        .values()
        .cloned()
        .collect::<Vec<_>>();
    owners.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
    ensure_strict_identity_order(&owners, |value| value.canonical_bytes())?;
    Ok(owners.into_boxed_slice())
}

fn project_occurrences(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
    meter: &mut I2paMeterV1,
) -> Result<Box<[BehaviorCallOccurrenceV1]>, I2paErrorV1> {
    #[cfg(test)]
    if let Some(h) = &meter.neutral {
        h.producer(136);
    }
    meter.charge(I2paMeteredResourceV1::Occurrences, core.occurrences.len())?;
    meter.charge(
        I2paMeteredResourceV1::PathComponents,
        core.occurrences
            .iter()
            .try_fold(0usize, |total, occurrence| {
                let paths = occurrence
                    .structural_path
                    .len()
                    .checked_add(
                        occurrence
                            .callback_component_path
                            .as_deref()
                            .map_or(0, <[u16]>::len),
                    )
                    .ok_or(I2paErrorV1::ResourceCounterOverflow(
                        "I2-P-A path components",
                    ))?;
                total
                    .checked_add(paths)
                    .ok_or(I2paErrorV1::ResourceCounterOverflow(
                        "I2-P-A path components",
                    ))
            })?,
    )?;
    meter.precharge_sort(core.occurrences.len())?;
    let iterator: Box<dyn Iterator<Item = &LanguageCallOccurrenceV5>> = if reverse {
        Box::new(core.occurrences.iter().rev())
    } else {
        Box::new(core.occurrences.iter())
    };
    let mut result = iterator
        .map(|occurrence| BehaviorCallOccurrenceV1 {
            source_owner: occurrence.source_owner.clone(),
            structural_path: occurrence.structural_path.clone(),
            kind: occurrence.kind,
            callback_component_path: occurrence.callback_component_path.clone(),
            source_identity: occurrence.identity.clone(),
        })
        .collect::<Vec<_>>();
    result.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&result, |value| value.source_identity.canonical_bytes())?;
    for occurrence in &result {
        let callback_ok = match occurrence.kind {
            CallableLanguageCallSiteKindV5::OptionTraversalCallback
            | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
                occurrence.callback_component_path.is_some()
            }
            CallableLanguageCallSiteKindV5::ApplyStatic
            | CallableLanguageCallSiteKindV5::TailCallToDefinition
            | CallableLanguageCallSiteKindV5::TailSelfRecurrence
            | CallableLanguageCallSiteKindV5::CurrentClosureInvocation
            | CallableLanguageCallSiteKindV5::OrdinaryIndirectEval => {
                occurrence.callback_component_path.is_none()
            }
        };
        if !callback_ok {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
    }
    Ok(result.into_boxed_slice())
}

type BehaviorRelationsV1 = (
    Box<[BehaviorDirectRelationV1]>,
    Box<[BehaviorCandidateRelationV1]>,
    Box<[BehaviorOpenDependencyV1]>,
);

fn project_relations(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
    meter: &mut I2paMeterV1,
) -> Result<BehaviorRelationsV1, I2paErrorV1> {
    #[cfg(test)]
    if let Some(h) = &meter.neutral {
        h.producer(48);
    }
    meter.charge(
        I2paMeteredResourceV1::ConcreteRelations,
        core.direct_edges
            .len()
            .checked_add(core.candidate_edges.len())
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A concrete relations",
            ))?,
    )?;
    meter.charge(
        I2paMeteredResourceV1::OpenDependencies,
        core.open_dependencies.len(),
    )?;
    for len in [
        core.direct_edges.len(),
        core.candidate_edges.len(),
        core.open_dependencies.len(),
    ] {
        meter.precharge_sort(len)?;
    }
    let mut direct = core
        .direct_edges
        .iter()
        .map(|edge| BehaviorDirectRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    let mut candidate = core
        .candidate_edges
        .iter()
        .map(|edge| BehaviorCandidateRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            ordinal: edge.ordinal,
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    let mut open = core
        .open_dependencies
        .iter()
        .map(|dependency| BehaviorOpenDependencyV1 {
            occurrence: dependency.occurrence.clone(),
            source_owner: dependency.source_owner.clone(),
            semantic_protocol: dependency.semantic_protocol.clone(),
            kind: dependency.kind,
            source_identity: dependency.identity.clone(),
        })
        .collect::<Vec<_>>();
    if reverse {
        direct.reverse();
        candidate.reverse();
        open.reverse();
    }
    direct.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    candidate.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    open.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&direct, |value| value.source_identity.canonical_bytes())?;
    ensure_strict_identity_order(&candidate, |value| value.source_identity.canonical_bytes())?;
    ensure_strict_identity_order(&open, |value| value.source_identity.canonical_bytes())?;
    Ok((
        direct.into_boxed_slice(),
        candidate.into_boxed_slice(),
        open.into_boxed_slice(),
    ))
}

fn project_iterations(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
    meter: &mut I2paMeterV1,
) -> Result<Box<[BehaviorIterationV1]>, I2paErrorV1> {
    #[cfg(test)]
    if let Some(h) = &meter.neutral {
        h.producer(192);
    }
    meter.charge(I2paMeteredResourceV1::Iterations, core.iterations.len())?;
    meter.charge(
        I2paMeteredResourceV1::PathComponents,
        core.iterations
            .iter()
            .try_fold(0usize, |total, iteration| {
                total.checked_add(iteration.occurrence_path.len()).ok_or(
                    I2paErrorV1::ResourceCounterOverflow("I2-P-A path components"),
                )
            })?,
    )?;
    meter.precharge_sort(core.iterations.len())?;
    let mut iterations = core
        .iterations
        .iter()
        .map(|iteration| BehaviorIterationV1 {
            owner: iteration.owner.clone(),
            occurrence_path: iteration.occurrence_path.clone(),
            capture_components: iteration.capture_components,
            source_identity: iteration.identity.clone(),
        })
        .collect::<Vec<_>>();
    if reverse {
        iterations.reverse();
    }
    iterations.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&iterations, |value| value.source_identity.canonical_bytes())?;
    Ok(iterations.into_boxed_slice())
}

fn project_scc_records(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
    meter: &mut I2paMeterV1,
) -> Result<Box<[BehaviorSccRecordProjectionV1]>, I2paErrorV1> {
    #[cfg(test)]
    if let Some(h) = &meter.neutral {
        h.producer(768);
    }
    let reference_count = core
        .scc_authority
        .records
        .iter()
        .try_fold(0usize, |total, record| {
            checked_sum(
                "I2-P-A SCC references",
                [
                    total,
                    record.internal_references.len(),
                    record.external_references.len(),
                    record.open_references.len(),
                ],
            )
        })?;
    meter.charge(
        I2paMeteredResourceV1::SccRecords,
        core.scc_authority.records.len(),
    )?;
    meter.charge(I2paMeteredResourceV1::SccReferences, reference_count)?;
    meter.precharge_sort(core.scc_authority.records.len())?;
    let iterator: Box<dyn Iterator<Item = &CanonicalCallableSccRecordV5>> = if reverse {
        Box::new(core.scc_authority.records.iter().rev())
    } else {
        Box::new(core.scc_authority.records.iter())
    };
    let mut records = iterator
        .map(|record| BehaviorSccRecordProjectionV1 {
            completeness: record.completeness,
            members: record.members.clone(),
            internal_references: record.internal_references.clone(),
            external_references: record.external_references.clone(),
            open_references: record.open_references.clone(),
            source_identity: record.identity.clone(),
        })
        .collect::<Vec<_>>();
    records.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&records, |value| value.source_identity.canonical_bytes())?;
    Ok(records.into_boxed_slice())
}

fn behavior_payload(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    iterations: &[BehaviorIterationV1],
    graph: &StableLanguageCallGraphIdentityV5,
    scc_records: &[BehaviorSccRecordProjectionV1],
    condensation: &StableCondensationAuthorityIdentityV5,
    scc_authority: &StableCallableSccAuthorityIdentityV5,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&BEHAVIOR_WITNESS_SCHEMA.to_le_bytes());
    payload.extend_from_slice(&SOURCE_TOPOLOGY_SCHEMA.to_le_bytes());
    payload.push(BEHAVIOR_PROJECTION_RULE);
    payload.push(0x01);
    encode_identity_set(&mut payload, owners, |value| value.canonical_bytes())?;
    payload.push(0x02);
    encode_identity_set(&mut payload, occurrences, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x03);
    encode_identity_set(&mut payload, direct, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x04);
    encode_identity_set(&mut payload, candidate, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x05);
    encode_identity_set(&mut payload, open, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x06);
    encode_identity_set(&mut payload, iterations, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x07);
    append_bytes(&mut payload, graph.canonical_bytes())?;
    payload.push(0x08);
    encode_identity_set(&mut payload, scc_records, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x09);
    append_bytes(&mut payload, condensation.canonical_bytes())?;
    payload.push(0x0a);
    append_bytes(&mut payload, scc_authority.canonical_bytes())?;
    Ok(payload)
}

fn independently_encode_exact_source(
    source: &EligibleTopologyRootV1,
    transport: Option<&[u8]>,
    forms: Option<&[u8]>,
    meter: &mut I2paMeterV1,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut bytes = Vec::new();
    reconstruction_append(
        &mut bytes,
        &selected_p_schema(source.mode()).to_le_bytes(),
        meter,
    )?;
    reconstruction_append(&mut bytes, &5u32.to_le_bytes(), meter)?;
    let tag = match (transport.is_some(), forms.is_some()) {
        (false, false) => 1,
        (true, false) => 2,
        (false, true) => 3,
        (true, true) => 4,
    };
    reconstruction_push(&mut bytes, tag, meter)?;
    reconstruction_bytes(&mut bytes, source.canonical_bytes(), meter)?;
    if let Some(transport) = transport {
        reconstruction_bytes(&mut bytes, transport, meter)?;
    }
    if let Some(forms) = forms {
        reconstruction_bytes(&mut bytes, forms, meter)?;
    }
    Ok(bytes)
}

fn independently_encode_identity_section<T>(
    bytes: &mut Vec<u8>,
    tag: u8,
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if values
        .windows(2)
        .any(|pair| identity(&pair[0]) >= identity(&pair[1]))
    {
        return Err(I2paErrorV1::NonCanonicalOrder);
    }
    reconstruction_push(bytes, tag, meter)?;
    reconstruction_len(bytes, values.len(), meter)?;
    for value in values.iter() {
        reconstruction_bytes(bytes, identity(value), meter)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn independently_encode_behavior(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    iterations: &[BehaviorIterationV1],
    graph: &StableLanguageCallGraphIdentityV5,
    scc_records: &[BehaviorSccRecordProjectionV1],
    condensation: &StableCondensationAuthorityIdentityV5,
    scc_authority: &StableCallableSccAuthorityIdentityV5,
    meter: &mut I2paMeterV1,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut bytes = Vec::new();
    reconstruction_append(&mut bytes, &1u32.to_le_bytes(), meter)?;
    reconstruction_append(&mut bytes, &5u32.to_le_bytes(), meter)?;
    reconstruction_push(&mut bytes, 1, meter)?;
    independently_encode_identity_section(
        &mut bytes,
        0x01,
        owners,
        |value| value.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_section(
        &mut bytes,
        0x02,
        occurrences,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_section(
        &mut bytes,
        0x03,
        direct,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_section(
        &mut bytes,
        0x04,
        candidate,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_section(
        &mut bytes,
        0x05,
        open,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_section(
        &mut bytes,
        0x06,
        iterations,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    reconstruction_push(&mut bytes, 0x07, meter)?;
    reconstruction_bytes(&mut bytes, graph.canonical_bytes(), meter)?;
    independently_encode_identity_section(
        &mut bytes,
        0x08,
        scc_records,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    reconstruction_push(&mut bytes, 0x09, meter)?;
    reconstruction_bytes(&mut bytes, condensation.canonical_bytes(), meter)?;
    reconstruction_push(&mut bytes, 0x0a, meter)?;
    reconstruction_bytes(&mut bytes, scc_authority.canonical_bytes(), meter)?;
    Ok(bytes)
}

#[allow(clippy::too_many_arguments)]
fn behavior_payload_size(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    iterations: &[BehaviorIterationV1],
    graph: &StableLanguageCallGraphIdentityV5,
    scc_records: &[BehaviorSccRecordProjectionV1],
    condensation: &StableCondensationAuthorityIdentityV5,
    scc_authority: &StableCallableSccAuthorityIdentityV5,
) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A canonical output bytes",
        [
            4,
            4,
            1,
            1,
            identity_set_size(owners, |value| value.canonical_bytes())?,
            1,
            identity_set_size(occurrences, |value| value.source_identity.canonical_bytes())?,
            1,
            identity_set_size(direct, |value| value.source_identity.canonical_bytes())?,
            1,
            identity_set_size(candidate, |value| value.source_identity.canonical_bytes())?,
            1,
            identity_set_size(open, |value| value.source_identity.canonical_bytes())?,
            1,
            identity_set_size(iterations, |value| value.source_identity.canonical_bytes())?,
            1,
            framed_size(graph.canonical_bytes())?,
            1,
            identity_set_size(scc_records, |value| value.source_identity.canonical_bytes())?,
            1,
            framed_size(condensation.canonical_bytes())?,
            1,
            framed_size(scc_authority.canonical_bytes())?,
        ],
    )
}

fn validate_relation_partition(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    meter.charge_aggregate_only(checked_sum(
        "I2-P-A relation validation work",
        [
            owners.len(),
            occurrences.len(),
            direct.len(),
            candidate.len(),
            open.len(),
        ],
    )?)?;
    let owner_set = owners
        .iter()
        .map(|owner| owner.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>();
    let occurrence_by_id = occurrences
        .iter()
        .map(|occurrence| {
            (
                occurrence.source_identity.canonical_bytes().to_vec(),
                occurrence,
            )
        })
        .collect::<BTreeMap<_, _>>();
    if occurrence_by_id.len() != occurrences.len() {
        return Err(I2paErrorV1::DuplicateRecord);
    }
    let mut direct_count = BTreeMap::<Vec<u8>, usize>::new();
    let mut open_count = BTreeMap::<Vec<u8>, usize>::new();
    let mut candidates = BTreeMap::<Vec<u8>, Vec<(u32, Vec<u8>)>>::new();
    for edge in direct {
        if !owner_set.contains(edge.source_owner.canonical_bytes())
            || !owner_set.contains(edge.target_owner.canonical_bytes())
        {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(edge.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if !occurrence.kind.direct() || occurrence.source_owner != edge.source_owner {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        *direct_count
            .entry(edge.occurrence.canonical_bytes().to_vec())
            .or_default() += 1;
    }
    for edge in candidate {
        if !owner_set.contains(edge.source_owner.canonical_bytes())
            || !owner_set.contains(edge.target_owner.canonical_bytes())
        {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(edge.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if occurrence.kind.direct() || occurrence.source_owner != edge.source_owner {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        candidates
            .entry(edge.occurrence.canonical_bytes().to_vec())
            .or_default()
            .push((edge.ordinal, edge.target_owner.canonical_bytes().to_vec()));
    }
    for dependency in open {
        if !owner_set.contains(dependency.source_owner.canonical_bytes()) {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(dependency.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if occurrence.kind != dependency.kind
            || occurrence.kind.direct()
            || occurrence.source_owner != dependency.source_owner
        {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        *open_count
            .entry(dependency.occurrence.canonical_bytes().to_vec())
            .or_default() += 1;
    }
    for (identity, occurrence) in occurrence_by_id {
        let direct = direct_count.get(&identity).copied().unwrap_or(0);
        let open = open_count.get(&identity).copied().unwrap_or(0);
        let mut arms = candidates.remove(&identity).unwrap_or_default();
        let classes =
            usize::from(direct != 0) + usize::from(open != 0) + usize::from(!arms.is_empty());
        if classes != 1 || direct > 1 || open > 1 {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        if !arms.is_empty() {
            meter.precharge_sort(arms.len())?;
            arms.sort();
            let expected_len =
                u32::try_from(arms.len()).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?;
            let mut targets = BTreeSet::new();
            for (expected, (ordinal, target)) in (0..expected_len).zip(arms) {
                if ordinal != expected || !targets.insert(target) {
                    return Err(I2paErrorV1::InvalidDenseCandidateOrdinals);
                }
            }
        }
        let callback_ok = match occurrence.kind {
            CallableLanguageCallSiteKindV5::OptionTraversalCallback
            | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
                occurrence.callback_component_path.is_some()
            }
            _ => occurrence.callback_component_path.is_none(),
        };
        if !callback_ok {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
    }
    if !candidates.is_empty() {
        return Err(I2paErrorV1::ExtraRecord);
    }
    Ok(())
}

fn validate_graph_commitment(
    core: &PrivateCallableTopologyV5AssemblyCore,
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let validation_work = checked_sum(
        "I2-P-A graph validation work",
        [
            identity_set_size(owners, |value| value.canonical_bytes())?,
            identity_set_size(occurrences, |value| value.source_identity.canonical_bytes())?,
            identity_set_size(direct, |value| value.source_identity.canonical_bytes())?,
            identity_set_size(candidate, |value| value.source_identity.canonical_bytes())?,
            identity_set_size(open, |value| value.source_identity.canonical_bytes())?,
            core.graph_identity.canonical_bytes().len(),
            1,
        ],
    )?;
    meter.charge_aggregate_only(validation_work)?;
    let mut payload = Vec::new();
    encode_identity_set(&mut payload, owners, |value| value.canonical_bytes())?;
    encode_identity_set(&mut payload, occurrences, |value| {
        value.source_identity.canonical_bytes()
    })?;
    encode_identity_set(&mut payload, direct, |value| {
        value.source_identity.canonical_bytes()
    })?;
    encode_identity_set(&mut payload, candidate, |value| {
        value.source_identity.canonical_bytes()
    })?;
    encode_identity_set(&mut payload, open, |value| {
        value.source_identity.canonical_bytes()
    })?;
    let expected = StableLanguageCallGraphIdentityV5::mint(session, payload)?;
    if expected != core.graph_identity
        || expected.canonical_bytes() != core.graph_identity.canonical_bytes()
    {
        return Err(I2paErrorV1::GraphMismatch);
    }
    Ok(())
}

fn validate_scc_projection(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    projected: &[BehaviorSccRecordProjectionV1],
    core: &PrivateCallableTopologyV5AssemblyCore,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    meter.charge_aggregate_only(checked_sum(
        "I2-P-A SCC validation work",
        std::iter::once(owners.len()).chain(projected.iter().map(|record| {
            record.members.len()
                + record.internal_references.len()
                + record.external_references.len()
                + record.open_references.len()
        })),
    )?)?;
    if projected.len() != core.scc_authority.records.len() {
        return Err(I2paErrorV1::SccOrCondensationMismatch);
    }
    let mut retained_owners = Vec::new();
    for (projection, source) in projected.iter().zip(core.scc_authority.records.iter()) {
        if projection.completeness != source.completeness
            || projection.members != source.members
            || projection.internal_references != source.internal_references
            || projection.external_references != source.external_references
            || projection.open_references != source.open_references
            || projection.source_identity != source.identity
            || projection.source_identity.canonical_bytes() != source.identity.canonical_bytes()
        {
            return Err(I2paErrorV1::SccOrCondensationMismatch);
        }
        retained_owners.extend(
            projection
                .members
                .iter()
                .map(|owner| owner.canonical_bytes().to_vec()),
        );
    }
    retained_owners.sort();
    let expected = owners
        .iter()
        .map(|owner| owner.canonical_bytes().to_vec())
        .collect::<Vec<_>>();
    if retained_owners != expected
        || retained_owners.windows(2).any(|pair| pair[0] == pair[1])
        || core.scc_authority.graph != core.graph_identity
    {
        return Err(I2paErrorV1::SccOrCondensationMismatch);
    }
    core.scc_authority.identity.validate()?;
    core.scc_authority.condensation.identity.validate()?;
    Ok(())
}

#[derive(Debug)]
struct BehaviorWitnessAssemblyV1 {
    owners: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    occurrences: Box<[BehaviorCallOccurrenceV1]>,
    direct_relations: Box<[BehaviorDirectRelationV1]>,
    candidate_relations: Box<[BehaviorCandidateRelationV1]>,
    open_dependencies: Box<[BehaviorOpenDependencyV1]>,
    iterations: Box<[BehaviorIterationV1]>,
    scc_records: Box<[BehaviorSccRecordProjectionV1]>,
}

impl BehaviorWitnessAssemblyV1 {
    fn empty() -> Box<Self> {
        Box::new(Self {
            owners: Box::default(),
            occurrences: Box::default(),
            direct_relations: Box::default(),
            candidate_relations: Box::default(),
            open_dependencies: Box::default(),
            iterations: Box::default(),
            scc_records: Box::default(),
        })
    }
}

fn assemble_behavior_relations_v1(
    core: &PrivateCallableTopologyV5AssemblyCore,
    state: &mut BehaviorWitnessAssemblyV1,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let (direct, candidate, open) = project_relations(core, false, meter)?;
    validate_relation_partition(
        &state.owners,
        &state.occurrences,
        &direct,
        &candidate,
        &open,
        meter,
    )?;
    state.direct_relations = direct;
    state.candidate_relations = candidate;
    state.open_dependencies = open;
    Ok(())
}

fn assemble_behavior_graph_v1(
    core: &PrivateCallableTopologyV5AssemblyCore,
    state: &BehaviorWitnessAssemblyV1,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    validate_graph_commitment(
        core,
        &state.owners,
        &state.occurrences,
        &state.direct_relations,
        &state.candidate_relations,
        &state.open_dependencies,
        session,
        meter,
    )
}

fn assemble_behavior_scc_v1(
    core: &PrivateCallableTopologyV5AssemblyCore,
    state: &mut BehaviorWitnessAssemblyV1,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let records = project_scc_records(core, false, meter)?;
    validate_scc_projection(&state.owners, &records, core, meter)?;
    state.scc_records = records;
    Ok(())
}

fn finish_behavior_witness_v1(
    core: &PrivateCallableTopologyV5AssemblyCore,
    state: Box<BehaviorWitnessAssemblyV1>,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<Box<CallableBehaviorTopologyWitnessV1>, I2paErrorV1> {
    let payload_size = behavior_payload_size(
        &state.owners,
        &state.occurrences,
        &state.direct_relations,
        &state.candidate_relations,
        &state.open_dependencies,
        &state.iterations,
        &core.graph_identity,
        &state.scc_records,
        &core.scc_authority.condensation.identity,
        &core.scc_authority.identity,
    )?;
    meter.charge(I2paMeteredResourceV1::CanonicalOutputBytes, payload_size)?;
    meter.charge_aggregate_only(1)?;
    let payload = behavior_payload(
        &state.owners,
        &state.occurrences,
        &state.direct_relations,
        &state.candidate_relations,
        &state.open_dependencies,
        &state.iterations,
        &core.graph_identity,
        &state.scc_records,
        &core.scc_authority.condensation.identity,
        &core.scc_authority.identity,
    )?;
    let identity = StableCallableBehaviorTopologyWitnessIdentityV1::mint(session, payload)?;
    let BehaviorWitnessAssemblyV1 {
        owners,
        occurrences,
        direct_relations,
        candidate_relations,
        open_dependencies,
        iterations,
        scc_records,
    } = *state;
    Ok(Box::new(CallableBehaviorTopologyWitnessV1 {
        owners,
        occurrences,
        direct_relations,
        candidate_relations,
        open_dependencies,
        iterations,
        graph: core.graph_identity.clone(),
        scc_records,
        condensation: core.scc_authority.condensation.clone(),
        scc_authority: core.scc_authority.identity.clone(),
        identity,
    }))
}

fn derive_behavior_witness_staged(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<Box<CallableBehaviorTopologyWitnessV1>, RejectedAuthorityWithoutSourceV1> {
    let mut state = BehaviorWitnessAssemblyV1::empty();
    state.owners = project_owners(core, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorOwnerProjection, error))?;
    injected(
        requested_failure,
        I2paFailureStageV1::BehaviorOwnerProjection,
    )?;

    state.occurrences = project_occurrences(core, false, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorOccurrenceProjection, error))?;
    injected(
        requested_failure,
        I2paFailureStageV1::BehaviorOccurrenceProjection,
    )?;

    assemble_behavior_relations_v1(core, &mut state, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorRelationProjection, error))?;
    injected(
        requested_failure,
        I2paFailureStageV1::BehaviorRelationProjection,
    )?;

    state.iterations = project_iterations(core, false, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorIterationProjection, error))?;
    injected(
        requested_failure,
        I2paFailureStageV1::BehaviorIterationProjection,
    )?;

    assemble_behavior_graph_v1(core, &state, session, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorGraphValidation, error))?;
    injected(
        requested_failure,
        I2paFailureStageV1::BehaviorGraphValidation,
    )?;

    assemble_behavior_scc_v1(core, &mut state, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorSccValidation, error))?;
    injected(requested_failure, I2paFailureStageV1::BehaviorSccValidation)?;

    let witness = finish_behavior_witness_v1(core, state, session, meter)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorWitnessConstruction, error))?;
    injected(
        requested_failure,
        I2paFailureStageV1::BehaviorWitnessConstruction,
    )?;
    Ok(witness)
}

fn derive_binding(
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<CallableSourceBehaviorBindingV1, I2paErrorV1> {
    let mode = exact.source_identity.mode();
    entry_root_validate_precharge(
        mode,
        exact.identity.mode(),
        ExactSourceWitnessRootV1::domain(mode),
        exact.identity.canonical_bytes(),
        meter,
    )?;
    exact.identity.validate_for(mode)?;
    let payload_size = checked_sum(
        "I2-P-A canonical output bytes",
        [
            4,
            framed_size(exact.identity.canonical_bytes())?,
            framed_size(behavior.identity.canonical_bytes())?,
        ],
    )?;
    meter.charge(I2paMeteredResourceV1::CanonicalOutputBytes, payload_size)?;
    meter.charge_aggregate_only(1)?;
    let mut payload = Vec::new();
    entry_root_read(mode, exact.identity.canonical_bytes().len(), meter)?;
    payload.extend_from_slice(&selected_p_schema(mode).to_le_bytes());
    append_bytes(&mut payload, exact.identity.canonical_bytes())?;
    append_bytes(&mut payload, behavior.identity.canonical_bytes())?;
    let identity = SourceBehaviorBindingRootV1::mint_metered(session, payload, mode, meter, false)?;
    entry_root_copy(mode, exact.identity.canonical_bytes().len(), meter)?;
    Ok(CallableSourceBehaviorBindingV1 {
        exact_source: exact.identity.clone(),
        behavior: behavior.identity.clone(),
        identity,
    })
}

fn ordinal_bytes(ordinal: usize) -> Result<Box<[u8]>, I2paErrorV1> {
    Ok(u32::try_from(ordinal)
        .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
        .to_le_bytes()
        .to_vec()
        .into_boxed_slice())
}

fn authoritative_index_entries(
    witness: &CallableBehaviorTopologyWitnessV1,
    meter: &mut I2paMeterV1,
) -> Result<Box<[I2paDerivedIndexEntryV1]>, I2paErrorV1> {
    #[cfg(test)]
    if let Some(h) = &meter.neutral {
        h.producer(1024);
    }
    let scc_member_count = checked_sum(
        "I2-P-A index lookup work",
        witness
            .scc_records
            .iter()
            .map(|record| record.members.len()),
    )?;
    let entry_count = checked_sum(
        "I2-P-A derived-index entries",
        [
            witness.owners.len(),
            witness.occurrences.len(),
            witness.direct_relations.len(),
            witness.candidate_relations.len(),
            witness.open_dependencies.len(),
            witness.iterations.len(),
            witness.scc_records.len(),
            witness.owners.len(),
            witness.owners.len(),
        ],
    )?;
    meter.charge(I2paMeteredResourceV1::DerivedIndexEntries, entry_count)?;
    meter.charge_aggregate_only(checked_sum(
        "I2-P-A index lookup work",
        [
            witness.owners.len(),
            witness.occurrences.len(),
            scc_member_count,
        ],
    )?)?;
    let mut entries = Vec::with_capacity(entry_count);
    for (section, values) in [
        (
            1,
            witness
                .owners
                .iter()
                .map(|value| value.canonical_bytes())
                .collect::<Vec<_>>(),
        ),
        (
            2,
            witness
                .occurrences
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            3,
            witness
                .direct_relations
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            4,
            witness
                .candidate_relations
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            5,
            witness
                .open_dependencies
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            6,
            witness
                .iterations
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            7,
            witness
                .scc_records
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
    ] {
        for (ordinal, value) in values.into_iter().enumerate() {
            entries.push(I2paDerivedIndexEntryV1 {
                section,
                key: value.into(),
                values: Box::new([ordinal_bytes(ordinal)?]),
            });
        }
    }
    let mut scc_by_owner = BTreeMap::<Vec<u8>, Box<[u8]>>::new();
    for record in witness.scc_records.iter() {
        for owner in record.members.iter() {
            if scc_by_owner
                .insert(
                    owner.canonical_bytes().to_vec(),
                    record.source_identity.canonical_bytes().into(),
                )
                .is_some()
            {
                return Err(I2paErrorV1::DuplicateRecord);
            }
        }
    }
    let mut occurrences_by_owner = witness
        .owners
        .iter()
        .map(|owner| (owner.canonical_bytes().to_vec(), Vec::new()))
        .collect::<BTreeMap<_, Vec<Box<[u8]>>>>();
    if occurrences_by_owner.len() != witness.owners.len() {
        return Err(I2paErrorV1::DuplicateRecord);
    }
    for occurrence in witness.occurrences.iter() {
        occurrences_by_owner
            .get_mut(occurrence.source_owner.canonical_bytes())
            .ok_or(I2paErrorV1::ForeignRecord)?
            .push(occurrence.source_identity.canonical_bytes().into());
    }
    for owner in witness.owners.iter() {
        let key = owner.canonical_bytes().to_vec();
        let scc = scc_by_owner.get(&key).ok_or(I2paErrorV1::MissingRecord)?;
        entries.push(I2paDerivedIndexEntryV1 {
            section: 8,
            key: key.clone().into_boxed_slice(),
            values: Box::new([scc.clone()]),
        });
        let values = occurrences_by_owner
            .remove(&key)
            .ok_or(I2paErrorV1::MissingRecord)?;
        entries.push(I2paDerivedIndexEntryV1 {
            section: 9,
            key: key.into_boxed_slice(),
            values: values.into_boxed_slice(),
        });
    }
    if !occurrences_by_owner.is_empty() || scc_by_owner.len() != witness.owners.len() {
        return Err(I2paErrorV1::ExtraRecord);
    }
    meter.precharge_sort(entries.len())?;
    entries.sort();
    if entries.windows(2).any(|pair| {
        pair[0].section == pair[1].section && pair[0].key.as_ref() == pair[1].key.as_ref()
    }) || entries.iter().any(|entry| {
        entry
            .values
            .windows(2)
            .any(|pair| pair[0].as_ref() >= pair[1].as_ref())
    }) {
        return Err(I2paErrorV1::DuplicateRecord);
    }
    Ok(entries.into_boxed_slice())
}

fn encode_indexes(entries: &[I2paDerivedIndexEntryV1]) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = INDEX_SCHEMA.to_le_bytes().to_vec();
    let mut cursor = 0usize;
    for section in 1u8..=9 {
        payload.push(section);
        let start = cursor;
        while cursor < entries.len() && entries[cursor].section == section {
            cursor += 1;
        }
        append_len(&mut payload, cursor - start)?;
        for entry in &entries[start..cursor] {
            append_bytes(&mut payload, &entry.key)?;
            append_len(&mut payload, entry.values.len())?;
            for value in entry.values.iter() {
                append_bytes(&mut payload, value)?;
            }
        }
    }
    if cursor != entries.len() {
        return Err(I2paErrorV1::DerivedIndexMismatch);
    }
    Ok(payload)
}

fn independently_encode_indexes(
    entries: &[I2paDerivedIndexEntryV1],
    meter: &mut I2paMeterV1,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut bytes = Vec::new();
    reconstruction_append(&mut bytes, &1u32.to_le_bytes(), meter)?;
    let mut cursor = 0usize;
    for tag in 1u8..=9 {
        reconstruction_push(&mut bytes, tag, meter)?;
        let first = cursor;
        while cursor < entries.len() && entries[cursor].section == tag {
            cursor += 1;
        }
        reconstruction_len(&mut bytes, cursor - first, meter)?;
        for entry in entries[first..cursor].iter() {
            reconstruction_bytes(&mut bytes, &entry.key, meter)?;
            reconstruction_len(&mut bytes, entry.values.len(), meter)?;
            for value in entry.values.iter() {
                reconstruction_bytes(&mut bytes, value, meter)?;
            }
        }
    }
    if cursor != entries.len() {
        return Err(I2paErrorV1::DerivedIndexMismatch);
    }
    Ok(bytes)
}

fn index_payload_size(entries: &[I2paDerivedIndexEntryV1]) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A canonical output bytes",
        std::iter::once(4 + 9 * (1 + 8)).chain(
            entries
                .iter()
                .map(|entry| {
                    #[cfg(test)]
                    neutral_diagnostic::ea_context::with_route(|handle| {
                        handle.physical(
                            neutral_physical::Role::OwnedByteBox,
                            neutral_physical::Sample::byte_box(
                                &entry.key,
                                neutral_physical::NATIVE | neutral_physical::OUTPUT,
                            ),
                        );
                    });
                    checked_sum(
                        "I2-P-A canonical output bytes",
                        std::iter::once(framed_size(&entry.key)? + 8).chain(
                            entry
                                .values
                                .iter()
                                .map(|value| {
                                    #[cfg(test)]
                                    neutral_diagnostic::ea_context::with_route(|handle| {
                                        handle.physical(
                                            neutral_physical::Role::OwnedByteBox,
                                            neutral_physical::Sample::byte_box(
                                                value,
                                                neutral_physical::NATIVE | neutral_physical::OUTPUT,
                                            ),
                                        );
                                    });
                                    framed_size(value)
                                })
                                .collect::<Result<Vec<_>, _>>()?,
                        ),
                    )
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
    )
}

fn derive_indexes(
    witness: &CallableBehaviorTopologyWitnessV1,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<PrivateI2paDerivedIndexesV1, I2paErrorV1> {
    let entries = authoritative_index_entries(witness, meter)?;
    meter.charge(
        I2paMeteredResourceV1::CanonicalOutputBytes,
        index_payload_size(&entries)?,
    )?;
    meter.charge_aggregate_only(1)?;
    let payload = encode_indexes(&entries)?;
    let identity = StablePrivateI2paDerivedIndexesIdentityV1::mint(session, payload)?;
    Ok(PrivateI2paDerivedIndexesV1 { entries, identity })
}

fn independently_expected_index_entries(
    witness: &CallableBehaviorTopologyWitnessV1,
    meter: &mut I2paMeterV1,
) -> Result<Box<[I2paDerivedIndexEntryV1]>, I2paErrorV1> {
    let scc_member_count = checked_sum(
        "I2-P-A reconstruction work",
        witness
            .scc_records
            .iter()
            .map(|record| record.members.len()),
    )?;
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        checked_sum(
            "I2-P-A reconstruction work",
            [
                witness.owners.len(),
                witness.occurrences.len(),
                witness.direct_relations.len(),
                witness.candidate_relations.len(),
                witness.open_dependencies.len(),
                witness.iterations.len(),
                witness.scc_records.len(),
                scc_member_count,
            ],
        )?,
    )?;
    let entry_capacity = checked_sum(
        "I2-P-A reconstructed index entries",
        [
            witness
                .owners
                .len()
                .checked_mul(2)
                .ok_or(I2paErrorV1::ResourceCounterOverflow(
                    "I2-P-A reconstructed index entries",
                ))?,
            witness.occurrences.len(),
        ],
    )?;
    let mut entries = Vec::with_capacity(entry_capacity);
    let indexed: [(u8, Vec<Vec<u8>>); 7] = [
        (
            1,
            witness
                .owners
                .iter()
                .rev()
                .map(|v| v.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            2,
            witness
                .occurrences
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            3,
            witness
                .direct_relations
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            4,
            witness
                .candidate_relations
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            5,
            witness
                .open_dependencies
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            6,
            witness
                .iterations
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            7,
            witness
                .scc_records
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
    ];
    for (section, mut values) in indexed {
        values.sort();
        for (ordinal, value) in values.into_iter().enumerate() {
            entries.push(I2paDerivedIndexEntryV1 {
                section,
                key: value.into_boxed_slice(),
                values: Box::new([ordinal_bytes(ordinal)?]),
            });
        }
    }
    let mut scc_by_owner = BTreeMap::new();
    for record in witness.scc_records.iter().rev() {
        for owner in record.members.iter().rev() {
            if scc_by_owner
                .insert(
                    owner.canonical_bytes().to_vec(),
                    record.source_identity.canonical_bytes().to_vec(),
                )
                .is_some()
            {
                return Err(I2paErrorV1::DuplicateRecord);
            }
        }
    }
    let mut occurrences_by_owner = BTreeMap::<Vec<u8>, Vec<Vec<u8>>>::new();
    for occurrence in witness.occurrences.iter().rev() {
        occurrences_by_owner
            .entry(occurrence.source_owner.canonical_bytes().to_vec())
            .or_default()
            .push(occurrence.source_identity.canonical_bytes().to_vec());
    }
    for owner in witness.owners.iter().rev() {
        let key = owner.canonical_bytes().to_vec();
        let record = scc_by_owner.get(&key).ok_or(I2paErrorV1::MissingRecord)?;
        entries.push(I2paDerivedIndexEntryV1 {
            section: 8,
            key: key.clone().into_boxed_slice(),
            values: Box::new([record.clone().into_boxed_slice()]),
        });
        let mut occurrences = occurrences_by_owner
            .remove(&key)
            .unwrap_or_default()
            .into_iter()
            .map(Vec::into_boxed_slice)
            .collect::<Vec<_>>();
        meter.charge(
            I2paMeteredResourceV1::ReconstructionWork,
            sort_work(occurrences.len())?,
        )?;
        occurrences.sort();
        entries.push(I2paDerivedIndexEntryV1 {
            section: 9,
            key: key.into_boxed_slice(),
            values: occurrences.into_boxed_slice(),
        });
    }
    if !occurrences_by_owner.is_empty() || scc_by_owner.len() != witness.owners.len() {
        return Err(I2paErrorV1::ExtraRecord);
    }
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(entries.len())?,
    )?;
    entries.sort();
    Ok(entries.into_boxed_slice())
}

fn derive_reconstruction_witness(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    frozen_reconstruction: &IndependentReconstructionReportV1,
    frozen_v4: &V4CorrespondenceReportV1,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<PrivateI2paReconstructionWitnessV1, I2paErrorV1> {
    let mode = eligible.core.identity.mode();
    for (actual, domain, canonical) in [
        (
            eligible.identity.mode(),
            EligibleTopologyRootV1::domain(mode),
            eligible.identity.canonical_bytes(),
        ),
        (
            exact.identity.mode(),
            ExactSourceWitnessRootV1::domain(mode),
            exact.identity.canonical_bytes(),
        ),
        (
            binding.identity.mode(),
            SourceBehaviorBindingRootV1::domain(mode),
            binding.identity.canonical_bytes(),
        ),
        (
            frozen_reconstruction.witness.identity.mode(),
            ReconstructionWitnessRootV1::domain(mode),
            frozen_reconstruction.witness.identity.canonical_bytes(),
        ),
        (
            frozen_v4.identity.mode(),
            V4CorrespondenceRootV1::domain(mode),
            frozen_v4.identity.canonical_bytes(),
        ),
    ] {
        entry_root_validate_precharge(mode, actual, domain, canonical, meter)?;
    }
    eligible
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;
    exact.identity.validate_for(mode)?;
    binding.identity.validate_for(mode)?;
    frozen_reconstruction
        .witness
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;
    frozen_v4
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;
    let payload_size = checked_sum(
        "I2-P-A canonical output bytes",
        std::iter::once(4).chain(
            [
                eligible.identity.canonical_bytes(),
                exact.identity.canonical_bytes(),
                behavior.identity.canonical_bytes(),
                binding.identity.canonical_bytes(),
                indexes.identity.canonical_bytes(),
                frozen_reconstruction.witness.identity.canonical_bytes(),
                frozen_v4.identity.canonical_bytes(),
            ]
            .into_iter()
            .map(framed_size)
            .collect::<Result<Vec<_>, _>>()?,
        ),
    )?;
    meter.charge(I2paMeteredResourceV1::CanonicalOutputBytes, payload_size)?;
    meter.charge_aggregate_only(1)?;
    let mut payload = selected_p_schema(mode).to_le_bytes().to_vec();
    let selected_fields = checked_sum(
        "EntryV1 reconstruction fields",
        [
            eligible.identity.canonical_bytes().len(),
            exact.identity.canonical_bytes().len(),
            binding.identity.canonical_bytes().len(),
            frozen_reconstruction
                .witness
                .identity
                .canonical_bytes()
                .len(),
            frozen_v4.identity.canonical_bytes().len(),
        ],
    )?;
    entry_root_read(mode, selected_fields, meter)?;
    for value in [
        eligible.identity.canonical_bytes(),
        exact.identity.canonical_bytes(),
        behavior.identity.canonical_bytes(),
        binding.identity.canonical_bytes(),
        indexes.identity.canonical_bytes(),
        frozen_reconstruction.witness.identity.canonical_bytes(),
        frozen_v4.identity.canonical_bytes(),
    ] {
        append_bytes(&mut payload, value)?;
    }
    let identity =
        PrivateI2paReconstructionRootV1::mint_metered(session, payload, mode, meter, false)?;
    entry_root_copy(mode, selected_fields, meter)?;
    Ok(PrivateI2paReconstructionWitnessV1 {
        source: eligible.identity.clone(),
        exact: exact.identity.clone(),
        behavior: behavior.identity.clone(),
        binding: binding.identity.clone(),
        indexes: indexes.identity.clone(),
        frozen_reconstruction: frozen_reconstruction.witness.identity.clone(),
        frozen_v4: frozen_v4.identity.clone(),
        identity,
    })
}

fn source_record_census(module: &MonoCatModule) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A source records",
        [
            source_transport::source_transport_record_census(module).map_err(|_| {
                I2paErrorV1::ResourceCounterOverflow("EI80 source transport records")
            })?,
            checked_sum(
                "projection body records",
                module
                    .projection_bodies
                    .records()
                    .flat_map(|results| [1, results]),
            )?,
            checked_sum(
                "I2-P-A iterate authority records",
                module
                    .iterate_semantic_authorities
                    .iter()
                    .filter_map(|(_, slot)| slot.as_ref())
                    .flat_map(|record| [9, record.capture_prefix().len()]),
            )?,
            module.definitions.len(),
            module.graph.nodes.len(),
            module.callable_signatures.objects.len(),
            module.callable_signatures.entries.len(),
            module.callable_signatures.effects.len(),
            module
                .node_semantic_signatures
                .iter()
                .filter(|(_, value)| value.is_some())
                .count(),
            module
                .callable_signatures
                .by_definition
                .iter()
                .filter(|(_, value)| value.is_some())
                .count(),
            module
                .callable_signatures
                .outputs_by_definition
                .iter()
                .filter(|(_, value)| value.is_some())
                .count(),
        ],
    )
}

fn source_canonical_census(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
) -> Result<usize, I2paErrorV1> {
    let core = &eligible.core;
    checked_sum(
        "I2-P-A source canonical bytes",
        std::iter::once(eligible.identity.canonical_bytes().len())
            .chain(std::iter::once(core.identity.canonical_bytes().len()))
            .chain(std::iter::once(
                eligible
                    .eligibility_profile
                    .identity
                    .canonical_bytes()
                    .len(),
            ))
            .chain(
                core.occurrences
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.direct_edges
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.candidate_edges
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.open_dependencies
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.iterations
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.scc_authority
                    .records
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            ),
    )
}

fn independently_count_source_records(module: &MonoCatModule) -> Result<usize, I2paErrorV1> {
    let mut count = 0usize;
    for (_, origin) in module.source_definition_origins.iter().rev() {
        if let Some(origin) = origin {
            count = checked_sum(
                "C2 source census records",
                [
                    count,
                    1,
                    origin
                        .bound()
                        .generated_form_census()
                        .lambda_parameters()
                        .len(),
                ],
            )?;
        }
    }
    for _ in module.nested_closure_layers.iter().rev() {
        count = checked_sum("C2 source layer records", [count, 1])?;
    }
    for _ in module.nested_capture_bindings.iter().rev() {
        count = checked_sum("C2 source capture binding records", [count, 1])?;
    }
    // Independently enumerate every raw association and nested operand. Do not
    // use the forward transport census as the expected result.
    for transfer in module.source_tail_transfers.iter().rev() {
        count = checked_sum(
            "EI80 source transport records",
            [count, 1, transfer.actuals.len()],
        )?;
    }
    for binding in module.generated_let_bindings.iter().rev() {
        count = checked_sum(
            "EI80 source transport records",
            [count, 1, binding.uses.len()],
        )?;
    }
    for application in module.source_applications.iter().rev() {
        count = checked_sum(
            "EI80 source transport records",
            [
                count,
                1,
                application.stage_calls.len(),
                application.actuals.len(),
            ],
        )?;
    }
    for entry in module.source_entries.values().rev() {
        for stage in entry.stages.iter().rev() {
            count = checked_sum(
                "EI80 source transport records",
                [count, 1, stage.applied_parameters.len()],
            )?;
        }
        count = checked_sum(
            "EI80 source transport records",
            [count, 1, entry.parameter_binders.len()],
        )?;
    }
    count = checked_sum(
        "EI80 source transport records",
        [
            count,
            module.source_entry_references.len(),
            module.source_root_binders.len(),
        ],
    )?;
    for results in module.projection_bodies.records().rev() {
        count = count
            .checked_add(results)
            .and_then(|n| n.checked_add(1))
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A source records",
            ))?;
    }
    for amount in [
        module
            .callable_signatures
            .outputs_by_definition
            .iter()
            .rev()
            .filter(|(_, value)| value.is_some())
            .count(),
        module
            .callable_signatures
            .by_definition
            .iter()
            .rev()
            .filter(|(_, value)| value.is_some())
            .count(),
        module
            .node_semantic_signatures
            .iter()
            .rev()
            .filter(|(_, value)| value.is_some())
            .count(),
        checked_sum(
            "I2-P-A iterate authority records",
            module
                .iterate_semantic_authorities
                .iter()
                .rev()
                .filter_map(|(_, slot)| slot.as_ref())
                .flat_map(|record| [record.capture_prefix().len(), 9]),
        )?,
        module.callable_signatures.effects.len(),
        module.callable_signatures.entries.len(),
        module.callable_signatures.objects.len(),
        module.graph.nodes.len(),
        module.definitions.len(),
    ] {
        count = count
            .checked_add(amount)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A source records",
            ))?;
    }
    Ok(count)
}

fn independently_count_source_bytes(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
) -> Result<usize, I2paErrorV1> {
    let core = &eligible.core;
    let mut count = 0usize;
    for bytes in core
        .scc_authority
        .records
        .iter()
        .rev()
        .map(|record| record.identity.canonical_bytes())
        .chain(
            core.iterations
                .iter()
                .rev()
                .map(|record| record.identity.canonical_bytes()),
        )
        .chain(
            core.open_dependencies
                .iter()
                .rev()
                .map(|record| record.identity.canonical_bytes()),
        )
        .chain(
            core.candidate_edges
                .iter()
                .rev()
                .map(|record| record.identity.canonical_bytes()),
        )
        .chain(
            core.direct_edges
                .iter()
                .rev()
                .map(|record| record.identity.canonical_bytes()),
        )
        .chain(
            core.occurrences
                .iter()
                .rev()
                .map(|record| record.identity.canonical_bytes()),
        )
        .chain(std::iter::once(
            eligible.eligibility_profile.identity.canonical_bytes(),
        ))
        .chain(std::iter::once(core.identity.canonical_bytes()))
        .chain(std::iter::once(eligible.identity.canonical_bytes()))
    {
        count = count
            .checked_add(bytes.len())
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A source canonical bytes",
            ))?;
    }
    Ok(count)
}

fn behavior_record_census(
    behavior: &CallableBehaviorTopologyWitnessV1,
) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A behavior authority records",
        [
            behavior.owners.len(),
            behavior.occurrences.len(),
            behavior.direct_relations.len(),
            behavior.candidate_relations.len(),
            behavior.open_dependencies.len(),
            behavior.iterations.len(),
            1,
            behavior.scc_records.len(),
            behavior
                .scc_records
                .iter()
                .try_fold(0usize, |total, record| {
                    checked_sum(
                        "I2-P-A behavior authority records",
                        [
                            total,
                            record.internal_references.len(),
                            record.members.len(),
                            record.external_references.len(),
                            record.open_references.len(),
                        ],
                    )
                })?,
            1,
            1,
        ],
    )
}

fn authoritative_frozen_predecessor_record_census(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2paErrorV1> {
    let predecessor = &core.predecessor;
    let shadow = &predecessor.shadow;
    // Ownable aggregate records: core, predecessor, shadow, semantic table,
    // protocol relations, two replay roots, subjects, meets, derivation profile,
    // two registries, eligibility profile, graph, condensation, SCC authority.
    let mut total = 16usize;
    let mut add = |amount| -> Result<(), I2paErrorV1> {
        total = total
            .checked_add(amount)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A frozen predecessor records",
            ))?;
        Ok(())
    };
    for amount in [
        shadow.semantic.objects.len(),
        shadow.semantic.protocols.len(),
        shadow.relations.references.len(),
        shadow.capture_contracts.len(),
        shadow.recursive_current.len(),
        predecessor.subjects.origin_bindings.len(),
        predecessor.subjects.projections.len(),
        core.derivation_profile.direct.producers.len(),
        core.derivation_profile.adapters.producers.len(),
    ] {
        add(amount)?;
    }
    for construction in shadow.relations.constructions.iter() {
        // Construction relation and its owned protocol-reference record.
        let _ = construction;
        add(2)?;
    }
    for usage in shadow.definition_usage.iter() {
        add(2)?; // definition usage and logical parameter profile
        add(usage.parameter_profile.logical_parameters.len())?;
    }
    if let Some(entries) = &shadow.initializer_entries {
        add(1)?;
        add(entries.entries.len())?;
    }
    add(predecessor.subjects.initializer_requirements.len())?;
    if let Some(profile) = &core.initializer_profile {
        add(2)?; // Pi and K; B0 remains counted once above.
        add(profile.registry.producers.len())?;
    }
    for contract in shadow.capture_contracts.iter() {
        add(contract.ordered_logical_capture_paths.len())?;
    }
    for recursive in shadow.recursive_current.iter() {
        add(recursive.origins.len())?;
    }
    for knowledge in predecessor
        .traversal
        .invocations
        .iter()
        .map(|v| &v.candidates)
        .chain(
            predecessor
                .ordinary
                .invocations
                .iter()
                .map(|v| &v.candidates),
        )
    {
        add(1)?; // invocation; the knowledge enum is part of this record
        match knowledge {
            OriginAwareCandidateKnowledgeV1::Open => {}
            OriginAwareCandidateKnowledgeV1::Closed { arms } => {
                for arm in arms.iter() {
                    add(1)?;
                    add(arm.origins.len())?;
                }
            }
        }
    }
    // AR-1: each retained callable-parameter leaf is its own record.
    for parameters in predecessor
        .traversal
        .invocations
        .iter()
        .map(|v| &v.open_parameters)
        .chain(
            predecessor
                .ordinary
                .invocations
                .iter()
                .map(|v| &v.open_parameters),
        )
    {
        add(parameters.len())?;
    }
    for requirement in predecessor.subjects.requirements.iter() {
        add(3)?; // requirement, subject, logical parameter profile
        add(requirement.parameter_profile.logical_parameters.len())?;
    }
    for outcome in predecessor
        .meets
        .ordinary
        .iter()
        .map(|v| &v.outcome)
        .chain(predecessor.meets.traversal.iter().map(|v| &v.outcome))
    {
        add(2)?; // use record and use-site record
        match outcome {
            ProspectiveUseOutcomeV1::Open { .. } => add(2)?, // relation and outcome
            ProspectiveUseOutcomeV1::Closed {
                candidates,
                outcome,
                ..
            } => {
                add(3)?; // declaration, relation, closed-use outcome
                for candidate in candidates.iter() {
                    add(2)?; // arm and candidate outcome
                    match &candidate.outcome {
                        CandidateDefinitionMeetOutcomeV1::Requirement(value) => {
                            add(3)?; // subject, meet fields, parameter profile
                            // These arrays retain logical projections separately from their owners.
                            add(value.subject.contributors.len())?;
                            add(value.contributors.len())?;
                            add(value.candidate_origin_declarations.len())?;
                            add(value.fields.parameter_profile.logical_parameters.len())?;
                        }
                        CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => {
                            add(1)?; // subject
                            add(value.subject.contributors.len())?;
                            add(value.contributors.len())?;
                            add(value.candidate_origin_declarations.len())?;
                            for fact in value.mismatch_facts.iter() {
                                add(1)?;
                                add(fact.observations.len())?;
                            }
                        }
                    }
                }
                match outcome {
                    ClosedProtocolUseMeetOutcomeV1::Requirement(value) => {
                        add(2)?; // fields and parameter profile
                        add(value.candidate_requirements.len())?;
                        add(value.fields.parameter_profile.logical_parameters.len())?;
                    }
                    ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(value) => {
                        for fact in value.mismatch_facts.iter() {
                            add(1)?;
                            add(fact.observations.len())?;
                        }
                        // This outcome separately owns its candidate-outcome records.
                        for candidate in value.candidate_outcomes.iter() {
                            add(2)?;
                            match &candidate.outcome {
                                CandidateDefinitionMeetOutcomeV1::Requirement(value) => {
                                    add(3)?;
                                    // These arrays retain logical projections separately from their owners.
                                    add(value.subject.contributors.len())?;
                                    add(value.contributors.len())?;
                                    add(value.candidate_origin_declarations.len())?;
                                    add(value.fields.parameter_profile.logical_parameters.len())?;
                                }
                                CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => {
                                    add(1)?;
                                    add(value.subject.contributors.len())?;
                                    add(value.contributors.len())?;
                                    add(value.candidate_origin_declarations.len())?;
                                    for fact in value.mismatch_facts.iter() {
                                        add(1)?;
                                        add(fact.observations.len())?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for bundle in core.direct_authority.iter() {
        let bundle = match bundle {
            DirectAuthorityBundleV1::Invocation(value) => value,
            DirectAuthorityBundleV1::Initializer(value) => {
                // Bundle is counted by caller: application, target, premise,
                // PP, arguments, outcome, census and census request remain.
                add(8)?;
                add(value
                    .application
                    .expected_parameter_profile
                    .logical_parameters
                    .len())?;
                add(value.application.arguments.values().len())?;
                add(usize::from(value.relation.is_some()))?;
                if let DirectCallApplicationMatchV1::AdapterRequired(request) =
                    &value.application.application_match
                {
                    add(1)?;
                    add(request.source_values.len())?;
                    add(request.target_values.len())?;
                }
                let census = match &value.outcome {
                    InitializerOutcomeV1::Checked { census, .. } => {
                        add(1)?;
                        census
                    }
                    InitializerOutcomeV1::Unavailable { census, .. } => census,
                };
                if let InitializerCensusRequestV1::Adapter(request) = &census.request {
                    add(request.source_values.len())?;
                    add(request.target_values.len())?;
                }
                continue;
            }
        };
        // The bundle is counted by the caller. Enumerate owned nested records:
        // application, code target, target protocol ref, invocation subject,
        // parameter profile, argument relation, outcome, census, census request.
        add(9)?;
        add(bundle
            .application
            .expected_parameter_profile
            .logical_parameters
            .len())?;
        add(bundle.application.arguments.values().len())?;
        add(usize::from(bundle.relation.is_some()))?;
        match &bundle.application.invocation_subject {
            DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => {
                for _ in inherited.iter() {
                    add(2)?;
                } // inheritance and protocol ref
            }
            DirectCallInvocationSubjectV1::StaticDefinitionApplication { .. }
            | DirectCallInvocationSubjectV1::TailDefinitionApplication { .. }
            | DirectCallInvocationSubjectV1::TailSelfRecurrence { .. } => {}
        }
        match &bundle.application.application_match {
            DirectCallApplicationMatchV1::ExactApplicationMatch => {}
            DirectCallApplicationMatchV1::AdapterRequired(request) => {
                add(1)?;
                add(request.source_values.len())?;
                add(request.target_values.len())?;
            }
        }
        let census = match &bundle.outcome {
            DirectCallUsageOutcomeV1::Requirement { census, .. } => {
                add(1)?; // direct rule request
                census
            }
            DirectCallUsageOutcomeV1::RuleUnavailable { census, .. } => census,
        };
        // The census owns a separate request copy. Its aggregate was included
        // above, but its value records are distinct from the application's.
        if let ProducerClassCensusRequestV1::Adapter(request) = &census.request {
            add(request.source_values.len())?;
            add(request.target_values.len())?;
        }
    }
    Ok(total)
}

fn independently_count_frozen_predecessor_records(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2paErrorV1> {
    let predecessor = &core.predecessor;
    let shadow = &predecessor.shadow;
    // Ownable aggregate records: core, predecessor, shadow, semantic table,
    // protocol relations, two replay roots, subjects, meets, derivation profile,
    // two registries, eligibility profile, graph, condensation, SCC authority.
    // Separate traversal: no authoritative census or stored readiness is consulted.
    let mut total = 16usize;
    let mut add = |amount| -> Result<(), I2paErrorV1> {
        total = total
            .checked_add(amount)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A frozen predecessor records",
            ))?;
        Ok(())
    };
    for amount in [
        shadow.semantic.objects.len(),
        shadow.semantic.protocols.len(),
        shadow.relations.references.len(),
        shadow.capture_contracts.len(),
        shadow.recursive_current.len(),
        predecessor.subjects.origin_bindings.len(),
        predecessor.subjects.projections.len(),
        core.derivation_profile.direct.producers.len(),
        core.derivation_profile.adapters.producers.len(),
    ] {
        add(amount)?;
    }
    for construction in shadow.relations.constructions.iter().rev() {
        // Construction relation and its owned protocol-reference record.
        let _ = construction;
        add(2)?;
    }
    for usage in shadow.definition_usage.iter().rev() {
        add(2)?; // definition usage and logical parameter profile
        add(usage.parameter_profile.logical_parameters.len())?;
    }
    if let Some(profile) = &core.initializer_profile {
        add(1)?; // Pi
        add(1)?; // K
        for _ in profile.registry.producers.iter().rev() {
            add(1)?;
        }
    }
    for _ in predecessor.subjects.initializer_requirements.iter().rev() {
        add(1)?;
    }
    if let Some(authority) = &shadow.initializer_entries {
        for _ in authority.entries.iter().rev() {
            add(1)?;
        }
        add(1)?;
    }
    for contract in shadow.capture_contracts.iter().rev() {
        add(contract.ordered_logical_capture_paths.len())?;
    }
    for recursive in shadow.recursive_current.iter().rev() {
        add(recursive.origins.len())?;
    }
    for knowledge in predecessor
        .traversal
        .invocations
        .iter()
        .rev()
        .map(|v| &v.candidates)
        .chain(
            predecessor
                .ordinary
                .invocations
                .iter()
                .rev()
                .map(|v| &v.candidates),
        )
    {
        add(1)?; // invocation; the knowledge enum is part of this record
        match knowledge {
            OriginAwareCandidateKnowledgeV1::Open => {}
            OriginAwareCandidateKnowledgeV1::Closed { arms } => {
                for arm in arms.iter().rev() {
                    add(1)?;
                    add(arm.origins.len())?;
                }
            }
        }
    }
    // AR-1: as in the forward census.
    for parameters in predecessor
        .traversal
        .invocations
        .iter()
        .rev()
        .map(|v| &v.open_parameters)
        .chain(
            predecessor
                .ordinary
                .invocations
                .iter()
                .rev()
                .map(|v| &v.open_parameters),
        )
    {
        add(parameters.len())?;
    }
    for requirement in predecessor.subjects.requirements.iter().rev() {
        add(3)?; // requirement, subject, logical parameter profile
        add(requirement.parameter_profile.logical_parameters.len())?;
    }
    for outcome in predecessor
        .meets
        .ordinary
        .iter()
        .rev()
        .map(|v| &v.outcome)
        .chain(predecessor.meets.traversal.iter().rev().map(|v| &v.outcome))
    {
        add(2)?; // use record and use-site record
        match outcome {
            ProspectiveUseOutcomeV1::Open { .. } => add(2)?, // relation and outcome
            ProspectiveUseOutcomeV1::Closed {
                candidates,
                outcome,
                ..
            } => {
                add(3)?; // declaration, relation, closed-use outcome
                for candidate in candidates.iter().rev() {
                    add(2)?; // arm and candidate outcome
                    match &candidate.outcome {
                        CandidateDefinitionMeetOutcomeV1::Requirement(value) => {
                            add(3)?; // subject, meet fields, parameter profile
                            // These arrays retain logical projections separately from their owners.
                            add(value.subject.contributors.len())?;
                            add(value.contributors.len())?;
                            add(value.candidate_origin_declarations.len())?;
                            add(value.fields.parameter_profile.logical_parameters.len())?;
                        }
                        CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => {
                            add(1)?; // subject
                            add(value.subject.contributors.len())?;
                            add(value.contributors.len())?;
                            add(value.candidate_origin_declarations.len())?;
                            for fact in value.mismatch_facts.iter().rev() {
                                add(1)?;
                                add(fact.observations.len())?;
                            }
                        }
                    }
                }
                match outcome {
                    ClosedProtocolUseMeetOutcomeV1::Requirement(value) => {
                        add(2)?; // fields and parameter profile
                        add(value.candidate_requirements.len())?;
                        add(value.fields.parameter_profile.logical_parameters.len())?;
                    }
                    ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(value) => {
                        for fact in value.mismatch_facts.iter().rev() {
                            add(1)?;
                            add(fact.observations.len())?;
                        }
                        // This outcome separately owns its candidate-outcome records.
                        for candidate in value.candidate_outcomes.iter().rev() {
                            add(2)?;
                            match &candidate.outcome {
                                CandidateDefinitionMeetOutcomeV1::Requirement(value) => {
                                    add(3)?;
                                    // These arrays retain logical projections separately from their owners.
                                    add(value.subject.contributors.len())?;
                                    add(value.contributors.len())?;
                                    add(value.candidate_origin_declarations.len())?;
                                    add(value.fields.parameter_profile.logical_parameters.len())?;
                                }
                                CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => {
                                    add(1)?;
                                    add(value.subject.contributors.len())?;
                                    add(value.contributors.len())?;
                                    add(value.candidate_origin_declarations.len())?;
                                    for fact in value.mismatch_facts.iter().rev() {
                                        add(1)?;
                                        add(fact.observations.len())?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for bundle in core.direct_authority.iter().rev() {
        let bundle = match bundle {
            DirectAuthorityBundleV1::Invocation(value) => value,
            DirectAuthorityBundleV1::Initializer(value) => {
                // Traverse separately owned records in reverse, without using
                // the forward census helper or the reservation coefficients.
                if value.relation.is_some() {
                    add(1)?;
                }
                let census = match &value.outcome {
                    InitializerOutcomeV1::Unavailable { census, .. } => census,
                    InitializerOutcomeV1::Checked { census, .. } => {
                        add(1)?;
                        census
                    }
                };
                if let InitializerCensusRequestV1::Adapter(request) = &census.request {
                    for _ in request.target_values.iter().rev() {
                        add(1)?;
                    }
                    for _ in request.source_values.iter().rev() {
                        add(1)?;
                    }
                }
                add(3)?; // census request, census and outcome
                if let DirectCallApplicationMatchV1::AdapterRequired(request) =
                    &value.application.application_match
                {
                    for _ in request.target_values.iter().rev() {
                        add(1)?;
                    }
                    for _ in request.source_values.iter().rev() {
                        add(1)?;
                    }
                    add(1)?;
                }
                for _ in value.application.arguments.values().iter().rev() {
                    add(1)?;
                }
                for _ in value
                    .application
                    .expected_parameter_profile
                    .logical_parameters
                    .iter()
                    .rev()
                {
                    add(1)?;
                }
                add(5)?; // arguments, PP, premise, target and application
                continue;
            }
        };
        // The bundle is counted by the caller. Enumerate owned nested records:
        // application, code target, target protocol ref, invocation subject,
        // parameter profile, argument relation, outcome, census, census request.
        add(9)?;
        add(bundle
            .application
            .expected_parameter_profile
            .logical_parameters
            .len())?;
        add(bundle.application.arguments.values().len())?;
        add(usize::from(bundle.relation.is_some()))?;
        match &bundle.application.invocation_subject {
            DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => {
                for _ in inherited.iter().rev() {
                    add(2)?;
                } // inheritance and protocol ref
            }
            DirectCallInvocationSubjectV1::StaticDefinitionApplication { .. }
            | DirectCallInvocationSubjectV1::TailDefinitionApplication { .. }
            | DirectCallInvocationSubjectV1::TailSelfRecurrence { .. } => {}
        }
        match &bundle.application.application_match {
            DirectCallApplicationMatchV1::ExactApplicationMatch => {}
            DirectCallApplicationMatchV1::AdapterRequired(request) => {
                add(1)?;
                add(request.source_values.len())?;
                add(request.target_values.len())?;
            }
        }
        let census = match &bundle.outcome {
            DirectCallUsageOutcomeV1::Requirement { census, .. } => {
                add(1)?; // direct rule request
                census
            }
            DirectCallUsageOutcomeV1::RuleUnavailable { census, .. } => census,
        };
        // Independently include this separately owned copy's value records;
        // the census-request aggregate is already one of the nine above.
        if let ProducerClassCensusRequestV1::Adapter(request) = &census.request {
            add(request.source_values.len())?;
            add(request.target_values.len())?;
        }
    }
    Ok(total)
}

fn frozen_d_semantic_record_census(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
) -> Result<usize, I2paErrorV1> {
    frozen_d_semantic_record_census_core(&eligible.core)
}

fn frozen_d_semantic_record_census_core(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A frozen D semantic records",
        [
            core.predecessor.shadow.owners.len(),
            core.occurrences.len(),
            core.direct_edges.len(),
            core.candidate_edges.len(),
            core.open_dependencies.len(),
            core.iterations.len(),
            core.direct_authority.len(),
            core.cross_relations.len(),
            core.scc_authority.records.len(),
            core.scc_authority
                .records
                .iter()
                .try_fold(0usize, |total, record| {
                    checked_sum(
                        "I2-P-A frozen D semantic records",
                        [
                            total,
                            record.internal_references.len(),
                            record.members.len(),
                            record.external_references.len(),
                            record.open_references.len(),
                        ],
                    )
                })?,
            authoritative_frozen_predecessor_record_census(core)?,
        ],
    )
}

/// Historical estimator retained only for explicit arithmetic controls.
/// Its general sufficiency was refuted; no private prepare route calls it.
#[cfg(test)]
fn predecessor_stage_peak_upper_bound(source_records: usize) -> Result<usize, I2paErrorV1> {
    let relation_space =
        source_records
            .checked_mul(source_records)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A predecessor-stage peak",
            ))?;
    let family_space = relation_space
        .checked_mul(I2B_D_RESOURCE_FAMILIES.len())
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A predecessor-stage peak",
        ))?;
    checked_sum(
        "I2-P-A predecessor-stage peak",
        [source_records, family_space, family_space, family_space, 8],
    )
}

/// Independent arithmetic reconstruction of the same historical estimator.
#[cfg(test)]
fn independently_reconstruct_predecessor_stage_peak(
    source_records: usize,
) -> Result<usize, I2paErrorV1> {
    let mut family_space = 0usize;
    for _ in I2B_D_RESOURCE_FAMILIES {
        family_space = family_space
            .checked_add(source_records.checked_mul(source_records).ok_or(
                I2paErrorV1::ResourceCounterOverflow("I2-P-A predecessor-stage peak"),
            )?)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A predecessor-stage peak",
            ))?;
    }
    let simultaneous_generations =
        family_space
            .checked_mul(3)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A predecessor-stage peak",
            ))?;
    source_records
        .checked_add(simultaneous_generations)
        .and_then(|value| value.checked_add(8))
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A predecessor-stage peak",
        ))
}

fn authoritative_predecessor_stage_census(
    source_records: usize,
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2paErrorV1> {
    let predecessor = authoritative_frozen_predecessor_record_census(core)?;
    let one_frozen_generation = frozen_d_semantic_record_census_core(core)?;
    #[cfg(test)]
    neutral_meter::nd::ea_context::with_route(|h| {
        h.dimension(
            19,
            &[
                source_records as u64,
                predecessor as u64,
                one_frozen_generation as u64,
            ],
        )
    });
    checked_sum(
        "I2-P-A predecessor-stage actual peak",
        [
            source_records,
            predecessor,
            one_frozen_generation,
            one_frozen_generation,
            6,
        ],
    )
}

fn independently_reconstruct_predecessor_stage_census(
    source_records: usize,
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2paErrorV1> {
    let predecessor = independently_count_frozen_predecessor_records(core)?;
    let one_frozen_generation = independently_count_frozen_d_semantic_records_core(core)?;
    #[cfg(test)]
    neutral_meter::nd::ea_context::with_route(|h| {
        h.dimension(
            20,
            &[
                source_records as u64,
                predecessor as u64,
                one_frozen_generation as u64,
            ],
        )
    });
    let two_generations =
        one_frozen_generation
            .checked_mul(2)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A predecessor-stage actual peak",
            ))?;
    source_records
        .checked_add(predecessor)
        .and_then(|value| value.checked_add(two_generations))
        .and_then(|value| value.checked_add(6))
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A predecessor-stage actual peak",
        ))
}

fn independently_count_behavior_records(
    behavior: &CallableBehaviorTopologyWitnessV1,
) -> Result<usize, I2paErrorV1> {
    let reference_records =
        behavior
            .scc_records
            .iter()
            .rev()
            .try_fold(0usize, |running, record| {
                checked_sum(
                    "I2-P-A behavior authority records",
                    [
                        record.open_references.len(),
                        record.external_references.len(),
                        record.internal_references.len(),
                        record.members.len(),
                        running,
                    ],
                )
            })?;
    checked_sum(
        "I2-P-A behavior authority records",
        [
            1,
            1,
            reference_records,
            behavior.scc_records.len(),
            1,
            behavior.iterations.len(),
            behavior.open_dependencies.len(),
            behavior.candidate_relations.len(),
            behavior.direct_relations.len(),
            behavior.occurrences.len(),
            behavior.owners.len(),
        ],
    )
}

fn independently_count_frozen_d_semantic_records(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
) -> Result<usize, I2paErrorV1> {
    independently_count_frozen_d_semantic_records_core(&eligible.core)
}

fn independently_count_frozen_d_semantic_records_core(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2paErrorV1> {
    let references =
        core.scc_authority
            .records
            .iter()
            .rev()
            .try_fold(0usize, |running, record| {
                checked_sum(
                    "I2-P-A frozen D semantic records",
                    [
                        record.open_references.len(),
                        record.external_references.len(),
                        record.internal_references.len(),
                        record.members.len(),
                        running,
                    ],
                )
            })?;
    checked_sum(
        "I2-P-A frozen D semantic records",
        [
            independently_count_frozen_predecessor_records(core)?,
            references,
            core.scc_authority.records.len(),
            core.cross_relations.len(),
            core.direct_authority.len(),
            core.iterations.len(),
            core.open_dependencies.len(),
            core.candidate_edges.len(),
            core.direct_edges.len(),
            core.occurrences.len(),
            core.predecessor.shadow.owners.len(),
        ],
    )
}

fn authoritative_peak_boundaries(
    source_records: usize,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    frozen_adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    indexes: &PrivateI2paDerivedIndexesV1,
) -> Result<[usize; 11], I2paErrorV1> {
    let frozen_semantic = frozen_d_semantic_record_census(eligible)?;
    let behavior_records = behavior_record_census(behavior)?;
    authoritative_peak_boundaries_from_counts(
        authoritative_predecessor_stage_census(source_records, &eligible.core)?,
        source_records,
        frozen_semantic,
        frozen_adjuncts.derived_indexes.entries.len(),
        behavior_records,
        indexes.entries.len(),
    )
}

fn reserve_peak_before_witness_construction(
    module: &MonoCatModule,
    source_records: usize,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    frozen_adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let core = &eligible.core;
    let owner_count = core.predecessor.shadow.owners.len();
    let scc_reference_count =
        core.scc_authority
            .records
            .iter()
            .try_fold(0usize, |count, record| {
                checked_sum(
                    "I2-P-A planned SCC references",
                    [
                        count,
                        record.internal_references.len(),
                        record.external_references.len(),
                        record.open_references.len(),
                    ],
                )
            })?;
    let projected_records = checked_sum(
        "I2-P-A planned behavior records",
        [
            owner_count,
            core.occurrences.len(),
            core.direct_edges.len(),
            core.candidate_edges.len(),
            core.open_dependencies.len(),
            core.iterations.len(),
            core.scc_authority.records.len(),
            scc_reference_count,
            3,
        ],
    )?;
    let index_entries = checked_sum(
        "I2-P-A planned index records",
        [
            owner_count,
            owner_count,
            owner_count,
            core.occurrences.len(),
            core.direct_edges.len(),
            core.candidate_edges.len(),
            core.open_dependencies.len(),
            core.iterations.len(),
            core.scc_authority.records.len(),
        ],
    )?;
    let boundaries = authoritative_peak_boundaries_from_counts(
        authoritative_predecessor_stage_census(source_records, core)?,
        source_records,
        frozen_d_semantic_record_census(eligible)?,
        frozen_adjuncts.derived_indexes.entries.len(),
        projected_records,
        index_entries,
    )?;
    // This is a canonical reservation, not an allocator observation. All
    // subsequent projection sizes must reconstruct to these sealed-source
    // counts before a token can be issued.
    install_source_transport_peak_plan(module, eligible, boundaries, meter)?;
    Ok(())
}

fn authoritative_peak_boundaries_from_counts(
    predecessor_stage_census: usize,
    source_records: usize,
    frozen_semantic: usize,
    frozen_index_entries: usize,
    behavior_records: usize,
    index_entries: usize,
) -> Result<[usize; 11], I2paErrorV1> {
    let base = I2paLiveAuthorityCensusV1 {
        source_program_records: source_records,
        frozen_d_semantic_records: frozen_semantic,
        // Frozen adjunct wrapper, index record, readiness record, and every
        // retained index entry. Byte buffers are not extra logical records.
        frozen_d_validation_records: checked_sum(
            "I2-P-A frozen validation records",
            [3, frozen_index_entries],
        )?,
        sealed_source_wrappers: 1,
        reconstruction_records: 1,
        v4_correspondence_records: 1,
        owning_session_records: 1,
        ..I2paLiveAuthorityCensusV1::default()
    };
    let mut boundaries = [0usize; 11];
    boundaries[0] = predecessor_stage_census;
    boundaries[1] = base.total()?;
    boundaries[2] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        ..base
    }
    .total()?;
    boundaries[3] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        ..base
    }
    .total()?;
    boundaries[4] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        ..base
    }
    .total()?;
    boundaries[5] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        binding_records: 1,
        ..base
    }
    .total()?;
    boundaries[6] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        binding_records: 1,
        derived_index_entries: index_entries,
        derived_index_records: 1,
        ..base
    }
    .total()?;
    boundaries[7] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        binding_records: 1,
        derived_index_entries: index_entries,
        derived_index_records: 1,
        independent_comparison_records: behavior_records
            .checked_add(index_entries)
            .and_then(|value| value.checked_add(6))
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A peak live authority records",
            ))?,
        ..base
    }
    .total()?;
    boundaries[8] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        binding_records: 1,
        derived_index_entries: index_entries,
        derived_index_records: 1,
        readiness_records: 1,
        ..base
    }
    .total()?;
    boundaries[9] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        binding_records: 1,
        derived_index_entries: index_entries,
        derived_index_records: 1,
        readiness_records: 1,
        prepared_token_records: 1,
        owning_session_records: 0,
        ..base
    }
    .total()?;
    boundaries[10] = I2paLiveAuthorityCensusV1 {
        validation_wrapper_records: 1,
        exact_witness_records: 1,
        behavior_projection_records: behavior_records,
        behavior_witness_records: 1,
        binding_records: 1,
        derived_index_entries: index_entries,
        derived_index_records: 1,
        readiness_records: 1,
        committed_candidate_records: 1,
        owning_session_records: 0,
        ..base
    }
    .total()?;
    Ok(boundaries)
}

fn independently_reconstruct_peak_boundaries(
    source_records: usize,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    frozen_adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    indexes: &PrivateI2paDerivedIndexesV1,
) -> Result<[usize; 11], I2paErrorV1> {
    let frozen = independently_count_frozen_d_semantic_records(eligible)?;
    let frozen_validation = frozen_adjuncts
        .derived_indexes
        .entries
        .len()
        .checked_add(3)
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A frozen validation records",
        ))?;
    let behavior_records = independently_count_behavior_records(behavior)?;
    let index_records = indexes.entries.len();
    let independent = behavior_records
        .checked_add(index_records)
        .and_then(|value| value.checked_add(6))
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A peak live authority records",
        ))?;
    let behavior_plus_three =
        checked_sum("I2-P-A peak live authority records", [behavior_records, 3])?;
    let behavior_plus_four =
        checked_sum("I2-P-A peak live authority records", [behavior_records, 4])?;
    let behavior_indexes_plus_five = checked_sum(
        "I2-P-A peak live authority records",
        [behavior_records, index_records, 5],
    )?;
    let behavior_indexes_independent_plus_five = checked_sum(
        "I2-P-A peak live authority records",
        [behavior_records, index_records, independent, 5],
    )?;
    let behavior_indexes_plus_six = checked_sum(
        "I2-P-A peak live authority records",
        [behavior_records, index_records, 6],
    )?;
    let totals = [
        [0, 0, 0, 0, 0, 0, 0, 0],
        [source_records, 1, frozen, frozen_validation, 1, 1, 1, 0],
        [source_records, 1, frozen, frozen_validation, 1, 1, 1, 1],
        [source_records, 1, frozen, frozen_validation, 1, 1, 2, 1],
        [
            source_records,
            1,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_plus_three,
            1,
        ],
        [
            source_records,
            1,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_plus_four,
            1,
        ],
        [
            source_records,
            1,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_indexes_plus_five,
            1,
        ],
        [
            source_records,
            1,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_indexes_independent_plus_five,
            1,
        ],
        [
            source_records,
            1,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_indexes_plus_six,
            1,
        ],
        [
            source_records,
            0,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_indexes_plus_six,
            2,
        ],
        [
            source_records,
            0,
            frozen,
            frozen_validation,
            1,
            1,
            behavior_indexes_plus_six,
            2,
        ],
    ];
    let mut result = [0usize; 11];
    for (slot, parts) in result.iter_mut().zip(totals) {
        *slot = checked_sum("I2-P-A peak live authority records", parts)?;
    }
    result[0] = independently_reconstruct_predecessor_stage_census(source_records, &eligible.core)?;
    Ok(result)
}

fn readiness_payload(counters: I2paReadinessCountersV1) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = Vec::with_capacity(READINESS_PAYLOAD_BYTES);
    payload.extend_from_slice(&READINESS_SCHEMA.to_le_bytes());
    for counter in counters.values() {
        payload.extend_from_slice(
            &u64::try_from(counter)
                .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
                .to_le_bytes(),
        );
    }
    if payload.len() != READINESS_PAYLOAD_BYTES {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(payload)
}

#[derive(Debug)]
struct IndependentlyExpectedReadinessV1 {
    terminal: I2paReadinessCountersV1,
    canonical_bytes: Box<[u8]>,
}

fn independently_apply_terminal_plan_v1(
    provisional: I2paReadinessCountersV1,
    terminal_peak: usize,
) -> Result<I2paReadinessCountersV1, I2paErrorV1> {
    let mut terminal = provisional;
    terminal.canonical_output_bytes = provisional.canonical_output_bytes.checked_add(132).ok_or(
        I2paErrorV1::ResourceCounterOverflow("I2-P-A canonical output bytes"),
    )?;
    terminal.reconstruction_work = provisional.reconstruction_work.checked_add(133).ok_or(
        I2paErrorV1::ResourceCounterOverflow("I2-P-A reconstruction work"),
    )?;
    terminal.aggregate_work =
        provisional
            .aggregate_work
            .checked_add(266)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A aggregate work",
            ))?;
    terminal.peak_live_authority_records = terminal_peak;
    Ok(terminal)
}

fn independently_encode_readiness_v1(
    counters: I2paReadinessCountersV1,
) -> Result<Box<[u8]>, I2paErrorV1> {
    let mut bytes = Vec::with_capacity(132);
    bytes.extend_from_slice(&1u32.to_le_bytes());
    for value in [
        counters.source_records,
        counters.source_canonical_bytes,
        counters.owners,
        counters.occurrences,
        counters.concrete_relations,
        counters.open_dependencies,
        counters.iterations,
        counters.path_components,
        counters.scc_records,
        counters.scc_references,
        counters.derived_index_entries,
        counters.canonical_output_bytes,
        counters.canonical_ordering_work,
        counters.reconstruction_work,
        counters.aggregate_work,
        counters.peak_live_authority_records,
    ] {
        bytes.extend_from_slice(
            &u64::try_from(value)
                .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
                .to_le_bytes(),
        );
    }
    if bytes.len() != 132 {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(bytes.into_boxed_slice())
}

fn prepare_independent_expected_readiness_v1(
    meter: &mut I2paMeterV1,
    terminal_peak: usize,
) -> Result<IndependentlyExpectedReadinessV1, I2paErrorV1> {
    // The independent expected encoding is reconstruction work.  Charge its
    // fixed 132 writes before creating it so the bytes describe a meter state
    // that already includes their own construction.
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        READINESS_PAYLOAD_BYTES,
    )?;
    let provisional = meter.snapshot();
    let terminal = independently_apply_terminal_plan_v1(provisional, terminal_peak)?;
    let canonical_bytes = independently_encode_readiness_v1(terminal)?;
    Ok(IndependentlyExpectedReadinessV1 {
        terminal,
        canonical_bytes,
    })
}

fn seal_readiness_r1(
    meter: &mut I2paMeterV1,
    expected: &IndependentlyExpectedReadinessV1,
    session: &mut I1Session,
) -> Result<PrivateI2paReadinessRecordV1, I2paErrorV1> {
    meter.charge(
        I2paMeteredResourceV1::CanonicalOutputBytes,
        READINESS_PAYLOAD_BYTES,
    )?;
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        READINESS_RECONSTRUCTION_PRECHARGE,
    )?;
    // The remaining unit is the readiness-record construction/collision action.
    meter.charge_aggregate_only(
        READINESS_AGGREGATE_PRECHARGE
            .checked_sub(READINESS_PAYLOAD_BYTES + READINESS_RECONSTRUCTION_PRECHARGE)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A aggregate work",
            ))?,
    )?;
    meter.observe_peak(expected.terminal.peak_live_authority_records)?;
    let counters = meter.snapshot();
    if counters != expected.terminal {
        return Err(I2paErrorV1::ReadinessMismatch);
    }

    // The meter is frozen here.  These operations execute the exact precharge.
    let payload = readiness_payload(counters)?;
    let identity = StablePrivateI2paReadinessIdentityV1::mint(session, payload)?;
    let record = PrivateI2paReadinessRecordV1 { counters, identity };
    independently_validate_readiness_record_v1(&record, expected)?;
    Ok(record)
}

fn independently_validate_readiness_record_v1(
    record: &PrivateI2paReadinessRecordV1,
    expected: &IndependentlyExpectedReadinessV1,
) -> Result<(), I2paErrorV1> {
    record.identity.validate()?;
    if record.counters != expected.terminal
        || record
            .identity
            .canonical_bytes()
            .strip_prefix(StablePrivateI2paReadinessIdentityV1::DOMAIN)
            != Some(expected.canonical_bytes.as_ref())
    {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(())
}

fn independently_validate_relation_partition_v1(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        checked_sum(
            "I2-P-A reconstruction work",
            [
                owners.len(),
                occurrences.len(),
                direct.len(),
                candidate.len(),
                open.len(),
            ],
        )?,
    )?;
    let owner_set = owners
        .iter()
        .rev()
        .map(|owner| owner.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>();
    let occurrence_by_id = occurrences
        .iter()
        .rev()
        .map(|occurrence| {
            (
                occurrence.source_identity.canonical_bytes().to_vec(),
                occurrence,
            )
        })
        .collect::<BTreeMap<_, _>>();
    if owner_set.len() != owners.len() || occurrence_by_id.len() != occurrences.len() {
        return Err(I2paErrorV1::DuplicateRecord);
    }
    let mut direct_count = BTreeMap::<Vec<u8>, usize>::new();
    let mut open_count = BTreeMap::<Vec<u8>, usize>::new();
    let mut arms = BTreeMap::<Vec<u8>, Vec<(u32, Vec<u8>)>>::new();
    for relation in direct.iter().rev() {
        if !owner_set.contains(relation.source_owner.canonical_bytes())
            || !owner_set.contains(relation.target_owner.canonical_bytes())
        {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(relation.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if !occurrence.kind.direct() || occurrence.source_owner != relation.source_owner {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        *direct_count
            .entry(relation.occurrence.canonical_bytes().to_vec())
            .or_default() += 1;
    }
    for relation in candidate.iter().rev() {
        if !owner_set.contains(relation.source_owner.canonical_bytes())
            || !owner_set.contains(relation.target_owner.canonical_bytes())
        {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(relation.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if occurrence.kind.direct() || occurrence.source_owner != relation.source_owner {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        arms.entry(relation.occurrence.canonical_bytes().to_vec())
            .or_default()
            .push((
                relation.ordinal,
                relation.target_owner.canonical_bytes().to_vec(),
            ));
    }
    for dependency in open.iter().rev() {
        if !owner_set.contains(dependency.source_owner.canonical_bytes()) {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(dependency.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if occurrence.kind != dependency.kind
            || occurrence.kind.direct()
            || occurrence.source_owner != dependency.source_owner
        {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        *open_count
            .entry(dependency.occurrence.canonical_bytes().to_vec())
            .or_default() += 1;
    }
    for (identity, occurrence) in occurrence_by_id.iter().rev() {
        let direct_count = direct_count.get(identity).copied().unwrap_or(0);
        let open_count = open_count.get(identity).copied().unwrap_or(0);
        let mut candidates = arms.remove(identity).unwrap_or_default();
        let classes = usize::from(direct_count != 0)
            + usize::from(open_count != 0)
            + usize::from(!candidates.is_empty());
        if classes != 1 || direct_count > 1 || open_count > 1 {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        if !candidates.is_empty() {
            meter.charge(
                I2paMeteredResourceV1::ReconstructionWork,
                sort_work(candidates.len())?,
            )?;
            candidates.sort();
            let mut targets = BTreeSet::new();
            for (expected, (ordinal, target)) in candidates.into_iter().enumerate() {
                if ordinal
                    != u32::try_from(expected).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
                    || !targets.insert(target)
                {
                    return Err(I2paErrorV1::InvalidDenseCandidateOrdinals);
                }
            }
        }
        let callback_is_valid = match occurrence.kind {
            CallableLanguageCallSiteKindV5::OptionTraversalCallback
            | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
                occurrence.callback_component_path.is_some()
            }
            _ => occurrence.callback_component_path.is_none(),
        };
        if !callback_is_valid {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
    }
    if !arms.is_empty() {
        return Err(I2paErrorV1::ExtraRecord);
    }
    Ok(())
}

fn independent_postorder_v1(adjacency: &[Vec<usize>]) -> Vec<usize> {
    let mut visited = vec![false; adjacency.len()];
    let mut result = Vec::with_capacity(adjacency.len());
    for root in (0..adjacency.len()).rev() {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        let mut pending = vec![(root, adjacency[root].len())];
        while let Some((vertex, remaining)) = pending.pop() {
            if remaining == 0 {
                result.push(vertex);
                continue;
            }
            pending.push((vertex, remaining - 1));
            let successor = adjacency[vertex][remaining - 1];
            if !visited[successor] {
                visited[successor] = true;
                pending.push((successor, adjacency[successor].len()));
            }
        }
    }
    result
}

fn independent_components_v1(adjacency: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let finish = independent_postorder_v1(adjacency);
    let mut reverse = vec![Vec::new(); adjacency.len()];
    for (source, successors) in adjacency.iter().enumerate().rev() {
        for target in successors.iter().rev() {
            reverse[*target].push(source);
        }
    }
    for predecessors in reverse.iter_mut() {
        predecessors.sort_unstable();
        predecessors.dedup();
    }
    let mut assigned = vec![false; adjacency.len()];
    let mut components = Vec::new();
    for root in finish.into_iter().rev() {
        if assigned[root] {
            continue;
        }
        assigned[root] = true;
        let mut component = Vec::new();
        let mut pending = vec![root];
        while let Some(vertex) = pending.pop() {
            component.push(vertex);
            for predecessor in reverse[vertex].iter().rev() {
                if !assigned[*predecessor] {
                    assigned[*predecessor] = true;
                    pending.push(*predecessor);
                }
            }
        }
        component.sort_unstable();
        components.push(component);
    }
    components
}

fn independently_encode_identity_set_raw<T>(
    bytes: &mut Vec<u8>,
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if values
        .windows(2)
        .any(|pair| identity(&pair[0]) >= identity(&pair[1]))
    {
        return Err(I2paErrorV1::NonCanonicalOrder);
    }
    reconstruction_len(bytes, values.len(), meter)?;
    for value in values.iter() {
        reconstruction_bytes(bytes, identity(value), meter)?;
    }
    Ok(())
}

fn independently_encode_candidate_ordinal_v1(
    bytes: &mut Vec<u8>,
    candidate: Option<u32>,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    match candidate {
        Some(ordinal) => {
            reconstruction_push(bytes, 1, meter)?;
            reconstruction_append(bytes, &ordinal.to_le_bytes(), meter)
        }
        None => reconstruction_push(bytes, 0, meter),
    }
}

fn independently_encode_internal_reference_v1(
    bytes: &mut Vec<u8>,
    reference: &InternalCallableSccReferenceV5,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    reconstruction_push(bytes, 1, meter)?;
    reconstruction_append(bytes, &reference.source_member.to_le_bytes(), meter)?;
    reconstruction_bytes(bytes, reference.occurrence.canonical_bytes(), meter)?;
    reconstruction_push(bytes, reference.kind.tag(), meter)?;
    independently_encode_candidate_ordinal_v1(bytes, reference.candidate_ordinal, meter)?;
    reconstruction_append(bytes, &reference.target_member.to_le_bytes(), meter)
}

fn independently_encode_external_reference_v1(
    bytes: &mut Vec<u8>,
    reference: &ExternalCallableSccReferenceV5,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    reconstruction_push(bytes, 2, meter)?;
    reconstruction_append(bytes, &reference.source_member.to_le_bytes(), meter)?;
    reconstruction_bytes(bytes, reference.occurrence.canonical_bytes(), meter)?;
    reconstruction_push(bytes, reference.kind.tag(), meter)?;
    independently_encode_candidate_ordinal_v1(bytes, reference.candidate_ordinal, meter)?;
    reconstruction_bytes(bytes, reference.target_owner.canonical_bytes(), meter)?;
    reconstruction_append(bytes, &reference.target_entry_ordinal.to_le_bytes(), meter)
}

fn independently_encode_open_reference_v1(
    bytes: &mut Vec<u8>,
    reference: &OpenCallableSccReferenceV5,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    reconstruction_push(bytes, 3, meter)?;
    reconstruction_append(bytes, &reference.source_member.to_le_bytes(), meter)?;
    reconstruction_bytes(bytes, reference.dependency.canonical_bytes(), meter)
}

#[derive(Debug)]
struct IndependentlyRebuiltSccV1 {
    records: Box<[BehaviorSccRecordProjectionV1]>,
    condensation: CondensationAuthorityV5,
    authority: StableCallableSccAuthorityIdentityV5,
}

#[allow(clippy::too_many_arguments)]
fn independently_rebuild_graph_and_scc_v1(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<(StableLanguageCallGraphIdentityV5, IndependentlyRebuiltSccV1), I2paErrorV1> {
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        checked_sum(
            "I2-P-A reconstruction work",
            [
                owners.len(),
                occurrences.len(),
                direct.len(),
                candidate.len(),
                open.len(),
            ],
        )?,
    )?;
    let owner_index = owners
        .iter()
        .enumerate()
        .map(|(ordinal, owner)| (owner.canonical_bytes().to_vec(), ordinal))
        .collect::<BTreeMap<_, _>>();
    let occurrence_by_id = occurrences
        .iter()
        .map(|occurrence| {
            (
                occurrence.source_identity.canonical_bytes().to_vec(),
                occurrence,
            )
        })
        .collect::<BTreeMap<_, _>>();
    if owner_index.len() != owners.len() || occurrence_by_id.len() != occurrences.len() {
        return Err(I2paErrorV1::DuplicateRecord);
    }

    let mut graph_payload = Vec::new();
    independently_encode_identity_set_raw(
        &mut graph_payload,
        owners,
        |value| value.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_set_raw(
        &mut graph_payload,
        occurrences,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_set_raw(
        &mut graph_payload,
        direct,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_set_raw(
        &mut graph_payload,
        candidate,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    independently_encode_identity_set_raw(
        &mut graph_payload,
        open,
        |value| value.source_identity.canonical_bytes(),
        meter,
    )?;
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let graph = StableLanguageCallGraphIdentityV5::mint(session, graph_payload)?;

    let mut adjacency_sets = vec![BTreeSet::new(); owners.len()];
    let mut direct_by_source = vec![Vec::<usize>::new(); owners.len()];
    let mut candidate_by_source = vec![Vec::<usize>::new(); owners.len()];
    let mut open_by_source = vec![Vec::<usize>::new(); owners.len()];
    for (edge_index, edge) in direct.iter().enumerate() {
        let source = *owner_index
            .get(edge.source_owner.canonical_bytes())
            .ok_or(I2paErrorV1::ForeignRecord)?;
        let target = *owner_index
            .get(edge.target_owner.canonical_bytes())
            .ok_or(I2paErrorV1::ForeignRecord)?;
        adjacency_sets[source].insert(target);
        direct_by_source[source].push(edge_index);
    }
    for (edge_index, edge) in candidate.iter().enumerate() {
        let source = *owner_index
            .get(edge.source_owner.canonical_bytes())
            .ok_or(I2paErrorV1::ForeignRecord)?;
        let target = *owner_index
            .get(edge.target_owner.canonical_bytes())
            .ok_or(I2paErrorV1::ForeignRecord)?;
        adjacency_sets[source].insert(target);
        candidate_by_source[source].push(edge_index);
    }
    for (dependency_index, dependency) in open.iter().enumerate() {
        let source = *owner_index
            .get(dependency.source_owner.canonical_bytes())
            .ok_or(I2paErrorV1::ForeignRecord)?;
        open_by_source[source].push(dependency_index);
    }
    let adjacency = adjacency_sets
        .into_iter()
        .map(|successors| successors.into_iter().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        checked_sum(
            "I2-P-A reconstruction work",
            std::iter::once(owners.len()).chain(adjacency.iter().map(Vec::len)),
        )?,
    )?;
    let components = independent_components_v1(&adjacency);
    let mut raw_records = Vec::with_capacity(components.len());
    for component in components {
        let member_set = component.iter().copied().collect::<BTreeSet<_>>();
        let members = component
            .iter()
            .map(|index| owners[*index].clone())
            .collect::<Vec<_>>();
        let member_ordinal = component
            .iter()
            .enumerate()
            .map(|(ordinal, index)| {
                Ok((
                    *index,
                    u32::try_from(ordinal).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>, I2paErrorV1>>()?;
        let mut internal = Vec::new();
        let mut external = Vec::new();
        let mut open_references = Vec::new();
        for source in component.iter().copied() {
            for edge_index in direct_by_source[source].iter().copied() {
                let edge = &direct[edge_index];
                let target = owner_index[edge.target_owner.canonical_bytes()];
                let occurrence = occurrence_by_id
                    .get(edge.occurrence.canonical_bytes())
                    .ok_or(I2paErrorV1::MissingRecord)?;
                if member_set.contains(&target) {
                    internal.push(InternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: None,
                        target_member: member_ordinal[&target],
                    });
                } else {
                    external.push(ExternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: None,
                        target_owner: edge.target_owner.clone(),
                        target_entry_ordinal: 0,
                    });
                }
            }
            for edge_index in candidate_by_source[source].iter().copied() {
                let edge = &candidate[edge_index];
                let target = owner_index[edge.target_owner.canonical_bytes()];
                let occurrence = occurrence_by_id
                    .get(edge.occurrence.canonical_bytes())
                    .ok_or(I2paErrorV1::MissingRecord)?;
                if member_set.contains(&target) {
                    internal.push(InternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: Some(edge.ordinal),
                        target_member: member_ordinal[&target],
                    });
                } else {
                    external.push(ExternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: Some(edge.ordinal),
                        target_owner: edge.target_owner.clone(),
                        target_entry_ordinal: 0,
                    });
                }
            }
            for dependency_index in open_by_source[source].iter().copied() {
                open_references.push(OpenCallableSccReferenceV5 {
                    source_member: member_ordinal[&source],
                    dependency: open[dependency_index].source_identity.clone(),
                });
            }
        }
        meter.charge(
            I2paMeteredResourceV1::ReconstructionWork,
            checked_sum(
                "I2-P-A reconstruction work",
                [
                    members.len(),
                    internal.len(),
                    external.len(),
                    open_references.len(),
                    sort_work(internal.len())?,
                    sort_work(external.len())?,
                    sort_work(open_references.len())?,
                ],
            )?,
        )?;
        internal.sort();
        external.sort();
        open_references.sort();
        let completeness = if open_references.is_empty() {
            CallTopologyCompletenessV5::Closed
        } else {
            CallTopologyCompletenessV5::ContainsOpenIndirect
        };
        let mut payload = Vec::new();
        reconstruction_push(&mut payload, completeness.tag(), meter)?;
        independently_encode_identity_set_raw(
            &mut payload,
            &members,
            |member| member.canonical_bytes(),
            meter,
        )?;
        reconstruction_push(&mut payload, 1, meter)?;
        reconstruction_len(&mut payload, internal.len(), meter)?;
        for reference in internal.iter() {
            independently_encode_internal_reference_v1(&mut payload, reference, meter)?;
        }
        reconstruction_push(&mut payload, 2, meter)?;
        reconstruction_len(&mut payload, external.len(), meter)?;
        for reference in external.iter() {
            independently_encode_external_reference_v1(&mut payload, reference, meter)?;
        }
        reconstruction_push(&mut payload, 3, meter)?;
        reconstruction_len(&mut payload, open_references.len(), meter)?;
        for reference in open_references.iter() {
            independently_encode_open_reference_v1(&mut payload, reference, meter)?;
        }
        meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
        let source_identity = StableCanonicalCallableSccRecordIdentityV5::mint(session, payload)?;
        raw_records.push(BehaviorSccRecordProjectionV1 {
            completeness,
            members: members.into_boxed_slice(),
            internal_references: internal.into_boxed_slice(),
            external_references: external.into_boxed_slice(),
            open_references: open_references.into_boxed_slice(),
            source_identity,
        });
    }
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(raw_records.len())?,
    )?;
    raw_records.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));

    let mut owner_to_scc = BTreeMap::new();
    for (scc, record) in raw_records.iter().enumerate() {
        for owner in record.members.iter() {
            if owner_to_scc
                .insert(owner.canonical_bytes().to_vec(), scc)
                .is_some()
            {
                return Err(I2paErrorV1::SccOrCondensationMismatch);
            }
        }
    }
    if owner_to_scc.len() != owners.len() {
        return Err(I2paErrorV1::SccOrCondensationMismatch);
    }
    let mut dependency_pairs = BTreeSet::new();
    for (source, targets) in adjacency.iter().enumerate() {
        for target in targets.iter().copied() {
            let caller = owner_to_scc[owners[source].canonical_bytes()];
            let callee = owner_to_scc[owners[target].canonical_bytes()];
            if caller != callee {
                dependency_pairs.insert((caller, callee));
            }
        }
    }
    let mut remaining = vec![0usize; raw_records.len()];
    let mut callers = vec![Vec::<usize>::new(); raw_records.len()];
    for (caller, callee) in dependency_pairs.iter().copied() {
        remaining[caller] =
            remaining[caller]
                .checked_add(1)
                .ok_or(I2paErrorV1::ResourceCounterOverflow(
                    "I2-P-A reconstruction work",
                ))?;
        callers[callee].push(caller);
    }
    let mut ready = BTreeSet::new();
    for (scc, remaining) in remaining.iter().enumerate() {
        if *remaining == 0 {
            ready.insert((
                raw_records[scc].source_identity.canonical_bytes().to_vec(),
                scc,
            ));
        }
    }
    let mut callee_first = Vec::with_capacity(raw_records.len());
    while let Some((key, scc)) = ready.iter().next().cloned() {
        ready.remove(&(key, scc));
        callee_first.push(u32::try_from(scc).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?);
        for caller in callers[scc].iter().copied() {
            remaining[caller] -= 1;
            if remaining[caller] == 0 {
                ready.insert((
                    raw_records[caller]
                        .source_identity
                        .canonical_bytes()
                        .to_vec(),
                    caller,
                ));
            }
        }
    }
    if callee_first.len() != raw_records.len() {
        return Err(I2paErrorV1::SccOrCondensationMismatch);
    }
    let pairs = dependency_pairs
        .into_iter()
        .map(|(caller, callee)| {
            Ok((
                u32::try_from(caller).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?,
                u32::try_from(callee).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?,
            ))
        })
        .collect::<Result<Vec<_>, I2paErrorV1>>()?;
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        checked_sum(
            "I2-P-A reconstruction work",
            [pairs.len(), callee_first.len()],
        )?,
    )?;
    let mut condensation_payload = Vec::new();
    reconstruction_len(&mut condensation_payload, pairs.len(), meter)?;
    for (caller, callee) in pairs.iter() {
        reconstruction_append(&mut condensation_payload, &caller.to_le_bytes(), meter)?;
        reconstruction_append(&mut condensation_payload, &callee.to_le_bytes(), meter)?;
    }
    reconstruction_len(&mut condensation_payload, callee_first.len(), meter)?;
    for scc in callee_first.iter() {
        reconstruction_append(&mut condensation_payload, &scc.to_le_bytes(), meter)?;
    }
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let condensation_identity =
        StableCondensationAuthorityIdentityV5::mint(session, condensation_payload)?;
    let condensation = CondensationAuthorityV5 {
        dependency_pairs: pairs.into_boxed_slice(),
        callee_first_order: callee_first.into_boxed_slice(),
        identity: condensation_identity,
    };
    let mut authority_payload = Vec::new();
    reconstruction_bytes(&mut authority_payload, graph.canonical_bytes(), meter)?;
    independently_encode_identity_set_raw(
        &mut authority_payload,
        &raw_records,
        |record| record.source_identity.canonical_bytes(),
        meter,
    )?;
    reconstruction_bytes(
        &mut authority_payload,
        condensation.identity.canonical_bytes(),
        meter,
    )?;
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let authority = StableCallableSccAuthorityIdentityV5::mint(session, authority_payload)?;
    Ok((
        graph,
        IndependentlyRebuiltSccV1 {
            records: raw_records.into_boxed_slice(),
            condensation,
            authority,
        },
    ))
}

fn independently_reconstruct_behavior(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
    meter: &mut I2paMeterV1,
) -> Result<CallableBehaviorTopologyWitnessV1, I2paErrorV1> {
    // This path owns separate projection, graph/SCC reconstruction, and
    // canonical encoding logic.  Only primitive byte writers and stable mint
    // machinery are shared with the authoritative path.
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        checked_sum(
            "I2-P-A reconstruction work",
            [
                core.predecessor.shadow.owners.len(),
                core.occurrences.len(),
                core.direct_edges.len(),
                core.candidate_edges.len(),
                core.open_dependencies.len(),
                core.iterations.len(),
            ],
        )?,
    )?;
    let mut owners = core
        .predecessor
        .shadow
        .owners
        .iter()
        .rev()
        .map(|(_, owner)| owner.clone())
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(owners.len())?,
    )?;
    owners.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
    if owners
        .windows(2)
        .any(|pair| pair[0].canonical_bytes() >= pair[1].canonical_bytes())
    {
        return Err(I2paErrorV1::NonCanonicalOrder);
    }

    let mut occurrences = core
        .occurrences
        .iter()
        .rev()
        .map(|occurrence| BehaviorCallOccurrenceV1 {
            source_owner: occurrence.source_owner.clone(),
            structural_path: occurrence.structural_path.clone(),
            kind: occurrence.kind,
            callback_component_path: occurrence.callback_component_path.clone(),
            source_identity: occurrence.identity.clone(),
        })
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(occurrences.len())?,
    )?;
    occurrences.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));

    let mut direct = core
        .direct_edges
        .iter()
        .rev()
        .map(|edge| BehaviorDirectRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(direct.len())?,
    )?;
    direct.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut candidate = core
        .candidate_edges
        .iter()
        .rev()
        .map(|edge| BehaviorCandidateRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            ordinal: edge.ordinal,
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(candidate.len())?,
    )?;
    candidate.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut open = core
        .open_dependencies
        .iter()
        .rev()
        .map(|dependency| BehaviorOpenDependencyV1 {
            occurrence: dependency.occurrence.clone(),
            source_owner: dependency.source_owner.clone(),
            semantic_protocol: dependency.semantic_protocol.clone(),
            kind: dependency.kind,
            source_identity: dependency.identity.clone(),
        })
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(open.len())?,
    )?;
    open.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut iterations = core
        .iterations
        .iter()
        .rev()
        .map(|iteration| BehaviorIterationV1 {
            owner: iteration.owner.clone(),
            occurrence_path: iteration.occurrence_path.clone(),
            capture_components: iteration.capture_components,
            source_identity: iteration.identity.clone(),
        })
        .collect::<Vec<_>>();
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        sort_work(iterations.len())?,
    )?;
    iterations.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));

    independently_validate_relation_partition_v1(
        &owners,
        &occurrences,
        &direct,
        &candidate,
        &open,
        meter,
    )?;
    let (graph, rebuilt_scc) = independently_rebuild_graph_and_scc_v1(
        &owners,
        &occurrences,
        &direct,
        &candidate,
        &open,
        session,
        meter,
    )?;
    let payload = independently_encode_behavior(
        &owners,
        &occurrences,
        &direct,
        &candidate,
        &open,
        &iterations,
        &graph,
        &rebuilt_scc.records,
        &rebuilt_scc.condensation.identity,
        &rebuilt_scc.authority,
        meter,
    )?;
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let identity = StableCallableBehaviorTopologyWitnessIdentityV1::mint(session, payload)?;
    Ok(CallableBehaviorTopologyWitnessV1 {
        owners: owners.into_boxed_slice(),
        occurrences: occurrences.into_boxed_slice(),
        direct_relations: direct.into_boxed_slice(),
        candidate_relations: candidate.into_boxed_slice(),
        open_dependencies: open.into_boxed_slice(),
        iterations: iterations.into_boxed_slice(),
        graph,
        scc_records: rebuilt_scc.records,
        condensation: rebuilt_scc.condensation,
        scc_authority: rebuilt_scc.authority,
        identity,
    })
}

fn behavior_witness_equal(
    left: &CallableBehaviorTopologyWitnessV1,
    right: &CallableBehaviorTopologyWitnessV1,
) -> bool {
    left.owners == right.owners
        && left.occurrences == right.occurrences
        && left.direct_relations == right.direct_relations
        && left.candidate_relations == right.candidate_relations
        && left.open_dependencies == right.open_dependencies
        && left.iterations == right.iterations
        && left.graph == right.graph
        && left.scc_records == right.scc_records
        && left.condensation == right.condensation
        && left.scc_authority == right.scc_authority
        && left.identity == right.identity
        && left.identity.canonical_bytes() == right.identity.canonical_bytes()
}

fn independently_compare_bytes(
    left: &[u8],
    right: &[u8],
    meter: &mut I2paMeterV1,
    mismatch: I2paErrorV1,
) -> Result<(), I2paErrorV1> {
    let work = 1usize.checked_add(left.len().max(right.len())).ok_or(
        I2paErrorV1::ResourceCounterOverflow("I2-P-A reconstruction work"),
    )?;
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, work)?;
    if left != right {
        return Err(mismatch);
    }
    Ok(())
}

fn independently_validate_provisional(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    frozen_reconstruction: &IndependentReconstructionReportV1,
    frozen_v4: &V4CorrespondenceReportV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let mode = eligible.core.identity.mode();
    for (actual, domain, canonical) in [
        (
            eligible.identity.mode(),
            EligibleTopologyRootV1::domain(mode),
            eligible.identity.canonical_bytes(),
        ),
        (
            exact.identity.mode(),
            ExactSourceWitnessRootV1::domain(mode),
            exact.identity.canonical_bytes(),
        ),
        (
            binding.identity.mode(),
            SourceBehaviorBindingRootV1::domain(mode),
            binding.identity.canonical_bytes(),
        ),
        (
            reconstruction.identity.mode(),
            PrivateI2paReconstructionRootV1::domain(mode),
            reconstruction.identity.canonical_bytes(),
        ),
        (
            frozen_reconstruction.witness.identity.mode(),
            ReconstructionWitnessRootV1::domain(mode),
            frozen_reconstruction.witness.identity.canonical_bytes(),
        ),
        (
            frozen_v4.identity.mode(),
            V4CorrespondenceRootV1::domain(mode),
            frozen_v4.identity.canonical_bytes(),
        ),
    ] {
        entry_root_validate_precharge(mode, actual, domain, canonical, meter)?;
    }
    eligible
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;
    exact.identity.validate_for(mode)?;
    behavior.identity.validate()?;
    binding.identity.validate_for(mode)?;
    indexes.identity.validate()?;
    reconstruction.identity.validate_for(mode)?;
    frozen_reconstruction
        .witness
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;
    frozen_v4
        .identity
        .validate_for_observed(mode, &AuthorityObservationV1::disabled())?;

    let mut session = i2pa_identity_session();
    #[cfg(test)]
    let expected_transport = neutral_front_window::mapped_error(
        neutral_front_window::Site::PIndependentTransportCall,
        neutral_front_window::Site::PIndependentTransportReturn,
        || {
            reconstruct_transport_for_x(
                module,
                eligible,
                SourceTransportPeakPhaseV1::Independent,
                meter,
            )
        },
    )?;
    #[cfg(not(test))]
    let expected_transport = reconstruct_transport_for_x(
        module,
        eligible,
        SourceTransportPeakPhaseV1::Independent,
        meter,
    )?;
    // Use the fresh independent projection, never stored X as an operand oracle.
    let expected_transport_encoding = independently_count_transport_encoding_for_x(
        module,
        eligible,
        expected_transport.as_deref(),
        meter,
    )?;
    compare_transport_for_x(
        exact.source_transport.as_deref(),
        expected_transport.as_deref(),
        meter,
    )?;
    let expected_forms = generated_forms::project(module, meter)?;
    generated_forms::independently_validate(module, expected_forms.as_deref(), meter)?;
    match (exact.generated_forms.as_deref(), expected_forms.as_deref()) {
        (None, None) => {}
        (Some(actual), Some(expected)) => {
            independently_compare_bytes(actual, expected, meter, I2paErrorV1::ExactWitnessMismatch)?
        }
        _ => return Err(I2paErrorV1::ExactWitnessMismatch),
    }
    let expected_exact_payload = independently_encode_exact_source(
        &eligible.identity,
        expected_transport.as_deref(),
        expected_forms.as_deref(),
        meter,
    )?;
    drop(expected_transport);
    drop(expected_forms);
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let expected_exact = ExactSourceWitnessRootV1::mint_metered(
        &mut session,
        expected_exact_payload,
        mode,
        meter,
        true,
    )?;
    independently_compare_bytes(
        exact.identity.canonical_bytes(),
        expected_exact.canonical_bytes(),
        meter,
        I2paErrorV1::ExactWitnessMismatch,
    )?;
    entry_root_work(
        mode,
        checked_sum(
            "EntryV1 exact structural comparison",
            [
                exact
                    .source_identity
                    .canonical_bytes()
                    .len()
                    .max(eligible.identity.canonical_bytes().len()),
                exact
                    .identity
                    .canonical_bytes()
                    .len()
                    .max(expected_exact.canonical_bytes().len()),
            ],
        )?,
        meter,
    )?;
    if exact.source_identity != eligible.identity || exact.identity != expected_exact {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }

    let expected_behavior =
        independently_reconstruct_behavior(&eligible.core, &mut session, meter)?;
    independently_compare_bytes(
        behavior.identity.canonical_bytes(),
        expected_behavior.identity.canonical_bytes(),
        meter,
        I2paErrorV1::BehaviorWitnessMismatch,
    )?;
    meter.charge(
        I2paMeteredResourceV1::ReconstructionWork,
        independently_count_behavior_records(&expected_behavior)?,
    )?;
    if !behavior_witness_equal(behavior, &expected_behavior) {
        return Err(I2paErrorV1::BehaviorWitnessMismatch);
    }

    let mut expected_binding_payload = Vec::new();
    reconstruction_append(
        &mut expected_binding_payload,
        &selected_p_schema(mode).to_le_bytes(),
        meter,
    )?;
    reconstruction_bytes(
        &mut expected_binding_payload,
        exact.identity.canonical_bytes(),
        meter,
    )?;
    reconstruction_bytes(
        &mut expected_binding_payload,
        expected_behavior.identity.canonical_bytes(),
        meter,
    )?;
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let expected_binding = SourceBehaviorBindingRootV1::mint_metered(
        &mut session,
        expected_binding_payload,
        mode,
        meter,
        true,
    )?;
    independently_compare_bytes(
        binding.identity.canonical_bytes(),
        expected_binding.canonical_bytes(),
        meter,
        I2paErrorV1::SourceBehaviorBindingMismatch,
    )?;
    entry_root_work(
        mode,
        checked_sum(
            "EntryV1 binding structural comparison",
            [
                binding
                    .exact_source
                    .canonical_bytes()
                    .len()
                    .max(exact.identity.canonical_bytes().len()),
                binding
                    .identity
                    .canonical_bytes()
                    .len()
                    .max(expected_binding.canonical_bytes().len()),
            ],
        )?,
        meter,
    )?;
    if binding.exact_source != exact.identity
        || binding.behavior != behavior.identity
        || binding.identity != expected_binding
    {
        return Err(I2paErrorV1::SourceBehaviorBindingMismatch);
    }

    let expected_entries = independently_expected_index_entries(behavior, meter)?;
    let expected_index_payload = independently_encode_indexes(&expected_entries, meter)?;
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let expected_index_identity =
        StablePrivateI2paDerivedIndexesIdentityV1::mint(&mut session, expected_index_payload)?;
    independently_compare_bytes(
        indexes.identity.canonical_bytes(),
        expected_index_identity.canonical_bytes(),
        meter,
        I2paErrorV1::DerivedIndexMismatch,
    )?;
    if indexes.entries != expected_entries || indexes.identity != expected_index_identity {
        return Err(I2paErrorV1::DerivedIndexMismatch);
    }

    let mut expected_reconstruction_payload = Vec::new();
    reconstruction_append(
        &mut expected_reconstruction_payload,
        &selected_p_schema(mode).to_le_bytes(),
        meter,
    )?;
    for value in [
        eligible.identity.canonical_bytes(),
        exact.identity.canonical_bytes(),
        behavior.identity.canonical_bytes(),
        binding.identity.canonical_bytes(),
        indexes.identity.canonical_bytes(),
        frozen_reconstruction.witness.identity.canonical_bytes(),
        frozen_v4.identity.canonical_bytes(),
    ] {
        reconstruction_bytes(&mut expected_reconstruction_payload, value, meter)?;
    }
    meter.charge(I2paMeteredResourceV1::ReconstructionWork, 1)?;
    let expected_reconstruction = PrivateI2paReconstructionRootV1::mint_metered(
        &mut session,
        expected_reconstruction_payload,
        mode,
        meter,
        true,
    )?;
    independently_compare_bytes(
        reconstruction.identity.canonical_bytes(),
        expected_reconstruction.canonical_bytes(),
        meter,
        I2paErrorV1::ReconstructionMismatch,
    )?;
    entry_root_work(
        mode,
        checked_sum(
            "EntryV1 reconstruction structural comparison",
            [
                reconstruction
                    .source
                    .canonical_bytes()
                    .len()
                    .max(eligible.identity.canonical_bytes().len()),
                reconstruction
                    .exact
                    .canonical_bytes()
                    .len()
                    .max(exact.identity.canonical_bytes().len()),
                reconstruction
                    .binding
                    .canonical_bytes()
                    .len()
                    .max(binding.identity.canonical_bytes().len()),
                reconstruction
                    .frozen_reconstruction
                    .canonical_bytes()
                    .len()
                    .max(
                        frozen_reconstruction
                            .witness
                            .identity
                            .canonical_bytes()
                            .len(),
                    ),
                reconstruction
                    .frozen_v4
                    .canonical_bytes()
                    .len()
                    .max(frozen_v4.identity.canonical_bytes().len()),
                reconstruction
                    .identity
                    .canonical_bytes()
                    .len()
                    .max(expected_reconstruction.canonical_bytes().len()),
            ],
        )?,
        meter,
    )?;
    if reconstruction.source != eligible.identity
        || reconstruction.exact != exact.identity
        || reconstruction.behavior != behavior.identity
        || reconstruction.binding != binding.identity
        || reconstruction.indexes != indexes.identity
        || reconstruction.frozen_reconstruction != frozen_reconstruction.witness.identity
        || reconstruction.frozen_v4 != frozen_v4.identity
        || reconstruction.identity != expected_reconstruction
    {
        return Err(I2paErrorV1::ReconstructionMismatch);
    }
    // Reserve the selected-root commit comparisons before readiness freezes
    // the meter. The original terminal plan remains unchanged.
    entry_root_work(
        mode,
        checked_sum(
            "EntryV1 commit root comparisons",
            [
                eligible.identity.canonical_bytes().len(),
                exact.identity.canonical_bytes().len(),
            ],
        )?,
        meter,
    )?;
    if meter.entry_root_cost
        != independently_count_entry_root_cost(
            eligible,
            exact,
            binding,
            reconstruction,
            frozen_reconstruction,
            frozen_v4,
        )?
    {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    validate_transport_encoding_observations(expected_transport_encoding, meter)?;
    Ok(())
}

fn source_authorities(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
) -> Result<SourceOwnerAuthoritySetV1, I2paErrorV1> {
    source_authorities_observed(module, mode, &AuthorityObservationV1::disabled())
}

fn source_authorities_observed(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<SourceOwnerAuthoritySetV1, I2paErrorV1> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    match mode {
        PrivateI2paSourceModeV1::Production => {
            SourceOwnerAuthoritySetV1::production_observed(module, authority_observer)
                .map_err(|error| observed_i2pa_error(authority_observer, error.into()))
        }
        #[cfg(test)]
        PrivateI2paSourceModeV1::Fixture(ordinals) => {
            SourceOwnerAuthoritySetV1::fixture_observed(module, ordinals, authority_observer)
                .map_err(|error| observed_i2pa_error(authority_observer, error.into()))
        }
    }
}

fn derive_frozen_source_inputs(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    derive_frozen_source_inputs_observed(module, mode, &AuthorityObservationV1::disabled())
}

fn derive_frozen_source_inputs_observed(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    derive_frozen_source_inputs_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        mode,
        authority_observer,
    )
}

fn derive_frozen_source_inputs_selected_observed(
    entry_mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    derive_frozen_source_inputs_compatibility_selected_observed(
        entry_mode,
        InvocationCompatibilityRule::V1,
        module,
        mode,
        authority_observer,
    )
}

// C V2 is compositional: this producer derives I1 from the exact opened
// module/sources. The independent counterpart below authenticates full I1
// first, then B and selected C. The accessor cannot certify arbitrary pairs.
fn derive_frozen_source_inputs_compatibility_selected_observed(
    entry_mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    derive_frozen_source_inputs_with_census_observed(
        entry_mode,
        rule,
        module,
        mode,
        authority_observer,
        None,
    )
}

fn derive_frozen_source_inputs_with_census_observed(
    entry_mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    authority_observer: &AuthorityObservationV1,
    census: Option<dimension_acquisition::b12::Retained>,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    derive_frozen_source_inputs_with_totals_observed(
        entry_mode,
        rule,
        module,
        mode,
        authority_observer,
        census,
        None,
    )
}

/// C4 Slice 3: the producer route. On the authenticated route the checked
/// scan totals reach I1's two full scans, A's two forward calls and B's helper
/// scans; every other entrance passes None and reconciles nothing.
fn derive_frozen_source_inputs_with_totals_observed(
    entry_mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    authority_observer: &AuthorityObservationV1,
    census: Option<dimension_acquisition::b12::Retained>,
    totals: Option<&c4_source_scan::ScanTotals>,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
    let sources = Box::new(source_authorities_observed(
        module,
        mode,
        authority_observer,
    )?);
    authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
    let shadow = Box::new(
        match entry_mode {
            EntryDerivationModeV1::Baseline => {
                derive_shadow_totals_observed(module, &sources, totals, authority_observer)
            }
            EntryDerivationModeV1::EntryV1 => derive_shadow_with_order_totals_observed(
                module,
                &sources,
                I1Limits::default(),
                TraversalOrder::Forward,
                entry_mode,
                totals,
                authority_observer,
            ),
        }
        .map_err(|error| observed_i2pa_error(authority_observer, error.into()))?,
    );
    authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
    let traversal = Box::new(neutral_mapped_edge!(
        0x5211,
        0x6211,
        i2b_candidate_origin::derive_origin_replay_totals_observed(
            module,
            &shadow,
            totals,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?);
    authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
    let ordinary = Box::new(neutral_mapped_edge!(
        0x5212,
        0x6212,
        i2b_candidate_origin::derive_ordinary_origin_replay_totals_observed(
            module,
            &shadow,
            totals,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?);
    if let Some(census) = census {
        neutral_mapped_edge!(
            0x6165,
            0x6166,
            b12_boundary::check(
                census,
                module,
                &shadow,
                &traversal,
                &ordinary,
                authority_observer,
            )
        )?;
    }
    authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
    let subjects = Box::new(neutral_mapped_edge!(
        0x5213,
        0x6213,
        i2b_subject_requirement::derive_subject_requirements_totals_observed(
            module,
            &shadow,
            &traversal,
            &ordinary,
            entry_mode,
            totals,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?);
    authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
    let meets = Box::new(neutral_mapped_edge!(
        0x5214,
        0x6214,
        i2b_candidate_protocol_meet::derive_candidate_protocol_meets_selected_observed(
            module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
            entry_mode,
            rule,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?);
    Ok(Box::new(FrozenI2paSourceInputsV1 {
        sources,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        #[cfg(test)]
        drop_sentinel: capacity_diagnostic::FrozenInputsDropSentinelV1::default(),
    }))
}

fn independently_validate_frozen_source_inputs(
    module: &MonoCatModule,
    inputs: &FrozenI2paSourceInputsV1,
) -> Result<(), I2paErrorV1> {
    independently_validate_frozen_source_inputs_observed(
        module,
        inputs,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_frozen_source_inputs_observed(
    module: &MonoCatModule,
    inputs: &FrozenI2paSourceInputsV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    independently_validate_frozen_source_inputs_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        inputs,
        authority_observer,
    )
}

fn independently_validate_frozen_source_inputs_selected_observed(
    entry_mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    inputs: &FrozenI2paSourceInputsV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    independently_validate_frozen_source_inputs_compatibility_selected_observed(
        entry_mode,
        InvocationCompatibilityRule::V1,
        module,
        inputs,
        authority_observer,
    )
}

fn independently_validate_frozen_source_inputs_compatibility_selected_observed(
    entry_mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    module: &MonoCatModule,
    inputs: &FrozenI2paSourceInputsV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    independently_validate_frozen_source_inputs_with_totals_observed(
        entry_mode,
        rule,
        module,
        inputs,
        None,
        authority_observer,
    )
}

/// C4 Slice 3: reverse F authentication. The authenticated totals reach I1's
/// two reverse scans, A's two reverse calls and B's reverse helper scans.
fn independently_validate_frozen_source_inputs_with_totals_observed(
    entry_mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    module: &MonoCatModule,
    inputs: &FrozenI2paSourceInputsV1,
    totals: Option<&c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if inputs.shadow.root.mode() != entry_mode {
        return Err(I1Error::EntryDerivationModeMismatch.into());
    }
    // Complete independent shadow/root validation before the A/B/C replays.
    // All reconstruction and copy charges remain; only owner overlap changes.
    {
        let reconstructed = derive_shadow_with_order_totals_observed(
            module,
            &inputs.sources,
            I1Limits::default(),
            TraversalOrder::Reverse,
            entry_mode,
            totals,
            authority_observer,
        )
        .map_err(|error| observed_i2pa_error(authority_observer, error.into()))?;
        #[cfg(test)]
        let reconstructed = authority_observer.validation_owner("epoch P shadow", reconstructed);
        let stored = &inputs.shadow;
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 7)?;
        authority_observer.precharge_structural_equality(
            shadow_authority_structural_equality_bound(stored)?,
            shadow_authority_structural_equality_bound(&reconstructed)?,
        )?;
        if stored.semantic != reconstructed.semantic
            || stored.owners != reconstructed.owners
            || stored.relations != reconstructed.relations
            || stored.definition_usage != reconstructed.definition_usage
            || stored.capture_contracts != reconstructed.capture_contracts
            || stored.recursive_current != reconstructed.recursive_current
            || stored.ordinary_rule != reconstructed.ordinary_rule
            || stored.initializer_entries != reconstructed.initializer_entries
            || stored.root != reconstructed.root
        {
            return Err(I2paErrorV1::SourceAuthority(
                I1Error::ReconstructionMismatch,
            ));
        }
        let stored_payload = canonical_shadow_payload_selected_observed(
            &stored.semantic,
            &stored.owners,
            &stored.relations,
            &stored.definition_usage,
            &stored.capture_contracts,
            &stored.recursive_current,
            stored.initializer_entries.as_ref(),
            authority_observer,
        )
        .map_err(|error| observed_i2pa_error(authority_observer, error.into()))?;
        #[cfg(test)]
        let stored_payload =
            authority_observer.validation_owner("epoch P stored payload", stored_payload);
        let reconstructed_payload = canonical_shadow_payload_selected_observed(
            &reconstructed.semantic,
            &reconstructed.owners,
            &reconstructed.relations,
            &reconstructed.definition_usage,
            &reconstructed.capture_contracts,
            &reconstructed.recursive_current,
            reconstructed.initializer_entries.as_ref(),
            authority_observer,
        )
        .map_err(|error| observed_i2pa_error(authority_observer, error.into()))?;
        #[cfg(test)]
        let reconstructed_payload = authority_observer
            .validation_owner("epoch P reconstructed payload", reconstructed_payload);
        if !authority_observer.compare_bytes(&stored_payload, &reconstructed_payload)?
            || !authority_observer.compare_bytes(
                stored.root.canonical_bytes(),
                reconstructed.root.canonical_bytes(),
            )?
        {
            return Err(I2paErrorV1::SourceAuthority(
                I1Error::ReconstructionMismatch,
            ));
        }
        stored
            .root
            .validate_for_observed(entry_mode, authority_observer)?;
    }
    #[cfg(test)]
    authority_observer.operation_boundary("epoch P replay begins", false);
    neutral_mapped_edge!(
        0x5215,
        0x6215,
        i2b_candidate_origin::independently_reconstruct_origin_replay_totals_observed(
            module,
            &inputs.shadow,
            &inputs.traversal,
            totals,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?;
    neutral_mapped_edge!(
        0x5216,
        0x6216,
        i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay_totals_observed(
            module,
            &inputs.shadow,
            &inputs.ordinary,
            totals,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?;
    neutral_mapped_edge!(
        0x5217,
        0x6217,
        i2b_subject_requirement::independently_reconstruct_subject_requirements_totals_observed(
            module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            entry_mode,
            totals,
            authority_observer,
        )
        .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure))
    )?;
    neutral_mapped_edge!(0x5218, 0x6218,
        i2b_candidate_protocol_meet::independently_reconstruct_candidate_protocol_meets_selected_observed(
        module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
        &inputs.meets,
        entry_mode,
        rule,
        authority_observer,
    )
    .map_err(|_| observed_i2pa_error(authority_observer, I2paErrorV1::FrozenSourceFailure)))?;
    Ok(())
}

fn injected(
    requested: Option<I2paFailureStageV1>,
    stage: I2paFailureStageV1,
) -> Result<(), RejectedAuthorityWithoutSourceV1> {
    if requested == Some(stage) {
        return Err(RejectedAuthorityWithoutSourceV1 {
            stage,
            error: I2paErrorV1::InjectedFailure(stage),
            blocked: None,
        });
    }
    Ok(())
}

fn reject(stage: I2paFailureStageV1, error: I2paErrorV1) -> RejectedAuthorityWithoutSourceV1 {
    RejectedAuthorityWithoutSourceV1 {
        stage,
        error,
        blocked: None,
    }
}

fn validate_frozen_candidate_source(
    module: &MonoCatModule,
    frozen: &PrivateProspectiveCallableTopologyV5Outcome,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<(), RejectedAuthorityWithoutSourceV1> {
    validate_frozen_candidate_source_observed(
        module,
        frozen,
        requested_failure,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_frozen_candidate_source_observed(
    module: &MonoCatModule,
    frozen: &PrivateProspectiveCallableTopologyV5Outcome,
    requested_failure: Option<I2paFailureStageV1>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), RejectedAuthorityWithoutSourceV1> {
    validate_frozen_candidate_source_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        frozen,
        requested_failure,
        authority_observer,
    )
}

fn validate_frozen_candidate_source_selected_observed(
    mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    frozen: &PrivateProspectiveCallableTopologyV5Outcome,
    requested_failure: Option<I2paFailureStageV1>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), RejectedAuthorityWithoutSourceV1> {
    injected(requested_failure, I2paFailureStageV1::EligibilityValidation)?;
    independently_reconstruct_private_prospective_topology_selected_observed(
        mode,
        module,
        frozen,
        authority_observer,
    )
    .map_err(|error| {
        reject(
            I2paFailureStageV1::SuccessfulSourceValidation,
            observed_i2pa_error(authority_observer, I2paErrorV1::ProspectiveTopology(error)),
        )
    })?;
    injected(
        requested_failure,
        I2paFailureStageV1::SuccessfulSourceValidation,
    )
}

#[derive(Debug)]
struct PreparedI2paWitnessStageV1 {
    eligible: Box<SealedEligibleCallableTopologyV5AuthorityV1>,
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    frozen_reconstruction: IndependentReconstructionReportV1,
    frozen_v4_correspondence: V4CorrespondenceReportV1,
    meter: Box<I2paMeterV1>,
    identity_session: Box<I1Session>,
    source_records: usize,
    exact_witness: Box<ExactCallableTopologyV5SourceWitnessV1>,
    behavior_witness: Box<CallableBehaviorTopologyWitnessV1>,
}

fn prepare_i2pa_witness_stage_v1(
    module: &MonoCatModule,
    eligible: Box<SealedEligibleCallableTopologyV5AuthorityV1>,
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    frozen_reconstruction: IndependentReconstructionReportV1,
    frozen_v4_correspondence: V4CorrespondenceReportV1,
    mut meter: Box<I2paMeterV1>,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<Box<PreparedI2paWitnessStageV1>, RejectedAuthorityWithoutSourceV1> {
    let source_records = source_record_census(module)
        .map_err(|error| reject(I2paFailureStageV1::SuccessfulSourceValidation, error))?;

    reserve_peak_before_witness_construction(
        module,
        source_records,
        &eligible,
        &frozen_adjuncts,
        &mut meter,
    )
    .map_err(|error| reject(I2paFailureStageV1::SuccessfulSourceValidation, error))?;

    let mut identity_session = Box::new(i2pa_identity_session());
    let exact_witness = Box::new(
        derive_exact_source_witness(module, &eligible, &mut identity_session, &mut meter)
            .map_err(|error| reject(I2paFailureStageV1::ExactWitnessConstruction, error))?,
    );
    injected(
        requested_failure,
        I2paFailureStageV1::ExactWitnessConstruction,
    )?;
    let behavior_witness = derive_behavior_witness_staged(
        &eligible.core,
        &mut identity_session,
        &mut meter,
        requested_failure,
    )?;
    Ok(Box::new(PreparedI2paWitnessStageV1 {
        eligible,
        frozen_adjuncts,
        frozen_reconstruction,
        frozen_v4_correspondence,
        meter,
        identity_session,
        source_records,
        exact_witness,
        behavior_witness,
    }))
}

fn finalize_i2pa_authority_v1(
    module: &MonoCatModule,
    stage: Box<PreparedI2paWitnessStageV1>,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<Box<PreparedAuthorityWithoutSourceV1>, RejectedAuthorityWithoutSourceV1> {
    let PreparedI2paWitnessStageV1 {
        eligible,
        frozen_adjuncts,
        frozen_reconstruction,
        frozen_v4_correspondence,
        mut meter,
        mut identity_session,
        source_records,
        exact_witness,
        behavior_witness,
    } = *stage;

    let binding = Box::new(
        derive_binding(
            &exact_witness,
            &behavior_witness,
            &mut identity_session,
            &mut meter,
        )
        .map_err(|error| reject(I2paFailureStageV1::SourceBehaviorBinding, error))?,
    );
    injected(requested_failure, I2paFailureStageV1::SourceBehaviorBinding)?;

    let derived_indexes = Box::new(
        derive_indexes(&behavior_witness, &mut identity_session, &mut meter)
            .map_err(|error| reject(I2paFailureStageV1::DerivedIndexConstruction, error))?,
    );
    injected(
        requested_failure,
        I2paFailureStageV1::DerivedIndexConstruction,
    )?;

    let mut reconstruction = Box::new(
        derive_reconstruction_witness(
            &eligible,
            &exact_witness,
            &behavior_witness,
            &binding,
            &derived_indexes,
            &frozen_reconstruction,
            &frozen_v4_correspondence,
            &mut identity_session,
            &mut meter,
        )
        .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?,
    );
    if requested_failure == Some(I2paFailureStageV1::IndependentReconstruction) {
        let mut corruption_session = i2pa_identity_session();
        let mode = reconstruction.source.mode();
        reconstruction.source = EligibleTopologyRootV1::mint_session_selected(
            &mut corruption_session,
            b"I2-P-A deliberate valid-identity reconstruction mismatch".to_vec(),
            mode,
        )
        .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error.into()))?;
    }
    independently_validate_provisional(
        module,
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &derived_indexes,
        &frozen_reconstruction,
        &frozen_v4_correspondence,
        &reconstruction,
        &mut meter,
    )
    .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;

    let authoritative_boundaries = authoritative_peak_boundaries(
        source_records,
        &eligible,
        &frozen_adjuncts,
        &behavior_witness,
        &derived_indexes,
    )
    .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    let independent_boundaries = independently_reconstruct_peak_boundaries(
        source_records,
        &eligible,
        &frozen_adjuncts,
        &behavior_witness,
        &derived_indexes,
    )
    .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    let transport_peak = meter.source_transport_peak_plan.ok_or_else(|| {
        reject(
            I2paFailureStageV1::IndependentReconstruction,
            I2paErrorV1::ReadinessMismatch,
        )
    })?;
    let independent_transport_peak = transport_peak
        .independently_reconstructed_records
        .ok_or_else(|| {
            reject(
                I2paFailureStageV1::IndependentReconstruction,
                I2paErrorV1::ReadinessMismatch,
            )
        })?;
    let authoritative_boundaries =
        with_source_transport_peak_boundaries(authoritative_boundaries, transport_peak.records)
            .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    let independent_boundaries =
        with_source_transport_peak_boundaries(independent_boundaries, independent_transport_peak)
            .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    if authoritative_boundaries != independent_boundaries {
        return Err(reject(
            I2paFailureStageV1::IndependentReconstruction,
            I2paErrorV1::ReadinessMismatch,
        ));
    }
    let reserved_peak = meter.counters.peak_live_authority_records;
    for census in authoritative_boundaries[..8].iter().copied() {
        meter
            .observe_peak(census)
            .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    }
    let terminal_peak = authoritative_boundaries.into_iter().max().ok_or_else(|| {
        reject(
            I2paFailureStageV1::IndependentReconstruction,
            I2paErrorV1::ReadinessMismatch,
        )
    })?;
    if reserved_peak != terminal_peak {
        return Err(reject(
            I2paFailureStageV1::IndependentReconstruction,
            I2paErrorV1::ReadinessMismatch,
        ));
    }
    let expected_readiness = Box::new(
        prepare_independent_expected_readiness_v1(&mut meter, terminal_peak)
            .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?,
    );

    injected(requested_failure, I2paFailureStageV1::ReadinessSealing)?;
    let readiness = Box::new(
        seal_readiness_r1(&mut meter, &expected_readiness, &mut identity_session)
            .map_err(|error| reject(I2paFailureStageV1::ReadinessSealing, error))?,
    );
    if exact_witness.source_identity != eligible.identity
        || binding.exact_source != exact_witness.identity
        || binding.behavior != behavior_witness.identity
    {
        return Err(reject(
            I2paFailureStageV1::PrivateCandidateCommitPreparation,
            I2paErrorV1::PreparedCommitMismatch,
        ));
    }
    injected(
        requested_failure,
        I2paFailureStageV1::PrivateCandidateCommitPreparation,
    )?;
    Ok(Box::new(PreparedAuthorityWithoutSourceV1 {
        eligible: *eligible,
        exact_witness: *exact_witness,
        behavior_witness: *behavior_witness,
        binding: *binding,
        adjuncts: PrivateI2paValidationAdjunctsV1 {
            frozen_adjuncts,
            frozen_reconstruction,
            frozen_v4_correspondence,
            derived_indexes: *derived_indexes,
            readiness: *readiness,
            reconstruction: *reconstruction,
        },
    }))
}

fn prepare_authority_without_source(
    module: &MonoCatModule,
    frozen: PrivateProspectiveCallableTopologyV5Outcome,
    meter: Box<I2paMeterV1>,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<Box<PreparedAuthorityWithoutSourceV1>, RejectedAuthorityWithoutSourceV1> {
    let PrivateProspectiveCallableTopologyV5Outcome {
        native,
        reconstruction: frozen_reconstruction,
        v4_correspondence: frozen_v4_correspondence,
    } = frozen;
    let (eligible, frozen_adjuncts) = match native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible {
            core,
            eligibility_profile,
            identity,
            adjuncts,
        } => (
            Box::new(SealedEligibleCallableTopologyV5AuthorityV1 {
                core,
                eligibility_profile,
                identity,
            }),
            adjuncts,
        ),
        NativeProspectiveCallableTopologyV5Outcome::Blocked {
            core,
            eligibility_profile,
            blockers,
            identity,
            adjuncts,
        } => {
            return Err(RejectedAuthorityWithoutSourceV1 {
                stage: I2paFailureStageV1::EligibilityValidation,
                error: I2paErrorV1::BlockedSource,
                blocked: Some(Box::new(SealedBlockedCallableTopologyV5AuthorityV1 {
                    core,
                    eligibility_profile,
                    blockers,
                    identity,
                    frozen_adjuncts: adjuncts,
                    reconstruction: frozen_reconstruction,
                    v4_correspondence: frozen_v4_correspondence,
                })),
            });
        }
    };

    let witness_stage = prepare_i2pa_witness_stage_v1(
        module,
        eligible,
        frozen_adjuncts,
        frozen_reconstruction,
        frozen_v4_correspondence,
        meter,
        requested_failure,
    )?;
    finalize_i2pa_authority_v1(module, witness_stage, requested_failure)
}

impl PrivateI2paConstructionSessionV1 {
    fn prepare(self) -> PrivateI2paPrepareResultV1 {
        let Self {
            #[cfg(test)]
            neutral,
            source,
            source_mode,
            derivation_profile,
            limits,
            injected_failure,
            #[cfg(test)]
            diagnostic,
            #[cfg(test)]
            terminal,
            #[cfg(test)]
            acquisition,
            #[cfg(test)]
            reservation,
            #[cfg(test)]
            reservation_observation,
        } = self;
        #[cfg(not(test))]
        let policy = dimension_acquisition::complete::Policy::selected(derivation_profile);
        #[cfg(test)]
        let selected_mode = derivation_profile.mode();
        #[cfg(test)]
        let options = {
            // Overrides and observation are test controls, never route selection.
            let mut options = reservation.unwrap_or_else(|| {
                let mut options = dimension_acquisition::complete::Options::default();
                options.profile = derivation_profile;
                options
            });
            if let Some(trace) = reservation_observation {
                options.trace = trace;
            }
            options
        };
        #[cfg(test)]
        let policy = dimension_acquisition::complete::Policy::for_test(&options, selected_mode);
        let (mut module, structures) = source.open_for_callable_materialization(
            crate::compiler::callable_materialization::CallableMaterializationAccess::new(),
        );
        let original_topology: Option<CallableTopology> = module.callable_topology.take();
        #[cfg(test)]
        if let Some(h) = &neutral {
            h.owner_event(1, 1);
        }
        #[cfg(test)]
        let neutral_return = neutral
            .as_ref()
            .and_then(|_| neutral_meter::nd::ea_context::prepare_return());
        #[cfg(test)]
        let mut neutral_return_cause = None;
        let prepared = match build_topology(&module) {
            Ok(topology) => {
                module.callable_topology = Some(topology);
                'frozen: {
                    let shared_meter = Rc::new(RefCell::new(I2paMeterV1::new(limits)));
                    #[cfg(test)]
                    {
                        shared_meter.borrow_mut().neutral = neutral.clone();
                        if let Some(h) = &neutral {
                            h.owner_event(2, 1);
                        }
                        shared_meter.borrow_mut().terminal = terminal;
                        shared_meter.borrow_mut().reservation_trace = Some(options.trace.clone());
                    }
                    let independent_census =
                        Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
                    let authority_observer =
                        i2pa_authority_observer(&shared_meter, &independent_census);
                    #[cfg(test)]
                    let authority_observer = if neutral.is_some() {
                        // Neutral mode never installs the old callbacks.
                        if diagnostic.is_some() {
                            if let Some(h) = &neutral {
                                h.invalidate(neutral_meter::nd::Invalid::Shape);
                            }
                        }
                        authority_observer
                    } else {
                        capacity_diagnostic::attach(
                            authority_observer,
                            diagnostic.as_ref(),
                            &shared_meter,
                        )
                    };
                    #[cfg(test)]
                    let authority_observer = if matches!(
                        options.mutation,
                        dimension_acquisition::complete::Mutation::C4Release { .. }
                    ) {
                        assert!(neutral.is_none() && diagnostic.is_none());
                        let counters = Rc::clone(&shared_meter);
                        let trace = Rc::clone(&options.trace);
                        authority_observer.with_operation_boundary(move |name, after| {
                            let base = match name {
                                "c4 checker release" => 0,
                                "c4 catalogue release" => 2,
                                "c4 local release" => 4,
                                "c4 retained release" => 6,
                                "c4 acquired release" => 8,
                                _ => return,
                            };
                            let slot = base + usize::from(after);
                            assert!(trace.borrow().releases[slot].is_none());
                            trace.borrow_mut().releases[slot] = Some(counters.borrow().snapshot());
                        })
                    } else {
                        authority_observer
                    };
                    #[cfg(test)]
                    let authority_observer =
                        if let dimension_acquisition::complete::Mutation::C4ComparisonLimit {
                            expected,
                            limit,
                        } = options.mutation
                        {
                            assert!(neutral.is_none() && diagnostic.is_none());
                            let counters = Rc::clone(&shared_meter);
                            let trace = Rc::clone(&options.trace);
                            let attempts = Rc::clone(&options.trace);
                            let previous_limit = shared_meter.borrow().limits.reconstruction_work;
                            authority_observer
                                .with_operation_boundary(move |name, after| {
                                    if name != "c4 complete comparison" {
                                        return;
                                    }
                                    let mut m = counters.borrow_mut();
                                    let mut t = trace.borrow_mut();
                                    let slot = usize::from(after);
                                    assert!(t.comparison[slot].is_none());
                                    t.comparison[slot] = Some(m.snapshot());
                                    if after {
                                        let before = t.comparison[0].unwrap();
                                        assert_eq!(
                                            m.counters.reconstruction_work
                                                - before.reconstruction_work,
                                            expected
                                        );
                                        m.limits.reconstruction_work = previous_limit;
                                    } else {
                                        // Bound a real native resource window after its spent prefix.
                                        m.limits.reconstruction_work = m
                                            .counters
                                            .reconstruction_work
                                            .checked_add(limit)
                                            .unwrap();
                                    }
                                })
                                .with_charge_attempt(move |_, _, failed| {
                                    if failed {
                                        attempts.borrow_mut().comparison_after_failure_attempts +=
                                            1;
                                    }
                                })
                        } else {
                            authority_observer
                        };
                    // C4 Slice 3 R1: one bounded real meter window at a named
                    // boundary (the C4ComparisonLimit pattern, any occurrence
                    // and coordinate). Debits are unchanged.
                    #[cfg(test)]
                    let authority_observer =
                        if let dimension_acquisition::complete::Mutation::C4BoundaryLimit {
                            name,
                            occurrence,
                            resource,
                            expected,
                            limit,
                        } = options.mutation
                        {
                            use dimension_acquisition::complete::C4WindowResource as W;
                            assert!(neutral.is_none() && diagnostic.is_none());
                            let meter = Rc::clone(&shared_meter);
                            let trace = Rc::clone(&options.trace);
                            let mut entries = 0usize;
                            let mut open: Option<(usize, usize)> = None;
                            authority_observer.with_operation_boundary(move |label, after| {
                                if label != name {
                                    return;
                                }
                                let mut m = meter.borrow_mut();
                                let spent = match resource {
                                    W::ReconstructionWork => m.counters.reconstruction_work,
                                    W::SourceCanonicalBytes => m.counters.source_canonical_bytes,
                                    W::CanonicalOutputBytes => m.counters.canonical_output_bytes,
                                };
                                if !after {
                                    let entry = entries;
                                    entries += 1;
                                    if entry != occurrence {
                                        return;
                                    }
                                    let bounded = spent.checked_add(limit).unwrap();
                                    let previous = match resource {
                                        W::ReconstructionWork => std::mem::replace(
                                            &mut m.limits.reconstruction_work,
                                            bounded,
                                        ),
                                        W::SourceCanonicalBytes => std::mem::replace(
                                            &mut m.limits.source_canonical_bytes,
                                            bounded,
                                        ),
                                        W::CanonicalOutputBytes => std::mem::replace(
                                            &mut m.limits.canonical_output_bytes,
                                            bounded,
                                        ),
                                    };
                                    open = Some((spent, previous));
                                    trace.borrow_mut().window = Some((spent, false));
                                } else if let Some((start, previous)) = open.take() {
                                    assert_eq!(spent - start, expected, "window {name}");
                                    match resource {
                                        W::ReconstructionWork => {
                                            m.limits.reconstruction_work = previous;
                                        }
                                        W::SourceCanonicalBytes => {
                                            m.limits.source_canonical_bytes = previous;
                                        }
                                        W::CanonicalOutputBytes => {
                                            m.limits.canonical_output_bytes = previous;
                                        }
                                    }
                                    trace.borrow_mut().window = Some((start, true));
                                }
                            })
                        } else {
                            authority_observer
                        };
                    // C4 Slice 3 R1 (K2, S3-B1): every operation boundary with
                    // its meter snapshot. It observes and changes nothing.
                    #[cfg(test)]
                    let authority_observer = if options.mutation
                        == dimension_acquisition::complete::Mutation::C4BoundaryLog
                    {
                        assert!(neutral.is_none() && diagnostic.is_none());
                        let meter = Rc::clone(&shared_meter);
                        let trace = Rc::clone(&options.trace);
                        authority_observer.with_operation_boundary(move |name, after| {
                            let snapshot = meter.borrow().snapshot();
                            trace
                                .borrow_mut()
                                .boundary_log
                                .push((name, after, snapshot));
                        })
                    } else {
                        authority_observer
                    };
                    macro_rules! frozen_try {
                        ($expression:expr) => {
                            match $expression {
                                Ok(value) => value,
                                Err(error) => {
                                    let observation_failure = authority_observer.failure();
                                    #[cfg(test)]
                                    if observation_failure.is_some() {
                                        // Native precedence selected this exact sticky callback failure.
                                        neutral_return_cause = neutral.as_ref().and_then(|h| {
                                            authority_observer.neutral_cause().and_then(|c| h.returned_observer_failure(c, 0x5001))
                                        });
                                    }
                                    let (stage, error) =
                                        frozen_source_failure(observation_failure, error);
                                    break 'frozen Err(reject(stage, error));
                                }
                            }
                        };
                    }

                    if let Err(rejected) =
                        injected(injected_failure, I2paFailureStageV1::FrozenSourceDerivation)
                    {
                        break 'frozen Err(rejected);
                    }
                    let source_records = frozen_try!(source_record_census(&module));
                    let independent_source_records =
                        frozen_try!(independently_count_source_records(&module));
                    #[cfg(test)]
                    if let Some(h) = &neutral {
                        h.dimension(
                            1,
                            &[
                                source_records as u64,
                                independent_source_records as u64,
                                u64::from(source_records == independent_source_records),
                            ],
                        );
                    }
                    if source_records != independent_source_records {
                        break 'frozen Err(reject(
                            I2paFailureStageV1::FrozenSourceDerivation,
                            I2paErrorV1::ReadinessMismatch,
                        ));
                    }
                    // The optional partial probe remains test-only. Complete
                    // checked acquisition below is the unconditional private path.
                    #[cfg(test)]
                    if let Some(probe) = acquisition.as_ref() {
                        let hmeta_probe_profile =
                            frozen_try!(dimension_acquisition::complete::baseline_probe_profile(
                                &authority_observer
                            ));
                        frozen_try!(dimension_acquisition::run_probe(
                            &module,
                            original_topology.as_ref(),
                            &source_mode,
                            &authority_observer,
                            probe,
                            &hmeta_probe_profile,
                        ));
                    }
                    #[cfg(test)]
                    let neutral_role = neutral.as_ref().map(|h| h.begin_role(1));
                    let checked_result = neutral_mapped_edge!(
                        0x6167,
                        0x6168,
                        (|| {
                            let early = dimension_acquisition::complete::prepare_early(
                                &module,
                                original_topology.as_ref(),
                                &source_mode,
                                &authority_observer,
                                &policy,
                                &mut |bound| {
                                    shared_meter.borrow().authorize_b12_reservation(bound)?;
                                    #[cfg(test)]
                                    options.c4_limit(true, bound)?;
                                    Ok(())
                                },
                                #[cfg(test)]
                                &options,
                            )?;
                            dimension_acquisition::complete::acquire_from_early(
                                early,
                                &authority_observer,
                                #[cfg(test)]
                                &options,
                            )
                        })()
                    );
                    #[cfg(test)]
                    if let Some(guard) = neutral_role {
                        guard.finish(checked_result.is_ok());
                    }
                    let mut checked_reservation = frozen_try!(checked_result);
                    let predecessor_peak = checked_reservation.value();
                    #[cfg(test)]
                    if let Some(h) = &neutral {
                        h.dimension(2, &[predecessor_peak as u64, 1]);
                    }
                    let authorization = shared_meter
                        .borrow()
                        .authorize_peak_reservation(predecessor_peak);
                    #[cfg(test)]
                    let authorization =
                        authorization.and_then(|()| options.c4_limit(false, predecessor_peak));
                    if let Err(error) = authorization {
                        break 'frozen Err(reject(
                            I2paFailureStageV1::FrozenSourceDerivation,
                            error,
                        ));
                    }
                    #[cfg(test)]
                    {
                        options.trace.borrow_mut().protected_entered = true;
                    }
                    // EI40: bind F's producer (including production/fixture
                    // source mode), not just its internal-consistency validator.
                    // The same observing invocation pays for this entire path.
                    #[cfg(test)]
                    let neutral_role = neutral.as_ref().map(|h| h.begin_role(2));
                    let input_result = checked_reservation.produce_authenticated_inputs(
                        &authority_observer,
                        #[cfg(test)]
                        diagnostic.as_ref(),
                    );
                    #[cfg(test)]
                    if let Some(guard) = neutral_role {
                        guard.finish(input_result.is_ok());
                    }
                    let inputs = frozen_try!(input_result);
                    #[cfg(test)]
                    authority_observer
                        .diagnostic(AuthorityDiagnosticEventV1::PhaseEntered("D derivation"));
                    #[cfg(test)]
                    let neutral_role = neutral.as_ref().map(|h| h.begin_role(3));
                    let derived = inputs.derive(&authority_observer).map_err(|error| {
                        observed_i2pa_error(
                            &authority_observer,
                            I2paErrorV1::ProspectiveTopology(error),
                        )
                    });
                    #[cfg(test)]
                    authority_observer.diagnostic(AuthorityDiagnosticEventV1::PhaseExited(
                        "D derivation",
                        derived.is_ok(),
                    ));
                    #[cfg(test)]
                    if let Some(guard) = neutral_role {
                        guard.finish(derived.is_ok());
                    }
                    let frozen = frozen_try!(derived);
                    #[cfg(test)]
                    {
                        if let Some(diagnostic) = &diagnostic {
                            diagnostic.borrow_mut().native_disposition(frozen.native());
                        }
                        options.trace.borrow_mut().prospective_derived = true;
                    }
                    let actual_predecessor_peak = frozen_try!(
                        authoritative_predecessor_stage_census(source_records, frozen.core())
                    );
                    let independently_counted_predecessor_peak =
                        frozen_try!(independently_reconstruct_predecessor_stage_census(
                            source_records,
                            frozen.core(),
                        ));
                    #[cfg(test)]
                    {
                        options.trace.borrow_mut().post_d_operand = Some(predecessor_peak);
                    }
                    #[cfg(test)]
                    if let Some(h) = &neutral {
                        h.dimension(
                            3,
                            &[
                                actual_predecessor_peak as u64,
                                independently_counted_predecessor_peak as u64,
                                predecessor_peak as u64,
                            ],
                        );
                    }
                    if actual_predecessor_peak != independently_counted_predecessor_peak
                        || actual_predecessor_peak > predecessor_peak
                    {
                        break 'frozen Err(reject(
                            I2paFailureStageV1::SuccessfulSourceValidation,
                            I2paErrorV1::ReadinessMismatch,
                        ));
                    }
                    if let Err(error) = shared_meter
                        .borrow_mut()
                        .observe_peak(actual_predecessor_peak)
                    {
                        break 'frozen Err(reject(
                            I2paFailureStageV1::SuccessfulSourceValidation,
                            error,
                        ));
                    }
                    // D owns the derived result; its borrowed input fields have
                    // no later consumer. Retain the completed D peak/census,
                    // then release this bundle before the separate validation.
                    // This does not reduce D's earlier peak or refund work.
                    drop(inputs);
                    #[cfg(test)]
                    authority_observer.diagnostic(AuthorityDiagnosticEventV1::PhaseEntered(
                        "source revalidation",
                    ));
                    #[cfg(test)]
                    let neutral_role = neutral.as_ref().map(|h| h.begin_role(10));
                    let validated = frozen.consume(injected_failure, &authority_observer);
                    #[cfg(test)]
                    if let Some(guard) = neutral_role {
                        guard.finish(validated.is_ok());
                    }
                    #[cfg(test)]
                    authority_observer.diagnostic(AuthorityDiagnosticEventV1::PhaseExited(
                        "source revalidation",
                        validated.is_ok(),
                    ));
                    let frozen = match validated {
                        Ok(frozen) => frozen,
                        Err(rejected) => break 'frozen Err(rejected),
                    };
                    // None of the frozen semantic records retain the neutral
                    // observer. The transient input bundle is already gone;
                    // release the callback before reclaiming the sole meter.
                    drop(authority_observer);
                    let independently_counted = match Rc::try_unwrap(independent_census) {
                        Ok(census) => census.into_inner(),
                        Err(_) => {
                            break 'frozen Err(reject(
                                I2paFailureStageV1::SuccessfulSourceValidation,
                                I2paErrorV1::PreparedCommitMismatch,
                            ));
                        }
                    };
                    #[cfg(test)]
                    if let Some(h) = &neutral {
                        let actual = shared_meter.borrow().snapshot();
                        h.dimension(4, &neutral_meter::census_vector(independently_counted));
                        h.snapshot(7, &neutral_meter::vector(actual));
                        h.dimension(
                            5,
                            &[
                                u64::from(independently_counted.matches(actual)),
                                Rc::strong_count(&shared_meter) as u64,
                            ],
                        );
                    }
                    if !independently_counted.matches(shared_meter.borrow().snapshot()) {
                        break 'frozen Err(reject(
                            I2paFailureStageV1::SuccessfulSourceValidation,
                            I2paErrorV1::ReadinessMismatch,
                        ));
                    }
                    let meter = match Rc::try_unwrap(shared_meter) {
                        Ok(meter) => Box::new(meter.into_inner()),
                        Err(_) => {
                            break 'frozen Err(reject(
                                I2paFailureStageV1::SuccessfulSourceValidation,
                                I2paErrorV1::PreparedCommitMismatch,
                            ));
                        }
                    };
                    break 'frozen prepare_authority_without_source(
                        &module,
                        frozen,
                        meter,
                        injected_failure,
                    );
                }
            }
            Err(error) => Err(reject(
                I2paFailureStageV1::FrozenSourceDerivation,
                I2paErrorV1::CallableMaterialization(error),
            )),
        };
        module.callable_topology = original_topology;
        #[cfg(test)]
        if let Some(h) = &neutral {
            h.owner_event(1, 2);
        }
        let source = SemanticallyTypedMonoCatProgram::restore_after_private_i2pa(
            module,
            structures,
            crate::compiler::callable_materialization::PrivateI2paSourceReturnCertificate::new(),
        );
        #[cfg(test)]
        if let Some(permit) = neutral_return {
            match &prepared {
                Err(rejected)
                    if !(rejected.stage == I2paFailureStageV1::EligibilityValidation
                        && rejected.error == I2paErrorV1::BlockedSource
                        && rejected.blocked.is_some()) =>
                {
                    // The observer wins only at the native branch that selected
                    // its sticky failure. Otherwise consume this invocation's
                    // exact pending local cause; never search an event history.
                    let (cause, context) = match neutral_return_cause {
                        Some(cause) => (Some(cause), 0x5001),
                        None => (permit.cause(), permit.context()),
                    };
                    permit.unexpected(
                        rejected.stage as u64,
                        neutral_meter::outer_error_code(&rejected.error),
                        cause,
                        context,
                    );
                }
                _ => permit.finish_expected(),
            }
        }
        match prepared {
            Ok(prepared) => {
                let PreparedAuthorityWithoutSourceV1 {
                    eligible,
                    exact_witness,
                    behavior_witness,
                    binding,
                    adjuncts,
                } = *prepared;
                PrivateI2paPrepareResultV1::Prepared(
                    PreparedPrivateCallableMaterializedV5CommitV1 {
                        source,
                        eligible,
                        exact_witness,
                        behavior_witness,
                        binding,
                        adjuncts,
                    },
                )
            }
            Err(rejected) => PrivateI2paPrepareResultV1::Rejected(PrivateI2paFailureV1 {
                source,
                stage: rejected.stage,
                error: rejected.error,
                blocked: rejected.blocked.map(|blocked| *blocked),
            }),
        }
    }
}

fn commit_private_candidate(
    prepared: PreparedPrivateCallableMaterializedV5CommitV1,
) -> PrivateCallableMaterializedV5CandidateV1 {
    let PreparedPrivateCallableMaterializedV5CommitV1 {
        source,
        eligible,
        exact_witness,
        behavior_witness,
        binding,
        adjuncts,
    } = prepared;
    PrivateCallableMaterializedV5CandidateV1 {
        source,
        callable_source: eligible,
        exact_witness,
        behavior_witness,
        source_behavior_binding: binding,
        validation: adjuncts,
    }
}

#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
pub(super) struct I2paTestSnapshotV1 {
    pub(super) exact: Vec<u8>,
    pub(super) behavior: Vec<u8>,
    pub(super) binding: Vec<u8>,
    pub(super) readiness: I2paReadinessCountersV1,
    pub(super) readiness_bytes: usize,
    pub(super) owners: usize,
    pub(super) occurrences: usize,
    pub(super) direct: usize,
    pub(super) candidate: usize,
    pub(super) open: usize,
    pub(super) iterations: usize,
    pub(super) call_kind_tags: Vec<u8>,
    pub(super) relation_domain_tags: Vec<u8>,
    pub(super) scc_records: usize,
    pub(super) source_restored_without_v4: bool,
}

#[cfg(test)]
fn semantically_typed_fixture(mut module: MonoCatModule) -> SemanticallyTypedMonoCatProgram {
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
    };
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::callable_signature::SemanticObject;
    use crate::pcg::ids::{SemanticObjectId, StructureId};
    use crate::structure_graph::{ConcreteStructure, ScalarStructure};

    fn materialize(
        object: SemanticObjectId,
        module: &MonoCatModule,
        structures: &mut StructureGraph,
        mapped: &mut BTreeMap<SemanticObjectId, StructureId>,
    ) -> StructureId {
        if let Some(existing) = mapped.get(&object) {
            return *existing;
        }
        let concrete = match &module.callable_signatures.objects[object] {
            SemanticObject::Unit => ConcreteStructure::Unit,
            SemanticObject::I64 => ConcreteStructure::Scalar(ScalarStructure::I64),
            SemanticObject::Bool => ConcreteStructure::Scalar(ScalarStructure::Bool),
            SemanticObject::Callable(_) => ConcreteStructure::Closure,
            SemanticObject::Product(fields) => ConcreteStructure::Product {
                fields: fields
                    .iter()
                    .map(|field| materialize(*field, module, structures, mapped))
                    .collect(),
            },
            SemanticObject::Sum(variants) => ConcreteStructure::Sum {
                variants: variants
                    .iter()
                    .map(|variant| materialize(*variant, module, structures, mapped))
                    .collect(),
            },
        };
        let structure = structures.nodes.push(concrete);
        mapped.insert(object, structure);
        structure
    }

    module.callable_topology = None;
    let mut structures = StructureGraph::new();
    let mut mapped = BTreeMap::new();
    let semantic_objects = module
        .callable_signatures
        .objects
        .keys()
        .collect::<Vec<_>>();
    for object in semantic_objects {
        materialize(object, &module, &mut structures, &mut mapped);
    }
    let node_signatures = module
        .node_semantic_signatures
        .iter()
        .filter_map(|(node, semantic)| {
            semantic.map(|semantic| {
                (
                    node,
                    ConcreteMorphismSignature {
                        source: mapped[&semantic.source],
                        target: mapped[&semantic.target],
                    },
                )
            })
        })
        .collect::<Vec<_>>();
    for (node, signature) in node_signatures {
        module.node_signatures[node] = Some(signature);
    }
    let definition_signatures = module
        .definitions
        .iter()
        .map(|(definition, data)| {
            let signature = module.node_signatures[data.root].clone().or_else(|| {
                module
                    .callable_signatures
                    .by_definition
                    .get(definition)
                    .and_then(|value| *value)
                    .and_then(|protocol| module.callable_signatures.semantic(protocol).ok())
                    .map(|semantic| ConcreteMorphismSignature {
                        source: mapped[&semantic.domain],
                        target: mapped[&semantic.codomain],
                    })
            });
            (
                definition,
                signature.expect("fixture root has a semantic signature"),
            )
        })
        .collect::<Vec<_>>();
    for (definition, signature) in definition_signatures {
        let root = module.definitions[definition].root;
        if module.node_signatures[root].is_none() {
            module.node_signatures[root] = Some(signature.clone());
        }
        module.definitions[definition].signature = Some(signature);
    }
    let erased = EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
        module, structures,
    ))
    .expect("I2-P-A fixture must be evidence-free");
    crate::compiler::semantic_signature::validate_existing(erased)
        .expect("I2-P-A fixture must satisfy the real semantic fixture boundary")
}

#[cfg(test)]
pub(super) fn prepare_and_commit_fixture_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<I2paTestSnapshotV1, I2paErrorV1> {
    let source = semantically_typed_fixture(module);
    let result = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.iter().copied().collect(),
        I2paLimitsV1::default(),
        None,
    )
    .prepare();
    let prepared = match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
        PrivateI2paPrepareResultV1::Rejected(failure) => return Err(failure.error),
    };
    let before_peak = prepared
        .adjuncts
        .readiness
        .counters
        .peak_live_authority_records;
    let candidate = commit_private_candidate(prepared);
    if candidate.source.module().callable_topology.is_some()
        || candidate
            .validation
            .readiness
            .counters
            .peak_live_authority_records
            != before_peak
    {
        return Err(I2paErrorV1::PreparedCommitMismatch);
    }
    Ok(I2paTestSnapshotV1 {
        exact: candidate.exact_witness.identity.canonical_bytes().to_vec(),
        behavior: candidate
            .behavior_witness
            .identity
            .canonical_bytes()
            .to_vec(),
        binding: candidate
            .source_behavior_binding
            .identity
            .canonical_bytes()
            .to_vec(),
        readiness: candidate.validation.readiness.counters,
        readiness_bytes: candidate
            .validation
            .readiness
            .identity
            .canonical_bytes()
            .strip_prefix(StablePrivateI2paReadinessIdentityV1::DOMAIN)
            .expect("validated readiness identity retains its exact domain framing")
            .len(),
        owners: candidate.behavior_witness.owners.len(),
        occurrences: candidate.behavior_witness.occurrences.len(),
        direct: candidate.behavior_witness.direct_relations.len(),
        candidate: candidate.behavior_witness.candidate_relations.len(),
        open: candidate.behavior_witness.open_dependencies.len(),
        iterations: candidate.behavior_witness.iterations.len(),
        call_kind_tags: candidate
            .behavior_witness
            .occurrences
            .iter()
            .map(|occurrence| occurrence.kind.tag())
            .collect(),
        relation_domain_tags: std::iter::repeat_n(
            1,
            candidate.behavior_witness.direct_relations.len(),
        )
        .chain(std::iter::repeat_n(
            2,
            candidate.behavior_witness.candidate_relations.len(),
        ))
        .chain(std::iter::repeat_n(
            3,
            candidate.behavior_witness.open_dependencies.len(),
        ))
        .collect(),
        scc_records: candidate.behavior_witness.scc_records.len(),
        source_restored_without_v4: candidate.source.module().callable_topology.is_none(),
    })
}

#[cfg(test)]
fn semantic_authority_preserved_for_test(
    before: &SemanticallyTypedMonoCatProgram,
    after: &SemanticallyTypedMonoCatProgram,
) -> bool {
    semantic_authority_parts_preserved_for_test(
        before.module(),
        before.structures(),
        after.module(),
        after.structures(),
    )
}

#[cfg(test)]
fn secondary_map_preserved_for_test<K: cranelift_entity::EntityRef, V: Clone + PartialEq>(
    before: &cranelift_entity::SecondaryMap<K, V>,
    after: &cranelift_entity::SecondaryMap<K, V>,
) -> bool {
    // Both fallback behavior and exact stored-entry presence are observable.
    // SecondaryMap's PartialEq deliberately ignores trailing default entries.
    before.default_value() == after.default_value() && before.iter().eq(after.iter())
}

#[cfg(test)]
fn semantic_authority_parts_preserved_for_test(
    before: &MonoCatModule,
    before_structures: &StructureGraph,
    b: &MonoCatModule,
    after_structures: &StructureGraph,
) -> bool {
    // Structural comparison, not Debug output, cardinalities or a new semantic
    // hash. Exhaustive patterns force disposition of newly added authority.
    let MonoCatModule {
        graph,
        definitions,
        exports,
        entry_point,
        callable_signatures,
        callable_topology,
        dictionary_schemas,
        node_signatures,
        node_semantic_signatures,
        iterate_semantic_authorities,
        projection_bodies,
        static_operation_evidence,
        static_definition_targets,
        source_root_binders,
        source_entries,
        source_entry_references,
        source_applications,
        generated_let_bindings,
        nested_closure_layers,
        nested_capture_bindings,
        source_tail_transfers,
        capture_source_authorities,
        recursive_callable_sites,
        source_identity_context,
        source_definition_origins,
        source_definition_authority_required,
    } = before;
    let crate::pcg::arena::MonoCatGraph {
        nodes,
        provenance,
        application_argument_counts,
        roots,
    } = graph;
    let crate::pcg::callable_signature::CallableSignatureTable {
        objects,
        entries,
        by_definition,
        outputs_by_definition,
        effects,
        pure_effects,
    } = callable_signatures;
    let StructureGraph {
        nodes: structures,
        carrier_applications,
        p0_i64_sequence_materializations,
    } = before_structures;
    let crate::pcg::dictionary::DictionarySchemaTable {
        entries: dictionaries,
    } = dictionary_schemas;
    definitions.iter().map(|(id, definition)| {
        let crate::pcg::module::MonoCatDefinition {
            name, kind, user_parameter_count, root, signature, provenance,
        } = definition;
        (id, name, kind, user_parameter_count, root, signature, provenance)
    }).eq(b.definitions.iter().map(|(id, definition)| (
        id, &definition.name, &definition.kind, &definition.user_parameter_count,
        &definition.root, &definition.signature, &definition.provenance,
    )))
        && nodes.iter().eq(b.graph.nodes.iter())
        && secondary_map_preserved_for_test(provenance, &b.graph.provenance)
        && secondary_map_preserved_for_test(application_argument_counts, &b.graph.application_argument_counts)
        && roots == &b.graph.roots
        && exports == &b.exports && entry_point == &b.entry_point
        && objects.iter().eq(b.callable_signatures.objects.iter())
        && entries.iter().eq(b.callable_signatures.entries.iter())
        && secondary_map_preserved_for_test(by_definition, &b.callable_signatures.by_definition)
        && secondary_map_preserved_for_test(outputs_by_definition, &b.callable_signatures.outputs_by_definition)
        && effects.iter().eq(b.callable_signatures.effects.iter())
        && pure_effects == &b.callable_signatures.pure_effects
        && secondary_map_preserved_for_test(node_signatures, &b.node_signatures)
        && secondary_map_preserved_for_test(node_semantic_signatures, &b.node_semantic_signatures)
        && secondary_map_preserved_for_test(iterate_semantic_authorities, &b.iterate_semantic_authorities)
        && projection_bodies == &b.projection_bodies
        && secondary_map_preserved_for_test(static_definition_targets, &b.static_definition_targets)
        && source_root_binders == &b.source_root_binders
        && source_entries == &b.source_entries
        && source_entry_references == &b.source_entry_references
        && source_applications == &b.source_applications
        && generated_let_bindings == &b.generated_let_bindings
        && nested_closure_layers == &b.nested_closure_layers
        && nested_capture_bindings == &b.nested_capture_bindings
        && source_tail_transfers == &b.source_tail_transfers
        && structures.iter().eq(after_structures.nodes.iter())
        && secondary_map_preserved_for_test(carrier_applications, &after_structures.carrier_applications)
        && p0_i64_sequence_materializations == &after_structures.p0_i64_sequence_materializations
        && dictionaries.iter().eq(b.dictionary_schemas.entries.iter())
        && secondary_map_preserved_for_test(static_operation_evidence, &b.static_operation_evidence)
        && capture_source_authorities == &b.capture_source_authorities
        && secondary_map_preserved_for_test(recursive_callable_sites, &b.recursive_callable_sites)
        && source_identity_context == &b.source_identity_context
        && secondary_map_preserved_for_test(source_definition_origins, &b.source_definition_origins)
        && source_definition_authority_required == &b.source_definition_authority_required
        // Topology is separate from signature authority, but restoration must
        // preserve it too. Its existing canonical bytes bind that projection.
        && callable_topology.as_ref().map(CallableTopology::canonical_bytes)
            == b.callable_topology.as_ref().map(CallableTopology::canonical_bytes)
}

#[cfg(test)]
#[test]
fn i2pa_semantic_restoration_projection_detects_same_count_mutations() {
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{SemanticMorphismSignature, SemanticObject};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::ConcreteStructure;

    let mut structures = StructureGraph::new();
    let unit = structures.nodes.push(ConcreteStructure::Unit);
    let other = structures.nodes.push(ConcreteStructure::Closure);
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let root = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let signature = ConcreteMorphismSignature {
        source: unit,
        target: unit,
    };
    let definition = module.definitions.push(MonoCatDefinition {
        name: "projection".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 0,
        root,
        signature: Some(signature.clone()),
        provenance: SourceAnchor::Synthetic,
    });
    let object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let entry = module.callable_signatures.reserve(definition);
    module.node_signatures[root] = Some(signature);
    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: object,
        target: object,
    });
    module.static_definition_targets[root] = Some(definition);
    // This is a raw projection fixture, not an admitted semantic typestate.
    assert!(semantic_authority_parts_preserved_for_test(
        &module,
        &structures,
        &module.clone(),
        &structures.clone()
    ));
    for mutation in 0..11 {
        let mut changed = module.clone();
        let mut changed_structures = structures.clone();
        match mutation {
            0 => {
                changed.definitions[definition]
                    .signature
                    .as_mut()
                    .unwrap()
                    .target = other
            }
            1 => changed.graph.nodes[root] = MonoCatNode::CatUnit,
            2 => changed.node_signatures[root] = None,
            3 => changed.node_semantic_signatures[root] = None,
            4 => changed.callable_signatures.by_definition[definition] = None,
            5 => changed.callable_signatures.objects[object] = SemanticObject::Bool,
            6 => {
                changed.callable_signatures.entries[entry] =
                    crate::pcg::callable_signature::CallableSignatureState::Reserved {
                        definition: None,
                    }
            }
            7 => changed_structures.nodes[unit] = ConcreteStructure::Closure,
            8 => changed.static_definition_targets[root] = None,
            9 => {
                let mut changed_default = cranelift_entity::SecondaryMap::with_default(
                    module.node_semantic_signatures[root].clone(),
                );
                for (id, value) in module.node_semantic_signatures.iter() {
                    changed_default[id] = value.clone();
                }
                assert!(
                    changed_default
                        .iter()
                        .eq(module.node_semantic_signatures.iter())
                );
                assert_ne!(
                    changed_default.default_value(),
                    module.node_semantic_signatures.default_value()
                );
                changed.node_semantic_signatures = changed_default;
            }
            10 => {
                let absent = <crate::pcg::ids::MonoCatId as cranelift_entity::EntityRef>::new(
                    module.node_semantic_signatures.iter().count(),
                );
                assert!(module.node_semantic_signatures.get(absent).is_none());
                changed.node_semantic_signatures[absent] = None;
                assert_eq!(changed.node_semantic_signatures.get(absent), Some(&None));
                // Bare map equality loses this distinction; our projection must not.
                assert!(changed.node_semantic_signatures == module.node_semantic_signatures);
            }
            _ => unreachable!(),
        }
        assert_eq!(changed.definitions.len(), module.definitions.len());
        assert_eq!(changed.graph.nodes.len(), module.graph.nodes.len());
        assert!(
            !semantic_authority_parts_preserved_for_test(
                &module,
                &structures,
                &changed,
                &changed_structures
            ),
            "missed mutation {mutation}"
        );
    }
}

#[cfg(test)]
pub(super) fn cc1_production_prepare_receipt_for_test(
    source: SemanticallyTypedMonoCatProgram,
) -> serde_json::Value {
    // This is a single real production-mode prepare, with no fixture authority,
    // injected failure, alternative limits, or roundtrip error-string shortcut.
    let original = source.clone();
    let terminal = Rc::new(RefCell::new(None));
    let mut session = PrivateI2paConstructionSessionV1::new(source);
    let entry_family = format!("{:?}", session.derivation_profile.mode());
    let invocation_compatibility = format!("{:?}", session.derivation_profile.meet_rule());
    session.terminal = Some(Rc::clone(&terminal));
    let outcome = session.prepare();
    let terminal_receipt = terminal
        .borrow()
        .as_ref()
        .map(|snapshot| format!("{snapshot:?}"));
    match outcome {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            let preserved = semantic_authority_preserved_for_test(&original, &prepared.source);
            assert!(
                preserved,
                "CC1 production prepare changed the returned sealed source"
            );
            assert_eq!(
                original.module().has_source_declaration_authority(),
                prepared.source.module().has_source_declaration_authority()
            );
            serde_json::json!({
                "actual":"Prepared","first_error_stage":null,
                "entry_family":entry_family,"invocation_compatibility":invocation_compatibility,
                "source_mode":"Production","limits":"I2paLimitsV1::default",
                "has_source_declaration_authority":prepared.source.module().has_source_declaration_authority(),
                "source_preserved":preserved,"terminal":terminal_receipt,
                "commit":"NOT RUN: preparation/custody diagnostic only",
                "semantic_equivalence":"NOT CLAIMED"
            })
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            let preserved = semantic_authority_preserved_for_test(&original, &failure.source);
            assert!(
                preserved,
                "CC1 production refusal lost sealed-source custody"
            );
            assert_eq!(
                original.module().has_source_declaration_authority(),
                failure.source.module().has_source_declaration_authority()
            );
            let named_check = match &failure.error {
                I2paErrorV1::SourceAuthority(I1Error::MissingRecursiveCurrentOrigin) => {
                    "MissingRecursiveCurrentOrigin"
                }
                _ => "other existing error; CC1a/S2R are not implemented",
            };
            serde_json::json!({
                "actual":"Rejected","first_error_stage":format!("{:?}",failure.stage),
                "entry_family":entry_family,"invocation_compatibility":invocation_compatibility,
                "error_variant":format!("{:?}",failure.error),
                "error_text":format!("{:?}",failure.error),"named_check":named_check,
                "source_mode":"Production","limits":"I2paLimitsV1::default",
                "has_source_declaration_authority":failure.source.module().has_source_declaration_authority(),
                "source_preserved":preserved,"terminal":terminal_receipt,
                "terminal_status":if terminal.borrow().is_some() {"meter dropped and captured"}
                    else {"NOT RUN: refusal occurred before meter construction"},
                "later_stages":"NOT RUN after actual prepare refusal",
                "commit":"NOT RUN","semantic_equivalence":"NOT CLAIMED"
            })
        }
    }
}

#[cfg(test)]
pub(super) fn production_roundtrip_for_test(
    source: SemanticallyTypedMonoCatProgram,
) -> Result<SemanticallyTypedMonoCatProgram, String> {
    let original = source.clone();
    let ordinary_sources = SourceOwnerAuthoritySetV1::production(source.module())
        .map_err(|error| format!("unobserved I2A authority failed: {error:?}"))?;
    let observed_counts = Rc::new(RefCell::new([0usize; 7]));
    let captured = Rc::clone(&observed_counts);
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let index = match work {
            AuthorityWorkV1::RecordVisit => 0,
            AuthorityWorkV1::CanonicalByteRead => 1,
            AuthorityWorkV1::CanonicalByteWrite => 2,
            AuthorityWorkV1::Operation => 3,
            AuthorityWorkV1::Ordering => 4,
            AuthorityWorkV1::PathMember => 5,
            AuthorityWorkV1::RecordReservation => 6,
        };
        let mut counts = captured.borrow_mut();
        counts[index] =
            counts[index]
                .checked_add(amount)
                .ok_or(AuthorityObservationFailureV1::Overflow {
                    resource: "production I2A predecessor-preservation census",
                })?;
        Ok(())
    });
    let observed_sources =
        SourceOwnerAuthoritySetV1::production_observed(source.module(), &observer)
            .map_err(|error| format!("observed I2A authority failed: {error:?}"))?;
    if ordinary_sources != observed_sources
        || observer.failure().is_some()
        || observed_counts.borrow().iter().all(|count| *count == 0)
    {
        return Err("I2-P-A production observation changed frozen I2A authority".into());
    }
    let prepared = match PrivateI2paConstructionSessionV1::new(source).prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            return Err(format!(
                "private I2-P-A production preparation failed at {:?}: {:?}",
                failure.stage, failure.error
            ));
        }
    };
    if !semantic_authority_preserved_for_test(&original, &prepared.source) {
        return Err("Prepared return changed semantic authority".into());
    }
    let returned = commit_private_candidate(prepared).source;
    if !semantic_authority_preserved_for_test(&original, &returned) {
        return Err("Private commit changed semantic authority".into());
    }
    // Exercise every rejection against this same canonically derived source;
    // fixture validation is not substituted for production derivation here.
    for stage in failure_stages_for_test() {
        let mut session = PrivateI2paConstructionSessionV1::new(original.clone());
        session.injected_failure = Some(stage);
        match session.prepare() {
            PrivateI2paPrepareResultV1::Rejected(failure)
                if failure.stage == stage
                    && semantic_authority_preserved_for_test(&original, &failure.source) => {}
            _ => {
                return Err(format!(
                    "Rejected return changed semantic authority at {stage:?}"
                ));
            }
        }
    }
    Ok(returned)
}

#[cfg(test)]
pub(super) fn blocked_fixture_returns_sum_eliminated_authority_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let source = semantically_typed_fixture(module);
    match PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.iter().copied().collect(),
        I2paLimitsV1::default(),
        None,
    )
    .prepare()
    {
        PrivateI2paPrepareResultV1::Rejected(PrivateI2paFailureV1 {
            stage: I2paFailureStageV1::EligibilityValidation,
            error: I2paErrorV1::BlockedSource,
            blocked: Some(blocked),
            source,
        }) if !blocked.blockers.is_empty()
            && source.module().callable_topology.is_none()
            && blocked.identity.validate().is_ok() =>
        {
            Ok(())
        }
        _ => Err(I2paErrorV1::BlockedSource),
    }
}

#[cfg(test)]
pub(super) fn frozen_source_tags_for_test(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(Vec<u8>, Vec<u8>), I2paErrorV1> {
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.iter().copied().collect());
    let inputs = derive_frozen_source_inputs(module, &mode)?;
    independently_validate_frozen_source_inputs(module, &inputs)?;
    let frozen = derive_private_prospective_topology(
        module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
        &inputs.meets,
    )?;
    independently_reconstruct_private_prospective_topology(module, &frozen)?;
    let core = frozen.native.core();
    let kinds = core
        .occurrences
        .iter()
        .map(|occurrence| occurrence.kind.tag())
        .collect();
    let domains = std::iter::repeat_n(1, core.direct_edges.len())
        .chain(std::iter::repeat_n(2, core.candidate_edges.len()))
        .chain(std::iter::repeat_n(3, core.open_dependencies.len()))
        .collect();
    Ok((kinds, domains))
}

#[cfg(test)]
pub(super) fn frozen_observation_preserves_predecessor_authority_for_test(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.iter().copied().collect());
    frozen_observation_preserves_predecessor_authority(module, &mode)
}

#[cfg(test)]
pub(super) fn validate_epoch_source_inputs_for_test(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
    observer: &AuthorityObservationV1,
) -> Result<(), I2paErrorV1> {
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.iter().copied().collect());
    let inputs = derive_frozen_source_inputs(module, &mode)?;
    let before = derive_frozen_source_inputs(module, &mode)?;
    let result = independently_validate_frozen_source_inputs_observed(module, &inputs, observer);
    assert_eq!(
        inputs, before,
        "validation preserves its borrowed source on both returns"
    );
    result
}

#[cfg(test)]
fn frozen_observation_preserves_predecessor_authority(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
) -> Result<(), I2paErrorV1> {
    let ordinary = derive_frozen_source_inputs(module, mode)?;

    let observed_counts = Rc::new(RefCell::new([0usize; 7]));
    let captured = Rc::clone(&observed_counts);
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let index = match work {
            AuthorityWorkV1::RecordVisit => 0,
            AuthorityWorkV1::CanonicalByteRead => 1,
            AuthorityWorkV1::CanonicalByteWrite => 2,
            AuthorityWorkV1::Operation => 3,
            AuthorityWorkV1::Ordering => 4,
            AuthorityWorkV1::PathMember => 5,
            AuthorityWorkV1::RecordReservation => 6,
        };
        let mut counts = captured.borrow_mut();
        counts[index] =
            counts[index]
                .checked_add(amount)
                .ok_or(AuthorityObservationFailureV1::Overflow {
                    resource: "predecessor-preservation census",
                })?;
        Ok(())
    });
    if matches!(mode, PrivateI2paSourceModeV1::Production) {
        let ordinary_sources =
            SourceOwnerAuthoritySetV1::production(module).map_err(I2paErrorV1::SourceAuthority)?;
        let observed_sources = SourceOwnerAuthoritySetV1::production_observed(module, &observer)
            .map_err(|error| observed_i2pa_error(&observer, error.into()))?;
        if ordinary_sources != observed_sources {
            return Err(I2paErrorV1::SourceProgramMismatch);
        }
    }
    let observed = derive_frozen_source_inputs_observed(module, mode, &observer)?;
    if ordinary != observed {
        return Err(I2paErrorV1::SourceProgramMismatch);
    }

    independently_validate_frozen_source_inputs(module, &ordinary)?;
    independently_validate_frozen_source_inputs_observed(module, &observed, &observer)?;

    let ordinary_topology = derive_private_prospective_topology(
        module,
        &ordinary.shadow,
        &ordinary.traversal,
        &ordinary.ordinary,
        &ordinary.subjects,
        &ordinary.meets,
    )?;
    let observed_topology = derive_private_prospective_topology_observed(
        module,
        &observed.shadow,
        &observed.traversal,
        &observed.ordinary,
        &observed.subjects,
        &observed.meets,
        &observer,
    )?;
    if ordinary_topology != observed_topology {
        return Err(I2paErrorV1::SourceProgramMismatch);
    }
    independently_reconstruct_private_prospective_topology(module, &ordinary_topology)?;
    independently_reconstruct_private_prospective_topology_observed(
        module,
        &observed_topology,
        &observer,
    )?;

    if observer.failure().is_some() || observed_counts.borrow().iter().all(|count| *count == 0) {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(())
}

/// Test-only (card 0234): a fresh validation meter in production's order.
/// Independent validation reconstructs the Independent transport phase first,
/// which needs the source-transport peak plan and a completed Exact phase
/// (`precharge_source_transport_phase`). Production installs both before it
/// validates (`reserve_peak_before_witness_construction`, then the exact
/// witness); this meter does the same, as the EI80 harness does.
#[cfg(test)]
fn transport_ready_validation_meter_for_test(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    frozen_adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
) -> Result<I2paMeterV1, I2paErrorV1> {
    let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
    meter.charge(
        I2paMeteredResourceV1::SourceRecords,
        source_record_census(module)?,
    )?;
    meter.charge(
        I2paMeteredResourceV1::SourceCanonicalBytes,
        source_canonical_census(eligible)?,
    )?;
    reserve_peak_before_witness_construction(
        module,
        source_record_census(module)?,
        eligible,
        frozen_adjuncts,
        &mut meter,
    )?;
    reconstruct_transport_for_x(
        module,
        eligible,
        SourceTransportPeakPhaseV1::Exact,
        &mut meter,
    )?;
    Ok(meter)
}

#[cfg(test)]
fn validate_provisional_record_for_test(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    frozen_reconstruction: &IndependentReconstructionReportV1,
    frozen_v4: &V4CorrespondenceReportV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
    frozen_adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
) -> Result<(), I2paErrorV1> {
    let mut meter = transport_ready_validation_meter_for_test(module, eligible, frozen_adjuncts)?;
    independently_validate_provisional(
        module,
        eligible,
        exact,
        behavior,
        binding,
        indexes,
        frozen_reconstruction,
        frozen_v4,
        reconstruction,
        &mut meter,
    )
}

#[cfg(test)]
fn clone_behavior_witness_for_test(
    source: &CallableBehaviorTopologyWitnessV1,
) -> CallableBehaviorTopologyWitnessV1 {
    CallableBehaviorTopologyWitnessV1 {
        owners: source.owners.clone(),
        occurrences: source.occurrences.clone(),
        direct_relations: source.direct_relations.clone(),
        candidate_relations: source.candidate_relations.clone(),
        open_dependencies: source.open_dependencies.clone(),
        iterations: source.iterations.clone(),
        graph: source.graph.clone(),
        scc_records: source.scc_records.clone(),
        condensation: source.condensation.clone(),
        scc_authority: source.scc_authority.clone(),
        identity: source.identity.clone(),
    }
}

#[cfg(test)]
fn encode_identity_section_unchecked_for_test<T>(
    payload: &mut Vec<u8>,
    tag: u8,
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
) -> Result<(), I2paErrorV1> {
    payload.push(tag);
    append_len(payload, values.len())?;
    for value in values {
        append_bytes(payload, identity(value))?;
    }
    Ok(())
}

#[cfg(test)]
fn behavior_payload_with_sections_for_test(
    behavior: &CallableBehaviorTopologyWitnessV1,
    sections: &[u8],
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&BEHAVIOR_WITNESS_SCHEMA.to_le_bytes());
    payload.extend_from_slice(&SOURCE_TOPOLOGY_SCHEMA.to_le_bytes());
    payload.push(BEHAVIOR_PROJECTION_RULE);
    for section in sections.iter().copied() {
        match section {
            0x01 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.owners,
                |value| value.canonical_bytes(),
            )?,
            0x02 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.occurrences,
                |value| value.source_identity.canonical_bytes(),
            )?,
            0x03 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.direct_relations,
                |value| value.source_identity.canonical_bytes(),
            )?,
            0x04 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.candidate_relations,
                |value| value.source_identity.canonical_bytes(),
            )?,
            0x05 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.open_dependencies,
                |value| value.source_identity.canonical_bytes(),
            )?,
            0x06 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.iterations,
                |value| value.source_identity.canonical_bytes(),
            )?,
            0x07 => {
                payload.push(section);
                append_bytes(&mut payload, behavior.graph.canonical_bytes())?;
            }
            0x08 => encode_identity_section_unchecked_for_test(
                &mut payload,
                section,
                &behavior.scc_records,
                |value| value.source_identity.canonical_bytes(),
            )?,
            0x09 => {
                payload.push(section);
                append_bytes(
                    &mut payload,
                    behavior.condensation.identity.canonical_bytes(),
                )?;
            }
            0x0a => {
                payload.push(section);
                append_bytes(&mut payload, behavior.scc_authority.canonical_bytes())?;
            }
            _ => return Err(I2paErrorV1::BehaviorWitnessMismatch),
        }
    }
    Ok(payload)
}

#[cfg(test)]
fn remint_behavior_for_test(
    behavior: &mut CallableBehaviorTopologyWitnessV1,
    sections: &[u8],
) -> Result<(), I2paErrorV1> {
    let payload = behavior_payload_with_sections_for_test(behavior, sections)?;
    behavior.identity = StableCallableBehaviorTopologyWitnessIdentityV1::mint(
        &mut i2pa_identity_session(),
        payload,
    )?;
    behavior.identity.validate()?;
    Ok(())
}

#[cfg(test)]
fn assert_reminted_behavior_rejected_for_test(
    prepared: &PreparedPrivateCallableMaterializedV5CommitV1,
    mut tampered: CallableBehaviorTopologyWitnessV1,
    sections: &[u8],
) -> Result<(), I2paErrorV1> {
    remint_behavior_for_test(&mut tampered, sections)?;
    // Card 0234: report what actually happened instead of masking it as
    // BehaviorWitnessMismatch.
    assert_ne!(
        tampered.identity, prepared.behavior_witness.identity,
        "the tamper did not change the behavior witness identity"
    );
    match validate_provisional_record_for_test(
        prepared.source.module(),
        &prepared.eligible,
        &prepared.exact_witness,
        &tampered,
        &prepared.binding,
        &prepared.adjuncts.derived_indexes,
        &prepared.adjuncts.frozen_reconstruction,
        &prepared.adjuncts.frozen_v4_correspondence,
        &prepared.adjuncts.reconstruction,
        &prepared.adjuncts.frozen_adjuncts,
    ) {
        Err(I2paErrorV1::BehaviorWitnessMismatch) => Ok(()),
        other => panic!(
            "a tampered behavior witness was not rejected as BehaviorWitnessMismatch: {other:?}"
        ),
    }
}

#[cfg(test)]
fn encode_indexes_with_sections_for_test(
    entries: &[I2paDerivedIndexEntryV1],
    sections: &[u8],
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = INDEX_SCHEMA.to_le_bytes().to_vec();
    for section in sections.iter().copied() {
        payload.push(section);
        let matching = entries
            .iter()
            .filter(|entry| entry.section == section)
            .collect::<Vec<_>>();
        append_len(&mut payload, matching.len())?;
        for entry in matching {
            append_bytes(&mut payload, &entry.key)?;
            append_len(&mut payload, entry.values.len())?;
            for value in entry.values.iter() {
                append_bytes(&mut payload, value)?;
            }
        }
    }
    Ok(payload)
}

#[cfg(test)]
pub(super) fn tamper_and_collision_rejection_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    fn validate_provisional(
        module: &MonoCatModule,
        eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
        exact: &ExactCallableTopologyV5SourceWitnessV1,
        behavior: &CallableBehaviorTopologyWitnessV1,
        binding: &CallableSourceBehaviorBindingV1,
        indexes: &PrivateI2paDerivedIndexesV1,
        frozen_reconstruction: &IndependentReconstructionReportV1,
        frozen_v4: &V4CorrespondenceReportV1,
        reconstruction: &PrivateI2paReconstructionWitnessV1,
        frozen_adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    ) -> Result<(), I2paErrorV1> {
        let mut meter =
            transport_ready_validation_meter_for_test(module, eligible, frozen_adjuncts)?;
        independently_validate_provisional(
            module,
            eligible,
            exact,
            behavior,
            binding,
            indexes,
            frozen_reconstruction,
            frozen_v4,
            reconstruction,
            &mut meter,
        )
    }

    fn prepare_fixture(
        module: MonoCatModule,
        ordinals: &[(DefId, u32)],
    ) -> Result<PreparedPrivateCallableMaterializedV5CommitV1, I2paErrorV1> {
        let source = semantically_typed_fixture(module);
        match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            I2paLimitsV1::default(),
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Prepared(prepared) => Ok(prepared),
            PrivateI2paPrepareResultV1::Rejected(failure) => Err(failure.error),
        }
    }

    let prepared = prepare_fixture(module, ordinals)?;
    // Card 0234: the untampered record must validate, so every tamper below is
    // refused by the comparison it targets, not by an earlier precondition.
    if let Err(error) = validate_provisional_record_for_test(
        prepared.source.module(),
        &prepared.eligible,
        &prepared.exact_witness,
        &prepared.behavior_witness,
        &prepared.binding,
        &prepared.adjuncts.derived_indexes,
        &prepared.adjuncts.frozen_reconstruction,
        &prepared.adjuncts.frozen_v4_correspondence,
        &prepared.adjuncts.reconstruction,
        &prepared.adjuncts.frozen_adjuncts,
    ) {
        panic!("the untampered provisional record must validate: {error:?}");
    }
    let all_behavior_sections = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let mut missing_owner = clone_behavior_witness_for_test(&prepared.behavior_witness);
    missing_owner.owners = missing_owner.owners[1..].into();
    assert_reminted_behavior_rejected_for_test(&prepared, missing_owner, &all_behavior_sections)?;

    let mut extra_occurrence = clone_behavior_witness_for_test(&prepared.behavior_witness);
    let duplicate_occurrence = extra_occurrence
        .occurrences
        .first()
        .cloned()
        .ok_or(I2paErrorV1::MissingRecord)?;
    let mut occurrences = extra_occurrence.occurrences.into_vec();
    occurrences.push(duplicate_occurrence);
    extra_occurrence.occurrences = occurrences.into_boxed_slice();
    assert_reminted_behavior_rejected_for_test(
        &prepared,
        extra_occurrence,
        &all_behavior_sections,
    )?;

    let mut wrong_scc_projection = clone_behavior_witness_for_test(&prepared.behavior_witness);
    wrong_scc_projection.scc_records = Box::new([]);
    assert_reminted_behavior_rejected_for_test(
        &prepared,
        wrong_scc_projection,
        &all_behavior_sections,
    )?;

    assert_reminted_behavior_rejected_for_test(
        &prepared,
        clone_behavior_witness_for_test(&prepared.behavior_witness),
        &[1, 2, 3, 4, 5, 6, 7, 8, 10],
    )?;
    assert_reminted_behavior_rejected_for_test(
        &prepared,
        clone_behavior_witness_for_test(&prepared.behavior_witness),
        &[1, 2, 4, 3, 5, 6, 7, 8, 9, 10],
    )?;

    let alternative = prepare_fixture(
        MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
        &[],
    )?;
    let PreparedPrivateCallableMaterializedV5CommitV1 {
        exact_witness: alternative_exact,
        behavior_witness: alternative_behavior,
        adjuncts: alternative_adjuncts,
        ..
    } = alternative;
    let PrivateI2paValidationAdjunctsV1 {
        frozen_reconstruction: alternative_frozen_reconstruction,
        frozen_v4_correspondence: alternative_frozen_v4,
        ..
    } = alternative_adjuncts;

    let mut wrong_condensation = clone_behavior_witness_for_test(&prepared.behavior_witness);
    wrong_condensation.condensation = alternative_behavior.condensation.clone();
    wrong_condensation.scc_authority = alternative_behavior.scc_authority.clone();
    assert_reminted_behavior_rejected_for_test(
        &prepared,
        wrong_condensation,
        &all_behavior_sections,
    )?;

    let (candidate_module, candidate_owner, [candidate_a, candidate_z]) =
        super::super::super::tests::opposite_candidate_order_fixture();
    let candidate_mode = PrivateI2paSourceModeV1::Fixture(BTreeMap::from([
        (candidate_a, 2),
        (candidate_z, 1),
        (candidate_owner, 3),
    ]));
    let candidate_inputs = derive_frozen_source_inputs(&candidate_module, &candidate_mode)?;
    let candidate_outcome = derive_private_prospective_topology(
        &candidate_module,
        &candidate_inputs.shadow,
        &candidate_inputs.traversal,
        &candidate_inputs.ordinary,
        &candidate_inputs.subjects,
        &candidate_inputs.meets,
    )?;
    let candidate_core = match candidate_outcome.native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible { core, .. }
        | NativeProspectiveCallableTopologyV5Outcome::Blocked { core, .. } => core,
    };
    let repeated_candidate = candidate_core
        .candidate_edges
        .first()
        .map(|edge| BehaviorCandidateRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            ordinal: edge.ordinal,
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .ok_or(I2paErrorV1::MissingRecord)?;
    let mut duplicate_candidate = clone_behavior_witness_for_test(&prepared.behavior_witness);
    duplicate_candidate.candidate_relations =
        vec![repeated_candidate.clone(), repeated_candidate].into_boxed_slice();
    assert_reminted_behavior_rejected_for_test(
        &prepared,
        duplicate_candidate,
        &all_behavior_sections,
    )?;

    let (iterate_module, iterate_ordinals) = super::tests::iterate_direct_fixture();
    let iterate_prepared = prepare_fixture(iterate_module, &iterate_ordinals)?;
    let mut wrong_iteration = clone_behavior_witness_for_test(&iterate_prepared.behavior_witness);
    wrong_iteration.iterations = Box::new([]);
    assert_reminted_behavior_rejected_for_test(
        &iterate_prepared,
        wrong_iteration,
        &all_behavior_sections,
    )?;

    let (open_module, open_owner) =
        super::super::super::tests::open_ordinary_indirect_origin_fixture();
    let open_mode = PrivateI2paSourceModeV1::Fixture(BTreeMap::from([(open_owner, 1)]));
    let open_inputs = derive_frozen_source_inputs(&open_module, &open_mode)?;
    let open_outcome = derive_private_prospective_topology(
        &open_module,
        &open_inputs.shadow,
        &open_inputs.traversal,
        &open_inputs.ordinary,
        &open_inputs.subjects,
        &open_inputs.meets,
    )?;
    let open_core = match open_outcome.native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible { core, .. }
        | NativeProspectiveCallableTopologyV5Outcome::Blocked { core, .. } => core,
    };
    let foreign_open = open_core
        .open_dependencies
        .first()
        .map(|dependency| BehaviorOpenDependencyV1 {
            occurrence: dependency.occurrence.clone(),
            source_owner: dependency.source_owner.clone(),
            semantic_protocol: dependency.semantic_protocol.clone(),
            kind: dependency.kind,
            source_identity: dependency.identity.clone(),
        })
        .ok_or(I2paErrorV1::MissingRecord)?;
    let mut substituted_open = clone_behavior_witness_for_test(&prepared.behavior_witness);
    substituted_open.open_dependencies = vec![foreign_open].into_boxed_slice();
    assert_reminted_behavior_rejected_for_test(
        &prepared,
        substituted_open,
        &all_behavior_sections,
    )?;

    let index_payload = encode_indexes_with_sections_for_test(
        &prepared.adjuncts.derived_indexes.entries,
        &[1, 2, 3, 4, 5, 6, 7, 8],
    )?;
    let omitted_index_section = PrivateI2paDerivedIndexesV1 {
        entries: prepared.adjuncts.derived_indexes.entries.clone(),
        identity: StablePrivateI2paDerivedIndexesIdentityV1::mint(
            &mut i2pa_identity_session(),
            index_payload,
        )?,
    };
    // Card 0235 (Claude G's G151-02): every subcase below reports its actual
    // result when it differs, instead of returning the expected variant.
    match validate_provisional_record_for_test(
        prepared.source.module(),
        &prepared.eligible,
        &prepared.exact_witness,
        &prepared.behavior_witness,
        &prepared.binding,
        &omitted_index_section,
        &prepared.adjuncts.frozen_reconstruction,
        &prepared.adjuncts.frozen_v4_correspondence,
        &prepared.adjuncts.reconstruction,
        &prepared.adjuncts.frozen_adjuncts,
    ) {
        Err(I2paErrorV1::DerivedIndexMismatch) => {}
        other => panic!("omitted index section: expected DerivedIndexMismatch, got {other:?}"),
    }

    let expected_readiness = IndependentlyExpectedReadinessV1 {
        terminal: prepared.adjuncts.readiness.counters,
        canonical_bytes: independently_encode_readiness_v1(prepared.adjuncts.readiness.counters)?,
    };
    let mut wrong_readiness_order = readiness_payload(prepared.adjuncts.readiness.counters)?;
    let first_counter = wrong_readiness_order[4..12].to_vec();
    let second_counter = wrong_readiness_order[12..20].to_vec();
    wrong_readiness_order[4..12].copy_from_slice(&second_counter);
    wrong_readiness_order[12..20].copy_from_slice(&first_counter);
    let reminted_wrong_readiness = PrivateI2paReadinessRecordV1 {
        counters: prepared.adjuncts.readiness.counters,
        identity: StablePrivateI2paReadinessIdentityV1::mint(
            &mut i2pa_identity_session(),
            wrong_readiness_order,
        )?,
    };
    match independently_validate_readiness_record_v1(&reminted_wrong_readiness, &expected_readiness)
    {
        Err(I2paErrorV1::ReadinessMismatch) => {}
        other => panic!("reordered readiness payload: expected ReadinessMismatch, got {other:?}"),
    }
    let PreparedPrivateCallableMaterializedV5CommitV1 {
        source,
        eligible,
        mut exact_witness,
        behavior_witness,
        mut binding,
        mut adjuncts,
    } = prepared;

    let exact_bytes = exact_witness.identity.canonical_bytes().to_vec();
    let behavior_bytes = behavior_witness.identity.canonical_bytes().to_vec();
    let original_source_identity = exact_witness.source_identity.clone();
    exact_witness.source_identity = alternative_exact.source_identity.clone();
    match validate_provisional(
        source.module(),
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &adjuncts.derived_indexes,
        &adjuncts.frozen_reconstruction,
        &adjuncts.frozen_v4_correspondence,
        &adjuncts.reconstruction,
        &adjuncts.frozen_adjuncts,
    ) {
        Err(I2paErrorV1::ExactWitnessMismatch) => {}
        other => {
            panic!("swapped exact source identity: expected ExactWitnessMismatch, got {other:?}")
        }
    }
    exact_witness.source_identity = original_source_identity;

    match validate_provisional(
        source.module(),
        &eligible,
        &exact_witness,
        &alternative_behavior,
        &binding,
        &adjuncts.derived_indexes,
        &adjuncts.frozen_reconstruction,
        &adjuncts.frozen_v4_correspondence,
        &adjuncts.reconstruction,
        &adjuncts.frozen_adjuncts,
    ) {
        Err(I2paErrorV1::BehaviorWitnessMismatch) => {}
        other => panic!(
            "another fixture's behavior witness: expected BehaviorWitnessMismatch, got {other:?}"
        ),
    }

    let original_binding_exact = binding.exact_source.clone();
    binding.exact_source = alternative_exact.identity.clone();
    match validate_provisional(
        source.module(),
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &adjuncts.derived_indexes,
        &adjuncts.frozen_reconstruction,
        &adjuncts.frozen_v4_correspondence,
        &adjuncts.reconstruction,
        &adjuncts.frozen_adjuncts,
    ) {
        Err(I2paErrorV1::SourceBehaviorBindingMismatch) => {}
        other => {
            panic!("swapped binding source: expected SourceBehaviorBindingMismatch, got {other:?}")
        }
    }
    binding.exact_source = original_binding_exact;

    for (frozen_reconstruction, frozen_v4) in [
        (
            &alternative_frozen_reconstruction,
            &adjuncts.frozen_v4_correspondence,
        ),
        (&adjuncts.frozen_reconstruction, &alternative_frozen_v4),
    ] {
        match validate_provisional(
            source.module(),
            &eligible,
            &exact_witness,
            &behavior_witness,
            &binding,
            &adjuncts.derived_indexes,
            frozen_reconstruction,
            frozen_v4,
            &adjuncts.reconstruction,
            &adjuncts.frozen_adjuncts,
        ) {
            Err(I2paErrorV1::ReconstructionMismatch) => {}
            other => {
                panic!("swapped frozen report: expected ReconstructionMismatch, got {other:?}")
            }
        }
    }

    adjuncts.readiness.counters.owners = adjuncts.readiness.counters.owners.checked_add(1).ok_or(
        I2paErrorV1::ResourceCounterOverflow("I2-P-A synthetic readiness owner tamper"),
    )?;
    let expected_readiness_bytes = independently_encode_readiness_v1(adjuncts.readiness.counters)?;
    assert_ne!(
        adjuncts.readiness.identity.canonical_bytes(),
        &*expected_readiness_bytes,
        "a tampered readiness owner count still encodes to the recorded identity bytes"
    );

    if let Some(entry) = adjuncts.derived_indexes.entries.first_mut()
        && let Some(first) = entry.key.first_mut()
    {
        *first ^= 0xff;
    }
    match validate_provisional(
        source.module(),
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &adjuncts.derived_indexes,
        &adjuncts.frozen_reconstruction,
        &adjuncts.frozen_v4_correspondence,
        &adjuncts.reconstruction,
        &adjuncts.frozen_adjuncts,
    ) {
        Err(I2paErrorV1::DerivedIndexMismatch) => {}
        other => panic!("flipped derived index key: expected DerivedIndexMismatch, got {other:?}"),
    }

    let mut overflow = I2paReadinessCountersV1::default();
    overflow.aggregate_work = usize::MAX;
    match independently_apply_terminal_plan_v1(overflow, 0) {
        Err(I2paErrorV1::ResourceCounterOverflow("I2-P-A aggregate work")) => {}
        other => {
            panic!("aggregate work overflow: expected its ResourceCounterOverflow, got {other:?}")
        }
    }
    match sort_work(usize::MAX) {
        Err(I2paErrorV1::ResourceCounterOverflow("I2-P-A canonical ordering work")) => {}
        other => panic!(
            "canonical ordering work overflow: expected its ResourceCounterOverflow, got {other:?}"
        ),
    }

    let mut collision = i2pa_identity_session();
    collision.force_digest = Some(StableDigestV1([7, 11, 13, 17]));
    let _ = StableExactCallableTopologyV5SourceWitnessIdentityV1::mint(&mut collision, vec![1])?;
    match StableCallableBehaviorTopologyWitnessIdentityV1::mint(&mut collision, vec![2]) {
        Err(I1Error::StableDigestCollision) => {}
        other => panic!("forced digest collision: expected StableDigestCollision, got {other:?}"),
    }
    assert_eq!(
        exact_witness.identity.canonical_bytes(),
        exact_bytes,
        "the collision changed the exact witness identity"
    );
    assert_eq!(
        behavior_witness.identity.canonical_bytes(),
        behavior_bytes,
        "the collision changed the behavior witness identity"
    );
    Ok(())
}

#[cfg(test)]
pub(super) fn every_failure_stage_returns_source_for_test(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    for stage in failure_stages_for_test() {
        let source = semantically_typed_fixture(module.clone());
        let original = source.clone();
        let result = PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            I2paLimitsV1::default(),
            Some(stage),
        )
        .prepare();
        match result {
            PrivateI2paPrepareResultV1::Rejected(failure)
                if failure.stage == stage
                    && semantic_authority_preserved_for_test(&original, &failure.source)
                    && failure.source.module().callable_topology.is_none()
                    && failure.blocked.is_none() => {}
            _ => return Err(I2paErrorV1::SourceProgramMismatch),
        }
    }
    Ok(())
}

#[cfg(test)]
fn failure_stages_for_test() -> [I2paFailureStageV1; 16] {
    [
        I2paFailureStageV1::FrozenSourceDerivation,
        I2paFailureStageV1::EligibilityValidation,
        I2paFailureStageV1::SuccessfulSourceValidation,
        I2paFailureStageV1::ExactWitnessConstruction,
        I2paFailureStageV1::BehaviorOwnerProjection,
        I2paFailureStageV1::BehaviorOccurrenceProjection,
        I2paFailureStageV1::BehaviorRelationProjection,
        I2paFailureStageV1::BehaviorIterationProjection,
        I2paFailureStageV1::BehaviorGraphValidation,
        I2paFailureStageV1::BehaviorSccValidation,
        I2paFailureStageV1::BehaviorWitnessConstruction,
        I2paFailureStageV1::SourceBehaviorBinding,
        I2paFailureStageV1::DerivedIndexConstruction,
        I2paFailureStageV1::IndependentReconstruction,
        I2paFailureStageV1::ReadinessSealing,
        I2paFailureStageV1::PrivateCandidateCommitPreparation,
    ]
}

#[cfg(test)]
pub(super) fn readiness_limits_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let exact = prepare_and_commit_fixture_for_test(module.clone(), ordinals)?.readiness;
    let exact_limits = I2paLimitsV1 {
        source_records: exact.source_records,
        source_canonical_bytes: exact.source_canonical_bytes,
        owners: exact.owners,
        occurrences: exact.occurrences,
        concrete_relations: exact.concrete_relations,
        open_dependencies: exact.open_dependencies,
        iterations: exact.iterations,
        path_components: exact.path_components,
        scc_records: exact.scc_records,
        scc_references: exact.scc_references,
        derived_index_entries: exact.derived_index_entries,
        canonical_output_bytes: exact.canonical_output_bytes,
        canonical_ordering_work: exact.canonical_ordering_work,
        reconstruction_work: exact.reconstruction_work,
        aggregate_work: exact.aggregate_work,
        peak_live_authority_records: exact.peak_live_authority_records,
    };
    let source = semantically_typed_fixture(module.clone());
    match PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.iter().copied().collect(),
        exact_limits,
        None,
    )
    .prepare()
    {
        PrivateI2paPrepareResultV1::Prepared(_) => {}
        PrivateI2paPrepareResultV1::Rejected(failure) => return Err(failure.error),
    }
    for (resource, limits) in one_under_limits(exact, exact_limits) {
        let source = semantically_typed_fixture(module.clone());
        match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            limits,
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Rejected(PrivateI2paFailureV1 {
                error:
                    I2paErrorV1::ResourceLimitExceeded {
                        resource: actual, ..
                    },
                source,
                blocked: None,
                ..
            }) if actual == resource && source.module().callable_topology.is_none() => {}
            _ => return Err(I2paErrorV1::ReadinessMismatch),
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn peak_census_boundaries_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let source_records = source_record_census(&module)?;
    let rejected_source = semantically_typed_fixture(module.clone());
    let source = semantically_typed_fixture(module);
    let prepared = match PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.iter().copied().collect(),
        I2paLimitsV1::default(),
        None,
    )
    .prepare()
    {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
        PrivateI2paPrepareResultV1::Rejected(failure) => return Err(failure.error),
    };
    let authoritative = authoritative_peak_boundaries(
        source_records,
        &prepared.eligible,
        &prepared.adjuncts.frozen_adjuncts,
        &prepared.behavior_witness,
        &prepared.adjuncts.derived_indexes,
    )?;
    let independent = independently_reconstruct_peak_boundaries(
        source_records,
        &prepared.eligible,
        &prepared.adjuncts.frozen_adjuncts,
        &prepared.behavior_witness,
        &prepared.adjuncts.derived_indexes,
    )?;
    let maximum = authoritative
        .iter()
        .copied()
        .max()
        .ok_or(I2paErrorV1::ReadinessMismatch)?;
    let admission_reservation = predecessor_stage_peak_upper_bound(source_records)?;
    if authoritative != independent
        || maximum
            != prepared
                .adjuncts
                .readiness
                .counters
                .peak_live_authority_records
    {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    assert!(admission_reservation > authoritative[0]);
    assert!(admission_reservation > maximum);
    assert_ne!(
        admission_reservation,
        prepared
            .adjuncts
            .readiness
            .counters
            .peak_live_authority_records
    );
    // Independent sensitivity oracles for formerly omitted nested authority.
    // These are census-only malformed copies, never candidate constructors.
    let baseline = frozen_d_semantic_record_census(&prepared.eligible)?;
    let mut changed = SealedEligibleCallableTopologyV5AuthorityV1 {
        core: prepared.eligible.core.clone(),
        eligibility_profile: prepared.eligible.eligibility_profile.clone(),
        identity: prepared.eligible.identity.clone(),
    };
    let mut usage = changed.core.predecessor.shadow.definition_usage.to_vec();
    if let Some(removed) = usage.pop() {
        let removed_records = 2 + removed.parameter_profile.logical_parameters.len();
        changed.core.predecessor.shadow.definition_usage = usage.into_boxed_slice();
        assert_eq!(
            frozen_d_semantic_record_census(&changed)?,
            baseline - removed_records
        );
        assert_eq!(
            independently_count_frozen_d_semantic_records(&changed)?,
            baseline - removed_records
        );
    }
    let mut extra_index = prepared.adjuncts.frozen_adjuncts.clone();
    if let Some(entry) = extra_index.derived_indexes.entries.first().cloned() {
        let mut entries = extra_index.derived_indexes.entries.to_vec();
        entries.push(entry);
        extra_index.derived_indexes.entries = entries.into_boxed_slice();
        let changed_boundaries = authoritative_peak_boundaries(
            source_records,
            &prepared.eligible,
            &extra_index,
            &prepared.behavior_witness,
            &prepared.adjuncts.derived_indexes,
        )?;
        let independently_changed = independently_reconstruct_peak_boundaries(
            source_records,
            &prepared.eligible,
            &extra_index,
            &prepared.behavior_witness,
            &prepared.adjuncts.derived_indexes,
        )?;
        assert_eq!(changed_boundaries, independently_changed);
        assert_eq!(changed_boundaries[0], authoritative[0]);
        for index in 1..11 {
            assert_eq!(changed_boundaries[index], authoritative[index] + 1);
        }
    }
    let mut limits = I2paLimitsV1::default();
    limits.peak_live_authority_records = maximum - 1;
    match PrivateI2paConstructionSessionV1::fixture(
        rejected_source,
        ordinals.iter().copied().collect(),
        limits,
        Some(I2paFailureStageV1::ExactWitnessConstruction),
    )
    .prepare()
    {
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            assert_eq!(
                failure.stage,
                I2paFailureStageV1::SuccessfulSourceValidation
            );
            assert!(matches!(
                failure.error,
                I2paErrorV1::ResourceLimitExceeded {
                    resource: "I2-P-A peak live authority records",
                    ..
                }
            ));
            assert!(failure.source.module().callable_topology.is_none());
        }
        PrivateI2paPrepareResultV1::Prepared(_) => return Err(I2paErrorV1::ReadinessMismatch),
    }
    Ok(())
}

#[cfg(test)]
fn one_under_limits(
    used: I2paReadinessCountersV1,
    exact: I2paLimitsV1,
) -> Vec<(&'static str, I2paLimitsV1)> {
    let mut result = Vec::new();
    macro_rules! lower {
        ($field:ident, $name:literal) => {
            if used.$field > 0 {
                let mut limits = exact;
                limits.$field = used.$field - 1;
                result.push(($name, limits));
            }
        };
    }
    lower!(source_records, "I2-P-A source records");
    lower!(source_canonical_bytes, "I2-P-A source canonical bytes");
    lower!(owners, "I2-P-A owners");
    lower!(occurrences, "I2-P-A occurrences");
    lower!(concrete_relations, "I2-P-A concrete relations");
    lower!(open_dependencies, "I2-P-A open dependencies");
    lower!(iterations, "I2-P-A Iterate records");
    lower!(path_components, "I2-P-A path components");
    lower!(scc_records, "I2-P-A SCC records");
    lower!(scc_references, "I2-P-A SCC references");
    lower!(derived_index_entries, "I2-P-A derived-index entries");
    lower!(canonical_output_bytes, "I2-P-A canonical output bytes");
    lower!(canonical_ordering_work, "I2-P-A canonical ordering work");
    lower!(reconstruction_work, "I2-P-A reconstruction work");
    lower!(aggregate_work, "I2-P-A aggregate work");
    lower!(
        peak_live_authority_records,
        "I2-P-A peak live authority records"
    );
    result
}

#[cfg(test)]
pub(super) fn adapter_census_sensitivity_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
    core: &PrivateCallableTopologyV5AssemblyCore,
    expected_bundle_records: usize,
    expected_census_values: usize,
) {
    assert_eq!(core.direct_authority.len(), 1);
    let predecessor = authoritative_frozen_predecessor_record_census(core).unwrap();
    let independent = independently_count_frozen_predecessor_records(core).unwrap();
    let semantic = frozen_d_semantic_record_census_core(core).unwrap();
    assert_eq!(predecessor, independent);

    // Census-only malformed copies isolate physical ownership of the existing
    // logical value records. They are never validated or published as authority.
    let mut no_bundle = core.clone();
    no_bundle.direct_authority = Box::new([]);
    for count in [
        authoritative_frozen_predecessor_record_census(&no_bundle).unwrap(),
        independently_count_frozen_predecessor_records(&no_bundle).unwrap(),
    ] {
        assert_eq!(predecessor - count, expected_bundle_records - 1);
    }
    assert_eq!(
        semantic - frozen_d_semantic_record_census_core(&no_bundle).unwrap(),
        expected_bundle_records
    );

    let mut no_census_values = core.clone();
    let DirectAuthorityBundleV1::Invocation(no_census_bundle) =
        &mut no_census_values.direct_authority[0]
    else {
        panic!("historical adapter census fixture must retain an invocation bundle")
    };
    let census = match &mut no_census_bundle.outcome {
        DirectCallUsageOutcomeV1::Requirement { census, .. }
        | DirectCallUsageOutcomeV1::RuleUnavailable { census, .. } => census,
    };
    let ProducerClassCensusRequestV1::Adapter(request) = &mut census.request else {
        panic!("expected the existing adapter census")
    };
    assert_eq!(
        request.source_values.len() + request.target_values.len(),
        expected_census_values
    );
    request.source_values = Box::new([]);
    request.target_values = Box::new([]);
    let DirectAuthorityBundleV1::Invocation(original_bundle) = &core.direct_authority[0] else {
        panic!("historical adapter census fixture must retain an invocation bundle")
    };
    assert_eq!(no_census_bundle.application, original_bundle.application);
    for count in [
        authoritative_frozen_predecessor_record_census(&no_census_values).unwrap(),
        independently_count_frozen_predecessor_records(&no_census_values).unwrap(),
    ] {
        assert_eq!(predecessor - count, expected_census_values);
    }
    assert_eq!(
        semantic - frozen_d_semantic_record_census_core(&no_census_values).unwrap(),
        expected_census_values
    );

    let source = semantically_typed_fixture(module);
    let source_records = source_record_census(source.module()).unwrap();
    let peak = authoritative_predecessor_stage_census(source_records, core).unwrap();
    assert_eq!(
        peak,
        independently_reconstruct_predecessor_stage_census(source_records, core).unwrap()
    );
    assert_eq!(
        peak - authoritative_predecessor_stage_census(source_records, &no_census_values).unwrap(),
        3 * expected_census_values
    );
    assert_eq!(
        peak - independently_reconstruct_predecessor_stage_census(
            source_records,
            &no_census_values
        )
        .unwrap(),
        3 * expected_census_values
    );
    for result in [
        authoritative_predecessor_stage_census(usize::MAX, core),
        independently_reconstruct_predecessor_stage_census(usize::MAX, core),
    ] {
        assert_eq!(
            result,
            Err(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A predecessor-stage actual peak"
            ))
        );
    }

    // Exercise the real transaction: exact capacity preserves the existing
    // structured Blocked return; one less rejects at the preceding peak check.
    for limit in [peak, peak - 1] {
        let original = source.clone();
        let limits = I2paLimitsV1 {
            peak_live_authority_records: limit,
            ..I2paLimitsV1::default()
        };
        let result = PrivateI2paConstructionSessionV1::fixture(
            source.clone(),
            ordinals.iter().copied().collect(),
            limits,
            None,
        )
        .prepare();
        let PrivateI2paPrepareResultV1::Rejected(failure) = result else {
            panic!("an unavailable adapter cannot produce a prepared candidate")
        };
        assert!(semantic_authority_preserved_for_test(
            &original,
            &failure.source
        ));
        if limit == peak {
            assert_eq!(failure.stage, I2paFailureStageV1::EligibilityValidation);
            assert_eq!(failure.error, I2paErrorV1::BlockedSource);
            assert!(!failure.blocked.as_ref().unwrap().blockers.is_empty());
        } else {
            assert_eq!(
                failure.stage,
                I2paFailureStageV1::SuccessfulSourceValidation
            );
            assert_eq!(
                failure.error,
                I2paErrorV1::ResourceLimitExceeded {
                    resource: "I2-P-A peak live authority records",
                    limit,
                }
            );
            assert!(failure.blocked.is_none());
        }
    }
}

#[cfg(test)]
pub(super) fn adapter_census_multiplicity_for_test(
    module: MonoCatModule,
    core: &PrivateCallableTopologyV5AssemblyCore,
) {
    assert_eq!(core.direct_authority.len(), 2);
    let source = semantically_typed_fixture(module);
    let source_records = source_record_census(source.module()).unwrap();
    let predecessor = authoritative_frozen_predecessor_record_census(core).unwrap();
    let independent = independently_count_frozen_predecessor_records(core).unwrap();
    assert_eq!(predecessor, independent);
    let predecessor_stage = authoritative_predecessor_stage_census(source_records, core).unwrap();
    let independent_stage =
        independently_reconstruct_predecessor_stage_census(source_records, core).unwrap();
    assert_eq!(predecessor_stage, independent_stage);

    // These are count-only malformed copies. They are never validated or
    // published as authority; their retained applications stay unchanged.
    for (cleared, expected_actual_decrease, expected_stage_decrease) in [
        (&[0usize][..], 3usize, 9usize),
        (&[1usize][..], 3usize, 9usize),
        (&[0usize, 1usize][..], 6usize, 18usize),
    ] {
        let mut changed = core.clone();
        for &index in cleared {
            let DirectAuthorityBundleV1::Invocation(changed_bundle) =
                &mut changed.direct_authority[index]
            else {
                panic!(
                    "historical ProductSpread fixture must retain an invocation bundle at {index}"
                )
            };
            let census = match &mut changed_bundle.outcome {
                DirectCallUsageOutcomeV1::Requirement { census, .. }
                | DirectCallUsageOutcomeV1::RuleUnavailable { census, .. } => census,
            };
            let ProducerClassCensusRequestV1::Adapter(request) = &mut census.request else {
                panic!("expected ProductSpread adapter census at occurrence {index}")
            };
            assert_eq!(request.source_values.len() + request.target_values.len(), 3);
            request.source_values = Box::new([]);
            request.target_values = Box::new([]);
            let DirectAuthorityBundleV1::Invocation(original_bundle) =
                &core.direct_authority[index]
            else {
                panic!(
                    "historical ProductSpread fixture must retain an invocation bundle at {index}"
                )
            };
            assert_eq!(changed_bundle.application, original_bundle.application);
        }

        for count in [
            authoritative_frozen_predecessor_record_census(&changed).unwrap(),
            independently_count_frozen_predecessor_records(&changed).unwrap(),
        ] {
            assert_eq!(predecessor - count, expected_actual_decrease);
        }
        for count in [
            authoritative_predecessor_stage_census(source_records, &changed).unwrap(),
            independently_reconstruct_predecessor_stage_census(source_records, &changed).unwrap(),
        ] {
            assert_eq!(predecessor_stage - count, expected_stage_decrease);
        }
    }
}

#[cfg(test)]
pub(super) fn architecture_guard_for_test() {
    fn struct_body<'source>(source: &'source str, name: &str) -> &'source str {
        let declaration = format!("struct {name} {{");
        source
            .split(&declaration)
            .nth(1)
            .and_then(|tail| tail.split("\n}").next())
            .expect("guarded private structure must remain source-visible")
    }

    fn function_slice<'source>(source: &'source str, start: &str, next: &str) -> &'source str {
        source
            .split(start)
            .nth(1)
            .and_then(|tail| tail.split(next).next())
            .expect("guarded private encoder must remain source-visible")
    }

    let source = include_str!("i2p_private_candidate.rs");
    let production = source
        .split(
            "#[cfg(test)]\n#[derive(Debug, PartialEq, Eq)]\npub(super) struct I2paTestSnapshotV1",
        )
        .next()
        .expect("test boundary must remain source-visible");
    let pipeline = include_str!("../../../../pipeline.rs");
    let effect = include_str!("../../../../effect_audit.rs");
    let frozen_authority_sources = [
        include_str!("../../../usage_linearity_handoff_v5.rs"),
        include_str!("../../i2b_candidate_origin.rs"),
        include_str!("../../i2b_subject_requirement.rs"),
        include_str!("../../i2b_candidate_protocol_meet.rs"),
        include_str!("../../authority_observation.rs"),
    ];
    for frozen in frozen_authority_sources {
        for forbidden in [
            "I2paMeterV1",
            "I2paLimitsV1",
            "I2paReadinessCountersV1",
            "I2paErrorV1",
        ] {
            assert!(
                !frozen.contains(forbidden),
                "frozen predecessor instrumentation depends on {forbidden}"
            );
        }
    }
    let candidate_clone = [
        "impl Clone for ",
        "PrivateCallableMaterializedV5CandidateV1",
    ]
    .concat();
    let prepared_clone = [
        "impl Clone for ",
        "PreparedPrivateCallableMaterializedV5CommitV1",
    ]
    .concat();
    assert!(!production.contains(&candidate_clone));
    assert!(!production.contains(&prepared_clone));
    assert!(!production.contains("Arc<"));
    assert!(!production.contains("Serialize"));
    assert!(!production.contains("Deserialize"));

    let eligible = struct_body(production, "SealedEligibleCallableTopologyV5AuthorityV1");
    assert_eq!(eligible.matches(':').count(), 3);
    assert!(eligible.contains("core: PrivateCallableTopologyV5AssemblyCore"));
    assert!(eligible.contains("eligibility_profile: CallableTopologyEligibilityProfileV1"));
    assert!(eligible.contains("identity: EligibleTopologyRootV1"));
    for forbidden in [
        "adjunct",
        "reconstruction",
        "readiness",
        "V4Correspondence",
        "DerivedIndexes",
    ] {
        assert!(!eligible.contains(forbidden));
    }

    let exact = struct_body(production, "ExactCallableTopologyV5SourceWitnessV1");
    assert_eq!(exact.matches(':').count(), 4);
    assert!(exact.contains("source_identity: EligibleTopologyRootV1"));
    assert!(exact.contains("identity: ExactSourceWitnessRootV1"));
    assert!(exact.contains("source_transport: Option<Box<[u8]>>"));
    assert!(exact.contains("generated_forms: Option<Box<[u8]>>"));
    for forbidden in [
        "behavior",
        "binding",
        "candidate",
        "readiness",
        "reconstruction",
        "V4",
        "DerivedIndexes",
    ] {
        assert!(!exact.contains(forbidden));
    }
    let exact_payload = function_slice(
        production,
        "fn exact_source_payload(",
        "fn exact_source_payload_observed(",
    );
    for required in [
        "selected_p_schema(source.mode())",
        "SOURCE_TOPOLOGY_SCHEMA",
        "u8::from(transport.is_some())",
        "2 * u8::from(forms.is_some())",
        "source.canonical_bytes()",
    ] {
        assert!(exact_payload.contains(required));
    }
    for forbidden in [
        "behavior",
        "binding",
        "outer candidate",
        "readiness",
        "reconstruction",
        "V4",
        "DerivedIndexes",
    ] {
        assert!(!exact_payload.contains(forbidden));
    }

    let behavior = struct_body(production, "CallableBehaviorTopologyWitnessV1");
    assert_eq!(behavior.matches(':').count(), 11);
    for required in [
        "owners:",
        "occurrences:",
        "direct_relations:",
        "candidate_relations:",
        "open_dependencies:",
        "iterations:",
        "graph:",
        "scc_records:",
        "condensation:",
        "scc_authority:",
        "identity: StableCallableBehaviorTopologyWitnessIdentityV1",
    ] {
        assert!(behavior.contains(required));
    }
    for forbidden in [
        "origin",
        "usage",
        "capture_contract",
        "producer",
        "eligibility",
        "blocker",
        "evidence",
        "exact_source",
        "adjunct",
        "readiness",
        "reconstruction",
    ] {
        assert!(!behavior.contains(forbidden));
    }
    let behavior_payload = function_slice(
        production,
        "fn behavior_payload(",
        "fn independently_encode_exact_source(",
    );
    for required in [
        "BEHAVIOR_WITNESS_SCHEMA",
        "SOURCE_TOPOLOGY_SCHEMA",
        "BEHAVIOR_PROJECTION_RULE",
        "payload.push(0x01)",
        "payload.push(0x0a)",
    ] {
        assert!(behavior_payload.contains(required));
    }
    for forbidden in [
        "CandidateOrigin",
        "usage",
        "capture_contract",
        "producer",
        "eligibility",
        "blocker",
        "evidence",
        "exact_source",
        "adjunct",
        "readiness",
        "reconstruction",
    ] {
        assert!(
            !behavior_payload.contains(forbidden),
            "authoritative behavior payload contains forbidden term {forbidden}"
        );
    }

    let independent_exact = function_slice(
        production,
        "fn independently_encode_exact_source(",
        "fn independently_encode_identity_section<T>(",
    );
    assert!(!independent_exact.contains("exact_source_payload("));
    let independent_behavior = function_slice(
        production,
        "fn independently_reconstruct_behavior(",
        "fn behavior_witness_equal(",
    );
    for forbidden in [
        "project_owners(",
        "project_occurrences(",
        "project_relations(",
        "project_iterations(",
        "project_scc_records(",
        "behavior_payload(",
        "validate_graph_commitment(",
        "validate_scc_projection(",
        "core.scc_authority.records",
    ] {
        assert!(
            !independent_behavior.contains(forbidden),
            "independent behavior reconstruction reuses authoritative domain logic {forbidden}"
        );
    }
    let independent_indexes = function_slice(
        production,
        "fn independently_encode_indexes(",
        "fn index_payload_size(",
    );
    assert!(!independent_indexes.contains("encode_indexes("));
    let independent_readiness = function_slice(
        production,
        "fn independently_encode_readiness_v1(",
        "fn prepare_independent_expected_readiness_v1(",
    );
    assert!(!independent_readiness.contains("readiness_payload("));
    for removed_post_hoc_path in [
        "fn measured_counters(",
        "fn enforce_limits(",
        "fn with_readiness_precharge(",
        "fn independent_peak_census(",
    ] {
        assert!(!production.contains(removed_post_hoc_path));
    }

    let readiness_record = struct_body(production, "PrivateI2paReadinessRecordV1");
    assert_eq!(readiness_record.matches(':').count(), 2);
    assert!(readiness_record.contains("counters: I2paReadinessCountersV1"));
    assert!(readiness_record.contains("identity: StablePrivateI2paReadinessIdentityV1"));
    assert!(!readiness_record.contains("canonical_bytes"));

    let binding = struct_body(production, "CallableSourceBehaviorBindingV1");
    assert_eq!(binding.matches(':').count(), 3);
    assert!(binding.contains("exact_source: ExactSourceWitnessRootV1"));
    assert!(binding.contains("behavior: StableCallableBehaviorTopologyWitnessIdentityV1"));
    assert!(binding.contains("identity: SourceBehaviorBindingRootV1"));

    let adjuncts = struct_body(production, "PrivateI2paValidationAdjunctsV1");
    assert_eq!(adjuncts.matches(':').count(), 6);
    for required in [
        "frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1",
        "frozen_reconstruction: IndependentReconstructionReportV1",
        "frozen_v4_correspondence: V4CorrespondenceReportV1",
        "derived_indexes: PrivateI2paDerivedIndexesV1",
        "readiness: PrivateI2paReadinessRecordV1",
        "reconstruction: PrivateI2paReconstructionWitnessV1",
    ] {
        assert!(adjuncts.contains(required));
    }

    let candidate = struct_body(production, "PrivateCallableMaterializedV5CandidateV1");
    assert_eq!(candidate.matches("validation:").count(), 1);
    for forbidden in [
        "frozen_adjuncts:",
        "frozen_reconstruction:",
        "frozen_v4_correspondence:",
        "derived_indexes:",
        "readiness:",
        "reconstruction:",
    ] {
        assert!(!candidate.contains(forbidden));
    }
    for production in [pipeline, effect] {
        assert!(!production.contains("PrivateCallableMaterializedV5CandidateV1"));
        assert!(!production.contains("CallableBehaviorTopologyWitnessV1"));
        assert!(!production.contains("StableExactCallableTopologyV5SourceWitnessIdentityV1"));
    }
    let commit = production
        .split("fn commit_private_candidate(")
        .nth(1)
        .and_then(|tail| tail.split("#[cfg(test)]").next())
        .expect("commit function must remain source-visible");
    for forbidden in [
        "Result<", "Vec::", ".sort", "validate", "mint(", "encode", "hash", "charge", "callback",
    ] {
        assert!(!commit.contains(forbidden), "commit contains {forbidden}");
    }
    assert!(
        !commit.contains('('),
        "commit must remain a move-only expression with no call edge"
    );
}

#[cfg(test)]
#[test]
fn i2pa_scan_precharge_meter_failure_is_atomic_and_retry_is_terminal() {
    for (source, aggregate, source_limit, aggregate_limit, expected) in [
        (
            0,
            0,
            6,
            usize::MAX,
            I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A source canonical bytes",
                limit: 6,
            },
        ),
        (
            0,
            0,
            usize::MAX,
            6,
            I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A aggregate work",
                limit: 6,
            },
        ),
        (
            usize::MAX - 4,
            usize::MAX - 4,
            usize::MAX,
            usize::MAX,
            I2paErrorV1::ResourceCounterOverflow("I2-P-A source canonical bytes"),
        ),
        (
            1,
            usize::MAX - 4,
            usize::MAX,
            usize::MAX,
            I2paErrorV1::ResourceCounterOverflow("I2-P-A aggregate work"),
        ),
    ] {
        let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1 {
            source_canonical_bytes: source_limit,
            aggregate_work: aggregate_limit,
            reconstruction_work: usize::MAX,
            ..I2paLimitsV1::default()
        })));
        meter.borrow_mut().counters.source_canonical_bytes = source;
        meter.borrow_mut().counters.reconstruction_work = aggregate - source;
        meter.borrow_mut().counters.aggregate_work = aggregate;
        let independent = Rc::new(RefCell::new(I2paFrozenObservationCensusV1 {
            source_canonical_bytes: source,
            reconstruction_work: aggregate - source,
            aggregate_work: aggregate,
            ..I2paFrozenObservationCensusV1::default()
        }));
        let before = meter.borrow().snapshot();
        let census_before = *independent.borrow();
        let observer = i2pa_authority_observer(&meter, &independent);
        assert_eq!(
            observer.precharge_canonical_ordering_comparison(3, 7),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(
            observed_i2pa_error(&observer, I2paErrorV1::ReadinessMismatch),
            expected
        );
        assert_eq!(meter.borrow().snapshot(), before);
        assert_eq!(*independent.borrow(), census_before);
        // Even a zero-sized retry cannot revive this failed transaction.
        assert_eq!(
            observer
                .clone()
                .precharge_canonical_ordering_comparison(0, 0),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(meter.borrow().snapshot(), before);
        assert_eq!(*independent.borrow(), census_before);
        assert_eq!(
            observed_i2pa_error(&observer, I2paErrorV1::ReadinessMismatch),
            expected
        );
    }
}

#[cfg(test)]
#[test]
fn i2pa_scan_precharge_maximum_bound_is_max_not_sum_or_sort_work() {
    for (left, right) in [(usize::MAX - 1, usize::MAX), (usize::MAX, usize::MAX - 1)] {
        let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1 {
            source_canonical_bytes: usize::MAX,
            aggregate_work: usize::MAX,
            ..I2paLimitsV1::default()
        })));
        let independent = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
        let observer = i2pa_authority_observer(&meter, &independent);
        // Synthetic bounds, no allocation. Sum or sort expansion would overflow.
        observer
            .precharge_canonical_ordering_comparison(left, right)
            .unwrap();
        let charged = meter.borrow().snapshot();
        assert_eq!(charged.source_canonical_bytes, usize::MAX);
        assert_eq!(charged.aggregate_work, usize::MAX);
        assert_eq!(charged.canonical_ordering_work, 0);
        assert_eq!(charged.canonical_output_bytes, 0);
        assert!(independent.borrow().matches(charged));
        assert_eq!(
            observer.precharge_canonical_ordering_comparison(0, 1),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(meter.borrow().snapshot(), charged);
        assert!(independent.borrow().matches(charged));
    }
}

#[cfg(test)]
#[test]
fn i2pa_scan_precharge_preserves_existing_census_failure_no_rollback() {
    let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1::default())));
    // Deliberately incoherent test-only sink state distinguishes meter atomicity
    // from an invented transaction-wide rollback guarantee. Ordinary coherent
    // census values cannot overflow before the corresponding bounded meter.
    let independent = Rc::new(RefCell::new(I2paFrozenObservationCensusV1 {
        aggregate_work: usize::MAX,
        ..I2paFrozenObservationCensusV1::default()
    }));
    let observer = i2pa_authority_observer(&meter, &independent);
    assert_eq!(
        observer.precharge_canonical_ordering_comparison(3, 7),
        Err(I1Error::ObservationInterrupted)
    );
    let charged = meter.borrow().snapshot();
    let census = *independent.borrow();
    assert_eq!(
        (charged.source_canonical_bytes, charged.aggregate_work),
        (7, 7)
    );
    assert_eq!(
        (census.source_canonical_bytes, census.aggregate_work),
        (7, usize::MAX)
    );
    assert_eq!(
        observed_i2pa_error(&observer, I2paErrorV1::ReadinessMismatch),
        I2paErrorV1::ResourceCounterOverflow("I2-P-A frozen observation aggregate")
    );
    assert_eq!(
        observer.precharge_canonical_ordering_comparison(0, 0),
        Err(I1Error::ObservationInterrupted)
    );
    assert_eq!(meter.borrow().snapshot(), charged);
    assert_eq!(*independent.borrow(), census);
}

#[cfg(test)]
mod event_correspondence_tests {
    use super::*;

    #[test]
    fn i2pa_d_product_spread_clone_caller_accounts_each_owned_field() {
        fn independent_clone_oracle(
            request: &ApplicationConventionAdapterRequestV1,
        ) -> (usize, usize) {
            let ApplicationConventionAdapterRequestV1 {
                class,
                source_convention,
                target_convention,
                source_values,
                target_values,
                identity,
            } = request;

            // Clone is scalar-only for this field, so canonical-buffer accounting
            // deliberately excludes it. The exhaustive match forces disposition
            // of every future rule-class variant.
            match *class {
                ApplicationConventionAdapterRuleClassV1::UnitInsertion
                | ApplicationConventionAdapterRuleClassV1::UnitElision
                | ApplicationConventionAdapterRuleClassV1::ProductSpread
                | ApplicationConventionAdapterRuleClassV1::ProductGather => {}
            }

            let sum_values = |values: &[StableSemanticObjectIdentityV1]| {
                values.iter().try_fold(0usize, |sum, value| {
                    sum.checked_add(value.canonical_bytes().len())
                })
            };
            let source_values_bytes = sum_values(source_values).expect("source-value byte sum");
            let target_values_bytes = sum_values(target_values).expect("target-value byte sum");
            let complete = [
                source_convention.canonical_bytes().len(),
                target_convention.canonical_bytes().len(),
                source_values_bytes,
                target_values_bytes,
                identity.canonical_bytes().len(),
            ]
            .into_iter()
            .try_fold(0usize, |sum, bytes| sum.checked_add(bytes))
            .expect("complete request clone byte sum");
            (complete, target_values_bytes)
        }

        // Exercise the real ProductSpread fixture through the real observed D
        // caller. The output contains the original application request and the
        // independently owned request produced by the protected Clone call.
        let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1::default())));
        let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
        let observer = i2pa_authority_observer(&meter, &census);
        let result = super::super::tests::derive_product_spread_observed_for_i2pa_test(&observer);
        assert!(census.borrow().matches(meter.borrow().snapshot()));

        let [DirectAuthorityBundleV1::Invocation(bundle)] = result.core().direct_authority.as_ref()
        else {
            panic!("ProductSpread fixture must have one invocation bundle")
        };
        let DirectCallApplicationMatchV1::AdapterRequired(application_request) =
            &bundle.application.application_match
        else {
            panic!("ProductSpread must retain an application adapter request")
        };
        let DirectCallUsageOutcomeV1::RuleUnavailable {
            census: retained, ..
        } = &bundle.outcome
        else {
            panic!("empty adapter registry must retain its complete census")
        };
        let ProducerClassCensusRequestV1::Adapter(census_request) = &retained.request else {
            panic!("adapter census must own the cloned adapter request")
        };

        let (required, target_values_bytes) = independent_clone_oracle(application_request);
        assert_eq!(
            adapter_request_clone_bytes(application_request).unwrap(),
            required
        );
        assert_eq!(application_request, census_request);
        assert_ne!(
            application_request.source_values.as_ptr(),
            census_request.source_values.as_ptr()
        );
        assert_ne!(
            application_request.target_values.as_ptr(),
            census_request.target_values.as_ptr()
        );
        for (left, right) in application_request
            .source_values
            .iter()
            .zip(census_request.source_values.iter())
            .chain(
                application_request
                    .target_values
                    .iter()
                    .zip(census_request.target_values.iter()),
            )
        {
            assert_eq!(left, right);
            assert_ne!(
                left.canonical_bytes().as_ptr(),
                right.canonical_bytes().as_ptr()
            );
        }
        assert_ne!(
            application_request
                .source_convention
                .canonical_bytes()
                .as_ptr(),
            census_request.source_convention.canonical_bytes().as_ptr()
        );
        assert_ne!(
            application_request
                .target_convention
                .canonical_bytes()
                .as_ptr(),
            census_request.target_convention.canonical_bytes().as_ptr()
        );
        assert_ne!(
            application_request.identity.canonical_bytes().as_ptr(),
            census_request.identity.canonical_bytes().as_ptr()
        );

        // Independent omission control: both real stores agree on the same wrong
        // request after removing the genuinely copied target_values contribution.
        // Agreement therefore survives while request sufficiency fails.
        assert!(target_values_bytes > 0);
        let omitted = required.checked_sub(target_values_bytes).unwrap();
        let bad_meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1::default())));
        let bad_census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
        bad_meter
            .borrow_mut()
            .charge(I2paMeteredResourceV1::CanonicalOutputBytes, omitted)
            .unwrap();
        bad_census
            .borrow_mut()
            .charge(I2paMeteredResourceV1::CanonicalOutputBytes, omitted)
            .unwrap();
        assert!(bad_census.borrow().matches(bad_meter.borrow().snapshot()));
        assert_eq!(
            bad_meter.borrow().snapshot().canonical_output_bytes,
            omitted
        );
        assert_ne!(
            omitted, required,
            "store agreement cannot prove clone sufficiency"
        );
    }

    #[test]
    fn i2pa_d_product_spread_selected_clone_debit_equals_independent_oracle() {
        fn independent_clone_oracle(request: &ApplicationConventionAdapterRequestV1) -> usize {
            let ApplicationConventionAdapterRequestV1 {
                class,
                source_convention,
                target_convention,
                source_values,
                target_values,
                identity,
            } = request;

            // The class is scalar-only. Exhaustive matching forces an explicit
            // disposition if the rule-class enum grows.
            match *class {
                ApplicationConventionAdapterRuleClassV1::UnitInsertion
                | ApplicationConventionAdapterRuleClassV1::UnitElision
                | ApplicationConventionAdapterRuleClassV1::ProductSpread
                | ApplicationConventionAdapterRuleClassV1::ProductGather => {}
            }

            let values_bytes = |values: &[StableSemanticObjectIdentityV1]| {
                values.iter().try_fold(0usize, |sum, value| {
                    sum.checked_add(value.canonical_bytes().len())
                })
            };
            let source_values = values_bytes(source_values).expect("source-value byte sum");
            let target_values = values_bytes(target_values).expect("target-value byte sum");
            [
                source_convention.canonical_bytes().len(),
                target_convention.canonical_bytes().len(),
                source_values,
                target_values,
                identity.canonical_bytes().len(),
            ]
            .into_iter()
            .try_fold(0usize, |sum, bytes| sum.checked_add(bytes))
            .expect("complete request clone byte sum")
        }

        let (request, actual_debit) =
            super::super::tests::product_spread_direct_outcome_clone_debit_for_i2pa_test();
        let required = independent_clone_oracle(&request);
        assert!(required > 0);
        assert_eq!(
            actual_debit, required,
            "the selected caller must authorize exactly the owned canonical buffers cloned"
        );
    }

    const WORK: [AuthorityWorkV1; 7] = [
        AuthorityWorkV1::RecordVisit,
        AuthorityWorkV1::RecordReservation,
        AuthorityWorkV1::CanonicalByteRead,
        AuthorityWorkV1::CanonicalByteWrite,
        AuthorityWorkV1::Ordering,
        AuthorityWorkV1::Operation,
        AuthorityWorkV1::PathMember,
    ];

    // Independent request oracle: no production sort_work, resource selector,
    // meter, census update, or matches implementation computes the expectation.
    fn request(work: AuthorityWorkV1, amount: usize) -> Option<(usize, usize)> {
        let category = match work {
            AuthorityWorkV1::RecordVisit | AuthorityWorkV1::RecordReservation => 0,
            AuthorityWorkV1::CanonicalByteRead => 1,
            AuthorityWorkV1::CanonicalByteWrite => 2,
            AuthorityWorkV1::Ordering => 3,
            AuthorityWorkV1::Operation | AuthorityWorkV1::PathMember => 4,
        };
        let normalized = if work == AuthorityWorkV1::Ordering {
            let mut power = 1u128;
            let mut rounds = 0u128;
            while power < amount as u128 {
                power *= 2;
                rounds += 1;
            }
            usize::try_from((amount as u128) * (rounds + 1)).ok()?
        } else {
            amount
        };
        Some((category, normalized))
    }

    fn category(counters: &mut I2paReadinessCountersV1, index: usize) -> &mut usize {
        match index {
            0 => &mut counters.source_records,
            1 => &mut counters.source_canonical_bytes,
            2 => &mut counters.canonical_output_bytes,
            3 => &mut counters.canonical_ordering_work,
            4 => &mut counters.reconstruction_work,
            _ => panic!("invalid test category"),
        }
    }

    fn projection(c: I2paReadinessCountersV1) -> I2paFrozenObservationCensusV1 {
        I2paFrozenObservationCensusV1 {
            source_records: c.source_records,
            source_canonical_bytes: c.source_canonical_bytes,
            canonical_output_bytes: c.canonical_output_bytes,
            canonical_ordering_work: c.canonical_ordering_work,
            reconstruction_work: c.reconstruction_work,
            aggregate_work: c.aggregate_work,
        }
    }

    fn expected_after(
        mut before: I2paReadinessCountersV1,
        work: AuthorityWorkV1,
        amount: usize,
    ) -> I2paReadinessCountersV1 {
        let (index, normalized) = request(work, amount).expect("representable test request");
        *category(&mut before, index) += normalized;
        before.aggregate_work += normalized;
        before
    }

    fn pair(
        seed: I2paReadinessCountersV1,
    ) -> (
        Rc<RefCell<I2paMeterV1>>,
        Rc<RefCell<I2paFrozenObservationCensusV1>>,
    ) {
        let mut meter = I2paMeterV1::new(I2paLimitsV1 {
            source_records: usize::MAX,
            source_canonical_bytes: usize::MAX,
            canonical_output_bytes: usize::MAX,
            canonical_ordering_work: usize::MAX,
            reconstruction_work: usize::MAX,
            aggregate_work: usize::MAX,
            ..I2paLimitsV1::default()
        });
        meter.counters = seed;
        (
            Rc::new(RefCell::new(meter)),
            Rc::new(RefCell::new(projection(seed))),
        )
    }

    fn exact(
        expected: I2paReadinessCountersV1,
        meter: &Rc<RefCell<I2paMeterV1>>,
        census: &Rc<RefCell<I2paFrozenObservationCensusV1>>,
    ) -> bool {
        meter.borrow().snapshot() == expected && *census.borrow() == projection(expected)
    }

    #[test]
    fn i2pa_event_all_work_variants_match_normalized_completed_prefixes() {
        let mut expected = I2paReadinessCountersV1 {
            peak_live_authority_records: 19,
            ..I2paReadinessCountersV1::default()
        };
        let (meter, census) = pair(expected);
        let observer = i2pa_authority_observer(&meter, &census);
        for amount in [0, 1, 2, 3, 4, 7, 8, 9, 31, 32, 33] {
            for work in WORK {
                expected = expected_after(expected, work, amount);
                observer.clone().charge(work, amount).unwrap();
                assert!(exact(expected, &meter, &census), "{work:?}({amount})");
                assert!(census.borrow().matches(meter.borrow().snapshot()));
            }
        }
        assert_eq!(observer.failure(), None);
        drop(observer);
        assert_eq!(Rc::strong_count(&meter), 1);
        assert_eq!(Rc::strong_count(&census), 1);
        let (fresh_meter, fresh_census) = pair(I2paReadinessCountersV1::default());
        assert!(exact(
            I2paReadinessCountersV1::default(),
            &fresh_meter,
            &fresh_census
        ));
    }

    #[test]
    fn i2pa_event_category_and_aggregate_rejection_preserve_prior_prefix() {
        let labels = [
            "I2-P-A source records",
            "I2-P-A source canonical bytes",
            "I2-P-A canonical output bytes",
            "I2-P-A canonical ordering work",
            "I2-P-A reconstruction work",
        ];
        for work in WORK {
            let (index, _) = request(work, 2).unwrap();
            for failure_kind in 0..4 {
                let mut seed = I2paReadinessCountersV1 {
                    peak_live_authority_records: 19,
                    ..I2paReadinessCountersV1::default()
                };
                if failure_kind < 2 {
                    *category(&mut seed, index) = 1;
                    seed.aggregate_work = 1;
                } else {
                    *category(
                        &mut seed,
                        if failure_kind == 2 {
                            index
                        } else {
                            (index + 1) % 5
                        },
                    ) = usize::MAX;
                    seed.aggregate_work = usize::MAX;
                }
                let (meter, census) = pair(seed);
                let expected_failure = match failure_kind {
                    0 => {
                        let mut m = meter.borrow_mut();
                        match index {
                            0 => m.limits.source_records = 1,
                            1 => m.limits.source_canonical_bytes = 1,
                            2 => m.limits.canonical_output_bytes = 1,
                            3 => m.limits.canonical_ordering_work = 1,
                            4 => m.limits.reconstruction_work = 1,
                            _ => unreachable!(),
                        }
                        AuthorityObservationFailureV1::Limit {
                            resource: labels[index],
                            limit: 1,
                        }
                    }
                    1 => {
                        meter.borrow_mut().limits.aggregate_work = 1;
                        AuthorityObservationFailureV1::Limit {
                            resource: "I2-P-A aggregate work",
                            limit: 1,
                        }
                    }
                    2 => AuthorityObservationFailureV1::Overflow {
                        resource: labels[index],
                    },
                    3 => AuthorityObservationFailureV1::Overflow {
                        resource: "I2-P-A aggregate work",
                    },
                    _ => unreachable!(),
                };
                let observer = i2pa_authority_observer(&meter, &census);
                assert_eq!(
                    observer.charge(work, 2),
                    Err(I1Error::ObservationInterrupted)
                );
                assert_eq!(observer.failure(), Some(expected_failure));
                assert!(exact(seed, &meter, &census));
                assert_eq!(
                    observer.clone().charge(AuthorityWorkV1::RecordVisit, 0),
                    Err(I1Error::ObservationInterrupted)
                );
                assert!(exact(seed, &meter, &census));
                assert_eq!(observer.failure(), Some(expected_failure));
            }
        }
    }

    #[test]
    fn i2pa_event_exact_maximum_and_zero_are_admitted_before_overflow() {
        for work in WORK {
            let (index, amount) = request(work, 1).unwrap();
            assert_eq!(amount, 1);
            let mut seed = I2paReadinessCountersV1::default();
            *category(&mut seed, index) = usize::MAX - 1;
            seed.aggregate_work = usize::MAX - 1;
            let (meter, census) = pair(seed);
            let observer = i2pa_authority_observer(&meter, &census);
            observer.charge(work, 1).unwrap();
            let expected = expected_after(seed, work, 1);
            assert_eq!(expected.aggregate_work, usize::MAX);
            assert!(exact(expected, &meter, &census));
            observer.charge(work, 0).unwrap();
            assert!(exact(expected, &meter, &census));
            assert_eq!(
                observer.charge(work, 1),
                Err(I1Error::ObservationInterrupted)
            );
            assert!(exact(expected, &meter, &census));
        }
    }

    #[test]
    fn i2pa_event_normalization_overflow_precedes_either_store() {
        let seed = expected_after(
            I2paReadinessCountersV1::default(),
            AuthorityWorkV1::Operation,
            3,
        );
        let (meter, census) = pair(seed);
        let observer = i2pa_authority_observer(&meter, &census);
        assert_eq!(request(AuthorityWorkV1::Ordering, usize::MAX), None);
        assert_eq!(
            observer.charge(AuthorityWorkV1::Ordering, usize::MAX),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(
            observer.failure(),
            Some(AuthorityObservationFailureV1::Overflow {
                resource: "I2-P-A canonical ordering work"
            })
        );
        assert!(exact(seed, &meter, &census));
        assert_eq!(
            observer.charge(AuthorityWorkV1::Operation, 0),
            Err(I1Error::ObservationInterrupted)
        );
        assert!(exact(seed, &meter, &census));
    }

    #[test]
    fn i2pa_event_pending_charge_and_incomplete_accounting_discriminator() {
        let seed = I2paReadinessCountersV1::default();
        let expected = expected_after(seed, AuthorityWorkV1::Ordering, 3);
        assert_eq!(expected.canonical_ordering_work, 9);
        let (meter, census) = pair(seed);
        // Execute the two real store operations separately to observe the
        // proof-only pending event, not a new runtime transaction object.
        meter
            .borrow_mut()
            .charge(I2paMeteredResourceV1::CanonicalOrderingWork, 9)
            .unwrap();
        assert_eq!(meter.borrow().snapshot(), expected);
        assert_eq!(*census.borrow(), projection(seed));
        // Omitting the census update satisfies <= but not exact accounting.
        assert!(census.borrow().aggregate_work <= meter.borrow().snapshot().aggregate_work);
        assert!(!exact(expected, &meter, &census));
        assert!(!census.borrow().matches(meter.borrow().snapshot()));
        census
            .borrow_mut()
            .charge(I2paMeteredResourceV1::CanonicalOrderingWork, 9)
            .unwrap();
        assert!(exact(expected, &meter, &census));
    }

    #[test]
    fn i2pa_event_equal_stores_with_wrong_normalization_fail_request_oracle() {
        let seed = I2paReadinessCountersV1::default();
        let expected = expected_after(seed, AuthorityWorkV1::Ordering, 3);
        let (meter, census) = pair(seed);
        // Deliberately faulty test-only adapter: both stores receive raw length
        // 3, instead of the independently specified normalized charge 9.
        meter
            .borrow_mut()
            .charge(I2paMeteredResourceV1::CanonicalOrderingWork, 3)
            .unwrap();
        census
            .borrow_mut()
            .charge(I2paMeteredResourceV1::CanonicalOrderingWork, 3)
            .unwrap();
        assert!(census.borrow().matches(meter.borrow().snapshot()));
        assert!(!exact(expected, &meter, &census));
        assert_eq!(meter.borrow().snapshot().aggregate_work, 3);
        assert_eq!(expected.aggregate_work, 9);
    }
}

#[cfg(test)]
mod retained_projection_census_tests {
    use super::*;

    fn prepared_direct() -> PreparedPrivateCallableMaterializedV5CommitV1 {
        let (module, ordinals) =
            super::super::tests::direct_fixture(super::super::tests::DirectFixtureKind::Static, 0);
        match PrivateI2paConstructionSessionV1::fixture(
            semantically_typed_fixture(module),
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Prepared(value) => value,
            PrivateI2paPrepareResultV1::Rejected(failure) => panic!("{failure:?}"),
        }
    }

    fn copy_eligible(
        value: &SealedEligibleCallableTopologyV5AuthorityV1,
    ) -> SealedEligibleCallableTopologyV5AuthorityV1 {
        SealedEligibleCallableTopologyV5AuthorityV1 {
            core: value.core.clone(),
            eligibility_profile: value.eligibility_profile.clone(),
            identity: value.identity.clone(),
        }
    }

    fn boundaries(
        prepared: &PreparedPrivateCallableMaterializedV5CommitV1,
        eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
        behavior: &CallableBehaviorTopologyWitnessV1,
    ) -> [usize; 11] {
        let source = source_record_census(prepared.source.module()).unwrap();
        let authoritative = authoritative_peak_boundaries(
            source,
            eligible,
            &prepared.adjuncts.frozen_adjuncts,
            behavior,
            &prepared.adjuncts.derived_indexes,
        )
        .unwrap();
        assert_eq!(
            authoritative,
            independently_reconstruct_peak_boundaries(
                source,
                eligible,
                &prepared.adjuncts.frozen_adjuncts,
                behavior,
                &prepared.adjuncts.derived_indexes,
            )
            .unwrap()
        );
        authoritative
    }

    #[test]
    fn i2pa_projection_scc_members_have_distinct_frozen_and_behavior_stage_weights() {
        let prepared = prepared_direct();
        let before = boundaries(&prepared, &prepared.eligible, &prepared.behavior_witness);
        let frozen = frozen_d_semantic_record_census(&prepared.eligible).unwrap();
        let behavior = behavior_record_census(&prepared.behavior_witness).unwrap();
        assert_eq!(
            frozen,
            independently_count_frozen_d_semantic_records(&prepared.eligible).unwrap()
        );
        assert_eq!(
            behavior,
            independently_count_behavior_records(&prepared.behavior_witness).unwrap()
        );
        // This existing direct fixture has two singleton SCCs. Each population
        // independently owns two member projections, despite equal identities.
        let mut no_members = copy_eligible(&prepared.eligible);
        assert_eq!(no_members.core.scc_authority.records.len(), 2);
        for record in no_members.core.scc_authority.records.iter_mut() {
            assert_eq!(record.members.len(), 1);
            record.members = Box::new([]);
        }
        for value in [
            frozen_d_semantic_record_census(&no_members).unwrap(),
            independently_count_frozen_d_semantic_records(&no_members).unwrap(),
        ] {
            assert_eq!(frozen - value, 2);
        }
        let changed = boundaries(&prepared, &no_members, &prepared.behavior_witness);
        assert_eq!(
            std::array::from_fn::<_, 11, _>(|i| before[i] - changed[i]),
            [4, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]
        );

        // No Clone implementation is added to the owning witness. This explicit
        // count-only copy is never validated, sealed, committed or admitted.
        let original = &prepared.behavior_witness;
        let mut no_behavior_members = CallableBehaviorTopologyWitnessV1 {
            owners: original.owners.clone(),
            occurrences: original.occurrences.clone(),
            direct_relations: original.direct_relations.clone(),
            candidate_relations: original.candidate_relations.clone(),
            open_dependencies: original.open_dependencies.clone(),
            iterations: original.iterations.clone(),
            graph: original.graph.clone(),
            scc_records: original.scc_records.clone(),
            condensation: original.condensation.clone(),
            scc_authority: original.scc_authority.clone(),
            identity: original.identity.clone(),
        };
        for record in no_behavior_members.scc_records.iter_mut() {
            assert_eq!(record.members.len(), 1);
            record.members = Box::new([]);
        }
        for value in [
            behavior_record_census(&no_behavior_members).unwrap(),
            independently_count_behavior_records(&no_behavior_members).unwrap(),
        ] {
            assert_eq!(behavior - value, 2);
        }
        let changed = boundaries(&prepared, &prepared.eligible, &no_behavior_members);
        assert_eq!(
            std::array::from_fn::<_, 11, _>(|i| before[i] - changed[i]),
            [0, 0, 0, 0, 2, 2, 2, 4, 2, 2, 2]
        );
        let both = boundaries(&prepared, &no_members, &no_behavior_members);
        assert_eq!(
            std::array::from_fn::<_, 11, _>(|i| before[i] - both[i]),
            [4, 2, 2, 2, 4, 4, 4, 6, 4, 4, 4]
        );
        assert_eq!(original.identity, no_behavior_members.identity);
        assert_eq!(prepared.eligible.identity, no_members.identity);
        assert_eq!(prepared.eligible.core.identity, no_members.core.identity);
    }

    fn clear_candidate_projection(candidate: &mut CandidateArmOutcomeV1, field: usize) -> usize {
        let (subject, contributors, declarations) = match &mut candidate.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(value) => (
                &mut value.subject,
                &mut value.contributors,
                &mut value.candidate_origin_declarations,
            ),
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => (
                &mut value.subject,
                &mut value.contributors,
                &mut value.candidate_origin_declarations,
            ),
        };
        match field {
            0 => std::mem::take(&mut subject.contributors).len(),
            1 => std::mem::take(contributors).len(),
            2 => std::mem::take(declarations).len(),
            _ => panic!("unknown projection field"),
        }
    }

    fn clear_projection(
        core: &mut PrivateCallableTopologyV5AssemblyCore,
        use_index: usize,
        secondary: bool,
        candidate: usize,
        field: usize,
    ) -> usize {
        let meets = &mut core.predecessor.meets;
        let outcome = meets
            .ordinary
            .iter_mut()
            .map(|v| &mut v.outcome)
            .chain(meets.traversal.iter_mut().map(|v| &mut v.outcome))
            .nth(use_index)
            .unwrap();
        let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome,
            ..
        } = outcome
        else {
            panic!("closed use")
        };
        if field == 3 {
            let ClosedProtocolUseMeetOutcomeV1::Requirement(value) = outcome else {
                panic!("protocol requirement")
            };
            return std::mem::take(&mut value.candidate_requirements).len();
        }
        if secondary {
            let ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(value) = outcome else {
                panic!("second owned population")
            };
            clear_candidate_projection(&mut value.candidate_outcomes[candidate], field)
        } else {
            clear_candidate_projection(&mut candidates[candidate], field)
        }
    }

    fn c_projection_contributions(case: u8, expected_total: usize) {
        let prepared = prepared_direct();
        // C's existing source/requirement fixtures derive and independently
        // reconstruct these meet records. Embed them only in a census container:
        // this is NOT a D derivation for that C subject and is never admitted.
        let mut base = copy_eligible(&prepared.eligible);
        base.core.predecessor.meets =
            super::super::super::tests::projection_census_fixture_for_i2pa(case);
        let mut targets = Vec::new();
        for (use_index, use_outcome) in base
            .core
            .predecessor
            .meets
            .ordinary
            .iter()
            .map(|v| &v.outcome)
            .chain(
                base.core
                    .predecessor
                    .meets
                    .traversal
                    .iter()
                    .map(|v| &v.outcome),
            )
            .enumerate()
        {
            let ProspectiveUseOutcomeV1::Closed {
                candidates,
                outcome,
                ..
            } = use_outcome
            else {
                panic!("closed fixture")
            };
            for candidate in 0..candidates.len() {
                for field in 0..3 {
                    targets.push((use_index, false, candidate, field));
                }
            }
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {
                    targets.push((use_index, false, 0, 3))
                }
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(value) => {
                    assert_eq!(candidates.as_ref(), value.candidate_outcomes.as_ref());
                    assert_ne!(candidates.as_ptr(), value.candidate_outcomes.as_ptr());
                    for candidate in 0..value.candidate_outcomes.len() {
                        for field in 0..3 {
                            targets.push((use_index, true, candidate, field));
                        }
                    }
                }
            }
        }
        assert!(!targets.is_empty());
        let predecessor = authoritative_frozen_predecessor_record_census(&base.core).unwrap();
        assert_eq!(
            predecessor,
            independently_count_frozen_predecessor_records(&base.core).unwrap()
        );
        let before = boundaries(&prepared, &base, &prepared.behavior_witness);
        let mut total = 0;
        let mut all_cleared = copy_eligible(&base);
        for &(use_index, secondary, candidate, field) in &targets {
            let mut changed = copy_eligible(&base);
            let removed =
                clear_projection(&mut changed.core, use_index, secondary, candidate, field);
            assert!(removed > 0);
            total += removed;
            assert_eq!(
                removed,
                clear_projection(
                    &mut all_cleared.core,
                    use_index,
                    secondary,
                    candidate,
                    field
                )
            );
            for counted in [
                authoritative_frozen_predecessor_record_census(&changed.core).unwrap(),
                independently_count_frozen_predecessor_records(&changed.core).unwrap(),
            ] {
                assert_eq!(
                    predecessor - counted,
                    removed,
                    "case={case} target={use_index}/{secondary}/{candidate}/{field}"
                );
            }
            let after = boundaries(&prepared, &changed, &prepared.behavior_witness);
            for i in 0..11 {
                assert_eq!(
                    before[i] - after[i],
                    if i == 0 { 3 * removed } else { removed }
                );
            }
            assert_eq!(changed.core.identity, base.core.identity);
            assert_eq!(
                changed.core.predecessor.meets.root,
                base.core.predecessor.meets.root
            );
        }
        assert_eq!(total, expected_total);
        for counted in [
            authoritative_frozen_predecessor_record_census(&all_cleared.core).unwrap(),
            independently_count_frozen_predecessor_records(&all_cleared.core).unwrap(),
        ] {
            assert_eq!(predecessor - counted, expected_total);
        }
    }

    #[test]
    fn i2pa_projection_c_success_contributes_seven_retained_references() {
        c_projection_contributions(0, 7);
    }

    #[test]
    fn i2pa_projection_c_candidate_failure_counts_both_owned_populations() {
        c_projection_contributions(1, 12);
    }

    #[test]
    fn i2pa_projection_c_protocol_failure_counts_both_requirement_populations() {
        c_projection_contributions(2, 12);
    }
}

#[cfg(test)]
#[test]
fn i2pa_empty_compositional_revalidation_completes_one_fresh_replay_and_restores_source() {
    use crate::pcg::arena::MonoCatGraph;

    // EI31 removes the extra reverse-wrapper cycle, not the independent native
    // replay. The old three-owner 82 > 81 witness remains historical evidence;
    // its removal does not establish the old reservation formula's sufficiency.
    let source = semantically_typed_fixture(MonoCatModule::new(MonoCatGraph::new()));
    let (mut module, _) = source.open_for_callable_materialization(
        crate::compiler::callable_materialization::CallableMaterializationAccess::new(),
    );
    module.callable_topology = Some(build_topology(&module).unwrap());
    let source_records = source_record_census(&module).unwrap();
    assert_eq!(source_records, 1); // The required Pure effect is still a record.
    let reservation = predecessor_stage_peak_upper_bound(source_records).unwrap();
    assert_eq!(reservation, 81);

    let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1::default())));
    meter
        .borrow()
        .authorize_peak_reservation(reservation)
        .unwrap();
    let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
    let replay_milestones = Rc::new(RefCell::new([0usize; 2]));
    let captured = Rc::clone(&replay_milestones);
    let observer =
        i2pa_authority_observer(&meter, &census).with_operation_boundary(move |name, completed| {
            if name == "epoch D replay begins" {
                assert!(!completed);
                captured.borrow_mut()[0] += 1;
            } else if name == "D native replay comparison" && completed {
                captured.borrow_mut()[1] += 1;
            }
        });
    let inputs = derive_frozen_source_inputs_observed(
        &module,
        &PrivateI2paSourceModeV1::Fixture(BTreeMap::new()),
        &observer,
    )
    .unwrap();
    independently_validate_frozen_source_inputs_observed(&module, &inputs, &observer).unwrap();
    let frozen = derive_private_prospective_topology_observed(
        &module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
        &inputs.meets,
        &observer,
    )
    .unwrap();
    assert_eq!(*replay_milestones.borrow(), [1, 1]);
    let core = frozen.core();
    assert_eq!(
        authoritative_frozen_predecessor_record_census(core).unwrap(),
        20
    );
    assert_eq!(frozen_d_semantic_record_census_core(core).unwrap(), 20);
    let entries = &frozen.native.adjuncts().derived_indexes.entries;
    assert_eq!(entries.len(), 4);
    assert!(entries.iter().all(|entry| entry.kind == 10));
    // Existing P units: semantic core, four index entries, and the adjunct,
    // index and readiness aggregates. No embedded identities/buffers added.
    let one_native = 20 + entries.len() + 3;
    let checkpoint = authoritative_predecessor_stage_census(source_records, core).unwrap();
    assert_eq!(checkpoint, 67);
    assert!(checkpoint <= reservation);
    meter.borrow_mut().observe_peak(checkpoint).unwrap();
    drop(inputs);
    validate_frozen_candidate_source_observed(&module, &frozen, None, &observer).unwrap();
    assert_eq!(*replay_milestones.borrow(), [2, 2]);
    assert!(observer.failure().is_none());
    assert!(census.borrow().matches(meter.borrow().snapshot()));
    // Reaches the complete uninstrumented private transaction as well. This
    // does not claim public-source applicability or measure allocator bytes.
    let prepared =
        prepare_and_commit_fixture_for_test(MonoCatModule::new(MonoCatGraph::new()), &[]).unwrap();
    assert_eq!(prepared.owners, 0);
    assert!(prepared.source_restored_without_v4);
    println!(
        "EI31_REPLAY source={source_records} native={one_native} initial_completed=1 revalidation_completed=1 checkpoint={checkpoint} historical_reservation={reservation} source_restored_without_v4=true"
    );
}

#[cfg(test)]
#[test]
#[ignore = "manual admission-boundary measurement for the R1 source-review record"]
fn i2pa_measure_full_transaction_admission_boundary() {
    use super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};
    fn accepts(count: usize, cyclic: bool) -> bool {
        let (module, ordinals) = if cyclic {
            cyclic_direct_fixture(count)
        } else {
            acyclic_direct_chain_fixture(count)
        };
        let source = semantically_typed_fixture(module);
        match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Prepared(prepared) => {
                let candidate = commit_private_candidate(prepared);
                println!(
                    "ADMISSION cyclic={cyclic} count={count} accepted counters={:?}",
                    candidate.validation.readiness.counters
                );
                true
            }
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                println!(
                    "ADMISSION cyclic={cyclic} count={count} rejected stage={:?} error={:?}",
                    failure.stage, failure.error
                );
                assert!(matches!(
                    failure.error,
                    I2paErrorV1::ResourceLimitExceeded { .. }
                ));
                false
            }
        }
    }
    for cyclic in [false, true] {
        let mut low = 2;
        let mut high = 128;
        assert!(accepts(low, cyclic));
        while high - low > 1 {
            let middle = low + (high - low) / 2;
            if accepts(middle, cyclic) {
                low = middle;
            } else {
                high = middle;
            }
        }
        println!("ADMISSION_BOUNDARY cyclic={cyclic} accepted={low} rejected={high}");
    }
}

/// EI40's adversarial chain and SCC sizes. Card 0235 (Claude G's G151-05):
/// one definition for the 512 KiB stack-safety rows and their exact-limit
/// control.
#[cfg(test)]
const ADVERSARIAL_CHAIN_MEMBERS: usize = 22;
#[cfg(test)]
const ADVERSARIAL_SCC_MEMBERS: usize = 21;

#[cfg(test)]
#[test]
fn i2pa_construction_reconstruction_late_failure_and_drop_are_stack_safe() {
    use super::tests::{
        DirectFixtureKind, acyclic_direct_chain_fixture, cyclic_direct_fixture, direct_fixture,
    };

    fn prepare_commit_and_drop(
        module: MonoCatModule,
        ordinals: &[(DefId, u32)],
        expected_direct: usize,
        expected_sccs: usize,
        expected_largest_scc: usize,
    ) {
        let source = semantically_typed_fixture(module);
        let prepared = match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            I2paLimitsV1::default(),
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                panic!("stack-safe preparation failed: {:?}", failure.error)
            }
        };
        let candidate = commit_private_candidate(prepared);
        assert_eq!(
            candidate.behavior_witness.direct_relations.len(),
            expected_direct
        );
        assert_eq!(candidate.behavior_witness.scc_records.len(), expected_sccs);
        assert_eq!(
            candidate
                .behavior_witness
                .scc_records
                .iter()
                .map(|record| record.members.len())
                .max()
                .unwrap_or(0),
            expected_largest_scc
        );
        drop(candidate);
    }

    fn prepare_late_failure(
        module: MonoCatModule,
        ordinals: &[(DefId, u32)],
        stage: I2paFailureStageV1,
    ) {
        let source = semantically_typed_fixture(module);
        match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            I2paLimitsV1::default(),
            Some(stage),
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Rejected(failure)
                if failure.stage == stage
                    && failure.source.module().callable_topology.is_none()
                    && failure.blocked.is_none() => {}
            _ => panic!("late failure did not return the exact unpublished source"),
        }
    }

    std::thread::Builder::new()
        .name("i2-p-a-stack-safety".into())
        .stack_size(512 * 1024)
        .spawn(|| {
            {
                let empty = MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new());
                prepare_commit_and_drop(empty, &[], 0, 0, 0);
            }
            // EI40's controlled handoff measured 22/23 chain and 21/22 SCC
            // brackets. Historical brackets remain evidence for their own source,
            // not permanent required failures. Card 0234: the one-over bracket
            // was already stale under the pinned pre-32X limits (chain-23 is
            // admitted) and its panic stopped the SCC rows below; the boundary is
            // now the exact-limit control
            // `i2pa_construction_canonical_output_exact_limit_boundaries`.
            // Larger tiers also hit frozen predecessor limits. The separate
            // frozen 16,384-vertex SCC primitive test does not imply admission
            // of a full source/requirements/witness transaction at that size.
            {
                let (acyclic, ordinals) = acyclic_direct_chain_fixture(ADVERSARIAL_CHAIN_MEMBERS);
                prepare_commit_and_drop(
                    acyclic.clone(),
                    &ordinals,
                    ADVERSARIAL_CHAIN_MEMBERS - 1,
                    ADVERSARIAL_CHAIN_MEMBERS,
                    1,
                );
                prepare_late_failure(
                    acyclic.clone(),
                    &ordinals,
                    I2paFailureStageV1::IndependentReconstruction,
                );
                prepare_late_failure(
                    acyclic,
                    &ordinals,
                    I2paFailureStageV1::PrivateCandidateCommitPreparation,
                );
            }
            {
                let (cyclic, ordinals) = cyclic_direct_fixture(ADVERSARIAL_SCC_MEMBERS);
                prepare_commit_and_drop(
                    cyclic.clone(),
                    &ordinals,
                    ADVERSARIAL_SCC_MEMBERS,
                    1,
                    ADVERSARIAL_SCC_MEMBERS,
                );
                prepare_late_failure(
                    cyclic.clone(),
                    &ordinals,
                    I2paFailureStageV1::PrivateCandidateCommitPreparation,
                );
                prepare_late_failure(
                    cyclic,
                    &ordinals,
                    I2paFailureStageV1::IndependentReconstruction,
                );
            }

            let (late, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
            prepare_commit_and_drop(late, &ordinals, 1, 2, 1);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn i2pa_construction_canonical_output_exact_limit_boundaries() {
    // Card 0234: replaces EI40's size-based one-over bracket, which had stopped
    // the stack-safety rows. The boundary is derived, not pinned: each fixture's
    // canonical output total is read from its admitted readiness counters, then
    // the same fixture must be admitted at exactly that limit and refused with
    // the named resource one byte below it.
    use super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};

    fn run(
        module: MonoCatModule,
        ordinals: &[(DefId, u32)],
        limits: I2paLimitsV1,
    ) -> PrivateI2paPrepareResultV1 {
        PrivateI2paConstructionSessionV1::fixture(
            semantically_typed_fixture(module),
            ordinals.iter().copied().collect(),
            limits,
            None,
        )
        .prepare()
    }

    // Card 0235 (Claude G's G151-05): on the same 512 KiB worker and at the
    // same sizes as the stack-safety rows it guards, so the refusal path is
    // exercised on the small stack as well.
    std::thread::Builder::new()
        .name("i2-p-a-exact-limit".into())
        .stack_size(512 * 1024)
        .spawn(|| {
            for (label, (module, ordinals)) in [
                (
                    format!("chain-{ADVERSARIAL_CHAIN_MEMBERS}"),
                    acyclic_direct_chain_fixture(ADVERSARIAL_CHAIN_MEMBERS),
                ),
                (
                    format!("cyclic-{ADVERSARIAL_SCC_MEMBERS}"),
                    cyclic_direct_fixture(ADVERSARIAL_SCC_MEMBERS),
                ),
            ] {
                let PrivateI2paPrepareResultV1::Prepared(measured) =
                    run(module.clone(), &ordinals, I2paLimitsV1::default())
                else {
                    panic!("{label}: must be admitted under the default limits");
                };
                let total = measured.adjuncts.readiness.counters.canonical_output_bytes;
                drop(measured);
                assert!(total > 0, "{label}");
                let exact = I2paLimitsV1 {
                    canonical_output_bytes: total,
                    ..I2paLimitsV1::default()
                };
                assert!(
                    matches!(
                        run(module.clone(), &ordinals, exact),
                        PrivateI2paPrepareResultV1::Prepared(_)
                    ),
                    "{label}: the exact limit {total} must admit"
                );
                let short = I2paLimitsV1 {
                    canonical_output_bytes: total - 1,
                    ..I2paLimitsV1::default()
                };
                let PrivateI2paPrepareResultV1::Rejected(failure) = run(module, &ordinals, short) else {
                    panic!("{label}: one byte under the measured canonical output ({total}) was admitted");
                };
                assert_eq!(
                    failure.error,
                    I2paErrorV1::ResourceLimitExceeded {
                        resource: "I2-P-A canonical output bytes",
                        limit: total - 1,
                    },
                    "{label}: stage {:?}",
                    failure.stage
                );
                assert!(
                    failure.source.module().callable_topology.is_none(),
                    "{label}"
                );
                assert!(failure.blocked.is_none(), "{label}");
                println!(
                    "I2PA_CANONICAL_OUTPUT_EXACT_LIMIT fixture={label} total={total} denied_stage={:?}",
                    failure.stage
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
