//! Install next to i3d_full_comparison_tests.rs as a child of i3d_comparison_tests.
use super::*;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};

fn requirement_population(records: &[f::Record]) -> usize {
    records
        .iter()
        .filter(|r| r.channel == f::Channel::Dependencies && r.key.first() == Some(&2))
        .count()
}
fn run_source_requirements() {
    let mut seen = std::collections::BTreeSet::new();
    let observations = paired_inputs::visit_successful_pairs(|request, v4, v5, bridge, _| {
        assert!(seen.insert(request.case));
        let view = V5View::new(v5, bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let result = (|| -> c::Result<()> {
            let map = f::Correspondence::from_v5(&view, &mut meter)?;
            let mut left = v4.full_projection(&map, &mut meter)?;
            let mut right = view.full_projection(&map, &mut meter)?;
            // Complete raw diagnostic operands are evidence only, never inputs
            // to the independently seeded normalized comparison.
            for (route, projection) in [("V4", &left), ("V5", &right)] {
                let hex =
                    |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
                let records: Vec<_> = projection.native_requirements.iter().map(|row| serde_json::json!({"channel":format!("{:?}",row.channel),"key":hex(&row.key),"value":hex(&row.value)})).collect();
                println!(
                    "I3D67_NATIVE {}",
                    serde_json::json!({"case":request.case,"route":route,"records":records})
                );
            }
            let raw = [
                requirement_population(&left.native_requirements),
                requirement_population(&right.native_requirements),
            ];
            let closed = [
                requirement_population(&left.records),
                requirement_population(&right.records),
            ];
            let report = f::compare(&mut left, &mut right, &mut meter)?;
            assert_eq!(
                report.differences[f::Channel::Dependencies as usize],
                0,
                "{}",
                request.case
            );
            assert_eq!(
                report.differences[f::Channel::Completeness as usize],
                0,
                "{}",
                request.case
            );
            assert_eq!(closed[0], closed[1]);
            assert_eq!(raw[1], closed[1]);
            if matches!(request.case, "checked_cycle" | "checked_cycle_with_caller") {
                assert!(
                    raw[0] < closed[0],
                    "native cycle populations must remain observable"
                );
            }
            if matches!(request.case, "empty" | "checked_division") {
                assert_eq!(
                    closed,
                    [0, 0],
                    "acyclic local computation introduces no requirement"
                );
            }
            if request.case == "iterate_no_capture" {
                assert!(closed[0] > 0, "a control retains its own equation");
            }
            println!(
                "I3D67_REQUIREMENTS case={} native={raw:?} closed={closed:?} differences=0",
                request.case
            );
            println!(
                "I3D67_REPORT {}",
                serde_json::json!({
                    "case": request.case, "native_requirements": raw, "closed_requirements": closed,
                    "counts": report.counts, "differences": report.differences, "gaps": report.gaps,
                    "canonical_equal": report.canonical_equal, "equivalent": report.equivalent
                })
            );
            assert!(
                report.equivalent,
                "{}: selected correspondence is incomplete: {:?}",
                request.case, report
            );
            Ok(())
        })();
        result.map_err(|e| format!("{e:?}"))
    });
    for expected in [
        "empty",
        "checked_cycle",
        "checked_cycle_with_caller",
        "recursive_option",
        "wrapping_option",
        "recursive_vector",
        "wrapping_vector",
        "iterate_no_capture",
        "checked_division",
    ] {
        assert!(
            seen.contains(expected),
            "missing source requirement discriminator {expected}"
        );
    }
    for observation in observations {
        if observation.paired {
            assert!(
                observation.consumer_error.is_none(),
                "{}: {:?}",
                observation.case,
                observation.consumer_error
            );
        }
        if observation.case == "explicit_bound_iterate" {
            assert!(!observation.paired);
            assert_eq!(
                observation.v4_error,
                Some(("EA-4", "UnsupportedOpenProtocolAdmission".into()))
            );
            assert_eq!(
                observation.v5_error,
                Some((
                    "P.prepare",
                    "FrozenSourceDerivation: FrozenSourceFailure".into()
                ))
            );
            assert!(
                observation.consumer_error.is_none(),
                "comparison was not visited"
            );
        }
    }
}

#[test]
fn i3d67_source_seeded_requirements_preserve_native_differences() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(run_source_requirements)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn i3d67_actual_ordinary_acyclic_call_introduces_no_requirements() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let (v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("ordinary_acyclic");
            let view = V5View::new(&v5, &bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
            let left = v4
                .i3d67_requirement_projection_for_test(&map, &mut meter)
                .unwrap();
            let right = view
                .i3d67_requirement_projection_for_test(&mut meter)
                .unwrap();
            assert_eq!(requirement_population(&left.records), 0);
            assert_eq!(requirement_population(&right.records), 0);
            assert_eq!(requirement_population(&left.native_requirements), 0);
            assert_eq!(requirement_population(&right.native_requirements), 0);
        })
        .unwrap()
        .join()
        .unwrap();
}
