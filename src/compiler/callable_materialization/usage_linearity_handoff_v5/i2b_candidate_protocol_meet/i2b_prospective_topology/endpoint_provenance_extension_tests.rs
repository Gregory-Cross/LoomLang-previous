//! Additional actual-owner endpoint controls. Sibling of endpoint_provenance_tests.rs.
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

#[test]
fn i3d67_actual_equal_fact_wrong_scc_component_rejects_payload() {
    run(|| {
        let (mut v4, v5, bridge) =
            paired_inputs::i3d67_owned_pair_for_test("checked_cycle_with_caller");
        full_v4(&v4, &v5, &bridge).expect("unaltered actual SCC projection");
        v4.i3d67_corrupt_scc_component_for_test();
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("endpoint construction association")
        );
    });
}

#[test]
fn i3d67_actual_equal_fact_detached_path_swap_is_explicit_gap() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_cycle");
        let baseline = full_v4(&v4, &v5, &bridge).expect("unaltered actual detached invocations");
        let keys = v4.i3d67_swap_detached_access_paths_for_test();
        for key in &keys {
            assert!(
                !baseline
                    .gaps
                    .iter()
                    .any(|gap| gap.channel == f::Channel::Endpoints
                        && gap.key.as_slice() == key.as_slice()),
                "selected detached occurrence was not covered before mutation"
            );
        }
        let after = full_v4(&v4, &v5, &bridge)
            .expect("wrong local paths must retain explicit endpoint gaps");
        for key in &keys {
            assert_eq!(
                after
                    .gaps
                    .iter()
                    .filter(|gap| gap.channel == f::Channel::Endpoints
                        && gap.key.as_slice() == key.as_slice()
                        && gap.reason
                            == "unmapped detached or intermediate expression endpoint scope")
                    .count(),
                1,
                "exact swapped coordinate must be a gap"
            );
        }
    });
}

#[test]
fn i3d67_actual_fixture_profile_kind_refused_before_correspondence() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_division");
        full_v4(&v4, &v5, &bridge).expect("unaltered ProductionV1 projection");
        v4.i3d67_corrupt_endpoint_profile_kind_for_test();
        assert_eq!(
            full_v4(&v4, &v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse(
                "endpoint correspondence requires witness-free ProductionV1"
            )
        );
    });
}
