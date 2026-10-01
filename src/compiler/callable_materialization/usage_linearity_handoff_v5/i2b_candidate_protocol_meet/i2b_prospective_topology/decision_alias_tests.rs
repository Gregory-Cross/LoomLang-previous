//! Actual finalized owners; endpoint mutations leave earlier bindings intact.
use super::*;
use crate::compiler::effect_resolution::EffectAuditedMonoCatProgram;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};

fn run(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}
fn project(
    v4: &EffectAuditedMonoCatProgram,
    v5: &Finalized,
    bridge: &ComparisonBridge,
) -> c::Result<f::Projection> {
    let view = V5View::new(v5, bridge);
    let mut meter = c::Meter::new(c::Limits::default());
    let map = f::Correspondence::from_v5(&view, &mut meter)?;
    v4.full_projection(&map, &mut meter)
}

#[test]
fn i3d67_decision_endpoint_alias_covers_selected_wrapping_sources() {
    run(|| {
        for case in ["wrapping_option", "wrapping_vector"] {
            let (v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test(case);
            let view = V5View::new(&v5, &bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
            let mut left = v4.full_projection(&map, &mut meter).unwrap();
            let mut right = view.full_projection(&map, &mut meter).unwrap();
            assert!(!left.records.is_empty());
            assert!(left.gaps.is_empty(), "{case}: {:?}", left.gaps);
            assert!(right.gaps.is_empty(), "{case}: {:?}", right.gaps);
            assert!(
                f::compare(&mut left, &mut right, &mut meter)
                    .unwrap()
                    .canonical_equal
            );
        }
    });
}

#[test]
fn i3d67_actual_unknown_condition_prevents_decision_endpoint_alias() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("wrapping_option");
        let baseline = project(&v4, &v5, &bridge).unwrap();
        let key = v4.i3d67_mutate_decision_condition_for_test("condition_unknown");
        assert!(
            !baseline
                .gaps
                .iter()
                .any(|gap| gap.channel == f::Channel::Endpoints && gap.key == key)
        );
        let after =
            project(&v4, &v5, &bridge).expect("Unknown condition keeps explicit coverage gap");
        assert_eq!(
            after
                .gaps
                .iter()
                .filter(|gap| gap.channel == f::Channel::Endpoints
                    && gap.key == key
                    && gap.reason == "unmapped detached or intermediate expression endpoint scope")
                .count(),
            1
        );
    });
}

#[test]
fn i3d67_actual_equal_fact_decision_paths_reject_before_unknown_premise() {
    run(|| {
        for (mutation, reason) in [
            ("choice_path", "endpoint sequence child path"),
            ("arm_body_path", "decision arm body path"),
            ("arm_body_path_unknown", "decision arm body path"),
        ] {
            let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("wrapping_option");
            let baseline = project(&v4, &v5, &bridge).unwrap();
            assert!(baseline.gaps.is_empty(), "{:?}", baseline.gaps);
            v4.i3d67_mutate_decision_condition_for_test(mutation);
            assert_eq!(
                project(&v4, &v5, &bridge).unwrap_err(),
                c::Error::DifferentUniverse(reason)
            );
        }
    });
}

#[test]
fn i3d67_actual_decision_extra_outcome_prevents_endpoint_alias() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("wrapping_option");
        let baseline = project(&v4, &v5, &bridge).unwrap();
        let key = v4.i3d67_mutate_decision_condition_for_test("choice_outcome");
        assert!(
            !baseline
                .gaps
                .iter()
                .any(|gap| gap.channel == f::Channel::Endpoints && gap.key == key)
        );
        let after = project(&v4, &v5, &bridge).unwrap();
        assert!(after.gaps.iter().any(|gap| gap.channel == f::Channel::Endpoints && gap.key == key
            && gap.reason == "endpoint alias provenance exists but complete retained operands differ"));
    });
}

#[test]
fn i3d67_actual_decision_alias_requires_its_emitted_destination() {
    run(|| {
        let (v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("wrapping_option");
        let baseline = project(&v4, &v5, &bridge).unwrap();
        assert!(baseline.gaps.is_empty(), "{:?}", baseline.gaps);
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        v4.i3d67_decision_missing_destination_for_test(&map, &mut meter)
            .unwrap();
    });
}

#[test]
fn i3d67_actual_decision_predecessor_flag_cannot_hide_behind_equal_facts() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("wrapping_option");
        project(&v4, &v5, &bridge).unwrap();
        v4.i3d67_mutate_decision_condition_for_test("condition_edge");
        assert_eq!(
            project(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("decision unrelated predecessor")
        );
    });
}
