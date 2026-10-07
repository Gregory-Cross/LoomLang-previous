//! Native P primitive taps and finite controls. No transaction attachment yet.
//! The original sizing test is intentionally unchanged until all window and
//! propagation hooks have their implementation/evidence review.

#[path = "i2p_neutral_direct_tests.rs"]
mod direct_tests;
#[path = "i2p_neutral_observer_tests.rs"]
mod observer_tests;

const DIRECT_CHARGE_SITE: u64 = 0x5521;
const DIRECT_AGGREGATE_SITE: u64 = 0x5522;
const DIRECT_PEAK_SITE: u64 = 0x5523;

use super::*;
pub(super) use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic as nd;
pub(super) use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::neutral_work_code as work_code;

const RESOURCES: [I2paMeteredResourceV1; 14] = [
    I2paMeteredResourceV1::SourceRecords,
    I2paMeteredResourceV1::SourceCanonicalBytes,
    I2paMeteredResourceV1::Owners,
    I2paMeteredResourceV1::Occurrences,
    I2paMeteredResourceV1::ConcreteRelations,
    I2paMeteredResourceV1::OpenDependencies,
    I2paMeteredResourceV1::Iterations,
    I2paMeteredResourceV1::PathComponents,
    I2paMeteredResourceV1::SccRecords,
    I2paMeteredResourceV1::SccReferences,
    I2paMeteredResourceV1::DerivedIndexEntries,
    I2paMeteredResourceV1::CanonicalOutputBytes,
    I2paMeteredResourceV1::CanonicalOrderingWork,
    I2paMeteredResourceV1::ReconstructionWork,
];

pub(super) fn kind(resource: I2paMeteredResourceV1) -> nd::Primitive {
    nd::Primitive::Category(match resource {
        I2paMeteredResourceV1::SourceRecords => 0,
        I2paMeteredResourceV1::SourceCanonicalBytes => 1,
        I2paMeteredResourceV1::Owners => 2,
        I2paMeteredResourceV1::Occurrences => 3,
        I2paMeteredResourceV1::ConcreteRelations => 4,
        I2paMeteredResourceV1::OpenDependencies => 5,
        I2paMeteredResourceV1::Iterations => 6,
        I2paMeteredResourceV1::PathComponents => 7,
        I2paMeteredResourceV1::SccRecords => 8,
        I2paMeteredResourceV1::SccReferences => 9,
        I2paMeteredResourceV1::DerivedIndexEntries => 10,
        I2paMeteredResourceV1::CanonicalOutputBytes => 11,
        I2paMeteredResourceV1::CanonicalOrderingWork => 12,
        I2paMeteredResourceV1::ReconstructionWork => 13,
    })
}

pub(super) fn vector(c: I2paReadinessCountersV1) -> [u64; 16] {
    // Windows x86_64 study: all native operands are usize, exactly representable.
    // A non-64-bit subject is not selected by this implementation profile.
    [
        c.source_records as u64,
        c.source_canonical_bytes as u64,
        c.owners as u64,
        c.occurrences as u64,
        c.concrete_relations as u64,
        c.open_dependencies as u64,
        c.iterations as u64,
        c.path_components as u64,
        c.scc_records as u64,
        c.scc_references as u64,
        c.derived_index_entries as u64,
        c.canonical_output_bytes as u64,
        c.canonical_ordering_work as u64,
        c.reconstruction_work as u64,
        c.aggregate_work as u64,
        c.peak_live_authority_records as u64,
    ]
}

pub(super) fn error_identity(error: &I2paErrorV1, amount: usize) -> nd::NativeFailure {
    let (code, label, limit) = match error {
        I2paErrorV1::ResourceLimitExceeded { resource, limit } => (1, *resource, *limit),
        I2paErrorV1::ResourceCounterOverflow(resource) => (2, *resource, 0),
        _ => (3, "unclassified", 0),
    };
    let resource = match label {
        "I2-P-A source records" => 1,
        "I2-P-A source canonical bytes" => 2,
        "I2-P-A owners" => 3,
        "I2-P-A occurrences" => 4,
        "I2-P-A concrete relations" => 5,
        "I2-P-A open dependencies" => 6,
        "I2-P-A Iterate records" => 7,
        "I2-P-A path components" => 8,
        "I2-P-A SCC records" => 9,
        "I2-P-A SCC references" => 10,
        "I2-P-A derived-index entries" => 11,
        "I2-P-A canonical output bytes" => 12,
        "I2-P-A canonical ordering work" => 13,
        "I2-P-A reconstruction work" => 14,
        "I2-P-A aggregate work" => 15,
        "I2-P-A peak live authority records" => 16,
        "I2-P-A frozen observation category" => 17,
        "I2-P-A frozen observation census" => 18,
        "I2-P-A frozen observation aggregate" => 19,
        "authority observation" => 20,
        _ => 0,
    };
    nd::NativeFailure {
        code,
        resource,
        limit: limit as u64,
        amount: amount as u64,
    }
}

pub(super) fn observation_error(
    error: AuthorityObservationFailureV1,
    amount: usize,
) -> nd::NativeFailure {
    error_identity(&i2pa_error_from_observation(error), amount)
}

pub(super) fn census_vector(c: I2paFrozenObservationCensusV1) -> [u64; 6] {
    [
        c.source_records as u64,
        c.source_canonical_bytes as u64,
        c.canonical_output_bytes as u64,
        c.canonical_ordering_work as u64,
        c.reconstruction_work as u64,
        c.aggregate_work as u64,
    ]
}

pub(super) fn tap(
    handle: &nd::Handle,
    kind: nd::Primitive,
    amount: usize,
    before: &[u64; 16],
    after: I2paReadinessCountersV1,
    result: &Result<(), I2paErrorV1>,
) {
    let error = result
        .as_ref()
        .err()
        .map(|error| error_identity(error, amount));
    if error.is_some_and(|error| error.resource == 0) {
        handle.invalidate(nd::Invalid::Shape);
    }
    let site = match kind {
        nd::Primitive::Category(_) => DIRECT_CHARGE_SITE,
        nd::Primitive::AggregateOnly => DIRECT_AGGREGATE_SITE,
        nd::Primitive::Peak => DIRECT_PEAK_SITE,
    };
    nd::ea_context::observe_primitive(
        handle,
        kind,
        amount as u64,
        before,
        &vector(after),
        error,
        site,
    );
}

fn limit(limits: &mut I2paLimitsV1, index: usize, amount: usize) {
    match index {
        0 => limits.source_records = amount,
        1 => limits.source_canonical_bytes = amount,
        2 => limits.owners = amount,
        3 => limits.occurrences = amount,
        4 => limits.concrete_relations = amount,
        5 => limits.open_dependencies = amount,
        6 => limits.iterations = amount,
        7 => limits.path_components = amount,
        8 => limits.scc_records = amount,
        9 => limits.scc_references = amount,
        10 => limits.derived_index_entries = amount,
        11 => limits.canonical_output_bytes = amount,
        12 => limits.canonical_ordering_work = amount,
        13 => limits.reconstruction_work = amount,
        _ => unreachable!(),
    }
}

fn traced(limits: I2paLimitsV1, initial: I2paReadinessCountersV1) -> (nd::Owner, I2paMeterV1) {
    let owner = nd::Owner::new().unwrap();
    let handle = owner.handle();
    handle.begin(1, &vector(initial));
    let mut meter = I2paMeterV1::new(limits);
    meter.counters = initial;
    handle.owner_event(2, 1); // The test owns the same real meter Drop boundary.
    meter.neutral = Some(handle);
    (owner, meter)
}

#[test]
fn nd16_native_all_fourteen_resources_exact_one_short_and_plain_match() {
    for (index, resource) in RESOURCES.into_iter().enumerate() {
        for allowance in [3, 2] {
            let mut limits = I2paLimitsV1::default();
            limit(&mut limits, index, allowance);
            let mut plain = I2paMeterV1::new(limits);
            let (owner, mut instrumented) = traced(limits, I2paReadinessCountersV1::default());
            let ordinary = plain.charge(resource, 3);
            let observed = instrumented.charge(resource, 3);
            assert_eq!(ordinary, observed);
            assert_eq!(plain.counters, instrumented.counters);
            let mut expected = [0; 16];
            if allowance == 3 {
                expected[index] = 3;
                expected[14] = 3;
            }
            assert_eq!(vector(instrumented.counters), expected);
            if allowance == 2 {
                assert!(matches!(
                    observed,
                    Err(I2paErrorV1::ResourceLimitExceeded { limit: 2, .. })
                ));
                let cells = owner.report().slab.unwrap();
                assert_eq!(cells[83], index as u64 + 1);
                assert_eq!(cells[84], 2);
                assert_eq!(cells[85], 3);
            }
            assert_eq!(owner.report().invalid, 0);
        }
    }
}

#[test]
fn nd16_native_aggregate_denial_and_overflow_keep_prior_prefix() {
    let mut limits = I2paLimitsV1::default();
    limits.aggregate_work = 3;
    let (owner, mut meter) = traced(limits, I2paReadinessCountersV1::default());
    meter
        .charge(I2paMeteredResourceV1::SourceCanonicalBytes, 2)
        .unwrap();
    assert!(matches!(
        meter.charge(I2paMeteredResourceV1::CanonicalOutputBytes, 2),
        Err(I2paErrorV1::ResourceLimitExceeded {
            resource: "I2-P-A aggregate work",
            limit: 3
        })
    ));
    assert_eq!(meter.counters.source_canonical_bytes, 2);
    assert_eq!(meter.counters.canonical_output_bytes, 0);
    assert_eq!(meter.counters.aggregate_work, 2);
    assert_eq!(owner.report().invalid, 0);
    assert_eq!(owner.report().slab.unwrap()[83], 15);

    limits.aggregate_work = usize::MAX;
    limits.source_records = usize::MAX;
    let initial = I2paReadinessCountersV1 {
        source_records: usize::MAX,
        aggregate_work: usize::MAX,
        ..Default::default()
    };
    let (owner, mut meter) = traced(limits, initial);
    assert!(matches!(
        meter.charge(I2paMeteredResourceV1::SourceRecords, 1),
        Err(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A source records"
        ))
    ));
    assert_eq!(meter.counters, initial);
    assert_eq!(owner.report().invalid, 0);
}

#[test]
fn nd16_native_attached_zero_at_maximum_never_adds_debit() {
    let mut limits = I2paLimitsV1::default();
    limits.source_records = usize::MAX;
    limits.aggregate_work = usize::MAX;
    let initial = I2paReadinessCountersV1 {
        source_records: usize::MAX,
        aggregate_work: usize::MAX,
        ..Default::default()
    };
    let (owner, mut meter) = traced(limits, initial);
    meter
        .charge(I2paMeteredResourceV1::SourceRecords, 0)
        .unwrap();
    meter.charge_aggregate_only(0).unwrap();
    assert_eq!(meter.counters, initial);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    assert_eq!(&report.slab.unwrap()[48..64], &[0; 16]);
    assert_eq!(report.compiler[0], 0);
}

#[test]
fn nd16_native_attached_aggregate_overflow_after_category_sum_is_atomic() {
    let mut limits = I2paLimitsV1::default();
    limits.source_records = usize::MAX;
    limits.aggregate_work = usize::MAX;
    let initial = I2paReadinessCountersV1 {
        source_records: 2,
        aggregate_work: usize::MAX,
        ..Default::default()
    };
    let (owner, mut meter) = traced(limits, initial);
    assert_eq!(
        meter.charge(I2paMeteredResourceV1::SourceRecords, 1),
        Err(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A aggregate work"
        ))
    );
    assert_eq!(meter.counters, initial);
    let report = owner.report();
    assert_eq!(report.invalid, 0);
    let cells = report.slab.unwrap();
    assert_eq!(cells[82], 2);
    assert_eq!(cells[83], 15);
    assert_eq!(cells[85], 1);
    assert_eq!(&cells[48..64], &[0; 16]);
    assert_eq!(report.compiler[0], 0);
}

#[test]
fn nd16_native_aggregate_only_and_peak_keep_separate_meanings() {
    let mut limits = I2paLimitsV1::default();
    limits.aggregate_work = 3;
    limits.peak_live_authority_records = 9;
    let (owner, mut meter) = traced(limits, Default::default());
    meter.charge_aggregate_only(3).unwrap();
    assert!(meter.charge_aggregate_only(1).is_err());
    meter.observe_peak(9).unwrap();
    meter.observe_peak(4).unwrap();
    assert!(meter.observe_peak(10).is_err());
    assert_eq!(meter.counters.aggregate_work, 3);
    assert_eq!(meter.counters.peak_live_authority_records, 9);
    assert_eq!(owner.report().invalid, 0);
}

#[test]
fn nd16_native_sink_invalidity_never_changes_authorization() {
    let (owner, mut meter) = traced(I2paLimitsV1::default(), Default::default());
    meter
        .neutral
        .as_ref()
        .unwrap()
        .invalidate(nd::Invalid::Capacity);
    meter
        .charge(I2paMeteredResourceV1::SourceRecords, 3)
        .unwrap();
    assert_eq!(meter.counters.source_records, 3);
    assert_eq!(meter.counters.aggregate_work, 3);
    assert_ne!(owner.report().invalid, 0);
    drop(owner);
    meter
        .charge(I2paMeteredResourceV1::SourceRecords, 2)
        .unwrap();
    assert_eq!(meter.counters.source_records, 5);
}

// Exhaustive outer classification; nested typed origin is carried independently.
pub(super) fn outer_error_code(error: &I2paErrorV1) -> u64 {
    match error {
        I2paErrorV1::AcquisitionCandidate(_) => 1,
        I2paErrorV1::B12CountMismatch { .. } => 2,
        I2paErrorV1::ReservationUniverseViolation { .. } => 3,
        I2paErrorV1::InjectedFailure(_) => 4,
        I2paErrorV1::BlockedSource => 5,
        I2paErrorV1::FrozenSourceFailure => 6,
        I2paErrorV1::SourceProgramMismatch => 7,
        I2paErrorV1::MissingRecord => 8,
        I2paErrorV1::ExtraRecord => 9,
        I2paErrorV1::ForeignRecord => 10,
        I2paErrorV1::DuplicateRecord => 11,
        I2paErrorV1::NonCanonicalOrder => 12,
        I2paErrorV1::InvalidDenseCandidateOrdinals => 13,
        I2paErrorV1::CallKindOrRelationMismatch => 14,
        I2paErrorV1::GraphMismatch => 15,
        I2paErrorV1::SccOrCondensationMismatch => 16,
        I2paErrorV1::BehaviorPurityViolation => 17,
        I2paErrorV1::ExactWitnessMismatch => 18,
        I2paErrorV1::BehaviorWitnessMismatch => 19,
        I2paErrorV1::SourceBehaviorBindingMismatch => 20,
        I2paErrorV1::DerivedIndexMismatch => 21,
        I2paErrorV1::ReconstructionMismatch => 22,
        I2paErrorV1::ReadinessMismatch => 23,
        I2paErrorV1::CanonicalLengthOverflow => 24,
        I2paErrorV1::ResourceCounterOverflow(_) => 25,
        I2paErrorV1::ResourceLimitExceeded { .. } => 26,
        I2paErrorV1::StableDigestCollision => 27,
        I2paErrorV1::PreparedCommitMismatch => 28,
        I2paErrorV1::CallableMaterialization(_) => 29,
        I2paErrorV1::SourceAuthority(_) => 30,
        I2paErrorV1::ProspectiveTopology(_) => 31,
        I2paErrorV1::B12CensusMismatch { .. } => 32,
        I2paErrorV1::B12WeightViolation { .. } => 33,
        I2paErrorV1::SourceRelationship(_) => 34,
    }
}
