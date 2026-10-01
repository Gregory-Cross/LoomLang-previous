//! Actual retained-metadata mutations in fresh finalized linear owners.
//! Install as a child of i3d_comparison_tests.rs.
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
fn check_v4(
    v4: &EffectAuditedMonoCatProgram,
    v5: &Finalized,
    bridge: &ComparisonBridge,
) -> c::Result<f::Projection> {
    let view = V5View::new(v5, bridge);
    let mut meter = c::Meter::new(c::Limits::default());
    let map = f::Correspondence::from_v5(&view, &mut meter)?;
    v4.i3d67_requirement_projection_for_test(&map, &mut meter)
}
fn check_v5(v5: &Finalized, bridge: &ComparisonBridge) -> c::Result<f::Projection> {
    let view = V5View::new(v5, bridge);
    view.i3d67_requirement_projection_for_test(&mut c::Meter::new(c::Limits::default()))
}
fn native_mismatch(error: c::Error) {
    assert_eq!(
        error,
        c::Error::DifferentUniverse("native requirement construction")
    );
}

#[test]
fn i3d67_actual_v4_native_omission_cannot_hide_behind_normalized_closure() {
    run(|| {
        let (mut v4, v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_cycle");
        check_v4(&v4, &v5, &bridge).expect("unaltered actual V4 native construction");
        // Mutates both retained native copies while preserving expressions,
        // SCC authority, direct dependencies, source identity and final bindings.
        v4.i3d67_omit_native_requirement_for_test();
        native_mismatch(check_v4(&v4, &v5, &bridge).unwrap_err());
        // Only this fresh owner's metadata was corrupted; its paired V5 remains
        // available and independently checks successfully.
        check_v5(&v5, &bridge).expect("untouched V5 owner");
    });
}

#[test]
fn i3d67_actual_v5_unsupported_cyclic_requirement_rejects_closed_fixed_point() {
    run(|| {
        let (_v4, mut v5, bridge) =
            paired_inputs::i3d67_owned_pair_for_test("checked_cycle_with_caller");
        check_v5(&v5, &bridge).expect("unaltered actual V5 closure");
        let (unsupported, affected) = {
            let endpoint = &v5.predecessor.predecessor.predecessor;
            let resolved = &endpoint.predecessor;
            let ea2 = &resolved.predecessor;
            let components = &ea2.preparation.inputs.predecessor.operational.records;
            let cycle = components
                .iter()
                .position(|component| component.members.len() > 1)
                .expect("actual recursive component");
            let outside = components
                .iter()
                .enumerate()
                .find(|(index, component)| *index != cycle && component.members.len() == 1)
                .map(|(index, _)| index)
                .expect("actual acyclic wrapper component");
            let unsupported = Entry {
                component: outside,
                member: 0,
            };
            let mut affected = Vec::new();
            for (d, definition) in resolved.product.definitions.iter().enumerate() {
                for (r, row) in definition.as_ref().unwrap().rows.iter().enumerate() {
                    let value = &row.as_ref().unwrap().value;
                    assert!(
                        !value.entries.iter().any(|entry| *entry == unsupported),
                        "ordinary wrapper never seeds its own callable requirement"
                    );
                    if value.entries.iter().any(|entry| entry.component == cycle) {
                        affected.push((d, r));
                    }
                }
            }
            assert!(
                affected.iter().filter(|(_, row)| *row == 0).count() >= 3,
                "recursive members and acyclic wrapper must all be selected"
            );
            (unsupported, affected)
        };
        {
            let endpoint = &mut v5.predecessor.predecessor.predecessor;
            for &(d, r) in &affected {
                endpoint.predecessor.product.definitions[d]
                    .as_mut()
                    .unwrap()
                    .rows[r]
                    .as_mut()
                    .unwrap()
                    .value
                    .entries
                    .push(unsupported)
                    .unwrap();
                endpoint.overlay.definitions[d].rows[r]
                    .value
                    .entries
                    .push(unsupported)
                    .unwrap();
            }
        }
        {
            let endpoint = &v5.predecessor.predecessor.predecessor;
            let resolved = &endpoint.predecessor;
            let has = |d: usize, r: usize| {
                resolved.product.definitions[d].as_ref().unwrap().rows[r]
                    .as_ref()
                    .unwrap()
                    .value
                    .entries
                    .iter()
                    .any(|entry| *entry == unsupported)
            };
            // The unsupported addition is already closed: every altered row
            // inherits it from a structural child or an actual body target.
            // A checker starting from the retained answer would keep it.
            for &(d, r) in &affected {
                let source = &resolved.predecessor.definitions[d].records[r];
                let row = resolved.product.definitions[d].as_ref().unwrap().rows[r]
                    .as_ref()
                    .unwrap();
                assert!(
                    source.children.iter().any(|link| has(d, link.record))
                        || row.targets.iter().any(|target| match target {
                            Target::Body { definition, .. } => has(*definition, 0),
                            Target::Open { .. } => false,
                        }),
                    "injected requirement must remain dependency-supported at ({d}, {r})"
                );
                assert!(
                    endpoint.overlay.definitions[d].rows[r]
                        .value
                        .entries
                        .iter()
                        .any(|entry| *entry == unsupported)
                );
            }
        }
        native_mismatch(check_v5(&v5, &bridge).unwrap_err());
    });
}

#[test]
fn i3d67_actual_v5_callable_control_namespace_substitution_rejects() {
    run(|| {
        let (_v4, mut v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("iterate_no_capture");
        check_v5(&v5, &bridge).expect("unaltered actual Iterate requirements");
        let selected = {
            let endpoint = &v5.predecessor.predecessor.predecessor;
            let components = &endpoint
                .predecessor
                .predecessor
                .preparation
                .inputs
                .predecessor
                .operational
                .records;
            // The recipe has both its owner and step definition. This mutation
            // needs a real callable coordinate, not a singleton component census.
            assert!(!components.is_empty());
            assert!(!components[0].members.is_empty());
            endpoint
                .predecessor
                .product
                .definitions
                .iter()
                .enumerate()
                .find_map(|(d, definition)| {
                    definition
                        .as_ref()
                        .unwrap()
                        .rows
                        .iter()
                        .enumerate()
                        .find_map(|(r, row)| {
                            let value = &row.as_ref().unwrap().value;
                            if !value.entries.is_empty() || value.controls.is_empty() {
                                return None;
                            }
                            let required = value.controls.iter().last().unwrap();
                            let required_row = endpoint.predecessor.product.definitions
                                [required.definition]
                                .as_ref()
                                .unwrap()
                                .rows[required.row]
                                .as_ref()
                                .unwrap();
                            assert!(
                                required_row.control.is_some(),
                                "removed requirement names an actual control equation"
                            );
                            Some((d, r))
                        })
                })
                .expect("actual row with control-only requirements")
        };
        let (d, r) = selected;
        let endpoint = &mut v5.predecessor.predecessor.predecessor;
        let value = &mut endpoint.predecessor.product.definitions[d]
            .as_mut()
            .unwrap()
            .rows[r]
            .as_mut()
            .unwrap()
            .value;
        let before = value.entries.len() + value.controls.len();
        value.controls.truncate(value.controls.len() - 1);
        value
            .entries
            .push(Entry {
                component: 0,
                member: 0,
            })
            .unwrap();
        assert_eq!(value.entries.len() + value.controls.len(), before);
        let value = &mut endpoint.overlay.definitions[d].rows[r].value;
        value.controls.truncate(value.controls.len() - 1);
        value
            .entries
            .push(Entry {
                component: 0,
                member: 0,
            })
            .unwrap();
        assert_eq!(value.entries.len() + value.controls.len(), before);
        native_mismatch(check_v5(&v5, &bridge).unwrap_err());
    });
}

#[test]
fn i3d67_actual_v5_recursive_target_member_substitution_rejects() {
    run(|| {
        let (_v4, mut v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_cycle");
        check_v5(&v5, &bridge).expect("unaltered actual recursive targets");
        let mut changed = false;
        {
            let endpoint = &mut v5.predecessor.predecessor.predecessor;
            'definitions: for definition in endpoint.predecessor.product.definitions.iter_mut() {
                for row in definition.as_mut().unwrap().rows.iter_mut() {
                    for target in row.as_mut().unwrap().targets.iter_mut() {
                        if let Target::Body {
                            entry,
                            recursive: true,
                            ..
                        } = target
                        {
                            // Keep the retained destination, recursive flag,
                            // summaries and requirement sets unchanged. A different
                            // valid member of this real cycle is wrong provenance.
                            entry.member = if entry.member == 0 { 1 } else { 0 };
                            changed = true;
                            break 'definitions;
                        }
                    }
                }
            }
        }
        assert!(changed, "actual retained recursive target must be reached");
        assert_eq!(
            check_v5(&v5, &bridge).unwrap_err(),
            c::Error::DifferentUniverse("V5 requirement target provenance")
        );
    });
}

#[test]
fn i3d67_actual_v5_unknown_flag_requires_independent_source_seed() {
    run(|| {
        let (_v4, mut v5, bridge) = paired_inputs::i3d67_owned_pair_for_test("checked_division");
        check_v5(&v5, &bridge).expect("unaltered actual local-only requirements");
        {
            let endpoint = &mut v5.predecessor.predecessor.predecessor;
            let value = &mut endpoint.predecessor.product.definitions[0]
                .as_mut()
                .unwrap()
                .rows[0]
                .as_mut()
                .unwrap()
                .value;
            assert!(!value.unknown);
            assert!(value.entries.is_empty() && value.controls.is_empty());
            value.unknown = true;
            let value = &mut endpoint.overlay.definitions[0].rows[0].value;
            assert!(!value.unknown);
            value.unknown = true;
        }
        native_mismatch(check_v5(&v5, &bridge).unwrap_err());
    });
}
