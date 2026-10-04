#[path = "i3a_tests/c2_identity_control.rs"]
mod c2_identity_control;
use super::super::super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::static_reference_origin_fixture;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use cranelift_entity::EntityRef;

#[path = "i3b_input_tests.rs"]
mod input_tests;
#[path = "ei84_source_binding_tests.rs"]
mod source_binding_tests;
#[path = "ei80_i3a_transport_root_tests.rs"]
mod transport_root_tests;

pub(super) fn commit(
    session: PrivateI2paConstructionSessionV1,
) -> PrivateCallableMaterializedV5CandidateV1 {
    match session.prepare() {
        PrivateI2paPrepareResultV1::Prepared(p) => commit_private_candidate(p),
        PrivateI2paPrepareResultV1::Rejected(f) => {
            panic!("real P denied: {:?} {:?}", f.stage, f.error)
        }
    }
}
pub(super) fn fixture(
    module: MonoCatModule,
    ordinals: Vec<(DefId, u32)>,
) -> PrivateCallableMaterializedV5CandidateV1 {
    commit(PrivateI2paConstructionSessionV1::fixture(
        super::super::dimension_acquisition::typed_preserving_original(module),
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    ))
}
pub(super) fn textual(name: &str) -> PrivateCallableMaterializedV5CandidateV1 {
    commit(PrivateI2paConstructionSessionV1::entry(
        super::super::source_eligibility::typed_positive_for_i3a(name),
    ))
}
pub(super) fn stack512(work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn i3a_retained_root_debits_hash_inputs_and_scalar_checks_not_domain_comparisons() {
    use entry::RootChecks;
    use std::cell::Cell;

    fn check(
        bytes: &[u8],
        domain: &[u8],
        expected_domain: &[u8],
        checks: RootChecks,
        scalar_checks: u64,
        validate: impl Fn() -> std::result::Result<(), I1Error>,
    ) {
        // Expected categories come from the selected operation account, not a
        // measured successful adapter run. Pin each delegate's schema domain;
        // the complete retained bytes include their own domain prefix as well.
        assert_eq!(domain, expected_domain);
        let reads = (expected_domain.len() + bytes.len()) as u64;
        let mut limits = Limits::default();
        limits.work[1] = [reads, 0, 0, 1, scalar_checks, 0, 0];
        limits.combined = reads + scalar_checks + 3; // root visit + meter setup's two
        let scope = Scope::new(limits).unwrap().independent();
        let called = Cell::new(false);
        entry::root(&scope, bytes, domain, checks, || {
            called.set(true);
            validate()
        })
        .unwrap();
        assert!(called.get());
        let expected = Accounting {
            work: [[0, 0, 0, 1, 0, 0, 1], [reads, 0, 0, 1, scalar_checks, 0, 0]],
            combined: reads + scalar_checks + 3,
            live: METER_PAYLOAD,
            peak: METER_PAYLOAD,
        };
        assert_eq!(scope.snapshot(), expected);

        for (resource, amount) in [(READ, reads), (LOOKUP, scalar_checks)] {
            let mut denied = limits;
            denied.work[1][resource] = amount - 1;
            let scope = Scope::new(denied).unwrap().independent();
            called.set(false);
            let error = entry::root(&scope, bytes, domain, checks, || {
                called.set(true);
                validate()
            })
            .unwrap_err();
            assert_eq!(
                error,
                Error::Limit {
                    lane: Lane::I,
                    resource,
                    prior: 0,
                    amount,
                    limit: amount - 1,
                }
            );
            assert!(
                !called.get(),
                "validator must not run after a denied precharge"
            );
            let retained_reads = if resource == LOOKUP { reads } else { 0 };
            assert_eq!(
                scope.snapshot(),
                Accounting {
                    work: [[0, 0, 0, 1, 0, 0, 1], [retained_reads, 0, 0, 1, 0, 0, 0]],
                    combined: retained_reads + 3,
                    live: METER_PAYLOAD,
                    peak: METER_PAYLOAD,
                }
            );
        }
    }

    stack512(|| {
        for c in [
            fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
            textual("textual_source_scalar"),
        ] {
            let before = Custody::take(&c);
            let mode = c.callable_source.core.identity.mode();
            let root = &c.callable_source.core.identity;
            let expected_domain: &[u8] = match mode {
                EntryDerivationModeV1::Baseline => b"LOOM\0CALLABLE_TOPOLOGY_ASSEMBLY_CORE\0V1",
                EntryDerivationModeV1::EntryV1 => {
                    b"LOOM\0CALLABLE_TOPOLOGY_ASSEMBLY_CORE\0V1\0ENTRY_V1"
                }
            };
            check(
                root.canonical_bytes(),
                AssemblyCoreRootV1::domain(mode),
                expected_domain,
                RootChecks::ModeAndDigest,
                2,
                || root.validate_for_observed(mode, &AuthorityObservationV1::disabled()),
            );
            let exact = &c.exact_witness.identity;
            let expected_domain: &[u8] = match mode {
                EntryDerivationModeV1::Baseline => {
                    b"LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1"
                }
                EntryDerivationModeV1::EntryV1 => {
                    b"LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1\0ENTRY_V1"
                }
            };
            check(
                exact.canonical_bytes(),
                ExactSourceWitnessRootV1::domain(mode),
                expected_domain,
                RootChecks::ModeAndDigest,
                2,
                || exact.validate_for(mode),
            );
            let behavior = &c.behavior_witness.identity;
            check(
                behavior.canonical_bytes(),
                StableCallableBehaviorTopologyWitnessIdentityV1::DOMAIN,
                b"LOOM\0CALLABLE_BEHAVIOR_TOPOLOGY_WITNESS\0V1",
                RootChecks::Digest,
                1,
                || behavior.validate(),
            );

            // Keep the actual delegate's mismatch order and the I3 error map.
            // This clone is test evidence, never a new candidate entrance.
            let mut corrupt = root.clone();
            corrupt.corrupt_first_byte_for_test();
            let other = match mode {
                EntryDerivationModeV1::Baseline => EntryDerivationModeV1::EntryV1,
                EntryDerivationModeV1::EntryV1 => EntryDerivationModeV1::Baseline,
            };
            for expected_mode in [mode, other] {
                let called = Cell::new(false);
                let scope = Scope::new(Limits::default()).unwrap().independent();
                let result = entry::root(
                    &scope,
                    corrupt.canonical_bytes(),
                    AssemblyCoreRootV1::domain(expected_mode),
                    RootChecks::ModeAndDigest,
                    || {
                        called.set(true);
                        let result = corrupt.validate_for_observed(
                            expected_mode,
                            &AuthorityObservationV1::disabled(),
                        );
                        assert_eq!(
                            result,
                            Err(if expected_mode == mode {
                                I1Error::CorruptStoredIdentity
                            } else {
                                I1Error::EntryDerivationModeMismatch
                            })
                        );
                        result
                    },
                );
                assert!(called.get());
                assert_eq!(
                    result,
                    Err(Error::Malformed("retained root domain/digest/mode"))
                );
            }
            before.check(&c);
        }
    });
}

// Snapshots are test evidence only. No snapshot can be turned into a candidate.
pub(super) struct Custody {
    source: SemanticallyTypedMonoCatProgram,
    core: PrivateCallableTopologyV5AssemblyCore,
    profile: CallableTopologyEligibilityProfileV1,
    eligible: EligibleTopologyRootV1,
    exact: (EligibleTopologyRootV1, ExactSourceWitnessRootV1),
    owners: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    occurrences: Box<[BehaviorCallOccurrenceV1]>,
    direct: Box<[BehaviorDirectRelationV1]>,
    candidates: Box<[BehaviorCandidateRelationV1]>,
    open: Box<[BehaviorOpenDependencyV1]>,
    iterations: Box<[BehaviorIterationV1]>,
    graph: StableLanguageCallGraphIdentityV5,
    scc: Box<[BehaviorSccRecordProjectionV1]>,
    condensation: CondensationAuthorityV5,
    scc_authority: StableCallableSccAuthorityIdentityV5,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    binding: (
        ExactSourceWitnessRootV1,
        StableCallableBehaviorTopologyWitnessIdentityV1,
        SourceBehaviorBindingRootV1,
    ),
    d: PrivateCallableTopologyV5ValidationAdjunctsV1,
    d_witness: CallableTopologyReconstructionWitnessV1,
    d_work: usize,
    v4: V4CorrespondenceRootV1,
    v4_work: usize,
    indexes: Box<[I2paDerivedIndexEntryV1]>,
    index_id: StablePrivateI2paDerivedIndexesIdentityV1,
    readiness: I2paReadinessCountersV1,
    readiness_id: StablePrivateI2paReadinessIdentityV1,
    reconstruction: (
        EligibleTopologyRootV1,
        ExactSourceWitnessRootV1,
        StableCallableBehaviorTopologyWitnessIdentityV1,
        SourceBehaviorBindingRootV1,
        StablePrivateI2paDerivedIndexesIdentityV1,
        ReconstructionWitnessRootV1,
        V4CorrespondenceRootV1,
        PrivateI2paReconstructionRootV1,
    ),
    pointers: Vec<usize>,
}
fn pointers(c: &PrivateCallableMaterializedV5CandidateV1) -> Vec<usize> {
    vec![
        c.callable_source.identity.canonical_bytes().as_ptr() as usize,
        c.exact_witness.identity.canonical_bytes().as_ptr() as usize,
        c.behavior_witness.owners.as_ptr() as usize,
        c.behavior_witness.occurrences.as_ptr() as usize,
        c.source_behavior_binding
            .identity
            .canonical_bytes()
            .as_ptr() as usize,
        c.validation
            .frozen_adjuncts
            .derived_indexes
            .entries
            .as_ptr() as usize,
        c.validation.derived_indexes.entries.as_ptr() as usize,
        c.validation
            .reconstruction
            .identity
            .canonical_bytes()
            .as_ptr() as usize,
    ]
}
impl Custody {
    pub(super) fn take(c: &PrivateCallableMaterializedV5CandidateV1) -> Self {
        let w = &c.behavior_witness;
        let v = &c.validation;
        let r = &v.reconstruction;
        Self {
            source: c.source.clone(),
            core: c.callable_source.core.clone(),
            profile: c.callable_source.eligibility_profile.clone(),
            eligible: c.callable_source.identity.clone(),
            exact: (
                c.exact_witness.source_identity.clone(),
                c.exact_witness.identity.clone(),
            ),
            owners: w.owners.clone(),
            occurrences: w.occurrences.clone(),
            direct: w.direct_relations.clone(),
            candidates: w.candidate_relations.clone(),
            open: w.open_dependencies.clone(),
            iterations: w.iterations.clone(),
            graph: w.graph.clone(),
            scc: w.scc_records.clone(),
            condensation: w.condensation.clone(),
            scc_authority: w.scc_authority.clone(),
            behavior: w.identity.clone(),
            binding: (
                c.source_behavior_binding.exact_source.clone(),
                c.source_behavior_binding.behavior.clone(),
                c.source_behavior_binding.identity.clone(),
            ),
            d: v.frozen_adjuncts.clone(),
            d_witness: v.frozen_reconstruction.witness.clone(),
            d_work: v.frozen_reconstruction.work,
            v4: v.frozen_v4_correspondence.identity.clone(),
            v4_work: v.frozen_v4_correspondence.comparison_work,
            indexes: v.derived_indexes.entries.clone(),
            index_id: v.derived_indexes.identity.clone(),
            readiness: v.readiness.counters,
            readiness_id: v.readiness.identity.clone(),
            reconstruction: (
                r.source.clone(),
                r.exact.clone(),
                r.behavior.clone(),
                r.binding.clone(),
                r.indexes.clone(),
                r.frozen_reconstruction.clone(),
                r.frozen_v4.clone(),
                r.identity.clone(),
            ),
            pointers: pointers(c),
        }
    }
    pub(super) fn check(&self, c: &PrivateCallableMaterializedV5CandidateV1) {
        assert!(semantic_authority_preserved_for_test(
            &self.source,
            &c.source
        ));
        assert_eq!(self.core, c.callable_source.core);
        assert_eq!(self.profile, c.callable_source.eligibility_profile);
        assert_eq!(self.eligible, c.callable_source.identity);
        assert_eq!(
            (&self.exact.0, &self.exact.1),
            (&c.exact_witness.source_identity, &c.exact_witness.identity)
        );
        let w = &c.behavior_witness;
        assert_eq!(self.owners, w.owners);
        assert_eq!(self.occurrences, w.occurrences);
        assert_eq!(self.direct, w.direct_relations);
        assert_eq!(self.candidates, w.candidate_relations);
        assert_eq!(self.open, w.open_dependencies);
        assert_eq!(self.iterations, w.iterations);
        assert_eq!(self.graph, w.graph);
        assert_eq!(self.scc, w.scc_records);
        assert_eq!(self.condensation, w.condensation);
        assert_eq!(self.scc_authority, w.scc_authority);
        assert_eq!(self.behavior, w.identity);
        assert_eq!(
            (&self.binding.0, &self.binding.1, &self.binding.2),
            (
                &c.source_behavior_binding.exact_source,
                &c.source_behavior_binding.behavior,
                &c.source_behavior_binding.identity
            )
        );
        let v = &c.validation;
        assert_eq!(self.d, v.frozen_adjuncts);
        assert_eq!(self.d_witness, v.frozen_reconstruction.witness);
        assert_eq!(self.d_work, v.frozen_reconstruction.work);
        assert_eq!(self.v4, v.frozen_v4_correspondence.identity);
        assert_eq!(self.v4_work, v.frozen_v4_correspondence.comparison_work);
        assert_eq!(self.indexes, v.derived_indexes.entries);
        assert_eq!(self.index_id, v.derived_indexes.identity);
        assert_eq!(self.readiness, v.readiness.counters);
        assert_eq!(self.readiness_id, v.readiness.identity);
        let r = &v.reconstruction;
        assert_eq!(
            (
                &self.reconstruction.0,
                &self.reconstruction.1,
                &self.reconstruction.2,
                &self.reconstruction.3,
                &self.reconstruction.4,
                &self.reconstruction.5,
                &self.reconstruction.6,
                &self.reconstruction.7
            ),
            (
                &r.source,
                &r.exact,
                &r.behavior,
                &r.binding,
                &r.indexes,
                &r.frozen_reconstruction,
                &r.frozen_v4,
                &r.identity
            )
        );
        assert_eq!(self.pointers, pointers(c));
    }
}
fn success(c: PrivateCallableMaterializedV5CandidateV1, label: &str) {
    let before = Custody::take(&c);
    let p = prepare_private_i3a_v3(c, Limits::default()).unwrap_or_else(|f| {
        panic!(
            "{label}: I3 denied {:?} {:?}, {:?}",
            f.stage, f.error, f.accounting
        )
    });
    before.check(&p.candidate);
    assert_eq!(
        p.operational.owner_members.len(),
        p.candidate.behavior_witness.owners.len()
    );
    println!(
        "I3A_REAL {label} owners={} records={} accounting={:?} limits={:?}",
        p.operational.owner_members.len(),
        p.operational.records.len(),
        p.accounting,
        Limits::default()
    );
    drop(p);
}
#[test]
fn i3a_real_scalar_compose_and_forward_owning_connection() {
    stack512(|| {
        println!(
            "I3A_SHALLOW_SIZES usize={} meter_payload={} owned_u8={} local={} identity={} view_occurrence={} view_relation={} view_open={} view_iteration={}",
            std::mem::size_of::<usize>(),
            METER_PAYLOAD,
            std::mem::size_of::<Owned<u8>>(),
            std::mem::size_of::<records::Local>(),
            std::mem::size_of::<records::Identity>(),
            std::mem::size_of::<view::Occurrence>(),
            std::mem::size_of::<view::Relation>(),
            std::mem::size_of::<view::Open>(),
            std::mem::size_of::<view::Iteration>()
        );
        for name in ["textual_source_scalar", "compose_order", "forward_call"] {
            success(textual(name), name);
        }
    });
}
#[test]
fn i3a_real_finite_cycles_empty_and_original_v4_preservation() {
    stack512(|| {
        success(
            fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
            "empty",
        );
        for (label, (module, ordinals)) in [
            ("chain2", acyclic_direct_chain_fixture(2)),
            ("cycle2", cyclic_direct_fixture(2)),
            ("cycle4", cyclic_direct_fixture(4)),
        ] {
            success(fixture(module, ordinals), label);
        }
        let (mut module, ordinals) = cyclic_direct_fixture(4);
        for (owner, definition) in module.definitions.iter() {
            if let MonoCatNode::CatApplyStatic { callee, .. } =
                &mut module.graph.nodes[definition.root]
            {
                *callee = DefId::new(owner.index() ^ 1);
            }
        }
        // As in the selected fixture, remove stale V4 before semantic preparation.
        module.callable_topology = None;
        success(fixture(module, ordinals), "two-two-cycles");
        let (mut module, owner, helper) = static_reference_origin_fixture();
        module.callable_topology = cyclic_direct_fixture(4).0.callable_topology.take();
        success(
            fixture(module, vec![(helper, 1), (owner, 2)]),
            "static-origin-distinct-V4",
        );
    });
}
#[test]
fn i3a_real_late_failure_returns_every_candidate_field_on_small_stack() {
    stack512(|| {
        for rejected in [
            Stage::Entry,
            Stage::LocalRecords,
            Stage::Aggregate,
            Stage::IndependentCheck,
        ] {
            let (module, ordinals) = cyclic_direct_fixture(2);
            let c = fixture(module, ordinals);
            let before = Custody::take(&c);
            let mut local_events = 0;
            let failure = prepare(c, Limits::default(), |at| {
                if at == Stage::LocalRecords {
                    local_events += 1;
                }
                if at == rejected && (at != Stage::LocalRecords || local_events == 2) {
                    Err(Error::Malformed("test late rejection"))
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
            assert_eq!(failure.stage, rejected);
            before.check(&failure.candidate);
            assert_eq!(failure.accounting.live, 0);
            if rejected != Stage::Entry {
                assert!(failure.accounting.work[0][WRITE] > 0);
            }
            success(failure.candidate, "returned-candidate-new-invocation");
        }
    });
}

#[test]
fn i3a_internal_tampering_hits_fresh_checks_not_a_raw_candidate_entrance() {
    stack512(|| {
        for mutation in 0..6 {
            let (module, ordinals) = acyclic_direct_chain_fixture(2);
            let mut c = fixture(module, ordinals);
            let (stage, label) = match mutation {
                0 => {
                    c.validation.frozen_reconstruction.work += 1;
                    (Stage::Entry, "D outer work versus bound witness work")
                }
                1 => {
                    c.validation.frozen_adjuncts.derived_indexes.entries[0].values[0][0] ^= 1;
                    (Stage::Entry, "D index root")
                }
                2 => {
                    c.validation.readiness.counters.source_records =
                        I2paLimitsV1::default().source_records + 1;
                    (Stage::Entry, "historical readiness default range")
                }
                3 => {
                    c.validation.derived_indexes.entries[0].values[0][0] ^= 1;
                    (Stage::IndependentCheck, "P index value")
                }
                4 => {
                    c.behavior_witness.occurrences[0].kind =
                        CallableLanguageCallSiteKindV5::TailCallToDefinition;
                    (Stage::IndependentCheck, "occurrence kind")
                }
                5 => {
                    let other = fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]);
                    c.source_behavior_binding.exact_source = other.exact_witness.identity;
                    (Stage::Entry, "binding exact")
                }
                _ => unreachable!(),
            };
            let evidence = Custody::take(&c);
            let f = prepare_private_i3a_v3(c, Limits::default()).unwrap_err();
            assert_eq!(f.stage, stage, "mutation {mutation}");
            assert_eq!(f.error, Error::Malformed(label), "mutation {mutation}");
            evidence.check(&f.candidate);
            assert_eq!(f.accounting.live, 0);
        }
    });
}

#[test]
fn i3a_real_capture_source_difference_preserves_only_operational_authority() {
    stack512(|| {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
        let (one, owner) = curry_fixture(false, 1);
        let one = fixture(one, vec![(owner, 1)]);
        let (two, owner) = curry_fixture(false, 2);
        let two = fixture(two, vec![(owner, 1)]);
        assert_ne!(one.callable_source.identity, two.callable_source.identity);
        assert_ne!(one.exact_witness.identity, two.exact_witness.identity);
        assert_ne!(
            one.source_behavior_binding.identity,
            two.source_behavior_binding.identity
        );
        assert!(behavior_witness_equal(
            &one.behavior_witness,
            &two.behavior_witness
        ));
        let one = prepare_private_i3a_v3(one, Limits::default()).unwrap();
        let two = prepare_private_i3a_v3(two, Limits::default()).unwrap();
        assert_ne!(&*one.source_binding.bytes, &*two.source_binding.bytes);
        assert_ne!(&*one.envelope.bytes, &*two.envelope.bytes);
        assert_eq!(
            &*one.operational.authority.bytes,
            &*two.operational.authority.bytes
        );
        assert_eq!(one.operational.records.len(), two.operational.records.len());
        for (one, two) in one
            .operational
            .records
            .iter()
            .zip(two.operational.records.iter())
        {
            assert_eq!(&*one.slice.bytes, &*two.slice.bytes);
            assert_eq!(&*one.record.bytes, &*two.record.bytes);
        }
    });
}

#[test]
fn i3a_real_independent_only_exhaustion_returns_intact_candidate() {
    stack512(|| {
        let c = textual("textual_source_scalar");
        let prepared = prepare_private_i3a_v3(c, Limits::default()).unwrap();
        let measured = prepared.accounting;
        let c = prepared.candidate;
        let before = Custody::take(&c);
        let mut limits = Limits::default();
        limits.work[1][COMPARE] = measured.work[1][COMPARE] - 1;
        let f = prepare_private_i3a_v3(c, limits).unwrap_err();
        assert_eq!(f.stage, Stage::IndependentCheck);
        assert!(matches!(
            f.error,
            Error::Limit {
                lane: Lane::I,
                resource: COMPARE,
                ..
            }
        ));
        assert_eq!(f.accounting.work[0], measured.work[0]);
        assert!(f.accounting.work[1][WRITE] > 0);
        assert_eq!(f.accounting.live, 0);
        before.check(&f.candidate);
    });
}

#[test]
fn i3a_real_record_permutation_denial_returns_intact_candidate() {
    stack512(|| {
        let (module, ordinals) = acyclic_direct_chain_fixture(2);
        let c = fixture(module, ordinals);
        let before = Custody::take(&c);
        // Calibrate the reached prefix with the actual immutable candidate,
        // stopping after both local records exist but before the record sort.
        let prefix = {
            let s = Scope::new(Limits::default()).unwrap();
            entry::check(&s.independent(), &c).unwrap();
            let v = view::View::retained(&s, &c.behavior_witness).unwrap();
            let b = view::bind(&s, &v).unwrap();
            let g = graph::make_graph(&s, v.owners.len(), &b.pairs).unwrap();
            let p = graph::components_a(&s, &g).unwrap();
            assert_eq!(p.members.len(), 2);
            let mut seen = 0;
            let mut stage = Stage::LocalRecords;
            let result = records::build_with_checkpoint(
                &s,
                &v,
                &b,
                &p,
                c.behavior_witness.identity.canonical_bytes(),
                &mut stage,
                || {
                    seen += 1;
                    if seen == 2 {
                        Err(Error::Malformed("sort boundary probe"))
                    } else {
                        Ok(())
                    }
                },
            );
            assert!(matches!(
                result,
                Err(Error::Malformed("sort boundary probe"))
            ));
            assert_eq!(seen, 2);
            s.snapshot().work[0][GRAPH]
        };
        before.check(&c);
        let mut limits = Limits::default();
        // n=2: two merge installations, one pass swap, two inverse entries.
        // The following whole-record permutation requests three graph steps.
        limits.work[0][GRAPH] = prefix + 5;
        let f = prepare_private_i3a_v3(c, limits).unwrap_err();
        assert_eq!(f.stage, Stage::Aggregate);
        assert_eq!(
            f.error,
            Error::Limit {
                lane: Lane::A,
                resource: GRAPH,
                prior: prefix + 5,
                amount: 3,
                limit: prefix + 5
            }
        );
        assert_eq!(f.accounting.live, 0);
        before.check(&f.candidate);
        success(
            f.candidate,
            "record-permutation-denial-returned-predecessor",
        );
    });
}

// Same selected direct-chain/cycle recipe, without calling the old V4 builder
// before P. This is source-fixture ingress, never a fabricated P candidate.
fn large_source(n: usize, cycle: bool) -> (MonoCatModule, Vec<(DefId, u32)>) {
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    let mut graph = MonoCatGraph::new();
    let mut roots = Vec::with_capacity(n);
    for index in 0..n {
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = if cycle || index + 1 < n {
            let call = graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new((index + 1) % n),
                    args: argument,
                },
                SourceAnchor::Synthetic,
            );
            graph.set_application_argument_count(call, 1);
            call
        } else {
            argument
        };
        roots.push(root);
    }
    let mut module = MonoCatModule::new(graph);
    let mut ordinals = Vec::with_capacity(n);
    for (index, root) in roots.into_iter().enumerate() {
        let definition = module.definitions.push(MonoCatDefinition {
            name: format!(
                "{}-stress.member-{index}",
                if cycle { "cycle" } else { "chain" }
            ),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        ordinals.push((definition, u32::try_from(index + 1).unwrap()));
    }
    let object = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: object,
        codomain: object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    for (definition, _) in &ordinals {
        module.callable_signatures.by_definition[*definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[*definition] = Some(object);
    }
    for node in module.graph.nodes.keys() {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source: object,
            target: object,
        });
    }
    (module, ordinals)
}

#[test]
fn i3a_real_large_recipe_finite_controls() {
    stack512(|| {
        for cycle in [false, true] {
            let (module, ordinals) = large_source(2, cycle);
            let c = fixture(module, ordinals);
            let (module, ordinals) = if cycle {
                cyclic_direct_fixture(2)
            } else {
                acyclic_direct_chain_fixture(2)
            };
            let reference = fixture(module, ordinals);
            assert!(behavior_witness_equal(
                &c.behavior_witness,
                &reference.behavior_witness
            ));
            success(c, "large-recipe-finite-control");
        }
    });
}

// Pinned to the pre-LIMITS-DEFAULTS-32X I2-P-A limit struct; re-observed at
// the raised defaults when M-LR-CAPACITY resumes.
#[test]
#[ignore = "explicit large whole-route admission observation, not a helper substitute"]
fn i3a_real_16384_whole_route_admission_observation() {
    stack512(|| {
        let mut outcomes = Vec::new();
        for cycle in [false, true] {
            let (module, ordinals) = large_source(16_384, cycle);
            let source = super::super::dimension_acquisition::typed_preserving_original(module);
            let before = source.clone();
            let terminal = Rc::new(RefCell::new(None));
            let reservation = Rc::new(RefCell::new(
                super::super::dimension_acquisition::complete::Trace::default(),
            ));
            let mut session = PrivateI2paConstructionSessionV1::fixture(
                source,
                ordinals.into_iter().collect(),
                I2paLimitsV1::pre_32x_for_test(),
                None,
            );
            session.terminal = Some(terminal.clone());
            session.reservation_observation = Some(reservation.clone());
            let diagnostic = Rc::new(RefCell::new(
                super::super::capacity_diagnostic::PrepareDiagnosticV1::default(),
            ));
            session.diagnostic = Some(diagnostic.clone());
            match session.prepare() {
                PrivateI2paPrepareResultV1::Rejected(f) => {
                    println!(
                        "I3A_REAL_LARGE cycle={cycle} P_DENIED stage={:?} error={:?} terminal={:?}; I3 construction/check/drop NOT REACHED",
                        f.stage,
                        f.error,
                        terminal.borrow()
                    );
                    diagnostic
                        .borrow()
                        .report_large_route_denial(terminal.borrow().unwrap());
                    assert!(semantic_authority_preserved_for_test(&before, &f.source));
                    let counters = terminal.borrow().unwrap();
                    let trace = reservation.borrow();
                    outcomes.push((cycle, f.stage, f.error, counters, trace.clone()));
                    let expected = if cycle { 3_375_257 } else { 3_391_499 };
                    assert_eq!(trace.computed, Some(expected));
                    assert!(trace.checked);
                    assert_eq!(trace.authorizer_operand, Some(expected));
                    assert!(trace.protected_entered);
                    println!("EI49_REAL_LARGE cycle={cycle} trace={trace:?}");
                    println!(
                        "I3A_REAL_LARGE P_LIMITS={:?} I3_LIMITS_NOT_REACHED={:?}",
                        I2paLimitsV1::pre_32x_for_test(),
                        Limits::default()
                    );
                }
                PrivateI2paPrepareResultV1::Prepared(p) => {
                    drop(p);
                    panic!(
                        "large P admission improved: update this source-bound observation and execute the whole I3 lifecycle before claiming completion"
                    )
                }
            }
        }
        // Observe both unchanged subjects before checking their precise endpoint.
        // A changed endpoint is a failed regression, never acceptance of any error.
        for (cycle, stage, error, counters, trace) in outcomes {
            assert_eq!(stage, I2paFailureStageV1::FrozenSourceDerivation);
            assert_eq!(
                error,
                I2paErrorV1::ResourceLimitExceeded {
                    resource: "I2-P-A canonical output bytes",
                    limit: 134_217_728
                }
            );
            // Source-bound observational refusal pins, not an independent
            // capacity oracle. The first C3 chain observation differs from
            // the old pin plus the isolated C3 delta by another 4D visits
            // and 537 work units. That historical baseline drift remains
            // separate from the source-derived C3 delta. The cycle prediction
            // preserves its one-extra-node/two-extra-record relationship and
            // must be checked by this same native run, never assumed to pass.
            assert_eq!(
                counters,
                I2paReadinessCountersV1 {
                    source_records: if cycle { 759_544 } else { 759_536 },
                    source_canonical_bytes: 91_607_197,
                    owners: 0,
                    occurrences: 0,
                    concrete_relations: 0,
                    open_dependencies: 0,
                    iterations: 0,
                    path_components: 0,
                    scc_records: 0,
                    scc_references: 0,
                    derived_index_entries: 0,
                    canonical_output_bytes: 134_217_699,
                    canonical_ordering_work: 1_474_562,
                    reconstruction_work: if cycle { 69_558_882 } else { 69_588_954 },
                    aggregate_work: if cycle { 297_617_884 } else { 297_647_948 },
                    peak_live_authority_records: 0,
                }
            );
            assert!(!trace.frozen_inputs_derived);
            assert!(!trace.frozen_inputs_validated);
            assert!(!trace.prospective_derived);
            assert!(trace.derive_profile.is_none());
            assert!(trace.post_d_operand.is_none());
        }
    });
}
