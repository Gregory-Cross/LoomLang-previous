//! EI69 owning controls. Genuine text remains decisive in source_entry_tests;
//! facts altered here are explicitly labeled test-only endpoint contexts.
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

// Enumerate both actual EI80 application stages and then rebuild independent
// owners inside each control. Mutations at one occurrence cannot leak to another.
fn run_dispatches(test: impl Fn(crate::pcg::ids::DefId, Box<[u16]>) + Send + 'static) {
    run(move || {
        let (v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let mut sites = v4.i3d69_dispatch_occurrences_for_test();
        assert_eq!(sites.len(), 2, "both staged source applications");
        assert_eq!(sites[0].0, sites[1].0, "same complete source owner");
        sites.sort_by(|a, b| a.1.cmp(&b.1));
        assert_eq!(sites[0].1.as_ref(), &[] as &[u16]);
        assert_eq!(sites[1].1.as_ref(), &[0]);
        drop((v4, v5, bridge));
        for (owner, path) in sites {
            println!("EI84_CONTROL_SITE owner={owner:?} path={path:?}");
            test(owner, path);
        }
    });
}

fn canonical(
    v4: &EffectAuditedMonoCatProgram,
    v5: &Finalized,
    bridge: &ComparisonBridge,
) -> (Vec<u8>, Vec<u8>) {
    let view = V5View::new(v5, bridge);
    let mut meter = c::Meter::new(c::Limits::default());
    let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
    let mut left = v4.full_projection(&map, &mut meter).unwrap();
    let mut right = view.full_projection(&map, &mut meter).unwrap();
    let report = f::compare(&mut left, &mut right, &mut meter).unwrap();
    assert!(report.equivalent && report.canonical_equal);
    assert!(left.gaps.is_empty(), "{:?}", left.gaps);
    assert!(right.gaps.is_empty(), "{:?}", right.gaps);
    (
        left.canonical(&mut meter).unwrap().into_bytes(),
        right.canonical(&mut meter).unwrap().into_bytes(),
    )
}

#[test]
fn i3d69_actual_singleton_roles_reach_complete_phase() {
    run_dispatches(|owner, path| {
        let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let before = canonical(&v4, &v5, &bridge);
        assert_eq!(before.0, before.1);
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        assert_eq!(
            v4.i3d69_singleton_control_for_test(&map, owner, &path, "none", &mut meter)
                .unwrap(),
            [true; 5]
        );
        assert_eq!(canonical(&v4, &v5, &bridge), before);
    });
}

#[test]
fn i3d69_actual_equal_fact_singletons_reject_foreign_associations() {
    run_dispatches(|owner, path| {
        for (mutation, expected) in [
            ("foreign_owner", "singleton invocation occurrence"),
            ("source_path", "singleton invocation occurrence"),
            ("invocation_ordinal", "singleton invocation occurrence"),
            ("arm_ordinal", "singleton candidate ordinal"),
            ("body", "endpoint relation body"),
            ("body_path", "singleton body path"),
            ("predecessor", "singleton unrelated predecessor"),
            ("extra_candidate", "singleton resolved population"),
        ] {
            let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
            let before = canonical(&v4, &v5, &bridge);
            let view = V5View::new(&v5, &bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
            let error = v4
                .i3d69_singleton_control_for_test(&map, owner, &path, mutation, &mut meter)
                .unwrap_err();
            // The hook enters the named helper directly after a successful
            // baseline, excluding earlier snapshot/bridge rejection as oracle.
            let c::Error::DifferentUniverse(reason) = error else {
                panic!("{mutation}: {error:?}")
            };
            assert_eq!(reason, expected, "wrong boundary for {mutation}");
            println!("I3D69_NEGATIVE mutation={mutation} boundary={reason} equal_facts=true");
            let mut unchanged = view.full_projection(&map, &mut meter).unwrap();
            unchanged.sort(&mut meter).unwrap();
            assert_eq!(
                unchanged.canonical(&mut meter).unwrap().into_bytes(),
                before.1
            );
        }
    });
}

#[test]
fn i3d69_actual_coherent_redirect_still_requires_source_candidate() {
    run_dispatches(|owner, path| {
        let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        let error = v4
            .i3d69_singleton_control_for_test(
                &map,
                owner,
                &path,
                "coherent_target_redirect",
                &mut meter,
            )
            .unwrap_err();
        let c::Error::DifferentUniverse(reason) = error else {
            panic!("{error:?}")
        };
        assert_eq!(reason, "singleton candidate identity");
        println!(
            "I3D69_REDIRECT boundary={reason} source_selection_unchanged=true arm_body_endpoint_and_paths_coherent=true"
        );
    });
}

#[test]
fn i3d69_actual_singleton_extra_outcomes_remain_uncovered() {
    run_dispatches(|owner, path| {
        for mutation in [
            "region_outcome",
            "arm_outcome",
            "body_outcome",
            "wrapper_outcome",
        ] {
            let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
            let view = V5View::new(&v5, &bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
            let result = v4
                .i3d69_singleton_control_for_test(&map, owner, &path, mutation, &mut meter)
                .unwrap();
            assert_ne!(result, [true; 5], "{mutation} cannot disappear");
            let changed = match mutation {
                "region_outcome" => 1,
                "arm_outcome" => 2,
                "body_outcome" => 3,
                _ => 4,
            };
            assert!(
                !result[changed],
                "mutated role must remain uncovered: {mutation}"
            );
            println!("I3D69_OUTCOME mutation={mutation} helper_and_coverage={result:?}");
        }
    });
}

#[test]
fn i3d69_actual_singleton_alias_needs_unique_complete_phase_record() {
    run_dispatches(|owner, path| {
        let (v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let before = canonical(&v4, &v5, &bridge);
        let view = V5View::new(&v5, &bridge);
        for mutation in ["missing", "value", "channel", "duplicate"] {
            let mut meter = c::Meter::new(c::Limits::default());
            let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
            v4.i3d69_singleton_terminal_for_test(&map, owner, &path, mutation, &mut meter)
                .unwrap();
        }
        assert_eq!(
            canonical(&v4, &v5, &bridge),
            before,
            "both finalized owners survive terminal controls"
        );
    });
}

#[test]
fn i3d69_context_unknown_continuation_allows_entered_phase() {
    run_dispatches(|owner, path| {
        let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        assert_eq!(
            v4.i3d69_singleton_control_for_test(
                &map,
                owner,
                &path,
                "unknown_continuation_context",
                &mut meter
            )
            .unwrap(),
            [true; 5]
        );
        println!(
            "I3D69_CONTEXT case=unknown_continuation phase=MayExecute/Unknown target=Unknown/Unknown textual_result=false"
        );
    });
}

#[test]
fn i3d69_context_blocked_input_phase_differs_from_callee_entry() {
    run_dispatches(|owner, path| {
        let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        assert_eq!(
            v4.i3d69_singleton_control_for_test(
                &map,
                owner,
                &path,
                "blocked_input_context",
                &mut meter
            )
            .unwrap(),
            [true; 5]
        );
        println!(
            "I3D69_CONTEXT case=blocked_input phase=Unknown/MayContinue target=MayExecute/MayContinue textual_result=false"
        );
    });
}

#[test]
fn i3d69_new_meter_boundaries_preserve_spent_work_and_both_owners() {
    run_dispatches(|owner, path| {
        let (v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let before = canonical(&v4, &v5, &bridge);
        let identities = (
            v4.program_identity_bytes().to_vec(),
            v4.evidence_manifest_bytes().to_vec(),
            v4.aggregate_work(),
            v5.program_identity().to_vec(),
            v5.evidence_manifest().to_vec(),
            v5.readiness.work,
        );
        let scope = v5
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .clone();
        let live = scope.snapshot().live;
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        v4.i3d69_singleton_exact_operations_for_test(&map, owner, &path)
            .unwrap();
        for name in [
            "source_site",
            "candidate_identity",
            "dispatch_path",
            "alias_record",
        ] {
            v4.i3d69_singleton_refusal_for_test(&map, owner, &path, name)
                .unwrap();
        }
        assert_eq!(v4.program_identity_bytes(), identities.0);
        assert_eq!(v4.evidence_manifest_bytes(), identities.1);
        assert_eq!(v4.aggregate_work(), identities.2);
        assert_eq!(v5.program_identity(), identities.3);
        assert_eq!(v5.evidence_manifest(), identities.4);
        assert_eq!(v5.readiness.work, identities.5);
        assert_eq!(scope.snapshot().live, live);
        assert_eq!(canonical(&v4, &v5, &bridge), before);
    });
}

#[test]
fn i3d69_open_ordinary_population_stays_outside_singleton_rule() {
    run(|| {
        let (mut module, owner, [a, z], _) =
            crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::ordinary_declaration_multiplicity_fixture(0);
        // The original fixture manually patches a cached topology over opaque
        // constants. Construct two real Curry origins in the raw recipe instead,
        // then discard its cache before normal materialization reconstructs it.
        let eval = module.definitions[owner].root;
        let MonoCatNode::CatEval { closure, .. } = module.graph.nodes[eval] else {
            unreachable!()
        };
        let MonoCatNode::CatSelect {
            then_branch,
            else_branch,
            ..
        } = module.graph.nodes[closure]
        else {
            unreachable!()
        };
        for (node, target) in [(then_branch, a), (else_branch, z)] {
            assert_eq!(module.static_definition_targets[node], Some(target));
            module.graph.nodes[node] = MonoCatNode::CatCurry {
                func: target,
                captures: smallvec::smallvec![],
            };
            module.static_definition_targets[node] = None;
            module.definitions[target].kind = crate::pcg::module::DefinitionKind::Closure;
        }
        module.callable_topology = None;
        module.exports.push(owner);
        module.entry_point = Some(owner);
        let typed = paired_dimension_acquisition::typed_preserving_original(module);
        let mut observed = None;
        let (v4, _) = paired_inputs::finalize_v4(
            typed,
            &paired_inputs::ClaimRequest::NoExplicitClaims,
            crate::compiler::effect_preparation::EffectAuditPreparationBudgets::default(),
            &mut observed,
        )
        .expect("actual two-Curry V4 open-call finalization");
        assert!(paired_inputs::preparation_matches(
            &paired_inputs::OperationalProfile::selected(),
            &paired_inputs::ClaimRequest::NoExplicitClaims,
            &observed.unwrap()
        ));
        let before = (
            v4.program_identity_bytes().to_vec(),
            v4.evidence_manifest_bytes().to_vec(),
            v4.aggregate_work(),
        );
        v4.i3d69_open_population_for_test(&mut c::Meter::new(c::Limits::default()))
            .unwrap();
        assert_eq!(v4.program_identity_bytes(), before.0);
        assert_eq!(v4.evidence_manifest_bytes(), before.1);
        assert_eq!(v4.aggregate_work(), before.2);
        println!(
            "I3D69_POPULATION source_mode=two_curry_fixture ordinary_population=open route=V4 singleton_alias=false complete_phase_preserved=true v5_comparison=NOT_RUN"
        );
    });
}

#[test]
fn i3d70_body_target_only_redirect_reaches_source_target_check() {
    run_dispatches(|owner, path| {
        let (mut v4, v5, bridge) = source_entry_tests::i3d69_forward_call_pair_for_test();
        let before = canonical(&v4, &v5, &bridge);
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let map = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        let error = v4
            .i3d69_singleton_control_for_test(
                &map,
                owner,
                &path,
                "body_target_only_redirect",
                &mut meter,
            )
            .unwrap_err();
        let c::Error::DifferentUniverse(reason) = error else {
            panic!("{error:?}")
        };
        assert_eq!(reason, "singleton source target");
        let mut unchanged = view.full_projection(&map, &mut meter).unwrap();
        unchanged.sort(&mut meter).unwrap();
        assert_eq!(
            unchanged.canonical(&mut meter).unwrap().into_bytes(),
            before.1
        );
        println!(
            "I3D70_REDIRECT {}",
            serde_json::json!({
                "scope":"body_target_only", "boundary":reason,
                "generic_target_check_accepted":true, "source_and_arm_unchanged":true,
                "paths_unchanged":true,
            })
        );
    });
}
