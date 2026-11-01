//! R18 selector-prefix controls through actual execute_block dispatch.
//! OwnershipValidator builds the complete physical predecessor report. Private
//! source/module admission and SCAN entry are bypassed; every control NOT RUN.
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{OwnedOrigin, ValueOwnership};
use crate::lir::ids::OwnershipAtomId;
use crate::lir::inst::SwitchArm;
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
struct Fixture {
    baseline: LirModule,
    module: LirModule,
    function: LirFunctionId,
    entry: BlockId,
    owners: [ValueId; 2],
    atoms: [OwnershipAtomId; 2],
    selector: ValueId,
    targets: [ValueId; 2],
}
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
fn fixture(switch: bool) -> Fixture {
    // Independently produced real private modules, not a fabricated source
    // envelope. Only the second receives the raw physical component below;
    // it is deliberately not submitted to private full-module/source admission.
    let baseline = seed();
    let mut module = seed();
    let mut sequences = module
        .representations
        .entries
        .iter()
        .filter(|(_, representation)| representation.kind.is_p0_i64_sequence());
    let owned = sequences.next().expect("source issues a P0 sequence").0;
    assert!(
        sequences.next().is_none(),
        "one nominal sequence representation"
    );
    let scalar = module.representations.builtins.machine_i64;
    let selector_repr = if switch {
        scalar
    } else {
        module.representations.builtins.boolean
    };
    let selector_type = if switch { LirType::I64 } else { LirType::Bool };
    let mut function = LirFunction::new_runtime_shim(
        "selector-prefix-component".into(),
        AbiSignature {
            params: smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: owned,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: owned,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed
                },
                AbiParameter {
                    ty: selector_type,
                    representation: selector_repr,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial
                }
            ],
            returns: smallvec![
                AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: owned,
                    ownership: ResultOwnership::Produced
                },
                AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: owned,
                    ownership: ResultOwnership::Produced
                }
            ],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    );
    // This is a raw runtime component, not a closure entry with a hidden ABI.
    function.calling_convention = crate::lir::function::LirCallingConvention::RuntimeCallback;
    let (entry, owners, selector, targets, successors) = {
        let mut b = LirFunctionBuilder::new(&mut function);
        let entry = b.create_block();
        let left = b.create_block();
        let right = b.create_block();
        b.set_entry_block(entry).unwrap();
        let owners = [
            b.append_block_parameter(
                entry,
                owned,
                LirType::EnvironmentRef,
                SourceAnchor::Synthetic,
            ),
            b.append_block_parameter(
                entry,
                owned,
                LirType::EnvironmentRef,
                SourceAnchor::Synthetic,
            ),
        ];
        let selector =
            b.append_block_parameter(entry, selector_repr, selector_type, SourceAnchor::Synthetic);
        // An owned capability crosses an edge through its destination parameter,
        // even when its atom identity is unchanged. SSA dominance is insufficient.
        let successors: [(BlockId, [ValueId; 2]); 2] = [left, right].map(|target| {
            let params = std::array::from_fn(|_| {
                b.append_block_parameter(
                    target,
                    owned,
                    LirType::EnvironmentRef,
                    SourceAnchor::Synthetic,
                )
            });
            (target, params)
        });
        let term = if switch {
            Terminator::Switch {
                discriminant: selector,
                arms: vec![SwitchArm {
                    value: 1,
                    target: left,
                    args: owners.into_iter().collect(),
                }],
                default_target: right,
                default_args: owners.into_iter().collect(),
            }
        } else {
            Terminator::Branch {
                condition: selector,
                then_target: left,
                then_args: owners.into_iter().collect(),
                else_target: right,
                else_args: owners.into_iter().collect(),
            }
        };
        b.terminate(entry, term, SourceAnchor::Synthetic).unwrap();
        let targets = [
            b.append_instruction(
                left,
                Instruction::IConst { value: 19 },
                &[scalar],
                &[LirType::I64],
                SourceAnchor::Synthetic,
            )[0],
            b.append_instruction(
                right,
                Instruction::IConst { value: 23 },
                &[scalar],
                &[LirType::I64],
                SourceAnchor::Synthetic,
            )[0],
        ];
        for (target, params) in successors {
            b.terminate(
                target,
                Terminator::Return {
                    values: params.into_iter().collect(),
                },
                SourceAnchor::Synthetic,
            )
            .unwrap();
        }
        (entry, owners, selector, targets, successors)
    };
    let atoms = std::array::from_fn(|i| {
        let atom = function
            .ownership_provenance
            .create_owned_atom(owned, OwnershipAtomSource::Parameter(i as u16));
        function.values[owners[i]].ownership = ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(i as u16),
        };
        function.values[owners[i]].ownership_atom = Some(atom).into();
        // The consumed parameter is returned as a produced singleton bundle.
        // Let the real validator check that value/atom relationship independently.
        function
            .ownership_provenance
            .record_bundle(smallvec![owners[i]], owned, Some(atom));
        atom
    });
    // Each mutually exclusive successor carries the same two obligations. The
    // canonical edge checker verifies both arguments, their destination atoms,
    // and the complete live-owned set; it requires no phi/rename for this case.
    for (_, params) in successors {
        for (i, parameter) in params.into_iter().enumerate() {
            function.values[parameter].ownership = function.values[owners[i]].ownership;
            function.values[parameter].ownership_atom = Some(atoms[i]).into();
            function.ownership_provenance.record_bundle(
                smallvec![parameter],
                owned,
                Some(atoms[i]),
            );
        }
    }
    let function = module.functions.push(function);
    Fixture {
        baseline,
        module,
        function,
        entry,
        owners,
        atoms,
        selector,
        targets,
    }
}
fn prepare(
    f: &Fixture,
    selector: Option<RuntimeValue>,
) -> (Interpreter<'_>, InterpreterFrame, [P0S2Token; 2]) {
    // Independent existing ownership checker issues the actual complete report;
    // no test-only constructor/mutation fabricates cleanup actions or a plan.
    let report = OwnershipValidator::validate_with_report(&f.module).unwrap();
    let function = &f.module.functions[f.function];
    let site = FailureSite::Terminator { block: f.entry };
    let rows = report.function(f.function).unwrap().pre_execution_sites();
    let matching = rows
        .iter()
        .filter(|row| row.site == site)
        .collect::<Vec<_>>();
    assert_eq!(matching.len(), 1);
    assert_eq!(matching[0].actions.len(), 2);
    for atom in f.atoms {
        assert!(
            matching[0]
                .actions
                .contains(&CleanupAction::ReleaseAtom(atom))
        );
    }
    // Component entry only. Bypass full LIR/source admission while retaining
    // the unchanged independent physical ownership report and actual module.
    let mut interpreter = Interpreter::validate(&f.baseline).unwrap();
    interpreter.module = &f.module;
    interpreter.ownership_report = report;
    let plan = derive_scan_frame_map_plan(&f.module, 1).unwrap();
    let mut pool = acquire_scan_frame_pool(&f.module, 1, plan, plan.requested, &mut None).unwrap();
    let mut frame = pool
        .take(1, FrameId::from_u32(0), f.function, function)
        .unwrap();
    let profile = P0S1Profile {
        root_records: 2,
        setup_request_bytes: P0S1Profile::setup_request(2).unwrap() + 16,
        payload_request_bytes: 32,
        initialization_words: 4,
        terminal_records: 2,
    };
    let mut store = P0S2PreparedBacking::prepare(
        profile,
        &[P0S2BackingSpec::arena(2), P0S2BackingSpec::arena(2)],
    )
    .ok()
    .unwrap();
    let tokens = [
        store.source_new_zero(2).unwrap(),
        store.source_new_zero(2).unwrap(),
    ];
    for i in 0..2 {
        frame.values[f.owners[i]] = Some(RuntimeValue::P0S2Owner(tokens[i]));
        frame.owned_values[f.atoms[i]] = Some(f.owners[i]);
    }
    frame.values[f.selector] = selector;
    interpreter.p0_scan_frames = Some(pool);
    interpreter.p0_s2_prepared = Some(store);
    interpreter.call_depth = 1;
    // Same graph/type/geometry accepts a usable runtime selector at this
    // prefix alone. Restore the malformed field for actual dispatch below;
    // no successful edge/source/SCAN execution is inferred from this check.
    let malformed = frame.values[f.selector].take();
    frame.values[f.selector] = Some(RuntimeValue::I64(1));
    assert_eq!(
        interpreter.scan_selector_preflight(
            &function.blocks[f.entry]
                .terminator
                .as_ref()
                .unwrap()
                .operation,
            &frame
        ),
        Some(Ok(()))
    );
    frame.values[f.selector] = malformed;
    (interpreter, frame, tokens)
}
fn map_identity(frame: &InterpreterFrame) -> (usize, usize, usize, usize) {
    (
        frame.values.as_values_slice().as_ptr() as usize,
        frame.values.capacity(),
        frame.owned_values.as_values_slice().as_ptr() as usize,
        frame.owned_values.capacity(),
    )
}
fn check(switch: bool, selector: Option<RuntimeValue>, prior: Option<Failure>) {
    let f = fixture(switch);
    let (mut interpreter, mut frame, tokens) = prepare(&f, selector);
    let identity = map_identity(&frame);
    interpreter.p0_s2_first_failure = prior;
    let mut cleanup_completed = false;
    let error = interpreter
        .execute_block(
            &f.module.functions[f.function],
            f.entry,
            &mut frame,
            &mut cleanup_completed,
        )
        .unwrap_err();
    assert_eq!(error, "");
    assert!(cleanup_completed);
    assert_eq!(
        interpreter.p0_s2_first_failure,
        Some(prior.unwrap_or(Failure::InterpreterPlanNonpass))
    );
    // Both original roots and exact ownership cells were cleaned, not just the
    // selector. This is observed before frame recycle or any root fallback.
    for i in 0..2 {
        assert_eq!(frame.values[f.owners[i]], None);
        assert_eq!(frame.owned_values[f.atoms[i]], None);
        assert!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(tokens[i])
                .is_err()
        );
    }
    for target in f.targets {
        assert_eq!(frame.values[target], None);
    }
    assert_eq!(map_identity(&frame), identity);
    assert_eq!(interpreter.steps, 1);
    let trace = &interpreter.p0_s2_source_trace;
    let phases = &trace.phases[..usize::from(trace.phase_count)];
    assert_eq!(phases, &[1, 2]);
    assert_eq!(trace.cleanup_budget_count, 1);
    assert_eq!(trace.cleanup_budgets[0], [1, 1, 1, 1]);
    assert!(interpreter.p0_scan_frames.as_ref().unwrap().frames[0].is_none());
    interpreter
        .scan_recycle_frame(1, true, cleanup_completed, frame)
        .unwrap();
    let recycled = interpreter.p0_scan_frames.as_ref().unwrap().frames[0]
        .as_ref()
        .unwrap();
    assert_eq!(map_identity(recycled), identity);
    assert!(recycled.values.values().all(Option::is_none));
    assert!(recycled.owned_values.values().all(Option::is_none));
}
fn poison() -> RuntimeValue {
    RuntimeValue::Poison(PoisonReason::InactiveSumPayload {
        variant: 1,
        slot: 0,
    })
}
#[test]
fn scan_r18_actual_branch_absent_selector_cleans_complete_predecessor() {
    check(false, None, None);
}
#[test]
fn scan_r18_actual_branch_poison_selector_cleans_complete_predecessor() {
    check(false, Some(poison()), None);
}
#[test]
fn scan_r18_actual_branch_non_i64_selector_cleans_complete_predecessor() {
    check(false, Some(RuntimeValue::Unit), None);
}
#[test]
fn scan_r18_actual_switch_absent_selector_cleans_complete_predecessor() {
    check(true, None, None);
}
#[test]
fn scan_r18_actual_switch_poison_selector_cleans_complete_predecessor() {
    check(true, Some(poison()), None);
}
#[test]
fn scan_r18_actual_switch_non_i64_selector_cleans_complete_predecessor() {
    check(true, Some(RuntimeValue::Unit), None);
}
#[test]
fn scan_r18_selector_dispatch_preserves_fixed_first_failure() {
    for switch in [false, true] {
        check(switch, Some(poison()), Some(Failure::Index));
    }
}
#[test]
fn scan_r18_failed_predecessor_cleanup_never_recycles_geometry_valid_frame() {
    for switch in [false, true] {
        let f = fixture(switch);
        let (mut interpreter, mut frame, tokens) = prepare(&f, None);
        let successor = interpreter
            .p0_s2_prepared
            .as_mut()
            .unwrap()
            .source_transfer(tokens[1])
            .unwrap();
        let identity = map_identity(&frame);
        let mut cleanup_completed = false;
        assert!(
            interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleanup_completed
                )
                .is_err()
        );
        assert_eq!(
            interpreter.p0_s2_first_failure,
            Some(Failure::InterpreterPlanNonpass)
        );
        assert!(!cleanup_completed);
        assert_eq!(map_identity(&frame), identity);
        for i in 0..2 {
            assert_eq!(frame.owned_values[f.atoms[i]], Some(f.owners[i]));
        }
        assert_eq!(
            &interpreter.p0_s2_source_trace.phases
                [..usize::from(interpreter.p0_s2_source_trace.phase_count)],
            &[1]
        );
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(tokens[0])
                .unwrap(),
            2
        );
        assert!(
            interpreter
                .scan_recycle_frame(1, true, cleanup_completed, frame)
                .is_err()
        );
        assert!(interpreter.p0_scan_frames.as_ref().unwrap().frames[0].is_none());
        assert_eq!(
            interpreter.p0_s2_first_failure,
            Some(Failure::InterpreterPlanNonpass)
        );
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(tokens[0])
                .unwrap(),
            2
        );
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(successor)
                .unwrap(),
            2
        );
    }
}
#[test]
fn scan_r18_non_scan_selector_prefix_diagnostics_remain_exact() {
    for switch in [false, true] {
        for selector in [None, Some(poison()), Some(RuntimeValue::Unit)] {
            let f = fixture(switch);
            let (mut interpreter, mut frame, _) = prepare(&f, selector.clone());
            interpreter.p0_scan_frames = None;
            let mut cleanup_completed = false;
            let error = interpreter
                .execute_block(
                    &f.module.functions[f.function],
                    f.entry,
                    &mut frame,
                    &mut cleanup_completed,
                )
                .unwrap_err();
            match (switch, selector) {
                (false, None) => assert_eq!(error, "Uninitialized branch condition"),
                (false, Some(RuntimeValue::Poison(_))) => {
                    assert!(error.starts_with("PoisonedBranchCondition:"))
                }
                (false, _) => assert_eq!(error, "InvalidBranchCondition: Unit"),
                (true, None) => assert_eq!(error, "Uninitialized switch discriminant"),
                (true, _) => assert!(!error.is_empty()),
            }
            assert!(!cleanup_completed);
            assert_eq!(interpreter.p0_s2_first_failure, None);
            assert_eq!(interpreter.p0_s2_source_trace.phase_count, 0);
            for i in 0..2 {
                assert_eq!(frame.owned_values[f.atoms[i]], Some(f.owners[i]));
            }
        }
    }
}

#[test]
fn scan_r18_empty_aliases_without_actual_cleanup_are_not_recyclable() {
    let f = fixture(false);
    let (mut interpreter, mut frame, tokens) = prepare(&f, None);
    // Intentional component corruption, not a second valid source/failure.
    // The former population-only recycle gate would silently accept it.
    for i in 0..2 {
        frame.values[f.owners[i]] = None;
        frame.owned_values[f.atoms[i]] = None;
    }
    assert!(
        interpreter
            .scan_recycle_frame(1, true, false, frame)
            .is_err()
    );
    assert!(interpreter.p0_scan_frames.as_ref().unwrap().frames[0].is_none());
    assert_eq!(
        interpreter.p0_s2_first_failure,
        Some(Failure::InterpreterPlanNonpass)
    );
    for token in tokens {
        assert_eq!(
            interpreter
                .p0_s2_prepared
                .as_ref()
                .unwrap()
                .source_length(token)
                .unwrap(),
            2
        );
    }
}
