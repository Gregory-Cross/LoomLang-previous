//! Genuine textual-source controls: NOT RUN by the outside author.
//! No kernel callback, hand-built LIR or fixture-value shortcut supplies the result.
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::ids::LirFunctionId;
use crate::lir::inst::Instruction;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::module::LirModule;
use crate::lir::types::{P0S1AllocationFault, P0S1Profile, P0S1Receipt, P0S2Operation};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

// One real let helper with its existing single-scalar capture shape.
// The positive controls keep the three reported cells in [0,99], making
// a+100*b+10000*c an injective encoding at this selected finite scope.
// Q is a second host-owned typed task with read index, write index, second
// read index and write value. This keeps source bytes fixed across data controls.
const NO_LOOP: &str = concat!(
    "fn{main,{n},let{b,",
    "p0_write{p0_zero{n},p0_task_read{p0_import{1},1},p0_task_read{p0_import{1},3}},",
    "p0_field{{",
    "add{p0_task_read{p0_import{0},p0_task_read{p0_import{1},0}},",
    "add{mul{p0_read{b,p0_task_read{p0_import{1},1}},100},",
    "mul{p0_read{b,p0_task_read{p0_import{1},2}},10000}}},",
    "p0_drop{b}},0}}}"
);
struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("loom_s2a_source_{}_{}_{}.loom", std::process::id(), stamp, n));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
    fn path(&self) -> &str { self.0.to_str().unwrap() }
}
impl Drop for SourceFile {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
}
fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(vec!["codex".into(), "s2a".into(), "r1".into()], vec!["main".into()], vec![]).unwrap()
}
fn module(source: &str) -> LirModule {
    let file = SourceFile::new(source);
    let module = Linker::new().link_p0_s1_executable_lir_for_target(
        file.path(), context(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),
        super::sequence_ownership::PrivateSequenceAnalysisLimits { path_states: 16_384, steps: 65_536 },
    ).unwrap();
    // The subject has no branch/backedge and includes actual source store ops.
    assert!(module.functions.values().all(|f| f.blocks.len() == 1));
    for expected in [P0S2Operation::Import, P0S2Operation::ReadTask, P0S2Operation::Read, P0S2Operation::Write] {
        assert!(module.functions.values().any(|f| f.instructions.values().any(|i| matches!(&i.operation, Instruction::P0S2 { operation, .. } if *operation == expected))));
    }
    module
}
fn entry(module: &LirModule) -> (Interpreter<'_>, LirFunctionId, RuntimeValue) {
    let mut interpreter = Interpreter::validate(module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    // An independent, deliberately excess setup allowance for the initializer,
    // which imports no task and creates no store root. It is not an exact oracle.
    let initialized = interpreter.initialize_p0_s1_root(initializer, P0S1Profile {
        root_records: 1, setup_request_bytes: 1024, payload_request_bytes: 0,
        initialization_words: 0, terminal_records: 1,
    }).unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = initialized.as_slice() else { panic!("source initializer did not return its callable"); };
    (interpreter, *entry, environment.clone())
}
// Independent GNU x86_64/cfg(test) account: 320 store metadata/inline +
// 112 environments + 128 events + 32 map slots + 32 captures + 8 host root
// tokens + 8 S2 prepared-owner cursor header. No meter result sets these operands.
const EXACT: P0S1Profile = P0S1Profile {
    root_records: 3, setup_request_bytes: 640, payload_request_bytes: 96,
    initialization_words: 20, terminal_records: 3,
};
const TASK: [i64;4] = [11,23,37,41];
const Q: [i64;4] = [2,1,0,73];
fn closed(r: P0S1Receipt, roots: u32) {
    assert_eq!((r.published_roots, r.released_roots, r.live_roots), (roots, roots, 0));
    assert_eq!(r.backing_allocations, r.backing_deallocations);
    assert_eq!(r.metadata_request_bytes, r.metadata_released_bytes);
}
fn finish(interpreter: &mut Interpreter<'_>, environment: &RuntimeValue) {
    interpreter.release_root(environment).unwrap();
    interpreter.finish().unwrap();
}
fn refuse(q: &[i64], task: &[i64], n: i64, profile: P0S1Profile, expected: &str, roots: u32) {
    let m = module(NO_LOOP); let (mut i, e, env) = entry(&m);
    let caller=capture_snapshot(&i,&env);let input_pointers=(task.as_ptr(),q.as_ptr());
    let input_words=(task.to_vec(),q.to_vec()); // named pre-entry test baseline only
    let mut output=RuntimeValue::I64(-923);
    let result=i.execute_with_p0_s2_tasks(e, &[env.clone(), RuntimeValue::I64(n)], profile, &[task, q]);
    if let Ok(values)=&result {output=values[0].clone();}
    let error=result.unwrap_err();
    assert!(error.contains(expected), "{error}");
    closed(i.p0_s1_receipt().unwrap(), roots);
    assert!(i.is_live_root(&env));
    if expected=="outside the logical length" {
        assert_eq!(i.p0_s2_first_failure_for_test(),Some(crate::lir::types::p0_s2::P0S2Failure::Index));
        assert_eq!(output,RuntimeValue::I64(-923));assert_capture_snapshot(&i,&env,&caller);
        assert_eq!((task.as_ptr(),q.as_ptr()),input_pointers);assert_eq!(task,input_words.0.as_slice());assert_eq!(q,input_words.1.as_slice());
        let r=i.p0_s1_receipt().unwrap();assert_eq!(r.initialized_bytes,(2*task.len()+2*q.len()+n as usize) as u64*8);
        let physical=u32::from(!task.is_empty())+u32::from(!q.is_empty())+u32::from(n!=0);
        assert_eq!((r.backing_allocations,r.backing_deallocations),(physical,physical));
        assert_eq!((r.metadata_request_bytes,r.metadata_released_bytes),(96,96));
        let trace=i.p0_s2_source_trace_for_test();assert!(trace.source_entered);assert_cleanup_allowance_unchanged(&trace);
        let phases=&trace.phases[..usize::from(trace.phase_count)];
        assert!(phases.iter().position(|p|*p==1).unwrap()<phases.iter().rposition(|p|*p==2).unwrap());
        assert!(phases.iter().rposition(|p|*p==2).unwrap()<phases.iter().position(|p|*p==3).unwrap());
        assert_eq!(&phases[phases.len()-2..],&[4,5]);
        eprintln!("R6-late-index task_words={} q_words={} n={n} roots={roots} initialized={} assertions=complete",task.len(),q.len(),r.initialized_bytes);
    }
    finish(&mut i, &env);
}

fn assert_cleanup_allowance_unchanged(trace:&crate::lir::interpreter::P0S2SourceTrace) {
    assert!(!trace.cleanup_budget_overflow);assert!(trace.cleanup_budget_count>0);
    for row in &trace.cleanup_budgets[..usize::from(trace.cleanup_budget_count)] {
        assert_eq!((row[0],row[1]),(row[2],row[3]),"required cleanup charged normal step/depth");
    }
}

#[test]
fn s2_source_no_loop_real_route_reports_37_73_0() {
    let m = module(NO_LOOP); let (mut i, e, env) = entry(&m);
    // The implementation's request is a checked observation of the frozen
    // independent literal, never the source of the funding amount.
    assert_eq!(i.p0_s1_setup_request(e, 3).unwrap(), 632);
    let result = i.execute_with_p0_s2_tasks(e, &[env.clone(), RuntimeValue::I64(4)], EXACT, &[&TASK, &Q]).unwrap();
    assert_eq!(result.as_slice(), &[RuntimeValue::I64(7337)]);
    let r = i.p0_s1_receipt().unwrap(); closed(r, 3);
    assert_eq!((r.backing_allocations, r.initialized_bytes, r.metadata_request_bytes), (3,160,96));
    assert_eq!(TASK, [11,23,37,41]);
    finish(&mut i, &env);
}
#[test]
fn s2_source_same_bytes_follow_different_task_and_indices() {
    let m = module(NO_LOOP); let (mut i, e, env) = entry(&m);
    let q = [0,3,1,89];
    let result = i.execute_with_p0_s2_tasks(e, &[env.clone(), RuntimeValue::I64(4)], EXACT, &[&TASK, &q]).unwrap();
    assert_eq!(result.as_slice(), &[RuntimeValue::I64(8911)]);
    closed(i.p0_s1_receipt().unwrap(), 3);
    finish(&mut i, &env);
}
#[test]
fn s2_source_sixty_four_words_use_same_source_without_loops() {
    let m = module(NO_LOOP); let (mut i, e, env) = entry(&m);
    let task = std::array::from_fn::<_,64,_>(|n| n as i64 % 50 + 5);
    let q = [63,62,0,91];
    let p = P0S1Profile { payload_request_bytes: 1056, initialization_words: 200, ..EXACT };
    let result = i.execute_with_p0_s2_tasks(e, &[env.clone(), RuntimeValue::I64(64)], p, &[&task, &q]).unwrap();
    assert_eq!(result.as_slice(), &[RuntimeValue::I64(9118)]);
    let r = i.p0_s1_receipt().unwrap(); closed(r,3); assert_eq!(r.initialized_bytes,1600);
    finish(&mut i, &env);
}
#[test]
fn s2_source_task_negative_and_end_indices_refuse_after_arena_commit() {
    for index in [-1,4] { refuse(&[index,1,0,73], &TASK, 4, EXACT, "outside the logical length", 3); }
}
#[test]
fn s2_source_write_negative_and_end_indices_refuse_before_write_commit() {
    for index in [-1,4] { refuse(&[2,index,0,73], &TASK, 4, EXACT, "outside the logical length", 3); }
}
#[test]
fn s2_source_empty_task_cannot_fake_a_read() {
    refuse(&Q, &[], 4, EXACT, "outside the logical length", 3);
}
#[test]
#[ignore = "SUPERSEDED_FOR_S2_PREPARED_BOUND_V1: complete prefit precedes new roots; replacement s2_source_complete_prefit_preserves_predecessor_and_previous_receipt"]
fn s2_source_one_short_payload_and_initialization_clean_prepared_tasks() {
    refuse(&Q, &TASK, 4, P0S1Profile { payload_request_bytes:95, ..EXACT }, "payload request is not funded", 2);
    refuse(&Q, &TASK, 4, P0S1Profile { initialization_words:19, ..EXACT }, "initialization is not funded", 2);
}
#[test]
fn s2_source_one_short_setup_and_terminal_leave_previous_receipt_intact() {
    let m = module(NO_LOOP); let (mut i,e,env) = entry(&m);
    let state = i.p0_s1_entry_state_for_test(); let receipt = i.p0_s1_receipt();
    for (p, expected) in [
        (P0S1Profile { setup_request_bytes:639, ..EXACT }, "setup request is not funded"),
        (P0S1Profile { terminal_records:2, ..EXACT }, "terminal cleanup is not prepaid"),
    ] {
        let error = i.execute_with_p0_s2_tasks(e, &[env.clone(), RuntimeValue::I64(4)], p, &[&TASK,&Q]).unwrap_err();
        assert!(error.contains(expected), "{error}");
        assert_eq!(i.p0_s1_entry_state_for_test(),state);
        assert_eq!(i.p0_s1_receipt(),receipt);
    }
    finish(&mut i,&env);
}
#[test]
fn s2_source_import_and_arena_allocation_faults_clean_exact_prior_roots() {
    use crate::lir::types::p0_s2::{P0S2BackingSpec, P0S2PreparedBacking};
    // Preparation only: the actual source owner is retained, but its body is
    // not entered here. This is not an end-to-end source execution or a plan proof.
    let m = module(NO_LOOP); let (mut i,e,env) = entry(&m);
    let state = i.p0_s1_entry_state_for_test(); let prior = i.p0_s1_receipt();
    let specs = [P0S2BackingSpec::task(4), P0S2BackingSpec::task(4), P0S2BackingSpec::arena(4)];
    for constructor in [0,1,2] {
        for fault in [P0S1AllocationFault::NullBacking { constructor }, P0S1AllocationFault::AfterAllocation { constructor }] {
            let (error, receipt) = P0S2PreparedBacking::prepare_fault_for_test(EXACT, &specs, fault).err().unwrap();
            assert_eq!(error, crate::lir::types::p0_s2::P0S2Failure::Store(crate::lir::types::P0S1Failure::Allocation));
            closed(receipt.unwrap(),0);
            assert_eq!(i.p0_s1_entry_state_for_test(),state);
            assert_eq!(i.p0_s1_receipt(),prior);
            assert!(i.is_live_root(&env));
        }
    }
    // e stays an independently built source entry, never a kernel callback.
    assert!(m.functions.get(e).is_some());
    assert_eq!(TASK,[11,23,37,41]); assert_eq!(Q,[2,1,0,73]);
    finish(&mut i,&env);
}
#[test]
fn s2_source_import_slot_is_checked_against_complete_host_population() {
    let changed = NO_LOOP.replace("p0_import{0}", "p0_import{2}");
    let m = module(&changed); let (mut i,e,env) = entry(&m);
    let error = i.execute_with_p0_s2_tasks(e, &[env.clone(),RuntimeValue::I64(4)], EXACT, &[&TASK,&Q]).unwrap_err();
    assert!(error.contains("outside the logical length"), "{error}");
    closed(i.p0_s1_receipt().unwrap(),3);
    finish(&mut i,&env);
}
#[test]
fn s2_source_task_mode_refuses_write_and_drop_in_semantic_derivation() {
    for source in [
        "fn{main,{n},p0_field{{p0_drop{p0_import{0}},n},1}}",
        "fn{main,{n},p0_drop{p0_write{p0_import{0},n,73}}}",
    ] {
        let file = SourceFile::new(source);
        let error = match Linker::new().link_p0_s1_solved_with_source_identity(file.path(), context()) {
            Ok(_) => panic!("task loan acquired source write/drop authority"),
            Err(error) => error,
        };
        assert!(format!("{error:#}").contains("incompatible semantic types"), "{error}");
    }
}
#[test]
fn s2_source_import_loan_corruption_is_refused_by_retained_replay() {
    use crate::lir::function::ValueOwnership;
    let mut m = module(NO_LOOP);
    assert!(Interpreter::validate(&m).is_ok());
    let (f,v) = m.functions.iter().find_map(|(f,data)| {
        data.instructions.values().find_map(|i| match &i.operation {
            Instruction::P0S2 { operation:P0S2Operation::Import,.. } => Some((f,i.results[0])),
            _ => None,
        })
    }).unwrap();
    m.functions[f].values[v].ownership = ValueOwnership::Trivial;
    assert!(Interpreter::validate(&m).is_err());
}


#[test]
fn s2_source_task_loan_cannot_cross_return_or_generated_let_boundary() {
    for source in [
        "fn{main,{slot},p0_import{slot}}",
        "fn{main,{n},let{t,p0_import{n},p0_task_read{t,0}}}",
    ] {
        let file = SourceFile::new(source);
        let error = match Linker::new().link_p0_s1_executable_lir_for_target(
            file.path(), context(),
            SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),
            super::sequence_ownership::PrivateSequenceAnalysisLimits { path_states:16_384, steps:65_536 },
        ) {
            Ok(_) => panic!("S2a task loan crossed a source callable boundary"),
            Err(error) => error,
        };
        assert!(format!("{error:#}").contains("S2a task loan cannot cross a source callable boundary"), "{error}");
    }
}


#[test]
fn s2_source_unprepared_demo_is_held_before_any_entry_effect() {
    let changed = NO_LOOP.replace("p0_zero{n}","p0_zero{add{n,0}}");
    let m = module(&changed); let (mut i,e,env) = entry(&m);
    let state = i.p0_s1_entry_state_for_test(); let prior = i.p0_s1_receipt();
    let error = i.execute_with_p0_s2_tasks(e, &[env.clone(),RuntimeValue::I64(4)], EXACT, &[&TASK,&Q]).unwrap_err();
    assert!(error.contains("P0-S2 HELD: prepared source plan"),"{error}");
    // Selecting the S1 entrance must not bypass the hold for reachable S2.
    let error = i.execute_with_p0_s1_profile(e, &[env.clone(),RuntimeValue::I64(4)], EXACT).unwrap_err();
    assert!(error.contains("P0-S2 HELD: prepared source plan"),"{error}");
    assert_eq!(i.p0_s1_entry_state_for_test(),state);
    assert_eq!(i.p0_s1_receipt(),prior);
    assert!(i.is_live_root(&env));
    finish(&mut i,&env);
}


#[test]
fn s2_source_complete_prefit_preserves_predecessor_and_previous_receipt() {
    let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
    let state=i.p0_s1_entry_state_for_test(); let receipt=i.p0_s1_receipt();
    for (p,expected) in [
        (P0S1Profile { payload_request_bytes:95,..EXACT },"payload request is not funded"),
        (P0S1Profile { initialization_words:19,..EXACT },"initialization is not funded"),
    ] {
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],p,&[&TASK,&Q]).unwrap_err();
        assert!(error.contains(expected),"{error}");
        assert_eq!(i.p0_s1_entry_state_for_test(),state);
        assert_eq!(i.p0_s1_receipt(),receipt);
        assert!(i.is_live_root(&env));
    }
    finish(&mut i,&env);
}

#[test]
fn s2_source_zero_normal_allowance_preserves_required_status_and_cleanup() {
    use crate::lir::types::p0_s2::P0S2Failure;
    let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
    i.p0_s2_zero_normal_allowance_for_test();
    let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
    assert!(error.contains("InterpreterStepLimit"),"{error}");
    assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::InterpreterWork));
    let receipt=i.p0_s1_receipt().unwrap();
    closed(receipt,2);
    assert_eq!((receipt.backing_allocations,receipt.backing_deallocations),(3,3));
    assert!(i.is_live_root(&env));
    finish(&mut i,&env);
}

#[test]
fn s2_source_fixed_predecessor_status_and_late_index_failure() {
    use crate::lir::types::p0_s2::P0S2Failure;
    // A fixed eight-byte predecessor allowance, not allocation or measured peak.
    assert!(std::mem::size_of::<Option<P0S2Failure>>()<=8);
    let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
    let q=[-1,1,0,73];
    let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&q]).unwrap_err();
    assert!(error.contains("outside the logical length"),"{error}");
    assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::Index));
    closed(i.p0_s1_receipt().unwrap(),3);
    assert!(i.is_live_root(&env));
    finish(&mut i,&env);
}

// R4 source qualification. Every body below is NOT RUN by the outside author.
fn capture_snapshot(i: &Interpreter<'_>, env: &RuntimeValue) -> (usize, usize, crate::lir::interpreter::EnvironmentObject) {
    let RuntimeValue::Environment(handle)=env else { panic!("expected caller environment"); };
    let object=&i.heap.environments[*handle];
    (object.captures.as_ptr() as usize,object.captures.capacity(),object.clone())
}
fn assert_capture_snapshot(i: &Interpreter<'_>, env: &RuntimeValue,
    snapshot: &(usize,usize,crate::lir::interpreter::EnvironmentObject)) {
    let RuntimeValue::Environment(handle)=env else { panic!("expected caller environment"); };
    let object=&i.heap.environments[*handle];
    assert_eq!((object.captures.as_ptr() as usize,object.captures.capacity()),(snapshot.0,snapshot.1));
    assert_eq!(object,&snapshot.2);
}
fn assert_deferred_primitive(source: &str, task: &[i64], q: &[i64],
    expected: crate::lir::types::p0_s2::P0S2Failure, message: &str) {
    let m=module(source); let (mut i,e,env)=entry(&m);
    let caller=capture_snapshot(&i,&env);
    i.p0_s2_source_fault_for_test(None);
    let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[task,q]).unwrap_err();
    assert_eq!(error,message);
    assert_eq!(i.p0_s2_first_failure_for_test(),Some(expected));
    assert!(std::mem::size_of::<Option<crate::lir::types::p0_s2::P0S2Failure>>()<=8);
    let receipt=i.p0_s1_receipt().unwrap(); closed(receipt,3);
    assert_eq!((receipt.backing_allocations,receipt.backing_deallocations),(3,3));
    assert_eq!(receipt.initialized_bytes,160);
    assert_eq!(i.heap.environments.values().filter(|o| o.alive).count(),1);
    assert!(i.heap.environments.values().filter(|o| !o.alive).all(|o| o.captures.is_empty() && o.captures.capacity()==0));
    assert_capture_snapshot(&i,&env,&caller);
    let trace=i.p0_s2_source_trace_for_test();
    assert_eq!((trace.reserve_attempts,trace.secured_tables),(31,31));
    assert!(trace.source_entered);
    let phases=&trace.phases[..usize::from(trace.phase_count)];
    assert_eq!(trace.helper_calls,1);
    let fixed=phases.iter().position(|p| *p==1).unwrap();
    let cleanup=phases.iter().rposition(|p| *p==2).unwrap();
    let store=phases.iter().position(|p| *p==3).unwrap();
    let scope=phases.iter().position(|p| *p==4).unwrap();
    let diagnostic=phases.iter().position(|p| *p==5).unwrap();
    assert!(fixed<cleanup && cleanup<store && store<scope && scope<diagnostic,"{phases:?}");
    assert_eq!(phases.iter().filter(|p| **p==5).count(),1);
    assert!(i.is_live_root(&env));
    finish(&mut i,&env);
}

#[test]
fn s2_source_late_multiply_overflow_is_fixed_before_cleanup_and_message() {
    use crate::lir::types::p0_s2::P0S2Failure;
    assert_deferred_primitive(NO_LOOP,&TASK,&[2,1,0,i64::MAX],P0S2Failure::IntegerOverflow,"Integer overflow");
    assert_eq!(P0S2Failure::IntegerOverflow.status(),crate::lir::status::STATUS_INTEGER_OVERFLOW);
}
#[test]
fn s2_source_late_addition_overflow_is_fixed_before_cleanup_and_message() {
    use crate::lir::types::p0_s2::P0S2Failure;
    assert_deferred_primitive(NO_LOOP,&[11,23,i64::MAX,41],&Q,P0S2Failure::IntegerOverflow,"Integer overflow");
}
#[test]
fn s2_source_runtime_division_modulo_and_shift_failures_keep_meanings() {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let expression="mul{p0_read{b,p0_task_read{p0_import{1},1}},100}";
    for (name,task,q,expected,message) in [
        ("div_checked",[0,23,37,41],[2,1,0,73],F::DivisionByZero,"Division by zero"),
        ("mod_checked",[0,23,37,41],[2,1,0,73],F::ModuloByZero,"Modulo by zero"),
        ("div_checked",[-1,23,37,41],[2,1,0,i64::MIN],F::SignedDivisionOverflow,"Signed division overflow"),
        ("shl_checked",[64,23,37,41],[2,1,0,73],F::InvalidShiftCount,"Invalid shift count"),
        ("shr_checked",[-1,23,37,41],[2,1,0,73],F::InvalidShiftCount,"Invalid shift count"),
    ] {
        let replacement=format!("{name}{{p0_read{{b,p0_task_read{{p0_import{{1}},1}}}},p0_task_read{{p0_import{{0}},0}}}}");
        let source=NO_LOOP.replace(expression,&replacement);
        assert_ne!(source,NO_LOOP);
        assert_deferred_primitive(&source,&task,&q,expected,message);
    }
}

#[test]
fn s2_source_actual_static_and_stack_callers_refuse_before_preparation() {
    use crate::lir::interpreter::{EnvironmentStorage,FrameId};
    use crate::lir::ids::StackEnvironmentSlot;
    use cranelift_entity::EntityRef;
    for storage in [EnvironmentStorage::Static,EnvironmentStorage::Stack {frame:FrameId::new(0),slot:StackEnvironmentSlot::new(0)}] {
        let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
        let RuntimeValue::Environment(handle)=&env else { panic!("expected caller"); };
        i.heap.environments[*handle].storage=storage;
        let caller=capture_snapshot(&i,&env);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();
        i.p0_s2_source_fault_for_test(None);
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,"prepared caller source/capture binding differs");
        assert_eq!(i.p0_s1_entry_state_for_test(),state);
        assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);
        let trace=i.p0_s2_source_trace_for_test();
        assert_eq!((trace.reserve_attempts,trace.secured_tables),(0,0));
        assert!(!trace.source_entered);
        assert!(i.is_live_root(&env));
        i.heap.environments[*handle].storage=EnvironmentStorage::RcHeap;
        finish(&mut i,&env);
    }
}

#[test]
fn s2_source_table_and_capture_faults_cover_each_real_preparation_prefix() {
    use crate::lir::interpreter::P0S2SourceFault;
    use crate::lir::types::p0_s2::P0S2Failure;
    for site in 0u8..5 {
        let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::Reserve(site)));
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::Store(crate::lir::types::P0S1Failure::Allocation)));
        assert!(error.contains("allocation"),"{error}");
        let trace=i.p0_s2_source_trace_for_test();
        assert_eq!(trace.reserve_attempts,(1u8<<(site+1))-1);
        assert_eq!(trace.secured_tables,(1u8<<site)-1);
        assert!(!trace.source_entered);
        assert_eq!(&trace.phases[..usize::from(trace.phase_count)],&[1,4,5]);
        assert_eq!(i.p0_s1_metadata_allocation_trace_for_test().allocator_boundary_calls,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);
        assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);
        assert_eq!(TASK,[11,23,37,41]);assert_eq!(Q,[2,1,0,73]);
        finish(&mut i,&env);
    }
}

#[test]
fn s2_source_metadata_faults_follow_all_table_and_capture_acquisitions() {
    use crate::lir::interpreter::P0S2SourceFault;
    for (fault,acquired) in [(P0S1AllocationFault::NullMetadata,0),(P0S1AllocationFault::AfterMetadataAllocation,1)] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::Backing(fault)));
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert!(error.contains("allocation"),"{error}");
        let trace=i.p0_s2_source_trace_for_test();
        assert_eq!((trace.reserve_attempts,trace.secured_tables),(31,31));assert!(!trace.source_entered);
        assert_eq!(&trace.phases[..usize::from(trace.phase_count)],&[1,4,5]);
        assert_eq!(trace.backing_metadata_cleanup_entry_failure,
            if matches!(fault,P0S1AllocationFault::AfterMetadataAllocation) {Some(crate::lir::types::P0S1Failure::Allocation)} else {None},
            "Backing metadata cleanup entered without its chosen fixed error");
        let metadata=i.p0_s1_metadata_allocation_trace_for_test();
        assert_eq!(metadata.allocator_boundary_calls,1);
        assert_eq!((metadata.non_null_acquisitions,metadata.deallocations_before_store),(acquired,acquired));
        assert_eq!(metadata.requested_bytes,96);
        assert_eq!((metadata.acquired_bytes,metadata.released_bytes_before_store),(u64::from(acquired)*96,u64::from(acquired)*96));
        assert!(!metadata.store_returned);
        assert_eq!(i.p0_s1_receipt(),prior);assert_eq!(i.p0_s1_entry_state_for_test(),state);
        assert_capture_snapshot(&i,&env,&caller);
        finish(&mut i,&env);
    }
}

#[test]
fn s2_source_raw_payload_faults_use_the_owning_source_entrance() {
    use crate::lir::interpreter::P0S2SourceFault;
    for ordinal in 0u32..3 {
        for after in [false,true] {
            let fault=if after {P0S1AllocationFault::AfterAllocation {constructor:ordinal}} else {P0S1AllocationFault::NullBacking {constructor:ordinal}};
            let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
            let state=i.p0_s1_entry_state_for_test();let caller=capture_snapshot(&i,&env);
            i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::Backing(fault)));
            let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
            assert!(error.contains("allocation"),"{error}");
            let trace=i.p0_s2_source_trace_for_test();
            assert_eq!((trace.reserve_attempts,trace.secured_tables),(31,31));assert!(!trace.source_entered);
            let r=i.p0_s1_receipt().unwrap();closed(r,0);
            assert_eq!((r.backing_allocations,r.backing_deallocations),(ordinal+u32::from(after),ordinal+u32::from(after)));
            assert_eq!(r.initialized_bytes,0);
            assert_eq!(i.p0_s1_entry_state_for_test(),state);
            assert_capture_snapshot(&i,&env,&caller);
            finish(&mut i,&env);
        }
    }
}

#[test]
fn s2_source_complete_thresholds_refuse_before_any_covered_acquisition() {
    for (profile,expected) in [
        (P0S1Profile {root_records:2,..EXACT},"initial population differs"),
        (P0S1Profile {root_records:4,..EXACT},"initial population differs"),
        (P0S1Profile {setup_request_bytes:639,..EXACT},"setup request is not funded"),
        (P0S1Profile {payload_request_bytes:95,..EXACT},"payload request is not funded"),
        (P0S1Profile {initialization_words:19,..EXACT},"initialization is not funded"),
        (P0S1Profile {terminal_records:2,..EXACT},"terminal cleanup is not prepaid"),
    ] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(None);
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],profile,&[&TASK,&Q]).unwrap_err();
        assert!(error.contains(expected),"{error}");
        let trace=i.p0_s2_source_trace_for_test();
        assert_eq!((trace.reserve_attempts,trace.secured_tables),(0,0));assert!(!trace.source_entered);
        assert_eq!(i.p0_s1_metadata_allocation_trace_for_test().allocator_boundary_calls,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);
        finish(&mut i,&env);
    }
}

#[test]
fn s2_source_exact_plan_moves_inner_capture_backing_and_rc_caller() {
    use crate::lir::interpreter::EnvironmentStorage;
    let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
    let caller=capture_snapshot(&i,&env);i.p0_s2_source_fault_for_test(None);
    let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap();
    assert_eq!(result.as_slice(),&[RuntimeValue::I64(7337)]);
    let trace=i.p0_s2_source_trace_for_test();
    assert_eq!((trace.reserve_attempts,trace.secured_tables),(31,31));assert!(trace.source_entered);
    assert_eq!(trace.caller_capture_before,(caller.0,caller.1));
    assert_eq!(trace.helper_calls,1);
    assert_eq!(trace.caller_capture_after,trace.caller_capture_before);
    assert_eq!(trace.pending_capture,trace.consumed_capture);assert!(trace.pending_capture.1>=2);
    let RuntimeValue::Environment(handle)=&env else {panic!("expected caller");};
    assert_eq!(i.heap.environments[*handle].storage,EnvironmentStorage::RcHeap);
    assert_capture_snapshot(&i,&env,&caller);closed(i.p0_s1_receipt().unwrap(),3);
    assert!(i.heap.environments.values().filter(|o| !o.alive).all(|o| o.captures.capacity()==0));
    finish(&mut i,&env);
}

fn assert_source_replay_refuses(m: &LirModule, expected: &str) {
    let error=m.private_p0_s1.as_ref().unwrap().validate_module(m).unwrap_err();
    assert!(format!("{error:#}").contains(expected),"{error:#}");
    let error=Interpreter::validate(m).err().expect("retained source mutation must refuse before interpretation");
    assert!(error.contains(expected),"{error}");
}

#[test]
fn s2_source_stale_literals_operands_code_and_generated_captures_refuse() {
    use crate::lir::ids::{LirFunctionId,ValueId};
    use cranelift_entity::EntityRef;
    for mutation in 0..6 {
        let mut m=module(NO_LOOP);
        assert!(Interpreter::validate(&m).is_ok());
        let instruction=m.functions.values_mut().flat_map(|f| f.instructions.values_mut()).find(|i| match mutation {
            0=>matches!(i.operation,Instruction::IConst {..}),
            1=>matches!(i.operation,Instruction::IAddChecked {..}),
            2=>matches!(i.operation,Instruction::FunctionRef {..}),
            3|5=>matches!(i.operation,Instruction::MakeEnvironment {..}),
            _=>matches!(i.operation,Instruction::CallIndirect {..}),
        }).unwrap();
        match &mut instruction.operation {
            Instruction::IConst {value}=>*value=value.checked_add(1).unwrap(),
            Instruction::IAddChecked {lhs,..}=>*lhs=ValueId::new(1_000_000),
            Instruction::FunctionRef {function}=>*function=LirFunctionId::new(1_000_000),
            Instruction::MakeEnvironment {plan,captures}=>{
                if mutation==5 {*plan=crate::lir::ids::ClosurePlanId::new(1_000_000);} else {captures.clear();}
            },
            Instruction::CallIndirect {signature,..}=>*signature=crate::lir::ids::AbiSignatureId::new(1_000_000),
            _=>unreachable!(),
        }
        assert_source_replay_refuses(&m,"private executable instruction changed");
    }
}

#[test]
fn s2_source_stale_physical_capture_size_alignment_and_fields_refuse() {
    for mutation in 0..3 {
        let mut m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
        let layout=m.closure_planning.layouts.values_mut().find(|layout| !layout.fields.is_empty()).unwrap();
        match mutation {
            0=>layout.payload_size=layout.payload_size.checked_add(8).unwrap(),
            1=>layout.payload_alignment=layout.payload_alignment.checked_mul(2).unwrap(),
            _=>layout.fields[0].offset=layout.fields[0].offset.checked_add(8).unwrap(),
        }
        assert_source_replay_refuses(&m,"private physical capture layouts changed");
    }
}

#[test]
fn s2_source_stale_abi_table_refuses_before_runtime_preparation() {
    let mut m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
    let signature=m.abi_signatures.values_mut().find(|s| !s.params.is_empty()).unwrap();
    signature.params.pop();
    assert_source_replay_refuses(&m,"private executable ABI table changed");
}

#[test]
fn s2_source_foreign_full_target_and_baseline_runtime_refuse() {
    use crate::compiler::target_layout::TargetTriple;
    for baseline in [false,true] {
        let mut m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
        let old=&m.selected_target;
        m.selected_target=if baseline {SelectedTarget::bootstrap_host()} else {
            SelectedTarget::new_with_execution_contract(TargetTriple("s2-source-foreign-target".into()),
                old.layout().clone(),old.default_calling_convention(),old.runtime_abi_identity().clone(),old.primitive_semantics_identity()).unwrap()
        };
        let error=m.private_p0_s1.as_ref().unwrap().validate_module(&m).unwrap_err();
        // The exact retained full-target association is the first queried rule;
        // no numeric fingerprint or altered document label stands in for it.
        assert_eq!(error.to_string(),"private runtime consumer target differs from complete retained v2/native identity");
        assert!(Interpreter::validate(&m).is_err());
    }
}

#[test]
fn s2_source_missing_covered_assignments_refuse_before_acquisition() {
    use crate::lir::interpreter::P0S2SourceFault;
    // Actual local reserve/store holders: environments, events, root tokens,
    // map slots, nested captures, fixed status, metadata roots, backing slots.
    for category in 0u8..8 { for one_short in [false,true] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        let fault=if one_short {P0S2SourceFault::UnderstateAssignment(category)} else {P0S2SourceFault::Assignment(category)};
        i.p0_s2_source_fault_for_test(Some(fault));
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,"P0-S2 prepared covered-category assignment differs");
        let trace=i.p0_s2_source_trace_for_test();
        assert_eq!((trace.reserve_attempts,trace.secured_tables),(0,0));assert!(!trace.source_entered);
        assert_eq!(i.p0_s1_metadata_allocation_trace_for_test().allocator_boundary_calls,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);
    } }
}

#[test]
fn s2_source_wrong_task_and_root_token_populations_preserve_predecessor() {
    for task_count in [0,1,3] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        let tasks:[&[i64];3]=[&TASK,&Q,&TASK];i.p0_s2_source_fault_for_test(None);
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&tasks[..task_count]).unwrap_err();
        assert_eq!(error,"P0-S2 HELD: prepared source plan requires the two-slot input class");
        assert_eq!(i.p0_s2_source_trace_for_test().reserve_attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);
    }
    for count in [0,2] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        i.p0_s2_root_token_population_for_test(count);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(None);
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,"P0-S2 HELD: prepared source plan initial population differs");
        assert_eq!(i.p0_s2_source_trace_for_test().reserve_attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);
        i.p0_s2_root_token_population_for_test(1);finish(&mut i,&env);
    }
}

#[test]
fn s2_source_actual_caller_site_layout_count_and_scalar_schema_refuse() {
    use crate::lir::ids::{ClosureSiteId,ClosureLayoutId};
    use cranelift_entity::EntityRef;
    for mutation in 0..4 {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let RuntimeValue::Environment(handle)=&env else {panic!("expected caller");};
        let original=i.heap.environments[*handle].clone();
        match mutation {
            0=>i.heap.environments[*handle].site=ClosureSiteId::new(1_000_000),
            1=>i.heap.environments[*handle].layout=ClosureLayoutId::new(1_000_000),
            2=>i.heap.environments[*handle].strong_count=2,
            _=>i.heap.environments[*handle].captures.push(RuntimeValue::Unit),
        }
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(None);
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,"prepared caller source/capture binding differs");
        assert_eq!(i.p0_s2_source_trace_for_test().reserve_attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);
        i.heap.environments[*handle]=original;finish(&mut i,&env);
    }
}

#[test]
fn s2_source_negative_and_overflow_extents_refuse_before_preparation() {
    use crate::lir::types::P0S1Failure;
    for (length,failure) in [(-1,P0S1Failure::InvalidLength),(i64::MAX,P0S1Failure::RequestOverflow)] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(None);
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(length)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,crate::lir::types::p0_s2::P0S2Failure::Store(failure).to_string());
        assert_eq!(i.p0_s2_source_trace_for_test().reserve_attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);
    }
}

#[test]
fn s2_source_zero_arena_keeps_logical_root_and_refuses_the_real_write() {
    use crate::lir::types::p0_s2::P0S2Failure;
    let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
    i.p0_s2_source_fault_for_test(None);
    let profile=P0S1Profile {payload_request_bytes:64,initialization_words:16,..EXACT};
    let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(0)],profile,&[&TASK,&Q]).unwrap_err();
    assert!(error.contains("outside the logical length"),"{error}");
    assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::Index));
    let r=i.p0_s1_receipt().unwrap();closed(r,3);
    assert_eq!((r.backing_allocations,r.backing_deallocations),(2,2));assert_eq!(r.initialized_bytes,128);
    assert!(i.p0_s2_source_trace_for_test().source_entered);
    finish(&mut i,&env);
}

#[test]
fn s2_source_exhaustion_after_write_capture_and_inside_helper_is_protected() {
    use crate::lir::interpreter::P0S2SourceFault;
    use crate::lir::types::p0_s2::P0S2Failure;
    for cut in 0u8..3 {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);let caller=capture_snapshot(&i,&env);
        let f=&m.functions[e];let block=&f.blocks[f.entry_block.unwrap()];
        let at=|predicate:fn(&Instruction)->bool|block.instructions.iter().position(|id|predicate(&f.instructions[*id].operation)).unwrap();
        let make=at(|op|matches!(op,Instruction::MakeEnvironment {..}));
        let arena=at(|op|matches!(op,Instruction::P0S1 {operation:crate::lir::types::P0S1Operation::NewZero,..}));
        let write=at(|op|matches!(op,Instruction::P0S2 {operation:crate::lir::types::P0S2Operation::Write,..}));
        assert!(make<arena&&arena<write,"closure, arena, WRITE exact LIR order");
        i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::AfterOwningInstruction(cut)));
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert!(error.contains("InterpreterStepLimit"),"{error}");
        assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::InterpreterWork));
        let trace=i.p0_s2_source_trace_for_test();assert_eq!(trace.cut_reached,Some(cut));
        assert_cleanup_allowance_unchanged(&trace);
        assert!(trace.source_entered);
        if cut==2 {assert_eq!(trace.helper_calls,1);} else {assert_eq!(trace.helper_calls,0);}
        let phases=&trace.phases[..usize::from(trace.phase_count)];
        assert!(phases.iter().rposition(|p| *p==2).unwrap()<phases.iter().position(|p| *p==3).unwrap());
        assert!(phases.iter().position(|p| *p==3).unwrap()<phases.iter().position(|p| *p==5).unwrap());
        // Closure construction precedes its arena argument. Only cuts after
        // WRITE or inside the helper have activated that third logical root.
        let published=if cut==1 {2} else {3};
        let receipt=i.p0_s1_receipt().unwrap();closed(receipt,published);
        assert_eq!(receipt.initialized_bytes,if cut==1 {128} else {160});
        assert_eq!((receipt.backing_allocations,receipt.backing_deallocations),(3,3));
        assert_eq!(i.heap.environments.values().filter(|o| o.alive).count(),1);
        assert!(i.heap.environments.values().filter(|o| !o.alive).all(|o| o.captures.capacity()==0));
        assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);
        eprintln!("R6-exhaustion cut={cut} roots={published} initialized={} assertions=complete",receipt.initialized_bytes);
    }
}

#[test]
fn s2_source_depth_refusal_discharges_caller_frame_before_callee_custody() {
    use crate::lir::types::p0_s2::P0S2Failure;
    let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);let caller=capture_snapshot(&i,&env);
    i.p0_s2_source_fault_for_test(None);i.p0_s2_depth_one_for_test();
    let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
    assert!(error.contains("InterpreterRecursionLimit"),"{error}");
    assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::InterpreterDepth));
    assert!(i.p0_s2_depth_status_at_cleanup_entry_for_test(),"fixed depth status was absent at actual cleanup entry");
    assert_eq!(i.p0_s2_source_trace_for_test().helper_calls,0);
    assert_cleanup_allowance_unchanged(&i.p0_s2_source_trace_for_test());
    closed(i.p0_s1_receipt().unwrap(),3);
    assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);
}

#[test]
fn s2_source_every_entry_and_helper_instruction_and_return_cut_is_protected() {
    use crate::lir::interpreter::P0S2SourceFault;
    use crate::lir::types::{P0S1Operation,p0_s2::P0S2Failure};
    let m=module(NO_LOOP);
    let (mut setup,e,setup_env)=entry(&m);finish(&mut setup,&setup_env);drop(setup);
    let source=m.private_p0_s1.as_ref().unwrap();
    let plan=source.prepared_s2_capture_plan(e).unwrap().unwrap();
    let helper=source.closure(plan).unwrap().function;
    assert_ne!(e,helper);
    let main=&m.functions[e];let main_block=&main.blocks[main.entry_block.unwrap()];
    let arena_position=main_block.instructions.iter().position(|id| matches!(main.instructions[*id].operation,
        Instruction::P0S1 {operation:P0S1Operation::NewZero,..})).unwrap();
    let mut cases=0;
    for function in [e,helper] {
        let data=&m.functions[function];let block=&data.blocks[data.entry_block.unwrap()];
        for position in 0..=block.instructions.len() {
            let instruction=block.instructions.get(position).copied();
            let (mut i,actual,env)=entry(&m);assert_eq!(actual,e);
            let caller=capture_snapshot(&i,&env);
            i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::BeforeStep {function,instruction}));
            let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
            assert!(error.contains("InterpreterStepLimit"),"{error}");
            assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::InterpreterWork));
            let trace=i.p0_s2_source_trace_for_test();
            assert_eq!(trace.step_cut_reached,Some((function,instruction)));assert_cleanup_allowance_unchanged(&trace);
            let published=if function==e && position<=arena_position {2} else {3};
            let r=i.p0_s1_receipt().unwrap();closed(r,published);
            assert_eq!((r.backing_allocations,r.backing_deallocations),(3,3));
            assert_eq!(r.initialized_bytes,if published==2 {128} else {160});
            let phases=&trace.phases[..usize::from(trace.phase_count)];
            assert!(phases.iter().rposition(|p| *p==2).unwrap()<phases.iter().position(|p| *p==3).unwrap());
            assert_eq!(i.heap.environments.values().filter(|o| o.alive).count(),1);
            assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);cases+=1;
            eprintln!("R6-cut-case function={function:?} instruction={instruction:?} position={position} roots={published} initialized={} assertions=complete",r.initialized_bytes);
        }
    }
    let expected=main_block.instructions.len()+m.functions[helper].blocks[m.functions[helper].entry_block.unwrap()].instructions.len()+2;
    assert_eq!(cases,expected); // both full instruction populations plus returns
    eprintln!("R6-cut-matrix entry={} helper={} cases={cases} assertions=complete",main_block.instructions.len()+1,m.functions[helper].blocks[m.functions[helper].entry_block.unwrap()].instructions.len()+1);
}

#[test]
fn s2_source_foreign_function_origin_refuses_at_exact_retained_association() {
    let mut m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
    let mut ids=m.functions.keys();let first=ids.next().unwrap();let second=ids.next().unwrap();drop(ids);
    m.functions[first].origin=m.functions[second].origin;
    assert_source_replay_refuses(&m,"private executable definition/function association changed");
}


// R5: independently enumerated D0158 source-prefix catalogue, not kernel-only
// preparation. Each case reaches the actual source entrance and same consumers.
#[test]
fn s2_source_r5_all_nine_source_acquisitions_have_before_after_faults() {
    use crate::lir::interpreter::P0S2SourceFault;
    use crate::lir::types::{P0S1Failure,p0_s2::P0S2Failure};
    // Independent nominal GNU x64/cfg(test) source plan operands. A Vec's
    // observed capacity is separate; PrimaryMap usable bytes are NOT OBSERVED.
    const REQUESTS:[usize;9]=[112,128,8,32,32,96,32,32,32];
    const ALIGNS:[usize;9]=[8,4,4,4,8,8,8,8,8];
    let mut cases=0;
    for site in 0u8..9 {
        for after in [false,true] {
            let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
            i.p0_s2_prior_initializer_receipt_for_test();
            let prior=i.p0_s1_receipt().unwrap();
            let state=i.p0_s1_entry_state_for_test(); let caller=capture_snapshot(&i,&env);
            let tasks=[TASK,Q]; let task_ptrs=[tasks[0].as_ptr(),tasks[1].as_ptr()];
            let mut output=RuntimeValue::I64(-919);
            i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::Acquisition {site,after}));
            let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&tasks[0],&tasks[1]]);
            // This is the real caller's scalar publication rule, not native
            // host-output coverage. A source failure must not take its Ok arm.
            if let Ok(value)=&result {output=value[0].clone();}
            let error=result.unwrap_err(); assert!(error.contains("allocation"),"site {site} after {after}: {error}");
            assert_eq!(output,RuntimeValue::I64(-919));
            assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::Store(P0S1Failure::Allocation)));
            let trace=i.p0_s2_source_trace_for_test();
            assert!(!trace.source_entered); assert_eq!(trace.helper_calls,0);
            assert_eq!(trace.prefix.attempts,(1u16<<(site+1))-1);
            assert_eq!(trace.prefix.attempt_count,site+1);
            assert_eq!(trace.prefix.acquisition_count,site+u8::from(after));
            let acquired=usize::from(site)+usize::from(after);
            for (k,record) in trace.prefix.records.iter().enumerate() {
                let count=u8::from(k<acquired);
                assert_eq!((record.acquired,record.released),(count,count),"site {site} after {after}, prefix {k}");
                if k<=usize::from(site) {
                    assert_eq!((record.requested_bytes,record.alignment),(REQUESTS[k],ALIGNS[k]),"catalogue site {k}");
                    assert_eq!(record.attempt_ordinal,k as u8+1);assert!(record.request_known);
                } else {assert_eq!(*record,Default::default());}
                if count!=0 {
                    assert_eq!(record.acquisition_ordinal,k as u8+1);
                    assert_ne!(record.identity,0);
                    assert_eq!(record.release_identity,record.identity);
                    if let Some(usable)=record.usable_bytes {assert!(usable>=record.requested_bytes);}
                    for other in trace.prefix.records.iter().take(k).filter(|r|r.acquired!=0) {
                        assert_ne!(record.identity,other.identity,"simultaneously live acquisitions alias");
                    }
                } else {assert_eq!((record.identity,record.release_identity),(0,0));}
            }
            assert_eq!(&trace.phases[..usize::from(trace.phase_count)],&[1,4,5]);
            if site<6 {
                // No completed raw preparation receipt is produced. The
                // previous *diagnostic* receipt remains, including metadata
                // faults whose allocation was already acquired and released.
                assert_eq!(i.p0_s1_receipt(),Some(prior));
            } else {
                // A completed failed preparation replaces this diagnostic
                // slot. It is not prior semantic publication or successful
                // source output; never assert blanket receipt preservation.
                let failure=i.p0_s1_receipt().unwrap(); closed(failure,0);
                assert_ne!(failure,prior);
                let payloads=u32::from(site-6)+u32::from(after);
                assert_eq!((failure.backing_allocations,failure.backing_deallocations),(payloads,payloads));
                assert_eq!((failure.metadata_request_bytes,failure.metadata_released_bytes),(96,96));
                assert_eq!(failure.initialized_bytes,0);
            }
            assert_eq!(i.p0_s1_entry_state_for_test(),state); assert_capture_snapshot(&i,&env,&caller);
            assert!(i.is_live_root(&env));
            assert_eq!(tasks,[TASK,Q]); assert_eq!(task_ptrs,[tasks[0].as_ptr(),tasks[1].as_ptr()]);
            // Invocation scope: the fault was consumed/cleared. No re-arming
            // on the next call and no missing fixture case can count as PASS.
            let retry=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&tasks[0],&tasks[1]]).unwrap();
            assert_eq!(retry.as_slice(),&[RuntimeValue::I64(7337)]);
            closed(i.p0_s1_receipt().unwrap(),3); finish(&mut i,&env); cases+=1;
            eprintln!("R5-F1 site={site} after={after} prefix={acquired} assertions=complete retry=7337");
        }
    }
    assert_eq!(cases,18);
}

#[test]
fn s2_source_r5_sixty_four_word_success_and_both_prefit_shortages() {
    let mut task=[0i64;64]; task[3]=18;
    // Independent 8*(64+4+64)=1056 bytes, 2*64+2*4+64=200
    // initialization words. Identical source bytes, larger runtime inputs.
    let q4=[3,63,0,91];
    let funded=P0S1Profile {payload_request_bytes:1056,initialization_words:200,..EXACT};
    let mut cases=0;
    for (profile,expected) in [
        (funded,None),
        (P0S1Profile {payload_request_bytes:1055,..funded},Some("payload request is not funded")),
        (P0S1Profile {initialization_words:199,..funded},Some("initialization is not funded")),
    ] {
        let m=module(NO_LOOP); let (mut i,e,env)=entry(&m);
        i.p0_s2_prior_initializer_receipt_for_test();
        let caller=capture_snapshot(&i,&env); let state=i.p0_s1_entry_state_for_test(); let prior=i.p0_s1_receipt();
        i.p0_s2_source_fault_for_test(None);
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(64)],profile,&[&task,&q4]);
        if let Some(expected)=expected {
            assert!(result.unwrap_err().contains(expected));
            assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
            assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
        } else {
            assert_eq!(result.unwrap().as_slice(),&[RuntimeValue::I64(9118)]);
            let receipt=i.p0_s1_receipt().unwrap(); closed(receipt,3);
            let payload_request:usize=i.p0_s2_source_trace_for_test().prefix.records[6..9].iter().map(|r|r.requested_bytes).sum();
            assert_eq!((payload_request,receipt.initialized_bytes),(1056,1600));
        }
        assert_capture_snapshot(&i,&env,&caller); assert_eq!(q4,[3,63,0,91]);
        assert_eq!(task[3],18);finish(&mut i,&env); cases+=1;
        eprintln!("R5-B2 case={cases} expected={expected:?} assertions=complete");
    }
    assert_eq!(cases,3);
}


#[test]
fn s2_source_r5_wrong_event_and_environment_populations_name_the_first_guard() {
    let mut cases=0;
    for count in [0,2] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let original=std::mem::take(&mut i.ownership_events);
        for _ in 0..count {i.ownership_events.push(original[0].clone());}
        let state=i.p0_s1_entry_state_for_test();let caller=capture_snapshot(&i,&env);let prior=i.p0_s1_receipt();
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]);
        assert_eq!(result.unwrap_err(),"P0-S2 HELD: prepared source plan initial population differs");
        assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);i.ownership_events=original;finish(&mut i,&env);cases+=1;
        eprintln!("R5-population events={count} assertions=complete");
    }
    for count in [0,2] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let original=std::mem::take(&mut i.heap.environments);
        for _ in 0..count {i.heap.environments.push(original.values().next().unwrap().clone());}
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]);
        // Zero environments cannot supply a borrowed callable context at all;
        // it reaches the earlier scalar-boundary integrity guard. Two retains
        // that caller and reaches the source population guard. Do not relabel.
        let expected=if count==0 {"P0-S1 helper context is foreign"}
            else {"P0-S2 HELD: prepared source plan initial population differs"};
        assert_eq!(result.unwrap_err(),expected);
        assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        i.heap.environments=original;finish(&mut i,&env);cases+=1;
        eprintln!("R5-population environments={count} first_guard={expected} assertions=complete");
    }
    assert_eq!(cases,4);
}

#[test]
fn s2_source_r5_wrong_caller_code_and_root_token_identity_do_not_arm_a_later_fault() {
    use crate::lir::interpreter::{EnvironmentHandle,P0S2SourceFault};
    use cranelift_entity::EntityRef;
    let mut cases=0;
    for wrong_code in [true,false] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let RuntimeValue::Environment(handle)=&env else {panic!("caller missing");}; let handle=*handle;
        let saved=i.heap.environments[handle].clone();
        if wrong_code {i.heap.environments[handle].captures[0]=RuntimeValue::Function(LirFunctionId::new(1_000_000));}
        else {i.p0_s2_root_token_identity_for_test(EnvironmentHandle::new(1_000_000));}
        let caller=capture_snapshot(&i,&env);let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();
        i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::Acquisition {site:0,after:false}));
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]);
        let expected=if wrong_code {"P0-S1 helper context is not the exact borrowed callable prefix"}
            else {"prepared caller source/capture binding differs"};
        assert_eq!(result.unwrap_err(),expected);
        assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);assert_capture_snapshot(&i,&env,&caller);
        i.heap.environments[handle]=saved;i.p0_s2_root_token_identity_for_test(handle);
        assert_eq!(i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap().as_slice(),&[RuntimeValue::I64(7337)]);
        finish(&mut i,&env);cases+=1;
        eprintln!("R5-caller wrong_code={wrong_code} first_guard={expected} assertions=complete retry=7337");
    }
    assert_eq!(cases,2);
}

#[test]
fn s2_source_r5_postentry_capture_holder_faults_are_plan_nonpasses_with_cleanup() {
    use crate::lir::interpreter::P0S2SourceFault;
    use crate::lir::types::p0_s2::P0S2Failure;
    let mut cases=0;
    for kind in 0u8..5 {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);let caller=capture_snapshot(&i,&env);
        i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::Consumer(kind)));
        let mut output=RuntimeValue::I64(-921);
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]);
        if let Ok(value)=&result {output=value[0].clone();}
        assert!(result.unwrap_err().contains("plan nonpass"));assert_eq!(output,RuntimeValue::I64(-921));
        assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::InterpreterPlanNonpass));
        let trace=i.p0_s2_source_trace_for_test();assert_eq!(trace.consumer_reached,Some(kind));assert_cleanup_allowance_unchanged(&trace);
        assert!(trace.source_entered);assert_eq!(trace.helper_calls,0);assert_eq!(trace.prefix.attempts,511);
        assert!(trace.prefix.records.iter().all(|r|r.acquired==1));
        assert!(i.heap.environments.values().filter(|o|!o.alive).all(|o|o.captures.is_empty()&&o.captures.capacity()==0));
        let r=i.p0_s1_receipt().unwrap();closed(r,2);assert_eq!(r.initialized_bytes,128);
        assert_eq!((r.backing_allocations,r.backing_deallocations),(3,3));
        assert_capture_snapshot(&i,&env,&caller);assert!(i.is_live_root(&env));
        let phases=&trace.phases[..usize::from(trace.phase_count)];
        assert!(phases.iter().position(|p|*p==1).unwrap()<phases.iter().rposition(|p|*p==2).unwrap());
        assert!(phases.iter().rposition(|p|*p==2).unwrap()<phases.iter().position(|p|*p==3).unwrap());
        assert_eq!(&phases[phases.len()-2..],&[4,5]);
        finish(&mut i,&env);cases+=1;
        eprintln!("R5-G1 consumer={kind} outcome=PLAN_NONPASS assertions=complete");
    }
    assert_eq!(cases,5);
}

#[test]
fn s2_source_r5_real_write_keeps_prepared_payload_and_advances_one_generation() {
    let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
    let caller=capture_snapshot(&i,&env);i.p0_s2_source_fault_for_test(None);
    assert_eq!(i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap().as_slice(),&[RuntimeValue::I64(7337)]);
    let trace=i.p0_s2_source_trace_for_test();
    let (before,generation,after,successor)=trace.write_identity.unwrap();
    assert_ne!(before,0);assert_eq!(before,trace.prefix.records[8].identity);
    assert_eq!(before,after);assert_eq!((generation,successor),(1,2));
    assert_eq!(trace.pending_capture,trace.consumed_capture);
    closed(i.p0_s1_receipt().unwrap(),3);assert_capture_snapshot(&i,&env,&caller);finish(&mut i,&env);
    eprintln!("R5-WRITE generation={generation} successor={successor} same_payload=true assertions=complete");
}

#[test]
fn s2_source_r5_layout_overflow_is_the_preallocation_refusal() {
    use crate::lir::types::P0S1Failure;
    let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
    let prior=i.p0_s1_receipt();let state=i.p0_s1_entry_state_for_test();let caller=capture_snapshot(&i,&env);
    // 2^60 i64 cells require 2^63 bytes, beyond Layout's isize::MAX
    // extent. This is representable input and makes no giant host allocation.
    let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(1i64<<60)],EXACT,&[&TASK,&Q]).unwrap_err();
    assert_eq!(error,P0S1Failure::RequestOverflow.to_string());
    assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
    assert_eq!(i.p0_s1_receipt(),prior);assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_capture_snapshot(&i,&env,&caller);
    finish(&mut i,&env);
    eprintln!("R5-O1 extent=2^60 first_guard=LayoutArrayRequestOverflow assertions=complete");
}

fn classified_source_module(source: &str) -> LirModule {
    let file=SourceFile::new(source);
    // This entrance admits a fresh source, independently of the NO_LOOP helper's
    // four-operation census. Classification is inspected before invocation.
    Linker::new().link_p0_s1_executable_lir_for_target(file.path(),context(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),
        super::sequence_ownership::PrivateSequenceAnalysisLimits {path_states:16_384,steps:65_536}).unwrap()
}

#[test]
fn s2_source_r5_zero_and_two_generated_environments_are_explicit_scope_refusals() {
    let zero="fn{main,{n},p0_field{{p0_task_read{p0_import{0},2},p0_drop{p0_write{p0_zero{n},1,73}}},0}}";
    let body=NO_LOOP.strip_prefix("fn{main,{n},").unwrap().strip_suffix('}').unwrap();
    let two=format!("fn{{main,{{n}},let{{x,n,{}}}}}",body.replace("p0_zero{n}","p0_zero{x}"));
    let mut cases=0;
    for (text,population) in [(zero,0), (two.as_str(),2)] {
        let m=classified_source_module(text);let (mut i,e,env)=entry(&m);
        assert_eq!(m.private_p0_s1.as_ref().unwrap().interpreter_bound(e).unwrap().environments,population);
        assert!(m.private_p0_s1.as_ref().unwrap().environment_plan_slots().unwrap()<=4);
        let state=i.p0_s1_entry_state_for_test();let caller=capture_snapshot(&i,&env);let prior=i.p0_s1_receipt();
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,"P0-S2 HELD: prepared source plan requires one environment occurrence");
        assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);assert_capture_snapshot(&i,&env,&caller);
        finish(&mut i,&env);cases+=1;
        eprintln!("R5-environment-census population={population} first_guard=one_environment assertions=complete");
    }
    assert_eq!(cases,2);
}

#[test]
fn s2_source_r5_child_and_second_constructors_reach_the_exact_source_class_guard() {
    let child="fn{main,{n},let{x,n,p0_field{{p0_task_read{p0_import{0},2},p0_drop{p0_write{p0_zero{x},1,73}}},0}}}";
    let second=NO_LOOP.replace("p0_field{{", "p0_field{{p0_drop{p0_zero{n}},p0_field{{").strip_suffix("}}}").unwrap().to_owned()+"}},1}}}";
    let mut cases=0;
    for (text,constructors) in [(child,1), (second.as_str(),2)] {
        let m=classified_source_module(text);let (mut i,e,env)=entry(&m);
        let retained=m.private_p0_s1.as_ref().unwrap();
        assert_eq!(retained.interpreter_bound(e).unwrap().environments,1);
        assert!(retained.prepared_s2_capture_plan(e).unwrap().is_some());
        assert_eq!(m.functions.values().flat_map(|f|f.instructions.values()).filter(|d|
            matches!(d.operation,Instruction::P0S1 {operation:crate::lir::types::P0S1Operation::NewZero,..})).count(),constructors);
        let caller=capture_snapshot(&i,&env);let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap_err();
        assert_eq!(error,"P0-S2 HELD: prepared source plan requires one entry constructor");
        assert_eq!(i.p0_s2_source_trace_for_test().prefix.attempts,0);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);assert_capture_snapshot(&i,&env,&caller);
        finish(&mut i,&env);cases+=1;
        eprintln!("R5-constructor-census population={constructors} first_guard=one_entry_constructor assertions=complete");
    }
    assert_eq!(cases,2);
}

#[test]
fn s2_source_r5_entry_constructor_capture_type_and_cleanup_associations_refuse() {
    let mut cases=0;
    for mutation in 0..4 {
        let mut m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
        let expected=match mutation {
            0=>{
                let other=m.functions.keys().find(|id|Some(*id)!=m.entry_point).unwrap();
                m.entry_point=Some(other);"private executable entry changed"
            },
            1=>{
                let f=m.functions.values_mut().find(|f|f.instructions.values().any(|d|
                    matches!(d.operation,Instruction::P0S1 {operation:crate::lir::types::P0S1Operation::NewZero,..}))).unwrap();
                let constant=f.instructions.values().find(|d|matches!(d.operation,Instruction::IConst {..})).unwrap().results[0];
                let instruction=f.instructions.values_mut().find(|d|
                    matches!(d.operation,Instruction::P0S1 {operation:crate::lir::types::P0S1Operation::NewZero,..})).unwrap();
                let Instruction::P0S1 {input,..}=&mut instruction.operation else {unreachable!();};
                assert_ne!(*input,constant);*input=constant;"private executable instruction changed"
            },
            2=>{
                let instruction=m.functions.values_mut().flat_map(|f|f.instructions.values_mut()).find(|d|
                    matches!(&d.operation,Instruction::MakeEnvironment {captures,..} if captures.len()==2)).unwrap();
                let Instruction::MakeEnvironment {captures,..}=&mut instruction.operation else {unreachable!();};
                assert_ne!(captures[0],captures[1]);captures[1]=captures[0];"private executable instruction changed"
            },
            _=>{
                let f=m.functions.values_mut().find(|f|f.instructions.values().any(|d|
                    matches!(d.operation,Instruction::Release {..}))).expect("NO_LOOP has a real ownership release");
                let replacement=f.instructions.values().find(|d|matches!(d.operation,Instruction::IConst {..})).unwrap().results[0];
                let release=f.instructions.values_mut().find(|d|matches!(d.operation,Instruction::Release {..})).unwrap();
                let Instruction::Release {value}=&mut release.operation else {unreachable!();};
                assert_ne!(*value,replacement);*value=replacement;
                "private executable instruction changed"
            },
        };
        assert_source_replay_refuses(&m,expected);cases+=1;
        eprintln!("R5-correspondence mutation={mutation} first_guard={expected} assertions=complete");
    }
    assert_eq!(cases,4);
}

#[test]
fn s2_source_r5_nominal_representation_builder_and_equal_geometry_identity_refuse() {
    use crate::lir::types::LirType;
    use crate::compiler::target_layout::LayoutError;
    let mut cases=0;
    for mutation in 0..4 {
        let m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
        let mut builder=m.representations.to_builder();let id=builder.builtins.machine_i64;
        match mutation {
            0=>{let row=&mut builder.entries[id];assert_eq!((row.size,row.alignment),(8,8));row.components[0]=LirType::FunctionRef;},
            1=>builder.entries[id].size=16,
            2=>builder.entries[id].alignment=0,
            _=>builder.entries[id].alignment=4,
        }
        // The real freeze operation refuses these candidate source-layout
        // inputs. No mutable escape from ValidatedRepresentationTable is made.
        let error=builder.freeze().unwrap_err();
        let LayoutError::InvalidAggregateLayout(message)=error else {panic!("wrong layout guard: {error:?}");};
        let expected=match mutation {0=>"builtin I64 is malformed",2=>"invalid size or alignment",_=>"scalar geometry differs from target"};
        assert!(message.contains(expected),"mutation {mutation}: {message}");
        assert!(Interpreter::validate(&m).is_ok());cases+=1;
        eprintln!("R5-representation-builder mutation={mutation} first_guard={expected} assertions=complete");
    }
    // Both identities have precisely equal geometry and complete row values;
    // a coherent builder exchange freezes, then actual source replay rejects
    // their nominal identities at its independently retained association.
    let mut m=module(NO_LOOP);let mut builder=m.representations.to_builder();
    let a=builder.builtins.borrowed_environment;let b=builder.builtins.static_environment;
    assert_ne!(a,b);
    assert_eq!((builder.entries[a].size,builder.entries[a].alignment),(builder.entries[b].size,builder.entries[b].alignment));
    std::mem::swap(&mut builder.builtins.borrowed_environment,&mut builder.builtins.static_environment);
    m.representations=builder.freeze().unwrap();
    assert_source_replay_refuses(&m,"private executable builtin representation identities changed");
    cases+=1;assert_eq!(cases,5);
    eprintln!("R5-representation equal_geometry_identity_exchange assertions=complete");
}


#[test]
fn s2_source_r5_corrupt_saved_extent_is_a_constructor_plan_nonpass() {
    use crate::lir::interpreter::P0S2SourceFault;
    use crate::lir::types::p0_s2::P0S2Failure;
    let mut cases=0;
    for slot in 0u8..3 {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);let caller=capture_snapshot(&i,&env);
        i.p0_s2_prior_initializer_receipt_for_test();
        i.p0_s2_source_fault_for_test(Some(P0S2SourceFault::SavedLength(slot)));
        let mut output=RuntimeValue::I64(-923);
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]);
        if let Ok(value)=&result {output=value[0].clone();}
        assert!(result.unwrap_err().contains("prepared length or mode"));
        assert_eq!(output,RuntimeValue::I64(-923));assert_eq!(i.p0_s2_first_failure_for_test(),Some(P0S2Failure::PreparedShape));
        let trace=i.p0_s2_source_trace_for_test();assert_eq!(trace.consumer_reached,Some(slot));
        assert_eq!(trace.prefix.attempts,511);assert_eq!(trace.source_entered,slot==2);
        assert_eq!(trace.helper_calls,0);
        let phases=&trace.phases[..usize::from(trace.phase_count)];
        if slot<2 {assert_eq!(phases,&[1,3,4,5]);assert_eq!(trace.cleanup_budget_count,0);}
        else {
            assert_cleanup_allowance_unchanged(&trace);
            assert!(phases.iter().position(|p|*p==1).unwrap()<phases.iter().rposition(|p|*p==2).unwrap());
            assert!(phases.iter().rposition(|p|*p==2).unwrap()<phases.iter().position(|p|*p==3).unwrap());
            assert_eq!(&phases[phases.len()-2..],&[4,5]);
        }
        let receipt=i.p0_s1_receipt().unwrap();closed(receipt,u32::from(slot));
        assert_eq!((receipt.backing_allocations,receipt.backing_deallocations),(3,3));
        assert_eq!(receipt.initialized_bytes,u64::from(slot)*64);
        assert_capture_snapshot(&i,&env,&caller);assert!(i.is_live_root(&env));
        finish(&mut i,&env);cases+=1;
        eprintln!("R5-G1 saved_extent_slot={slot} outcome=PLAN_NONPASS assertions=complete");
    }
    assert_eq!(cases,3);
}


#[test]
fn s2_source_r6_preparation_and_unreached_faults_are_attempt_scoped() {
    use crate::lir::interpreter::P0S2SourceFault;
    let mut cases=0;
    for kind in 0..6 {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let state=i.p0_s1_entry_state_for_test();let prior=i.p0_s1_receipt();let caller=capture_snapshot(&i,&env);
        let fault=match kind {
            0=>P0S2SourceFault::Reserve(0),
            1=>P0S2SourceFault::Assignment(0),
            2=>P0S2SourceFault::UnderstateAssignment(0),
            3=>P0S2SourceFault::Backing(crate::lir::types::P0S1AllocationFault::NullMetadata),
            4=>P0S2SourceFault::AfterOwningInstruction(0),
            _=>P0S2SourceFault::BeforeStep {function:e,instruction:None},
        };
        i.p0_s2_source_fault_for_test(Some(fault));
        let mut profile=EXACT;if kind>=4 {profile.setup_request_bytes=639;}
        let error=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],profile,&[&TASK,&Q]).unwrap_err();
        if kind==1 || kind==2 {assert_eq!(error,"P0-S2 prepared covered-category assignment differs");}
        else if kind>=4 {assert!(error.contains("setup request is not funded"),"{error}");}
        else {assert!(error.contains("allocation"),"{error}");}
        assert!(!i.p0_s2_fault_is_armed_for_test());
        let trace=i.p0_s2_source_trace_for_test();assert!(!trace.source_entered);
        assert_eq!(trace.cut_reached,None);assert_eq!(trace.step_cut_reached,None);
        assert_eq!(i.p0_s1_entry_state_for_test(),state);assert_eq!(i.p0_s1_receipt(),prior);
        assert_capture_snapshot(&i,&env,&caller);
        assert_eq!(i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]).unwrap().as_slice(),&[RuntimeValue::I64(7337)]);
        assert!(!i.p0_s2_fault_is_armed_for_test());assert_capture_snapshot(&i,&env,&caller);
        closed(i.p0_s1_receipt().unwrap(),3);finish(&mut i,&env);cases+=1;
        eprintln!("R6-fault-scope kind={kind} retry=7337 assertions=complete");
    }
    assert_eq!(cases,6);
}


#[test]
fn s2_source_r6_actual_final_release_horizon_has_one_fixed_funded_packet() {
    use crate::lir::interpreter::{P0S2SourceFault,P0S2FinalReleasePacket,P0S2SourceTrace,P0S2PrefixTrace};
    // External test provider, not an extra runtime profile slot. Each retained
    // observer, four prefix cells/copies, three trace copies, two packets and bounded
    // pointer arrays are included simultaneously in this fixed allowance.
    const OBSERVER_BYTES:usize=16_384;
    let fixed=4*std::mem::size_of::<P0S2PrefixTrace>()+3*std::mem::size_of::<P0S2SourceTrace>()
        +2*std::mem::size_of::<P0S2FinalReleasePacket>()+64*std::mem::size_of::<usize>();
    assert_eq!(fixed,Interpreter::p0_s2_observer_fixed_request_for_test());
    assert!(fixed<=OBSERVER_BYTES);assert_eq!(std::mem::size_of::<P0S2PrefixTrace>(),512);
    assert_eq!(std::mem::size_of::<crate::lir::types::p0_s2::P0S2PreparedBacking>(),144);
    let mut cases=0;
    for failed_capture in [false,true] {
        let m=module(NO_LOOP);let (mut i,e,env)=entry(&m);
        let RuntimeValue::Environment(handle)=&env else {panic!("caller missing");};let handle=*handle;
        let original=&i.heap.environments[handle];
        let caller_pointer=original.captures.as_ptr() as usize;let caller_capacity=original.captures.capacity();
        let caller_length=original.captures.len();assert!(caller_length<=2);
        let header=(original.site,original.layout,original.storage,original.strong_count,original.alive);
        let mut caller_words:[Option<RuntimeValue>;2]=[None,None];
        for (slot,value) in caller_words.iter_mut().zip(&original.captures) {
            assert!(matches!(value,RuntimeValue::Function(_)|RuntimeValue::I64(_)));
            *slot=Some(value.clone()); // scalar/code-only: no capture Vec clone.
        }
        let mut output=RuntimeValue::I64(-922);
        i.p0_s2_source_fault_for_test(if failed_capture {Some(P0S2SourceFault::Consumer(4))} else {None});
        let result=i.execute_with_p0_s2_tasks(e,&[env.clone(),RuntimeValue::I64(4)],EXACT,&[&TASK,&Q]);
        if failed_capture {assert!(result.unwrap_err().contains("plan nonpass"));assert_eq!(output,RuntimeValue::I64(-922));}
        else {output=result.unwrap()[0].clone();assert_eq!(output,RuntimeValue::I64(7337));}
        let original=&i.heap.environments[handle];
        assert_eq!((original.captures.as_ptr() as usize,original.captures.capacity(),original.captures.len()),(caller_pointer,caller_capacity,caller_length));
        assert_eq!((original.site,original.layout,original.storage,original.strong_count,original.alive),header);
        for (value,word) in original.captures.iter().zip(&caller_words) {assert_eq!(Some(value),word.as_ref());}
        assert!(i.is_live_root(&env));
        let returned=i.p0_s2_source_trace_for_test();
        if failed_capture {assert_cleanup_allowance_unchanged(&returned);}
        assert_eq!(returned.prefix.attempt_count,9);assert_eq!(returned.prefix.acquisition_count,9);
        for record in &returned.prefix.records[..4] {assert_eq!((record.acquired,record.released),(1,0));}
        for record in &returned.prefix.records[4..] {assert_eq!((record.acquired,record.released),(1,1));assert_eq!(record.identity,record.release_identity);}
        assert_eq!(returned.predecessor_backings[4].identity,caller_pointer);
        assert_eq!(returned.predecessor_backings[4].released,0);
        let r=i.p0_s1_receipt().unwrap();closed(r,if failed_capture {2} else {3});
        assert_eq!(r.initialized_bytes,if failed_capture {128} else {160});
        assert_eq!((r.metadata_request_bytes,r.metadata_released_bytes),(96,96));
        assert_eq!((r.backing_allocations,r.backing_deallocations),(3,3));
        // Actual RC final-release consumer. No clone, fake receipt or synthetic
        // destruction stands in for its capture Vec Drop.
        i.p0_s2_release_root_observed_for_test(&env).unwrap();i.finish().unwrap();
        let released=i.p0_s2_source_trace_for_test();
        assert_eq!(released.predecessor_backings[4].released,1);
        assert_eq!(released.predecessor_backings[4].release_identity,caller_pointer);
        for record in &released.prefix.records[..4] {assert_eq!(record.released,0);}
        let mut packet=P0S2FinalReleasePacket::default();i.p0_s2_dispose_observed_for_test(&mut packet);
        assert!(packet.disposed);
        let final_trace=packet.final_trace;
        for record in &final_trace.prefix.records {assert_eq!((record.acquired,record.released),(1,1));assert_eq!(record.identity,record.release_identity);}
        for record in &final_trace.predecessor_backings {if record.acquired==1 {assert_eq!(record.released,1);assert_eq!(record.identity,record.release_identity);}}
        const ROLES:[&str;9]=["environment_table","event_table","root_tokens","plan_map","generated_capture","metadata","task_T","task_Q","arena"];
        for (role,record) in ROLES.iter().zip(&final_trace.prefix.records) {
            eprintln!("R6-D2-record failed_capture={failed_capture} role={role} attempt={} acquisition={} request_known={} request={} alignment={} identity={} release_identity={} usable={:?} acquired={} released={}",
                record.attempt_ordinal,record.acquisition_ordinal,record.request_known,record.requested_bytes,record.alignment,
                record.identity,record.release_identity,record.usable_bytes,record.acquired,record.released);
        }
        for (slot,record) in final_trace.predecessor_backings.iter().enumerate() {
            eprintln!("R6-D2-baseline failed_capture={failed_capture} slot={slot} request_known={} request={} alignment={} identity={} release_identity={} usable={:?} acquired={} released={}",
                record.request_known,record.requested_bytes,record.alignment,record.identity,record.release_identity,
                record.usable_bytes,record.acquired,record.released);
        }
        cases+=1;eprintln!("R6-D2-M15 failed_capture={failed_capture} observer_bytes={fixed} store_closed=true caller_released=true interpreter_disposed=true assertions=complete");
    }
    assert_eq!(cases,2);
}


#[test]
fn s2_source_r6_coherent_layout_and_evaluator_full_identities_refuse() {
    use crate::compiler::primitive_semantics::PrimitiveSemanticsIdentity;
    let mut cases=0;
    for foreign_evaluator in [false,true] {
        let mut m=module(NO_LOOP);assert!(Interpreter::validate(&m).is_ok());
        let old=m.selected_target.clone();let mut layout=old.layout().clone();
        if !foreign_evaluator {assert_eq!(layout.maximum_aggregate_alignment,16);layout.maximum_aggregate_alignment=32;}
        let evaluator=if foreign_evaluator {PrimitiveSemanticsIdentity::SyntheticCheckedI64V1} else {old.primitive_semantics_identity()};
        let foreign=SelectedTarget::new_with_execution_contract(old.triple().clone(),layout,
            old.default_calling_convention(),old.runtime_abi_identity().clone(),evaluator).unwrap();
        assert!(foreign.validate_integrity().is_ok());assert_ne!(foreign,old);
        if foreign_evaluator {
            // The compact layout fingerprint omits primitive identity. This
            // is a safely constructed equal-compact/different-full control,
            // never a forged validated target or a claimed hash collision.
            assert_eq!(foreign.compact_fingerprint(),old.compact_fingerprint());
            assert_ne!(foreign.native_identity().canonical_encoding(),old.native_identity().canonical_encoding());
        } else {assert_ne!(foreign.layout(),old.layout());}
        m.selected_target=foreign;
        assert_source_replay_refuses(&m,"private runtime consumer target differs from complete retained v2/native identity");
        cases+=1;eprintln!("R6-T1 foreign_evaluator={foreign_evaluator} first_guard=complete_retained_target assertions=complete");
    }
    assert_eq!(cases,2);
}
