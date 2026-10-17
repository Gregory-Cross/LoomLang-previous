//! L2 R2 return-component controls. No admitted SCAN loop runs here.
use super::scan_owner::CheckedScanReturn;
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{OwnedOrigin, ValueOwnership};
use crate::lir::ids::OwnershipAtomId;
use crate::lir::ownership_validator::OwnershipValidator;
use crate::lir::provenance::OwnershipAtomSource;
use crate::lir::types::p0_s2::{P0S2BackingSpec, P0S2Failure as Failure, P0S2PreparedBacking};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, P0S1Profile, P0S2Token,
    ParameterOwnership, ResultOwnership,
};
use crate::pcg::arena::SourceAnchor;
use smallvec::smallvec;
scan_storage::preparation_functions!();
fn seed() -> LirModule {
    use crate::compiler::linker::Linker;
    use crate::compiler::target_layout::SelectedTarget;
    use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
    use std::io::Write;
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "loom_r18_selector_seed_{}_{}_{}.loom",
        std::process::id(),
        stamp,
        serial
    ));
    struct SourceFile(std::path::PathBuf);
    impl Drop for SourceFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    // A genuine source-issued nominal sequence representation backs the arena
    // tokens below; a generic managed environment would require an RcHeap origin.
    file.write_all(b"fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}")
        .unwrap();
    drop(file);
    let file = SourceFile(path);
    let context = SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "x1".into(), "r18-selector-component".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let module = Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.0.to_str().unwrap(),
            context,
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .unwrap();
    assert!(module.private_p0_s1.is_some());
    module
}
// These components use source-issued nominal representations, not the seed's
// functions or its private closure-plan namespace. Clearing source authority
// on those retained functions would make ownership validation interpret their
// MakeEnvironment plans as legacy plans. Build the actual source-free component
// module instead; its complete ownership report still validates every function.
fn component_seed() -> LirModule {
    let source = seed();
    let mut module = LirModule::with_selected_target(source.selected_target.clone());
    module.representations = source.representations;
    assert!(module.private_p0_s1.is_none());
    assert!(module.functions.is_empty());
    assert!(module.closure_planning.plans.is_empty());
    module
}
fn component_report(module: &LirModule) -> anyhow::Result<OwnershipValidationReport> {
    let plans = crate::compiler::private_p0_s1::executable_lir::PrivateDetachedClosurePlans::without_closures(&module.selected_target);
    OwnershipValidator::validate_detached_private_with_report(module, &plans)
}

#[test]
fn scan_owner_r2r5_br4_empty_closure_component_gate() {
    let mut f = fixture();
    let report = component_report(&f.module).unwrap();
    let rows = report.function(f.function).unwrap().pre_execution_sites();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].site, FailureSite::Terminator { block: f.entry });
    assert_eq!(rows[0].actions.as_slice(), &[CleanupAction::ReleaseAtom(f.atom)]);
    let legacy = OwnershipValidator::validate_with_report(&f.module).unwrap();
    assert!(legacy.function(f.function).unwrap().pre_execution_sites().is_empty());
    let function = &mut f.module.functions[f.function];
    let mut builder = LirFunctionBuilder::new(function);
    builder.append_instruction(f.entry, Instruction::MakeEnvironment {
        plan: crate::lir::ids::ClosurePlanId::from_u32(0), captures: smallvec![],
    }, &[], &[], SourceAnchor::Synthetic);
    assert_eq!(component_report(&f.module).unwrap_err().to_string(),
        "detached private closure occurrence population differs");
}
struct Fixture {
    baseline: LirModule,
    module: LirModule,
    function: LirFunctionId,
    entry: BlockId,
    lanes: [ValueId; 5],
    atom: OwnershipAtomId,
}
fn fixture() -> Fixture {
    let baseline = seed();
    let mut module = component_seed();
    let owner = module
        .representations
        .entries
        .iter()
        .find(|(_, r)| {
            r.kind.is_p0_i64_sequence()
                && r.ownership == crate::lir::module::OwnershipClass::Managed
        })
        .unwrap()
        .0;
    let scalar = module.representations.builtins.machine_i64;
    let mut params = smallvec![];
    let mut returns = smallvec![];
    for i in 0..5 {
        params.push(AbiParameter {
            ty: if i == 0 {
                LirType::EnvironmentRef
            } else {
                LirType::I64
            },
            representation: if i == 0 { owner } else { scalar },
            role: AbiParameterRole::User,
            ownership: if i == 0 {
                ParameterOwnership::Consumed
            } else {
                ParameterOwnership::Trivial
            },
        });
        returns.push(AbiResult {
            ty: if i == 0 {
                LirType::EnvironmentRef
            } else {
                LirType::I64
            },
            representation: if i == 0 { owner } else { scalar },
            ownership: if i == 0 {
                ResultOwnership::Produced
            } else {
                ResultOwnership::Trivial
            },
        });
    }
    let mut function = LirFunction::new_runtime_shim(
        "r2-return-component".into(),
        AbiSignature { params, returns },
        SourceAnchor::Synthetic,
    );
    function.calling_convention = crate::lir::function::LirCallingConvention::RuntimeCallback;
    let (entry, lanes) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let entry = b.create_block();
        b.set_entry_block(entry).unwrap();
        let lanes = std::array::from_fn(|i| {
            b.append_block_parameter(
                entry,
                if i == 0 { owner } else { scalar },
                if i == 0 {
                    LirType::EnvironmentRef
                } else {
                    LirType::I64
                },
                SourceAnchor::Synthetic,
            )
        });
        b.terminate(
            entry,
            Terminator::Return {
                values: lanes.into_iter().collect(),
            },
            SourceAnchor::Synthetic,
        )
        .unwrap();
        (entry, lanes)
    };
    let atom = function
        .ownership_provenance
        .create_owned_atom(owner, OwnershipAtomSource::Parameter(0));
    function.values[lanes[0]].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(0),
    };
    function.values[lanes[0]].ownership_atom = Some(atom).into();
    function
        .ownership_provenance
        .record_bundle(smallvec![lanes[0]], owner, Some(atom));
    let function = module.functions.push(function);
    Fixture {
        baseline,
        module,
        function,
        entry,
        lanes,
        atom,
    }
}
fn prepare(f: &Fixture) -> (Interpreter<'_>, InterpreterFrame, P0S2Token, P0S2Token) {
    let report = component_report(&f.module).unwrap();
    let matching = report
        .function(f.function)
        .unwrap()
        .pre_execution_sites()
        .iter()
        .filter(|row| row.site == FailureSite::Terminator { block: f.entry })
        .collect::<Vec<_>>();
    assert_eq!(matching.len(), 1);
    assert_eq!(
        matching[0].actions.as_slice(),
        &[CleanupAction::ReleaseAtom(f.atom)]
    );
    let mut interpreter = Interpreter::validate(&f.baseline).unwrap();
    interpreter.module = &f.module;
    interpreter.ownership_report = report;
    let plan = derive_scan_frame_map_plan(&f.module, 1).unwrap();
    let mut pool = acquire_scan_frame_pool(&f.module, 1, plan, plan.requested, &mut None).unwrap();
    let mut frame = pool
        .take(
            1,
            FrameId::from_u32(0),
            f.function,
            &f.module.functions[f.function],
        )
        .unwrap();
    let mut store = P0S2PreparedBacking::prepare(
        P0S1Profile {
            root_records: 2,
            terminal_records: 2,
            setup_request_bytes: P0S1Profile::setup_request(2).unwrap() + 8,
            payload_request_bytes: 16,
            initialization_words: 3,
        },
        &[P0S2BackingSpec::task(1), P0S2BackingSpec::arena(1)],
    )
    .ok()
    .unwrap();
    store.source_import(&[11]).unwrap();
    let task = store.source_task(0).unwrap();
    let token = store.source_new_zero(1).unwrap();
    frame.values[f.lanes[0]] = Some(RuntimeValue::P0S2Owner(token));
    frame.owned_values[f.atom] = Some(f.lanes[0]);
    for (i, id) in f.lanes.iter().enumerate().skip(1) {
        frame.values[*id] = Some(RuntimeValue::I64(i as i64));
    }
    interpreter.p0_scan_frames = Some(pool);
    interpreter.p0_s2_prepared = Some(store);
    interpreter.call_depth = 1;
    (interpreter, frame, token, task)
}
fn identity(frame: &InterpreterFrame) -> (usize, usize, usize, usize) {
    (
        frame.values.as_values_slice().as_ptr() as usize,
        frame.values.capacity(),
        frame.owned_values.as_values_slice().as_ptr() as usize,
        frame.owned_values.capacity(),
    )
}
#[test]
fn scan_owner_r2_checked_return_moves_complete_owner_population() {
    let f = fixture();
    let (mut interpreter, frame, token, _) = prepare(&f);
    let cells = frame.values.as_values_slice().to_vec();
    let owners = frame.owned_values.as_values_slice().to_vec();
    let before = identity(&frame);
    let pool = interpreter.p0_scan_frames.as_mut().unwrap();
    let backing = pool.buffers.as_ref().unwrap().returns[0].heap_identity;
    assert!(
        backing.is_some(),
        "five lanes require secured spill backing"
    );
    {
        let checked = CheckedScanReturn::prepare(
            pool,
            1,
            &f.module.functions[f.function],
            &f.lanes,
            &frame,
            interpreter.p0_s2_prepared.as_ref().unwrap(),
        )
        .unwrap();
        drop(checked);
    }
    assert_eq!(frame.values.as_values_slice(), cells.as_slice());
    assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
    assert_eq!(
        pool.buffers.as_ref().unwrap().returns[0].heap_identity,
        backing
    );
    assert!(
        pool.buffers.as_ref().unwrap().returns[0]
            .words
            .as_ref()
            .unwrap()
            .is_empty()
    );
    let words = CheckedScanReturn::prepare(
        pool,
        1,
        &f.module.functions[f.function],
        &f.lanes,
        &frame,
        interpreter.p0_s2_prepared.as_ref().unwrap(),
    )
    .unwrap()
    .commit();
    assert_eq!(
        words.as_slice(),
        &[
            RuntimeValue::P0S2Owner(token),
            RuntimeValue::I64(1),
            RuntimeValue::I64(2),
            RuntimeValue::I64(3),
            RuntimeValue::I64(4)
        ]
    );
    assert_eq!(scan_storage::BufferSlot::identity(&words), backing);
    assert!(pool.buffers.as_ref().unwrap().returns[0].words.is_none());
    assert_eq!(identity(&frame), before);
    assert_eq!(frame.values.as_values_slice(), cells.as_slice());
    assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
    interpreter
        .p0_s2_prepared
        .as_ref()
        .unwrap()
        .source_check_frame_owner(token)
        .unwrap();
    pool.recycle_returns(1, words).unwrap();
    interpreter
        .p0_s2_prepared
        .as_mut()
        .unwrap()
        .source_release(token)
        .unwrap();
    let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (2, 2, 0)
    );
}
#[test]
fn scan_owner_r2_return_refusals_keep_the_frame_until_owning_cleanup() {
    let f = fixture();
    for case in 0..4 {
        let (mut interpreter, mut frame, token, task) = prepare(&f);
        // Every candidate starts from a successful preparation on these exact
        // live cells and the independently checked physical report.
        drop(
            CheckedScanReturn::prepare(
                interpreter.p0_scan_frames.as_mut().unwrap(),
                1,
                &f.module.functions[f.function],
                &f.lanes,
                &frame,
                interpreter.p0_s2_prepared.as_ref().unwrap(),
            )
            .unwrap(),
        );
        let mut leased = None;
        match case {
            0 => {
                leased = Some(
                    interpreter
                        .p0_scan_frames
                        .as_mut()
                        .unwrap()
                        .take_returns(1, 5)
                        .unwrap(),
                )
            }
            1 => interpreter
                .p0_scan_frames
                .as_mut()
                .unwrap()
                .buffers
                .as_mut()
                .unwrap()
                .returns[0]
                .words
                .as_mut()
                .unwrap()
                .push(RuntimeValue::I64(9)),
            2 => frame.values[f.lanes[2]] = None,
            3 => frame.values[f.lanes[2]] = Some(RuntimeValue::P0S2Task(task)),
            _ => unreachable!(),
        }
        let cells = frame.values.as_values_slice().to_vec();
        let owners = frame.owned_values.as_values_slice().to_vec();
        let before = identity(&frame);
        let error = CheckedScanReturn::prepare(
            interpreter.p0_scan_frames.as_mut().unwrap(),
            1,
            &f.module.functions[f.function],
            &f.lanes,
            &frame,
            interpreter.p0_s2_prepared.as_ref().unwrap(),
        )
        .err()
        .unwrap();
        assert_eq!(error, Failure::InterpreterPlanNonpass, "case {case}");
        assert_eq!(frame.values.as_values_slice(), cells.as_slice());
        assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
        interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_check_frame_owner(token)
            .unwrap();
        let mut cleaned = false;
        assert_eq!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleaned
                )
                .unwrap_err(),
            ""
        );
        assert!(cleaned);
        assert_eq!(
            interpreter.p0_s2_first_failure,
            Some(Failure::InterpreterPlanNonpass)
        );
        assert_eq!(frame.values[f.lanes[0]], None);
        assert_eq!(frame.owned_values[f.atom], None);
        assert_eq!(identity(&frame), before);
        assert!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(token)
                .is_err()
        );
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_read(task, true, 0),
            Ok(11)
        );
        if let Some(words) = leased {
            interpreter
                .p0_scan_frames
                .as_mut()
                .unwrap()
                .recycle_returns(1, words)
                .unwrap();
        }
        let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (2, 2, 0)
        );
    }
}
#[test]
fn scan_owner_r2_dropped_guards_and_first_status_survive() {
    let f = fixture();
    let (mut interpreter, mut frame, token, _) = prepare(&f);
    let before = identity(&frame);
    drop(
        CheckedScanReturn::prepare(
            interpreter.p0_scan_frames.as_mut().unwrap(),
            1,
            &f.module.functions[f.function],
            &f.lanes,
            &frame,
            interpreter.p0_s2_prepared.as_ref().unwrap(),
        )
        .unwrap(),
    );
    frame.values[f.lanes[4]] = None;
    interpreter.p0_s2_first_failure = Some(Failure::Index);
    let mut cleaned = false;
    assert!(
        interpreter
            .execute_block(
                &f.module.functions[f.function],
                f.entry,
                &mut frame,
                &mut cleaned
            )
            .is_err()
    );
    assert!(cleaned);
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
    assert_eq!(identity(&frame), before);
    assert!(
        interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_length(token)
            .is_err()
    );
    let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (2, 2, 0)
    );
}
#[test]
fn scan_owner_r2_pool_acquisition_sites_release_exact_prefix() {
    crate::compiler::private_p0_s1::l2_round2_tests::with_preview_for_runtime_test(|module| {
        assert!(module.private_p0_s1.is_none());
        assert!(
            Interpreter::p0_s2_observer_fixed_request_for_test()
                + Interpreter::p0_l1_observer_fixed_request_for_test()
                <= 16_384
        );
        let plan = derive_scan_frame_map_plan(module, 2).unwrap();
        assert_eq!((plan.arguments, plan.returns), (6, 5));
        let count = {
            let mut trace = P0ScanPoolTrace::default();
            let mut status = None;
            let pool = acquire_scan_frame_pool_observed(
                module,
                2,
                plan,
                plan.requested,
                &mut status,
                &mut |phase, site, pointer, bytes| trace.event(phase, site, pointer, bytes, None),
            )
            .unwrap();
            assert_eq!(status, None);
            assert!(!trace.overflow);
            assert_eq!(
                (trace.attempts, trace.acquired, trace.released),
                (11, 11, 0)
            );
            // Compare the recorded allocation identities to the actual retained
            // collections, in site order, before dropping any of those collections.
            let mut actual = [0usize; 16];
            let mut count = 0;
            actual[count] = pool.frames.as_ptr() as usize;
            count += 1;
            for frame in &pool.frames {
                let frame = frame.as_ref().unwrap();
                actual[count] = frame.values.as_values_slice().as_ptr() as usize;
                count += 1;
                actual[count] = frame.owned_values.as_values_slice().as_ptr() as usize;
                count += 1;
            }
            let buffers = pool.buffers.as_ref().unwrap();
            actual[count] = buffers.arguments.as_ptr() as usize;
            count += 1;
            for slot in &buffers.arguments {
                actual[count] = slot.heap_identity.unwrap().0;
                count += 1;
            }
            actual[count] = buffers.returns.as_ptr() as usize;
            count += 1;
            for slot in &buffers.returns {
                actual[count] = slot.heap_identity.unwrap().0;
                count += 1;
            }
            assert_eq!(count, trace.acquired);
            for (row, pointer) in trace.records[..count].iter().zip(&actual[..count]) {
                assert_eq!(row.identity, *pointer);
                assert_ne!(*pointer, 0);
                assert!(row.requested > 0);
            }
            assert_eq!(
                trace.records.iter().map(|row| row.requested).sum::<usize>()
                    + std::mem::size_of::<Option<scan_storage::PreparedFramePool>>(),
                plan.requested
            );
            drop(pool);
            trace.after_drop();
            assert_eq!(trace.released, trace.acquired);
            for row in &trace.records[..count] {
                assert_eq!(row.released_identity, row.identity);
            }
            count
        };
        {
            let mut status = None;
            let mut denied = P0ScanPoolTrace::default();
            assert_eq!(
                acquire_scan_frame_pool_observed(
                    module,
                    2,
                    plan,
                    plan.requested - 1,
                    &mut status,
                    &mut |phase, site, pointer, bytes| denied
                        .event(phase, site, pointer, bytes, None)
                )
                .err(),
                Some("Budget")
            );
            assert_eq!(denied, P0ScanPoolTrace::default());
            assert_eq!(status, None);
        }
        for site in 0..count {
            for after in [false, true] {
                for prior in [None, Some(Failure::Index)] {
                    let mut denied = P0ScanPoolTrace::default();
                    let mut status = prior;
                    let fault = Some(P0S2SourceFault::ScanPool {
                        site: site as u8,
                        after,
                    });
                    assert_eq!(
                        acquire_scan_frame_pool_observed(
                            module,
                            2,
                            plan,
                            plan.requested,
                            &mut status,
                            &mut |phase, current, pointer, bytes| denied
                                .event(phase, current, pointer, bytes, fault)
                        )
                        .err(),
                        Some("Allocation")
                    );
                    assert_eq!(
                        status,
                        Some(prior.unwrap_or(crate::lir::types::P0S1Failure::Allocation.into()))
                    );
                    assert!(!denied.overflow);
                    assert_eq!(denied.attempts, site + 1);
                    assert_eq!(denied.acquired, site + usize::from(after));
                    assert_eq!(denied.released, denied.acquired);
                    for row in &denied.records[..denied.acquired] {
                        assert_ne!(row.identity, 0);
                        assert_eq!(row.released_identity, row.identity);
                    }
                    assert!(
                        denied.records[denied.acquired..]
                            .iter()
                            .all(|row| row.identity == 0)
                    );
                }
            }
        }
    });
}
#[test]
fn scan_owner_r2_return_owner_refusals_precede_publication() {
    let f = fixture();
    for case in 0..4 {
        let (mut interpreter, mut frame, token, _) = prepare(&f);
        drop(
            CheckedScanReturn::prepare(
                interpreter.p0_scan_frames.as_mut().unwrap(),
                1,
                &f.module.functions[f.function],
                &f.lanes,
                &frame,
                interpreter.p0_s2_prepared.as_ref().unwrap(),
            )
            .unwrap(),
        );
        let mut lanes = f.lanes;
        match case {
            0 => frame.owned_values[f.atom] = None,
            1 => lanes[1] = lanes[0],
            2 => lanes[0] = lanes[1], // the active arena is omitted entirely
            3 => interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_frame_loan_count_for_test(token, 1)
                .unwrap(),
            _ => unreachable!(),
        }
        let cells = frame.values.as_values_slice().to_vec();
        let owners = frame.owned_values.as_values_slice().to_vec();
        let backing = interpreter
            .p0_scan_frames
            .as_ref()
            .unwrap()
            .buffers
            .as_ref()
            .unwrap()
            .returns[0]
            .heap_identity;
        let expected = if case == 3 {
            Failure::NotExclusive
        } else {
            Failure::InterpreterPlanNonpass
        };
        assert_eq!(
            CheckedScanReturn::prepare(
                interpreter.p0_scan_frames.as_mut().unwrap(),
                1,
                &f.module.functions[f.function],
                &lanes,
                &frame,
                interpreter.p0_s2_prepared.as_ref().unwrap()
            )
            .err(),
            Some(expected)
        );
        assert_eq!(frame.values.as_values_slice(), cells.as_slice());
        assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
        let slot = &interpreter
            .p0_scan_frames
            .as_ref()
            .unwrap()
            .buffers
            .as_ref()
            .unwrap()
            .returns[0];
        assert_eq!(slot.heap_identity, backing);
        assert!(slot.words.as_ref().unwrap().is_empty());
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(token),
            Ok(1)
        );
        // This covers pre-publication refusal only. The design's claim that a
        // damaged binding or live read loan then permits exact frame cleanup
        // conflicts with the unchanged CheckedScanCleanup preflight. Do not
        // repair the operand and count that as cleanup of the refused state.
        drop(frame);
        let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (2, 2, 0)
        );
    }
}


// H15-M01/M02: straight-line components, never the real SCAN loop. The
// Interpreter is validated on the genuine baseline; only this unadmitted
// physical fixture and its independently derived report are then substituted.
fn step_component_fixture() -> (Fixture, InstId, ValueId) {
    let mut f = fixture();
    assert!(f.module.private_p0_s1.is_none());
    let scalar = f.module.representations.builtins.machine_i64;
    let mut builder = LirFunctionBuilder::new(&mut f.module.functions[f.function]);
    let value = builder.append_instruction(
        f.entry,
        Instruction::IConst { value: 99 },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::Synthetic,
    )[0];
    let instruction = *f.module.functions[f.function].blocks[f.entry]
        .instructions
        .last()
        .unwrap();
    assert!(f.module.private_p0_s1.is_none());
    (f, instruction, value)
}

fn assert_real_pre_execution_row(
    interpreter: &Interpreter<'_>,
    f: &Fixture,
    at: Option<InstId>,
) -> FailureSite {
    let site = match at {
        Some(instruction) => FailureSite::Instruction {
            block: f.entry,
            instruction,
        },
        None => FailureSite::Terminator { block: f.entry },
    };
    let mut rows = interpreter
        .ownership_report
        .function(f.function)
        .unwrap()
        .pre_execution_sites()
        .iter()
        .filter(|row| row.site == site);
    assert_eq!(
        rows.next().unwrap().actions.as_slice(),
        &[CleanupAction::ReleaseAtom(f.atom)]
    );
    assert!(rows.next().is_none());
    site
}

fn source_free_step_baseline(f: &Fixture, constant: ValueId) {
    assert!(f.module.private_p0_s1.is_none());
    let (mut interpreter, mut frame, token, _) = prepare(f);
    let mut cleaned = true;
    let words = interpreter
        .execute_block(
            &f.module.functions[f.function],
            f.entry,
            &mut frame,
            &mut cleaned,
        )
        .unwrap();
    assert!(!cleaned, "successful return is not cleanup");
    assert_eq!(interpreter.p0_s2_first_failure, None);
    assert_eq!(interpreter.steps, 2);
    assert_eq!(frame.values[constant], Some(RuntimeValue::I64(99)));
    assert_eq!(
        words.as_slice(),
        &[
            RuntimeValue::P0S2Owner(token),
            RuntimeValue::I64(1),
            RuntimeValue::I64(2),
            RuntimeValue::I64(3),
            RuntimeValue::I64(4)
        ]
    );
    interpreter
        .p0_scan_frames
        .as_mut()
        .unwrap()
        .recycle_returns(1, words)
        .unwrap();
    interpreter
        .p0_s2_prepared
        .as_mut()
        .unwrap()
        .source_release(token)
        .unwrap();
    interpreter
        .scan_recycle_frame(1, false, cleaned, frame)
        .unwrap();
    let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (2, 2, 0)
    );
}

#[test]
fn scan_owner_r2r1_source_free_step_cuts_consume_exact_rows() {
    let (f, instruction, constant) = step_component_fixture();
    source_free_step_baseline(&f, constant);
    for at in [Some(instruction), None] {
        for prior in [None, Some(Failure::Index)] {
            let (mut interpreter, mut frame, token, task) = prepare(&f);
            assert_real_pre_execution_row(&interpreter, &f, at);
            let before = identity(&frame);
            interpreter.p0_s2_first_failure = prior;
            interpreter.p0_s2_source_fault = Some(P0S2SourceFault::BeforeStep {
                function: f.function,
                instruction: at,
            });
            let mut cleaned = false;
            assert_eq!(
                interpreter
                    .execute_block(
                        &f.module.functions[f.function],
                        f.entry,
                        &mut frame,
                        &mut cleaned
                    )
                    .unwrap_err(),
                ""
            );
            assert!(cleaned);
            assert_eq!(
                interpreter.p0_s2_first_failure,
                Some(prior.unwrap_or(Failure::InterpreterWork))
            );
            assert_eq!(
                interpreter.p0_s2_source_trace.step_cut_reached,
                Some((f.function, at))
            );
            assert_eq!(
                interpreter.p0_s2_source_trace.phases
                    [..usize::from(interpreter.p0_s2_source_trace.phase_count)],
                [1, 2]
            );
            assert_eq!(interpreter.p0_s2_source_trace.cleanup_budget_count, 1);
            assert!(!interpreter.p0_s2_source_trace.cleanup_budget_overflow);
            assert_eq!(interpreter.steps, u64::from(at.is_none()));
            assert_eq!(
                frame.values[constant],
                at.is_none().then_some(RuntimeValue::I64(99))
            );
            assert_eq!(frame.values[f.lanes[0]], None);
            assert_eq!(frame.owned_values[f.atom], None);
            assert_eq!(identity(&frame), before);
            assert!(
                interpreter
                    .p0_s2_prepared
                    .as_ref()
                    .unwrap()
                    .source_length(token)
                    .is_err()
            );
            assert_eq!(
                interpreter
                    .p0_s2_prepared
                    .as_mut()
                    .unwrap()
                    .source_read(task, true, 0),
                Ok(11)
            );
            // Only a genuinely discharged frame may pass the recycle gate.
            interpreter
                .scan_recycle_frame(1, true, cleaned, frame)
                .unwrap();
            let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
            assert_eq!(
                (
                    receipt.published_roots,
                    receipt.released_roots,
                    receipt.live_roots
                ),
                (2, 2, 0)
            );
        }
    }
}

#[test]
fn scan_owner_r2r1_step_cleanup_refusal_never_marks_completion() {
    let (f, instruction, constant) = step_component_fixture();
    source_free_step_baseline(&f, constant);
    for at in [Some(instruction), None] {
        for prior in [None, Some(Failure::Index)] {
            let (mut interpreter, mut frame, token, _) = prepare(&f);
            let site = assert_real_pre_execution_row(&interpreter, &f, at);
            let before = identity(&frame);
            interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_frame_loan_count_for_test(token, 1)
                .unwrap();
            interpreter.p0_s2_first_failure = prior;
            interpreter.p0_s2_source_fault = Some(P0S2SourceFault::BeforeStep {
                function: f.function,
                instruction: at,
            });
            let mut cleaned = true;
            assert_eq!(
                interpreter
                    .execute_block(
                        &f.module.functions[f.function],
                        f.entry,
                        &mut frame,
                        &mut cleaned
                    )
                    .unwrap_err(),
                ""
            );
            assert!(!cleaned);
            let first = Some(prior.unwrap_or(Failure::InterpreterWork));
            assert_eq!(interpreter.p0_s2_first_failure, first);
            assert_eq!(
                interpreter.p0_s2_source_trace.step_cut_reached,
                Some((f.function, at))
            );
            assert_eq!(
                interpreter.p0_s2_source_trace.phases
                    [..usize::from(interpreter.p0_s2_source_trace.phase_count)],
                [1]
            );
            assert_eq!(interpreter.p0_s2_source_trace.cleanup_budget_count, 1);
            assert_eq!(
                frame.values[constant],
                at.is_none().then_some(RuntimeValue::I64(99))
            );
            assert_eq!(
                frame.values[f.lanes[0]],
                Some(RuntimeValue::P0S2Owner(token))
            );
            assert_eq!(frame.owned_values[f.atom], Some(f.lanes[0]));
            assert_eq!(identity(&frame), before);
            assert_eq!(
                interpreter
                    .p0_s2_prepared
                    .as_ref()
                    .unwrap()
                    .source_check_frame_owner(token),
                Err(Failure::NotExclusive)
            );
            assert!(
                interpreter
                    .p0_scan_frames
                    .as_ref()
                    .unwrap()
                    .buffers
                    .as_ref()
                    .unwrap()
                    .returns[0]
                    .words
                    .as_ref()
                    .unwrap()
                    .is_empty()
            );
            // A separate test-only restoration permits disposal. This does NOT
            // turn the original refused cleanup into a completed cleanup.
            interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_frame_loan_count_for_test(token, 0)
                .unwrap();
            interpreter
                .cleanup_before_execution(&f.module.functions[f.function], site, &mut frame)
                .unwrap();
            assert!(!cleaned);
            assert_eq!(interpreter.p0_s2_first_failure, first);
            assert_eq!(frame.owned_values[f.atom], None);
            assert!(
                interpreter
                    .p0_s2_prepared
                    .as_ref()
                    .unwrap()
                    .source_length(token)
                    .is_err()
            );
            drop(frame);
            let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
            assert_eq!(
                (
                    receipt.published_roots,
                    receipt.released_roots,
                    receipt.live_roots
                ),
                (2, 2, 0)
            );
        }
    }
}

#[test]
fn scan_owner_r2r1_return_cleanup_refuses_a_live_loan() {
    let mut f = fixture();
    f.module.private_p0_s1 = None;
    for prior in [None, Some(Failure::Index)] {
        let (mut interpreter, mut frame, token, _) = prepare(&f);
        let site = assert_real_pre_execution_row(&interpreter, &f, None);
        drop(
            CheckedScanReturn::prepare(
                interpreter.p0_scan_frames.as_mut().unwrap(),
                1,
                &f.module.functions[f.function],
                &f.lanes,
                &frame,
                interpreter.p0_s2_prepared.as_ref().unwrap(),
            )
            .unwrap(),
        );
        let cells = frame.values.as_values_slice().to_vec();
        let owners = frame.owned_values.as_values_slice().to_vec();
        let before = identity(&frame);
        interpreter
            .p0_s2_prepared
            .as_mut()
            .unwrap()
            .source_frame_loan_count_for_test(token, 1)
            .unwrap();
        interpreter.p0_s2_first_failure = prior;
        let mut cleaned = true;
        assert_eq!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleaned
                )
                .unwrap_err(),
            ""
        );
        assert!(!cleaned);
        let first = Some(prior.unwrap_or(Failure::NotExclusive));
        assert_eq!(interpreter.p0_s2_first_failure, first);
        assert_eq!(
            interpreter.p0_s2_source_trace.phases
                [..usize::from(interpreter.p0_s2_source_trace.phase_count)],
            [1]
        );
        assert_eq!(interpreter.p0_s2_source_trace.cleanup_budget_count, 1);
        assert_eq!(frame.values.as_values_slice(), cells.as_slice());
        assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
        assert_eq!(identity(&frame), before);
        assert!(
            interpreter
                .p0_scan_frames
                .as_ref()
                .unwrap()
                .buffers
                .as_ref()
                .unwrap()
                .returns[0]
                .words
                .as_ref()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_check_frame_owner(token),
            Err(Failure::NotExclusive)
        );
        // Recovery is tested against the restored state, explicitly separate
        // from the original Return and its failed cleanup transaction.
        interpreter
            .p0_s2_prepared
            .as_mut()
            .unwrap()
            .source_frame_loan_count_for_test(token, 0)
            .unwrap();
        interpreter
            .cleanup_before_execution(&f.module.functions[f.function], site, &mut frame)
            .unwrap();
        assert!(!cleaned);
        assert_eq!(interpreter.p0_s2_first_failure, first);
        assert_eq!(frame.owned_values[f.atom], None);
        drop(frame);
        let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (2, 2, 0)
        );
    }
}

#[test]
fn scan_owner_r2r1_source_free_cuts_without_pool_keep_legacy_scope() {
    let (f, instruction, constant) = step_component_fixture();
    source_free_step_baseline(&f, constant);
    for at in [Some(instruction), None] {
        let (mut interpreter, mut frame, token, _) = prepare(&f);
        assert_real_pre_execution_row(&interpreter, &f, at);
        drop(interpreter.p0_scan_frames.take().unwrap());
        interpreter.p0_s2_source_fault = Some(P0S2SourceFault::BeforeStep {
            function: f.function,
            instruction: at,
        });
        let mut cleaned = true;
        assert_eq!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleaned
                )
                .unwrap_err(),
            ""
        );
        assert!(!cleaned);
        assert_eq!(
            interpreter.p0_s2_first_failure,
            Some(Failure::InterpreterWork)
        );
        assert_eq!(
            interpreter.p0_s2_source_trace.step_cut_reached,
            Some((f.function, at))
        );
        assert_eq!(interpreter.p0_s2_source_trace.cleanup_budget_count, 0);
        assert_eq!(
            frame.values[f.lanes[0]],
            Some(RuntimeValue::P0S2Owner(token))
        );
        assert_eq!(frame.owned_values[f.atom], Some(f.lanes[0]));
        assert_eq!(
            frame.values[constant],
            at.is_none().then_some(RuntimeValue::I64(99))
        );
        interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_check_frame_owner(token)
            .unwrap();
        // Legacy scope preservation only; no exact-cleanup claim without pool.
        drop(frame);
        interpreter
            .p0_s2_prepared
            .as_mut()
            .unwrap()
            .source_release(token)
            .unwrap();
        let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (2, 2, 0)
        );
    }
}
use super::scan_owner::{
    CleanupViews, ScanCategory, ScanLedger, ScanLedgerInputs, ScanRuntimeRealization,
};
use crate::lir::ownership_validator::{FailureAtomicity, FunctionOwnershipValidationReport};

fn scan_preview() -> crate::compiler::private_p0_s1::executable_lir::PrivateScanRuntimePreview {
    crate::compiler::private_p0_s1::l2_round2_tests::preview_for_runtime_test()
}

#[test]
fn scan_owner_r2_realization_accepts_canonical_preview() {
    let preview = scan_preview();
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    let realized =
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
    assert_eq!(preview.rows.len(), 1);
    assert_eq!(realized.function, preview.rows[0].function);
    let f = &preview.module.functions[realized.function];
    let expected_sites: usize = f.blocks.values().map(|b| b.instructions.len() + 1).sum();
    assert_eq!(realized.sites, expected_sites);
    for (i, atom) in realized.owner_atoms.iter().enumerate() {
        assert!(!realized.owner_atoms[..i].contains(atom));
    }
    assert_eq!(preview.rows[0].tail_values[2..], preview.rows[0].saved[3..]);
    println!("A1 preview only: {realized:?}; no acquisition or execution");
}

/// A changed borrowed view of a real validator report. This does not construct
/// a report or pass changed cleanup rows to the interpreter.
struct ChangedView<'a> {
    real: &'a FunctionOwnershipValidationReport,
    site: FailureSite,
    mode: u8,
    actions: Vec<CleanupAction>,
}
impl CleanupViews for ChangedView<'_> {
    fn function(&self) -> LirFunctionId {
        self.real.function_id()
    }
    fn pre_len(&self) -> usize {
        self.real.pre_execution_sites().len()
    }
    fn pre(&self, index: usize) -> (FailureSite, &[CleanupAction]) {
        let row = &self.real.pre_execution_sites()[index];
        if row.site == self.site && self.mode != 1 {
            (row.site, &self.actions)
        } else {
            (row.site, &row.actions)
        }
    }
    fn fail_len(&self) -> usize {
        self.real.failure_sites().len()
    }
    fn fail(&self, index: usize) -> (FailureSite, FailureAtomicity, &[CleanupAction]) {
        let row = &self.real.failure_sites()[index];
        if row.site() == self.site && self.mode == 1 {
            (row.site(), row.atomicity(), &self.actions)
        } else {
            (row.site(), row.atomicity(), row.actions())
        }
    }
}

#[test]
fn scan_owner_r2_realization_refuses_changed_report_and_row() {
    let preview = scan_preview();
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    let realized =
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
    let row = preview.rows[0];
    let real = report.function(row.function).unwrap();
    let cases = [
        (FailureSite::Terminator { block: row.commit }, 0, vec![], 5),
        (
            FailureSite::Instruction {
                block: row.commit,
                instruction: row.critical[8],
            },
            1,
            vec![
                CleanupAction::ReleaseAtom(realized.owner_atoms[2]),
                CleanupAction::ReleaseAtom(realized.owner_atoms[1]),
            ],
            4,
        ),
        (
            FailureSite::Instruction {
                block: row.commit,
                instruction: row.critical[7],
            },
            2,
            vec![CleanupAction::ReleaseAtom(realized.owner_atoms[0])],
            4,
        ),
    ];
    for (site, mode, actions, expected) in cases {
        let changed = ChangedView {
            real,
            site,
            mode,
            actions,
        };
        assert_eq!(
            ScanRuntimeRealization::check_views(&preview.module, &preview.rows, 2, &changed),
            Err(expected)
        );
    }
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &[row, row], 2),
        Err(1)
    );
    let mut changed = row;
    changed.function = preview
        .module
        .functions
        .keys()
        .find(|id| *id != row.function)
        .unwrap();
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &[changed], 2),
        Err(1)
    );
    changed = row;
    changed.critical.swap(1, 2);
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &[changed], 2),
        Err(2)
    );
    changed = row;
    changed.read_inputs[0][0] = row.header_values[1];
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &[changed], 2),
        Err(6)
    );
    changed = row;
    changed.saved[0] = row.saved[1];
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &[changed], 2),
        Err(8)
    );
    // The whole backedge predicate sees this incoherent row before K3.
    changed = row;
    changed.tail_values[1] = row.header_values[1];
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &[changed], 2),
        Err(2)
    );
}

#[test]
fn scan_owner_r2_write_has_no_suffix_even_when_infallible() {
    for checked in [false, true] {
        let mut preview = scan_preview();
        let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
        let row = preview.rows[0];
        let function = &mut preview.module.functions[row.function];
        let mut builder = LirFunctionBuilder::new(function);
        builder.append_instruction(
            row.commit,
            if checked {
                Instruction::IAddChecked {
                    lhs: row.saved[0],
                    rhs: row.saved[1],
                }
            } else {
                Instruction::IConst { value: 0 }
            },
            &[row.representations[2]],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        );
        let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
        assert_eq!(
            ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2),
            Err(2)
        );
    }
}

fn preview_account() -> (ScanLedger, P0S1Profile, InterpreterLimits) {
    use std::mem::size_of;
    let preview = scan_preview();
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    let realized =
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
    let plan = derive_scan_frame_map_plan(&preview.module, 2).unwrap();
    let values = preview
        .module
        .functions
        .values()
        .map(|f| f.values.len())
        .max()
        .unwrap();
    let owners = preview
        .module
        .functions
        .values()
        .map(|f| f.ownership_provenance.atoms.len())
        .max()
        .unwrap();
    let mut arguments = 0;
    let mut returns = 0;
    // Keep the actual edge operands, independently of the runtime width helper.
    // Function-entry parameters are supplied by the call buffer, not this one.
    let mut transfers = Vec::new();
    for (function_id, function) in preview.module.functions.iter() {
        arguments = arguments.max(function.abi_signature.params.len());
        returns = returns.max(function.abi_signature.returns.len());
        for instruction in function.instructions.values() {
            arguments = arguments.max(match &instruction.operation {
                Instruction::CallStatic { args, .. } => args.len(),
                Instruction::CallIndirect { arguments, .. } => arguments.len(),
                _ => 0,
            });
        }
        for (block_id, block) in function.blocks.iter() {
            let mut edge = |target: BlockId, args: &[ValueId]| {
                assert_eq!(function.blocks[target].params.len(), args.len());
                transfers.push((function_id, block_id, target, args.to_vec()));
            };
            match &block.terminator.as_ref().unwrap().operation {
                Terminator::Return { values } => returns = returns.max(values.len()),
                Terminator::Jump { target, args } => edge(*target, args),
                Terminator::Branch { then_target, then_args, else_target, else_args, .. } => {
                    edge(*then_target, then_args);
                    edge(*else_target, else_args);
                }
                Terminator::Switch { arms, default_target, default_args, .. } => {
                    for arm in arms { edge(arm.target, &arm.args); }
                    edge(*default_target, default_args);
                }
                Terminator::Trap { .. } | Terminator::AbortInvalidSumTag { .. }
                    | Terminator::Unreachable => {}
            }
        }
    }
    let transfer = transfers.iter().map(|(_, _, _, args)| args.len()).max().unwrap();
    let scan_row = &preview.rows[0];
    let scan = &preview.module.functions[scan_row.function];
    let entry = scan.entry_block.unwrap();
    assert_eq!(scan.blocks[entry].params.len(), 6); // environment + task/arena/i/s/q
    assert_eq!(scan.abi_signature.params.len(), 6);
    assert_eq!(scan.blocks[scan_row.header].params.as_slice(), &scan_row.header_values[1..]);
    let region = crate::lir::task_loop::physical_region(scan).unwrap();
    let exit = BlockId::from_u32(region.exit);
    let exit_edges = transfers.iter().filter(|(owner, _, target, _)|
        *owner == scan_row.function && *target == exit).collect::<Vec<_>>();
    assert!(!exit_edges.is_empty());
    // The widest SCAN edge carries arena, index, sum, remaining fuel, exit tag.
    for (_, _, _, args) in &exit_edges {
        assert_eq!(args.len(), 5);
        assert_eq!(scan.values[args[0]].representation, scan_row.representations[1]);
        assert!(args[1..].iter().all(|v|
            scan.values[*v].representation == scan_row.representations[2]));
    }
    assert_eq!(transfer, 5);
    assert!(!transfers.iter().any(|(owner, _, target, _)|
        *owner == scan_row.function && *target == entry));
    println!("R7 transfer census: {transfers:?}; SCAN entry={entry:?}, header={:?}, exit={exit:?}",
        scan_row.header);
    let independent_pool = size_of::<Option<PreparedFramePool>>()
        + 2 * (size_of::<Option<InterpreterFrame>>()
            + values * size_of::<Option<RuntimeValue>>()
            + owners * size_of::<Option<ValueId>>())
        + if arguments == 0 && returns == 0 {
            0
        } else {
            4 * size_of::<BufferSlot>()
                + 2 * (if arguments > 4 {
                    arguments * size_of::<RuntimeValue>()
                } else {
                    0
                })
                + 2 * (if returns > 4 {
                    returns * size_of::<RuntimeValue>()
                } else {
                    0
                })
        };
    assert_eq!(plan.requested, independent_pool);
    assert_eq!((plan.arguments, plan.returns), (arguments, returns));
    assert_eq!(realized.transfer_width, transfer);
    // The prepared entrance has one live RcHeap caller environment, its one
    // allocation event and one root token (the unchanged entry class checks).
    // Reserve its three final-release events and the successor root-token slot.
    // Source census values come from E2's independently frozen old core oracle.
    let env = preview.bound.environments + 1;
    let events = preview.bound.environments * 4 + 3 + 1;
    let plans = preview.plan_slots.max(4);
    let captures = preview.bound.capture_values;
    assert!(preview.captures.iter().all(|width| *width <= captures));
    assert!(preview.module.functions.get(preview.entry).is_some());
    let setup = [
        P0S1Profile::setup_request(3).unwrap(),
        8,
        (env * size_of::<EnvironmentObject>()) as u64,
        (events * size_of::<OwnershipEvent>()) as u64,
        (plans * size_of::<Option<EnvironmentHandle>>()) as u64,
        (captures * size_of::<RuntimeValue>()) as u64,
        (2 * size_of::<EnvironmentHandle>()) as u64,
        (transfer * size_of::<RuntimeValue>()) as u64,
        independent_pool as u64,
    ];
    let sum: u64 = setup.iter().sum();
    let account = scan_owner::ledger(ScanLedgerInputs {
        module: &preview.module,
        realization: &realized,
        plan,
        environments: env,
        events,
        plans,
        captures,
        roots: 2,
        lengths: [4, 1, 4],
        entry_combined_setup: sum,
    })
    .unwrap();
    assert_eq!(account.setup, setup);
    assert_eq!(account.setup_total, sum);
    assert_eq!((account.payload, account.initialization), (72, 14));
    assert_eq!(
        account.workspace.module_functions,
        preview.module.functions.len()
    );
    assert_eq!(account.workspace.report_pre_sites, realized.sites);
    assert!(account.workspace.deep_bytes_open && account.workspace.work_stack_provider_open);
    assert_eq!(
        account.workspace.fixed_result_bytes,
        size_of::<ScanLedger>() + size_of::<ScanRuntimeRealization>()
    );
    let limits = InterpreterLimits {
        max_call_depth: 2,
        max_steps: 100_000,
    };
    let profile = P0S1Profile {
        root_records: 3,
        terminal_records: 3,
        setup_request_bytes: sum,
        payload_request_bytes: 72,
        initialization_words: 14,
    };
    println!("A3 {account:?}; profile={profile:?}; horizons={limits:?}; workspace OPEN");
    (account, profile, limits)
}

#[test]
fn scan_owner_r2_ledger_matches_independent_count_on_preview() {
    let (account, profile, limits) = preview_account();
    account.fit(profile, limits).unwrap();
}

#[test]
fn scan_owner_r2_fit_exact_and_one_short_per_category() {
    let (account, profile, limits) = preview_account();
    account.fit(profile, limits).unwrap();
    let mut short = profile;
    short.root_records = 2;
    assert_eq!(
        account.fit(short, limits),
        Err((ScanCategory::RootClass, Failure::InterpreterPlanNonpass))
    );
    short = profile;
    short.terminal_records -= 1;
    assert_eq!(
        account.fit(short, limits),
        Err((ScanCategory::Terminals, P0S1Failure::TerminalBudget.into()))
    );
    short = profile;
    short.payload_request_bytes -= 1;
    assert_eq!(
        account.fit(short, limits),
        Err((ScanCategory::Payload, P0S1Failure::PayloadBudget.into()))
    );
    short = profile;
    short.initialization_words -= 1;
    assert_eq!(
        account.fit(short, limits),
        Err((
            ScanCategory::Initialization,
            P0S1Failure::InitializationBudget.into()
        ))
    );
    short = profile;
    short.setup_request_bytes -= 1;
    assert_eq!(
        account.fit(short, limits),
        Err((ScanCategory::Total, P0S1Failure::SetupBudget.into()))
    );
    let categories = [
        ScanCategory::Store,
        ScanCategory::PreparedHeader,
        ScanCategory::Environments,
        ScanCategory::Events,
        ScanCategory::Plans,
        ScanCategory::Captures,
        ScanCategory::RootTokens,
        ScanCategory::Transfer,
        ScanCategory::Pool,
    ];
    for (index, category) in categories.into_iter().enumerate() {
        assert!(
            account.setup[index] > 0,
            "one-short subject must have a nonzero assignment: {category:?}"
        );
        let mut assigned = account.setup;
        assigned[index] -= 1;
        assert_eq!(
            account.fit_assignments(profile, limits, assigned),
            Err((category, P0S1Failure::SetupBudget.into()))
        );
    }
    let mut changed = account;
    changed.setup_total += 1;
    assert_eq!(
        changed.fit(profile, limits),
        Err((ScanCategory::Total, P0S1Failure::SetupBudget.into()))
    );
    // A static ledger does not promise that a run fits either live horizon.
    account
        .fit(
            profile,
            InterpreterLimits {
                max_steps: 1,
                ..limits
            },
        )
        .unwrap();
}

#[test]
fn scan_owner_r2_store_preparation_t4_profile() {
    let mut store = P0S2PreparedBacking::prepare(
        P0S1Profile {
            root_records: 3,
            terminal_records: 3,
            setup_request_bytes: P0S1Profile::setup_request(3).unwrap() + 8,
            payload_request_bytes: 72,
            initialization_words: 14,
        },
        &[
            P0S2BackingSpec::task(4),
            P0S2BackingSpec::task(1),
            P0S2BackingSpec::arena(4),
        ],
    )
    .ok()
    .unwrap();
    store.source_import(&[11, 23, 37, 41]).unwrap();
    store.source_import(&[2]).unwrap();
    let arena = store.source_new_zero(4).unwrap();
    assert_eq!(arena.generation(), 1);
    store.source_check_frame_owner(arena).unwrap();
    store.source_release(arena).unwrap();
    let receipt = store.finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (3, 3, 0)
    );
}

#[test]
fn scan_owner_r2_validated_interpreter_refuses_preview_module() {
    let preview = scan_preview();
    let error = Interpreter::validate(&preview.module)
        .err()
        .expect("unadmitted preview must refuse");
    assert_eq!(
        error,
        "LIR validation failed before interpretation: private executable source authority is missing or detached"
    );
}

use crate::lir::types::P0S1Failure;

use crate::lir::function::ValueDefinition;
use crate::lir::provenance::{BorrowOrigin, BorrowRoot};
use crate::lir::types::{BorrowSource, P0S2Operation};
use crate::pcg::private_p0_s1::PrivateP0S1Operation as ScanPrimitive;

struct ScanStepFixture {
    baseline: LirModule,
    module: LirModule,
    function: LirFunctionId,
    entry: BlockId,
    parameters: [ValueId; 4],
    outputs: [ValueId; 4],
    owner_values: [ValueId; 4],
    owner_atoms: [OwnershipAtomId; 4],
    task_values: [ValueId; 2],
    critical: [InstId; 9],
    alias: ValueId,
    length: InstId,
}
fn step_instruction(function: &LirFunction, value: ValueId) -> InstId {
    let ValueDefinition::InstructionResult { instruction, .. } = function.values[value].definition
    else {
        panic!("instruction result")
    };
    instruction
}
fn step_owned(function: &mut LirFunction, value: ValueId) -> OwnershipAtomId {
    let representation = function.values[value].representation;
    let atom = function
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::CallResult);
    function.values[value].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    function.values[value].ownership_atom = Some(atom).into();
    function
        .ownership_provenance
        .record_bundle(smallvec![value], representation, Some(atom));
    atom
}
fn scan_step_fixture() -> ScanStepFixture {
    use crate::lir::module::OwnershipClass;
    let baseline = seed();
    let mut module = component_seed();
    let mut table = module.representations.to_builder();
    let arena = table
        .entries
        .iter()
        .find(|(_, row)| row.kind.is_p0_i64_sequence() && row.ownership == OwnershipClass::Managed)
        .unwrap()
        .0;
    let scalar = table.builtins.machine_i64;
    let mut task_row = table.entries[arena].clone();
    task_row.ownership = OwnershipClass::BorrowableReference;
    let task = table.entries.push(task_row);
    let pair = table
        .push_p0_logical_aggregate(
            smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
            &[task, arena],
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    let outer = table
        .push_p0_logical_aggregate(
            smallvec![
                LirType::EnvironmentRef,
                LirType::EnvironmentRef,
                LirType::I64
            ],
            &[pair, scalar],
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = table.freeze().unwrap();
    let signature = AbiSignature {
        params: (0..4)
            .map(|i| AbiParameter {
                ty: if i == 0 {
                    LirType::EnvironmentRef
                } else {
                    LirType::I64
                },
                representation: if i == 0 { arena } else { scalar },
                role: AbiParameterRole::User,
                ownership: if i == 0 {
                    ParameterOwnership::Consumed
                } else {
                    ParameterOwnership::Trivial
                },
            })
            .collect(),
        returns: (0..4)
            .map(|i| AbiResult {
                ty: if i == 0 {
                    LirType::EnvironmentRef
                } else {
                    LirType::I64
                },
                representation: if i == 0 { arena } else { scalar },
                ownership: if i == 0 {
                    ResultOwnership::Produced
                } else {
                    ResultOwnership::Trivial
                },
            })
            .collect(),
    };
    let mut function = LirFunction::new_runtime_shim(
        "r2-single-scan-step".into(),
        signature,
        SourceAnchor::Synthetic,
    );
    function.calling_convention = crate::lir::function::LirCallingConvention::RuntimeCallback;
    let (entry, parameters) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let entry = b.create_block();
        b.set_entry_block(entry).unwrap();
        let parameters: [ValueId; 4] = std::array::from_fn(|i| {
            b.append_block_parameter(
                entry,
                if i == 0 { arena } else { scalar },
                if i == 0 {
                    LirType::EnvironmentRef
                } else {
                    LirType::I64
                },
                SourceAnchor::Synthetic,
            )
        });
        (entry, parameters)
    };
    let ah = function
        .ownership_provenance
        .create_owned_atom(arena, OwnershipAtomSource::Parameter(0));
    function.values[parameters[0]].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(0),
    };
    function.values[parameters[0]].ownership_atom = Some(ah).into();
    function
        .ownership_provenance
        .record_bundle(smallvec![parameters[0]], arena, Some(ah));
    let (zero, one, imported) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let zero = b.append_instruction(
            entry,
            Instruction::IConst { value: 0 },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let one = b.append_instruction(
            entry,
            Instruction::IConst { value: 1 },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let imported = b.append_instruction(
            entry,
            Instruction::P0S2 {
                operation: P0S2Operation::Import,
                operands: smallvec![zero],
            },
            &[task],
            &[LirType::EnvironmentRef],
            SourceAnchor::Synthetic,
        )[0];
        (zero, one, imported)
    };
    let import = step_instruction(&function, imported);
    let borrowed = function.ownership_provenance.create_borrowed_atom(
        task,
        BorrowRoot::P0TaskImport {
            instruction: import,
        },
        None,
        BorrowOrigin::P0TaskImport {
            instruction: import,
        },
    );
    function.values[imported].ownership = ValueOwnership::Borrowed {
        source: BorrowSource::Projection,
    };
    function.values[imported].ownership_atom = Some(borrowed).into();
    let crate::lir::provenance::OwnershipAtomOrigin::Borrowed { region } =
        function.ownership_provenance.atoms[borrowed].origin
    else {
        panic!("task region")
    };
    let loan_bundle = function
        .ownership_provenance
        .record_bundle_with_field_atoms(
            smallvec![imported, parameters[0]],
            pair,
            Some(ah),
            smallvec![Some(borrowed).into(), Some(ah).into()],
        );
    let alias = LirFunctionBuilder::new(&mut function).append_instruction(
        entry,
        Instruction::P0Project {
            source: loan_bundle,
            schema: pair,
            primitive: ScanPrimitive::BorrowField1,
            field: 1,
            values: smallvec![parameters[0]],
            owner: None,
        },
        &[arena],
        &[LirType::EnvironmentRef],
        SourceAnchor::Synthetic,
    )[0];
    let loan = function.ownership_provenance.create_borrowed_atom(
        arena,
        BorrowRoot::OwnedAtom(ah),
        None,
        BorrowOrigin::Projection {
            source: loan_bundle,
            component: 1,
        },
    );
    function.values[alias].ownership = ValueOwnership::Borrowed {
        source: BorrowSource::Projection,
    };
    function.values[alias].ownership_atom = Some(loan).into();
    let length_value = LirFunctionBuilder::new(&mut function).append_instruction(
        entry,
        Instruction::P0S1 {
            operation: crate::lir::types::P0S1Operation::Length,
            input: alias,
        },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::Synthetic,
    )[0];
    let length = step_instruction(&function, length_value);
    let scalars = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let xwrite = b.append_instruction(
            entry,
            Instruction::P0S2 {
                operation: P0S2Operation::ReadTask,
                operands: smallvec![imported, parameters[1]],
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let xnext = b.append_instruction(
            entry,
            Instruction::P0S2 {
                operation: P0S2Operation::ReadTask,
                operands: smallvec![imported, parameters[1]],
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let swrite = b.append_instruction(
            entry,
            Instruction::IAddChecked {
                lhs: parameters[2],
                rhs: xwrite,
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let inext = b.append_instruction(
            entry,
            Instruction::IAddChecked {
                lhs: parameters[1],
                rhs: one,
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let snext = b.append_instruction(
            entry,
            Instruction::IAddChecked {
                lhs: parameters[2],
                rhs: xnext,
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        let qnext = b.append_instruction(
            entry,
            Instruction::ISubChecked {
                lhs: parameters[3],
                rhs: one,
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::Synthetic,
        )[0];
        [xwrite, xnext, swrite, inext, snext, qnext]
    };
    let outer_bundle = function
        .ownership_provenance
        .record_bundle_with_field_atoms(
            smallvec![imported, parameters[0], zero],
            outer,
            Some(ah),
            smallvec![Some(borrowed).into(), Some(ah).into(), None.into()],
        );
    let take1 = LirFunctionBuilder::new(&mut function).append_instruction(
        entry,
        Instruction::P0Project {
            source: outer_bundle,
            schema: outer,
            primitive: ScanPrimitive::TakeField0,
            field: 0,
            values: smallvec![imported, parameters[0]],
            owner: Some(parameters[0]),
        },
        &[task, arena],
        &[LirType::EnvironmentRef, LirType::EnvironmentRef],
        SourceAnchor::Synthetic,
    );
    let task_out = function.ownership_provenance.create_borrowed_atom(
        task,
        BorrowRoot::P0TaskImport {
            instruction: import,
        },
        Some(region),
        BorrowOrigin::Projection {
            source: outer_bundle,
            component: 0,
        },
    );
    function.values[take1[0]].ownership = ValueOwnership::Borrowed {
        source: BorrowSource::Projection,
    };
    function.values[take1[0]].ownership_atom = Some(task_out).into();
    let a1 = step_owned(&mut function, take1[1]);
    let pair_bundle = function
        .ownership_provenance
        .record_bundle_with_field_atoms(
            smallvec![take1[0], take1[1]],
            pair,
            Some(a1),
            smallvec![Some(task_out).into(), Some(a1).into()],
        );
    let take2 = LirFunctionBuilder::new(&mut function).append_instruction(
        entry,
        Instruction::P0Project {
            source: pair_bundle,
            schema: pair,
            primitive: ScanPrimitive::TakeField1,
            field: 1,
            values: smallvec![take1[1]],
            owner: Some(take1[1]),
        },
        &[arena],
        &[LirType::EnvironmentRef],
        SourceAnchor::Synthetic,
    )[0];
    let a2 = step_owned(&mut function, take2);
    let written = LirFunctionBuilder::new(&mut function).append_instruction(
        entry,
        Instruction::P0S2 {
            operation: P0S2Operation::Write,
            operands: smallvec![take2, parameters[1], scalars[2]],
        },
        &[arena],
        &[LirType::EnvironmentRef],
        SourceAnchor::Synthetic,
    )[0];
    let aw = step_owned(&mut function, written);
    let outputs = [written, scalars[3], scalars[4], scalars[5]];
    LirFunctionBuilder::new(&mut function)
        .terminate(
            entry,
            Terminator::Return {
                values: outputs.into_iter().collect(),
            },
            SourceAnchor::Synthetic,
        )
        .unwrap();
    let mut critical = [import; 9];
    for i in 0..6 {
        critical[i] = step_instruction(&function, scalars[i]);
    }
    critical[6] = step_instruction(&function, take1[0]);
    critical[7] = step_instruction(&function, take2);
    critical[8] = step_instruction(&function, written);
    let function = module.functions.push(function);
    // The complete real ownership report must succeed before any dispatch.
    component_report(&module).unwrap();
    ScanStepFixture {
        baseline,
        module,
        function,
        entry,
        parameters,
        outputs,
        owner_values: [parameters[0], take1[1], take2, written],
        owner_atoms: [ah, a1, a2, aw],
        task_values: [imported, take1[0]],
        critical,
        alias,
        length,
    }
}
fn prepare_step<'a>(f: &'a ScanStepFixture, task: &[i64; 4]) -> (Interpreter<'a>, P0S2Token) {
    let report = component_report(&f.module).unwrap();
    let mut interpreter = Interpreter::validate(&f.baseline).unwrap();
    interpreter.module = &f.module;
    interpreter.ownership_report = report;
    let plan = derive_scan_frame_map_plan(&f.module, 1).unwrap();
    interpreter.p0_scan_frames =
        Some(acquire_scan_frame_pool(&f.module, 1, plan, plan.requested, &mut None).unwrap());
    let mut store = P0S2PreparedBacking::prepare(
        P0S1Profile {
            root_records: 3,
            terminal_records: 3,
            setup_request_bytes: P0S1Profile::setup_request(3).unwrap() + 8,
            payload_request_bytes: 72,
            initialization_words: 14,
        },
        &[
            P0S2BackingSpec::task(4),
            P0S2BackingSpec::task(1),
            P0S2BackingSpec::arena(4),
        ],
    )
    .ok()
    .unwrap();
    store.source_import(task).unwrap();
    store.source_import(&[0]).unwrap();
    let token = store.source_new_zero(4).unwrap();
    interpreter.p0_s2_prepared = Some(store);
    interpreter.call_depth = 1;
    (interpreter, token)
}
fn step_frame(
    interpreter: &mut Interpreter<'_>,
    f: &ScanStepFixture,
    token: P0S2Token,
    state: [i64; 3],
) -> InterpreterFrame {
    let mut frame = interpreter
        .p0_scan_frames
        .as_mut()
        .unwrap()
        .take(
            1,
            FrameId::from_u32(0),
            f.function,
            &f.module.functions[f.function],
        )
        .unwrap();
    assert!(frame.values.values().all(|v| v.is_none()));
    assert!(frame.owned_values.values().all(|v| v.is_none()));
    frame.values[f.parameters[0]] = Some(RuntimeValue::P0S2Owner(token));
    frame.owned_values[f.owner_atoms[0]] = Some(f.parameters[0]);
    for i in 0..3 {
        frame.values[f.parameters[1 + i]] = Some(RuntimeValue::I64(state[i]));
    }
    frame
}
fn recycle_step(interpreter: &mut Interpreter<'_>, frame: InterpreterFrame) {
    let pool = interpreter.p0_scan_frames.as_mut().unwrap();
    pool.recycle(1, frame).ok().unwrap();
    assert!(
        pool.frames[0]
            .as_ref()
            .unwrap()
            .values
            .values()
            .all(|v| v.is_none())
    );
    assert!(
        pool.frames[0]
            .as_ref()
            .unwrap()
            .owned_values
            .values()
            .all(|v| v.is_none())
    );
}
fn normal_step(
    interpreter: &mut Interpreter<'_>,
    f: &ScanStepFixture,
    token: P0S2Token,
    state: [i64; 3],
) -> (P0S2Token, [i64; 3]) {
    let mut frame = step_frame(interpreter, f, token, state);
    let maps = identity(&frame);
    let mut cleaned = false;
    let output = interpreter
        .execute_block(
            &f.module.functions[f.function],
            f.entry,
            &mut frame,
            &mut cleaned,
        )
        .unwrap();
    assert!(!cleaned);
    assert_eq!(identity(&frame), maps);
    assert_eq!(output.len(), 4);
    let RuntimeValue::P0S2Owner(next) = output[0] else {
        panic!("owned successor")
    };
    let state = [
        output[1].clone().as_i64().unwrap(),
        output[2].clone().as_i64().unwrap(),
        output[3].clone().as_i64().unwrap(),
    ];
    assert_eq!(next.ordinal(), token.ordinal());
    assert_eq!(next.generation(), token.generation() + 3);
    for i in 0..3 {
        assert_eq!(frame.values[f.owner_values[i]], None);
        assert_eq!(frame.owned_values[f.owner_atoms[i]], None);
    }
    assert_eq!(
        frame.values[f.outputs[0]],
        Some(RuntimeValue::P0S2Owner(next))
    );
    assert_eq!(frame.owned_values[f.owner_atoms[3]], Some(f.outputs[0]));
    let task = interpreter
        .p0_s2_prepared
        .as_ref()
        .unwrap()
        .source_task(0)
        .unwrap();
    for id in f.task_values {
        assert_eq!(frame.values[id], Some(RuntimeValue::P0S2Task(task)));
    }
    interpreter
        .p0_scan_frames
        .as_mut()
        .unwrap()
        .recycle_returns(1, output)
        .unwrap();
    // Ownership moves to the test caller through the successful Return. The
    // frame recycle clears aliases only; it must not release that owner.
    recycle_step(interpreter, frame);
    interpreter
        .p0_s2_prepared
        .as_ref()
        .unwrap()
        .source_check_frame_owner(next)
        .unwrap();
    (next, state)
}
fn finish_step(mut interpreter: Interpreter<'_>, token: Option<P0S2Token>) {
    let mut store = interpreter.p0_s2_prepared.take().unwrap();
    let task = store.source_task(0).unwrap();
    assert!(store.source_read(task, true, 0).is_ok());
    if let Some(token) = token {
        store.source_release(token).unwrap();
    }
    let receipt = store.finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (3, 3, 0)
    );
}

#[test]
fn scan_owner_r2_one_step_transaction_matches_t4_step_one() {
    let f = scan_step_fixture();
    let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
    let (next, state) = normal_step(&mut interpreter, &f, token, [0, 0, 1]);
    assert_eq!(state, [1, 11, 0]);
    assert_eq!(next.generation(), 4);
    let store = interpreter.p0_s2_prepared.as_mut().unwrap();
    assert_eq!(
        (0..4)
            .map(|i| store.source_read(next, false, i).unwrap())
            .collect::<Vec<_>>(),
        [11, 0, 0, 0]
    );
    finish_step(interpreter, Some(next));
}

#[test]
fn scan_owner_r2_component_drive_reproduces_t4_prefixes() {
    let f = scan_step_fixture();
    let expected = [
        [0, 0, 0, 0],
        [11, 0, 0, 0],
        [11, 34, 0, 0],
        [11, 34, 71, 0],
        [11, 34, 71, 112],
        [11, 34, 71, 112],
    ];
    for q in 0..=5 {
        let (mut interpreter, mut token) = prepare_step(&f, &[11, 23, 37, 41]);
        let mut state = [0, 0, q as i64];
        while state[0] < 4 && state[2] > 0 {
            (token, state) = normal_step(&mut interpreter, &f, token, state);
            assert_eq!(token.generation(), 1 + 3 * state[0] as u32);
        }
        let reason = if state[0] == 4 {
            1
        } else if state[2] == 0 {
            2
        } else {
            panic!("component driver stopped without completion or exhausted fuel: {state:?}");
        };
        let steps = q.min(4);
        assert_eq!(
            state,
            [
                steps as i64,
                expected[q][steps.saturating_sub(1)],
                (q - steps) as i64
            ]
        );
        assert_eq!(reason, [2, 2, 2, 2, 1, 1][q]);
        let store = interpreter.p0_s2_prepared.as_mut().unwrap();
        assert_eq!(
            (0..4)
                .map(|i| store.source_read(token, false, i).unwrap())
                .collect::<Vec<_>>(),
            expected[q]
        );
        // No exit-arm TAKEs are simulated: these are the pre-exit generations.
        assert_eq!(token.generation(), [1, 4, 7, 10, 13, 13][q]);
        finish_step(interpreter, Some(token));
    }
}

#[test]
fn scan_owner_r2_cut_at_each_step_site_releases_current_owner() {
    let f = scan_step_fixture();
    // Genuine successful baseline before the single changed cut control.
    let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
    let (token, _) = normal_step(&mut interpreter, &f, token, [0, 0, 1]);
    finish_step(interpreter, Some(token));
    let instructions = &f.module.functions[f.function].blocks[f.entry].instructions;
    for at in instructions
        .iter()
        .copied()
        .map(Some)
        .chain(std::iter::once(None))
    {
        let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
        let mut frame = step_frame(&mut interpreter, &f, token, [0, 0, 1]);
        let maps = identity(&frame);
        let position = at
            .and_then(|id| instructions.iter().position(|i| *i == id))
            .unwrap_or(instructions.len());
        let transfers = f.critical[6..]
            .iter()
            .filter(|id| instructions.iter().position(|i| i == *id).unwrap() < position)
            .count();
        let current = f.owner_atoms[transfers];
        let site = at.map_or(FailureSite::Terminator { block: f.entry }, |instruction| {
            FailureSite::Instruction {
                block: f.entry,
                instruction,
            }
        });
        let row = interpreter
            .ownership_report
            .function(f.function)
            .unwrap()
            .pre_execution_sites()
            .iter()
            .find(|r| r.site == site)
            .unwrap();
        assert_eq!(
            row.actions.as_slice(),
            [CleanupAction::ReleaseAtom(current)]
        );
        interpreter.p0_s2_source_fault = Some(P0S2SourceFault::BeforeStep {
            function: f.function,
            instruction: at,
        });
        let mut cleaned = false;
        assert_eq!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleaned
                )
                .unwrap_err(),
            ""
        );
        assert!(cleaned);
        assert_eq!(identity(&frame), maps);
        assert_eq!(
            interpreter.p0_s2_first_failure,
            Some(Failure::InterpreterWork)
        );
        assert_eq!(
            interpreter.p0_s2_source_trace.step_cut_reached,
            Some((f.function, at))
        );
        assert!(frame.owned_values.values().all(|v| v.is_none()));
        let released = P0S2Token::new(token.ordinal(), token.generation() + transfers as u32);
        assert!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(released)
                .is_err()
        );
        recycle_step(&mut interpreter, frame);
        finish_step(interpreter, None);
    }
}

#[test]
fn scan_owner_r2_second_step_overflow_preserves_prior_commit() {
    let f = scan_step_fixture();
    let task = [11, 9_223_372_036_854_775_800, 37, 41];
    let (mut interpreter, token) = prepare_step(&f, &task);
    let (token, state) = normal_step(&mut interpreter, &f, token, [0, 0, 2]);
    assert_eq!(state, [1, 11, 1]);
    assert_eq!(token.generation(), 4);
    assert_eq!(
        (0..4)
            .map(|i| interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_read(token, false, i)
                .unwrap())
            .collect::<Vec<_>>(),
        [11, 0, 0, 0]
    );
    let mut frame = step_frame(&mut interpreter, &f, token, state);
    let maps = identity(&frame);
    let mut cleaned = false;
    assert_eq!(
        interpreter
            .execute_block(
                &f.module.functions[f.function],
                f.entry,
                &mut frame,
                &mut cleaned
            )
            .unwrap_err(),
        ""
    );
    assert!(cleaned);
    assert_eq!(
        interpreter.p0_s2_first_failure,
        Some(Failure::IntegerOverflow)
    );
    assert_eq!(identity(&frame), maps);
    assert!(frame.owned_values.values().all(|v| v.is_none()));
    assert!(
        interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_length(token)
            .is_err()
    );
    // The prefix was checked before failure. No released payload is read here.
    recycle_step(&mut interpreter, frame);
    finish_step(interpreter, None);
}

#[test]
fn scan_owner_r2_call_in_region_reaches_task_validator() {
    let mut preview = scan_preview();
    let baseline = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    ScanRuntimeRealization::check_detailed(&preview.module, &baseline, &preview.rows, 2).unwrap();
    let row = preview.rows[0];
    let target = preview
        .module
        .functions
        .keys()
        .find(|id| *id != row.function)
        .unwrap();
    let function = &mut preview.module.functions[row.function];
    LirFunctionBuilder::new(function).append_instruction(
        row.commit,
        Instruction::CallStatic {
            function: target,
            args: smallvec![row.header_values[0]],
        },
        &[],
        &[],
        SourceAnchor::Synthetic,
    );
    // Rebuild the actual report. Task containment runs before interprocedural
    // ownership checks, so this is the owning earlier refusal, not K9 evidence.
    let error = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap_err();
    assert_eq!(
        error.root_cause().to_string(),
        "X1 task loan escapes through an instruction"
    );
}

#[test]
fn scan_owner_r2_component_loan_and_stale_take_are_guard_only() {
    let f = scan_step_fixture();
    let (mut baseline, token) = prepare_step(&f, &[11, 23, 37, 41]);
    let (token, _) = normal_step(&mut baseline, &f, token, [0, 0, 1]);
    finish_step(baseline, Some(token));
    for live_loan in [false, true] {
        let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
        let mut frame = step_frame(&mut interpreter, &f, token, [0, 0, 1]);
        // Execute the infallible prefix and scalar work through real dispatch,
        // one instruction at a time. These are component operations only.
        let function = &f.module.functions[f.function];
        for &id in &function.blocks[f.entry].instructions {
            if id == f.critical[6] {
                break;
            }
            interpreter
                .execute_instruction(function, id, &mut frame)
                .unwrap();
        }
        let before_cells = frame.values.as_values_slice().to_vec();
        let before_owners = frame.owned_values.as_values_slice().to_vec();
        let maps = identity(&frame);
        let mut actual = token;
        if live_loan {
            interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_frame_loan_count_for_test(token, 1)
                .unwrap();
        } else {
            actual = interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_transfer(token)
                .unwrap();
        }
        let expected = if live_loan {
            Failure::NotExclusive
        } else {
            Failure::StaleOwner
        };
        let store = interpreter.p0_s2_prepared.as_mut().unwrap();
        assert_eq!(
            scan_project::CheckedScanTakePublication::prepare(
                &f.module,
                function,
                f.critical[6],
                &mut frame,
                store
            )
            .err(),
            Some(expected)
        );
        assert_eq!(frame.values.as_values_slice(), before_cells.as_slice());
        assert_eq!(
            frame.owned_values.as_values_slice(),
            before_owners.as_slice()
        );
        assert_eq!(identity(&frame), maps);
        assert_eq!(interpreter.p0_s2_first_failure, None);
        // No frame-cleanup claim for these inconsistent states. Restoration
        // and direct kernel disposal are a separate terminal obligation.
        if live_loan {
            interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_frame_loan_count_for_test(actual, 0)
                .unwrap();
        }
        drop(frame);
        finish_step(interpreter, Some(actual));
    }
}

#[test]
fn scan_owner_r2_task_aliases_end_when_success_and_failure_frames_recycle() {
    let f = scan_step_fixture();
    for fails in [false, true] {
        let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
        let mut frame = step_frame(&mut interpreter, &f, token, [0, 0, 1]);
        if fails {
            interpreter.p0_s2_source_fault = Some(P0S2SourceFault::BeforeStep {
                function: f.function,
                instruction: None,
            });
        }
        let mut cleaned = false;
        let result = interpreter.execute_block(
            &f.module.functions[f.function],
            f.entry,
            &mut frame,
            &mut cleaned,
        );
        let task = interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_task(0)
            .unwrap();
        for id in f.task_values {
            assert_eq!(frame.values[id], Some(RuntimeValue::P0S2Task(task)));
        }
        let successor = if fails {
            assert_eq!(result.unwrap_err(), "");
            assert!(cleaned);
            None
        } else {
            let words = result.unwrap();
            assert!(!cleaned);
            let RuntimeValue::P0S2Owner(successor) = words[0] else {
                panic!("owner")
            };
            interpreter
                .p0_scan_frames
                .as_mut()
                .unwrap()
                .recycle_returns(1, words)
                .unwrap();
            Some(successor)
        };
        recycle_step(&mut interpreter, frame);
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_mut()
                .unwrap()
                .source_read(task, true, 1)
                .unwrap(),
            23
        );
        finish_step(interpreter, successor);
    }
}

#[test]
fn scan_owner_r2_alias_after_take_refuses_stale() {
    let f = scan_step_fixture();
    let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
    let mut frame = step_frame(&mut interpreter, &f, token, [0, 0, 1]);
    let function = &f.module.functions[f.function];
    for &id in &function.blocks[f.entry].instructions {
        if id == f.critical[6] {
            break;
        }
        interpreter
            .execute_instruction(function, id, &mut frame)
            .unwrap();
    }
    assert_eq!(frame.values[f.alias], Some(RuntimeValue::P0S2Owner(token)));
    // The original Length has already passed before TAKE. Change only the
    // component invocation schedule: repeat that same instruction after TAKE.
    interpreter
        .execute_instruction(function, f.critical[6], &mut frame)
        .unwrap();
    let RuntimeValue::P0S2Owner(successor) = frame.values[f.owner_values[1]].clone().unwrap()
    else {
        panic!("TAKE successor")
    };
    assert_eq!(successor.generation(), 2);
    let before = frame.values.as_values_slice().to_vec();
    let owners = frame.owned_values.as_values_slice().to_vec();
    let maps = identity(&frame);
    let payload = interpreter
        .p0_s2_prepared
        .as_ref()
        .unwrap()
        .source_payload_identity_for_test(successor)
        .unwrap();
    assert_eq!(
        interpreter
            .execute_instruction(function, f.length, &mut frame)
            .unwrap_err(),
        ""
    );
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::StaleOwner));
    assert_eq!(frame.values.as_values_slice(), before.as_slice());
    assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
    assert_eq!(identity(&frame), maps);
    assert_eq!(
        interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_payload_identity_for_test(successor)
            .unwrap(),
        payload
    );
    // The late invocation is not a valid source program. Disposal uses the
    // real next-site report for this otherwise valid component's live owner.
    let next_site = FailureSite::Instruction {
        block: f.entry,
        instruction: f.critical[7],
    };
    interpreter
        .cleanup_before_execution(function, next_site, &mut frame)
        .unwrap();
    assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::StaleOwner));
    assert!(frame.owned_values.values().all(|v| v.is_none()));
    assert!(
        interpreter
            .p0_s2_prepared
            .as_ref()
            .unwrap()
            .source_length(successor)
            .is_err()
    );
    recycle_step(&mut interpreter, frame);
    finish_step(interpreter, None);
}

#[test]
fn scan_owner_r2_return_population_includes_a_second_live_owner() {
    let mut f = fixture();
    f.module.private_p0_s1 = None;
    let representation = f.module.functions[f.function].values[f.lanes[0]].representation;
    let function = &mut f.module.functions[f.function];
    function.abi_signature.params.push(AbiParameter {
        ty: LirType::EnvironmentRef,
        representation,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Consumed,
    });
    function.abi_signature.returns.push(AbiResult {
        ty: LirType::EnvironmentRef,
        representation,
        ownership: ResultOwnership::Produced,
    });
    let second = LirFunctionBuilder::new(function).append_block_parameter(
        f.entry,
        representation,
        LirType::EnvironmentRef,
        SourceAnchor::Synthetic,
    );
    let atom = function
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::Parameter(5));
    function.values[second].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(5),
    };
    function.values[second].ownership_atom = Some(atom).into();
    function
        .ownership_provenance
        .record_bundle(smallvec![second], representation, Some(atom));
    let Terminator::Return { values } = &mut function.blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!("Return")
    };
    values.push(second);
    let report = component_report(&f.module).unwrap();
    let mut interpreter = Interpreter::validate(&f.baseline).unwrap();
    interpreter.module = &f.module;
    interpreter.ownership_report = report;
    let plan = derive_scan_frame_map_plan(&f.module, 1).unwrap();
    let mut pool = acquire_scan_frame_pool(&f.module, 1, plan, plan.requested, &mut None).unwrap();
    let mut frame = pool
        .take(
            1,
            FrameId::from_u32(0),
            f.function,
            &f.module.functions[f.function],
        )
        .unwrap();
    let mut store = P0S2PreparedBacking::prepare(
        P0S1Profile {
            root_records: 2,
            terminal_records: 2,
            setup_request_bytes: P0S1Profile::setup_request(2).unwrap() + 8,
            payload_request_bytes: 16,
            initialization_words: 2,
        },
        &[P0S2BackingSpec::arena(1), P0S2BackingSpec::arena(1)],
    )
    .ok()
    .unwrap();
    let first = store.source_new_zero(1).unwrap();
    let next = store.source_new_zero(1).unwrap();
    frame.values[f.lanes[0]] = Some(RuntimeValue::P0S2Owner(first));
    frame.owned_values[f.atom] = Some(f.lanes[0]);
    frame.values[second] = Some(RuntimeValue::P0S2Owner(next));
    frame.owned_values[atom] = Some(second);
    for (i, id) in f.lanes.iter().enumerate().skip(1) {
        frame.values[*id] = Some(RuntimeValue::I64(i as i64));
    }
    let complete = [
        f.lanes[0], f.lanes[1], f.lanes[2], f.lanes[3], f.lanes[4], second,
    ];
    drop(
        CheckedScanReturn::prepare(
            &mut pool,
            1,
            &f.module.functions[f.function],
            &complete,
            &frame,
            &store,
        )
        .unwrap(),
    );
    let before = frame.values.as_values_slice().to_vec();
    let owners = frame.owned_values.as_values_slice().to_vec();
    let maps = identity(&frame);
    assert_eq!(
        CheckedScanReturn::prepare(
            &mut pool,
            1,
            &f.module.functions[f.function],
            &f.lanes,
            &frame,
            &store
        )
        .err(),
        Some(Failure::InterpreterPlanNonpass)
    );
    assert_eq!(frame.values.as_values_slice(), before.as_slice());
    assert_eq!(frame.owned_values.as_values_slice(), owners.as_slice());
    assert_eq!(identity(&frame), maps);
    // The frame itself is valid: only the proposed return population omitted
    // a live owner. Its real pre-execution row disposes both roots once.
    interpreter.p0_scan_frames = Some(pool);
    interpreter.p0_s2_prepared = Some(store);
    interpreter
        .cleanup_before_execution(
            &f.module.functions[f.function],
            FailureSite::Terminator { block: f.entry },
            &mut frame,
        )
        .unwrap();
    assert!(frame.owned_values.values().all(|v| v.is_none()));
    let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (2, 2, 0)
    );
}

#[test]
fn scan_owner_r2_return_refusal_matrix_preserves_first_status() {
    let mut f = fixture();
    f.module.private_p0_s1 = None;
    for case in 0..4 {
        let (mut interpreter, mut frame, token, task) = prepare(&f);
        drop(
            CheckedScanReturn::prepare(
                interpreter.p0_scan_frames.as_mut().unwrap(),
                1,
                &f.module.functions[f.function],
                &f.lanes,
                &frame,
                interpreter.p0_s2_prepared.as_ref().unwrap(),
            )
            .unwrap(),
        );
        let mut leased = None;
        match case {
            0 => {
                leased = Some(
                    interpreter
                        .p0_scan_frames
                        .as_mut()
                        .unwrap()
                        .take_returns(1, 5)
                        .unwrap(),
                )
            }
            1 => interpreter
                .p0_scan_frames
                .as_mut()
                .unwrap()
                .buffers
                .as_mut()
                .unwrap()
                .returns[0]
                .words
                .as_mut()
                .unwrap()
                .push(RuntimeValue::I64(9)),
            2 => frame.values[f.lanes[2]] = None,
            3 => frame.values[f.lanes[2]] = Some(RuntimeValue::P0S2Task(task)),
            _ => unreachable!(),
        }
        interpreter.p0_s2_first_failure = Some(Failure::Index);
        let maps = identity(&frame);
        let mut cleaned = false;
        assert_eq!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleaned
                )
                .unwrap_err(),
            ""
        );
        assert!(cleaned);
        assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
        assert_eq!(identity(&frame), maps);
        assert_eq!(frame.owned_values[f.atom], None);
        assert!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(token)
                .is_err()
        );
        if let Some(words) = leased {
            interpreter
                .p0_scan_frames
                .as_mut()
                .unwrap()
                .recycle_returns(1, words)
                .unwrap();
        }
        let receipt = interpreter.p0_s2_prepared.take().unwrap().finish();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (2, 2, 0)
        );
    }
}

#[test]
fn scan_owner_r2_late_arena_alias_reaches_owned_root_refusal() {
    use crate::lir::ownership_validator::LirOwnershipContractError;
    use crate::lir::provenance::BorrowRoot;
    let mut preview = scan_preview();
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    let real =
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
    let row = preview.rows[0];
    let function = &mut preview.module.functions[row.function];
    // Reuse the real header's successfully checked arena loan. Only its extra
    // use is new; no borrow region, source identity or report row is invented.
    let alias = function
        .instructions
        .values()
        .find_map(|data| {
            if let Instruction::P0S1 {
                operation: crate::lir::types::P0S1Operation::Length,
                input,
            } = &data.operation
            {
                // exact_root is the task-loan resolver: its only successful
                // roots are ExternalParameter and P0TaskImport, never OwnedAtom.
                // The baseline report already checked this actual arena borrow;
                // select its retained region, without inventing a new loan.
                let value = function.values.get(*input)?;
                let atom = function.ownership_provenance.atoms.get(value.ownership_atom.expand()?)?;
                let crate::lir::provenance::OwnershipAtomOrigin::Borrowed { region } = atom.origin
                    else { return None; };
                if function.ownership_provenance.regions.get(region)?.root
                    == BorrowRoot::OwnedAtom(real.owner_atoms[0]) {
                    return Some(*input);
                }
            }
            None
        })
        .expect("the canonical completion guard reads its header arena loan");
    let results = LirFunctionBuilder::new(function).append_instruction(
        row.commit,
        Instruction::P0S1 {
            operation: crate::lir::types::P0S1Operation::Length,
            input: alias,
        },
        &[row.representations[2]],
        &[LirType::I64],
        SourceAnchor::Synthetic,
    );
    let ValueDefinition::InstructionResult {
        instruction,
        index: 0,
    } = function.values[results[0]].definition
    else {
        panic!("new scalar result")
    };
    let order = &mut function.blocks[row.commit].instructions;
    assert_eq!(order.pop(), Some(instruction));
    let take = order.iter().position(|id| *id == row.critical[6]).unwrap();
    order.insert(take + 1, instruction);
    assert_eq!(order.last(), Some(&row.critical[8]));
    let error = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap_err();
    assert!(matches!(error.downcast_ref::<LirOwnershipContractError>(),
        Some(LirOwnershipContractError::OwnedBorrowRootUnavailable { instruction: at, value, root })
            if *at==instruction && *value==alias && *root==real.owner_atoms[0]));
    // This earlier refusal prevents report construction. It is deliberately
    // not credited as independent K6-first or executing-program evidence.
}

#[test]
fn scan_owner_r2_actual_critical_order_change_refuses_before_acquisition() {
    let mut preview = scan_preview();
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
    let row = preview.rows[0];
    let order = &mut preview.module.functions[row.function].blocks[row.commit].instructions;
    let first = order.iter().position(|id| *id == row.critical[0]).unwrap();
    let calculation = order.iter().position(|id| *id == row.critical[2]).unwrap();
    order.swap(first, calculation);
    // The ownership validator does not confer scalar SSA dominance. This
    // mutation is presented to the runtime schedule check with its freshly
    // derived ownership report; no ordinary LIR-validity claim follows.
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    assert_eq!(
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2),
        Err(2)
    );
}

#[test]
fn scan_owner_r2_ledger_refuses_changed_actual_inputs() {
    let preview = scan_preview();
    let report = OwnershipValidator::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    let real =
        ScanRuntimeRealization::check_detailed(&preview.module, &report, &preview.rows, 2).unwrap();
    let plan = derive_scan_frame_map_plan(&preview.module, 2).unwrap();
    let (expected, _, _) = preview_account();
    let make = |plan, sum, lengths| ScanLedgerInputs {
        module: &preview.module,
        realization: &real,
        plan,
        environments: preview.bound.environments + 1,
        events: preview.bound.environments * 4 + 4,
        plans: preview.plan_slots.max(4),
        captures: preview.bound.capture_values,
        roots: 2,
        lengths,
        entry_combined_setup: sum,
    };
    let baseline = scan_owner::ledger(make(plan, expected.setup_total, [4, 1, 4])).unwrap();
    assert_eq!(baseline, expected);
    assert_eq!(
        scan_owner::ledger(make(plan, expected.setup_total - 1, [4, 1, 4])),
        Err((ScanCategory::Total, Failure::InterpreterPlanNonpass))
    );
    let mut changed = plan;
    changed.requested -= 1;
    assert_eq!(
        scan_owner::ledger(make(changed, expected.setup_total, [4, 1, 4])),
        Err((ScanCategory::Pool, Failure::InterpreterPlanNonpass))
    );
    changed = plan;
    changed.values -= 1;
    assert_eq!(
        scan_owner::ledger(make(changed, expected.setup_total, [4, 1, 4])),
        Err((ScanCategory::Population, Failure::InterpreterPlanNonpass))
    );
    assert_eq!(
        scan_owner::ledger(make(plan, expected.setup_total, [4, 1, -1])),
        Err((ScanCategory::Payload, P0S1Failure::InvalidLength.into()))
    );
}

#[test]
fn scan_owner_r2_index_failure_precedes_takes_and_write() {
    let f = scan_step_fixture();
    let (mut baseline, token) = prepare_step(&f, &[11, 23, 37, 41]);
    let (token, _) = normal_step(&mut baseline, &f, token, [0, 0, 1]);
    finish_step(baseline, Some(token));
    for prior in [None, Some(Failure::IntegerOverflow)] {
        let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
        let mut frame = step_frame(&mut interpreter, &f, token, [4, 0, 1]);
        let maps = identity(&frame);
        interpreter.p0_s2_first_failure = prior;
        let mut cleaned = false;
        assert_eq!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleaned
                )
                .unwrap_err(),
            ""
        );
        assert!(cleaned);
        assert_eq!(
            interpreter.p0_s2_first_failure,
            prior.or(Some(Failure::Index))
        );
        assert_eq!(identity(&frame), maps);
        assert!(frame.owned_values.values().all(|v| v.is_none()));
        for id in f.owner_values {
            assert!(frame.values[id].is_none());
        }
        let store = interpreter.p0_s2_prepared.as_ref().unwrap();
        assert!(store.source_length(token).is_err());
        assert!(
            store
                .source_length(P0S2Token::new(token.ordinal(), 2))
                .is_err()
        );
        recycle_step(&mut interpreter, frame);
        finish_step(interpreter, None);
    }
}

#[test]
fn scan_owner_r2_step_boundaries_expose_exact_lineage_and_saved_cells() {
    let f = scan_step_fixture();
    let (mut interpreter, token) = prepare_step(&f, &[11, 23, 37, 41]);
    let mut frame = step_frame(&mut interpreter, &f, token, [0, 0, 1]);
    let maps = identity(&frame);
    let function = &f.module.functions[f.function];
    let mut current = token;
    let mut transfers = 0;
    for &id in &function.blocks[f.entry].instructions {
        interpreter
            .execute_instruction(function, id, &mut frame)
            .unwrap();
        assert_eq!(identity(&frame), maps);
        if let Some(index) = f.critical.iter().position(|candidate| *candidate == id) {
            if index < 6 {
                let value = function.instructions[id].results[0];
                assert_eq!(
                    frame.values[value],
                    Some(RuntimeValue::I64([11, 11, 11, 1, 11, 0][index]))
                );
            } else {
                transfers += 1;
                let RuntimeValue::P0S2Owner(next) =
                    frame.values[f.owner_values[transfers]].clone().unwrap()
                else {
                    panic!("successor")
                };
                assert_eq!(next.ordinal(), token.ordinal());
                assert_eq!(next.generation(), 1 + transfers as u32);
                assert_eq!(
                    frame.owned_values[f.owner_atoms[transfers]],
                    Some(f.owner_values[transfers])
                );
                assert_eq!(frame.values[f.owner_values[transfers - 1]], None);
                assert_eq!(frame.owned_values[f.owner_atoms[transfers - 1]], None);
                let store = interpreter.p0_s2_prepared.as_mut().unwrap();
                assert_eq!(store.source_length(current), Err(Failure::StaleOwner));
                store.source_check_frame_owner(next).unwrap();
                let prefix = (0..4)
                    .map(|i| store.source_read(next, false, i).unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(
                    prefix,
                    if transfers == 3 {
                        vec![11, 0, 0, 0]
                    } else {
                        vec![0; 4]
                    }
                );
                current = next;
            }
        }
    }
    assert_eq!(transfers, 3);
    assert_eq!(interpreter.p0_s2_first_failure, None);
    let output = CheckedScanReturn::prepare(
        interpreter.p0_scan_frames.as_mut().unwrap(),
        1,
        function,
        &f.outputs,
        &frame,
        interpreter.p0_s2_prepared.as_ref().unwrap(),
    )
    .unwrap()
    .commit();
    assert_eq!(
        output.as_slice(),
        [
            RuntimeValue::P0S2Owner(current),
            RuntimeValue::I64(1),
            RuntimeValue::I64(11),
            RuntimeValue::I64(0)
        ]
    );
    interpreter
        .p0_scan_frames
        .as_mut()
        .unwrap()
        .recycle_returns(1, output)
        .unwrap();
    recycle_step(&mut interpreter, frame);
    finish_step(interpreter, Some(current));
}
