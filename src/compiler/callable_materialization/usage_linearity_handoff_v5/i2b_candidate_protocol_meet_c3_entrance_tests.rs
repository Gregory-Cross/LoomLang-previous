//! R1 S3-E: exact V4 population deletion at every retained E1-E6 entrance.
//! These call the functions used by F directly, isolating later C entrances
//! from earlier A refusals. No raw test result issues authenticated F.
use super::super::i2b_candidate_origin::I2bOriginError;
use super::super::tests as fixtures;
use super::*;

#[derive(Clone, Copy)]
enum DeletedPopulation {
    Traversal,
    Indirect,
}

struct Sealed {
    module: MonoCatModule,
    shadow: ShadowCallableUsageAuthorityV1,
    traversal: PrivateCandidateOriginReplayV1,
    ordinary: PrivateOrdinaryOriginReplayV1,
    subjects: PrivateSubjectRequirementDerivationV1,
    meets: PrivateCandidateProtocolMeetDerivationV1,
    mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
}

fn seal(population: DeletedPopulation, mode: EntryDerivationModeV1) -> Sealed {
    let (module, owner) = match population {
        DeletedPopulation::Traversal => fixtures::occurrence_origin_fixture(0),
        DeletedPopulation::Indirect => {
            let (module, owner, _, _) = fixtures::ordinary_shared_candidate_declaration_fixture(0);
            (module, owner)
        }
    };
    let sources = fixtures::sources(&module, &[(owner, 1)]);
    let observer = AuthorityObservationV1::disabled();
    let rule = match mode {
        EntryDerivationModeV1::Baseline => InvocationCompatibilityRule::V1,
        EntryDerivationModeV1::EntryV1 => InvocationCompatibilityRule::V2,
    };
    let shadow = derive_shadow_with_order_selected_observed(
        &module,
        &sources,
        I1Limits::default(),
        TraversalOrder::Forward,
        mode,
        &observer,
    )
    .unwrap();
    let traversal =
        i2b_candidate_origin::derive_origin_replay_observed(&module, &shadow, &observer).unwrap();
    let ordinary =
        i2b_candidate_origin::derive_ordinary_origin_replay_observed(&module, &shadow, &observer)
            .unwrap();
    let subjects = i2b_subject_requirement::derive_subject_requirements_selected_observed(
        &module, &shadow, &traversal, &ordinary, mode, &observer,
    )
    .unwrap();
    let meets = derive_candidate_protocol_meets_selected_observed(
        &module, &shadow, &traversal, &ordinary, &subjects, mode, rule, &observer,
    )
    .unwrap();
    // Positive reverse controls pin the exact intact entrances before mutation.
    i2b_candidate_origin::independently_reconstruct_origin_replay_observed(
        &module, &shadow, &traversal, &observer,
    )
    .unwrap();
    i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay_observed(
        &module, &shadow, &ordinary, &observer,
    )
    .unwrap();
    independently_reconstruct_candidate_protocol_meets_selected_observed(
        &module, &shadow, &traversal, &ordinary, &subjects, &meets, mode, rule, &observer,
    )
    .unwrap();
    Sealed {
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        mode,
        rule,
    }
}

fn indirect_count(module: &MonoCatModule) -> usize {
    module
        .callable_topology
        .as_ref()
        .unwrap()
        .call_sites()
        .values()
        .filter(|call| matches!(call.edge, CallableEdge::Indirect { .. }))
        .count()
}

fn delete_one(sealed: &mut Sealed, population: DeletedPopulation) {
    let before_traversal = sealed
        .module
        .callable_topology
        .as_ref()
        .unwrap()
        .traversal_invocations()
        .len();
    let before_indirect = indirect_count(&sealed.module);
    let before_calls = sealed
        .module
        .callable_topology
        .as_ref()
        .unwrap()
        .call_sites()
        .len();
    let topology = sealed.module.callable_topology.as_mut().unwrap();
    match population {
        DeletedPopulation::Traversal => {
            assert!(before_traversal > 0);
            assert!(topology.remove_first_traversal_invocation_for_test());
            assert_eq!(topology.traversal_invocations().len(), before_traversal - 1);
            assert_eq!(topology.call_sites().len(), before_calls);
            assert_eq!(indirect_count(&sealed.module), before_indirect);
        }
        DeletedPopulation::Indirect => {
            assert!(before_indirect > 0);
            assert!(topology.remove_first_indirect_call_for_test());
            assert_eq!(topology.call_sites().len(), before_calls - 1);
            assert_eq!(topology.traversal_invocations().len(), before_traversal);
            assert_eq!(indirect_count(&sealed.module), before_indirect - 1);
        }
    }
}

fn c_native_unchanged(sealed: &Sealed) {
    let native = derive_with_order_selected_observed(
        &sealed.module,
        &sealed.shadow,
        &sealed.traversal,
        &sealed.ordinary,
        &sealed.subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Forward,
        false,
        sealed.mode,
        sealed.rule,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap();
    assert_eq!(
        native.root.canonical_bytes(),
        sealed.meets.root.canonical_bytes()
    );
}

#[test]
fn c3_s3e_e1_forward_traversal_exact_v4_deletion_refuses() {
    for mode in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let mut sealed = seal(DeletedPopulation::Traversal, mode);
        delete_one(&mut sealed, DeletedPopulation::Traversal);
        assert_eq!(
            i2b_candidate_origin::derive_origin_replay_observed(
                &sealed.module,
                &sealed.shadow,
                &AuthorityObservationV1::disabled()
            ),
            Err(I2bOriginError::V4ProjectionMismatch),
        );
    }
}

#[test]
fn c3_s3e_e2_forward_ordinary_exact_v4_deletion_refuses() {
    for mode in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let mut sealed = seal(DeletedPopulation::Indirect, mode);
        delete_one(&mut sealed, DeletedPopulation::Indirect);
        assert_eq!(
            i2b_candidate_origin::derive_ordinary_origin_replay_observed(
                &sealed.module,
                &sealed.shadow,
                &AuthorityObservationV1::disabled()
            ),
            Err(I2bOriginError::MissingOrdinaryCallSite),
        );
    }
}

fn forward_c(population: DeletedPopulation) {
    for mode in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let mut sealed = seal(population, mode);
        delete_one(&mut sealed, population);
        c_native_unchanged(&sealed);
        assert!(matches!(
            derive_candidate_protocol_meets_selected_observed(
                &sealed.module,
                &sealed.shadow,
                &sealed.traversal,
                &sealed.ordinary,
                &sealed.subjects,
                mode,
                sealed.rule,
                &AuthorityObservationV1::disabled(),
            ),
            Err(I2bCandidateMeetError::V4ProjectionMismatch)
        ));
    }
}

#[test]
fn c3_s3e_e3_forward_c_traversal_exact_v4_deletion_refuses() {
    forward_c(DeletedPopulation::Traversal);
}

#[test]
fn c3_s3e_e3_forward_c_ordinary_exact_v4_deletion_refuses() {
    forward_c(DeletedPopulation::Indirect);
}

#[test]
fn c3_s3e_e4_reverse_traversal_exact_v4_deletion_refuses() {
    for mode in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let mut sealed = seal(DeletedPopulation::Traversal, mode);
        delete_one(&mut sealed, DeletedPopulation::Traversal);
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_origin_replay_observed(
                &sealed.module,
                &sealed.shadow,
                &sealed.traversal,
                &AuthorityObservationV1::disabled(),
            ),
            Err(I2bOriginError::V4ProjectionMismatch)
        );
    }
}

#[test]
fn c3_s3e_e5_reverse_ordinary_exact_v4_deletion_refuses() {
    for mode in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let mut sealed = seal(DeletedPopulation::Indirect, mode);
        delete_one(&mut sealed, DeletedPopulation::Indirect);
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay_observed(
                &sealed.module,
                &sealed.shadow,
                &sealed.ordinary,
                &AuthorityObservationV1::disabled(),
            ),
            Err(I2bOriginError::MissingOrdinaryCallSite)
        );
    }
}

fn reverse_c(population: DeletedPopulation) {
    for mode in [
        EntryDerivationModeV1::Baseline,
        EntryDerivationModeV1::EntryV1,
    ] {
        let mut sealed = seal(population, mode);
        delete_one(&mut sealed, population);
        c_native_unchanged(&sealed);
        assert!(matches!(
            independently_reconstruct_candidate_protocol_meets_selected_observed(
                &sealed.module,
                &sealed.shadow,
                &sealed.traversal,
                &sealed.ordinary,
                &sealed.subjects,
                &sealed.meets,
                mode,
                sealed.rule,
                &AuthorityObservationV1::disabled(),
            ),
            Err(I2bCandidateMeetError::V4ProjectionMismatch)
        ));
    }
}

#[test]
fn c3_s3e_e6_reverse_c_traversal_exact_v4_deletion_refuses() {
    reverse_c(DeletedPopulation::Traversal);
}

#[test]
fn c3_s3e_e6_reverse_c_ordinary_exact_v4_deletion_refuses() {
    reverse_c(DeletedPopulation::Indirect);
}
