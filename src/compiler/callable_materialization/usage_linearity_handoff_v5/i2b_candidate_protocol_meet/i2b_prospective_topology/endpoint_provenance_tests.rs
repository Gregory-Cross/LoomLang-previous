//! Fresh finalized V4/V5 pairs; only the V4 owner's retained endpoint data
//! changes. Install as a sibling of native_mutation_tests.rs.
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

fn full_v4(
    v4: &EffectAuditedMonoCatProgram,
    v5: &Finalized,
    bridge: &ComparisonBridge,
) -> c::Result<f::Projection> {
    let view = V5View::new(v5, bridge);
    let mut meter = c::Meter::new(c::Limits::default());
    let map = f::Correspondence::from_v5(&view, &mut meter)?;
    v4.full_projection(&map, &mut meter)
}

fn positive_pair(v4: &EffectAuditedMonoCatProgram, v5: &Finalized, bridge: &ComparisonBridge) {
    let view = V5View::new(v5, bridge);
    let mut meter = c::Meter::new(c::Limits::default());
    let map = f::Correspondence::from_v5(&view, &mut meter).expect("actual owner correspondence");
    v4.full_projection(&map, &mut meter)
        .expect("unaltered V4 endpoint source");
    view.full_projection(&map, &mut meter)
        .expect("unaltered V5 endpoint source");
}

#[test]
fn i3d67_actual_projection_schema_unknown_fact_is_required() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_division");
        positive_pair(&v4, &v5, &bridge);
        v4.i3d67_corrupt_endpoint_provenance_for_test("projection_reachability");
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("auxiliary endpoint is not schema Unknown/Unknown")
        );
    });
}

#[test]
fn i3d67_actual_projection_unexpected_outcome_rejects() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_division");
        positive_pair(&v4, &v5, &bridge);
        v4.i3d67_corrupt_endpoint_provenance_for_test("projection_outcome");
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("V4 normal outcome must be first")
        );
    });
}

#[test]
fn i3d67_actual_projection_wrong_definition_rejects_equal_facts() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_cycle");
        positive_pair(&v4, &v5, &bridge);
        v4.i3d67_corrupt_endpoint_provenance_for_test("projection_definition");
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("endpoint construction association")
        );
    });
}

#[test]
fn i3d67_actual_member_wrong_ordinal_rejects_equal_facts() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_cycle");
        positive_pair(&v4, &v5, &bridge);
        v4.i3d67_corrupt_endpoint_provenance_for_test("member_ordinal");
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("endpoint recursive target member")
        );
    });
}

#[test]
fn i3d67_actual_recursive_target_substitution_rejects_equal_valued_member() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_cycle");
        positive_pair(&v4, &v5, &bridge);
        v4.i3d67_corrupt_endpoint_provenance_for_test("recursive_target");
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("endpoint recursive target member")
        );
    });
}

#[test]
fn i3d67_checked_division_has_complete_nonempty_correspondence() {
    run(|| {
        let (v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_division");
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        let mut left = v4.full_projection(&map, &mut meter).unwrap();
        let mut right = view.full_projection(&map, &mut meter).unwrap();
        assert!(!left.records.is_empty());
        assert!(left.gaps.is_empty(), "{:?}", left.gaps);
        assert!(right.gaps.is_empty(), "{:?}", right.gaps);
        let report = f::compare(&mut left, &mut right, &mut meter).unwrap();
        assert!(report.canonical_equal);
        assert!(report.equivalent);
        println!(
            "I3D67_FIRST_NONEMPTY case=checked_division canonical_equal=true coverage_complete=true equivalent=true"
        );
    });
}
