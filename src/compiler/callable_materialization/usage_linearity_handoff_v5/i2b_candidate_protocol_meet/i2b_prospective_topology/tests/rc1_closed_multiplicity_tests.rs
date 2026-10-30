//! RC1 (D1): the explicit temporary unsupported-multiplicity boundary. A
//! Closed use naming more than one distinct candidate owner is Blocked with
//! UnsupportedClosedMultiplicity, whatever its meet found. The association
//! controls change the blocker exactly when the candidate/origin association
//! changes; raw controls here support, and do not replace, source evidence.
use super::*;

fn multiplicity(blockers: &[CallableTopologyBlockerV1]) -> Vec<&CallableTopologyBlockerV1> {
    blockers
        .iter()
        .filter(|blocker| {
            matches!(
                blocker,
                CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { .. }
            )
        })
        .collect()
}

fn arms(blocker: &CallableTopologyBlockerV1) -> Vec<(Vec<u8>, Vec<u8>)> {
    let CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { arms, .. } = blocker else {
        panic!("not a multiplicity blocker")
    };
    arms.iter()
        .map(|(candidate, arm)| {
            (
                candidate.canonical_bytes().to_vec(),
                arm.canonical_bytes().to_vec(),
            )
        })
        .collect()
}

fn ordinary_two_owner() -> (MonoCatModule, PrivateInputs) {
    let (mut module, owner, [a, z], _) =
        crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::ordinary_declaration_multiplicity_fixture(0);
    assert!(
        module
            .callable_topology
            .as_mut()
            .unwrap()
            .force_all_sccs_closed_for_test()
    );
    let inputs = derive_inputs(&module, &[(a, 2), (z, 1), (owner, 3)]);
    (module, inputs)
}

/// The index of the one ordinary Closed use with plural arms.
fn plural_site(meets: &PrivateCandidateProtocolMeetDerivationV1) -> usize {
    let plural = meets
        .ordinary
        .iter()
        .enumerate()
        .filter(|(_, value)| {
            matches!(&value.outcome, ProspectiveUseOutcomeV1::Closed { candidates, .. } if candidates.len() > 1)
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    assert_eq!(plural.len(), 1, "the fixture has one plural Closed use");
    plural[0]
}

fn with_arms(
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    site: usize,
    edit: impl FnOnce(&mut Vec<CandidateArmOutcomeV1>),
) -> PrivateCandidateProtocolMeetDerivationV1 {
    let mut meets = meets.clone();
    let mut ordinary = meets.ordinary.to_vec();
    let ProspectiveUseOutcomeV1::Closed { candidates, .. } = &mut ordinary[site].outcome else {
        panic!("Closed use")
    };
    let mut arms = candidates.to_vec();
    edit(&mut arms);
    *candidates = arms.into_boxed_slice();
    meets.ordinary = ordinary.into_boxed_slice();
    meets
}

fn blockers_for(
    inputs: &PrivateInputs,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
) -> Vec<CallableTopologyBlockerV1> {
    let mut session = I1Session::new(I1Limits::default());
    let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
    derive_blockers(
        &inputs.subjects,
        meets,
        &[],
        &[],
        &[],
        &mut session,
        &mut budget,
    )
    .unwrap()
}

#[test]
fn rc1_ordinary_two_owner_closed_call_reaches_the_multiplicity_boundary() {
    let (module, inputs) = ordinary_two_owner();
    let native = derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
    let NativeProspectiveCallableTopologyV5Outcome::Blocked {
        core,
        blockers,
        identity,
        ..
    } = &native
    else {
        panic!("a two-owner Closed call must not be Eligible")
    };
    identity.validate().unwrap();
    let found = multiplicity(blockers);
    assert_eq!(found.len(), 1, "exactly one multiplicity blocker");
    let pairs = arms(found[0]);
    assert_eq!(pairs.len(), 2);
    assert_ne!(pairs[0].0, pairs[1].0, "two distinct candidate owners");
    assert!(pairs[0] < pairs[1], "canonical candidate order");
    let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
    independently_validate_blocker_semantics(core, Some(blockers), &mut budget).unwrap();
    println!(
        "RC1 ordinary blockers={} multiplicity_arms={}",
        blockers.len(),
        pairs.len()
    );
}

#[test]
fn rc1_stored_multiplicity_blocker_cannot_drift_from_its_core() {
    let (module, inputs) = ordinary_two_owner();
    let native = derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
    let NativeProspectiveCallableTopologyV5Outcome::Blocked { core, blockers, .. } = &native else {
        panic!("Blocked")
    };
    let index = blockers
        .iter()
        .position(|blocker| {
            matches!(
                blocker,
                CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { .. }
            )
        })
        .unwrap();
    type Arms = Vec<(
        StableCallableOwnerDefinitionIdentityV5,
        StableCallableCandidateOriginSetIdentityV1,
    )>;
    let tamper = |edit: &dyn Fn(&mut Arms)| {
        let mut stored = blockers.to_vec();
        let CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { arms, .. } =
            &mut stored[index]
        else {
            unreachable!()
        };
        let mut edited = arms.to_vec();
        edit(&mut edited);
        *arms = edited.into_boxed_slice();
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        independently_validate_blocker_semantics(core, Some(&stored), &mut budget)
    };
    // Truncation, reorder and an origin swap are each a reconstruction mismatch.
    let cases: [(&str, &dyn Fn(&mut Arms)); 4] = [
        ("drop an arm", &|arms: &mut Arms| {
            arms.pop();
        }),
        ("reverse arm order", &|arms: &mut Arms| arms.reverse()),
        ("swap origin sets", &|arms: &mut Arms| {
            let first = arms[0].1.clone();
            arms[0].1 = arms[1].1.clone();
            arms[1].1 = first;
        }),
        ("repeat a candidate", &|arms: &mut Arms| {
            let first = arms[0].clone();
            arms.push(first);
        }),
    ];
    for (name, edit) in cases {
        assert_eq!(
            tamper(edit),
            Err(I2bDTopologyError::ReconstructionMismatch),
            "{name}"
        );
    }
    let mut stored = blockers.to_vec();
    stored.remove(index);
    let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
    assert_eq!(
        independently_validate_blocker_semantics(core, Some(&stored), &mut budget),
        Err(I2bDTopologyError::ReconstructionMismatch),
        "omitting the boundary"
    );
}

#[test]
fn rc1_multiplicity_blocker_tracks_the_candidate_origin_association() {
    let (_, inputs) = ordinary_two_owner();
    let site = plural_site(&inputs.meets);
    let baseline = blockers_for(&inputs, &inputs.meets);
    let base = multiplicity(&baseline);
    assert_eq!(base.len(), 1);
    let base_identity = base[0].identity().clone();
    let base_arms = arms(base[0]);

    let mut session = I1Session::new(I1Limits::default());
    let stranger =
        StableCallableOwnerDefinitionIdentityV5::mint(&mut session, vec![0x52, 0x43, 0x31])
            .unwrap();
    let second_origin =
        StableCallableCandidateOriginSetIdentityV1::mint(&mut session, vec![0x52, 0x43, 0x32])
            .unwrap();

    // Omission: one candidate left is a singleton, not the boundary.
    let omitted = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| arms.truncate(1)),
    );
    assert!(multiplicity(&omitted).is_empty(), "omission");

    // Candidate order is not identity data.
    let reversed = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| arms.reverse()),
    );
    assert_eq!(
        multiplicity(&reversed)[0].identity(),
        &base_identity,
        "order"
    );

    // An extra candidate is a third owner and a new identity.
    let extra = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| {
            let mut third = arms[0].clone();
            third.candidate = stranger.clone();
            arms.push(third);
        }),
    );
    let extra = multiplicity(&extra);
    assert_eq!(arms(extra[0]).len(), 3, "extra candidate");
    assert_ne!(extra[0].identity(), &base_identity);

    // A wrong owner keeps the cardinality and changes the identity.
    let wrong = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| {
            arms[0].candidate = stranger.clone()
        }),
    );
    let wrong = multiplicity(&wrong);
    assert_eq!(arms(wrong[0]).len(), 2, "wrong owner");
    assert_ne!(wrong[0].identity(), &base_identity);

    // A second origin of candidate A is never a third candidate.
    let repeated = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| {
            let mut again = arms[0].clone();
            again.arm = second_origin.clone();
            arms.push(again);
        }),
    );
    let repeated = multiplicity(&repeated);
    let repeated_arms = arms(repeated[0]);
    let owners = repeated_arms
        .iter()
        .map(|(candidate, _)| candidate.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(owners.len(), 2, "repeated origin adds no candidate");
    let singleton_repeat = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| {
            arms.truncate(1);
            let mut again = arms[0].clone();
            again.arm = second_origin.clone();
            arms.push(again);
        }),
    );
    assert!(
        multiplicity(&singleton_repeat).is_empty(),
        "one owner with two origins is not plural"
    );

    // The A<-alpha / B<-beta swap keeps candidates, origins and cardinality.
    let swapped = blockers_for(
        &inputs,
        &with_arms(&inputs.meets, site, |arms| {
            let first = arms[0].arm.clone();
            arms[0].arm = arms[1].arm.clone();
            arms[1].arm = first;
        }),
    );
    let swapped = multiplicity(&swapped);
    let swapped_arms = arms(swapped[0]);
    assert_eq!(swapped_arms.len(), base_arms.len());
    assert_eq!(
        swapped_arms.iter().map(|(c, _)| c).collect::<BTreeSet<_>>(),
        base_arms.iter().map(|(c, _)| c).collect::<BTreeSet<_>>(),
        "same candidates"
    );
    assert_eq!(
        swapped_arms.iter().map(|(_, a)| a).collect::<BTreeSet<_>>(),
        base_arms.iter().map(|(_, a)| a).collect::<BTreeSet<_>>(),
        "same origins"
    );
    assert_ne!(
        swapped[0].identity(),
        &base_identity,
        "swap changes the association"
    );
    println!(
        "RC1 association base_arms={} extra=3 wrong=2 repeated_owners={} swap_identity_changed=true",
        base_arms.len(),
        owners.len()
    );
}

#[test]
fn rc1_a_budget_refusal_is_never_the_multiplicity_boundary() {
    let (module, inputs) = ordinary_two_owner();
    let tight = I2bDTopologyLimits {
        canonical_bytes: 1,
        ..I2bDTopologyLimits::default()
    };
    let refused = derive_native_for_test(&module, &inputs, tight);
    assert!(
        refused.is_err(),
        "a resource refusal is an error, never a Blocked outcome: {refused:?}"
    );
    // Default limits reach the boundary itself, not a resource error.
    let native = derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
    assert!(matches!(
        &native,
        NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. }
            if multiplicity(blockers).len() == 1
    ));
}

#[test]
fn rc1_owner_distinctness_is_a_charged_byte_comparison() {
    let (_, inputs) = ordinary_two_owner();
    let site = plural_site(&inputs.meets);
    let ProspectiveUseOutcomeV1::Closed { candidates, .. } = &inputs.meets.ordinary[site].outcome
    else {
        panic!("Closed use")
    };
    let reads = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let counted = std::rc::Rc::clone(&reads);
    let observer = AuthorityObservationV1::new(move |work, amount| {
        if matches!(work, AuthorityWorkV1::CanonicalByteRead) {
            counted.set(counted.get() + amount);
        }
        Ok(())
    });
    let arms = closed_multiplicity_arms(candidates, &observer)
        .unwrap()
        .expect("two owners");
    // compare_bytes charges a pair's length only when the lengths agree.
    let expected = arms
        .windows(2)
        .map(|pair| {
            let (left, right) = (
                pair[0].candidate.canonical_bytes(),
                pair[1].candidate.canonical_bytes(),
            );
            if left.len() == right.len() {
                left.len()
            } else {
                0
            }
        })
        .sum::<usize>();
    assert!(expected > 0, "the fixture's owners compare at equal length");
    assert_eq!(reads.get(), expected);
    println!("RC1 owner_compare_bytes={expected}");
}
