//! Independently acquired typed owners: genuine text and a real-inferred fixture.
//! Source mode, initializer-entry family and invocation compatibility stay explicit.
//! Route rejection, interrupted comparison and unequal comparison remain distinct.
use super::*;
use crate::compiler::effect_preparation::EffectAuditPreparationBudgets;
use crate::compiler::effect_resolution::EffectAuditedMonoCatProgram;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use paired_inputs::{ClaimRequest, OperationalProfile, PreparationObservation};

struct TextualCase<'a> {
    name: &'static str,
    path: &'a str,
    text: &'static str,
    sha256: &'static str,
}

const TEXTUAL: [TextualCase<'static>; 2] = [
    TextualCase {
        name: "textual_source_scalar",
        path: "tools/tests/semantic_boundary/textual_source_scalar.loom",
        text: "fn{main, {}, 42}\n",
        sha256: "ca8acd4a5f360dfca0ed287f9f909e665bb6d0d20d4a9915815ab1b77d6d2d9a",
    },
    TextualCase {
        name: "forward_call",
        path: "tests/fixtures/lir/forward_call.loom",
        text: "fn{main, {x},\n    forward_target{x, 2}}\n\nfn{forward_target, {a, b},\n    add{a, b}}\n",
        sha256: "3cd6a773f5e1e3db8a6a24d70b0c835bd8c64625e900b787f8e29b7d91f689eb",
    },
];

fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}

fn ei77_recursive_text(two_arguments: bool) -> SemanticallyTypedMonoCatProgram {
    if !two_arguments {
        return typed_text(&TextualCase {
        name: "recursive_factorial", path: "tests/fixtures/lir/recursive_factorial.loom",
        text: "fn{factorial_recursive, {n},\n    if{eq{n, 0},\n       1,\n       mul{n, factorial_recursive{sub{n, 1}}}\n    }\n}\n",
        sha256: "bytes checked directly by typed_text",
    }).unwrap();
    }
    const SOURCE: &str = "fn{main, {n},\n    sum{n, 0}}\n\nfn{sum, {a, acc},\n    if{eq{a, 0}, acc, add{a, sum{sub{a, 1}, acc}}}}\n";
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "loom_ei77_ar3_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    // create_dir refuses an existing directory; cleanup owns only this fixture.
    std::fs::create_dir(&directory).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, SOURCE).unwrap();
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context())
        .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), SOURCE.as_bytes());
    let typed = semantic_signature::derive(EvidenceErasedMonoCatProgram::validate(parsed).unwrap())
        .unwrap();
    assert_source_context(typed.module()).unwrap();
    typed
}

#[test]
fn ei77_textual_self_call_has_count_and_owned_source_results() {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{AuthorityObservationV1, AuthorityObservationFailureV1, AuthorityWorkV1};
    use std::{cell::Cell, rc::Rc};
    // EI80 successor coverage. Historical EI77/78 receipts retain their old
    // dispositions; the adopted source denotation now uses declared entries.
    for two_arguments in [false, true] {
        let typed = ei77_recursive_text(two_arguments);
        let module = typed.module();
        let checked = crate::compiler::source_entry_transport::reconstruct_local(module).unwrap();
        let mut selected = Vec::new();
        for application in &module.source_applications {
            let Some(entry_id) = module.source_entry_references.get(&application.reference) else {
                continue;
            };
            let entry = &module.source_entries[entry_id];
            if application.source_owner != entry.source_binder {
                continue;
            }
            let count = if two_arguments { 2 } else { 1 };
            assert_eq!(entry.parameter_binders.len(), count);
            assert_eq!(entry.stages.len(), count);
            assert_eq!(application.actuals.len(), count);
            assert_eq!(application.stage_calls.len(), count);
            let owner = entry.stages.last().unwrap().helper;
            let definition = &module.definitions[owner];
            let body = module
                .projection_bodies
                .body(module, owner)
                .unwrap()
                .unwrap();
            assert_eq!(body.root(), definition.root);
            assert!(body.result(application.reference).is_some());
            assert_eq!(
                module.static_definition_targets[application.reference],
                Some(*entry_id)
            );
            let mut previous = application.reference;
            for (ordinal, (&actual, &stage)) in application
                .actuals
                .iter()
                .zip(application.stage_calls.iter())
                .enumerate()
            {
                assert!(body.result(stage).is_some());
                let MonoCatNode::CatEval { closure, arguments } = &module.graph.nodes[stage] else {
                    panic!("source stage must be an actual Eval");
                };
                assert_eq!(*closure, previous);
                assert_eq!(arguments.as_slice(), &[actual]);
                assert_eq!(module.graph.application_argument_counts[stage], Some(1));
                assert_eq!(
                    checked.calls.get(&stage),
                    Some(&entry.stages[ordinal].helper)
                );
                previous = stage;
            }
            println!(
                "EI80_SUCCESSOR_ARGUMENTS predecessor=EI77 case={} source_actual_count={count} generated_stage_count={count} stage_arity=1 owner_parameters={}",
                if two_arguments {
                    "AR3_sum"
                } else {
                    "AR2_factorial"
                },
                definition.user_parameter_count
            );
            // A captured input does not disqualify a genuine scalar output.
            // Retain the producer-owned output and exact observation/refusal
            // checks; never substitute a callable domain or projected shape.
            for &argument in application.actuals.iter() {
                assert!(
                    module
                        .node_semantic_signatures
                        .get(argument)
                        .and_then(|v| *v)
                        .is_none()
                );
                let expected = body.source_result(argument).unwrap();
                assert!(matches!(
                    module.callable_signatures.objects[expected],
                    crate::pcg::callable_signature::SemanticObject::I64
                ));
                assert_eq!(
                    source_argument_result_observed(
                        module,
                        owner,
                        argument,
                        true,
                        &AuthorityObservationV1::disabled()
                    )
                    .unwrap(),
                    expected
                );
                // Independent operation operands: one signature probe, body-map
                // bound, result-map bound; body/definition/result are three records.
                let operations =
                    1 + module.projection_bodies.lookup_work() + body.result_lookup_work();
                for (work, limit) in [
                    (AuthorityWorkV1::Operation, operations),
                    (AuthorityWorkV1::RecordVisit, 3),
                ] {
                    for allowed in [limit, limit - 1] {
                        let spent = Rc::new(Cell::new(0usize));
                        let captured = Rc::clone(&spent);
                        let observer = AuthorityObservationV1::new(move |kind, amount| {
                            if kind == work {
                                if captured.get() + amount > allowed {
                                    return Err(AuthorityObservationFailureV1::Limit {
                                        resource: "EI77 source result",
                                        limit: allowed,
                                    });
                                }
                                captured.set(captured.get() + amount);
                            }
                            Ok(())
                        });
                        let actual = source_argument_result_observed(
                            module, owner, argument, true, &observer,
                        );
                        if allowed == limit {
                            assert_eq!(actual.unwrap(), expected);
                            assert_eq!(spent.get(), limit);
                        } else {
                            assert!(observer.failure().is_some());
                            assert!(matches!(
                                actual,
                                Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                            ));
                            let retained = spent.get();
                            assert_eq!(
                                source_argument_result_observed(
                                    module, owner, argument, true, &observer
                                ),
                                Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                            );
                            assert_eq!(spent.get(), retained);
                        }
                    }
                }
                assert_eq!(
                    source_argument_result_observed(
                        module,
                        DefId::from_u32(9999),
                        argument,
                        true,
                        &AuthorityObservationV1::disabled()
                    ),
                    Err(I2bDTopologyError::MalformedArgumentAuthority)
                );
                assert_eq!(
                    source_argument_result_observed(
                        module,
                        owner,
                        MonoCatId::from_u32(9999),
                        true,
                        &AuthorityObservationV1::disabled()
                    ),
                    Err(I2bDTopologyError::MalformedArgumentAuthority)
                );
                assert_eq!(
                    source_argument_result_observed(
                        module,
                        owner,
                        argument,
                        false,
                        &AuthorityObservationV1::disabled()
                    ),
                    Err(I2bDTopologyError::MalformedArgumentAuthority)
                );
            }
            selected.push((owner, application.source));
        }
        assert_eq!(
            selected.len(),
            1,
            "must inspect the actual textual self application"
        );
    }
}

#[test]
fn ei77_recursive_texts_preserve_exact_entry_dispositions_and_custody() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            for two_arguments in [false, true] {
                let label = if two_arguments { "AR3_sum" } else { "AR2_factorial" };
                let source = ei77_recursive_text(two_arguments);
                let original = source.module().clone();
                let original_structures = source.structures().clone();
                let mut session = selected_entry(source, None);
                if two_arguments { semantic_test_budget(&mut session); }
                println!("EI80_SUCCESSOR_BUDGET case={label} default={} limits={:?}", !two_arguments, session.limits);
                match session.prepare() {
                    PrivateI2paPrepareResultV1::Prepared(prepared) => {
                        assert!(semantic_authority_parts_preserved_for_test(
                            &original, &original_structures,
                            prepared.source.module(), prepared.source.structures(),
                        ));
                        assert_eq!(prepared.source.module().projection_bodies, original.projection_bodies);
                        assert!(prepared.source.module().graph.application_argument_counts.iter()
                            .eq(original.graph.application_argument_counts.iter()));
                        println!("EI80_SUCCESSOR_ADMISSION predecessor=EI77 case={label} source=production_text profile=EntryV1 compatibility=V2 P.prepare=Prepared stack=64MiB execution=NOT_RUN");
                    }
                    PrivateI2paPrepareResultV1::Rejected(failure) => {
                        assert!(semantic_authority_parts_preserved_for_test(
                            &original, &original_structures,
                            failure.source.module(), failure.source.structures(),
                        ));
                        panic!("EI80 successor {label} must prepare; stage={:?} error={:?}",
                            failure.stage, failure.error);
                    }
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

fn typed_text(
    case: &TextualCase<'_>,
) -> std::result::Result<SemanticallyTypedMonoCatProgram, RouteError> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(case.path);
    let check_bytes = || -> std::result::Result<(), RouteError> {
        let actual = std::fs::read(&path).map_err(|e| ("Source.read", format!("{e:?}")))?;
        if actual != case.text.as_bytes() {
            return Err(("Source.pin", "fixed textual corpus bytes changed".into()));
        }
        Ok(())
    };
    check_bytes()?;
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(
            path.to_str()
                .ok_or(("Source.path", "non-UTF-8 source path".into()))?,
            context(),
        )
        .map_err(|e| ("Source.link", format!("{e:#}")))?;
    check_bytes()?;
    assert_source_context(parsed.module())?;
    let erased = EvidenceErasedMonoCatProgram::validate(parsed)
        .map_err(|e| ("Source.evidence-erasure", format!("{e:?}")))?;
    // Ordinary semantic derivation; no validate_existing or fixture re-entry.
    let typed = semantic_signature::derive(erased)
        .map_err(|e| ("Source.semantic-derive", format!("{e:#}")))?;
    assert_source_context(typed.module())?;
    assert!(typed.module().callable_topology.is_none());
    Ok(typed)
}

fn assert_source_context(module: &MonoCatModule) -> std::result::Result<(), RouteError> {
    if !module.has_source_declaration_authority()
        || module.source_identity_context.as_ref() != Some(&context())
    {
        return Err(("Source.context", "missing or changed source context".into()));
    }
    independently_validate_module_source_authority(module)
        .map(|_| ())
        .map_err(|e| ("Source.authority", format!("{e:?}")))
}

/// The local DefId bridge is justified before either materializer runs. Names
/// never select declarations. Both text acquisitions use the same exact bytes,
/// source context and real semantic producer, and retain matching local joins.
fn check_typed_join(
    left: &SemanticallyTypedMonoCatProgram,
    right: &SemanticallyTypedMonoCatProgram,
) {
    let a = left.module();
    let b = right.module();
    assert_eq!(a.source_identity_context, b.source_identity_context);
    assert_eq!(a.exports, b.exports);
    assert_eq!(a.entry_point, b.entry_point);
    assert_eq!(
        a.iterate_semantic_authorities.default_value(),
        b.iterate_semantic_authorities.default_value()
    );
    assert!(
        a.iterate_semantic_authorities
            .iter()
            .eq(b.iterate_semantic_authorities.iter())
    );
    assert!(a.graph.nodes.iter().eq(b.graph.nodes.iter()));
    assert!(
        a.node_semantic_signatures
            .iter()
            .eq(b.node_semantic_signatures.iter())
    );
    assert!(
        a.callable_signatures
            .by_definition
            .iter()
            .eq(b.callable_signatures.by_definition.iter())
    );
    assert_eq!(a.definitions.len(), b.definitions.len());
    for ((ai, ad), (bi, bd)) in a.definitions.iter().zip(b.definitions.iter()) {
        assert_eq!(
            (ai, ad.root, ad.kind, ad.user_parameter_count),
            (bi, bd.root, bd.kind, bd.user_parameter_count)
        );
        assert_eq!(
            a.source_declaration_identity_bytes(ai),
            b.source_declaration_identity_bytes(bi)
        );
        assert_eq!(
            a.source_unit_identity_bytes(ai),
            b.source_unit_identity_bytes(bi)
        );
        assert_eq!(
            a.source_bound_authority_bytes(ai),
            b.source_bound_authority_bytes(bi)
        );
        assert_eq!(
            a.source_binding_scope_identity_bytes(ai),
            b.source_binding_scope_identity_bytes(bi)
        );
        assert_eq!(
            a.source_executable_identity_bytes(ai),
            b.source_executable_identity_bytes(bi)
        );
        assert_eq!(
            a.source_specialization_identity_bytes(ai),
            b.source_specialization_identity_bytes(bi)
        );
    }
}

/// A finite test-local caller budget for semantic route coverage. This does
/// not change production defaults, the fixed predecessor reservation ceiling,
/// the canonical record peak limit, or any allocation/accounting operation.
/// Since LIMITS-DEFAULTS-32X the default budget admits the EI80 Tail, NonTail,
/// ExternalResidual and InternalResidual subjects; Mixed still exercises a
/// default-budget refusal, at the unchanged predecessor admission reservation.
/// The EI40 bracket pins the former I2-P-A limit struct only, and its stale
/// chain-23 assertion fails first, so it establishes neither former refusal.
fn semantic_test_budget(session: &mut PrivateI2paConstructionSessionV1) {
    session.limits.source_canonical_bytes = 1_073_741_824;
    session.limits.canonical_output_bytes = 1_073_741_824;
    session.limits.canonical_ordering_work = 1_073_741_824;
    session.limits.reconstruction_work = 1_073_741_824;
    session.limits.aggregate_work = 4_294_967_296;
}

fn selected_entry(
    source: SemanticallyTypedMonoCatProgram,
    fixture_ordinals: Option<Vec<(DefId, u32)>>,
) -> PrivateI2paConstructionSessionV1 {
    let mut session = match fixture_ordinals {
        None => {
            let session = PrivateI2paConstructionSessionV1::entry(source);
            assert!(matches!(
                &session.source_mode,
                PrivateI2paSourceModeV1::Production
            ));
            session
        }
        Some(ordinals) => {
            let mut session = PrivateI2paConstructionSessionV1::fixture(
                source,
                ordinals.into_iter().collect(),
                I2paLimitsV1::default(),
                None,
            );
            session.derivation_profile =
                paired_dimension_acquisition::complete::SelectedProfile::entry();
            assert!(matches!(
                &session.source_mode,
                PrivateI2paSourceModeV1::Fixture(_)
            ));
            session
        }
    };
    session.derivation_profile = session.derivation_profile.with_invocation_v2();
    assert_eq!(
        session.derivation_profile.mode(),
        EntryDerivationModeV1::EntryV1
    );
    assert_eq!(
        session.derivation_profile.meet_rule(),
        InvocationCompatibilityRule::V2
    );
    session
}

fn retained_relationship(case: &str, v5: &Finalized) -> ([usize; 7], usize) {
    let ea2 = &v5
        .predecessor
        .predecessor
        .predecessor
        .predecessor
        .predecessor;
    let candidate = &ea2.preparation.inputs.predecessor.candidate;
    let occurrences = &candidate.behavior_witness.occurrences;
    let mut kinds = [0usize; 7];
    for row in occurrences.iter() {
        let tag = row.kind.tag();
        assert!((1..=7).contains(&tag));
        kinds[usize::from(tag - 1)] += 1;
    }
    let ordinary = occurrences
        .iter()
        .filter(|row| row.kind == CallableLanguageCallSiteKindV5::OrdinaryIndirectEval)
        .count();
    let initializer = ea2
        .definitions
        .iter()
        .flat_map(|d| d.records.iter())
        .filter(|row| {
            matches!(
                row.symbolic,
                Symbolic::Call {
                    role: CallRole::InitializerEntry,
                    ..
                }
            )
        })
        .count();
    println!(
        "I3D68_RELATION case={case} ordinary_indirect_eval={ordinary} initializer_entries={initializer}"
    );
    match case {
        "textual_source_scalar" => assert!(occurrences.is_empty()),
        "forward_call" => assert!(
            ordinary > 0,
            "forward_call must retain an actual ordinary Eval"
        ),
        "real_inferred_initializer_entry" => {
            assert!(initializer > 0, "distinct initializer entry role")
        }
        _ => unreachable!(),
    }
    (kinds, initializer)
}

fn compare_finalized(
    case: &str,
    v4: &EffectAuditedMonoCatProgram,
    v5: &Finalized,
    bridge: &ComparisonBridge,
) -> c::Result<f::FullReport> {
    let view = V5View::new(v5, bridge);
    let mut meter = c::Meter::new(c::Limits::default());
    let membership = c::compare_failure_membership(v4, &view, &mut meter)?;
    let relation = f::Correspondence::from_v5(&view, &mut meter)?;
    let mut left = v4.full_projection(&relation, &mut meter)?;
    let mut right = view.full_projection(&relation, &mut meter)?;
    for (route, projection) in [("V4", &left), ("V5", &right)] {
        for gap in &projection.gaps {
            println!(
                "I3D68_GAP case={case} route={route} channel={:?} key={:?} reason={}",
                gap.channel, gap.key, gap.reason
            );
            println!(
                "I3D68_GAP_SUMMARY {}",
                serde_json::json!({
                    "case":case,"route":route,"channel":format!("{:?}",gap.channel),
                    "reason":gap.reason,"key_bytes":gap.key.len()
                })
            );
        }
    }
    // EI69 closes the four entered singleton roles through the exact caller
    // phase. The accepted EI68 package preserves the preceding four-gap result.
    assert!(left.gaps.is_empty() && right.gaps.is_empty());
    let report = f::compare(&mut left, &mut right, &mut meter)?;
    assert_eq!(
        report.differences[f::Channel::Membership as usize],
        membership.differences
    );
    for route in 0..2 {
        assert_eq!(
            report.counts[route][f::Channel::Definitions as usize],
            membership.callables
        );
        assert_eq!(
            report.counts[route][f::Channel::Membership as usize],
            membership.compared_pairs
        );
    }
    for channel in f::Channel::ALL {
        println!(
            "I3D68_CHANNEL case={case} channel={channel:?} left={} right={} differences={}",
            report.counts[0][channel as usize],
            report.counts[1][channel as usize],
            report.differences[channel as usize]
        );
        if report.differences[channel as usize] != 0 {
            let keys = left
                .records
                .iter()
                .chain(right.records.iter())
                .filter(|r| r.channel == channel)
                .map(|r| r.key.as_slice())
                .collect::<std::collections::BTreeSet<_>>();
            for key in keys {
                let a = left
                    .records
                    .iter()
                    .find(|r| r.channel == channel && r.key == key);
                let b = right
                    .records
                    .iter()
                    .find(|r| r.channel == channel && r.key == key);
                let av = a.map(|r| r.value.as_slice());
                let bv = b.map(|r| r.value.as_slice());
                if av != bv {
                    println!(
                        "I3D68_CHANNEL_WITNESS case={case} channel={channel:?} key={key:?} v4={av:?} v5={bv:?}"
                    );
                    break;
                }
            }
        }
    }
    // Actual read-only refusal, with the owners still held by the caller.
    let mut limits = c::Limits::default();
    limits.channels[0] = 0;
    let mut refused = c::Meter::new(limits);
    assert!(matches!(
        v4.full_projection(&relation, &mut refused),
        Err(c::Error::Interrupted(c::Resource::SourceBytes))
    ));
    assert_eq!(refused.aggregate, 0);
    Ok(report)
}

fn run_pair(
    case: &str,
    source_mode: &str,
    left: std::result::Result<SemanticallyTypedMonoCatProgram, RouteError>,
    right: std::result::Result<SemanticallyTypedMonoCatProgram, RouteError>,
    fixture_ordinals: Option<Vec<(DefId, u32)>>,
) -> Option<f::FullReport> {
    let prefix = if fixture_ordinals.is_some() {
        "I3D68_ENTRY"
    } else {
        "I3D68_SOURCE"
    };
    let definition_count = if let (Ok(a), Ok(b)) = (&left, &right) {
        check_typed_join(a, b);
        Some(a.module().definitions.len())
    } else {
        None
    };
    let profile = OperationalProfile::selected();
    let claims = ClaimRequest::NoExplicitClaims;
    let mut a_preparation: Option<PreparationObservation> = None;
    let mut b_preparation: Option<PreparationObservation> = None;
    let left = left.and_then(|typed| {
        paired_inputs::finalize_v4(
            typed,
            &claims,
            EffectAuditPreparationBudgets::default(),
            &mut a_preparation,
        )
    });
    let right = right.and_then(|typed| {
        paired_inputs::finalize_v5(
            selected_entry(typed, fixture_ordinals),
            &claims,
            Limits::default(),
            &mut b_preparation,
        )
    });
    for (route, error) in [("V4", left.as_ref().err()), ("V5", right.as_ref().err())] {
        println!(
            "I3D68_ROUTE case={case} source_mode={source_mode} derivation=EntryV1 compatibility=V2 route={route} error={error:?}"
        );
    }
    let relationship = right
        .as_ref()
        .ok()
        .map(|v5| retained_relationship(case, v5));
    let mut binding_error = None;
    for (route, actual) in [("V4", &a_preparation), ("V5", &b_preparation)] {
        if let Some(actual) = actual {
            if !paired_inputs::preparation_matches(&profile, &claims, actual) {
                binding_error = Some(format!("{route} preparation differs from request"));
            }
        }
    }
    if let (Ok(_), Ok(_)) = (&left, &right) {
        if a_preparation.is_none() || a_preparation != b_preparation {
            binding_error = Some("finalized preparation inputs differ".into());
        }
    }
    if binding_error.is_some() || left.is_err() || right.is_err() {
        println!(
            "{prefix} {}",
            serde_json::json!({
                "case":case, "source_mode":source_mode, "derivation":"EntryV1", "compatibility":"V2",
                "entry_family":"EntryV1", "invocation_compatibility":"V2",
                "call_kind_counts":relationship.map(|r| r.0), "initializer_entries":relationship.map(|r| r.1),
                "state":"not_run", "v4_error":left.as_ref().err(), "v5_error":right.as_ref().err(),
                "binding_error":binding_error, "counts":null, "differences":null, "gaps":null,
                "canonical_equal":null, "equivalent":null
            })
        );
        assert!(binding_error.is_none(), "actual input binding must agree");
        return None;
    }
    let (v4, bridge) = left.unwrap();
    let v5 = right.unwrap();
    let expected = definition_count.expect("independent typed input join");
    assert_eq!(v4.definition_binding_count(), expected);
    assert_eq!(v5.core.bindings.len(), expected);
    let v4_before = (
        v4.program_identity_bytes().to_vec(),
        v4.evidence_manifest_bytes().to_vec(),
        v4.aggregate_work(),
    );
    let v5_before = (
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
    let result = compare_finalized(case, &v4, &v5, &bridge);
    assert_eq!(v4.program_identity_bytes(), v4_before.0);
    assert_eq!(v4.evidence_manifest_bytes(), v4_before.1);
    assert_eq!(v4.aggregate_work(), v4_before.2);
    assert_eq!(v5.program_identity(), v5_before.0);
    assert_eq!(v5.evidence_manifest(), v5_before.1);
    assert_eq!(v5.readiness.work, v5_before.2);
    assert_eq!(scope.snapshot().live, live);
    match result {
        Ok(report) => {
            println!(
                "{prefix} {}",
                serde_json::json!({
                    "case":case, "source_mode":source_mode, "derivation":"EntryV1", "compatibility":"V2",
                    "entry_family":"EntryV1", "invocation_compatibility":"V2",
                    "call_kind_counts":relationship.map(|r| r.0), "initializer_entries":relationship.map(|r| r.1),
                    "v4_error":null, "v5_error":null, "binding_error":null,
                    "state":"compared", "counts":report.counts, "differences":report.differences,
                    "gaps":report.gaps, "canonical_equal":report.canonical_equal,
                    "equivalent":report.equivalent, "reason":null
                })
            );
            Some(report)
        }
        Err(error) => {
            println!(
                "{prefix} {}",
                serde_json::json!({
                    "case":case, "source_mode":source_mode, "derivation":"EntryV1", "compatibility":"V2",
                    "entry_family":"EntryV1", "invocation_compatibility":"V2",
                    "call_kind_counts":relationship.map(|r| r.0), "initializer_entries":relationship.map(|r| r.1),
                    "v4_error":null, "v5_error":null, "binding_error":null,
                    "state":"interrupted", "counts":null, "differences":null, "gaps":null,
                    "canonical_equal":null, "equivalent":null, "reason":format!("{error:?}")
                })
            );
            None
        }
    }
}

#[test]
fn i3d68_genuine_textual_entry_pairs_reach_full_comparison() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let mut reports = Vec::new();
            for case in &TEXTUAL {
                println!(
                    "I3D68_SOURCE_INPUT case={} source={} sha256={} context={:?}",
                    case.name,
                    case.path,
                    case.sha256,
                    context()
                );
                // These are two linker/erasure/derivation executions. Neither owner
                // is recovered from, cloned from, or rewritten out of the other.
                let left = typed_text(case);
                let right = typed_text(case);
                reports.push((
                    case.name,
                    run_pair(case.name, "production_source", left, right, None),
                ));
            }
            assert_eq!(reports.len(), 2);
            for (case, report) in reports {
                let report = report
                    .unwrap_or_else(|| panic!("{case}: finalized comparison was not reached"));
                assert_eq!(report.differences, [0; 15]);
                assert_eq!(report.counts[0], report.counts[1]);
                assert!(report.canonical_equal);
                assert_eq!(report.gaps, [0, 0]);
                assert!(report.equivalent);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn i3d68_real_inferred_initializer_entry_reports_actual_full_comparison() {
    std::thread::Builder::new().stack_size(512 * 1024).spawn(|| {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::tests::entry_v1_real_direct_source;
        let (left, left_ordinals, left_initializer, _) = entry_v1_real_direct_source(1, false);
        let (right, right_ordinals, right_initializer, _) = entry_v1_real_direct_source(1, false);
        assert_eq!(left_ordinals, right_ordinals);
        assert_eq!(left_initializer, right_initializer);
        for source in [&left, &right] {
            assert!(!source.module().has_source_declaration_authority());
            assert!(source.module().source_identity_context.is_none());
            assert!(source.initializer_entry(left_initializer).is_some());
            assert!(source.module().callable_signatures.by_definition[left_initializer].is_none());
        }
        println!("I3D68_SOURCE_INPUT case=real_inferred_initializer_entry source=existing_real_inference_fixture source_mode=fixture_ordinals derivation=EntryV1 compatibility=V2");
        // Pin the now-observed finalized result; an arbitrary earlier rejection
        // cannot satisfy this positive initializer control.
        let report = run_pair("real_inferred_initializer_entry", "fixture_ordinals_real_inference",
            Ok(left), Ok(right), Some(right_ordinals)).expect("initializer finalized comparison");
        assert_eq!(report.differences, [0; 15]);
        assert_eq!(report.counts[0], report.counts[1]);
        assert_eq!(report.gaps, [0, 0]);
        assert!(report.canonical_equal && report.equivalent);
    }).unwrap().join().unwrap();
}

/// EI69 controls reuse the genuine textual route and its two independent
/// acquisitions. Mutations performed by controls are labeled after finalization.
pub(super) fn i3d69_forward_call_pair_for_test()
-> (EffectAuditedMonoCatProgram, Finalized, ComparisonBridge) {
    let case = &TEXTUAL[1];
    assert_eq!(case.name, "forward_call");
    let left = typed_text(case).expect("independent V4 textual acquisition");
    let right = typed_text(case).expect("independent V5 textual acquisition");
    check_typed_join(&left, &right);
    let count = left.module().definitions.len();
    let profile = OperationalProfile::selected();
    let claims = ClaimRequest::NoExplicitClaims;
    let mut a = None;
    let mut b = None;
    let (v4, bridge) = paired_inputs::finalize_v4(
        left,
        &claims,
        EffectAuditPreparationBudgets::default(),
        &mut a,
    )
    .expect("actual V4 textual finalization");
    let v5 = paired_inputs::finalize_v5(
        selected_entry(right, None),
        &claims,
        Limits::default(),
        &mut b,
    )
    .expect("actual V5 textual finalization");
    let a = a.expect("V4 preparation observation");
    let b = b.expect("V5 preparation observation");
    assert!(paired_inputs::preparation_matches(&profile, &claims, &a));
    assert!(paired_inputs::preparation_matches(&profile, &claims, &b));
    assert!(a.claims_sealed && b.claims_sealed);
    assert_eq!(a, b);
    assert_eq!(v4.definition_binding_count(), count);
    assert_eq!(v5.core.bindings.len(), count);
    (v4, v5, bridge)
}

#[cfg(test)]
#[path = "ei80_source_entry_tests.rs"]
mod ei80;

#[cfg(test)]
#[path = "fpre_route_tests.rs"]
mod fpre_route_tests;
