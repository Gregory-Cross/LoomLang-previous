//! Retained call-kind coverage, separate from the fifteen-channel census.
use super::*;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::tests::{
    DirectFixtureKind, current_closure_fixture, direct_fixture,
};
use std::collections::BTreeMap;

fn request(
    case: &'static str,
    kind: DirectFixtureKind,
    noise: usize,
) -> paired_inputs::PairedInput {
    let (module, ordinals) = direct_fixture(kind, noise);
    paired_inputs::PairedInput::new(case, module, ordinals)
}

fn compare_requests(
    requests: Vec<paired_inputs::PairedInput>,
    expected_kinds: &[(&'static str, u8)],
) -> BTreeMap<&'static str, Vec<u8>> {
    let mut canonical = BTreeMap::new();
    let observations = paired_inputs::visit_requests(requests, |request, v4, v5, bridge, _| {
        let ea2 = &v5
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor;
        let witness = &ea2
            .preparation
            .inputs
            .predecessor
            .candidate
            .behavior_witness;
        let mut kinds = [0usize; 7];
        for call in witness.occurrences.iter() {
            let tag = call.kind.tag();
            assert!((1..=7).contains(&tag));
            kinds[usize::from(tag - 1)] += 1;
        }
        let expected = expected_kinds
            .iter()
            .find(|(case, _)| *case == request.case)
            .unwrap()
            .1;
        assert!(
            kinds[usize::from(expected - 1)] > 0,
            "missing retained kind {expected}: {}",
            request.case
        );
        assert_eq!(
            kinds.iter().sum::<usize>(),
            kinds[usize::from(expected - 1)]
        );
        let mut meter = c::Meter::new(c::Limits::default());
        let view = V5View::new(v5, bridge);
        let relation =
            f::Correspondence::from_v5(&view, &mut meter).map_err(|e| format!("{e:?}"))?;
        let mut left = v4
            .full_projection(&relation, &mut meter)
            .map_err(|e| format!("{e:?}"))?;
        let mut right = view
            .full_projection(&relation, &mut meter)
            .map_err(|e| format!("{e:?}"))?;
        let report = f::compare(&mut left, &mut right, &mut meter).map_err(|e| format!("{e:?}"))?;
        println!(
            "I3D68_CALLABLE {}",
            serde_json::json!({
                "case":request.case,"source_mode":"fixture","entry_family":"Baseline",
                "invocation_compatibility":"V2","call_kind_counts":kinds,
                "state":"compared","counts":report.counts,"differences":report.differences,
                "gaps":report.gaps,"canonical_equal":report.canonical_equal,"equivalent":report.equivalent,
            })
        );
        for (route, projection) in [("V4", &left), ("V5", &right)] {
            for gap in &projection.gaps {
                println!(
                    "I3D68_GAP case={} route={route} channel={:?} reason={}",
                    request.case, gap.channel, gap.reason
                );
            }
        }
        // This assertion makes a new operational disagreement observable; the
        // harness must not normalize it away or substitute another call kind.
        if !report.equivalent {
            return Err(format!("{}: {report:?}", request.case));
        }
        assert!(
            canonical
                .insert(
                    request.case,
                    left.canonical(&mut meter).unwrap().into_bytes()
                )
                .is_none()
        );
        Ok(())
    });
    assert_eq!(observations.len(), expected_kinds.len());
    for row in &observations {
        println!(
            "I3D68_SUPPORT {}",
            serde_json::json!({"case":row.case,"paired":row.paired,
            "v4_error":row.v4_error,"v5_error":row.v5_error,"binding_error":row.binding_error,
            "consumer_error":row.consumer_error})
        );
    }
    assert!(
        observations
            .iter()
            .all(|row| row.paired && row.binding_error.is_none() && row.consumer_error.is_none()),
        "{observations:?}"
    );
    canonical
}

#[test]
fn i3d68_retained_static_tail_and_current_kinds_reach_full_comparison() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let (module, ordinals) = current_closure_fixture();
            let requests = vec![
                request("static_apply", DirectFixtureKind::Static, 0),
                request("tail_definition", DirectFixtureKind::TailOther, 0),
                request("tail_self", DirectFixtureKind::TailSelf, 0),
                paired_inputs::PairedInput::new("current_closure", module, ordinals),
            ];
            let result = compare_requests(
                requests,
                &[
                    ("static_apply", 1),
                    ("tail_definition", 2),
                    ("tail_self", 3),
                    ("current_closure", 4),
                ],
            );
            assert_eq!(result.len(), 4);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn i3d68_unreachable_arena_noise_preserves_full_static_projection() {
    std::thread::Builder::new().stack_size(512*1024).spawn(|| {
        let result=compare_requests(vec![
            request("static_without_noise",DirectFixtureKind::Static,0),
            request("static_with_noise",DirectFixtureKind::Static,37),
        ],&[("static_without_noise",1),("static_with_noise",1)]);
        assert_eq!(result["static_without_noise"],result["static_with_noise"]);
        println!("I3D68_INVARIANCE arena_noise=37 full_projection_equal=true native_locality_claim=false");
    }).unwrap().join().unwrap();
}
