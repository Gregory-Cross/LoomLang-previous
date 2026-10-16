//! A0222: independent covered-setup literals, not a whole U-I/peak certificate.
//! Every new executable control is NOT RUN by the outside author.
use super::sequence_ownership::PrivateSequenceAnalysisLimits;
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::ids::{ClosurePlanId,LirFunctionId};
use crate::lir::inst::{Instruction,Terminator};
use crate::lir::interpreter::{EnvironmentHandle,EnvironmentObject,Interpreter,InterpreterFrame,OwnershipEvent,RuntimeValue};
use crate::lir::module::LirModule;
use crate::lir::types::{P0S1Failure,P0S1Profile};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const X1:&str=include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const X1QL:&str=include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1QL_R4.loom");
const FIND:&str=include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom");
const A_K2:[i64;36]=[1,1,2,2,2,1,2,2,1,2,2,2,2,1,2,2,2,2,2,2,1,1,1,1,2,2,1,2,1,2,2,2,1,2,2,2];
// Fresh source populations: caller 1; invoked empty-capture constructors 2;
// code words 2; complete module plans 3 (consumer reserves at least 4).
// 320 + 3*56 + 12*16 + 4*8 + 2*16 + 2*4 + 8 + 15*16.
const X1_SETUP_PREFIT:u64=1000;
// Same independently checked declaration/constructor populations, W=5:
// 320 + 3*56 + 12*16 + 4*8 + 2*16 + 2*4 + 8 + 5*16.
const FIND_SETUP_PREFIT:u64=840;

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source:&str)->Self {
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let serial=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path=std::env::temp_dir().join(format!("loom_x1_r6_{}_{}_{}.loom",std::process::id(),stamp,serial));
        let mut file=std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
}
impl Drop for SourceFile {fn drop(&mut self){let _=std::fs::remove_file(&self.0);}}
fn executable(source:&str)->LirModule {
    let file=SourceFile::new(source);
    let context=SourceCompilationIdentityContextV1::new(vec!["codex".into(),"x1".into(),"r6".into()],vec!["main".into()],vec![]).unwrap();
    let target=SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(),context,target,
        PrivateSequenceAnalysisLimits {path_states:16_384,steps:1_048_576}).unwrap()
}
fn descriptor(module:&LirModule,entry:LirFunctionId,width:usize,max_call:usize) {
    let source=module.private_p0_s1.as_ref().unwrap();
    // The three unary declarations each issue a code-only Curry. Exactly two
    // declaration initializers are called from main; the loop constructs none.
    // Check complete populations, never use a returned bound to set a budget.
    assert_eq!(module.functions.len(),6,"a changed final descriptor needs a new account");
    assert_eq!(source.closures().count(),3);
    assert_eq!(source.environment_plan_slots().unwrap(),3);
    let caller=source.closure_for_function(entry).unwrap();
    let plans=source.prepared_loop_capture_plans(entry).unwrap().unwrap();
    assert_eq!(plans.len(),2);
    for closure in source.closures() {
        assert!(closure.runtime_fields.is_empty());
        assert!(closure.scalar_representations.is_empty());
        assert_eq!(closure.storage,crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap);
        let layout=&module.closure_planning.layouts[closure.layout];
        assert!(layout.fields.is_empty());
        assert_eq!((layout.payload_size,layout.payload_alignment),(0,1));
        assert_ne!(closure.site.as_u32(),u32::MAX);
        let id=ClosurePlanId::from_u32(closure.site.as_u32());
        assert_eq!(source.closure(id).unwrap().helper,closure.helper);
        assert_eq!(plans.contains(&id),closure.site!=caller.site);
    }
    let actual_width=module.functions.values().flat_map(|function|function.blocks.values())
        .filter_map(|block|block.terminator.as_ref()).map(|data|match &data.operation {
            Terminator::Jump {args,..}=>args.len(),
            Terminator::Branch {then_args,else_args,..}=>then_args.len().max(else_args.len()),
            Terminator::Switch {arms,default_args,..}=>arms.iter().map(|arm|arm.args.len()).fold(default_args.len(),usize::max),
            _=>0,
        }).max().unwrap_or(0);
    assert_eq!(actual_width,width);
    let actual_call=module.functions.values().flat_map(|function|function.instructions.values())
        .map(|data|match &data.operation {
            Instruction::CallStatic {args,..}=>args.len(),
            Instruction::CallIndirect {arguments,..}=>arguments.len(),
            _=>0,
        }).max().unwrap_or(0);
    assert_eq!(actual_call,max_call);
    let actual_return=module.functions.values().flat_map(|function|function.blocks.values())
        .filter_map(|block|block.terminator.as_ref()).map(|data|match &data.operation {
            Terminator::Return {values}=>values.len(),_=>0,
        }).max().unwrap_or(0);
    assert_eq!(actual_return,5);
}
fn run_pair(source:&str,arena:i64,table:&[i64],input:&[i64],setup:u64,width:usize,max_call:usize,expected:&[i64]) {
    // Accept first on one fresh admitted owner. Only after this succeeds may
    // another independently built owner supply the one-short negative.
    for short in [false,true] {
        let module=executable(source);
        let mut interpreter=Interpreter::validate(&module).unwrap();
        let initializer=module.private_p0_s1.as_ref().unwrap().roots()[0];
        let initialized=interpreter.initialize_p0_s1_root(initializer,P0S1Profile {
            root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1,
        }).unwrap();
        let [RuntimeValue::Function(entry),environment @ RuntimeValue::Environment(handle)]=initialized.as_slice()
            else {panic!("initializer must supply the exact callable and caller environment")};
        let (entry,environment,handle)=(*entry,environment.clone(),*handle);
        descriptor(&module,entry,width,max_call);
        let caller=interpreter.heap.environments[handle].clone();
        let caller_backing=(interpreter.heap.environments[handle].captures.as_ptr() as usize,
            interpreter.heap.environments[handle].captures.capacity());
        assert_eq!(caller.captures.as_slice(),&[RuntimeValue::Function(entry)]);
        assert_eq!(caller.strong_count,1);
        interpreter.p0_s2_prior_initializer_receipt_for_test();
        interpreter.p0_s2_source_fault_for_test(None);
        let prior=interpreter.p0_s1_receipt();
        let before=interpreter.p0_s1_entry_state_for_test();
        assert_eq!((before.3,before.4,before.5),(1,1,1));
        let t=table.len() as u64;let q=input.len() as u64;let a=u64::try_from(arena).unwrap();
        let profile=P0S1Profile {root_records:3,setup_request_bytes:setup-u64::from(short),
            payload_request_bytes:8*(t+q+a),initialization_words:2*t+2*q+a,terminal_records:3};
        let result=interpreter.execute_with_p0_s2_tasks(entry,
            &[environment.clone(),RuntimeValue::I64(arena)],profile,&[table,input]);
        let trace=interpreter.p0_s2_source_trace_for_test();
        let words=interpreter.p0_l1_loop_trace_for_test();
        if short {
            assert_eq!(result.unwrap_err(),P0S1Failure::SetupBudget.to_string());
            assert_eq!(trace.prefix.attempts,0,"refusal must precede acquisition");
            assert_eq!(words.words.attempts,0);
            assert!(!trace.source_entered);
            assert_eq!(interpreter.p0_s1_entry_state_for_test(),before);
            assert_eq!(interpreter.p0_s1_receipt(),prior);
            assert_eq!(&trace.phases[..usize::from(trace.phase_count)],&[4]);
        } else {
            assert_eq!(result.unwrap().iter().map(|value|value.as_i64().unwrap()).collect::<Vec<_>>(),expected);
            assert!(trace.source_entered);
            assert_eq!(trace.prefix.records[0].requested_bytes,168);
            assert_eq!(trace.prefix.records[1].requested_bytes,192);
            assert_eq!(trace.prefix.records[2].requested_bytes,8);
            assert_eq!(trace.prefix.records[3].requested_bytes,32);
            assert_eq!(words.words.attempts,0b1_0011);
            assert_eq!(words.constructions,2);
            assert_eq!(words.words.records[0].requested_bytes,16);
            assert_eq!(words.words.records[1].requested_bytes,16);
            assert_eq!(words.words.records[4].requested_bytes,width*16);
            let receipt=interpreter.p0_s1_receipt().unwrap();
            assert_eq!((receipt.published_roots,receipt.released_roots,receipt.live_roots),(3,3,0));
            assert!(interpreter.p0_s2_first_failure_for_test().is_none());
        }
        assert_eq!(interpreter.heap.environments[handle],caller);
        assert_eq!((interpreter.heap.environments[handle].captures.as_ptr() as usize,
            interpreter.heap.environments[handle].captures.capacity()),caller_backing);
        assert!(interpreter.is_live_root(&environment));
        interpreter.release_root(&environment).unwrap();
        interpreter.finish().unwrap();
    }
}

#[test]
fn x1_r6_source_layout_operands_are_independent_pins() {
    assert_eq!((std::mem::size_of::<EnvironmentObject>(),std::mem::align_of::<EnvironmentObject>()),(56,8));
    assert_eq!((std::mem::size_of::<OwnershipEvent>(),std::mem::align_of::<OwnershipEvent>()),(16,4));
    assert_eq!((std::mem::size_of::<EnvironmentHandle>(),std::mem::align_of::<EnvironmentHandle>()),(4,4));
    assert_eq!((std::mem::size_of::<Option<EnvironmentHandle>>(),std::mem::align_of::<Option<EnvironmentHandle>>()),(8,4));
    assert_eq!((std::mem::size_of::<RuntimeValue>(),std::mem::align_of::<RuntimeValue>()),(16,8));
    assert_eq!(std::mem::size_of::<Option<RuntimeValue>>(),16);
    assert_eq!(std::mem::size_of::<InterpreterFrame>(),112);
    assert_eq!(P0S1Profile::setup_request(3).unwrap(),320);
    assert_eq!(X1_SETUP_PREFIT,320+168+192+32+32+8+8+240);
    assert_eq!(FIND_SETUP_PREFIT,320+168+192+32+32+8+8+80);
}

#[test]
fn x1_r6_original_x1_independent_setup_exact_and_one_short() {
    run_pair(X1,224,&A_K2,&[9,311],X1_SETUP_PREFIT,15,17,&[6639944757198482]);
}
#[test]
fn x1_r6_x1ql_independent_setup_exact_and_one_short() {
    run_pair(X1QL,224,&A_K2,&[9,311],X1_SETUP_PREFIT,15,17,&[6639944757198482,0]);
}
#[test]
fn x1_r6_find_independent_setup_exact_and_one_short() {
    run_pair(FIND,4,&[11,23,37,41],&[4],FIND_SETUP_PREFIT,5,6,&[2,2,1,1]);
}

fn word_prefixes(source:&str,arena:i64,table:&[i64],input:&[i64],setup:u64,width:usize,max_call:usize,expected:&[i64]) {
    use crate::lir::interpreter::P0L1LoopFault;
    // Bind a genuine complete exact-profile run before any fault expectation.
    run_pair(source,arena,table,input,setup,width,max_call,expected);
    for site in [0u8,1,4] {
        for after in [false,true] {
            let module=executable(source);
            let mut interpreter=Interpreter::validate(&module).unwrap();
            let initialized=interpreter.initialize_p0_s1_root(module.private_p0_s1.as_ref().unwrap().roots()[0],P0S1Profile {
                root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1,
            }).unwrap();
            let [RuntimeValue::Function(entry),environment @ RuntimeValue::Environment(handle)]=initialized.as_slice()
                else {panic!("fault fixture needs an admitted caller")};
            let (entry,environment,handle)=(*entry,environment.clone(),*handle);
            descriptor(&module,entry,width,max_call);
            let caller=interpreter.heap.environments[handle].clone();
            let pointer=interpreter.heap.environments[handle].captures.as_ptr() as usize;
            interpreter.p0_s2_prior_initializer_receipt_for_test();
            interpreter.p0_s2_source_fault_for_test(None);
            let prior=interpreter.p0_s1_receipt();
            let before=interpreter.p0_s1_entry_state_for_test();
            interpreter.p0_l1_loop_fault_for_test(Some(P0L1LoopFault::Words {site,after}));
            let t=table.len() as u64;let q=input.len() as u64;let a=u64::try_from(arena).unwrap();
            let result=interpreter.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(arena)],
                P0S1Profile {root_records:3,setup_request_bytes:setup,payload_request_bytes:8*(t+q+a),
                    initialization_words:2*t+2*q+a,terminal_records:3},&[table,input]);
            assert!(result.is_err());
            assert_eq!(interpreter.p0_s2_first_failure_for_test(),Some(P0S1Failure::Allocation.into()));
            let trace=interpreter.p0_s2_source_trace_for_test();
            let words=interpreter.p0_l1_loop_trace_for_test().words;
            assert!(!trace.source_entered);
            assert_eq!(trace.prefix.attempts,0b1111,"word failure precedes backing preparation");
            for record in &trace.prefix.records[..4] {
                assert_eq!((record.acquired,record.released),(1,1));
                assert_eq!(record.identity,record.release_identity);
            }
            let attempts=match site {0=>1,1=>3,4=>0b1_0011,_=>unreachable!()};
            assert_eq!(words.attempts,attempts);
            for ordinal in [0usize,1,4] {
                let record=&words.records[ordinal];
                let reached=(attempts & (1u16<<ordinal))!=0;
                let acquired=u8::from(reached && (ordinal!=usize::from(site)||after));
                assert_eq!((record.acquired,record.released),(acquired,acquired));
                if acquired!=0 {assert_eq!(record.identity,record.release_identity);}
            }
            assert_eq!(&trace.phases[..usize::from(trace.phase_count)],&[1,4,5]);
            assert_eq!(interpreter.p0_s1_entry_state_for_test(),before);
            assert_eq!(interpreter.p0_s1_receipt(),prior);
            assert_eq!(interpreter.heap.environments[handle],caller);
            assert_eq!(interpreter.heap.environments[handle].captures.as_ptr() as usize,pointer);
            assert!(interpreter.is_live_root(&environment));
            interpreter.release_root(&environment).unwrap();
            interpreter.finish().unwrap();
        }
    }
}
#[test]
fn x1_r6_original_x1_capture_transfer_fault_prefixes_preserve_caller() {
    word_prefixes(X1,224,&A_K2,&[9,311],X1_SETUP_PREFIT,15,17,&[6639944757198482]);
}
#[test]
fn x1_r6_find_capture_transfer_fault_prefixes_preserve_caller() {
    word_prefixes(FIND,4,&[11,23,37,41],&[4],FIND_SETUP_PREFIT,5,6,&[2,2,1,1]);
}

#[test]
fn x1_r6_final_frame_descriptors_are_reported_without_becoming_an_oracle() {
    // These are proposed future observations, not expected numeric frame counts
    // and not a whole U-I test. Each recorded extent needs an independent model
    // and a pre-entry consumer before a full budget one-short claim is possible.
    for (subject,source) in [("X1",X1),("X1QL",X1QL),("FIND",FIND)] {
        let module=executable(source);
        Interpreter::validate(&module).unwrap();
        assert_eq!(module.functions.len(),6);
        for (id,function) in module.functions.iter() {
            eprintln!("A0222 UNQUALIFIED-FRAME subject={subject} function={} values={} atoms={} frame-inline={} value-layout={} owner-layout={}",
                id.as_u32(),function.values.len(),function.ownership_provenance.atoms.len(),
                std::mem::size_of::<InterpreterFrame>(),std::mem::size_of::<Option<RuntimeValue>>(),
                std::mem::size_of::<Option<crate::lir::ids::ValueId>>());
        }
    }
}
