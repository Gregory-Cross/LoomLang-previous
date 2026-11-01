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
        AbiSignature {
            params,
            returns,
            sum_groups: Vec::new(),
            custody_profile: None,
        },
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
        sum_groups: Vec::new(),
        custody_profile: None,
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

// L2F-07 family C (Claude D card 0042; L2F-05 R1 design, L2F-06 oracles): the
// real preview `scan`, called directly on its minimal component route.
// component test; not L2 working; not R3 acceptance. No LF-SCAN main/report
// runs and no private source is installed. The H1 successor and D1 parents
// below check the remaining holds and keep component evidence separate.
use crate::compiler::private_p0_s1::executable_lir::PrivateScanRuntimePreview;

const FAMILY_C: &str = "component test; not L2 working; not R3 acceptance";
const FAMILY_C_T4: [i64; 4] = [11, 23, 37, 41];
const FAMILY_C_OVERFLOW: [i64; 4] = [11, 9_223_372_036_854_775_800, 37, 41];
/// D05/G C1 table for T4, a separate [q] fuel task and arena 4: (arena, i, s,
/// q_left, reason, k). k counts loop iterations, not Interpreter steps.
const FAMILY_C_C1: [([i64; 4], i64, i64, i64, i64, u32); 6] = [
    ([0, 0, 0, 0], 0, 0, 0, 2, 0),
    ([11, 0, 0, 0], 1, 11, 0, 2, 1),
    ([11, 34, 0, 0], 2, 34, 0, 2, 2),
    ([11, 34, 71, 0], 3, 71, 0, 2, 3),
    ([11, 34, 71, 112], 4, 112, 0, 1, 4),
    ([11, 34, 71, 112], 4, 112, 1, 1, 4),
];
/// G's S(q) (25+48q for q<n, 21+48n for q>=n) and visit-sequence edge counts.
const FAMILY_C_STEPS: [u64; 6] = [25, 73, 121, 169, 213, 213];
const FAMILY_C_EDGES: [u32; 6] = [4, 7, 10, 13, 15, 15];
/// G's C2 rows (ORACLES_C.json `70aa7564...`, accepted by Codex D 0206),
/// transcribed by the card's oracle_rows.py: (cut max_steps, block, position
/// or 0 for the terminator, kind, released owner a_h/a_t1/a_t2/a_w as 0..3,
/// expected generation, committed writes). EXPECTED inputs, never updated here.
const FAMILY_C_C2: [(u64, u32, usize, &str, usize, u32, u32); 48] = [
    (49, 1, 1, "P0Project BorrowField1", 0, 4, 1),
    (50, 1, 2, "P0Project BorrowField0", 0, 4, 1),
    (51, 1, 3, "P0Project BorrowField0", 0, 4, 1),
    (52, 1, 4, "P0Project BorrowField1", 0, 4, 1),
    (53, 1, 5, "P0S1 Length", 0, 4, 1),
    (54, 1, 6, "ICmp Eq", 0, 4, 1),
    (55, 1, 0, "Branch", 0, 4, 1),
    (56, 4, 1, "P0Project BorrowField1", 0, 4, 1),
    (57, 4, 2, "P0Project BorrowField1", 0, 4, 1),
    (58, 4, 3, "P0Project BorrowField1", 0, 4, 1),
    (59, 4, 4, "IConst 0", 0, 4, 1),
    (60, 4, 5, "ICmp Eq", 0, 4, 1),
    (61, 4, 0, "Branch", 0, 4, 1),
    (62, 6, 1, "P0Project BorrowField0", 0, 4, 1),
    (63, 6, 2, "P0Project BorrowField0", 0, 4, 1),
    (64, 6, 3, "P0Project BorrowField1", 0, 4, 1),
    (65, 6, 4, "P0Project BorrowField0", 0, 4, 1),
    (66, 6, 5, "P0S2 ReadTask", 0, 4, 1),
    (67, 6, 6, "P0Project BorrowField0", 0, 4, 1),
    (68, 6, 7, "P0Project BorrowField0", 0, 4, 1),
    (69, 6, 8, "P0Project BorrowField1", 0, 4, 1),
    (70, 6, 9, "P0Project BorrowField0", 0, 4, 1),
    (71, 6, 10, "P0S2 ReadTask", 0, 4, 1),
    (72, 6, 11, "P0Project BorrowField1", 0, 4, 1),
    (73, 6, 12, "P0Project BorrowField1", 0, 4, 1),
    (74, 6, 13, "P0Project BorrowField0", 0, 4, 1),
    (75, 6, 14, "IAddChecked", 0, 4, 1),
    (76, 6, 15, "P0Project BorrowField1", 0, 4, 1),
    (77, 6, 16, "P0Project BorrowField0", 0, 4, 1),
    (78, 6, 17, "IConst 1", 0, 4, 1),
    (79, 6, 18, "IAddChecked", 0, 4, 1),
    (80, 6, 19, "P0Project BorrowField1", 0, 4, 1),
    (81, 6, 20, "P0Project BorrowField1", 0, 4, 1),
    (82, 6, 21, "P0Project BorrowField0", 0, 4, 1),
    (83, 6, 22, "IAddChecked", 0, 4, 1),
    (84, 6, 23, "P0Project BorrowField1", 0, 4, 1),
    (85, 6, 24, "P0Project BorrowField1", 0, 4, 1),
    (86, 6, 25, "P0Project BorrowField1", 0, 4, 1),
    (87, 6, 26, "IConst 1", 0, 4, 1),
    (88, 6, 27, "ISubChecked", 0, 4, 1),
    (89, 6, 28, "P0Project BorrowField0", 0, 4, 1),
    (90, 6, 29, "P0Project BorrowField0", 0, 4, 1),
    (91, 6, 30, "P0Project TakeField0 (owner)", 0, 4, 1),
    (92, 6, 31, "P0Project TakeField1 (owner)", 1, 5, 1),
    (93, 6, 32, "P0Project BorrowField1", 2, 6, 1),
    (94, 6, 33, "P0Project BorrowField0", 2, 6, 1),
    (95, 6, 34, "P0S2 Write", 2, 6, 1),
    (96, 6, 0, "Jump", 3, 7, 2),
];
/// G's derived scan blocks: (block, terminator, LIR kinds in execution order).
const FAMILY_C_BLOCKS: [(u32, &str, &[&str]); 7] = [
    (0, "Jump", &[]),
    (1, "Branch", &["P0Project BorrowField1", "P0Project BorrowField0", "P0Project BorrowField0", "P0Project BorrowField1", "P0S1 Length", "ICmp Eq"]),
    (2, "Return", &[]),
    (3, "Jump", &["P0Project TakeField0 (owner)", "P0Project TakeField1 (owner)", "P0Project BorrowField1", "P0Project BorrowField0", "P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField0", "P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField1", "IConst 1"]),
    (4, "Branch", &["P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField1", "IConst 0", "ICmp Eq"]),
    (5, "Jump", &["P0Project TakeField0 (owner)", "P0Project TakeField1 (owner)", "P0Project BorrowField1", "P0Project BorrowField0", "P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField0", "IConst 0", "IConst 2"]),
    (6, "Jump", &["P0Project BorrowField0", "P0Project BorrowField0", "P0Project BorrowField1", "P0Project BorrowField0", "P0S2 ReadTask", "P0Project BorrowField0", "P0Project BorrowField0", "P0Project BorrowField1", "P0Project BorrowField0", "P0S2 ReadTask", "P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField0", "IAddChecked", "P0Project BorrowField1", "P0Project BorrowField0", "IConst 1", "IAddChecked", "P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField0", "IAddChecked", "P0Project BorrowField1", "P0Project BorrowField1", "P0Project BorrowField1", "IConst 1", "ISubChecked", "P0Project BorrowField0", "P0Project BorrowField0", "P0Project TakeField0 (owner)", "P0Project TakeField1 (owner)", "P0Project BorrowField1", "P0Project BorrowField0", "P0S2 Write"]),
];

/// One unchanged preview and the harmless admitted baseline (C-HARN).
struct FamilyC {
    baseline: LirModule,
    preview: PrivateScanRuntimePreview,
}
fn family_c() -> FamilyC {
    use crate::lir::types::{AbiParameterRole as Role, ParameterOwnership as Takes, ResultOwnership as Gives};
    let h = FamilyC { baseline: seed(), preview: scan_preview() };
    let preview = &h.preview;
    assert!(preview.module.private_p0_s1.is_none());
    assert_eq!(preview.rows.len(), 1);
    // preview.entry is the returned entry callable, not scan.
    assert_ne!(preview.entry, preview.rows[0].function);
    // The real six ABI lanes [environment, task, arena, i, s, q] and five results.
    let abi = &preview.module.functions[preview.rows[0].function].abi_signature;
    assert_eq!((abi.params.len(), abi.returns.len()), (6, 5));
    assert_eq!(abi.params[0].role, Role::HiddenEnvironment);
    let lanes = [
        (LirType::EnvironmentRef, Takes::Borrowed),
        (LirType::EnvironmentRef, Takes::Borrowed),
        (LirType::EnvironmentRef, Takes::Consumed),
        (LirType::I64, Takes::Trivial),
        (LirType::I64, Takes::Trivial),
        (LirType::I64, Takes::Trivial),
    ];
    for (parameter, lane) in abi.params.iter().zip(lanes) {
        assert_eq!((parameter.ty, parameter.ownership), lane);
    }
    assert_eq!((abi.returns[0].ty, abi.returns[0].ownership), (LirType::EnvironmentRef, Gives::Produced));
    for result in &abi.returns[1..] {
        assert_eq!((result.ty, result.ownership), (LirType::I64, Gives::Trivial));
    }
    h
}

/// C-HARN caller: a test-owned environment for the real `scan`, from its unique
/// detached construction occurrence whose first code operand is the actual
/// FunctionRef to `rows[0].function`. A fresh module pairs plan, site and
/// layout ordinals (executable_lir.rs:1210,1215-1226,1242-1258); the invariant
/// and the actual layout entry are checked before use. Mirrors the
/// interpreter's own constructor (interpreter.rs:4066-4085).
fn family_c_caller(preview: &PrivateScanRuntimePreview) -> EnvironmentObject {
    use crate::compiler::closure_plan::EnvironmentStorageClass;
    let module = &preview.module;
    let scan = preview.rows[0].function;
    let mut found = None;
    for &(owner, instruction, plan) in preview.closure_plans.occurrences() {
        let body = &module.functions[owner];
        let Instruction::MakeEnvironment { plan: actual, captures } = &body.instructions[instruction].operation
        else {
            panic!("detached occurrence is not its MakeEnvironment");
        };
        assert_eq!(*actual, plan);
        let ValueDefinition::InstructionResult { instruction: code, index: 0 } =
            body.values[captures[0]].definition
        else {
            continue;
        };
        if matches!(body.instructions[code].operation, Instruction::FunctionRef { function } if function == scan) {
            assert!(found.replace((owner, instruction, plan)).is_none(), "ambiguous scan construction");
        }
    }
    let (owner, instruction, plan) = found.expect("the scan callable has one construction occurrence");
    let body = &module.functions[owner];
    let Instruction::MakeEnvironment { captures, .. } = &body.instructions[instruction].operation else {
        unreachable!();
    };
    let (scalars, storage) = preview.closure_plans.closure(plan).expect("detached closure fact");
    assert_eq!(captures.len(), scalars + 1);
    let storage = match storage {
        EnvironmentStorageClass::RcHeap => EnvironmentStorage::RcHeap,
        EnvironmentStorageClass::Static => EnvironmentStorage::Static,
        other => panic!("scan caller storage {other:?} is outside the copy-only route"),
    };
    assert_eq!(module.closure_planning.layouts.len(), preview.plan_slots);
    let layout = crate::lir::ids::ClosureLayoutId::from_u32(plan.as_u32());
    let fields = &module.closure_planning.layouts[layout].fields;
    assert_eq!(fields.len(), scalars);
    let mut words = vec![RuntimeValue::Function(scan)];
    for (index, (field, value)) in fields.iter().zip(&captures[1..]).enumerate() {
        assert_eq!(field.capture.as_u32() as usize, index);
        assert_eq!(field.ownership, crate::lir::types::FieldOwnership::Trivial);
        assert_eq!(field.representation, body.values[*value].representation);
        // Copied scalars come from their real producers; no guessed zero.
        let ValueDefinition::InstructionResult { instruction: producer, index: 0 } = body.values[*value].definition
        else {
            panic!("unresolved scan capture producer {value:?}");
        };
        let Instruction::IConst { value } = body.instructions[producer].operation else {
            panic!("scan capture producer is not a resolved constant");
        };
        words.push(RuntimeValue::I64(value));
    }
    for data in module.functions[scan].instructions.values() {
        if let Instruction::LoadCapture { capture, .. } = data.operation {
            assert!(capture >= 1 && usize::from(capture) < words.len(), "scan LoadCapture outside its copied words");
        }
    }
    EnvironmentObject {
        site: ClosureSiteId::from_u32(plan.as_u32()),
        layout,
        storage,
        captures: words,
        strong_count: if storage == EnvironmentStorage::RcHeap { 1 } else { u32::MAX },
        alive: true,
    }
}

/// The component-fit helper (L2F-05 R1 section 3): production ledger then
/// fit, on this invocation's actual module, realization and plan, before the
/// first covered acquisition. Fixed arrays only.
fn family_c_fit(
    preview: &PrivateScanRuntimePreview,
    realization: &ScanRuntimeRealization,
    plan: FrameMapPlan,
    limits: InterpreterLimits,
    lengths: [i64; 3],
) -> (ScanLedger, P0S1Profile) {
    fn bytes<T>(count: usize) -> u64 {
        std::alloc::Layout::array::<T>(count).unwrap().size() as u64
    }
    let module = &preview.module;
    // (u, r, t) are derived from the whole module, then pinned for this fixture.
    let (mut u, mut r, mut t) = (0, 0, 0);
    for function in module.functions.values() {
        u = u.max(function.abi_signature.params.len());
        r = r.max(function.abi_signature.returns.len());
        for data in function.instructions.values() {
            u = u.max(match &data.operation {
                Instruction::CallStatic { args, .. } => args.len(),
                Instruction::CallIndirect { arguments, .. } => arguments.len(),
                _ => 0,
            });
        }
        for block in function.blocks.values() {
            match &block.terminator.as_ref().unwrap().operation {
                Terminator::Return { values } => r = r.max(values.len()),
                Terminator::Jump { args, .. } => t = t.max(args.len()),
                Terminator::Branch { then_args, else_args, .. } => t = t.max(then_args.len()).max(else_args.len()),
                Terminator::Switch { arms, default_args, .. } => {
                    t = arms.iter().fold(t.max(default_args.len()), |width, arm| width.max(arm.args.len()));
                }
                _ => {}
            }
        }
    }
    assert_eq!((u, r, t), (6, 5, 5));
    assert_eq!((plan.depth, plan.arguments, plan.returns), (2, u, r));
    assert_eq!((realization.arguments, realization.returns, realization.transfer_width), (u, r, t));
    let environments = preview.bound.environments + 1;
    let events = 4 * preview.bound.environments + 4;
    let plans = preview.plan_slots.max(4);
    let captures = preview.bound.capture_values;
    let setup = [
        P0S1Profile::setup_request(3).unwrap(),
        (std::mem::size_of::<P0S2PreparedBacking>() - std::mem::size_of::<Option<crate::lir::types::P0S1Store>>()) as u64,
        bytes::<EnvironmentObject>(environments),
        bytes::<OwnershipEvent>(events),
        bytes::<Option<EnvironmentHandle>>(plans),
        bytes::<RuntimeValue>(captures),
        bytes::<EnvironmentHandle>(2),
        bytes::<RuntimeValue>(t),
        plan.requested as u64,
    ];
    let sum = setup.iter().try_fold(0u64, |total, part| total.checked_add(*part)).unwrap();
    let ledger = scan_owner::ledger(ScanLedgerInputs {
        module,
        realization,
        plan,
        environments,
        events,
        plans,
        captures,
        roots: 2,
        lengths,
        entry_combined_setup: sum,
    })
    .unwrap();
    assert_eq!((ledger.setup, ledger.setup_total, ledger.payload, ledger.initialization, ledger.depth), (setup, sum, 72, 14, 2));
    let profile = P0S1Profile {
        root_records: 3,
        terminal_records: 3,
        setup_request_bytes: sum,
        payload_request_bytes: 72,
        initialization_words: 14,
    };
    assert_eq!(profile.initialization_words.checked_mul(8), Some(112));
    ledger.fit(profile, limits).unwrap();
    (ledger, profile)
}

// Census marks and scopes. Plain builds and disarmed trials make no probe call.
#[cfg(loom_c4_m2_link)]
type FamilyCScope = Option<crate::c4_m2_allocator_probe::Operation>;
#[cfg(not(loom_c4_m2_link))]
type FamilyCScope = ();
fn family_c_scope(census: bool, row: &'static str) -> FamilyCScope {
    #[cfg(loom_c4_m2_link)]
    return census.then(|| crate::c4_m2_allocator_probe::operation(row, "begin"));
    #[cfg(not(loom_c4_m2_link))]
    let _ = (census, row);
}
fn family_c_mark(census: bool, action: &'static str) {
    #[cfg(loom_c4_m2_link)]
    if census {
        crate::c4_m2_allocator_probe::scalar_marker("l2f05.window", action, 0);
    }
    #[cfg(not(loom_c4_m2_link))]
    let _ = (census, action);
}
fn family_c_vec<T>(census: bool, row: &'static str, action: &'static str, values: &Vec<T>) {
    #[cfg(loom_c4_m2_link)]
    if census {
        crate::c4_m2_allocator_probe::vec_marker(row, action, values);
    }
    #[cfg(not(loom_c4_m2_link))]
    let _ = (census, row, action, values);
}

/// A fresh baseline Interpreter per trial (G's F2): steps 0, depth 0, no first
/// status, exact limits and no fault. Its displaced report and the caller stay
/// alive until after any census disarms.
struct FamilyCTrial<'a> {
    interpreter: Interpreter<'a>,
    _displaced: OwnershipValidationReport,
    caller: EnvironmentHandle,
}
fn family_c_trial(h: &FamilyC, max_steps: u64) -> FamilyCTrial<'_> {
    let report = OwnershipValidator::validate_detached_private_with_report(&h.preview.module, &h.preview.closure_plans).unwrap();
    let mut interpreter =
        Interpreter::validate_with_limits(&h.baseline, InterpreterLimits { max_call_depth: 2, max_steps }).unwrap();
    // Component entry: swap in the actual module and its detached report.
    interpreter.module = &h.preview.module;
    let displaced = std::mem::replace(&mut interpreter.ownership_report, report);
    interpreter.p0_s2_source_fault_for_test(None);
    let caller = interpreter.heap.environments.push(family_c_caller(&h.preview));
    assert_eq!((interpreter.steps, interpreter.call_depth, interpreter.next_frame), (0, 0, 0));
    assert_eq!(interpreter.p0_s2_first_failure, None);
    assert!(interpreter.p0_s2_prepared.is_none() && interpreter.p0_scan_frames.is_none());
    assert!(interpreter.p0_l1_transfer.is_none() && interpreter.module.private_p0_s1.is_none());
    FamilyCTrial { interpreter, _displaced: displaced, caller }
}

/// Fixed observations of one trial. Allocator generations are not token
/// generations; numeric release generations stay EXPECTED, not observed.
#[derive(Clone, Copy, Debug)]
struct FamilyCRun {
    realization: ScanRuntimeRealization,
    plan: FrameMapPlan,
    ledger: ScanLedger,
    profile: P0S1Profile,
    input: P0S2Token,
    task: (usize, u32),
    fuel: (usize, u32),
    arena: (usize, u32),
    pool: [usize; 11],
    transfer: (usize, usize),
    // E, its payload identity, four cells, [i, s, q_left, reason], host row.
    returned: Option<(P0S2Token, (usize, u32), [i64; 4], [i64; 4], (usize, usize))>,
    error_empty: bool,
    first_failure: Option<Failure>,
    steps: u64,
    depth_after: u32,
    frames_used: u32,
    source: P0S2SourceTrace,
    words: P0L1LoopWordTrace,
    pool_after: [usize; 5],
    unreturned: Option<(usize, usize)>,
    transfer_after: (usize, usize),
    receipt: crate::lir::types::P0S1Receipt,
}
fn family_c_pool_identity(pool: &PreparedFramePool) -> [usize; 11] {
    let mut identity = [0; 11];
    identity[0] = pool.frames.as_ptr() as usize;
    for (k, frame) in pool.frames.iter().enumerate() {
        let frame = frame.as_ref().unwrap();
        identity[1 + 2 * k] = frame.values.as_values_slice().as_ptr() as usize;
        identity[2 + 2 * k] = frame.owned_values.as_values_slice().as_ptr() as usize;
    }
    let buffers = pool.buffers.as_ref().unwrap();
    identity[5] = buffers.arguments.as_ptr() as usize;
    identity[6] = buffers.arguments[0].heap_identity.unwrap().0;
    identity[7] = buffers.arguments[1].heap_identity.unwrap().0;
    identity[8] = buffers.returns.as_ptr() as usize;
    identity[9] = buffers.returns[0].heap_identity.unwrap().0;
    identity[10] = buffers.returns[1].heap_identity.unwrap().0;
    identity
}

/// One trial from PREP_BEGIN (= FINAL_BEGIN) to FINAL_END: realization, plan,
/// ledger and fit; FIT_OK; the canonical covered acquisitions P0-P10, S0-S3
/// and X0; the inner call of the real scan with [environment, task, arena,
/// i=0, s=0, q]; then observation and disposal: E's arena, the store, the host
/// CallWords row, the pool and the transfer. No vec!, growth or printing.
fn family_c_run(trial: &mut FamilyCTrial<'_>, h: &FamilyC, task: &[i64; 4], q: i64, census: bool) -> FamilyCRun {
    let preview = &h.preview;
    let module = &preview.module;
    let scan = preview.rows[0].function;
    let caller = trial.caller;
    let interpreter = &mut trial.interpreter;
    family_c_mark(census, "PREP_BEGIN");
    let realization = {
        let _scope = family_c_scope(census, "l2f05.prep.realize");
        ScanRuntimeRealization::check_detailed(module, &interpreter.ownership_report, &preview.rows, 2).unwrap()
    };
    let plan = {
        let _scope = family_c_scope(census, "l2f05.prep.frame-plan");
        derive_scan_frame_map_plan(module, 2).unwrap()
    };
    let (ledger, profile) = {
        let _scope = family_c_scope(census, "l2f05.prep.ledger-fit");
        family_c_fit(preview, &realization, plan, interpreter.limits, [4, 1, 4])
    };
    family_c_mark(census, "FIT_OK");
    family_c_mark(census, "COVERED_BEGIN");
    let mut status = None;
    let pool = {
        let _scope = family_c_scope(census, "l2f05.cov.pool");
        acquire_scan_frame_pool(module, 2, plan, plan.requested, &mut status).unwrap()
    };
    assert_eq!(status, None);
    family_c_vec(census, "l2f05.cov.pool", "P0", &pool.frames);
    let pool_identity = family_c_pool_identity(&pool);
    let (store, input) = {
        let _scope = family_c_scope(census, "l2f05.cov.store");
        let mut store = P0S2PreparedBacking::prepare(
            profile,
            &[P0S2BackingSpec::task(4), P0S2BackingSpec::task(1), P0S2BackingSpec::arena(4)],
        )
        .ok()
        .unwrap();
        store.source_import(task).unwrap();
        store.source_import(&[q]).unwrap();
        let input = store.source_new_zero(4).unwrap();
        (store, input)
    };
    let transfer = {
        let _scope = family_c_scope(census, "l2f05.cov.transfer");
        let mut transfer = Vec::new();
        transfer.try_reserve_exact(realization.transfer_width).unwrap();
        transfer
    };
    family_c_vec(census, "l2f05.cov.transfer", "X0", &transfer);
    let task_token = store.source_task(0).unwrap();
    let fuel_token = store.source_task(1).unwrap();
    let task_identity = store.source_task_payload_identity_for_test(task_token).unwrap();
    let fuel_identity = store.source_task_payload_identity_for_test(fuel_token).unwrap();
    let arena_identity = store.source_payload_identity_for_test(input).unwrap();
    let transfer_identity = (transfer.as_ptr() as usize, transfer.capacity());
    interpreter.p0_scan_frames = Some(pool);
    interpreter.p0_s2_prepared = Some(store);
    interpreter.p0_l1_transfer = Some(transfer);
    interpreter.p0_l1_loop_trace.transfer_identity = transfer_identity;
    family_c_mark(census, "COVERED_READY");
    let args = [
        RuntimeValue::Environment(caller),
        RuntimeValue::P0S2Task(task_token),
        RuntimeValue::P0S2Owner(input),
        RuntimeValue::I64(0),
        RuntimeValue::I64(0),
        RuntimeValue::I64(q),
    ];
    family_c_mark(census, "PREP_END");
    family_c_mark(census, "RUN_BEGIN");
    let result = {
        let _scope = family_c_scope(census, "l2f05.run.scan");
        let result = interpreter.call(scan, &args);
        family_c_mark(census, "RUN_END");
        result
    };
    let run = {
        let _scope = family_c_scope(census, "l2f05.final.dispose");
        let mut store = interpreter.p0_s2_prepared.take().unwrap();
        let (returned, error_empty, host) = match result {
            Ok(output) => {
                assert_eq!(output.len(), 5);
                let RuntimeValue::P0S2Owner(exit) = output[0] else {
                    panic!("scan returns its arena owner first");
                };
                // Observe E while it is live, then release it exactly once.
                let identity = store.source_payload_identity_for_test(exit).unwrap();
                let mut cells = [0; 4];
                for (index, cell) in cells.iter_mut().enumerate() {
                    *cell = store.source_read(exit, false, index as i64).unwrap();
                }
                let mut scalars = [0; 4];
                for (scalar, value) in scalars.iter_mut().zip(&output[1..]) {
                    *scalar = value.as_i64().unwrap();
                }
                let row = (output.as_ptr() as usize, output.capacity());
                store.source_release(exit).unwrap();
                (Some((exit, identity, cells, scalars, row)), false, Some(output))
            }
            Err(message) => (None, message.is_empty(), None),
        };
        let receipt = store.finish();
        // The host CallWords row outlives store.finish, then its real drop.
        drop(host);
        let pool = interpreter.p0_scan_frames.take().unwrap();
        let after = family_c_pool_identity(&pool);
        let unreturned = pool.buffers.as_ref().unwrap().returns[0]
            .words
            .as_ref()
            .map(|words| (words.as_ptr() as usize, words.capacity()));
        drop(pool);
        let transfer = interpreter.p0_l1_transfer.take().unwrap();
        let transfer_after = (transfer.as_ptr() as usize, transfer.capacity());
        drop(transfer);
        FamilyCRun {
            realization,
            plan,
            ledger,
            profile,
            input,
            task: task_identity,
            fuel: fuel_identity,
            arena: arena_identity,
            pool: pool_identity,
            transfer: transfer_identity,
            returned,
            error_empty,
            first_failure: interpreter.p0_s2_first_failure,
            steps: interpreter.steps,
            depth_after: interpreter.call_depth,
            frames_used: interpreter.next_frame,
            source: interpreter.p0_s2_source_trace,
            words: interpreter.p0_l1_loop_trace,
            pool_after: [after[0], after[1], after[2], after[3], after[4]],
            unreturned,
            transfer_after,
            receipt,
        }
    };
    family_c_mark(census, "FINAL_END");
    run
}

/// Checks shared by every trial, success or protected.
fn family_c_check_common(trial: &FamilyCTrial<'_>, h: &FamilyC, run: &FamilyCRun) {
    assert_eq!((run.plan.depth, run.plan.requested as u64), (2, run.ledger.setup[8]));
    assert_eq!(run.profile.setup_request_bytes, run.ledger.setup_total);
    assert_eq!(run.realization.function, h.preview.rows[0].function);
    assert_eq!((run.input.ordinal(), run.input.generation(), run.arena.1), (2, 1, 1));
    assert_eq!((run.task.1, run.fuel.1), (1, 1));
    for (i, pointer) in run.pool.iter().enumerate() {
        assert_ne!(*pointer, 0);
        assert!(!run.pool[..i].contains(pointer));
    }
    assert!(run.task.0 != 0 && run.fuel.0 != 0 && run.arena.0 != 0 && run.transfer.0 != 0);
    assert_eq!(run.transfer.1, run.realization.transfer_width);
    // Stable pool and transfer identities; no transfer regrowth.
    assert_eq!(run.pool_after, [run.pool[0], run.pool[1], run.pool[2], run.pool[3], run.pool[4]]);
    assert_eq!(run.transfer_after, run.transfer);
    assert_eq!(run.words.transfer_regrowths, 0);
    assert_eq!((run.depth_after, run.frames_used), (0, 1));
    let receipt = run.receipt;
    assert_eq!(
        (receipt.published_roots, receipt.released_roots, receipt.live_roots),
        (3, 3, 0)
    );
    assert_eq!((receipt.backing_allocations, receipt.backing_deallocations), (3, 3));
    assert_eq!((receipt.initialized_bytes, receipt.metadata_request_bytes), (112, 96));
    assert!(!run.source.cleanup_budget_overflow);
    // The C-HARN caller and baseline tables are unchanged by the trial.
    let interpreter = &trial.interpreter;
    assert_eq!(interpreter.heap.environments.len(), 1);
    assert_eq!(interpreter.heap.environments[trial.caller], family_c_caller(&h.preview));
    assert!(interpreter.ownership_events.is_empty() && interpreter.live_root_tokens.is_empty());
}
/// The first status, steps and fixed observer phases of an unexpected stop.
fn family_c_stop(run: &FamilyCRun) -> String {
    format!(
        "first {:?} steps {} phases {:?} cleanup {:?} transfers {} last WRITE {:?}",
        run.first_failure,
        run.steps,
        &run.source.phases[..usize::from(run.source.phase_count)],
        &run.source.cleanup_budgets[..usize::from(run.source.cleanup_budget_count)],
        run.words.transfers,
        run.source.write_identity
    )
}
fn family_c_check_success(run: &FamilyCRun, q: usize) {
    let (arena, i, s, left, reason, k) = FAMILY_C_C1[q];
    assert!(!run.error_empty && run.first_failure.is_none(), "q={q} stopped: {}", family_c_stop(run));
    assert_eq!(run.steps, FAMILY_C_STEPS[q]);
    let n = 4;
    assert_eq!(run.steps, if q < n { 25 + 48 * q as u64 } else { 21 + 48 * n as u64 });
    let (exit, identity, cells, scalars, row) = run.returned.expect("scan returns E");
    assert_eq!(cells, arena);
    assert_eq!(scalars, [i, s, left, reason]);
    // Exit generation 3+3k = 1+3k+2: TAKE/TAKE/WRITE per iteration, two exit TAKEs.
    assert_eq!((exit.ordinal(), exit.generation()), (run.input.ordinal(), 3 + 3 * k));
    assert_eq!(identity, (run.arena.0, 3 + 3 * k));
    // The five words are the leased depth-one return row (inside Pool).
    assert_eq!(row, (run.pool[9], run.realization.returns));
    assert_eq!(run.unreturned, None);
    assert_eq!(run.source.write_identity, (k > 0).then(|| (run.arena.0, 3 * k, run.arena.0, 3 * k + 1)));
    assert_eq!((run.source.phase_count, run.source.cleanup_budget_count), (0, 0));
    assert_eq!(run.words.transfers, FAMILY_C_EDGES[q]);
}
/// A protected stop: first status, the cut's single cleanup row, no E, the
/// last actual WRITE, and the untaken depth-one return row.
fn family_c_check_protected(run: &FamilyCRun, failure: Failure, steps: u64, writes: u32) {
    assert!(run.returned.is_none() && run.error_empty);
    assert_eq!((run.first_failure, run.steps), (Some(failure), steps), "{}", family_c_stop(run));
    assert_eq!((run.source.phase_count, &run.source.phases[..2]), (2, &[1u8, 2][..]));
    assert_eq!(run.source.cleanup_budget_count, 1);
    assert_eq!(run.source.cleanup_budgets[0], [steps, 1, steps, 1]);
    assert_eq!(run.source.write_identity, Some((run.arena.0, 3 * writes, run.arena.0, 3 * writes + 1)));
    assert_eq!(run.unreturned, Some((run.pool[9], run.realization.returns)));
}

/// The actual scan function against G's block table (EXPECTED from source; a
/// mismatch is an oracle STOP, never a table update).
fn family_c_structure(h: &FamilyC) {
    fn kind(operation: &Instruction) -> String {
        match operation {
            Instruction::P0Project { primitive, owner, .. } => {
                format!("P0Project {primitive:?}{}", if owner.is_some() { " (owner)" } else { "" })
            }
            Instruction::P0S1 { operation, .. } => format!("P0S1 {operation:?}"),
            Instruction::P0S2 { operation, .. } => format!("P0S2 {operation:?}"),
            Instruction::ICmp { cond, .. } => format!("ICmp {cond:?}"),
            Instruction::IConst { value } => format!("IConst {value}"),
            Instruction::IAddChecked { .. } => "IAddChecked".into(),
            Instruction::ISubChecked { .. } => "ISubChecked".into(),
            other => format!("{other:?}"),
        }
    }
    let row = &h.preview.rows[0];
    let scan = &h.preview.module.functions[row.function];
    assert_eq!(scan.blocks.len(), FAMILY_C_BLOCKS.len());
    assert_eq!(scan.entry_block, Some(BlockId::from_u32(0)));
    assert_eq!((row.header, row.commit), (BlockId::from_u32(1), BlockId::from_u32(6)));
    for (block, terminator, kinds) in FAMILY_C_BLOCKS {
        let body = &scan.blocks[BlockId::from_u32(block)];
        let actual = body.instructions.iter().map(|id| kind(&scan.instructions[*id].operation)).collect::<Vec<_>>();
        assert_eq!(actual, kinds, "block {block}");
        let actual = match &body.terminator.as_ref().unwrap().operation {
            Terminator::Jump { .. } => "Jump",
            Terminator::Branch { .. } => "Branch",
            Terminator::Return { .. } => "Return",
            _ => "other",
        };
        assert_eq!(actual, terminator, "block {block} terminator");
        // Record each block's parameters, edge arguments and taking owners.
        let owners = body
            .instructions
            .iter()
            .filter_map(|id| match &scan.instructions[*id].operation {
                Instruction::P0Project { owner: Some(owner), .. } => Some(*owner),
                _ => None,
            })
            .collect::<Vec<_>>();
        println!(
            "scan block {block}: params {:?}; terminator {:?}; taking owners {owners:?}",
            body.params,
            body.terminator.as_ref().unwrap().operation
        );
    }
    assert_eq!(scan.blocks.values().map(|b| b.instructions.len() + 1).sum::<usize>(), 72);
}
fn family_c_site(h: &FamilyC, block: u32, position: usize) -> FailureSite {
    let scan = &h.preview.module.functions[h.preview.rows[0].function];
    let block = BlockId::from_u32(block);
    if position == 0 {
        FailureSite::Terminator { block }
    } else {
        FailureSite::Instruction { block, instruction: scan.blocks[block].instructions[position - 1] }
    }
}
fn family_c_report(h: &FamilyC) -> (OwnershipValidationReport, ScanRuntimeRealization) {
    let report = OwnershipValidator::validate_detached_private_with_report(&h.preview.module, &h.preview.closure_plans).unwrap();
    let realized = ScanRuntimeRealization::check_detailed(&h.preview.module, &report, &h.preview.rows, 2).unwrap();
    (report, realized)
}

#[test]
fn scan_owner_r2_preview_scan_t4_q0_to_q5() {
    let h = family_c();
    for q in 0..=5 {
        let mut trial = family_c_trial(&h, 100_000);
        let run = family_c_run(&mut trial, &h, &FAMILY_C_T4, q as i64, false);
        family_c_check_common(&trial, &h, &run);
        family_c_check_success(&run, q);
        println!(
            "C1 q={q} {FAMILY_C}: steps {} E {:?} cells {:?} [i,s,q_left,reason] {:?}",
            run.steps,
            run.returned.unwrap().0,
            run.returned.unwrap().2,
            run.returned.unwrap().3
        );
    }
}

#[test]
fn scan_owner_r2_preview_scan_cut_at_every_site() {
    let h = family_c();
    family_c_structure(&h);
    let (report, realized) = family_c_report(&h);
    let rows = report.function(h.preview.rows[0].function).unwrap().pre_execution_sites();
    // Every cut site's actual pre-execution row releases the oracle's owner.
    for (cut, block, position, _, owner, _, _) in FAMILY_C_C2 {
        let site = family_c_site(&h, block, position);
        let row = rows.iter().find(|row| row.site == site).unwrap();
        assert_eq!(row.actions.as_slice(), &[CleanupAction::ReleaseAtom(realized.owner_atoms[owner])], "cut {cut}");
    }
    println!("C2 {FAMILY_C}: all 48 oracle sites and their pre-execution rows match");
    for (cut, block, position, _, owner, generation, writes) in FAMILY_C_C2 {
        // G's F1: max_steps on a fresh Interpreter, never BeforeStep.
        let mut trial = family_c_trial(&h, cut);
        let run = family_c_run(&mut trial, &h, &FAMILY_C_T4, 2, false);
        family_c_check_common(&trial, &h, &run);
        family_c_check_protected(&run, Failure::InterpreterWork, cut, writes);
        let edges = 4 + FAMILY_C_C2.iter().filter(|other| other.2 == 0 && other.0 < cut).count() as u32;
        assert_eq!(run.words.transfers, edges);
        println!(
            "C2 cut={cut} {FAMILY_C}: InterpreterWork at block {block} position {position}; row releases owner {owner} (EXPECTED generation {generation}, not a numeric release observation); last WRITE {:?}",
            run.source.write_identity
        );
    }
}

#[test]
fn scan_owner_r2_preview_scan_overflow_prefix() {
    let h = family_c();
    let (report, realized) = family_c_report(&h);
    // CALC1 is commit position 14; its failure row releases a_h.
    let site = family_c_site(&h, 6, 14);
    let failures = report.function(h.preview.rows[0].function).unwrap().failure_sites();
    let row = failures.iter().find(|row| row.site() == site).unwrap();
    assert_eq!(row.actions(), &[CleanupAction::ReleaseAtom(realized.owner_atoms[0])]);
    let mut trial = family_c_trial(&h, 100_000);
    let run = family_c_run(&mut trial, &h, &FAMILY_C_OVERFLOW, 1, false);
    family_c_check_common(&trial, &h, &run);
    let (exit, _, cells, scalars, _) = run.returned.expect("q=1 is normal");
    assert_eq!((cells, scalars, exit.generation(), run.steps), ([11, 0, 0, 0], [1, 11, 0, 2], 6, 73));
    for q in 2..=5 {
        let mut trial = family_c_trial(&h, 100_000);
        let run = family_c_run(&mut trial, &h, &FAMILY_C_OVERFLOW, q, false);
        family_c_check_common(&trial, &h, &run);
        // No failed-step write: the last WRITE is iteration one's (generation 4).
        family_c_check_protected(&run, Failure::IntegerOverflow, 76, 1);
        println!("C3 q={q} {FAMILY_C}: IntegerOverflow at CALC1 step 76; last WRITE {:?}", run.source.write_identity);
    }
}

#[test]
fn scan_owner_r2_preview_scan_step_horizon() {
    let h = family_c();
    family_c_structure(&h);
    let (report, _) = family_c_report(&h);
    // The one-less stop is the exit join's Return; its row releases E's arena.
    let scan = &h.preview.module.functions[h.preview.rows[0].function];
    let join = BlockId::from_u32(2);
    let arena = scan.values[scan.blocks[join].params[0]].ownership_atom.expand().unwrap();
    let rows = report.function(h.preview.rows[0].function).unwrap().pre_execution_sites();
    let row = rows.iter().find(|row| row.site == FailureSite::Terminator { block: join }).unwrap();
    assert_eq!(row.actions.as_slice(), &[CleanupAction::ReleaseAtom(arena)]);
    let mut trial = family_c_trial(&h, 213);
    let run = family_c_run(&mut trial, &h, &FAMILY_C_T4, 5, false);
    family_c_check_common(&trial, &h, &run);
    family_c_check_success(&run, 5);
    let mut trial = family_c_trial(&h, 212);
    let run = family_c_run(&mut trial, &h, &FAMILY_C_T4, 5, false);
    family_c_check_common(&trial, &h, &run);
    family_c_check_protected(&run, Failure::InterpreterWork, 212, 4);
    assert_eq!(run.words.transfers, FAMILY_C_EDGES[5]);
    println!("C4 {FAMILY_C}: 213 returns E; 212 stops at the exit-join Return (observation stop, not a Loom status)");
}

/// Test-only FIPS 180-4 SHA-256 for the physical byte pin (no dependency).
fn family_c_sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(bytes.len() as u64 * 8).to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let choose = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(choose).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let majority = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(majority);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (word, add) in h.iter_mut().zip(v) {
            *word = word.wrapping_add(add);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

/// A pinned source window located by content, so moving earlier code cannot
/// break it: `anchor` occurs exactly once and the window starts `lead` bytes
/// before it. Each failure names its step; the caller then checks the digest.
fn family_c_window<'a>(
    source: &'a [u8],
    anchor: &[u8],
    lead: usize,
    len: usize,
    file: &str,
) -> &'a [u8] {
    let hits = source
        .windows(anchor.len())
        .enumerate()
        .filter(|(_, bytes)| *bytes == anchor)
        .map(|(at, _)| at)
        .collect::<Vec<_>>();
    assert_eq!(hits.len(), 1, "{file}: start anchor count");
    let start = hits[0]
        .checked_sub(lead)
        .unwrap_or_else(|| panic!("{file}: window starts before the file"));
    source
        .get(start..start + len)
        .unwrap_or_else(|| panic!("{file}: window length {len} runs past the end"))
}

/// An independently linked source module, never authority taken from FAMILY_C.
fn family_c_r3_source_module(text: &str) -> anyhow::Result<LirModule> {
    use std::io::Write;
    struct File(std::path::PathBuf);
    impl Drop for File {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let path = std::env::temp_dir().join(format!(
        "loom_family_c_r3_{}_{}.loom",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
    drop(file);
    let file = File(path);
    crate::compiler::linker::Linker::new().link_p0_s1_executable_lir_for_target(
        file.0.to_str().unwrap(),
        crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
            vec!["family-c".into(), "r3".into()],
            vec!["main".into()],
            vec![],
        )
        .unwrap(),
        crate::compiler::target_layout::SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime()
            .unwrap(),
        crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
            path_states: 16_384,
            steps: 65_536,
        },
    )
}

/// H1 successor on R15: source variants, detached preview, live native guard,
/// and exact production-source pins. Component evidence is not R3 acceptance.
#[test]
fn scan_owner_r2_preview_scan_admission_holds_remain() {
    let expected = "SCAN preparation/commit HELD: wider SCAN population (more than one single-leg candidate) is not admitted";
    let refusals =
        crate::compiler::private_p0_s1::l2_round2_tests::integrated_scan_refusals_for_test();
    assert_eq!(refusals, [expected, expected]);
    let preview = scan_preview();
    assert_eq!(
        Interpreter::validate(&preview.module)
            .err()
            .expect("detached preview must refuse"),
        "LIR validation failed before interpretation: private executable source authority is missing or detached"
    );
    let module = family_c_r3_source_module(include_str!(
        "../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom"
    ))
    .unwrap();
    let source = module.private_p0_s1.as_ref().unwrap();
    source.validate_module_structure(&module).unwrap();
    assert_eq!(
        source.validate_module(&module).unwrap_err().to_string(),
        "SCAN preparation/commit HELD: native and backend routes are not admitted"
    );
    assert_eq!(
        family_c_sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        family_c_sha256(&[]),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    const SOURCE: &[u8] = include_bytes!("../../compiler/private_p0_s1/executable_lir.rs");
    assert_eq!(SOURCE.len(), 195582);
    assert_eq!(
        family_c_sha256(SOURCE),
        "650e52448bf31da4f581dd9f72bd303a9fa2181add05cf1aca62c526a97ee626"
    );
    assert_eq!(
        family_c_sha256(&SOURCE[46716..48085]),
        "66aec3bb8683a29baaf79bd35dd7101dd2aabb2be17f8a3d53bb5460eb181ece"
    );
    assert_eq!(
        family_c_sha256(&SOURCE[46842..46984]),
        "0eadff11caa0455ecb22a622467df61d1e222557c842229bf13310ae7abe5a79"
    );
    let line = |offset: usize| {
        SOURCE[..offset]
            .iter()
            .filter(|byte| **byte == b'\n')
            .count()
            + 1
    };
    assert_eq!(
        (line(46716), line(48084), line(46842), line(46983)),
        (904, 929, 906, 907)
    );
    println!(
        "H1 {FAMILY_C}: wider source refusal LIVE; detached preview refusal LIVE; native route refusal LIVE on independently linked source; R15 source pins checked"
    );
}

/// D1(a): FAMILY_C stays a component route and supplies no integrated authority.
/// Its results retain the component-only label and cannot evidence admission.
#[test]
fn scan_owner_r3_family_c_route_stays_component_only() {
    let h = family_c();
    assert_eq!(
        FAMILY_C,
        "component test; not L2 working; not R3 acceptance"
    );
    assert!(h.preview.module.private_p0_s1.is_none());
    assert_ne!(h.preview.entry, h.preview.rows[0].function);
    OwnershipValidator::validate_detached_private_with_report(
        &h.preview.module,
        &h.preview.closure_plans,
    )
    .unwrap();
    assert_eq!(
        Interpreter::validate(&h.preview.module)
            .err()
            .expect("component preview cannot enter integrated route"),
        "LIR validation failed before interpretation: private executable source authority is missing or detached"
    );
    println!(
        "D1a {FAMILY_C}: detached component route stays separate; never cite FAMILY_C results for integrated admission"
    );
}

/// D1(b): source shapes outside the one leg and runtime populations outside T4
/// remain refused. Samples vary predicate classes, not the allowed T4 values.
#[test]
fn scan_owner_r3_other_scan_populations_stay_held() {
    let expected = "SCAN preparation/commit HELD: SCAN is admitted only as one direct call outside every loop (single leg)";
    let refusals =
        crate::compiler::private_p0_s1::l2_round2_tests::family_c_r3_source_refusals_for_test();
    let clauses = [
        "SL1 sites",
        "SL5 loop",
        "SL2 form",
        "SL3 supply",
        "SL4 application",
        "SL4 application",
        "SL6 entry",
    ];
    assert_eq!(refusals.len(), clauses.len());
    for ((clause, message, cause), expected_clause) in refusals.into_iter().zip(clauses) {
        assert_eq!(clause, expected_clause);
        assert_eq!(message, expected);
        assert_eq!(cause, expected_clause);
    }
    const CLASSIFIER: &[u8] = include_bytes!("../../compiler/private_p0_s1/scan_preparation.rs");
    assert_eq!(
        family_c_sha256(family_c_window(
            CLASSIFIER,
            b"pub(super) fn scan_single_leg_site(",
            0,
            4388,
            "scan_preparation.rs",
        )),
        "9fb1bd25778fb0be7735a5033117ceda37beaf61c586a8777e9a83dfcde20da1",
        "scan_preparation.rs: window digest"
    );
    const INTERPRETER: &[u8] = include_bytes!("../interpreter.rs");
    assert_eq!(
        family_c_sha256(family_c_window(
            INTERPRETER,
            b"if [i64::try_from(tasks[0].len())",
            12,
            541,
            "interpreter.rs",
        )),
        "d5705123e2f3b0f6de87acfeaf8aeec009adb6cd7a8286f7a5557787d45aa121",
        "interpreter.rs: window digest"
    );
    assert_eq!(scan_owner::ADMITTED_LENGTHS, [4, 1, 4]);
    let module = family_c_r3_source_module(include_str!(
        "../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom"
    ))
    .unwrap();
    let domain = "SCAN admitted domain HELD: input lengths differ from the admitted T4 profile";
    let fuel = "SCAN fuel domain refused: q from task slot 1 must be non-negative";
    let cases: [(&[i64], &[i64], i64, &str); 13] = [
        (&[], &[2], 4, domain),
        (&[11], &[2], 4, domain),
        (&[11, 23, 37], &[2], 4, domain),
        (&[11, 23, 37, 41, 0], &[2], 4, domain),
        (&[0; 64], &[64], 64, domain),
        (&[11, 23, 37, 41], &[], 4, domain),
        (&[11, 23, 37, 41], &[1, 2], 4, domain),
        (&[11, 23, 37, 41], &[2], 0, domain),
        (&[11, 23, 37, 41], &[2], 3, domain),
        (&[11, 23, 37, 41], &[2], 5, domain),
        (&[11, 23, 37, 41], &[2], i64::MAX, domain),
        (&[11, 23, 37, 41], &[-1], 4, fuel),
        (&[11, 23, 37, 41], &[i64::MIN], 4, fuel),
    ];
    for (task, q, n, message) in cases {
        let mut i = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_steps: 10_000,
                max_call_depth: 2,
            },
        )
        .unwrap();
        let root = i
            .initialize_p0_s1_root(
                module.private_p0_s1.as_ref().unwrap().roots()[0],
                P0S1Profile {
                    root_records: 1,
                    setup_request_bytes: 1024,
                    payload_request_bytes: 0,
                    initialization_words: 0,
                    terminal_records: 1,
                },
            )
            .unwrap();
        let [
            RuntimeValue::Function(entry),
            env @ RuntimeValue::Environment(handle),
        ] = root.as_slice()
        else {
            panic!("root");
        };
        let receipt = i.p0_s1_receipt();
        let events = i.ownership_events.clone();
        let roots = i.live_root_tokens.clone();
        let capture = (
            i.heap.environments[*handle].captures.as_ptr(),
            i.heap.environments[*handle].captures.len(),
            i.heap.environments[*handle].strong_count,
        );
        assert_eq!(
            i.execute_with_p0_s2_tasks(
                *entry,
                &[env.clone(), RuntimeValue::I64(n)],
                P0S1Profile {
                    root_records: 3,
                    setup_request_bytes: 1_048_576,
                    payload_request_bytes: 72,
                    initialization_words: 14,
                    terminal_records: 3,
                },
                &[task, q]
            )
            .unwrap_err(),
            message
        );
        assert_eq!(i.p0_scan_pool_trace.attempts, 0);
        assert_eq!(i.p0_s2_source_trace.reserve_attempts, 0);
        assert_eq!(i.p0_s1_receipt(), receipt);
        assert_eq!(i.ownership_events, events);
        assert_eq!(i.live_root_tokens, roots);
        assert_eq!(
            (
                i.heap.environments[*handle].captures.as_ptr(),
                i.heap.environments[*handle].captures.len(),
                i.heap.environments[*handle].strong_count
            ),
            capture
        );
        i.release_root(env).unwrap();
        i.finish().unwrap();
    }
    println!(
        "D1b {FAMILY_C}: source classifier clauses and all non-T4 length/fuel predicate classes refuse before SCAN effects"
    );
}

/// The census replay (L2F-05 R1 sections 5 and 5a) of one physical session.
/// Event slices [b,f), [f,r), [r,u), [u,z) by marker cursor; generation
/// ownership from the birth record, never the current row.
#[cfg(loom_c4_m2_link)]
fn family_c_census_check(trace: &crate::c4_m2_allocator_probe::Trace, run: &FamilyCRun, protected: bool) -> String {
    use crate::c4_m2_allocator_probe::Method;
    use std::alloc::Layout;
    use std::collections::HashMap;
    const ROWS: [&str; 8] = [
        "l2f05.prep.realize",
        "l2f05.prep.frame-plan",
        "l2f05.prep.ledger-fit",
        "l2f05.cov.pool",
        "l2f05.cov.store",
        "l2f05.cov.transfer",
        "l2f05.run.scan",
        "l2f05.final.dispose",
    ];
    assert_eq!(trace.flags, 0, "invalid census trace");
    assert!(trace.events.iter().all(|event| event.completed));
    assert_eq!((trace.exported_generations, trace.carry_in_generations, trace.live_requested), (0, 0, 0));
    assert!(trace.markers.iter().all(|marker| marker.action != "carry-in-seed"));
    let window = trace.markers.iter().filter(|marker| marker.row == "l2f05.window").collect::<Vec<_>>();
    assert_eq!(
        window.iter().map(|marker| marker.action).collect::<Vec<_>>(),
        ["PREP_BEGIN", "FIT_OK", "COVERED_BEGIN", "COVERED_READY", "PREP_END", "RUN_BEGIN", "RUN_END", "FINAL_END"]
    );
    assert!(window.windows(2).all(|pair| pair[0].event_cursor <= pair[1].event_cursor));
    let cursor = |action: &str| window.iter().find(|marker| marker.action == action).unwrap().event_cursor;
    let (b, f, r, u, z) = (cursor("PREP_BEGIN"), cursor("FIT_OK"), cursor("RUN_BEGIN"), cursor("RUN_END"), cursor("FINAL_END"));
    assert_eq!((b, z, cursor("PREP_END")), (0, trace.events.len(), r));
    for row in ROWS {
        let marks = trace.markers.iter().filter(|marker| marker.row == row && matches!(marker.action, "begin" | "end")).collect::<Vec<_>>();
        assert_eq!(marks.iter().map(|marker| marker.action).collect::<Vec<_>>(), ["begin", "end"], "{row}");
        assert_eq!((marks[0].parent, marks[0].operation), (0, marks[1].operation), "{row}");
    }
    #[derive(Clone, Copy)]
    struct Birth {
        size: usize,
        align: usize,
        index: usize,
        row: &'static str,
        retired: bool,
    }
    let prep = |row: &str| row.starts_with("l2f05.prep.");
    let mut births = HashMap::<u64, Birth>::new();
    let mut active = HashMap::<usize, u64>::new();
    let (mut live, mut prep_peak, mut prep_births, mut reallocs) = (0usize, 0usize, 0usize, 0usize);
    for (i, event) in trace.events.iter().enumerate() {
        let in_slice = match event.row {
            "l2f05.prep.realize" | "l2f05.prep.frame-plan" | "l2f05.prep.ledger-fit" => i < f,
            "l2f05.cov.pool" | "l2f05.cov.store" | "l2f05.cov.transfer" => f <= i && i < r,
            "l2f05.run.scan" => r <= i && i < u,
            "l2f05.final.dispose" => u <= i,
            other => panic!("event {i} outside a registered operation: {other:?}"),
        };
        assert!(in_slice, "event {i} of {} outside its slice", event.row);
        match event.method {
            Method::Alloc | Method::Zeroed => {
                assert_ne!(event.pointer, 0, "unexpected native allocation failure at {i} invalidates the trial");
                assert!(i < r, "W-RUN/W-FINAL birth at {i} ({}) FAILS", event.row);
                assert!(event.generation != 0 && !active.contains_key(&event.pointer));
                births.insert(event.generation, Birth { size: event.size, align: event.align, index: i, row: event.row, retired: false });
                active.insert(event.pointer, event.generation);
                live += event.size;
                prep_births += usize::from(prep(event.row));
            }
            Method::Realloc => {
                assert_ne!(event.pointer, 0, "failed realloc at {i} invalidates the trial");
                assert!(i < f && prep(event.row), "successful realloc at {i} outside pre-fit C-PREP FAILS");
                let old = active.remove(&event.old_pointer).expect("realloc predecessor is active");
                assert_eq!(old, event.predecessor);
                let predecessor = births.get_mut(&old).unwrap();
                assert!(predecessor.row == event.row && predecessor.index < f && !predecessor.retired);
                assert_eq!((predecessor.size, predecessor.align), (event.size, event.align));
                predecessor.retired = true;
                assert_eq!(event.in_place, event.pointer == event.old_pointer);
                assert!(event.generation != 0 && event.generation != old && !active.contains_key(&event.pointer));
                births.insert(event.generation, Birth { size: event.new_size, align: event.align, index: i, row: event.row, retired: false });
                active.insert(event.pointer, event.generation);
                live = live - event.size + event.new_size;
                reallocs += 1;
            }
            Method::Dealloc => {
                let generation = active.remove(&event.old_pointer).expect("free of an in-session birth");
                assert_eq!(generation, event.generation);
                let birth = births.get_mut(&generation).unwrap();
                assert_eq!((birth.size, birth.align), (event.size, event.align));
                assert!(!birth.retired);
                if prep(birth.row) {
                    assert!(i < f && event.row == birth.row, "C-PREP generation {generation} retired outside its own pre-fit operation");
                }
                birth.retired = true;
                live -= event.size;
            }
            Method::Empty => panic!("empty event {i}"),
        }
        assert_eq!(live, event.live_requested, "replayed live bytes at event {i}");
        if i < r {
            prep_peak = prep_peak.max(event.live_requested);
        }
    }
    assert!(active.is_empty() && births.values().all(|birth| birth.retired), "final active generations remain");
    // The canonical 16 covered post-fit births, in exact source order.
    let layout = |layout: Layout| (layout.size(), layout.align());
    let (v, a, u_width, r_width, t) = (run.plan.values, run.plan.owned, run.plan.arguments, run.plan.returns, run.realization.transfer_width);
    let frame_maps = [layout(Layout::array::<Option<RuntimeValue>>(v).unwrap()), layout(Layout::array::<Option<ValueId>>(a).unwrap())];
    let rows_layout = layout(Layout::array::<BufferSlot>(2).unwrap());
    let expected = [
        ("l2f05.cov.pool", Method::Alloc, layout(Layout::array::<Option<InterpreterFrame>>(2).unwrap()), run.pool[0]),
        ("l2f05.cov.pool", Method::Alloc, frame_maps[0], run.pool[1]),
        ("l2f05.cov.pool", Method::Alloc, frame_maps[1], run.pool[2]),
        ("l2f05.cov.pool", Method::Alloc, frame_maps[0], run.pool[3]),
        ("l2f05.cov.pool", Method::Alloc, frame_maps[1], run.pool[4]),
        ("l2f05.cov.pool", Method::Alloc, rows_layout, run.pool[5]),
        ("l2f05.cov.pool", Method::Alloc, layout(Layout::array::<RuntimeValue>(u_width).unwrap()), run.pool[6]),
        ("l2f05.cov.pool", Method::Alloc, layout(Layout::array::<RuntimeValue>(u_width).unwrap()), run.pool[7]),
        ("l2f05.cov.pool", Method::Alloc, rows_layout, run.pool[8]),
        ("l2f05.cov.pool", Method::Alloc, layout(Layout::array::<RuntimeValue>(r_width).unwrap()), run.pool[9]),
        ("l2f05.cov.pool", Method::Alloc, layout(Layout::array::<RuntimeValue>(r_width).unwrap()), run.pool[10]),
        // S0's pointer has no existing observer: joined by source ordinal and layout.
        ("l2f05.cov.store", Method::Zeroed, (96, 8), 0),
        ("l2f05.cov.store", Method::Alloc, (32, 8), run.task.0),
        ("l2f05.cov.store", Method::Alloc, (8, 8), run.fuel.0),
        ("l2f05.cov.store", Method::Alloc, (32, 8), run.arena.0),
        ("l2f05.cov.transfer", Method::Alloc, layout(Layout::array::<RuntimeValue>(t).unwrap()), run.transfer.0),
    ];
    assert_eq!(r - f, expected.len(), "canonical covered post-fit births");
    for (k, (event, (row, method, (size, align), pointer))) in trace.events[f..r].iter().zip(expected).enumerate() {
        assert_eq!((event.row, event.method, event.size, event.align), (row, method, size, align), "covered request {k}");
        if pointer != 0 {
            assert_eq!(event.pointer, pointer, "covered request {k} identity");
        }
    }
    for (row, action, pointer) in [("l2f05.cov.pool", "P0", run.pool[0]), ("l2f05.cov.transfer", "X0", run.transfer.0)] {
        let marker = trace.markers.iter().find(|marker| marker.row == row && marker.action == action).unwrap();
        let birth = trace.events[f..r].iter().find(|event| event.pointer == pointer).unwrap();
        assert_eq!((marker.pointer, marker.generation), (pointer, birth.generation), "{action} marker join");
    }
    // W-RUN: no birth on any route. A protected stop frees, in order, the cut's
    // current arena (its exact row), then the depth-one terminal discharge of
    // the T and fuel payloads (interpreter.rs:2085-2090).
    let frees = trace.events[r..u].iter().map(|event| (event.method, event.old_pointer, event.size, event.align)).collect::<Vec<_>>();
    let expected_frees = if protected {
        vec![
            (Method::Dealloc, run.arena.0, 32, 8),
            (Method::Dealloc, run.task.0, 32, 8),
            (Method::Dealloc, run.fuel.0, 8, 8),
        ]
    } else {
        Vec::new()
    };
    assert_eq!(frees, expected_frees, "W-RUN callbacks");
    assert!(trace.events[u..z].iter().all(|event| event.method == Method::Dealloc));
    assert_eq!(z - r, 16, "every covered generation retires once by a matching Dealloc");
    format!(
        "W-PREP C-PREP births {prep_births} reallocs {reallocs} prep peak {prep_peak} | covered 16 | W-RUN frees {} births 0 | W-FINAL frees {} | events {} markers {} | full-final peak {}",
        u - r,
        z - u,
        trace.events.len(),
        trace.markers.len(),
        trace.peak_requested
    )
}
#[cfg(loom_c4_m2_link)]
fn family_c_census(h: &FamilyC, task: &[i64; 4], q: i64, max_steps: u64, protected: bool) -> (FamilyCRun, String) {
    let mut trial = family_c_trial(h, max_steps);
    let mut session = crate::c4_m2_allocator_probe::Session::new(65_536, 4_096, 4_096).expect("disarmed census setup");
    let guard = session.arm().expect("one census window");
    let run = family_c_run(&mut trial, h, task, q, true);
    drop(guard);
    let trace = session.into_trace();
    family_c_check_common(&trial, h, &run);
    // C-HARN after disarm: baseline Interpreter, both reports and the caller.
    drop(trial);
    let summary = family_c_census_check(&trace, &run, protected);
    (run, summary)
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_owner_r2_preview_scan_census_t4_q0_to_q5() {
    let h = family_c();
    for q in 0..=5 {
        let (run, summary) = family_c_census(&h, &FAMILY_C_T4, q as i64, 100_000, false);
        family_c_check_success(&run, q);
        println!("C1 census q={q} {FAMILY_C}: {summary}");
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_owner_r2_preview_scan_census_cut_at_every_site() {
    let h = family_c();
    for (cut, block, position, _, _, _, writes) in FAMILY_C_C2 {
        let (run, summary) = family_c_census(&h, &FAMILY_C_T4, 2, cut, true);
        family_c_check_protected(&run, Failure::InterpreterWork, cut, writes);
        println!("C2 census cut={cut} block {block} position {position} {FAMILY_C}: {summary}");
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_owner_r2_preview_scan_census_overflow_prefix() {
    let h = family_c();
    let (run, summary) = family_c_census(&h, &FAMILY_C_OVERFLOW, 1, 100_000, false);
    let (_, _, cells, _, _) = run.returned.expect("q=1 is normal");
    assert_eq!(cells, [11, 0, 0, 0]);
    println!("C3 census q=1 {FAMILY_C}: {summary}");
    for q in 2..=5 {
        let (run, summary) = family_c_census(&h, &FAMILY_C_OVERFLOW, q, 100_000, true);
        family_c_check_protected(&run, Failure::IntegerOverflow, 76, 1);
        println!("C3 census q={q} {FAMILY_C}: {summary}");
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_owner_r2_preview_scan_census_step_horizon() {
    let h = family_c();
    let (run, summary) = family_c_census(&h, &FAMILY_C_T4, 5, 213, false);
    family_c_check_success(&run, 5);
    println!("C4 census 213 {FAMILY_C}: {summary}");
    let (run, summary) = family_c_census(&h, &FAMILY_C_T4, 5, 212, true);
    family_c_check_protected(&run, Failure::InterpreterWork, 212, 4);
    println!("C4 census 212 {FAMILY_C}: {summary}");
}

/// W-POOL: the 44 source-defined pool prefixes (site 0..10, before/after,
/// prior None/Index), each in its own Session(22,64,11), plus a no-fault
/// 11-birth/11-free control and allowance-one-short controls. Independent
/// allocator callbacks prove the frees; the lexical after_drop does not.
#[cfg(loom_c4_m2_link)]
#[test]
fn scan_owner_r2_preview_scan_census_pool_prefixes() {
    use crate::c4_m2_allocator_probe::{Method, Session, Trace, operation, scalar_marker};
    let h = family_c();
    let module = &h.preview.module;
    let plan = derive_scan_frame_map_plan(module, 2).unwrap();
    assert_eq!((plan.depth, plan.arguments, plan.returns), (2, 6, 5));
    let window = |allowance: usize, prior: Option<Failure>, fault: Option<P0S2SourceFault>| {
        let mut denied = P0ScanPoolTrace::default();
        let mut status = prior;
        let mut session = Session::new(22, 64, 11).expect("disarmed pool census");
        let guard = session.arm().expect("one pool window");
        scalar_marker("l2f05.pool", "POOL_BEGIN", 0);
        let result = {
            let _scope = operation("l2f05.cov.pool", "begin");
            acquire_scan_frame_pool_observed(module, 2, plan, allowance, &mut status, &mut |phase, site, pointer, bytes| {
                denied.event(phase, site, pointer, bytes, fault)
            })
            .map(drop)
        };
        scalar_marker("l2f05.pool", "POOL_END", 0);
        drop(guard);
        (result, status, denied, session.into_trace())
    };
    let check = |trace: &Trace, denied: &P0ScanPoolTrace, births: usize| {
        assert_eq!(trace.flags, 0);
        assert_eq!((trace.live_requested, trace.exported_generations, trace.carry_in_generations), (0, 0, 0));
        assert_eq!(trace.events.len(), 2 * births);
        let marks = trace.markers.iter().filter(|marker| marker.row == "l2f05.pool").map(|marker| (marker.action, marker.event_cursor)).collect::<Vec<_>>();
        assert_eq!(marks, [("POOL_BEGIN", 0), ("POOL_END", 2 * births)]);
        assert!(trace.events.iter().all(|event| event.completed && event.row == "l2f05.cov.pool"));
        let mut live = Vec::new();
        for (k, event) in trace.events[..births].iter().enumerate() {
            assert_eq!(event.method, Method::Alloc);
            assert_eq!((event.pointer, event.size), (denied.records[k].identity, denied.records[k].requested), "prefix birth {k}");
            live.push((event.pointer, event.size, event.align, event.generation));
        }
        for event in &trace.events[births..] {
            assert_eq!(event.method, Method::Dealloc);
            let at = live.iter().position(|row| row.0 == event.old_pointer).expect("free of a prefix birth");
            assert_eq!(live.remove(at), (event.old_pointer, event.size, event.align, event.generation));
        }
        assert!(live.is_empty());
    };
    // No-fault control: all 11 acquired, then dropped inside the window.
    let (result, status, denied, trace) = window(plan.requested, None, None);
    assert_eq!((result, status), (Ok(()), None));
    assert_eq!((denied.attempts, denied.acquired, denied.released, denied.overflow), (11, 11, 0, false));
    check(&trace, &denied, 11);
    println!("W-POOL no-fault {FAMILY_C}: 11 births, 11 frees, flags 0");
    for prior in [None, Some(Failure::Index)] {
        let (result, status, denied, trace) = window(plan.requested - 1, prior, None);
        assert_eq!((result, status), (Err("Budget"), prior));
        assert_eq!(denied, P0ScanPoolTrace::default());
        check(&trace, &denied, 0);
    }
    for site in 0..11 {
        for after in [false, true] {
            for prior in [None, Some(Failure::Index)] {
                let fault = Some(P0S2SourceFault::ScanPool { site: site as u8, after });
                let (result, status, denied, trace) = window(plan.requested, prior, fault);
                let births = site + usize::from(after);
                assert_eq!(result, Err("Allocation"));
                assert_eq!(status, Some(prior.unwrap_or(crate::lir::types::P0S1Failure::Allocation.into())));
                assert!(!denied.overflow);
                assert_eq!((denied.attempts, denied.acquired, denied.released), (site + 1, births, births));
                check(&trace, &denied, births);
                println!("W-POOL site {site} after {after} prior {prior:?} {FAMILY_C}: {births} births, {births} frees, flags 0");
            }
        }
    }
}
