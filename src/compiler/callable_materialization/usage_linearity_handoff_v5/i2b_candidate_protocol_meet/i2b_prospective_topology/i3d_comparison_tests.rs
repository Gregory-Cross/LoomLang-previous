//! Controlled, fixture-only I3-D route observation and failure-membership comparison.
//! A matching result here is one channel, never an equivalence certificate.

use super::comparison::{ComparisonBridge, V5View};
use super::*;
use crate::compiler::effect_resolution::operational_comparison as comparison;
use crate::compiler::effect_resolution::operational_comparison::Source as _;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;

type RouteError = (&'static str, String);

fn v4_route(
    module: MonoCatModule,
) -> std::result::Result<
    (
        crate::compiler::effect_resolution::EffectAuditedMonoCatProgram,
        ComparisonBridge,
    ),
    RouteError,
> {
    use crate::compiler::callable_materialization::CallableMaterialization;
    use crate::compiler::effect_preparation::{
        EffectAuditPreparationBudgets, EffectAuditPreparationSession,
    };
    use crate::compiler::effect_resolution::{
        EffectAuditFinalization, resolve_ea3d_outcome, resolve_ea3e,
    };

    // DefId is only a local join key for the same cloned raw fixture. The bridge
    // carries the exact historical identities minted by real V4 materialization.
    let ids = module
        .definitions
        .iter()
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    let typed = super::super::super::super::super::super::super::super::super::super::dimension_acquisition::typed_preserving_original(module);
    let materialized = CallableMaterialization::run(typed)
        .map_err(|e| ("CallableMaterialization", format!("{e:?}")))?;
    let topology = materialized.callable_topology();
    let definitions = ids
        .into_iter()
        .map(|id| {
            topology
                .canonical_definition_identity(id)
                .map(|identity| (id, identity.canonical_bytes().to_vec()))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(("V4.bridge", "missing canonical definition identity".into()))?;
    let bridge = ComparisonBridge {
        topology: topology.canonical_bytes().to_vec(),
        definitions,
    };
    let preparation = EffectAuditPreparationSession::begin(
        materialized,
        EffectAuditPreparationBudgets::default(),
    )
    .map_err(|e| ("EffectPreparation.begin", format!("{e:?}")))?;
    let outcome = preparation
        .resolve()
        .map_err(|e| ("EffectPreparation.resolve", format!("{e:?}")))?;
    let ea3d = resolve_ea3d_outcome(outcome).map_err(|e| ("EA-3D", format!("{e:?}")))?;
    let ea3e = resolve_ea3e(ea3d).map_err(|e| ("EA-3E", format!("{e:?}")))?;
    let finalized = EffectAuditFinalization::run(ea3e).map_err(|e| ("EA-4", format!("{e:?}")))?;
    Ok((finalized, bridge))
}

fn v5_route(
    module: MonoCatModule,
    ordinals: Vec<(DefId, u32)>,
) -> std::result::Result<Finalized, RouteError> {
    let typed = super::super::super::super::super::super::super::super::super::super::dimension_acquisition::typed_preserving_original(module);
    let mut p = PrivateI2paConstructionSessionV1::fixture(
        typed,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    p.derivation_profile = p.derivation_profile.with_invocation_v2();
    let candidate = match p.prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => commit_private_candidate(prepared),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            return Err((
                "P.prepare",
                format!("{:?}: {:?}", failure.stage, failure.error),
            ));
        }
    };
    let prepared = prepare_private_i3a_v3(candidate, Limits::default())
        .map_err(|f| ("I3-A", format!("{:?}: {:?}", f.stage, f.error)))?;
    let inputs = Inputs::begin(prepared, Limits::default())
        .map_err(|(_, e)| ("EA-inputs", format!("{e:?}")))?;
    let preparation = Preparation::begin(inputs, BoundRequest::NoExplicitClaims, Limits::default())
        .map_err(|f| ("EA-preparation", format!("{:?}", f.error)))?;
    let ea2 = preparation
        .build()
        .map_err(|f| ("EA-2.build", format!("{:?}: {:?}", f.phase, f.error)))?;
    let resolved = ea2
        .resolve(Limits::default())
        .map_err(|f| ("EA-3.resolve", format!("{:?}: {:?}", f.phase, f.error)))?;
    let endpoint = resolved
        .refine()
        .map_err(|f| ("EA-3E", format!("{:?}", f.error)))?;
    let a = endpoint
        .begin_finalization()
        .map_err(|f| ("EA-4-A", format!("{:?}", f.error)))?;
    let b = a
        .complete_behavior()
        .map_err(|f| ("EA-4-B", format!("{:?}", f.error)))?;
    b.finalize()
        .map_err(|f| ("EA-4-C", format!("{:?}", f.error)))
}

fn wrapping_control_source(option: bool) -> (MonoCatModule, Vec<(DefId, u32)>) {
    let (mut module, ordinals) =
        super::super::super::super::tests::traversal_source(option, true, false, false, false);
    // Keep the checked owner input; remove checked failure from both callbacks.
    for &(callback, _) in ordinals.iter().take(2) {
        let root = module.definitions[callback].root;
        let MonoCatNode::CatPrimitive { arity, .. } = module.graph.nodes[root] else {
            panic!("nonrecursive callback must be primitive")
        };
        module.graph.nodes[root] = MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64NegWrapping,
            arity,
        };
    }
    // RC1 R7 (D1, D's F1): keep the callback `CatSelect`, the structural
    // Decision the i3d67 decision-alias rows mutate, but point its second arm
    // at the first callback. The Closed callback use then names one distinct
    // owner, which D1's boundary does not block; the second callback stays an
    // uncalled definition.
    let (first, second) = (ordinals[0].0, ordinals[1].0);
    let references = module
        .graph
        .nodes
        .keys()
        .filter(|&node| module.static_definition_targets[node] == Some(second))
        .collect::<Vec<_>>();
    let [reference] = references.as_slice() else {
        panic!("the second callback has one static reference")
    };
    module.static_definition_targets[*reference] = Some(first);
    module.graph.nodes[*reference] = MonoCatNode::CatConstant("a-order-candidate".into());
    module.callable_topology = None;
    (module, ordinals)
}

fn route_observation<T>(case: &str, route: &str, result: &std::result::Result<T, RouteError>) {
    match result {
        Ok(_) => println!("I3D65_ROUTE case={case} route={route} state=finalized"),
        Err((stage, error)) => println!(
            "I3D65_ROUTE case={case} route={route} state=rejected stage={stage} error={error}"
        ),
    }
}

fn control_bits(source: &impl comparison::Source, role: u8, meter: &mut comparison::Meter) -> u8 {
    use crate::compiler::effect_audit::RecoverableFailureIdentity as Failure;
    let mut found = None;
    for index in 0..source.vertex_count(meter).unwrap() {
        let vertex = source.vertex(index, meter).unwrap();
        if vertex.role != role {
            continue;
        }
        assert!(found.is_none(), "duplicate control");
        assert!(!vertex.unknown);
        let tags = match vertex.cases {
            comparison::Cases::V4(cases) => cases
                .iter()
                .map(|case| match case {
                    Failure::IntegerOverflow => 1,
                    Failure::IntegerDivisionByZero => 2,
                    Failure::InvalidBounds => 3,
                    Failure::AllocationFailure => 4,
                })
                .collect::<Vec<_>>(),
            comparison::Cases::V5(tags) => tags.to_vec(),
        };
        assert!(tags.iter().all(|tag| (1..=4).contains(tag)));
        assert!(tags.windows(2).all(|pair| pair[0] < pair[1]));
        found = Some(tags.iter().fold(0, |bits, tag| bits | (1 << (tag - 1))));
    }
    found.expect("expected retained control")
}

#[test]
fn i3d65_corrected_routes_compare_borrowed_callable_and_control_membership() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            // Independent expected membership: (control role, failure bits).
            // Bit 0 is IntegerOverflow; bit 3 is AllocationFailure.
            let mut corpus = vec![(
                "empty",
                MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                vec![],
                None,
            )];
            for with_caller in [false, true] {
                let (module, ordinals) =
                    super::super::tests::checked_cycle_source(with_caller);
                corpus.push((
                    if with_caller { "checked_cycle_with_caller" } else { "checked_cycle" },
                    module,
                    ordinals,
                    None,
                ));
            }
            for option in [true, false] {
                // RC1 R6 (D1): the single-owner recursive traversal.
                let (module, ordinals) = super::super::super::super::tests::traversal_source(
                    option, false, true, false, false,
                );
                corpus.push((
                    if option { "recursive_option" } else { "recursive_vector" },
                    module,
                    ordinals,
                    Some(if option { (1, 1) } else { (2, 9) }),
                ));
                let (module, ordinals) = wrapping_control_source(option);
                corpus.push((
                    if option { "wrapping_option" } else { "wrapping_vector" },
                    module,
                    ordinals,
                    Some(if option { (1, 0) } else { (2, 8) }),
                ));
            }

            for (case, module, ordinals, expected_control) in corpus {
                let expected_definitions = ordinals.len();
                // Each route consumes only its own copy of the raw fixture. Neither
                // final owner nor its semantic projection is input to the other.
                let v4_result = v4_route(module.clone());
                let v5_result = v5_route(module, ordinals);
                route_observation(case, "V4", &v4_result);
                route_observation(case, "V5", &v5_result);
                let (v4, bridge) = v4_result
                    .unwrap_or_else(|e| panic!("{case}: V4 route rejected at {}: {}", e.0, e.1));
                let v5 = v5_result
                    .unwrap_or_else(|e| panic!("{case}: V5 route rejected at {}: {}", e.0, e.1));
                assert_eq!(v4.definition_binding_count(), expected_definitions);
                assert_eq!(v5.core.bindings.len(), expected_definitions);

                let v4_program = v4.program_identity_bytes().to_vec();
                let v4_manifest = v4.evidence_manifest_bytes().to_vec();
                let v4_work = v4.aggregate_work();
                let v5_program = v5.program_identity().to_vec();
                let v5_manifest = v5.evidence_manifest().to_vec();
                let v5_work = v5.readiness.work;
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
                let mut meter = comparison::Meter::new(comparison::Limits::default());
                let report = comparison::compare_failure_membership(&v4, &view, &mut meter)
                    .unwrap_or_else(|e| panic!("{case}: membership comparison interrupted: {e:?}"));
                println!(
                    "I3D65_MEMBERSHIP case={case} callables={} controls={} compared={} differences={} comparison=MEMBERSHIP_ONLY",
                    report.callables, report.controls, report.compared_pairs, report.differences,
                );
                assert_eq!(report.callables, expected_definitions);
                assert_eq!(report.compared_pairs, report.callables + report.controls);
                assert_eq!(report.differences, 0, "{case}: membership-only agreement");
                assert!(report.first.is_none());
                if let Some((role, bits)) = expected_control {
                    assert_eq!(report.controls, 1, "{case}: exact control census");
                    let left = control_bits(&v4, role, &mut meter);
                    let right = control_bits(&view, role, &mut meter);
                    assert_eq!((left, right), (bits, bits), "{case}: independently expected control cases");
                    println!("I3D65_CONTROL case={case} role={role} v4_known={left} v5_known={right} v4_unknown=false v5_unknown=false");
                }

                // A refused comparison borrows the same immediate final owners;
                // it neither rolls them back nor changes their stage accounts.
                let mut denied = comparison::Limits::default();
                denied.channels[0] = 0;
                let mut refused = comparison::Meter::new(denied);
                assert!(matches!(comparison::compare_failure_membership(&v4, &view, &mut refused),
                    Err(comparison::Error::Interrupted(comparison::Resource::SourceBytes))));
                assert_eq!(refused.aggregate,0);

                assert_eq!(v4.program_identity_bytes(), v4_program);
                assert_eq!(v4.evidence_manifest_bytes(), v4_manifest);
                assert_eq!(v4.aggregate_work(), v4_work);
                assert_eq!(v5.program_identity(), v5_program);
                assert_eq!(v5.evidence_manifest(), v5_manifest);
                assert_eq!(v5.readiness.work, v5_work);
                assert_eq!(scope.snapshot().live, live);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[path = "i3d_paired_inputs.rs"]
pub(super) mod paired_inputs;

use super::super::super::super::super::super::super::super::super::super::dimension_acquisition as paired_dimension_acquisition;

#[path = "i3d_full_comparison_tests.rs"]
mod full_comparison_tests;
#[path = "native_mutation_tests.rs"]
mod native_mutation_tests;
#[path = "i3d_requirement_source_tests.rs"]
mod requirement_source_tests;

#[test]
fn i3d66_same_request_routes_observe_preparation_and_expanded_corpus() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(full_comparison_tests::run_corpus)
        .unwrap()
        .join()
        .unwrap();
}

#[path = "endpoint_provenance_tests.rs"]
mod endpoint_provenance_tests;

#[path = "endpoint_provenance_extension_tests.rs"]
mod endpoint_provenance_extension_tests;

#[path = "decision_alias_tests.rs"]
mod decision_alias_tests;

#[path = "i3d_callable_coverage_tests.rs"]
mod callable_coverage_tests;
#[path = "i3d_locality_coverage_tests.rs"]
mod locality_coverage_tests;
#[path = "i3d_source_entry_tests.rs"]
mod source_entry_tests;

#[path = "i3d69_singleton_dispatch_tests.rs"]
mod singleton_dispatch_tests;

#[path = "i3d71_recursive_dispatch_tests.rs"]
mod recursive_dispatch_tests;
