//! Actual independent finalized operands, under matched preparation requests.
use super::*;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};

pub(super) fn run_corpus() {
    let mut emitted = std::collections::BTreeSet::new();
    let cases = paired_inputs::visit_successful_pairs(|request, v4, v5, bridge, _preparation| {
        assert!(emitted.insert(request.case));
        // The fifteen-channel census and retained seven-kind census are
        // independent obligations. Fixture names do not classify calls.
        let witness = &v5
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .preparation
            .inputs
            .predecessor
            .candidate
            .behavior_witness;
        let mut retained_kinds = [0usize; 7];
        for occurrence in witness.occurrences.iter() {
            let tag = occurrence.kind.tag();
            assert!((1..=7).contains(&tag));
            retained_kinds[usize::from(tag - 1)] += 1;
        }
        println!(
            "I3D68_RETAINED_KINDS {}",
            serde_json::json!({
                "case":request.case,"source_mode":"fixture","entry_family":"Baseline",
                "call_kind_counts":retained_kinds,"comparison_report":"I3D66_REPORT"
            })
        );
        let result = (|| -> c::Result<f::FullReport> {
            let view = V5View::new(v5, bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let membership = c::compare_failure_membership(v4, &view, &mut meter)?;
            println!(
                "I3D66_MEMBERSHIP case={} pairs={} differences={}",
                request.case, membership.compared_pairs, membership.differences
            );
            let relation = f::Correspondence::from_v5(&view, &mut meter)?;
            let mut left = v4.full_projection(&relation, &mut meter)?;
            let mut right = view.full_projection(&relation, &mut meter)?;
            for (route, projection) in [("V4", &left), ("V5", &right)] {
                for gap in &projection.gaps {
                    println!(
                        "I3D66_GAP case={} route={route} channel={:?} key_bytes={} reason={}",
                        request.case,
                        gap.channel,
                        gap.key.len(),
                        gap.reason
                    );
                }
            }
            let report = f::compare(&mut left, &mut right, &mut meter)?;
            assert_eq!(
                report.counts[0][f::Channel::Definitions as usize],
                membership.callables
            );
            assert_eq!(
                report.counts[1][f::Channel::Definitions as usize],
                membership.callables
            );
            assert_eq!(
                report.counts[0][f::Channel::Membership as usize],
                membership.compared_pairs
            );
            assert_eq!(
                report.counts[1][f::Channel::Membership as usize],
                membership.compared_pairs
            );
            assert_eq!(
                report.differences[f::Channel::Membership as usize],
                membership.differences
            );
            // These retained-stage operands agree for the selected corpus.
            // The first diagnostic run exposed cross-stage completeness and
            // versioned protocol comparisons; keep their repairs observable.
            for channel in [f::Channel::Completeness, f::Channel::ControlEquations] {
                assert_eq!(
                    report.differences[channel as usize], 0,
                    "{}: aligned {channel:?} projection differs",
                    request.case
                );
            }
            // Every dependency population in these finalized subjects has a
            // checked representation. Retained requirement-set differences
            // remain reportable differences, never unimplemented mappings.
            for projection in [&left, &right] {
                assert!(
                    projection
                        .gaps
                        .iter()
                        .all(|gap| gap.channel != f::Channel::Dependencies),
                    "{}: dependency census has an unmapped operand",
                    request.case
                );
            }
            for channel in f::Channel::ALL {
                println!(
                    "I3D66_CHANNEL case={} channel={channel:?} left={} right={} differences={}",
                    request.case,
                    report.counts[0][channel as usize],
                    report.counts[1][channel as usize],
                    report.differences[channel as usize]
                );
                // Read-only test diagnostics retain one concrete unequal operand
                // per channel; these never feed the metered comparison result.
                if report.differences[channel as usize] != 0 {
                    let a = left
                        .records
                        .iter()
                        .filter(|r| r.channel == channel)
                        .collect::<Vec<_>>();
                    let b = right
                        .records
                        .iter()
                        .filter(|r| r.channel == channel)
                        .collect::<Vec<_>>();
                    let keys = a
                        .iter()
                        .chain(b.iter())
                        .map(|r| r.key.as_slice())
                        .collect::<std::collections::BTreeSet<_>>();
                    for key in keys {
                        let av = a.iter().find(|r| r.key == key).map(|r| r.value.as_slice());
                        let bv = b.iter().find(|r| r.key == key).map(|r| r.value.as_slice());
                        if av != bv {
                            println!(
                                "I3D66_CHANNEL_WITNESS case={} channel={channel:?} key={key:?} v4={av:?} v5={bv:?}",
                                request.case
                            );
                            break;
                        }
                    }
                }
            }
            if let Some(first) = report.first {
                println!(
                    "I3D66_FIRST_DIFFERENCE case={} channel={:?} left={:?} right={:?}",
                    request.case, first.channel, first.left, first.right
                );
                if let (Some(i), Some(j)) = (first.left, first.right) {
                    let a = &left.records[i];
                    let b = &right.records[j];
                    // Diagnostic bytes are compared operands, never identities
                    // used to authorize or repair either source pipeline.
                    println!(
                        "I3D66_FIRST_VALUES case={} v4={:?} v5={:?}",
                        request.case, a.value, b.value
                    );
                }
            }
            // The existing positive priority oracle accompanies an actually
            // finalized scalar case. Membership cannot substitute for this AST.
            if request.case == "checked_division" {
                let mut expected = f::Encoder::new();
                let priority=crate::compiler::effect_audit::OrderedFailureExpr::PrioritizedCases([
                    crate::compiler::effect_audit::RecoverableFailureIdentity::IntegerDivisionByZero,
                    crate::compiler::effect_audit::RecoverableFailureIdentity::IntegerOverflow,
                ].into());
                f::failures(&priority, &mut expected, &mut meter, |_, _, _| {
                    Err(c::Error::Missing("scalar recursion"))
                })?;
                for projection in [&left, &right] {
                    let failures = projection
                        .records
                        .iter()
                        .filter(|r| r.channel == f::Channel::OrderedFailures)
                        .collect::<Vec<_>>();
                    assert_eq!(failures.len(), 1);
                    assert_eq!(failures[0].value, expected.as_slice());
                }
            }
            // Every comparison borrows the owners. A fresh refused attempt
            // leaves them available to the harness's immediate-owner checks.
            let mut limit = c::Limits::default();
            limit.channels[0] = 0;
            let mut refused = c::Meter::new(limit);
            assert!(matches!(
                v4.full_projection(&relation, &mut refused),
                Err(c::Error::Interrupted(c::Resource::SourceBytes))
            ));
            assert_eq!(refused.aggregate, 0);
            Ok(report)
        })();
        match result {
            Ok(report) => {
                println!(
                    "I3D66_REPORT {}",
                    serde_json::json!({
                        "case":request.case,"binding":"matched","state":"compared",
                        "counts":report.counts,"differences":report.differences,"gaps":report.gaps,
                        "canonical_equal":report.canonical_equal,"equivalent":report.equivalent,"reason":null
                    })
                );
                Ok(())
            }
            Err(error) => {
                println!(
                    "I3D66_REPORT {}",
                    serde_json::json!({
                        "case":request.case,"binding":"matched","state":"interrupted",
                        "counts":null,"differences":null,"gaps":null,"canonical_equal":null,
                        "equivalent":null,"reason":format!("{error:?}")
                    })
                );
                Err(format!("{error:?}"))
            }
        }
    });
    assert_eq!(cases.len(), 10);
    for case in &cases {
        if !emitted.contains(case.case) {
            let binding = if case.binding_error.is_some() {
                "mismatch"
            } else if case.v4_preparation.is_some() && case.v5_preparation.is_some() {
                "matched"
            } else {
                "unavailable"
            };
            println!(
                "I3D66_REPORT {}",
                serde_json::json!({
                    "case":case.case,"binding":binding,"state":"not_run","counts":null,
                    "differences":null,"gaps":null,"canonical_equal":null,"equivalent":null,
                    "reason":format!("V4={:?}; V5={:?}; binding={:?}",case.v4_error,case.v5_error,case.binding_error)
                })
            );
        }
    }
    for case in cases.iter().take(9) {
        assert!(
            case.paired,
            "{}: preserved paired route failed: {case:?}",
            case.case
        );
    }
    assert!(
        cases.iter().all(|case| case.binding_error.is_none()),
        "paired input binding mismatch: {cases:?}"
    );
    assert!(
        cases.iter().all(|case| case.consumer_error.is_none()),
        "comparison execution interrupted: {cases:?}"
    );
    println!(
        "I3D66_SCOPE comparison=OPERATIONAL_CHANNELS coverage=REPORTED_PER_CASE production_v5_entry=false i3e_authorized=false"
    );
}
