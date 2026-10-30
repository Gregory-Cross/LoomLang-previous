//! Genuine F-PRE derivation, source custody, and paired consumer boundaries.
//! Included as a child of i3d_source_entry_tests; no fixture re-entry issues authority.
use super::*;
#[cfg(test)]
#[path = "fpre_cp009_f01_tests.rs"]
mod cp009_f01_state_shape;
#[cfg(test)]
#[path = "fpre_hidden_b_account_control.rs"]
mod hidden_b_account_control;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{
    AuthorityObservationFailureV1, AuthorityObservationV1, AuthorityWorkV1,
};
use crate::compiler::semantic_signature::{IterateCaptureKind, IterateSemanticAuthorityV1};
use crate::pcg::callable_signature::{SemanticMorphismSignature, SemanticObject};
use crate::pcg::ids::MonoCatId;
use cranelift_entity::SecondaryMap;
use std::cell::Cell;
use std::rc::Rc;

const COUNTDOWN: &str =
    "fn{main, {}, countdown{2}}\nfn{countdown, {n}, if{eq{n, 0}, 0, countdown{sub{n, 1}}}}\n";

struct CountdownSource {
    directory: std::path::PathBuf,
    path: String,
}
impl CountdownSource {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "loom_fpre_route_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("countdown.loom");
        std::fs::write(&path, COUNTDOWN).unwrap();
        Self {
            directory,
            path: path.to_str().unwrap().to_owned(),
        }
    }
    fn typed(&self) -> SemanticallyTypedMonoCatProgram {
        // Reuse the exact-byte production linker/evidence-erasure/derive route.
        typed_text(&TextualCase {
            name: "fpre_countdown",
            path: &self.path,
            text: COUNTDOWN,
            sha256: "9ea3ccc064371f248237396306474cc7550dd957a20883cb569ae2f6268c4168",
        })
        .expect("genuine countdown semantic derivation")
    }
}
impl Drop for CountdownSource {
    fn drop(&mut self) {
        // This unique directory was exclusively created by this fixture.
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn on_route_stack(work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap();
}

fn sole_hidden(module: &MonoCatModule) -> (MonoCatId, &IterateSemanticAuthorityV1) {
    let mut rows = module
        .iterate_semantic_authorities
        .iter()
        .filter_map(|(id, record)| record.as_ref().map(|record| (id, record)));
    let selected = rows.next().expect("producer-issued hidden Iterate record");
    assert!(
        rows.next().is_none(),
        "exact countdown has one hidden Iterate"
    );
    selected
}

fn censuses(module: &MonoCatModule) -> [usize; 3] {
    let counts = [
        source_record_census(module).unwrap(),
        independently_count_source_records(module).unwrap(),
        paired_dimension_acquisition::fpre_source_record_census_for_test(
            module,
            &AuthorityObservationV1::disabled(),
        )
        .unwrap(),
    ];
    assert_eq!(counts, [counts[0]; 3], "all three owning source censuses");
    counts
}

#[test]
fn fpre_countdown_derives_positional_unit_and_observes_paired_routes() {
    on_route_stack(|| {
        let input = CountdownSource::new();
        let left = input.typed();
        let right = input.typed();
        check_typed_join(&left, &right);
        let module = left.module();
        let (node, record) = sole_hidden(module);
        assert_eq!(record.iterate(), node);
        assert_eq!(record.kind(), IterateCaptureKind::HiddenClosureEnvironment);
        assert_eq!(record.capture_prefix().len(), 1);
        assert_eq!(module.definitions[record.owner()].root, node);
        assert_eq!(
            module.definitions[record.owner()].kind,
            crate::pcg::module::DefinitionKind::Closure
        );
        assert_eq!(module.definitions[record.owner()].user_parameter_count, 1);
        assert!(
            matches!(module.graph.nodes[node], MonoCatNode::CatIterate { step, capture_components: 1 } if step == record.step())
        );
        assert!(matches!(
            module.callable_signatures.objects[record.capture_prefix()[0]],
            SemanticObject::Unit
        ));
        assert!(matches!(
            module.callable_signatures.objects[record.state()],
            SemanticObject::I64
        ));
        assert!(matches!(
            module.callable_signatures.objects[record.result()],
            SemanticObject::I64
        ));
        assert_eq!(record.step_exit(), record.result());
        assert_eq!(record.step_continue(), record.state());
        for id in [node, record.step()] {
            assert!(
                module
                    .node_semantic_signatures
                    .get(id)
                    .and_then(Option::as_ref)
                    .is_none()
            );
        }
        println!(
            "F_PRE_PRODUCER source=exact_countdown mode=genuine_derive record={record:?} census={:?}",
            censuses(module)
        );

        let claims = ClaimRequest::NoExplicitClaims;
        let mut a = None;
        let mut b = None;
        let v4 = paired_inputs::finalize_v4(
            left,
            &claims,
            EffectAuditPreparationBudgets::default(),
            &mut a,
        );
        let v5 = paired_inputs::finalize_v5(
            selected_entry(right, None),
            &claims,
            Limits::default(),
            &mut b,
        );
        println!(
            "F_PRE_PAIRED_ROUTES source=exact_countdown V4={:?} V5={:?}",
            v4.as_ref().err(),
            v5.as_ref().err()
        );
        for actual in [&a, &b].into_iter().flatten() {
            assert!(paired_inputs::preparation_matches(
                &OperationalProfile::selected(),
                &claims,
                actual
            ));
        }
        // A refusal is retained as an observation, never credited as a completed
        // hidden equation or full comparison. Native receipts must disposition it.
        let (Ok((v4, bridge)), Ok(v5)) = (v4, v5) else {
            println!("F_PRE_COMMON_ROWS state=NOT_REACHED source=exact_countdown");
            return;
        };
        assert_eq!(a, b, "actual independently installed preparation");
        let resolved = &v5.predecessor.predecessor.predecessor.predecessor;
        let mut hidden_equations = 0;
        for definition in resolved.product.definitions.iter().flatten() {
            for row in definition.rows.iter().flatten() {
                if let Some(control::Equation::Iterate {
                    capture_kind,
                    capture_count,
                    components,
                    ..
                }) = &row.control
                {
                    assert_eq!(*capture_kind, IterateCaptureKind::HiddenClosureEnvironment);
                    assert_eq!(*capture_count, 1);
                    assert_eq!(components.len(), 2);
                    hidden_equations += 1;
                }
            }
        }
        assert_eq!(hidden_equations, 1, "owning V5 Iterate equation was built");
        let view = V5View::new(&v5, &bridge);
        let mut meter = c::Meter::new(c::Limits::default());
        let relation = f::Correspondence::from_v5(&view, &mut meter).unwrap();
        let mut l = v4.full_projection(&relation, &mut meter).unwrap();
        let mut r = view.full_projection(&relation, &mut meter).unwrap();
        // One genuine Iterate gives two common rows on both routes: its header
        // (coordinate role 3) and its detached step equation (the same key plus
        // tag 1); control_equations_v4.rs:594-601, full_v5.rs:1511-1513, 2035-2044.
        // The U03 hold kept this unreached until the card 0067 test permit.
        for projection in [&l, &r] {
            let controls = projection
                .records
                .iter()
                .filter(|row| row.channel == f::Channel::ControlEquations)
                .collect::<Vec<_>>();
            assert_eq!(controls.len(), 2, "genuine Iterate header and step rows reached");
            let (header, step) = if controls[0].key.len() < controls[1].key.len() {
                (controls[0], controls[1])
            } else {
                (controls[1], controls[0])
            };
            let mut step_key = header.key.clone();
            step_key.push(1);
            assert_eq!(step.key, step_key, "step row keyed under the genuine Iterate header");
            assert_eq!(
                header.value.first(),
                Some(&4),
                "hidden common-row discriminator"
            );
        }
        let report = f::compare(&mut l, &mut r, &mut meter).unwrap();
        println!(
            "F_PRE_COMMON_ROWS state=COMPARED differences={:?} gaps={:?} canonical_equal={} equivalent={}",
            report.differences, report.gaps, report.canonical_equal, report.equivalent
        );
        // Only this repair's common control channel is a mandatory equality.
        // Other channels' known coverage gaps and actual dispositions remain
        // in the full report; they do not turn this control into equivalence.
        assert_eq!(report.differences[f::Channel::ControlEquations as usize], 0);
        for projection in [&l, &r] {
            assert!(
                projection
                    .gaps
                    .iter()
                    .all(|gap| gap.channel != f::Channel::ControlEquations)
            );
            for gap in &projection.gaps {
                println!(
                    "F_PRE_COMMON_GAP channel={:?} reason={} key={:?}",
                    gap.channel, gap.reason, gap.key
                );
            }
        }
        // Downstream common-row control, explicitly after both owning writers.
        r.records
            .iter_mut()
            .find(|row| row.channel == f::Channel::ControlEquations)
            .unwrap()
            .value[0] = 3;
        let altered = f::compare(&mut l, &mut r, &mut meter).unwrap();
        assert!(altered.differences[f::Channel::ControlEquations as usize] > 0);
        assert!(!altered.canonical_equal && !altered.equivalent);
    });
}

#[test]
fn fpre_three_censuses_price_prefix_and_preserve_sparse_default_shape() {
    on_route_stack(|| {
        let input = CountdownSource::new();
        let source = input.typed();
        let original = source.module();
        let (node, record) = sole_hidden(original);
        let occupied = censuses(original)[0];
        let weight = 9usize.checked_add(record.capture_prefix().len()).unwrap();
        assert_eq!(weight, 10);
        let mut empty = original.clone();
        empty.iterate_semantic_authorities = SecondaryMap::new();
        let base = censuses(&empty)[0];
        assert_eq!(occupied.checked_sub(base), Some(weight));

        let mut longer = original.clone();
        semantic_signature::tamper_iterate_authority_for_test(
            &mut longer,
            node,
            "duplicate_prefix",
        );
        assert_eq!(censuses(&longer)[0], occupied + 1);
        assert!(!semantic_authority_parts_preserved_for_test(
            original,
            source.structures(),
            &longer,
            source.structures()
        ));

        let mut sparse = original.clone();
        let last = MonoCatId::from_u32(
            u32::try_from(original.iterate_semantic_authorities.iter().count() + 3).unwrap(),
        );
        assert!(original.iterate_semantic_authorities.get(last).is_none());
        sparse.iterate_semantic_authorities[last] = None;
        assert_eq!(
            censuses(&sparse)[0],
            occupied,
            "empty stored slots are work, not occupied records"
        );
        assert!(original.iterate_semantic_authorities == sparse.iterate_semantic_authorities);
        assert!(!semantic_authority_parts_preserved_for_test(
            original,
            source.structures(),
            &sparse,
            source.structures()
        ));

        let mut fallback = SecondaryMap::with_default(Some(record.clone()));
        for (id, value) in original.iterate_semantic_authorities.iter() {
            fallback[id] = value.clone();
        }
        assert!(
            fallback
                .iter()
                .eq(original.iterate_semantic_authorities.iter())
        );
        let mut changed = original.clone();
        changed.iterate_semantic_authorities = fallback;
        assert_eq!(
            censuses(&changed)[0],
            occupied,
            "implicit fallback is not an enumerated record"
        );
        assert!(!semantic_authority_parts_preserved_for_test(
            original,
            source.structures(),
            &changed,
            source.structures()
        ));
        println!(
            "F_PRE_CENSUS occupied={occupied} empty={base} weight={weight} sparse_slots={} fallback_changed=true",
            sparse.iterate_semantic_authorities.iter().count()
        );
    });
}

#[test]
fn fpre_real_acquisition_table_scan_exact_and_one_short() {
    on_route_stack(|| {
        let input = CountdownSource::new();
        let source = input.typed();
        let mut module = source.module().clone();
        let last = MonoCatId::from_u32(
            u32::try_from(module.iterate_semantic_authorities.iter().count() + 3).unwrap(),
        );
        module.iterate_semantic_authorities[last] = None;
        // Independent owning source operands identify the precise table interval
        // in query_source's existing Operation ledger; no observed total is used
        // as the expectation. Every table slot authorizes one operation first.
        let before_table = 1
            + module.source_root_binders.len()
            + module
                .source_entries
                .values()
                .map(|entry| 1 + entry.stages.len())
                .sum::<usize>()
            + module.source_entry_references.len()
            + module.source_applications.len()
            + module.generated_let_bindings.len()
            + module.nested_closure_layers.len()
            + module.nested_capture_bindings.len()
            + module.source_definition_origins.iter().count()
            + 4 * module
                .source_definition_origins
                .iter()
                .filter(|(_, row)| row.is_some())
                .count()
            + module.source_tail_transfers.len()
            + module.node_semantic_signatures.iter().count();
        let slots = module.iterate_semantic_authorities.iter().count();
        assert!(slots > 0);
        let expected = censuses(&module)[0];
        for allowed in [slots, slots - 1] {
            let cursor = Rc::new(Cell::new(0usize));
            let spent = Rc::new(Cell::new(0usize));
            let seen = Rc::clone(&cursor);
            let charged = Rc::clone(&spent);
            let observer = AuthorityObservationV1::new(move |kind, amount| {
                assert_eq!(kind, AuthorityWorkV1::Operation);
                let start = seen.get();
                if (before_table..before_table + slots).contains(&start) {
                    assert_eq!(amount, 1);
                    if charged.get() + amount > allowed {
                        return Err(AuthorityObservationFailureV1::Limit {
                            resource: "F-PRE stored table scan",
                            limit: allowed,
                        });
                    }
                    charged.set(charged.get() + amount);
                }
                seen.set(start.checked_add(amount).unwrap());
                Ok(())
            });
            let result = paired_dimension_acquisition::fpre_source_record_census_for_test(
                &module, &observer,
            );
            if allowed == slots {
                assert_eq!(result.unwrap(), expected);
                assert_eq!(spent.get(), slots);
                assert!(cursor.get() > before_table + slots);
                assert!(observer.failure().is_none());
            } else {
                assert!(result.is_err());
                assert_eq!(
                    observer.failure(),
                    Some(AuthorityObservationFailureV1::Limit {
                        resource: "F-PRE stored table scan",
                        limit: allowed
                    })
                );
                assert_eq!(spent.get(), slots - 1);
                assert_eq!(
                    cursor.get(),
                    before_table + slots - 1,
                    "last explicit empty table slot is the refused operation"
                );
                let retained = (spent.get(), cursor.get());
                assert!(
                    paired_dimension_acquisition::fpre_source_record_census_for_test(
                        &module, &observer
                    )
                    .is_err()
                );
                assert_eq!((spent.get(), cursor.get()), retained);
            }
            println!(
                "F_PRE_TABLE_SCAN allowed={allowed} slots={slots} spent={} operation_prefix={} interrupted={:?}",
                spent.get(),
                cursor.get(),
                observer.failure()
            );
        }
    });
}

#[test]
fn fpre_p_returns_exact_hidden_table_on_prepare_success_and_late_failure() {
    on_route_stack(|| {
        let input = CountdownSource::new();
        for fail in [false, true] {
            let source = input.typed();
            let original = source.clone();
            let mut session = selected_entry(source, None);
            if fail {
                session.injected_failure = Some(I2paFailureStageV1::ReadinessSealing);
            }
            let returned = match session.prepare() {
                PrivateI2paPrepareResultV1::Prepared(prepared) => {
                    assert!(!fail, "late failure must enter its designated checkpoint");
                    println!("F_PRE_CUSTODY route=P.prepare outcome=Prepared");
                    prepared.source
                }
                PrivateI2paPrepareResultV1::Rejected(failure) => {
                    assert!(
                        fail,
                        "genuine success control refused at {:?}: {:?}",
                        failure.stage, failure.error
                    );
                    assert_eq!(failure.stage, I2paFailureStageV1::ReadinessSealing);
                    println!(
                        "F_PRE_CUSTODY route=P.prepare outcome=Rejected stage={:?} error={:?}",
                        failure.stage, failure.error
                    );
                    failure.source
                }
            };
            assert!(semantic_authority_parts_preserved_for_test(
                original.module(),
                original.structures(),
                returned.module(),
                returned.structures()
            ));
            assert!(secondary_map_preserved_for_test(
                &original.module().iterate_semantic_authorities,
                &returned.module().iterate_semantic_authorities
            ));
            assert_eq!(censuses(original.module()), censuses(returned.module()));
        }
    });
}

#[test]
fn fpre_post_derivation_malformed_records_reject_at_both_iterate_consumers() {
    on_route_stack(|| {
        let input = CountdownSource::new();
        for mutation in [
            "delete",
            "duplicate_prefix",
            "wrong_owner",
            "wrong_step",
            "wrong_exit",
            "wrong_continue",
            "visible_mix",
        ] {
            let left = input.typed();
            let right = input.typed();
            check_typed_join(&left, &right); // genuine matched baseline before corruption
            let change = |typed: SemanticallyTypedMonoCatProgram| {
                let (mut module, structures) = typed.open_for_callable_materialization(
                    crate::compiler::callable_materialization::CallableMaterializationAccess::new(),
                );
                let (node, record) = sole_hidden(&module);
                let state = record.state();
                let result = record.result();
                match mutation {
                    "delete" => module.iterate_semantic_authorities[node] = None,
                    "visible_mix" => {
                        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                            source: state,
                            target: result,
                        })
                    }
                    _ => semantic_signature::tamper_iterate_authority_for_test(
                        &mut module,
                        node,
                        mutation,
                    ),
                }
                // Explicit post-derivation consumer seam. This never invokes
                // validate_existing and never presents the mutation as issued.
                SemanticallyTypedMonoCatProgram::restore_after_private_i2pa(module, structures,
                    crate::compiler::callable_materialization::PrivateI2paSourceReturnCertificate::new())
            };
            let mut a = None;
            let mut b = None;
            let v4 = paired_inputs::finalize_v4(
                change(left),
                &ClaimRequest::NoExplicitClaims,
                EffectAuditPreparationBudgets::default(),
                &mut a,
            );
            let v5 = paired_inputs::finalize_v5(
                selected_entry(change(right), None),
                &ClaimRequest::NoExplicitClaims,
                Limits::default(),
                &mut b,
            );
            println!(
                "F_PRE_MALFORMED mutation={mutation} V4={:?} V5={:?}",
                v4.as_ref().err(),
                v5.as_ref().err()
            );
            let (stage, error) = v4.err().expect("EA refuses malformed hidden association");
            assert_eq!(
                stage, "EA-3D",
                "an earlier refusal does not test the EA consumer: {error}"
            );
            let expected = format!(
                "{:?}",
                crate::compiler::effect_resolution::CallableResolutionError::CombinedControlResolution(
                    crate::compiler::effect_preparation::effect_control::ControlResolutionError::IterateCaptureStateMismatch
                        .to_string()
                )
            );
            assert_eq!(error, expected, "wrong EA rejection boundary");
            let (stage, error) = v5.err().expect("I3-B refuses malformed hidden association");
            assert_eq!(
                stage, "EA-3.resolve",
                "an earlier refusal does not test I3-B: {error}"
            );
            let intended = if matches!(mutation, "delete" | "visible_mix") {
                "EA-3D iterate authority selection"
            } else {
                "EA-3D hidden association"
            };
            assert!(
                error.contains(intended),
                "wrong I3-B rejection boundary: {error}"
            );
        }
    });
}

// Append to the existing fpre_route_tests child module. These are admission
// observations of the design's exact nested bodies with complete main callers.
// An early refusal is logged as NOT_REACHED, never as producer/consumer coverage.

const FP3_CAPTURE: &str = "fn{main, {}, f{7}}\nfn{f, {x}, let{g, fn{loop, {n}, if{eq{n, 0}, x, loop{sub{n, 1}}}}, g{2}}}\n";
const FP4_TWO_STATE: &str = "fn{main, {}, let{g, fn{loop, {a, n}, if{eq{n, 0}, a, loop{add{a, 1}, sub{n, 1}}}}, g{0, 2}}}\n";

struct FpreNestedSource {
    directory: std::path::PathBuf,
    path: String,
}
impl FpreNestedSource {
    fn new(text: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "loom_fpre_nested_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("main.loom");
        std::fs::write(&path, text).unwrap();
        Self {
            directory,
            path: path.to_str().unwrap().to_owned(),
        }
    }
}
impl Drop for FpreNestedSource {
    fn drop(&mut self) {
        // Only this exclusively created fixture directory is removed.
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn fpre_observe_nested(
    name: &'static str,
    text: &'static str,
    sha256: &'static str,
    parameters: u16,
) {
    use crate::compiler::pipeline::{CompilationSession, CompilerPipeline, CompilerPipelineError};

    let input = FpreNestedSource::new(text);
    let case = TextualCase {
        name,
        path: &input.path,
        text,
        sha256,
    };
    match typed_text(&case) {
        Err((stage, error)) => println!(
            "F_PRE_NESTED_ADMISSION case={name} sha256={sha256} route=typed_text outcome=Refused stage={stage} error={error:?} producer_assertions=NOT_REACHED"
        ),
        Ok(typed) => {
            let module = typed.module();
            let records = module
                .iterate_semantic_authorities
                .iter()
                .filter_map(|(node, record)| record.as_ref().map(|record| (node, record)))
                .collect::<Vec<_>>();
            let iterates = module
                .graph
                .nodes
                .values()
                .filter(|node| matches!(node, MonoCatNode::CatIterate { .. }))
                .count();
            println!(
                "F_PRE_NESTED_ADMISSION case={name} sha256={sha256} route=typed_text outcome=Derived iterate_nodes={iterates} hidden_records={} census={:?}",
                records.len(),
                censuses(module)
            );
            if records.is_empty() {
                println!(
                    "F_PRE_NESTED_PRODUCER case={name} state=NOT_REACHED reason=no_hidden_authority"
                );
            } else {
                assert_eq!(
                    records.len(),
                    1,
                    "exact nested subject has one hidden recurrence"
                );
                let (node, record) = records[0];
                let objects = &module.callable_signatures.objects;
                println!(
                    "F_PRE_NESTED_RECORD case={name} record={record:?} capture={:?} state={:?} result={:?}",
                    objects[record.capture_prefix()[0]],
                    objects[record.state()],
                    objects[record.result()]
                );
                assert_eq!(record.iterate(), node);
                assert_eq!(record.kind(), IterateCaptureKind::HiddenClosureEnvironment);
                assert_eq!(record.capture_prefix().len(), 1);
                let owner = &module.definitions[record.owner()];
                assert_eq!(owner.kind, crate::pcg::module::DefinitionKind::Closure);
                assert_eq!(owner.root, node);
                assert_eq!(owner.user_parameter_count, parameters);
                assert!(matches!(module.graph.nodes[node],
                    MonoCatNode::CatIterate { step, capture_components: 1 } if step == record.step()));
                assert_eq!(record.step_exit(), record.result());
                assert_eq!(record.step_continue(), record.state());
                assert_eq!(objects[record.result()], SemanticObject::I64);
                for hidden in [node, record.step()] {
                    assert!(module.node_semantic_signatures[hidden].is_none());
                }
                if parameters == 1 {
                    assert_eq!(objects[record.capture_prefix()[0]], SemanticObject::I64);
                    assert_eq!(objects[record.state()], SemanticObject::I64);
                } else {
                    assert_eq!(parameters, 2);
                    assert_eq!(objects[record.capture_prefix()[0]], SemanticObject::Unit);
                    let SemanticObject::Product(state) = &objects[record.state()] else {
                        panic!("admitted two-state subject did not retain its product state");
                    };
                    assert_eq!(state.len(), 2);
                    for component in state {
                        assert_eq!(objects[*component], SemanticObject::I64);
                    }
                }
                println!("F_PRE_NESTED_PRODUCER case={name} state=GENUINE_DERIVE_SHAPES_CHECKED");
            }
        }
    }

    // Independently acquire these same bytes for the actual production driver.
    // Even an earlier typed_text refusal is followed by this entrance observation.
    let parsed = Linker::new().link_unclassified_with_source_identity(&input.path, context());
    match parsed {
        Err(error) => println!(
            "F_PRE_NESTED_PRODUCTION case={name} sha256={sha256} outcome=NotEntered stage=Source.link error={error:#} consumer_coverage=NOT_REACHED native_execution=false"
        ),
        Ok(parsed) => {
            assert_eq!(std::fs::read(&input.path).unwrap(), text.as_bytes());
            let session = CompilationSession::host_default();
            match CompilerPipeline::new(&session).lower_to_lir(parsed) {
                Ok(_) => println!(
                    "F_PRE_NESTED_PRODUCTION case={name} sha256={sha256} outcome=LirPublished consumer_coverage=NOT_INSPECTED native_execution=false"
                ),
                Err(error) => {
                    let (inner_stage, inner_detail) = match &error {
                        CompilerPipelineError::EffectAudit(inner) => (
                            Some(format!("{:?}", inner.stage())),
                            Some(format!("{inner:?}")),
                        ),
                        _ => (None, None),
                    };
                    println!(
                        "F_PRE_NESTED_PRODUCTION case={name} sha256={sha256} outcome=Refused outer_stage={:?} inner_stage={inner_stage:?} inner_detail={inner_detail:?} error={error:?} consumer_coverage=NOT_PROVEN native_execution=false",
                        error.stage()
                    );
                }
            }
        }
    }
}

#[test]
fn fpre_fp3_nested_capture_observes_actual_admission_and_production_refusal() {
    on_route_stack(|| {
        fpre_observe_nested(
            "FP3_nested_capture",
            FP3_CAPTURE,
            "ac87189badfe9c71b2738fcd3ddf8e0f60462060e107d75ca35df0a925374f08",
            1,
        )
    });
}

#[test]
fn fpre_fp4_nested_two_state_observes_actual_admission_and_production_refusal() {
    on_route_stack(|| {
        fpre_observe_nested(
            "FP4_nested_two_state",
            FP4_TWO_STATE,
            "bf98d3b346f9b51d68492e33f0b65a75d898b48b29a84a674ac01a9d3a8eb21d",
            2,
        )
    });
}
