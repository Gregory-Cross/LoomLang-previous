//! Author controls for the source-bound, single-leg R3 interpreter entrance.
use super::*;
use crate::lir::function::ValueDefinition;
use crate::lir::provenance::{BorrowRoot, OwnershipAtomOrigin};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use crate::lir::types::P0S1Profile;
use std::io::Write;

const SCAN: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
fn module() -> LirModule { module_source(SCAN).unwrap() }
fn module_source(source:&str) -> anyhow::Result<LirModule> {
    struct File(std::path::PathBuf);
    impl Drop for File { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
    let path = std::env::temp_dir().join(format!("loom_r3_admitted_{}_{}.loom",std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
    file.write_all(source.as_bytes()).unwrap();
    drop(file);
    let file = File(path);
    Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(),
        SourceCompilationIdentityContextV1::new(vec!["codex".into(),"l2".into(),"r3".into()],vec!["main".into()],vec![]).unwrap(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),
        crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
            path_states:16_384,steps:65_536 })
}

#[test]
fn scan_r3_s01_t4_q0_to_q5_source_bound() {
    let module = module();
    println!("R3_OBSERVER_BYTES aggregate={} release_trace={} event={}",Interpreter::p0_s2_observer_fixed_request_for_test()+Interpreter::p0_l1_observer_fixed_request_for_test()+2*std::mem::size_of::<P0ScanPoolTrace>()+3*std::mem::size_of::<P0ScanReleaseTrace>()+P0_SCAN_LOCAL_OBSERVER_BUCKET,std::mem::size_of::<P0ScanReleaseTrace>(),std::mem::size_of::<ScanReleaseEvent>());
    let local_need=4*std::mem::size_of::<P0ScanLocalDropTrace>()+std::mem::size_of::<P0ScanLocalPoolGuard<'static>>()+16*std::mem::size_of::<usize>();
    assert_eq!(std::mem::size_of::<P0ScanLocalDropTrace>(),144);
    assert!(local_need<=P0_SCAN_LOCAL_OBSERVER_BUCKET);
    println!("R10_OBSERVER trace={} guard={} actual={} bucket={}",std::mem::size_of::<P0ScanLocalDropTrace>(),std::mem::size_of::<P0ScanLocalPoolGuard<'static>>(),local_need,P0_SCAN_LOCAL_OBSERVER_BUCKET);
    let expected = [[0,0,2,0,0],[11,1,2,0,11],[34,2,2,0,34_011],
        [71,3,2,0,71_034_011],[112,4,1,0,112_071_034_011],[112,4,1,1,112_071_034_011]];
    for (q, expected) in expected.into_iter().enumerate() {
        let mut interpreter = Interpreter::validate_with_limits(&module,InterpreterLimits { max_steps:10_000,max_call_depth:2 }).unwrap();
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
        let initialized = interpreter.initialize_p0_s1_root(initializer,P0S1Profile {
            root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1 }).unwrap();
        let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = initialized.as_slice() else { panic!("root callable") };
        // Independent excess allowance, not a capacity result or an exact fit.
        let result = interpreter.execute_with_p0_s2_tasks(*entry,&[environment.clone(),RuntimeValue::I64(4)],P0S1Profile {
            root_records:3,setup_request_bytes:1_048_576,payload_request_bytes:72,initialization_words:14,terminal_records:3 },
            &[&[11,23,37,41],&[q as i64]]);
        println!("R3_AUTHOR_RUN q={q} result={result:?} failure={:?} receipt={:?}",interpreter.p0_s2_first_failure,interpreter.p0_s1_receipt());
        let result = result.unwrap();
        assert_eq!(result.iter().map(|v|v.as_i64().unwrap()).collect::<Vec<_>>(),expected);
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!((receipt.published_roots,receipt.released_roots,receipt.live_roots),(3,3,0));
        interpreter.release_root(environment).unwrap();
        interpreter.finish().unwrap();
    }
}

// These helpers run outside the covered source interval. The fixed observers
// only copy values during that interval; formatting and collection happen here.
struct Outcome {
    first: Option<crate::lir::types::p0_s2::P0S2Failure>,
    trace: P0ScanReleaseTrace,
    result: Result<Vec<i64>,String>,
    roots: (u32,u32,u32),
    survivors: Vec<EnvironmentHandle>,
    word_releases: [(u8,u8);2],
}
fn run(module:&LirModule, q:i64, task:&[i64], max_steps:u64, fault:Option<P0S2SourceFault>) -> Outcome {
    let mut i=Interpreter::validate_with_limits(module,InterpreterLimits {max_steps,max_call_depth:2}).unwrap();
    let initialized=i.initialize_p0_s1_root(module.private_p0_s1.as_ref().unwrap().roots()[0],P0S1Profile {
        root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1}).unwrap();
    let [RuntimeValue::Function(entry),environment @ RuntimeValue::Environment(_)]=initialized.as_slice() else {panic!("root")};
    i.p0_s2_source_fault=fault;
    let result=i.execute_with_p0_s2_tasks(*entry,&[environment.clone(),RuntimeValue::I64(4)],P0S1Profile {
        root_records:3,setup_request_bytes:1_048_576,payload_request_bytes:72,initialization_words:14,terminal_records:3},&[task,&[q]])
        .map(|values|values.iter().map(|v|v.as_i64().unwrap()).collect());
    let trace=i.p0_scan_release_trace;
    assert!(!trace.overflow,"fixed trace overflow");
    for event in trace.events[..trace.count].iter().flatten() {
        match *event {
            ScanReleaseEvent::Cleanup {function,site,pre,count,tokens,completed}=>{
                assert!(module.functions.get(function).is_some());assert!(count<=28);
                println!("CLEANUP {function:?} {site:?} pre={pre} actions={count} tokens={tokens:?} completed={completed}");
            }
            ScanReleaseEvent::Frame {function,depth,dropped}=>{assert!((1..=2).contains(&depth));println!("FRAME {function:?} depth={depth} dropped={dropped}");}
            ScanReleaseEvent::SemanticDrop {function,instruction,token}=>{
                assert!(module.functions[function].instructions.get(instruction).is_some());println!("DROP {function:?} {instruction:?} {token:?}");
            }
            ScanReleaseEvent::Environment {function,site,handle}=>{assert!(module.functions.get(function).is_some());println!("ENV {function:?} {site:?} {handle:?}");}
            ScanReleaseEvent::Initializer {function,clause,strong}=>{assert!(clause<=6);println!("E1 {function:?} clause={clause} strong={strong}");}
            ScanReleaseEvent::EnvironmentCheck {function,site,clause,before,after,strong}=>{
                assert!(clause<=5);println!("E3B {function:?} {site:?} clause={clause} before={before:?} after={after:?} strong={strong:?}");
            }
        }
    }
    let receipt=i.p0_s1_receipt().unwrap();
    let roots=(receipt.published_roots,receipt.released_roots,receipt.live_roots);
    let first=i.p0_s2_first_failure;
    let word_releases=std::array::from_fn(|n| {let r=i.p0_l1_loop_trace.words.records[n];(r.acquired,r.released)});
    i.release_root(environment).unwrap();
    let survivors=match i.finish() {
        Ok(_)=>Vec::new(),Err(FinishError::LeakedHeapObjects(handles))=>handles,
        other=>panic!("unexpected finish {other:?}"),
    };
    println!("R3_OUTCOME result={result:?} first={first:?} roots={roots:?} survivors={survivors:?}");
    Outcome {first,trace,result,roots,survivors,word_releases}
}
fn entry(module:&LirModule)->LirFunctionId {
    let source=module.private_p0_s1.as_ref().unwrap();
    let root=source.roots()[0];
    module.functions[root].instructions.values().find_map(|i|match i.operation {
        Instruction::FunctionRef{function}=>Some(function),_=>None}).unwrap()
}
fn scan_initializer(module:&LirModule)->LirFunctionId {
    let main=&module.functions[entry(module)];
    main.instructions.values().filter_map(|i|match i.operation {Instruction::CallStatic{function,..}=>Some(function),_=>None}).nth(1).unwrap()
}
fn before_new_zero_steps(module:&LirModule)->u64 {
    // Independent finite walk: root instructions plus Return, then the main
    // prefix and each called initializer's instructions plus Return.
    let root=&module.functions[module.private_p0_s1.as_ref().unwrap().roots()[0]];
    assert_eq!(root.blocks.len(),1);
    let mut steps=(root.instructions.len()+1) as u64;
    let main=&module.functions[entry(module)];assert_eq!(main.blocks.len(),1);
    for id in &main.blocks.values().next().unwrap().instructions {
        let row=&main.instructions[*id];
        if matches!(row.operation,Instruction::P0S1{operation:crate::lir::types::P0S1Operation::NewZero,..}) {return steps;}
        steps+=1;
        if let Instruction::CallStatic{function,..}=row.operation {
            assert_eq!(module.functions[function].blocks.len(),1);
            steps+=(module.functions[function].instructions.len()+1) as u64;
        }
    }
    panic!("NewZero absent")
}
#[test]
fn scan_r3_s13_initializer_and_cleanup_view_faults_reach_their_clauses() {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let module=module();
    let baseline=run(&module,2,&[11,23,37,41],10_000,None);assert!(baseline.result.is_ok());
    assert_eq!(baseline.trace.events.iter().flatten().filter(|e|matches!(e,ScanReleaseEvent::Initializer{clause:0,..})).count(),2);
    assert!(!baseline.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::Cleanup{..})));
    for (field,clause) in [(InitializerReturnFault::ExtraLane,1),(InitializerReturnFault::WrongCode,2),
        (InitializerReturnFault::ForeignSlot,3),(InitializerReturnFault::SharedEnvironment,4),
        (InitializerReturnFault::ForeignCapture,5),(InitializerReturnFault::ExtraOwner,6)] {
        println!("R3_S13_E1 {field:?} expected={clause}");
        let result=run(&module,2,&[11,23,37,41],10_000,Some(P0S2SourceFault::InitializerReturn {initializer:scan_initializer(&module),field}));
        assert_eq!(result.first,Some(F::InterpreterPlanNonpass));assert!(result.result.is_err());
        assert!(result.trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::Initializer {clause:c,..}) if *c==clause)));
        assert_eq!(result.roots,(2,2,0));assert!(result.survivors.is_empty());
        assert_eq!(result.result.as_ref().unwrap_err(),"P0-S2 status 6: P0-S2 plan nonpass: prepared capture holder differs");
        assert_eq!(environment_releases(&result),vec![EnvironmentHandle::from_u32(1),EnvironmentHandle::from_u32(2)]);
        assert!(result.trace.events.iter().flatten().all(|e|!matches!(e,ScanReleaseEvent::Frame{dropped:true,..})));
        let rows=result.trace.events.iter().flatten().filter_map(|e|if let ScanReleaseEvent::Cleanup{function,pre,completed,tokens,..}=e {Some((*function,*pre,*completed,tokens[0]))}else{None}).collect::<Vec<_>>();
        // E1 refuses before Return commits: its row is pre-execution.
        // The propagated call failure uses main's post-call row.
        assert_eq!(rows,vec![(scan_initializer(&module),true,true,None),(entry(&module),false,true,None)]);
    }
    let cut=before_new_zero_steps(&module);
    {
        let baseline=run(&module,2,&[11,23,37,41],cut,None);
        assert_eq!(baseline.first,Some(F::InterpreterWork));assert!(baseline.survivors.is_empty());assert_eq!(baseline.roots,(2,2,0));
    }
    for (field,clause) in [(EnvironmentCleanupFault::ExtraAction,1),(EnvironmentCleanupFault::ForeignHandle,2),
        (EnvironmentCleanupFault::AliasHandle,3),(EnvironmentCleanupFault::SharedCount,4),(EnvironmentCleanupFault::SwappedBinding,5)] {
        println!("R3_S13_E3B {field:?} expected={clause} cut={cut}");
        let result=run(&module,2,&[11,23,37,41],cut,Some(P0S2SourceFault::EnvironmentCleanup(field)));
        assert_eq!(result.first,Some(F::InterpreterWork));assert!(result.result.is_err());
        assert!(result.trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::EnvironmentCheck {clause:c,before,after,..}) if *c==clause && before==after)));
        assert_eq!(result.survivors,vec![EnvironmentHandle::from_u32(1),EnvironmentHandle::from_u32(2)]);assert_eq!(result.roots,(2,2,0));
        assert_eq!(result.result.as_ref().unwrap_err(),"InterpreterStepLimit: normal instruction allowance exhausted");
        assert!(environment_releases(&result).is_empty());
        assert_eq!(result.trace.events.iter().flatten().filter(|e|matches!(e,ScanReleaseEvent::Frame{dropped:true,..})).count(),1);
        assert!(result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::Cleanup{function,pre:true,completed:false,tokens,..} if *function==entry(&module) && tokens[0].is_none())));
    }
}
#[test]
fn scan_r3_s12_consumed_argument_faults_preserve_the_first_failure() {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let module=module();
    assert!(run(&module,2,&[11,23,37,41],10_000,None).result.is_ok());
    for (name,fault,task,first,survivors) in [
        ("S12b",P0S2SourceFault::KeepConsumedArgument{calls:1},[11,23,37,41],F::InterpreterPlanNonpass,2),
        ("S12c",P0S2SourceFault::KeepConsumedArgument{calls:1},[11,9_223_372_036_854_775_800,37,41],F::IntegerOverflow,2),
        ("S12d",P0S2SourceFault::CalleeLease,[11,23,37,41],F::InterpreterPlanNonpass,0),
        ("S12e",P0S2SourceFault::MisbindConsumedArgument,[11,23,37,41],F::InterpreterPlanNonpass,0),
        ("S12f",P0S2SourceFault::KeepConsumedArgument{calls:3},[11,23,37,41],F::InterpreterPlanNonpass,0),
        ("S13m",P0S2SourceFault::SkipReleaseAtomClear,[11,23,37,41],F::InterpreterPlanNonpass,0),
    ] {
        println!("R3_P1_CONTROL {name}");
        let result=run(&module,2,&task,10_000,Some(fault));
        assert_eq!(result.first,Some(first),"{name}");assert!(result.result.is_err());
        assert_eq!(result.roots,(3,3,0));assert_eq!(result.survivors.len(),survivors,"{name}");
        assert_eq!(result.result.as_ref().unwrap_err(),if name=="S12c" {"Integer overflow"}else{"P0-S2 status 6: P0-S2 plan nonpass: prepared capture holder differs"});
        let dropped=result.trace.events.iter().flatten().filter(|e|matches!(e,ScanReleaseEvent::Frame{dropped:true,..})).count();
        if survivors==2 {
            assert_eq!(result.survivors,vec![EnvironmentHandle::from_u32(1),EnvironmentHandle::from_u32(2)]);
            assert!(environment_releases(&result).is_empty());assert_eq!(dropped,1);
            assert!(result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::EnvironmentCheck{before,after,..} if before==after && before[0].is_some() && before[1].is_some())));
        } else {
            assert_eq!(result.word_releases,[(1,1),(1,1)]);
            let expected=if matches!(name,"S12f"|"S13m") {vec![]}else{vec![EnvironmentHandle::from_u32(1),EnvironmentHandle::from_u32(2)]};
            assert_eq!(environment_releases(&result),expected);
            assert_eq!(dropped,usize::from(matches!(name,"S12f"|"S13m")));
        }
        if matches!(name,"S12d"|"S12e") {
            assert!(result.trace.events.iter().flatten().all(|e|!matches!(e,ScanReleaseEvent::Cleanup{tokens,..} if tokens[0].is_some())));
            assert!(!result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::SemanticDrop{..})));
        }
        if matches!(name,"S12f"|"S13m") {
            assert!(result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::SemanticDrop{token,..} if token.ordinal()==2 && token.generation()==10)));
        }
        if name=="S12c" {
            assert!(result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::Cleanup{tokens,completed:true,..} if tokens[0].is_some_and(|t|t.ordinal()==2 && t.generation()==4))));
        }
    }
}
#[test]
fn scan_r3_author_runtime_control_batch() {
    scan_r3_s01_t4_q0_to_q5_source_bound();
    scan_r3_s13_initializer_and_cleanup_view_faults_reach_their_clauses();
    scan_r3_s12_consumed_argument_faults_preserve_the_first_failure();
}


fn association(module:&LirModule)->scan_owner::ScanEntryAssociation {
    let main=entry(module);
    let scan_init=scan_initializer(module);
    let scan=module.functions[scan_init].instructions.values().find_map(|r| match r.operation {
        Instruction::FunctionRef{function}=>Some(function),_=>None}).unwrap();
    let plans=module.private_p0_s1.as_ref().unwrap().prepared_loop_capture_plans(main).unwrap().unwrap();
    scan_owner::check_entry_association(module,main,scan,&plans).unwrap()
}

#[test]
fn scan_r3_k12_held_obligations_are_consumed_by_name() {
    let module=module();
    let source=module.private_p0_s1.as_ref().unwrap();
    let held=source.scan_held_obligations(&module.selected_target).unwrap();
    assert_eq!(scan_owner::check_held(held),Ok(()));assert_eq!(held.len(),10);
    let mut changed=held.to_vec();changed.remove(0);assert_eq!(scan_owner::check_held(&changed),Err(12));
    let mut changed=held.to_vec();changed[1]=changed[0];assert_eq!(scan_owner::check_held(&changed),Err(12));
    let mut changed=held.to_vec();changed.swap(1,2);assert_eq!(scan_owner::check_held(&changed),Err(12));
    let mut changed=held.to_vec();changed.push(held[0]);assert_eq!(scan_owner::check_held(&changed),Err(12));
}

#[test]
fn scan_r3_k13_initial_frame_comes_from_the_admitted_inputs() {
    let mut module=module();let a=association(&module);let baseline=clone_functions(&module.functions);
    assert_eq!(scan_owner::check_initial_arguments(&module,a),Ok(()));
    let Instruction::CallIndirect{arguments,..}=&module.functions[a.entry].instructions[a.scan_call].operation else {panic!("call")};
    let arguments=arguments.clone();
    let main=&baseline[a.entry];
    let other_projection=main.instructions.values().filter_map(|r|match r.operation {
        Instruction::BorrowProjection{..}=>Some(r.results[0]),_=>None}).find(|id|*id!=a.scan_borrow).unwrap();
    let slot1=main.instructions.values().find_map(|r|match &r.operation {
        Instruction::P0S2{operation:crate::lir::types::P0S2Operation::ReadTask,operands}=>Some(operands[0]),_=>None}).unwrap();
    for (label,lane,replacement) in [("RT3a",5,arguments[3]),("RT3b",1,slot1),("RT3d",0,other_projection)] {
        module.functions=clone_functions(&baseline);let changed=&mut module;
        let Instruction::CallIndirect{arguments,..}=&mut changed.functions[a.entry].instructions[a.scan_call].operation else {panic!("call")};
        arguments[lane]=replacement;
        assert_eq!(scan_owner::check_initial_arguments(&changed,a),Err(13),"{label}");
    }
}

#[test]
fn scan_r3_k11_single_leg() {
    let mut module=module();let a=association(&module);let baseline=clone_functions(&module.functions);
    let scan=a.initializers[1].helper;
    let plans=module.private_p0_s1.as_ref().unwrap().prepared_loop_capture_plans(a.entry).unwrap().unwrap();
    let check=|m:&LirModule,e|scan_owner::check_entry_association(m,e,scan,&plans).map(|_|());
    assert_eq!(check(&module,a.entry),Ok(()));
    assert_eq!(check(&module,module.private_p0_s1.as_ref().unwrap().roots()[0]),Err(11),"RT1a");
    let main=&baseline[a.entry];
    let env=main.instructions.values().find_map(|r|match r.operation {
        Instruction::BorrowProjection{value} if r.results[0]==a.scan_borrow=>Some(value),_=>None}).unwrap();
    let other_projection=main.instructions.values().filter_map(|r|match r.operation {
        Instruction::BorrowProjection{..}=>Some(r.results[0]),_=>None}).find(|id|*id!=a.scan_borrow).unwrap();
    for (label,lane,replacement) in [("RT1c",1,env),("RT1h",0,other_projection),("RT1j",1,a.scan_borrow),("RT1k",0,env)] {
        module.functions=clone_functions(&baseline);let changed=&mut module;
        let Instruction::CallIndirect{arguments,..}=&mut changed.functions[a.entry].instructions[a.scan_call].operation else {panic!("call")};
        arguments[lane]=replacement;assert_eq!(check(&changed,a.entry),Err(11),"{label}");
    }
    module.functions=clone_functions(&baseline);let changed=&mut module;
    let Instruction::CallIndirect{callee,..}=&mut changed.functions[a.entry].instructions[a.scan_call].operation else {panic!("call")};
    *callee=env;assert_eq!(check(&changed,a.entry),Err(11),"RT1e");
    module.functions=clone_functions(&baseline);let changed=&mut module;let main=&mut changed.functions[a.entry];
    let block=main.entry_block.unwrap();main.blocks[block].terminator.as_mut().unwrap().operation=Terminator::Jump {target:block,args:SmallVec::new()};
    assert_eq!(check(&changed,a.entry),Err(11),"RT1f");
    for parent in [false,true] {
        module.functions=clone_functions(&baseline);let changed=&mut module;let f=&mut changed.functions[a.entry];
        let atom=f.values[a.scan_borrow].ownership_atom.unwrap();
        let OwnershipAtomOrigin::Borrowed{region}=f.ownership_provenance.atoms[atom].origin else {panic!("borrow")};
        if parent {f.ownership_provenance.regions[region].parent=Some(region).into();}
        else {f.ownership_provenance.regions[region].root=BorrowRoot::ImmortalStatic;}
        assert_eq!(check(&changed,a.entry),Err(11),"RT1i parent={parent}");
    }
    for ownership in [false,true] {
        module.functions=clone_functions(&baseline);let changed=&mut module;let f=&mut changed.functions[a.entry];
        if ownership { f.values[a.scan_borrow].ownership=f.values[env].ownership; }
        else {f.values[a.scan_borrow].representation=f.values[env].representation;}
        assert_eq!(check(&changed,a.entry),Err(11),"RT1l ownership={ownership}");
    }
    module.functions=clone_functions(&baseline);let changed=&mut module;let f=&mut changed.functions[a.initializers[1].initializer];
    let id=f.instructions.iter().find_map(|(id,r)|matches!(r.operation,Instruction::FunctionRef{..}).then_some(id)).unwrap();
    f.instructions[id].operation=Instruction::FunctionRef{function:a.entry};
    assert_eq!(check(&changed,a.entry),Err(11),"RT1g upstream of E1.2");
    for extra_call in [false,true] {
        module.functions=clone_functions(&baseline);let changed=&mut module;let f=&mut changed.functions[a.entry];
        let row=if extra_call {f.instructions.values().find(|r|matches!(r.operation,Instruction::CallStatic{function,..} if function==a.initializers[1].initializer)).unwrap()}
        else {baseline[a.initializers[1].initializer].instructions.values().find(|r|matches!(r.operation,Instruction::FunctionRef{..})).unwrap()};
        let mut row=clone_instruction(row);row.results.clear();let id=f.instructions.push(row);
        f.blocks[f.entry_block.unwrap()].instructions.push(id);
        assert_eq!(check(&changed,a.entry),Err(11),"RT1b/d extra_call={extra_call}");
    }
}


fn exact_profile(module:&LirModule)->P0S1Profile {
    use std::mem::size_of;
    let main=&module.functions[entry(module)];
    let mut environments=0;let mut captures=0;
    for row in main.instructions.values() {
        if let Instruction::CallStatic{function,..}=row.operation {
            for row in module.functions[function].instructions.values() {
                if let Instruction::MakeEnvironment{captures:words,..}=&row.operation {
                    environments+=1;captures+=words.len();
                }
            }
        }
    }
    assert_eq!((environments,captures),(2,2));
    let values=module.functions.values().map(|f|f.values.len()).max().unwrap();
    let owners=module.functions.values().map(|f|f.ownership_provenance.atoms.len()).max().unwrap();
    let mut arguments=0;let mut returns=0;let mut transfer=0;
    for f in module.functions.values() {
        arguments=arguments.max(f.abi_signature.params.len());returns=returns.max(f.abi_signature.returns.len());
        for row in f.instructions.values() {arguments=arguments.max(match &row.operation {
            Instruction::CallStatic{args,..}=>args.len(),Instruction::CallIndirect{arguments,..}=>arguments.len(),_=>0});}
        for row in f.blocks.values() {match &row.terminator.as_ref().unwrap().operation {
            Terminator::Jump{args,..}=>transfer=transfer.max(args.len()),
            Terminator::Branch{then_args,else_args,..}=>transfer=transfer.max(then_args.len()).max(else_args.len()),
            Terminator::Switch{arms,default_args,..}=>{transfer=transfer.max(default_args.len());for arm in arms {transfer=transfer.max(arm.args.len());}},
            Terminator::Return{values}=>returns=returns.max(values.len()),
            Terminator::Trap{..}|Terminator::AbortInvalidSumTag{..}|Terminator::Unreachable=>{},
        }}
    }
    assert_eq!((values,owners,arguments,returns,transfer),(126,28,6,5,5));
    let pool=size_of::<Option<scan_storage::PreparedFramePool>>()
        +2*(size_of::<Option<InterpreterFrame>>()+values*size_of::<Option<RuntimeValue>>()+owners*size_of::<Option<ValueId>>())
        +4*size_of::<scan_storage::BufferSlot>()+2*arguments*size_of::<RuntimeValue>()+2*returns*size_of::<RuntimeValue>();
    let plan_slots=module.functions.values().flat_map(|f|f.instructions.values()).filter_map(|r|match r.operation {Instruction::MakeEnvironment{plan,..}=>Some(plan.as_u32() as usize+1),_=>None}).max().unwrap().max(4);
    let setup=[P0S1Profile::setup_request(3).unwrap(),8,
        ((environments+1)*size_of::<EnvironmentObject>()) as u64,
        ((environments*4+4)*size_of::<OwnershipEvent>()) as u64,
        (plan_slots*size_of::<Option<EnvironmentHandle>>()) as u64,
        (captures*size_of::<RuntimeValue>()) as u64,
        (2*size_of::<EnvironmentHandle>()) as u64,(transfer*size_of::<RuntimeValue>()) as u64,pool as u64];
    println!("R3_INDEPENDENT_FIT setup={setup:?}");
    P0S1Profile {root_records:3,setup_request_bytes:setup.iter().sum(),payload_request_bytes:(4+1+4)*8,
        initialization_words:(4+1+4)+(4+1),terminal_records:3}
}


#[test]
fn scan_r3_domain_and_fuel_refuse_before_any_effect() {
    let module=module();
    assert!(run(&module,2,&[11,23,37,41],10_000,None).result.is_ok());
    let cases:[(&[i64],&[i64],i64,&str);6]=[
        (&[0;64],&[64],64,"SCAN admitted domain HELD: input lengths differ from the admitted T4 profile"),
        (&[11,23,37,41],&[1,2],4,"SCAN admitted domain HELD: input lengths differ from the admitted T4 profile"),
        (&[11,23,37,41],&[],4,"SCAN admitted domain HELD: input lengths differ from the admitted T4 profile"),
        (&[11,23,37,41],&[2],5,"SCAN admitted domain HELD: input lengths differ from the admitted T4 profile"),
        (&[11,23,37,41],&[-1],4,"SCAN fuel domain refused: q from task slot 1 must be non-negative"),
        (&[11,23,37,41],&[i64::MIN],4,"SCAN fuel domain refused: q from task slot 1 must be non-negative")];
    for (task,fuel,n,message) in cases {
        let mut i=Interpreter::validate_with_limits(&module,InterpreterLimits {max_steps:10_000,max_call_depth:2}).unwrap();
        let root=i.initialize_p0_s1_root(module.private_p0_s1.as_ref().unwrap().roots()[0],P0S1Profile {
            root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1}).unwrap();
        let [RuntimeValue::Function(entry),env @ RuntimeValue::Environment(handle)]=root.as_slice() else {panic!("root")};
        let receipt=i.p0_s1_receipt();let events=i.ownership_events.clone();let roots=i.live_root_tokens.clone();
        let capture=(i.heap.environments[*handle].captures.as_ptr(),i.heap.environments[*handle].captures.len(),i.heap.environments[*handle].strong_count);
        assert_eq!(i.execute_with_p0_s2_tasks(*entry,&[env.clone(),RuntimeValue::I64(n)],exact_profile(&module),&[task,fuel]).unwrap_err(),message);
        assert_eq!(i.p0_scan_pool_trace.attempts,0);assert_eq!(i.p0_s2_source_trace.reserve_attempts,0);
        assert_eq!(i.p0_s1_receipt(),receipt);assert_eq!(i.ownership_events,events);assert_eq!(i.live_root_tokens,roots);
        assert_eq!((i.heap.environments[*handle].captures.as_ptr(),i.heap.environments[*handle].captures.len(),i.heap.environments[*handle].strong_count),capture);
        i.release_root(env).unwrap();i.finish().unwrap();
    }
}

#[test]
fn scan_r3_ovf_q1_normal_q2_to_q5_overflow_at_step_two() {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let module=module();let task=[11,9_223_372_036_854_775_800,37,41];
    assert_eq!(run(&module,1,&task,10_000,None).result.unwrap(),[11,1,2,0,11]);
    for q in 2..=5 {
        let out=run(&module,q,&task,10_000,None);
        assert_eq!(out.first,Some(F::IntegerOverflow));assert!(out.result.is_err());
        assert_eq!(out.trace.write_count,1);assert_eq!(out.trace.writes[0],(0,11,4));
        assert!(out.trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::Cleanup {tokens,completed:true,..}) if tokens[0].is_some_and(|t|t.ordinal()==2 && t.generation()==4))));
        assert_eq!(out.roots,(3,3,0));assert!(out.survivors.is_empty());
    }
}


#[derive(Clone,Copy,Debug)]
struct ExpectedStep {function:LirFunctionId,site:FailureSite,roots:u32,owner:Option<u32>,writes:usize}
struct Walk {steps:Vec<ExpectedStep>,roots:u32,owner:Option<u32>,writes:usize}
fn path(module:&LirModule,q:usize)->(u64,Vec<ExpectedStep>) {
    fn walk(module:&LirModule,association:scan_owner::ScanEntryAssociation,function:LirFunctionId,q:usize,state:&mut Walk) {
        let f=&module.functions[function];let mut block=f.entry_block.unwrap();let mut iteration=0;
        let scan=association.scan;
        let row=module.private_p0_s1.as_ref().unwrap().scan_runtime_rows(module).unwrap();
        let header=row[0].header;let commit=row[0].commit;
        loop {
            let body=&f.blocks[block];
            for id in &body.instructions {
                state.steps.push(ExpectedStep{function,site:FailureSite::Instruction{block,instruction:*id},roots:state.roots,owner:state.owner,writes:state.writes});
                match &f.instructions[*id].operation {
                    Instruction::CallStatic{function,..}=>walk(module,association,*function,q,state),
                    Instruction::CallIndirect{callee,..}=>{
                        let ValueDefinition::InstructionResult{instruction,index:0}=f.values[*callee].definition else {panic!("callee source")};
                        let Instruction::CallStatic{function:initializer,..}=f.instructions[instruction].operation else {panic!("initializer source")};
                        let target=association.initializers.iter().find(|r|r.initializer==initializer).unwrap().helper;
                        walk(module,association,target,q,state);
                    }
                    Instruction::P0S1{operation:crate::lir::types::P0S1Operation::NewZero,..}=>{assert_eq!(state.roots,2);state.roots=3;state.owner=Some(1);},
                    Instruction::P0S1{operation:crate::lir::types::P0S1Operation::Drop,..}=>{assert!(state.owner.take().is_some());},
                    Instruction::P0Project{owner:Some(_),..}=>{state.owner=Some(state.owner.unwrap()+1);},
                    Instruction::P0S2{operation:crate::lir::types::P0S2Operation::Write,..}=>{state.owner=Some(state.owner.unwrap()+1);state.writes+=1;},
                    _=>{},
                }
            }
            state.steps.push(ExpectedStep{function,site:FailureSite::Terminator{block},roots:state.roots,owner:state.owner,writes:state.writes});
            match &body.terminator.as_ref().unwrap().operation {
                Terminator::Return{..}=>break,
                Terminator::Jump{target,..}=>{if function==scan && block==commit {iteration+=1;}block=*target;},
                Terminator::Branch{then_target,else_target,..}=>{
                    assert_eq!(function,scan);assert!(iteration<=4);
                    let yes=if block==header {iteration==4} else {iteration==q};
                    block=if yes {*then_target} else {*else_target};
                }
                other=>panic!("path grammar {other:?}"),
            }
        }
    }
    let a=association(module);let root=&module.functions[module.private_p0_s1.as_ref().unwrap().roots()[0]];
    assert_eq!(root.blocks.len(),1);let initial=(root.instructions.len()+1) as u64;
    let mut w=Walk{steps:Vec::new(),roots:2,owner:None,writes:0};walk(module,a,a.entry,q,&mut w);
    assert_eq!(initial,3);
    assert_eq!(w.steps.len(),[87,135,183,231,275,275][q]);
    (initial,w.steps)
}
fn assert_cut(module:&LirModule,q:usize,initial:u64,index:usize,step:ExpectedStep) {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let result=run(module,q as i64,&[11,23,37,41],initial+index as u64,None);
    assert_eq!(result.first,Some(F::InterpreterWork));assert!(result.result.is_err());
    assert_eq!(result.roots,(step.roots,step.roots,0));assert!(result.survivors.is_empty());
    assert_eq!(result.trace.write_count,step.writes);
    let rows=result.trace.events.iter().flatten().filter_map(|e|match *e {
        ScanReleaseEvent::Cleanup{function,site,pre,tokens,completed,..}=>Some((function,site,pre,tokens,completed)),_=>None}).collect::<Vec<_>>();
    assert!(!rows.is_empty());assert_eq!((rows[0].0,rows[0].1,rows[0].2),(step.function,step.site,true));
    assert!(rows.iter().all(|r|r.4));
    let released=rows.iter().flat_map(|r|r.3.iter().flatten()).filter(|t|t.ordinal()==2).map(|t|t.generation()).collect::<Vec<_>>();
    assert_eq!(released,step.owner.into_iter().collect::<Vec<_>>());
    assert!(!result.trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::Frame{dropped:true,..}))));
    println!("R3_FROZEN_STEP q={q} i={index} {step:?}");
}
#[test]
fn scan_r3_q2_cut_at_each_iteration_two_site_and_each_caller_site() {
    let module=module();let (initial,steps)=path(&module,2);let a=association(&module);
    assert!(run(&module,2,&[11,23,37,41],initial+steps.len() as u64,None).result.is_ok());
    let selected=steps.iter().enumerate().filter(|(_,s)|s.function!=a.scan || s.writes==1 || (s.writes==2 && matches!(s.site,FailureSite::Terminator{..}))).collect::<Vec<_>>();
    for (index,step) in selected {assert_cut(&module,2,initial,index,*step);}
}
#[test]
fn scan_r3_step_and_depth_horizons_are_observation_stops() {
    let module=module();let (initial,steps)=path(&module,5);
    assert_eq!(run(&module,5,&[11,23,37,41],initial+steps.len() as u64,None).result.unwrap(),[112,4,1,1,112071034011]);
    for (index,step) in steps.into_iter().enumerate() {assert_cut(&module,5,initial,index,step);}
    depth_one(&module);
}

#[test]
fn scan_r3_author_admission_and_step_batch() {
    scan_r3_k11_single_leg();
    scan_r3_k12_held_obligations_are_consumed_by_name();
    scan_r3_k13_initial_frame_comes_from_the_admitted_inputs();
    scan_r3_domain_and_fuel_refuse_before_any_effect();
    scan_r3_ovf_q1_normal_q2_to_q5_overflow_at_step_two();
    scan_r3_q2_cut_at_each_iteration_two_site_and_each_caller_site();
}

// Clone only the complete public function records; retain the same owned source
// and module tables. No unchecked producer or replacement authority is minted.
fn clone_functions(source:&cranelift_entity::PrimaryMap<LirFunctionId,LirFunction>)->cranelift_entity::PrimaryMap<LirFunctionId,LirFunction> {
    use crate::lir::function::{LirBlock,ValueData};
    let mut result=cranelift_entity::PrimaryMap::new();
    for (id,f) in source.iter() {
        let mut blocks=cranelift_entity::PrimaryMap::new();
        for (key,b) in f.blocks.iter() {assert_eq!(blocks.push(LirBlock {origin:b.origin,params:b.params.clone(),instructions:b.instructions.clone(),terminator:b.terminator.as_ref().map(|t|crate::lir::inst::TerminatorData {operation:t.operation.clone(),provenance:t.provenance.clone()})}),key);}
        let mut values=cranelift_entity::PrimaryMap::new();
        for (key,v) in f.values.iter() {assert_eq!(values.push(ValueData {representation:v.representation,lir_type:v.lir_type.clone(),ownership:v.ownership,ownership_atom:v.ownership_atom,environment_origin:v.environment_origin,definition:v.definition.clone(),provenance:v.provenance.clone()}),key);}
        let mut instructions=cranelift_entity::PrimaryMap::new();
        for (key,row) in f.instructions.iter() {assert_eq!(instructions.push(clone_instruction(row)),key);}
        assert_eq!(result.push(LirFunction {origin:f.origin,calling_convention:f.calling_convention,name:f.name.clone(),semantic_signature:f.semantic_signature.clone(),abi_signature:f.abi_signature.clone(),provenance:f.provenance.clone(),blocks,instructions,values,ownership_provenance:f.ownership_provenance.clone(),entry_block:f.entry_block}),id);
    }
    result
}

fn clone_instruction(r:&crate::lir::inst::InstructionData)->crate::lir::inst::InstructionData {
    crate::lir::inst::InstructionData {operation:r.operation.clone(),results:r.results.clone(),provenance:r.provenance.clone()}
}


#[test]
fn scan_r3_report_arithmetic_overflow_at_each_site() {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let module=module();let a=association(&module);let report=a.initializers[0].helper;
    assert_eq!(run(&module,4,&[11,23,37,41],10_000,None).result.unwrap(),[112,4,1,0,112071034011]);
    let sites=module.functions[report].instructions.iter().filter_map(|(id,r)|match r.operation {
        Instruction::IMulChecked{..}|Instruction::IAddChecked{..}=>Some(id),_=>None}).collect::<Vec<_>>();
    assert_eq!(sites.len(),6);
    for (name,task,q,k,generation) in [
        ("MUL1",[i64::MAX,0,0,0],2,2,9),
        ("ADD1",[i64::MAX,1-i64::MAX,0,0],2,2,9),
        ("MUL2",[0,0,i64::MAX,0],3,3,12),
        ("MUL3",[0,0,0,i64::MAX],4,4,15),
        ("ADD2",[0,0,9_000_000_000_000,9_000_000_000-9_000_000_000_000],4,4,15),
        ("ADD3",[5_000_000_000_000_000_000,-5_000_000_000_000_000_000,0,5_000_000_000],4,4,15),
    ] {
        // Source-dependent arithmetic index, independently evaluated in i128.
        let mut prefix=[0i64;4];let mut sum=0i128;
        for index in 0..k {sum+=i128::from(task[index]);prefix[index]=i64::try_from(sum).unwrap();}
        let mut scalars=std::collections::BTreeMap::new();let f=&module.functions[report];
        let mut failing=None;let mut reads=0;
        for (id,row) in f.instructions.iter() {
            let v=match row.operation {
                Instruction::IConst{value,..}=>Some(i128::from(value)),
                Instruction::P0S2{operation:crate::lir::types::P0S2Operation::Read,..}=>{
                    let value=prefix[reads];reads+=1;Some(i128::from(value))
                },
                Instruction::IAddChecked{lhs,rhs,..}=>Some(scalars[&lhs]+scalars[&rhs]),
                Instruction::IMulChecked{lhs,rhs,..}=>Some(scalars[&lhs]*scalars[&rhs]),
                _=>None,
            };
            if let Some(v)=v {
                if i64::try_from(v).is_err() {failing=Some((id,reads));break;}
                assert_eq!(row.results.len(),1);scalars.insert(row.results[0],v);
            }
        }
        let (failure,read_count)=failing.expect("frozen witness must overflow one report operation");
        println!("R3_REPORT_ARITHMETIC {name} instruction={failure:?} reads={read_count} generation={generation}");
        let out=run(&module,q,&task,10_000,None);
        assert_eq!(out.first,Some(F::IntegerOverflow));assert!(out.result.is_err());assert_eq!(out.trace.write_count,k);
        for (index,expected) in prefix.into_iter().enumerate().take(k) {assert_eq!(out.trace.writes[index],(index as i64,expected,(1+3*(index+1)) as u64));}
        assert_eq!(out.trace.read_count,read_count);
        assert!(out.trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::Cleanup{function,site:FailureSite::Instruction{instruction,..},pre:false,tokens,completed:true,..}) if *function==report && *instruction==failure && tokens[0].is_some_and(|t|t.ordinal()==2 && t.generation()==generation))));
        assert_eq!(out.roots,(3,3,0));assert!(out.survivors.is_empty());
    }
}


fn initialized(module:&LirModule,depth:u32)->(Interpreter<'_>,LirFunctionId,RuntimeValue) {
    let mut i=Interpreter::validate_with_limits(module,InterpreterLimits{max_steps:10_000,max_call_depth:depth}).unwrap();
    let values=i.initialize_p0_s1_root(module.private_p0_s1.as_ref().unwrap().roots()[0],P0S1Profile{
        root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1}).unwrap();
    let [RuntimeValue::Function(entry),environment @ RuntimeValue::Environment(_)]=values.as_slice() else {panic!("root")};
    (i,*entry,environment.clone())
}
// Independent recipe order: pool 0..10, tables 11..14, words 15..17,
// metadata 18, store payloads 19..21. No observed count defines this prefix.
fn prefix_records_match(pool:&P0ScanPoolTrace, release:&P0ScanReleaseTrace,
    prefix:&P0S2PrefixTrace, words:&P0S2PrefixTrace, births:usize, local:bool) -> bool {
    if births>22 || pool.overflow || release.overflow {return false;}
    let pooled=births.min(11);
    if pool.acquired!=pooled || pool.released!=pooled {return false;}
    for site in 0..16 {
        let row=pool.records[site];
        if site<pooled {
            if row.identity==0 || row.released_identity!=row.identity {return false;}
            if local && (release.pool_reread[site]!=row.identity || release.pool_state[site]!=1) {return false;}
        } else if row.identity!=0 || row.released_identity!=0 {return false;}
        if (!local || site>=pooled) && (release.pool_reread[site]!=0 || release.pool_state[site]!=0) {return false;}
    }
    for (trace,positions) in [(prefix,[Some(11),Some(12),Some(13),Some(14),None,Some(18),Some(19),Some(20),Some(21)]),
        (words,[Some(15),Some(16),None,None,Some(17),None,None,None,None])] {
        let mut expected=0;
        for (site,position) in positions.into_iter().enumerate() {
            let row=trace.records[site];let acquired=position.is_some_and(|j|j<births);
            if acquired {
                expected+=1;
                if row.acquired!=1 || row.released!=1 || row.identity==0 || row.release_identity!=row.identity {return false;}
            } else if row.acquired!=0 || row.released!=0 || row.identity!=0 || row.release_identity!=0 {return false;}
        }
        if usize::from(trace.acquisition_count)!=expected {return false;}
    }
    true
}

fn assert_preparation_prefix(i:&Interpreter<'_>,births:usize,local:bool) {
    assert!(prefix_records_match(&i.p0_scan_pool_trace,&i.p0_scan_release_trace,
        &i.p0_s2_source_trace.prefix,&i.p0_l1_loop_trace.words,births,local),
        "R10 prefix births={births} local={local}: pool={:?} release={:?} tables={:?} words={:?}",
        i.p0_scan_pool_trace,i.p0_scan_release_trace,i.p0_s2_source_trace.prefix,i.p0_l1_loop_trace.words);
}

#[test]
fn scan_r3_profile_one_short_and_acquisition_prefixes() {
    use crate::lir::types::{P0S1Failure as F,p0_s2::P0S2Failure};
    let module=module();let exact=exact_profile(&module);
    {
        let (mut i,entry,environment)=initialized(&module,2);
        let values=i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact,&[&[11,23,37,41],&[2]]).unwrap();
        assert_eq!(values.iter().map(|v|v.as_i64().unwrap()).collect::<Vec<_>>(),[34,2,2,0,34011]);
        i.release_root(&environment).unwrap();i.finish().unwrap();
    }
    for (field,message) in [(0,"SCAN fit Total HELD: P0-S1 setup request is not funded"),
        (1,"SCAN fit Payload HELD: P0-S1 payload request is not funded"),
        (2,"SCAN fit Initialization HELD: P0-S1 initialization is not funded"),
        (3,"SCAN fit Terminals HELD: P0-S1 terminal cleanup is not prepaid"),
        (4,"P0-S2 HELD: prepared source plan initial population differs")] {
        let (mut i,entry,environment)=initialized(&module,2);let mut profile=exact;
        match field {0=>profile.setup_request_bytes-=1,1=>profile.payload_request_bytes-=1,2=>profile.initialization_words-=1,3=>profile.terminal_records-=1,4=>profile.root_records-=1,_=>unreachable!()}
        let receipt=i.p0_s1_receipt();
        assert_eq!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],profile,&[&[11,23,37,41],&[2]]).unwrap_err(),message);
        assert_eq!(i.p0_scan_pool_trace.attempts,0);assert_eq!(i.p0_s2_source_trace.reserve_attempts,0);assert_eq!(i.p0_s1_receipt(),receipt);assert_preparation_prefix(&i,0,false);
        i.release_root(&environment).unwrap();i.finish().unwrap();
    }
    for site in 0..8 {for fault in [P0S2SourceFault::Assignment(site),P0S2SourceFault::UnderstateAssignment(site)] {
        let (mut i,entry,environment)=initialized(&module,2);i.p0_s2_source_fault=Some(fault);
        let receipt=i.p0_s1_receipt();
        assert_eq!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact,&[&[11,23,37,41],&[2]]).unwrap_err(),"P0-S2 prepared covered-category assignment differs");
        assert_eq!(i.p0_scan_pool_trace.attempts,0);assert_eq!(i.p0_s2_source_trace.reserve_attempts,0);assert_eq!(i.p0_s1_receipt(),receipt);assert_preparation_prefix(&i,0,false);
        i.release_root(&environment).unwrap();i.finish().unwrap();
    }}
    for site in 0..11 {for after in [false,true] {
        let (mut i,entry,environment)=initialized(&module,2);i.p0_s2_source_fault=Some(P0S2SourceFault::ScanPool{site,after});
        let receipt=i.p0_s1_receipt();let events=i.ownership_events.clone();let roots=i.live_root_tokens.clone();
        assert!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact,&[&[11,23,37,41],&[2]]).is_err());
        assert_eq!(i.p0_s2_first_failure,Some(P0S2Failure::Store(F::Allocation)));
        let t=i.p0_scan_pool_trace;assert!(!t.overflow);assert_eq!(t.attempts,usize::from(site)+1);assert_eq!(t.acquired,usize::from(site)+usize::from(after));assert_eq!(t.released,t.acquired);
        for row in t.records.iter().take(t.acquired) {assert_ne!(row.identity,0);assert_eq!(row.released_identity,row.identity);}
        assert_eq!(i.p0_s2_source_trace.reserve_attempts,0);assert_eq!(i.p0_s1_receipt(),receipt);assert_eq!(i.ownership_events,events);assert_eq!(i.live_root_tokens,roots);
        assert!(!i.p0_s2_source_trace.source_entered);assert_preparation_prefix(&i,usize::from(site)+usize::from(after),false);
        println!("R10_S09 pool site={site} after={after} PASS");
        i.release_root(&environment).unwrap();i.finish().unwrap();
    }}

    for site in [0,1,2,3,5,6,7,8] {for after in [false,true] {
        let (mut i,entry,environment)=initialized(&module,2);
        i.p0_s2_source_fault=Some(P0S2SourceFault::Acquisition{site,after});
        let old_receipt=i.p0_s1_receipt();let old_events=i.ownership_events.clone();let old_roots=i.live_root_tokens.clone();
        assert!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact,&[&[11,23,37,41],&[2]]).is_err());
        assert_eq!(i.p0_s2_first_failure,Some(P0S2Failure::Store(F::Allocation)));
        assert!(!i.p0_s2_source_trace.source_entered);
        let prefix=i.p0_s2_source_trace.prefix;
        assert_eq!(prefix.records[usize::from(site)].acquired,u8::from(after));
        for row in prefix.records {if row.acquired!=0 {assert_eq!(row.released,1);assert_ne!(row.identity,0);assert_eq!(row.identity,row.release_identity);}}
        if site<=5 {assert_eq!(i.p0_s1_receipt(),old_receipt);}
        else {let r=i.p0_s1_receipt().unwrap();assert_eq!((r.published_roots,r.released_roots,r.live_roots),(0,0,0));}
        assert_eq!((i.p0_scan_pool_trace.acquired,i.p0_scan_pool_trace.released),(11,11));
        let birth=match site {0..=3=>11+usize::from(site),5..=8=>13+usize::from(site),_=>unreachable!()};
        assert_preparation_prefix(&i,birth+usize::from(after),true);
        assert_eq!(i.ownership_events,old_events);assert_eq!(i.live_root_tokens,old_roots);
        println!("R3_ACQUISITION site={site} after={after} prefix={prefix:?}");
        i.release_root(&environment).unwrap();i.finish().unwrap();
    }}
    for site in [0,1,4] {for after in [false,true] {
        let (mut i,entry,environment)=initialized(&module,2);i.p0_l1_loop_fault=Some(P0L1LoopFault::Words{site,after});
        let old_receipt=i.p0_s1_receipt();let old_events=i.ownership_events.clone();let old_roots=i.live_root_tokens.clone();
        assert!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact,&[&[11,23,37,41],&[2]]).is_err());
        assert_eq!(i.p0_s2_first_failure,Some(P0S2Failure::Store(F::Allocation)));assert!(!i.p0_s2_source_trace.source_entered);
        let trace=i.p0_l1_loop_trace.words;
        assert_eq!(trace.records[usize::from(site)].acquired,u8::from(after));
        for row in trace.records {if row.acquired!=0 {assert_eq!(row.released,1);assert_eq!(row.identity,row.release_identity);}}
        let birth=match site {0=>15,1=>16,4=>17,_=>unreachable!()};assert_preparation_prefix(&i,birth+usize::from(after),true);
        assert_eq!(i.p0_s1_receipt(),old_receipt);assert_eq!(i.ownership_events,old_events);assert_eq!(i.live_root_tokens,old_roots);
        println!("R10_S09 words site={site} after={after} PASS");
        i.release_root(&environment).unwrap();i.finish().unwrap();
    }}
}

#[test]
fn scan_r3_q4_identities_through_final_disposal() {
    let module=module();let (mut i,entry,environment)=initialized(&module,2);
    let values=i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact_profile(&module),&[&[11,23,37,41],&[4]]).unwrap();
    assert_eq!(values.iter().map(|v|v.as_i64().unwrap()).collect::<Vec<_>>(),[112,4,1,0,112071034011]);
    let pool=i.p0_scan_pool_trace;let release=i.p0_scan_release_trace;
    assert_eq!((pool.attempts,pool.acquired,pool.released),(11,11,10));assert!(!pool.overflow);assert!(!release.overflow);
    for site in 0..11 {
        assert_ne!(pool.records[site].identity,0);
        if site==9 {assert_eq!(pool.records[site].released_identity,0);assert_eq!(release.pool_state[site],2);assert_eq!(values.as_ptr() as usize,pool.records[site].identity);assert_eq!(values.capacity(),5);}
        else {assert_eq!(pool.records[site].released_identity,pool.records[site].identity);assert_eq!(release.pool_reread[site],pool.records[site].identity);assert_eq!(release.pool_state[site],1);}
    }
    assert!(release.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::SemanticDrop{token,..}) if token.ordinal()==2 && token.generation()==16)));
    let words=i.p0_l1_loop_trace;
    assert_eq!(words.constructions,2);assert!(words.transfers>0);assert_eq!(words.transfer_regrowths,0);
    for site in [0,1,4] {let row=words.words.records[site];assert_eq!((row.acquired,row.released),(1,1));assert_eq!(row.identity,row.release_identity);}
    assert_eq!(words.transfer_identity.0,words.words.records[4].identity);
    for site in 5..9 {let row=i.p0_s2_source_trace.prefix.records[site];assert_eq!((row.acquired,row.released),(1,1));assert_eq!(row.identity,row.release_identity);}
    i.release_root(&environment).unwrap();i.finish().unwrap();drop(values);
    let mut final_packet=P0S2FinalReleasePacket::default();i.p0_s2_dispose_observed_for_test(&mut final_packet);
    assert!(final_packet.disposed);
    for row in &final_packet.final_trace.prefix.records[..4] {assert_eq!(row.released,1);assert_eq!(row.identity,row.release_identity);}
    println!("R3_S10 V=126 A=28 D=2 C=2");
}


#[test]
fn scan_r3_q1_reads_and_calculations_precede_the_write() {
    let module=module();let (initial,steps)=path(&module,1);
    let row=module.private_p0_s1.as_ref().unwrap().scan_runtime_rows(&module).unwrap()[0].clone();
    assert_eq!(run(&module,1,&[11,23,37,41],10_000,None).result.unwrap(),[11,1,2,0,11]);
    for instruction in row.critical {
        let matches=steps.iter().enumerate().filter(|(_,s)|s.function==row.function && matches!(s.site,FailureSite::Instruction{instruction:id,..} if id==instruction)).collect::<Vec<_>>();
        assert_eq!(matches.len(),1);let (index,step)=matches[0];assert_eq!(step.writes,0);
        assert_cut(&module,1,initial,index,*step);
    }
    let matches=steps.iter().enumerate().filter(|(_,s)|s.function==row.function && s.site==FailureSite::Terminator{block:row.commit}).collect::<Vec<_>>();
    assert_eq!(matches.len(),1);let (index,step)=matches[0];assert_eq!((step.writes,step.owner),(1,Some(4)));
    assert_cut(&module,1,initial,index,*step);
}

fn depth_one(module:&LirModule) {
    use crate::lir::types::p0_s2::P0S2Failure;
    let (mut i,entry,environment)=initialized(module,1);
    assert!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],exact_profile(module),&[&[11,23,37,41],&[5]]).is_err());
    assert_eq!(i.p0_s2_first_failure,Some(P0S2Failure::InterpreterDepth));
    let receipt=i.p0_s1_receipt().unwrap();
    assert_eq!((receipt.published_roots,receipt.released_roots,receipt.live_roots),(2,2,0));
    assert_eq!(i.p0_l1_loop_trace.constructions,0);
    let f=&module.functions[entry];let first=f.blocks[f.entry_block.unwrap()].instructions[0];
    assert!(matches!(f.instructions[first].operation,Instruction::CallStatic{..}));
    assert!(i.p0_scan_release_trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::Cleanup{function,site:FailureSite::Instruction{instruction,..},pre:true,tokens,completed:true,..}) if *function==entry && *instruction==first && tokens[0].is_none())));
    assert!(!i.p0_scan_release_trace.events.iter().any(|e|matches!(e,Some(ScanReleaseEvent::Initializer{..}))));
    i.release_root(&environment).unwrap();i.finish().unwrap();
}

#[test]
fn scan_r3_changed_admitted_module_refuses_before_any_interpreter() {
    let mut module=module();let a=association(&module);
    Interpreter::validate_with_limits(&module,InterpreterLimits{max_steps:10_000,max_call_depth:2}).unwrap();
    let saved=clone_functions(&module.functions);
    let row=module.private_p0_s1.as_ref().unwrap().scan_runtime_rows(&module).unwrap()[0].clone();
    // INT1a-R8: report has no SCAN slot replay ahead of correspondence.
    let report=a.initializers[0].helper;
    let Instruction::IAddChecked{lhs,rhs}=&mut module.functions[report].instructions.values_mut().find(|r|matches!(r.operation,Instruction::IAddChecked{..})).unwrap().operation else {panic!("report add")};
    assert_ne!(*lhs,*rhs);*rhs=*lhs;
    assert_eq!(Interpreter::validate_with_limits(&module,InterpreterLimits{max_steps:10_000,max_call_depth:2}).err().unwrap(),"LIR validation failed before interpretation: private executable instruction changed");
    module.functions=clone_functions(&saved);
    // INT1d: explicitly upstream slot replay, no correspondence coverage.
    let Instruction::IAddChecked{lhs,rhs,..}=&mut module.functions[a.scan].instructions[row.critical[3]].operation else {panic!("CALC2")};
    assert_ne!(*lhs,*rhs);*rhs=*lhs;
    assert_eq!(Interpreter::validate_with_limits(&module,InterpreterLimits{max_steps:10_000,max_call_depth:2}).err().unwrap(),"LIR validation failed before interpretation: SCAN saved producer source inputs differ");
    module.functions=clone_functions(&saved);
    let report_initializer=a.initializers[0].initializer;
    let exemplar=module.functions[a.entry].values.values().find(|v|v.lir_type==crate::lir::types::LirType::I64).unwrap();
    let added=crate::lir::function::ValueData{representation:exemplar.representation,lir_type:exemplar.lir_type.clone(),ownership:exemplar.ownership,ownership_atom:exemplar.ownership_atom,environment_origin:exemplar.environment_origin,definition:exemplar.definition.clone(),provenance:exemplar.provenance.clone()};
    let f=&mut module.functions[report_initializer];let value=f.values.push(added);
    let Terminator::Return{values}=&mut f.blocks[f.entry_block.unwrap()].terminator.as_mut().unwrap().operation else {panic!("initializer Return")};values.push(value);
    assert_eq!(Interpreter::validate_with_limits(&module,InterpreterLimits{max_steps:10_000,max_call_depth:2}).err().unwrap(),"LIR validation failed before interpretation: private executable body census changed");
    module.functions=clone_functions(&saved);
    let f=&mut module.functions[a.initializers[1].initializer];
    let Instruction::FunctionRef{function}=&mut f.instructions.values_mut().find(|r|matches!(r.operation,Instruction::FunctionRef{..})).unwrap().operation else {unreachable!()};
    *function=a.initializers[0].helper;
    assert_eq!(Interpreter::validate_with_limits(&module,InterpreterLimits{max_steps:10_000,max_call_depth:2}).err().unwrap(),"LIR validation failed before interpretation: private executable instruction changed");
}

#[test]
fn scan_r3_initial_cursor_source_variant_stays_held() {
    let old="{0,{0,p0_task_read{p0_import{1},0}}}";
    assert_eq!(SCAN.matches(old).count(),1);
    let source=SCAN.replacen(old,"{1,{0,p0_task_read{p0_import{1},0}}}",1);
    // Freeze the permitted first observation: link succeeds; K13 refuses
    // before acquisition. An earlier link error is no longer an alternative.
    let module=module_source(&source).expect("RT3c must link before its frozen K13 refusal");
    let (mut i,entry,environment)=initialized(&module,2);
    let before=i.p0_s1_receipt();
    assert_eq!(i.execute_with_p0_s2_tasks(entry,&[environment.clone(),RuntimeValue::I64(4)],P0S1Profile{
        root_records:3,setup_request_bytes:1_048_576,payload_request_bytes:72,initialization_words:14,terminal_records:3},&[&[11,23,37,41],&[2]]).unwrap_err(),"SCAN runtime owner HELD: 13");
    assert_eq!(i.p0_scan_pool_trace.attempts,0);assert_eq!(i.p0_s2_source_trace.reserve_attempts,0);assert_eq!(i.p0_s1_receipt(),before);
    i.release_root(&environment).unwrap();i.finish().unwrap();
    println!("R3_OPEN_PROBE RT3c reached K13 before acquisition");
}


// R11: one reviewed calibration for every R3 full-FINAL census.
#[cfg(loom_c4_m2_link)]
const R11_CENSUS_DIMENSIONS: (usize, usize, usize) = (27_181_056, 4_096, 21_504);
#[cfg(loom_c4_m2_link)]
const R11_DIAGNOSTIC_CEILING: usize = 2_560 * 1_048_576;
#[cfg(loom_c4_m2_link)]
fn census_session(recipe: &str) -> crate::c4_m2_allocator_probe::Session {
    use crate::c4_m2_allocator_probe::{Event, Marker, Session};
    assert_eq!(std::mem::size_of::<Event>(), 96);
    assert_eq!(std::mem::size_of::<Marker>(), 128);
    let (events, markers, live) = R11_CENSUS_DIMENSIONS;
    // Live=56 and State=168 are pinned private layouts, reconciled with the
    // unchanged probe's native M2_DIAGNOSTIC_LAYOUT line. Actual capacity is
    // exposed only after disarm, and is checked there as well.
    let requested = events * 96 + markers * 128 + live * 56 + 168;
    assert_eq!(requested, 2_611_110_056);
    assert!(requested <= R11_DIAGNOSTIC_CEILING);
    println!("R11_BEGIN recipe={recipe} events={events} markers={markers} live={live} requested={requested} ceiling={R11_DIAGNOSTIC_CEILING}");
    Session::new(events, markers, live).expect("disarmed fixed R11 census setup")
}

#[cfg(loom_c4_m2_link)]
type CensusLive = std::collections::BTreeMap<usize, (u64, usize, usize)>;
#[cfg(loom_c4_m2_link)]
#[derive(Debug)]
struct CensusReplay { at_start: CensusLive, peak_active: usize, methods: [usize; 4] }

// Original array cursors survive sparse omission. No complete trace is copied
// for a mutation. This replay is independent of the prefix classifier and of
// all C-tier observations, and includes every realloc predecessor/successor.
#[cfg(loom_c4_m2_link)]
fn census_replay(events: &[crate::c4_m2_allocator_probe::Event], start: usize,
    omit: Option<usize>) -> Result<CensusReplay, &'static str> {
    use crate::c4_m2_allocator_probe::Method;
    if start > events.len() || omit.is_some_and(|j| j >= events.len()) { return Err("cursor"); }
    let mut active = CensusLive::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut at_start = None; let mut live = 0usize; let mut peak_active = 0; let mut methods = [0; 4];
    for (cursor, e) in events.iter().enumerate() {
        if cursor == start { at_start = Some(active.clone()); }
        if omit == Some(cursor) { continue; }
        if !e.completed { return Err("incomplete"); }
        match e.method {
            Method::Alloc | Method::Zeroed => {
                methods[usize::from(e.method == Method::Zeroed)] += 1;
                if e.pointer == 0 || e.generation == 0 || !seen.insert(e.generation)
                    || active.insert(e.pointer, (e.generation, e.size, e.align)).is_some() { return Err("birth"); }
                live = live.checked_add(e.size).ok_or("arithmetic")?;
            },
            Method::Realloc => {
                methods[2] += 1;
                if e.pointer == 0 || e.generation == 0
                    || active.remove(&e.old_pointer) != Some((e.predecessor, e.size, e.align))
                    || !seen.insert(e.generation) || e.in_place != (e.pointer == e.old_pointer)
                    || active.insert(e.pointer, (e.generation, e.new_size, e.align)).is_some() { return Err("realloc"); }
                live = live.checked_sub(e.size).and_then(|x| x.checked_add(e.new_size)).ok_or("arithmetic")?;
            },
            Method::Dealloc => {
                methods[3] += 1;
                if active.remove(&e.old_pointer) != Some((e.generation, e.size, e.align)) { return Err("death"); }
                live = live.checked_sub(e.size).ok_or("arithmetic")?;
            },
            Method::Empty => return Err("empty"),
        }
        if live != e.live_requested { return Err("live-total"); }
        peak_active = peak_active.max(active.len());
    }
    if start == events.len() { at_start = Some(active.clone()); }
    if !active.is_empty() || live != 0 { return Err("terminal"); }
    Ok(CensusReplay { at_start: at_start.ok_or("snapshot")?, peak_active, methods })
}

#[cfg(loom_c4_m2_link)]
fn census_report(recipe: &str, trace: &crate::c4_m2_allocator_probe::Trace) {
    use crate::c4_m2_allocator_probe::Method;
    let mut methods = [0usize; 5];
    for e in &trace.events { methods[match e.method { Method::Alloc=>0, Method::Zeroed=>1, Method::Realloc=>2, Method::Dealloc=>3, Method::Empty=>4 }] += 1; }
    println!("R11_TRACE recipe={recipe} completed={} methods={methods:?} event_capacity={} marker_capacity={} diagnostic_bytes={} flags={} live={} exported={} carry={} provider_joins=NOT_REACHED negatives=NOT_REACHED replay=NOT_REACHED",
        trace.events.len(), trace.events.capacity(), trace.markers.capacity(), trace.diagnostic_bytes, trace.flags,
        trace.live_requested, trace.exported_generations, trace.carry_in_generations);
    for m in &trace.markers { println!("R11_MARKER recipe={recipe} row={} cursor={}", m.row, m.event_cursor); }
    assert!(trace.diagnostic_bytes <= R11_DIAGNOSTIC_CEILING, "actual diagnostic-byte ceiling");
    assert_eq!((trace.flags, trace.live_requested, trace.exported_generations, trace.carry_in_generations), (0,0,0,0));
    for (row, cursor) in [("FINAL_BEGIN",0), ("FINAL_END",trace.events.len())] {
        let mut marks = trace.markers.iter().filter(|m| m.row == row);
        assert_eq!(marks.next().map(|m| m.event_cursor), Some(cursor));
        assert!(marks.next().is_none());
    }
}

#[cfg(loom_c4_m2_link)]
#[derive(Debug)]
struct PrefixPartition { covered_deaths: Vec<usize>, prior_deaths: Vec<usize> }

// Equality with independently replayed L0 is checked before any permission to
// classify a death. An extra or changed snapshot row is never used unchecked.
#[cfg(loom_c4_m2_link)]
fn prefix_partition(events: &[crate::c4_m2_allocator_probe::Event], n: usize,
    checked: &CensusLive, proposed: &CensusLive) -> Result<PrefixPartition, &'static str> {
    use crate::c4_m2_allocator_probe::Method;
    if checked != proposed { return Err("snapshot-consistency"); }
    let births = events.iter().filter(|e| matches!(e.method,Method::Alloc|Method::Zeroed)).collect::<Vec<_>>();
    if births.len() != n { return Err("birth-count"); }
    let mut active = checked.clone(); let mut born = std::collections::BTreeSet::new();
    let mut covered_deaths = Vec::new(); let mut prior_deaths = Vec::new();
    for (cursor,e) in events.iter().enumerate() {
        if !e.completed { return Err("prefix-incomplete"); }
        match e.method {
            Method::Alloc|Method::Zeroed => {
                if e.pointer == 0 || e.generation == 0 || !born.insert(e.generation)
                    || checked.values().any(|x|x.0 == e.generation)
                    || active.insert(e.pointer,(e.generation,e.size,e.align)).is_some() { return Err("prefix-birth"); }
            },
            Method::Dealloc => {
                if active.remove(&e.old_pointer) != Some((e.generation,e.size,e.align)) { return Err("prefix-death"); }
                if born.contains(&e.generation) { covered_deaths.push(cursor); }
                else if checked.get(&e.old_pointer) == Some(&(e.generation,e.size,e.align)) { prior_deaths.push(cursor); }
                else { return Err("prefix-death"); }
            },
            _ => return Err("prefix-method"),
        }
    }
    if covered_deaths.len() != n || active.values().any(|x|born.contains(&x.0)) { return Err("covered-release-deadline"); }
    if events.len() != 2*n + prior_deaths.len() { return Err("partition-count"); }
    Ok(PrefixPartition { covered_deaths, prior_deaths })
}

// R14: this borrowed snapshot must come from the completed, same-trace FINAL
// replay at `pool`. Membership is rejection, never a forward-storage allowance.
// One interval visit per event, at most one existing-map lookup per birth;
// checked scalar counters and static errors only. No additional heap request.
#[cfg(loom_c4_m2_link)]
fn r14_fit_retirement(events: &[crate::c4_m2_allocator_probe::Event], fit: usize,
    pool: usize, replay: &CensusReplay) -> Result<[usize; 3], &'static str> {
    use crate::c4_m2_allocator_probe::Method;
    if fit > pool || pool > events.len() { return Err("fit-cursor"); }
    let mut counts = [0usize; 3];
    for event in &events[fit..pool] {
        let slot = match event.method {
            Method::Alloc => 0, Method::Zeroed => 1, Method::Realloc => 2,
            _ => continue,
        };
        counts[slot] = counts[slot].checked_add(1).ok_or("fit-count")?;
        if replay.at_start.get(&event.pointer).is_some_and(|live| live.0 == event.generation) {
            return Err("fit-retirement-deadline");
        }
    }
    Ok(counts)
}

// Controls reconstruct their checked snapshot from each immutable mutated view.
// These fabricated histories qualify only the oracle, never a provider census.
#[cfg(loom_c4_m2_link)]
fn r14_control_check(events: &[crate::c4_m2_allocator_probe::Event],
    markers: &[(&str, usize)]) -> Result<[usize; 3], &'static str> {
    let position = |name: &str| -> Result<usize, &'static str> {
        let mut rows = markers.iter().filter(|m| m.0 == name);
        let cursor = rows.next().ok_or("control-marker")?.1;
        if rows.next().is_some() { return Err("control-marker"); }
        Ok(cursor)
    };
    let fit = position("R3_FIT_OK")?;
    let pool = position("R3_POOL_SITE0")?;
    if position("FINAL_BEGIN")? != 0 || position("FINAL_END")? != events.len()
        || fit > pool || pool > events.len() { return Err("control-order"); }
    let replay = census_replay(events, pool, None)?;
    r14_fit_retirement(events, fit, pool, &replay)
}

#[cfg(loom_c4_m2_link)]
fn r14_markers(fit: usize, pool: usize, end: usize) -> [(&'static str, usize); 4] {
    [("FINAL_BEGIN", 0), ("R3_FIT_OK", fit), ("R3_POOL_SITE0", pool), ("FINAL_END", end)]
}

#[cfg(loom_c4_m2_link)]
fn r14_chain() -> [crate::c4_m2_allocator_probe::Event; 4] {
    use crate::c4_m2_allocator_probe::{Event, Method};
    [Event { method: Method::Alloc, pointer: 4096, size: 8, align: 8,
        generation: 1, live_requested: 8, completed: true, ..Event::default() },
     Event { method: Method::Realloc, old_pointer: 4096, pointer: 8192,
        predecessor: 1, generation: 2, size: 8, new_size: 16, align: 8,
        live_requested: 16, completed: true, ..Event::default() },
     Event { method: Method::Realloc, old_pointer: 8192, pointer: 8192,
        predecessor: 2, generation: 3, size: 16, new_size: 24, align: 8,
        in_place: true, live_requested: 24, completed: true, ..Event::default() },
     Event { method: Method::Dealloc, old_pointer: 8192, generation: 3,
        size: 24, align: 8, completed: true, ..Event::default() }]
}

#[cfg(loom_c4_m2_link)]
#[test]
fn r14_fit_retirement_realloc_positive() {
    use crate::c4_m2_allocator_probe::Method;
    let chain = r14_chain();
    assert_eq!(r14_control_check(&chain, &r14_markers(0, 4, 4)), Ok([1, 0, 2]));
    // The original predicate rejects g1 although the moved realloc retires it;
    // g2 is then retired in-place. Both successors are checked by R14.
    assert!(!chain.iter().any(|e| e.method == Method::Dealloc
        && e.generation == chain[0].generation && e.old_pointer == chain[0].pointer));
    assert!(!chain.iter().any(|e| e.method == Method::Dealloc
        && e.generation == chain[1].generation && e.old_pointer == chain[1].pointer));
    let mut plain = [chain[0], chain[3]];
    plain[1].old_pointer = 4096; plain[1].generation = 1; plain[1].size = 8;
    assert_eq!(r14_control_check(&plain, &r14_markers(0, 2, 2)), Ok([1, 0, 0]));
    plain[0].method = Method::Zeroed;
    assert_eq!(r14_control_check(&plain, &r14_markers(0, 2, 2)), Ok([0, 1, 0]));
    assert_eq!(r14_control_check(&plain, &r14_markers(0, 0, 2)), Ok([0, 0, 0]));
    assert_eq!(r14_control_check(&[], &r14_markers(0, 0, 0)), Ok([0, 0, 0]));
    println!("R14_CONTROL realloc_positive moved=PASS in_place=PASS alloc=PASS zeroed=PASS empty=PASS");
}

#[cfg(loom_c4_m2_link)]
#[test]
fn r14_fit_retirement_deadline_negatives() {
    use crate::c4_m2_allocator_probe::{Event, Method};
    let chain = r14_chain();
    // Full FINAL replay succeeds in both cases, but the exact pool deadline fails.
    assert!(census_replay(&chain, 1, None).is_ok());
    assert_eq!(r14_control_check(&chain, &r14_markers(0, 1, 4)), Err("fit-retirement-deadline"));
    assert!(census_replay(&chain, 3, None).is_ok());
    assert_eq!(r14_control_check(&chain, &r14_markers(0, 3, 4)), Err("fit-retirement-deadline"));
    let mut separate = [chain[0], chain[0], chain[3], chain[3]];
    separate[0].generation = 9;
    separate[1].pointer = 8192; separate[1].generation = 10; separate[1].live_requested = 16;
    separate[2] = Event { method: Method::Dealloc, old_pointer: 8192, generation: 10,
        size: 8, align: 8, live_requested: 8, completed: true, ..Event::default() };
    separate[3] = Event { method: Method::Dealloc, old_pointer: 4096, generation: 9,
        size: 8, align: 8, completed: true, ..Event::default() };
    assert_eq!(r14_control_check(&separate, &r14_markers(1, 3, 4)), Ok([1, 0, 0]));
    // Retiring only the pre-fit generation cannot credit the distinct fit birth.
    let mut crossed = separate;
    crossed.swap(2, 3); crossed[2].live_requested = 8; crossed[3].live_requested = 0;
    assert!(census_replay(&crossed, 3, None).is_ok());
    assert_eq!(r14_control_check(&crossed, &r14_markers(1, 3, 4)), Err("fit-retirement-deadline"));
    // Pointer reuse with a fresh generation never resurrects the retired one.
    let reused = [separate[0], separate[3], Event { generation: 10, ..separate[0] },
        Event { generation: 10, ..separate[3] }];
    assert_eq!(r14_control_check(&reused, &r14_markers(0, 4, 4)), Ok([2, 0, 0]));
    assert_eq!(r14_control_check(&reused, &r14_markers(0, 3, 4)), Err("fit-retirement-deadline"));
    assert_eq!(r14_control_check(&chain, &r14_markers(2, 1, 4)), Err("control-order"));
    assert_eq!(r14_control_check(&chain, &r14_markers(0, 5, 4)), Err("control-order"));
    let duplicate = [("FINAL_BEGIN", 0), ("R3_FIT_OK", 0), ("R3_POOL_SITE0", 4),
        ("R3_POOL_SITE0", 4), ("FINAL_END", 4)];
    assert_eq!(r14_control_check(&chain, &duplicate), Err("control-marker"));
    assert_eq!(r14_control_check(&chain, &[("FINAL_BEGIN", 0), ("R3_FIT_OK", 0), ("FINAL_END", 4)]), Err("control-marker"));
    println!("R14_CONTROL deadline_negatives late_death=fit-retirement-deadline successor=fit-retirement-deadline prefit=PASS crossed=fit-retirement-deadline reuse=PASS markers=PASS");
}

#[cfg(loom_c4_m2_link)]
#[test]
fn r14_fit_retirement_replay_negatives() {
    let base = r14_chain();
    for (case, expected) in [(0, "realloc"), (1, "realloc"), (2, "realloc"),
        (3, "realloc"), (4, "realloc"), (5, "live-total"), (6, "death"),
        (7, "birth"), (8, "incomplete")] {
        let mut changed = base;
        match case {
            0 => changed[1].predecessor = 99,
            1 => changed[1].old_pointer = 123,
            2 => changed[1].size = 7,
            3 => changed[1].align = 4,
            4 => changed[1].in_place = true,
            5 => changed[1].live_requested = 15,
            6 => changed[3].generation = 2,
            7 => { changed[1] = changed[0]; },
            8 => changed[0].completed = false,
            _ => unreachable!(),
        }
        // Fresh full replay for each mutation; no positive's snapshot reused.
        assert_eq!(r14_control_check(&changed, &r14_markers(0, 4, 4)), Err(expected), "case {case}");
    }
    let missing = [base[0], base[2], base[3]];
    assert_eq!(r14_control_check(&missing, &r14_markers(0, 3, 3)), Err("realloc"));
    let duplicate = [base[0], base[1], base[2], base[3], base[3]];
    assert_eq!(r14_control_check(&duplicate, &r14_markers(0, 5, 5)), Err("death"));
    let resurrected = [base[0], base[1], base[2], base[3], base[0]];
    assert_eq!(r14_control_check(&resurrected, &r14_markers(0, 5, 5)), Err("birth"));
    assert_eq!(r14_control_check(&base[..3], &r14_markers(0, 3, 3)), Err("terminal"));
    println!("R14_CONTROL replay_negatives mutations=9 missing=realloc duplicate=death resurrection=birth final_leak=terminal");
}

#[cfg(loom_c4_m2_link)]
fn census(module:&LirModule,task:&[i64;4],q:i64,steps:u64,depth:u32,fault:Option<P0S2SourceFault>,expected_survivors:usize) {
    use crate::c4_m2_allocator_probe::Method;
    // Warm-up is a separate complete interpreter lifetime, outside this window.
    {let (mut warm,entry,env)=initialized(module,2);let result=warm.execute_with_p0_s2_tasks(entry,&[env.clone(),RuntimeValue::I64(4)],exact_profile(module),&[&[11,23,37,41],&[4]]).unwrap();drop(result);warm.release_root(&env).unwrap();warm.finish().unwrap();}
    let profile=exact_profile(module);
    let mut i=Interpreter::validate_with_limits(module,InterpreterLimits{max_steps:steps,max_call_depth:depth}).unwrap();
    let root=module.private_p0_s1.as_ref().unwrap().roots()[0];
    let recipe=format!("legacy-task={task:?}-q={q}-steps={steps}-depth={depth}-fault={fault:?}");
    let mut session=census_session(&recipe);
    let r13_record_start=std::time::Instant::now();
    let guard=session.arm().expect("one serial author census");
    scan_marker("FINAL_BEGIN");
    let initialized=i.initialize_p0_s1_root(root,P0S1Profile{root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1});
    let mut source_ok=false;let mut host_ok=false;let mut survivors=0;let mut returned=0;let mut returned_pointer=0;
    if let Ok(values)=initialized {
        if let [RuntimeValue::Function(entry),env @ RuntimeValue::Environment(_)]=values.as_slice() {
            scan_marker("INIT_END");i.p0_s2_source_fault=fault;
            let result=i.execute_with_p0_s2_tasks(*entry,&[env.clone(),RuntimeValue::I64(4)],profile,&[task,&[q]]);
            scan_marker("ENTRY_RETURN");
            source_ok=result.is_ok();
            if let Ok(ref words)=result {returned=words.len();returned_pointer=words.as_ptr() as usize;}
            drop(result);
            let released=i.release_root(env);host_ok=released.is_ok();drop(released);
            let finished=i.finish();
            if let Err(FinishError::LeakedHeapObjects(ref handles))=finished {survivors=handles.len();}
            else {host_ok&=finished.is_ok();}
            drop(finished);
        }
        drop(values);
    }
    // The complete validated Interpreter/report predates the armed window.
    // Take out only its four covered tables, including deliberate survivors.
    let tables=(std::mem::take(&mut i.heap.environments),std::mem::take(&mut i.ownership_events),
        std::mem::take(&mut i.live_root_tokens),std::mem::take(&mut i.static_environments));
    drop(tables);scan_marker("FINAL_END");drop(guard);
    let trace=session.into_trace_unreported();
    r13_diagnostic::phase(&recipe,"record_extract",r13_record_start);
    let r13_report_start=std::time::Instant::now();
    r13_diagnostic::report(&recipe,&trace);
    census_report(&recipe,&trace);
    r13_diagnostic::phase(&recipe,"digest_report",r13_report_start);
    assert_eq!(trace.flags,0);assert_eq!(trace.live_requested,0);assert_eq!(trace.exported_generations,0);assert_eq!(trace.carry_in_generations,0);
    assert!(host_ok);assert_eq!(survivors,expected_survivors);
    let position=|name:&str| {
        let rows=trace.markers.iter().filter(|m|m.row==name).collect::<Vec<_>>();assert_eq!(rows.len(),1,"marker {name}");rows[0].event_cursor
    };
    let births=|lo:usize,hi:usize|trace.events[lo..hi].iter().filter(|e|matches!(e.method,Method::Alloc|Method::Zeroed|Method::Realloc)).count();
    let start=position("R3_POOL_SITE0");
    let r13_replay_start=std::time::Instant::now();
    let replay=census_replay(&trace.events,start,None).expect("complete FINAL replay");
    r13_diagnostic::phase(&recipe,"complete_replay",r13_replay_start);
    r13_diagnostic::checked_l0(&replay.at_start);
    let r13_predicate_start=std::time::Instant::now();
    if matches!(fault,Some(P0S2SourceFault::ScanPool{site:10,after:true})) {
        assert!(!source_ok);assert_eq!(i.p0_scan_pool_trace.acquired,11);assert_eq!(i.p0_scan_pool_trace.released,11);
        let returned=position("R3_PREP_CLEANUP_END");
        assert!(start<=returned && returned<=position("ENTRY_RETURN") && position("ENTRY_RETURN")<=position("FINAL_END"));
        for name in ["R3_B1","R3_ACQ_END","R3_RUN_BEGIN","R3_RUN_END","R3_FINISH_END"] {assert!(!trace.markers.iter().any(|m|m.row==name));}
        assert_eq!(births(start,returned),11);
        let partition=prefix_partition(&trace.events[start..returned],11,&replay.at_start,&replay.at_start).expect("legacy exact prefix partition");
        assert_eq!(partition.covered_deaths.len(),11);
        println!("R11_PARTITION recipe={recipe} n=11 k={} joins=PASS",partition.prior_deaths.len());
        assert!(!trace.events[start..returned].iter().any(|e|e.method==Method::Realloc));
        // Join the whole failed acquisition interval, before entry returns.
        for row in i.p0_scan_pool_trace.records.iter().take(11) {
            let actual=trace.events[start..returned].iter().filter(|e|e.pointer==row.identity && matches!(e.method,Method::Alloc|Method::Zeroed)).collect::<Vec<_>>();assert_eq!(actual.len(),1);assert_eq!(actual[0].size,row.requested);
            assert_eq!(trace.events[start..returned].iter().filter(|e|e.old_pointer==row.identity && e.generation==actual[0].generation && e.method==Method::Dealloc).count(),1);
        }
    } else {
        let fit=position("R3_FIT_OK");let b1=position("R3_B1");let acquired=position("R3_ACQ_END");let run=position("R3_RUN_BEGIN");let end=position("R3_RUN_END");let finish=position("R3_FINISH_END");
        assert!(fit<=start && start<=b1 && b1<=acquired && acquired<=run && run<=end && end<=finish);
        if depth==2 {assert_eq!(births(start,b1),22);} assert_eq!(births(b1,acquired),0);assert_eq!(births(acquired,run),0);assert_eq!(births(run,end),0);assert_eq!(births(end,finish),0);
        assert!(!trace.events[start..finish].iter().any(|e|e.method==Method::Realloc));
        if depth==2 {
        use std::alloc::Layout;
        use super::scan_storage::BufferSlot;
        let layout=|l:Layout|(l.size(),l.align());
        let plans=module.functions.values().flat_map(|f|f.instructions.values()).filter_map(|r|match r.operation {Instruction::MakeEnvironment{plan,..}=>Some(plan.as_u32() as usize+1),_=>None}).max().unwrap().max(4);
        let expected=[
            layout(Layout::array::<Option<InterpreterFrame>>(2).unwrap()),
            layout(Layout::array::<Option<RuntimeValue>>(126).unwrap()),
            layout(Layout::array::<Option<ValueId>>(28).unwrap()),
            layout(Layout::array::<Option<RuntimeValue>>(126).unwrap()),
            layout(Layout::array::<Option<ValueId>>(28).unwrap()),
            layout(Layout::array::<BufferSlot>(2).unwrap()),
            layout(Layout::array::<RuntimeValue>(6).unwrap()),
            layout(Layout::array::<RuntimeValue>(6).unwrap()),
            layout(Layout::array::<BufferSlot>(2).unwrap()),
            layout(Layout::array::<RuntimeValue>(5).unwrap()),
            layout(Layout::array::<RuntimeValue>(5).unwrap()),
            layout(Layout::array::<EnvironmentObject>(3).unwrap()),
            layout(Layout::array::<OwnershipEvent>(12).unwrap()),
            layout(Layout::array::<EnvironmentHandle>(2).unwrap()),
            layout(Layout::array::<Option<EnvironmentHandle>>(plans).unwrap()),
            layout(Layout::array::<RuntimeValue>(1).unwrap()),
            layout(Layout::array::<RuntimeValue>(1).unwrap()),
            layout(Layout::array::<RuntimeValue>(5).unwrap()),
            (96,8),(32,8),(8,8),(32,8),
        ];
        let covered=trace.events[start..b1].iter().filter(|e|matches!(e.method,Method::Alloc|Method::Zeroed)).collect::<Vec<_>>();
        for (index,(e,wanted)) in covered.iter().zip(expected).enumerate() {
            assert_eq!((e.size,e.align),wanted,"canonical acquisition {index}");
            assert_eq!(e.method,if index==18 {Method::Zeroed}else{Method::Alloc});
            if index<11 {assert_eq!(e.pointer,i.p0_scan_pool_trace.records[index].identity);}
        }
        let remaining=covered.iter().enumerate().filter_map(|(index,e)| {
            let freed=trace.events[start..finish].iter().any(|f|f.method==Method::Dealloc && f.generation==e.generation);
            (!freed).then_some(index)
        }).collect::<Vec<_>>();
        let mut expected_remaining=vec![11,12,13,14];
        if source_ok {expected_remaining.insert(0,9);}
        if expected_survivors!=0 {assert_eq!(expected_survivors,2);expected_remaining.extend([15,16]);}
        assert_eq!(remaining,expected_remaining,"covered generations at W-FINISH end");
        println!("R3_FREES run={:?} finish={:?}",trace.events[run..end].iter().map(|e|(e.method,e.size,e.align,covered.iter().position(|b|b.generation==e.generation))).collect::<Vec<_>>(),trace.events[end..finish].iter().map(|e|(e.method,e.size,e.align,covered.iter().position(|b|b.generation==e.generation))).collect::<Vec<_>>());
        } // R8: depth-one keeps W-RUN/W-FINAL, no depth-two layouts or indices.
        let r14_births = r14_fit_retirement(&trace.events, fit, start, &replay)
            .expect("fit generations retired before pool start");
        println!("R14_FIT_RETIREMENT visits={} births={r14_births:?} checked_pool_live={} heap_request=0",
            start - fit, replay.at_start.len());
        if source_ok {assert_eq!(returned,5);assert_eq!(returned_pointer,i.p0_scan_pool_trace.records[9].identity);}
        println!("R3_CENSUS q={q} source_ok={source_ok} peak={} prep_peak={} acquisition_births={} depth={depth} events={}",trace.peak_requested,trace.events[position("INIT_END")..fit].iter().map(|e|e.live_requested).max().unwrap_or(0),births(start,b1),trace.events.len());
    }
    r13_diagnostic::phase(&recipe,"remaining_predicates",r13_predicate_start);
    println!("R11_FINAL recipe={recipe} events={} peak_active={} methods={:?} prewindow_live={} replay=PASS joins=PASS negatives=NOT_APPLICABLE",trace.events.len(),replay.peak_active,replay.methods,replay.at_start.len());
    drop(i);
}
#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r3_census_q4_full_horizon() {census(&module(),&[11,23,37,41],4,10_000,2,None,0);}
#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r3_census_failure_edges() {
    let module=module();
    census(&module,&[11,9_223_372_036_854_775_800,37,41],2,10_000,2,None,0);
    census(&module,&[i64::MAX,0,0,0],2,10_000,2,None,0);
    let (initial,steps)=path(&module,2);let a=association(&module);
    let (cut,_)=steps.iter().enumerate().find(|(_,s)|s.function==a.scan && s.writes==1 && s.owner==Some(5)).unwrap();
    census(&module,&[11,23,37,41],2,initial+cut as u64,2,None,0);
    let (cut,_)=steps.iter().enumerate().find(|(_,s)|s.function==a.entry && matches!(s.site,FailureSite::Instruction{instruction,..} if matches!(module.functions[a.entry].instructions[instruction].operation,Instruction::CallIndirect{..})) && s.writes==2).unwrap();
    census(&module,&[11,23,37,41],2,initial+cut as u64,2,None,0);
    census(&module,&[11,23,37,41],2,10_000,1,None,0);
    census(&module,&[11,9_223_372_036_854_775_800,37,41],2,10_000,2,Some(P0S2SourceFault::KeepConsumedArgument{calls:1}),2);
    census(&module,&[11,23,37,41],2,10_000,2,Some(P0S2SourceFault::ScanPool{site:10,after:true}),0);
    census(&module,&[11,23,37,41],2,10_000,2,Some(P0S2SourceFault::KeepConsumedArgument{calls:1}),2);
}


fn environment_releases(result:&Outcome)->Vec<EnvironmentHandle> {
    result.trace.events.iter().flatten().filter_map(|e|if let ScanReleaseEvent::Environment{handle,..}=e {Some(*handle)}else{None}).collect()
}
#[test]
fn scan_r3_initializer_and_release_boundary_cuts() {
    use crate::lir::types::p0_s2::P0S2Failure as F;
    let module=module();let a=association(&module);let (initial,steps)=path(&module,2);
    let scan_initializer=a.initializers[1].initializer;
    let cut=steps.iter().position(|s|s.function==scan_initializer && matches!(s.site,FailureSite::Terminator{..})).unwrap();
    let result=run(&module,2,&[11,23,37,41],initial+cut as u64,None);
    assert_eq!(result.first,Some(F::InterpreterWork));assert_eq!(result.roots,(2,2,0));assert!(result.survivors.is_empty());
    assert_eq!(environment_releases(&result),vec![EnvironmentHandle::from_u32(1),EnvironmentHandle::from_u32(2)]);
    assert!(result.trace.events.iter().flatten().all(|e|!matches!(e,ScanReleaseEvent::Frame{dropped:true,..})));
    let releases=steps.iter().enumerate().filter(|(_,s)|s.function==a.entry && matches!(s.site,FailureSite::Instruction{instruction,..} if matches!(module.functions[a.entry].instructions[instruction].operation,Instruction::Release{..}))).collect::<Vec<_>>();
    assert_eq!(releases.len(),2);
    let result=run(&module,2,&[11,23,37,41],initial+releases[1].0 as u64,None);
    assert_eq!(result.first,Some(F::InterpreterWork));assert_eq!(result.roots,(3,3,0));assert!(result.survivors.is_empty());
    assert_eq!(environment_releases(&result),vec![EnvironmentHandle::from_u32(2)]);
    assert_eq!(result.word_releases,[(1,1),(1,1)]);
    assert!(result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::Cleanup{function,pre:true,completed:true,tokens,..} if *function==a.entry && tokens[0].is_none())));
    let result=run(&module,2,&[11,23,37,41],10_000,Some(P0S2SourceFault::InitializerReturn{initializer:a.initializers[0].initializer,field:InitializerReturnFault::WrongCode}));
    assert_eq!(result.first,Some(F::InterpreterPlanNonpass));assert_eq!(result.roots,(2,2,0));assert!(result.survivors.is_empty());
    assert_eq!(environment_releases(&result),vec![EnvironmentHandle::from_u32(2)]);
    assert!(result.trace.events.iter().flatten().any(|e|matches!(e,ScanReleaseEvent::Initializer{function,clause:2,..} if *function==a.initializers[0].initializer)));
    assert!(result.trace.events.iter().flatten().all(|e|!matches!(e,ScanReleaseEvent::Frame{dropped:true,..})));
}

#[cfg(loom_c4_m2_link)]
#[derive(Clone, Copy, Debug)]
enum PreparationPrefixFault { Pool{site:u8,after:bool}, TableStore{site:u8,after:bool}, Word{site:u8,after:bool} }
#[cfg(loom_c4_m2_link)]
impl PreparationPrefixFault {
    fn births(self)->usize {
        let (j,after)=match self {
            Self::Pool{site,after}=>(usize::from(site),after),
            Self::TableStore{site,after}=>(if site<=3 {11+usize::from(site)} else {13+usize::from(site)},after),
            Self::Word{site,after}=>(match site {0=>15,1=>16,4=>17,_=>unreachable!()},after),
        };j+usize::from(after)
    }
}
#[cfg(loom_c4_m2_link)]
fn prefix_provider_complete(events:&[crate::c4_m2_allocator_probe::Event], expected:&[(usize,usize);22],
    n:usize,pool:&P0ScanPoolTrace,release:&P0ScanReleaseTrace,prefix:&P0S2PrefixTrace,words:&P0S2PrefixTrace,local:bool,
    checked:&CensusLive,proposed:&CensusLive)->Result<PrefixPartition, &'static str> {
    use crate::c4_m2_allocator_probe::Method;
    if !prefix_records_match(pool,release,prefix,words,n,local) {return Err("C-records");}
    let partition=prefix_partition(events,n,checked,proposed)?;
    let births=events.iter().enumerate().filter(|(_,e)|matches!(e.method,Method::Alloc|Method::Zeroed)).collect::<Vec<_>>();
    if births.len()!=n || events.iter().any(|e|!e.completed || !matches!(e.method,Method::Alloc|Method::Zeroed|Method::Dealloc)) {return Err("covered-birth-or-join");}
    for (index,(birth_cursor,birth)) in births.iter().enumerate() {
        if (birth.size,birth.align)!=expected[index] || birth.pointer==0 || birth.generation==0
            || birth.method!=if index==18 {Method::Zeroed} else {Method::Alloc} {return Err("covered-birth-or-join");}
        if births.iter().filter(|(_,b)|b.generation==birth.generation).count()!=1 {return Err("covered-birth-or-join");}
        let pointer=match index {
            0..=10=>pool.records[index].identity,
            11..=14=>prefix.records[index-11].identity,
            15..=16=>words.records[index-15].identity,
            17=>words.records[4].identity,
            18..=21=>prefix.records[index-13].identity,
            _=>return Err("covered-birth-or-join"),
        };
        if pointer!=birth.pointer {return Err("covered-birth-or-join");}
        if events.iter().enumerate().filter(|(cursor,e)|e.method==Method::Dealloc && e.old_pointer==birth.pointer && e.generation==birth.generation
            && e.size==birth.size && e.align==birth.align && *cursor>*birth_cursor).count()!=1 {return Err("covered-birth-or-join");}
    }
    Ok(partition)
}

#[cfg(loom_c4_m2_link)]
fn census_preparation_prefix(module:&LirModule, fault:PreparationPrefixFault) {
    use crate::lir::types::{P0S1Failure as F,p0_s2::P0S2Failure};
    // Warm-up, validation and session allocation are disarmed. The original
    // Interpreter/report must survive FINAL; only tables born within it drop.
    {let (mut warm,entry,env)=initialized(module,2);let result=warm.execute_with_p0_s2_tasks(entry,&[env.clone(),RuntimeValue::I64(4)],exact_profile(module),&[&[11,23,37,41],&[4]]).unwrap();drop(result);warm.release_root(&env).unwrap();warm.finish().unwrap();}
    let profile=exact_profile(module);
    let mut i=Interpreter::validate_with_limits(module,InterpreterLimits{max_steps:10_000,max_call_depth:2}).unwrap();
    let root=module.private_p0_s1.as_ref().unwrap().roots()[0];
    let recipe=format!("prefix-{fault:?}");
    let mut session=census_session(&recipe);
    let mut refusal=false;let mut caller_ok=false;let mut receipt_ok=false;let mut host_ok=false;
    let r13_record_start=std::time::Instant::now();
    let guard=session.arm().expect("serial prefix census");scan_marker("FINAL_BEGIN");
    let initialized=i.initialize_p0_s1_root(root,P0S1Profile{root_records:1,setup_request_bytes:1024,payload_request_bytes:0,initialization_words:0,terminal_records:1});
    if let Ok(values)=initialized {
        if let [RuntimeValue::Function(entry),env @ RuntimeValue::Environment(_)]=values.as_slice() {
            scan_marker("INIT_END");
            // Fixed snapshots only while armed: no caller Vec clone.
            let receipt=i.p0_s1_receipt();let event=i.ownership_events.first().cloned();let token=i.live_root_tokens.first().copied();
            let tables=(i.heap.environments.len(),i.heap.environments.as_values_slice().as_ptr() as usize,
                i.ownership_events.as_ptr() as usize,i.live_root_tokens.as_ptr() as usize,i.static_environments.as_values_slice().as_ptr() as usize);
            match fault {
                PreparationPrefixFault::Pool{site,after}=>i.p0_s2_source_fault=Some(P0S2SourceFault::ScanPool{site,after}),
                PreparationPrefixFault::TableStore{site,after}=>i.p0_s2_source_fault=Some(P0S2SourceFault::Acquisition{site,after}),
                PreparationPrefixFault::Word{site,after}=>i.p0_l1_loop_fault=Some(P0L1LoopFault::Words{site,after}),
            }
            let result=i.execute_with_p0_s2_tasks(*entry,&[env.clone(),RuntimeValue::I64(4)],profile,&[&[11,23,37,41],&[4]]);
            scan_marker("ENTRY_RETURN");
            refusal=result.is_err() && i.p0_s2_first_failure==Some(P0S2Failure::Store(F::Allocation)) && !i.p0_s2_source_trace.source_entered;
            caller_ok=i.ownership_events.len()==1 && i.ownership_events.first()==event.as_ref()
                && i.live_root_tokens.len()==1 && i.live_root_tokens.first().copied()==token
                && tables==(i.heap.environments.len(),i.heap.environments.as_values_slice().as_ptr() as usize,
                    i.ownership_events.as_ptr() as usize,i.live_root_tokens.as_ptr() as usize,i.static_environments.as_values_slice().as_ptr() as usize);
            receipt_ok=if matches!(fault,PreparationPrefixFault::TableStore{site:6..=8,..}) {
                i.p0_s1_receipt().is_some_and(|r|(r.published_roots,r.released_roots,r.live_roots)==(0,0,0))
            } else {i.p0_s1_receipt()==receipt};
            drop(result);
            let released=i.release_root(env);host_ok=released.is_ok();drop(released);
            let finished=i.finish();host_ok&=finished.is_ok();drop(finished);
        }
        drop(values);
    }
    let tables=(std::mem::take(&mut i.heap.environments),std::mem::take(&mut i.ownership_events),
        std::mem::take(&mut i.live_root_tokens),std::mem::take(&mut i.static_environments));
    drop(tables);scan_marker("FINAL_END");drop(guard);
    let trace=session.into_trace_unreported();
    r13_diagnostic::phase(&recipe,"record_extract",r13_record_start);
    let r13_report_start=std::time::Instant::now();
    r13_diagnostic::report(&recipe,&trace);
    census_report(&recipe,&trace);
    r13_diagnostic::phase(&recipe,"digest_report",r13_report_start);
    assert!(refusal && caller_ok && receipt_ok && host_ok,"prefix {fault:?}: refusal={refusal} caller={caller_ok} receipt={receipt_ok} host={host_ok}");
    assert_eq!((trace.flags,trace.live_requested,trace.exported_generations,trace.carry_in_generations),(0,0,0,0));
    let position=|name:&str| {let rows=trace.markers.iter().filter(|m|m.row==name).collect::<Vec<_>>();assert_eq!(rows.len(),1,"{fault:?} marker {name}");rows[0].event_cursor};
    let start=position("R3_POOL_SITE0");let end=position("R3_PREP_CLEANUP_END");
    assert!(start<=end && end<=position("ENTRY_RETURN") && position("ENTRY_RETURN")<=position("FINAL_END"));
    for name in ["R3_B1","R3_ACQ_END","R3_RUN_BEGIN","R3_RUN_END","R3_FINISH_END"] {assert!(!trace.markers.iter().any(|m|m.row==name),"{fault:?} unexpected {name}");}
    use std::alloc::Layout;use super::scan_storage::BufferSlot;
    let layout=|l:Layout|(l.size(),l.align());
    let plans=module.functions.values().flat_map(|f|f.instructions.values()).filter_map(|r|match r.operation {Instruction::MakeEnvironment{plan,..}=>Some(plan.as_u32() as usize+1),_=>None}).max().unwrap().max(4);
    let expected=[
        layout(Layout::array::<Option<InterpreterFrame>>(2).unwrap()),
        layout(Layout::array::<Option<RuntimeValue>>(126).unwrap()),layout(Layout::array::<Option<ValueId>>(28).unwrap()),
        layout(Layout::array::<Option<RuntimeValue>>(126).unwrap()),layout(Layout::array::<Option<ValueId>>(28).unwrap()),
        layout(Layout::array::<BufferSlot>(2).unwrap()),layout(Layout::array::<RuntimeValue>(6).unwrap()),layout(Layout::array::<RuntimeValue>(6).unwrap()),
        layout(Layout::array::<BufferSlot>(2).unwrap()),layout(Layout::array::<RuntimeValue>(5).unwrap()),layout(Layout::array::<RuntimeValue>(5).unwrap()),
        layout(Layout::array::<EnvironmentObject>(3).unwrap()),layout(Layout::array::<OwnershipEvent>(12).unwrap()),
        layout(Layout::array::<EnvironmentHandle>(2).unwrap()),layout(Layout::array::<Option<EnvironmentHandle>>(plans).unwrap()),
        layout(Layout::array::<RuntimeValue>(1).unwrap()),layout(Layout::array::<RuntimeValue>(1).unwrap()),layout(Layout::array::<RuntimeValue>(5).unwrap()),
        (96,8),(32,8),(8,8),(32,8),
    ];
    let n=fault.births();let local=!matches!(fault,PreparationPrefixFault::Pool{..});
    let r13_replay_start=std::time::Instant::now();
    let replay=census_replay(&trace.events,start,None).expect("complete FINAL replay");
    r13_diagnostic::phase(&recipe,"complete_replay",r13_replay_start);
    r13_diagnostic::checked_l0(&replay.at_start);
    let r13_predicate_start=std::time::Instant::now();
    let events=&trace.events[start..end];
    let accepts=|events:&[_],pool:&P0ScanPoolTrace,proposed:&CensusLive|prefix_provider_complete(events,&expected,n,pool,&i.p0_scan_release_trace,&i.p0_s2_source_trace.prefix,&i.p0_l1_loop_trace.words,local,&replay.at_start,proposed);
    let partition=accepts(events,&i.p0_scan_pool_trace,&replay.at_start).expect("real provider prefix");
    let deaths=&partition.covered_deaths;
    assert_eq!(deaths.len(),n);
    // Sparse/prefix-only data mutations after the untouched provider positive.
    // The n covered deaths exclude every checked pre-window-live death.
    for &j in deaths {
        let mut masked=events.to_vec();masked.remove(j);
        assert_eq!(accepts(&masked,&i.p0_scan_pool_trace,&replay.at_start).unwrap_err(),"covered-release-deadline");
    }
    if let Some(&j)=deaths.first() {
        let mut duplicate=events.to_vec();duplicate.push(events[j]);
        assert_eq!(accepts(&duplicate,&i.p0_scan_pool_trace,&replay.at_start).unwrap_err(),"prefix-death");
        let mut wrong=events.to_vec();wrong[j].generation^=1;
        assert_eq!(accepts(&wrong,&i.p0_scan_pool_trace,&replay.at_start).unwrap_err(),"prefix-death");
        let mut pool=i.p0_scan_pool_trace;pool.records[0].released_identity=0;
        assert_eq!(accepts(events,&pool,&replay.at_start).unwrap_err(),"C-records");
        pool=i.p0_scan_pool_trace;pool.records[0].released_identity^=1;
        assert_eq!(accepts(events,&pool,&replay.at_start).unwrap_err(),"C-records");
    }
    let mut fabricated=replay.at_start.clone();
    assert!(fabricated.insert(0,(u64::MAX,1,1)).is_none());
    assert_eq!(accepts(events,&i.p0_scan_pool_trace,&fabricated).unwrap_err(),"snapshot-consistency");
    let mut prior_mutations=0;
    if let Some(&j)=partition.prior_deaths.first() {
        let mut wrong=events.to_vec();wrong[j].generation^=1;
        assert_eq!(accepts(&wrong,&i.p0_scan_pool_trace,&replay.at_start).unwrap_err(),"prefix-death");
        wrong=events.to_vec();wrong[j].size^=1;
        assert_eq!(accepts(&wrong,&i.p0_scan_pool_trace,&replay.at_start).unwrap_err(),"prefix-death");
        // Keep all original cursors and omit just this actual provider death.
        // Its nonzero requested-byte change makes the next reported live total
        // disagree (or FINAL stays nonempty if it is the last event).
        let rejected=census_replay(&trace.events,start,Some(start+j)).unwrap_err();
        assert!(matches!(rejected,"live-total"|"birth"|"death"|"realloc"|"terminal"),"full replay omission: {rejected}");
        println!("R11_PRIOR_NEGATIVE recipe={recipe} original_cursor={} rejected={rejected}",start+j);
        prior_mutations=3;
    }
    println!("R11_PARTITION recipe={recipe} n={n} k={} joins=PASS covered_omissions={} covered_other={} snapshot_negative=PASS prior_negatives={} prior_status={}",partition.prior_deaths.len(),deaths.len(),if n>0 {4}else{0},prior_mutations,if prior_mutations>0 {"PASS"}else{"NOT_REACHED"});
    r13_diagnostic::phase(&recipe,"remaining_predicates",r13_predicate_start);
    println!("R11_FINAL recipe={recipe} events={} peak_active={} methods={:?} prewindow_live={} replay=PASS joins=PASS negatives=PASS",trace.events.len(),replay.peak_active,replay.methods,replay.at_start.len());
    drop(i);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r3_census_preparation_prefixes() {
    let module=module();let mut cases=0;
    for site in 0..11 {for after in [false,true] {census_preparation_prefix(&module,PreparationPrefixFault::Pool{site,after});cases+=1;}}
    for site in [0,1,2,3,5,6,7,8] {for after in [false,true] {census_preparation_prefix(&module,PreparationPrefixFault::TableStore{site,after});cases+=1;}}
    for site in [0,1,4] {for after in [false,true] {census_preparation_prefix(&module,PreparationPrefixFault::Word{site,after});cases+=1;}}
    assert_eq!(cases,44);println!("R10_PREFIX_CASES {cases} PASS");
}

// R13 is diagnostic publication only. Every native predicate still reads the
// complete original Trace. This commitment is not lossless pre-window evidence.
#[cfg(loom_c4_m2_link)]
mod r13_diagnostic {
    use crate::c4_m2_allocator_probe::{Event, Marker, Method, Session, Trace};
    use std::io::{self, Write};

    const STRING_LIMIT: usize = 256;
    const OUTPUT_LIMIT: usize = 1_048_576;
    // Conservative explicit scalar/array inventory, not a whole-stack/RSS bound:
    // state + schedule + working words + scalar temporaries + canonical fields
    // + returned digest + hex + formatting counters. No canonical/event clone.
    const AUXILIARY_BYTES: usize = std::mem::size_of::<Sha256>() + 256 + 32 + 128 + 72 + 32 + 64 + 128;
    const _: () = assert!(AUXILIARY_BYTES <= 1024);

    struct Sha256 { state: [u32; 8], block: [u8; 64], used: usize, bytes: u64 }
    impl Sha256 {
        fn new() -> Self { Self { state: [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19], block: [0;64], used: 0, bytes: 0 } }
        fn update(&mut self, mut input: &[u8]) {
            self.bytes = self.bytes.checked_add(u64::try_from(input.len()).expect("R13 hash input width")).expect("R13 hash length overflow");
            while !input.is_empty() {
                let n = (64-self.used).min(input.len());
                self.block[self.used..self.used+n].copy_from_slice(&input[..n]);
                self.used += n; input = &input[n..];
                if self.used == 64 { self.compress(); self.used = 0; }
            }
        }
        fn compress(&mut self) {
            static K: [u32;64] = [
                0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
                0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
                0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
                0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
                0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
                0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
                0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
                0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
            let mut w = [0u32;64];
            for (i, v) in w[..16].iter_mut().enumerate() { *v = u32::from_be_bytes(self.block[i*4..i*4+4].try_into().unwrap()); }
            for j in 16..64 {
                let a=w[j-15];let b=w[j-2];
                let s0=a.rotate_right(7)^a.rotate_right(18)^(a>>3);
                let s1=b.rotate_right(17)^b.rotate_right(19)^(b>>10);
                w[j]=w[j-16].wrapping_add(s0).wrapping_add(w[j-7]).wrapping_add(s1);
            }
            let [mut a,mut b,mut c,mut d,mut e,mut f,mut g,mut h]=self.state;
            for j in 0..64 {
                let s1=e.rotate_right(6)^e.rotate_right(11)^e.rotate_right(25);
                let ch=(e&f)^(!e&g);
                let t1=h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[j]).wrapping_add(w[j]);
                let s0=a.rotate_right(2)^a.rotate_right(13)^a.rotate_right(22);
                let t2=s0.wrapping_add((a&b)^(a&c)^(b&c));
                h=g;g=f;f=e;e=d.wrapping_add(t1);d=c;c=b;b=a;a=t1.wrapping_add(t2);
            }
            for (v, x) in self.state.iter_mut().zip([a,b,c,d,e,f,g,h]) { *v=v.wrapping_add(x); }
        }
        fn finish(mut self) -> [u8;32] {
            let bits=self.bytes.checked_mul(8).expect("R13 bit length overflow");
            self.block[self.used]=0x80;self.used+=1;
            if self.used>56 { self.block[self.used..].fill(0);self.compress();self.used=0; }
            self.block[self.used..56].fill(0);self.block[56..].copy_from_slice(&bits.to_be_bytes());self.compress();
            let mut out=[0;32];for (i,v) in self.state.iter().enumerate() { out[4*i..4*i+4].copy_from_slice(&v.to_be_bytes()); }out
        }
        fn u64(&mut self, n:u64) { self.update(&n.to_le_bytes()); }
        fn usize(&mut self, n:usize) { self.u64(u64::try_from(n).expect("R13 integer width")); }
        fn string(&mut self, field:&str, value:&str) {
            assert!(value.len()<=STRING_LIMIT,"R13 apparatus string field={field} bytes={} limit={STRING_LIMIT}",value.len());
            self.usize(value.len());self.update(value.as_bytes());
        }
    }
    fn hex(bytes:&[u8;32]) -> [u8;64] {
        let mut out=[0;64];let digits=b"0123456789abcdef";
        for (i,b) in bytes.iter().enumerate() {out[2*i]=digits[(b>>4) as usize];out[2*i+1]=digits[(b&15) as usize];}out
    }
    fn commitment(t:&Trace) -> ([u8;32],u64) {
        assert_eq!(usize::BITS,64,"R13 canonical pointer width");
        let mut s=Sha256::new();s.update(b"LOOM-R13-TRACE\0");s.update(&1u32.to_le_bytes());s.update(&[64]);
        s.u64(t.epoch);s.usize(t.flags);s.usize(t.live_requested);s.usize(t.peak_requested);
        s.usize(t.exported_generations);s.usize(t.carry_in_generations);s.usize(t.diagnostic_bytes);s.usize(t.events.len());s.usize(t.markers.len());
        for (i,e) in t.events.iter().enumerate() {
            s.update(&[1]);s.usize(i);s.update(&[match e.method {Method::Empty=>0,Method::Alloc=>1,Method::Zeroed=>2,Method::Realloc=>3,Method::Dealloc=>4}]);
            s.usize(e.old_pointer);s.usize(e.pointer);s.usize(e.size);s.usize(e.align);s.usize(e.new_size);
            s.u64(e.generation);s.u64(e.predecessor);s.u64(e.operation);s.usize(e.live_requested);
            s.update(&[u8::from(e.in_place),u8::from(e.completed)]);s.string("event.row",e.row);
        }
        for (i,m) in t.markers.iter().enumerate() {
            s.update(&[2]);s.usize(i);s.usize(m.event_cursor);s.u64(m.generation);s.u64(m.operation);s.u64(m.parent);
            s.usize(m.pointer);s.usize(m.len);s.usize(m.stride);s.usize(m.align);
            s.update(&[u8::from(m.capacity.is_some())]);s.usize(m.capacity.unwrap_or(0));
            s.string("marker.row",m.row);s.string("marker.action",m.action);s.string("marker.actual_type",m.actual_type);
        }
        s.update(&[255]);let bytes=s.bytes;(s.finish(),bytes)
    }
    struct Limited<W> { writer:W, bytes:usize, limit:usize }
    impl<W:Write> Write for Limited<W> {
        fn write(&mut self,b:&[u8])->io::Result<usize> {
            let next=self.bytes.checked_add(b.len()).ok_or_else(||io::Error::other("R13 output arithmetic"))?;
            if next>self.limit {return Err(io::Error::other("R13 output ceiling"));}
            self.writer.write_all(b)?;self.bytes=next;Ok(b.len())
        }
        fn flush(&mut self)->io::Result<()> {self.writer.flush()}
    }
    fn range(t:&Trace)->Option<std::ops::Range<usize>> {
        let mut starts=t.markers.iter().filter(|m|m.row=="R3_POOL_SITE0");
        let mut ends=t.markers.iter().filter(|m|m.row=="FINAL_END");
        let a=starts.next()?.event_cursor;let b=ends.next()?.event_cursor;
        (starts.next().is_none() && ends.next().is_none() && a<=b && b==t.events.len()).then_some(a..b)
    }
    fn report_to<W:Write>(w:&mut W,recipe:&str,t:&Trace)->io::Result<()> {
        assert!(recipe.len()<=STRING_LIMIT,"R13 recipe length {}",recipe.len());
        writeln!(w,"R13_SUMMARY recipe={recipe:?} epoch={} flags={} events={} event_capacity={} markers={} marker_capacity={} live={} peak={} exported={} carry_in={} diagnostic_bytes={}",t.epoch,t.flags,t.events.len(),t.events.capacity(),t.markers.len(),t.markers.capacity(),t.live_requested,t.peak_requested,t.exported_generations,t.carry_in_generations,t.diagnostic_bytes)?;
        let (digest,bytes)=commitment(t);let h=hex(&digest);
        writeln!(w,"R13_COMMITMENT schema=1 pointer_width=64 canonical_bytes={bytes} events={} markers={} sha256={} auxiliary_bytes={AUXILIARY_BYTES} offline_pre_window=NOT_AVAILABLE",t.events.len(),t.markers.len(),std::str::from_utf8(&h).unwrap())?;
        for (index,m) in t.markers.iter().enumerate() {
            writeln!(w,"R13_MARKER epoch={} index={index} event_cursor={} generation={} operation={} parent={} row={:?} action={:?} actual_type={:?} pointer={} len={} capacity={:?} stride={} align={}",t.epoch,m.event_cursor,m.generation,m.operation,m.parent,m.row,m.action,m.actual_type,m.pointer,m.len,m.capacity,m.stride,m.align)?;
        }
        if let Some(interval)=range(t) {
            for index in interval {let e=&t.events[index];
                writeln!(w,"R13_EVENT epoch={} index={index} method={:?} old_pointer={} pointer={} size={} align={} new_size={} generation={} predecessor={} in_place={} operation={} row={:?} live={} completed={}",t.epoch,e.method,e.old_pointer,e.pointer,e.size,e.align,e.new_size,e.generation,e.predecessor,e.in_place,e.operation,e.row,e.live_requested,e.completed)?;
            }
        } else {writeln!(w,"R13_EVENT_RANGE NOT_AVAILABLE")?;}
        Ok(())
    }
    pub(super) fn report(recipe:&str,t:&Trace) {
        let mut w=Limited{writer:io::stdout().lock(),bytes:0,limit:OUTPUT_LIMIT};
        report_to(&mut w,recipe,t).expect("R13 compact diagnostic STOP");w.flush().expect("R13 stdout flush");
    }
    fn l0_to<W:Write>(w:&mut W,l0:&super::CensusLive)->io::Result<()> {
        writeln!(w,"R13_L0 checked=true count={}",l0.len())?;
        for (pointer,(generation,size,align)) in l0 {writeln!(w,"R13_L0_ROW pointer={pointer} generation={generation} size={size} align={align}")?;}Ok(())
    }
    pub(super) fn checked_l0(l0:&super::CensusLive) {
        let mut w=Limited{writer:io::stdout().lock(),bytes:0,limit:OUTPUT_LIMIT};
        l0_to(&mut w,l0).expect("R13 checked L0 output STOP");w.flush().expect("R13 L0 flush");
    }
    pub(super) fn phase(recipe:&str,name:&str,start:std::time::Instant) {
        println!("R13_PHASE recipe={recipe:?} phase={name} elapsed_ns={}",start.elapsed().as_nanos());
    }

    fn synthetic()->Trace {
        Trace {epoch:17,flags:3,live_requested:0,peak_requested:8,exported_generations:0,carry_in_generations:0,diagnostic_bytes:1024,
            events:vec![Event{method:Method::Alloc,pointer:4096,size:8,align:8,generation:7,operation:9,row:"birth",live_requested:8,completed:true,..Event::default()},
                Event{method:Method::Dealloc,old_pointer:4096,size:8,align:8,generation:7,operation:10,row:"death",completed:true,..Event::default()}],
            markers:vec![Marker{event_cursor:1,generation:7,row:"R3_POOL_SITE0",action:"open",actual_type:"u64",operation:11,parent:12,pointer:4096,len:1,capacity:Some(1),stride:8,align:8},
                Marker{event_cursor:2,row:"FINAL_END",action:"close",actual_type:"()",operation:13,..Marker::default()}]}
    }
    #[test]
    fn scan_r13_sha_vectors_and_chunks() {
        for (input,expected) in [(b"".as_slice(),"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),(b"abc".as_slice(),"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq".as_slice(),"248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1")]
        {let mut s=Sha256::new();s.update(input);assert_eq!(std::str::from_utf8(&hex(&s.finish())).unwrap(),expected);}
        let data=[b'a';130];let mut s=Sha256::new();s.update(&data);let expected=s.finish();
        for size in [1,2,3,7,31,63,64,65,130] {let mut s=Sha256::new();s.update(&[]);for chunk in data.chunks(size){s.update(chunk);s.update(&[]);}assert_eq!(s.finish(),expected);}
        let mut s=Sha256::new();for _ in 0..1_000 {s.update(&[b'a';1000]);}
        assert_eq!(std::str::from_utf8(&hex(&s.finish())).unwrap(),"cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
        assert!(AUXILIARY_BYTES<=1024);
    }
    #[test]
    fn scan_r13_every_field_and_order() {
        let base=commitment(&synthetic());let mut count=0;
        macro_rules! changed {($t:ident,$action:expr)=>{{let mut $t=synthetic();let _=$action;assert_ne!(commitment(&$t).0,base.0,stringify!($action));count+=1;}};}
        changed!(t,t.epoch+=1);changed!(t,t.flags^=4);changed!(t,t.live_requested+=1);changed!(t,t.peak_requested+=1);
        changed!(t,t.exported_generations+=1);changed!(t,t.carry_in_generations+=1);changed!(t,t.diagnostic_bytes+=1);
        changed!(t,t.events.pop());changed!(t,t.markers.pop());
        changed!(t,t.events[0].method=Method::Zeroed);changed!(t,t.events[0].old_pointer+=1);changed!(t,t.events[0].pointer+=1);
        changed!(t,t.events[0].size+=1);changed!(t,t.events[0].align+=1);changed!(t,t.events[0].new_size+=1);
        changed!(t,t.events[0].generation+=1);changed!(t,t.events[0].predecessor+=1);changed!(t,t.events[0].operation+=1);
        changed!(t,t.events[0].live_requested+=1);changed!(t,t.events[0].in_place=true);changed!(t,t.events[0].completed=false);changed!(t,t.events[0].row="birtH");
        changed!(t,t.markers[0].event_cursor+=1);changed!(t,t.markers[0].generation+=1);changed!(t,t.markers[0].operation+=1);changed!(t,t.markers[0].parent+=1);
        changed!(t,t.markers[0].pointer+=1);changed!(t,t.markers[0].len+=1);changed!(t,t.markers[0].stride+=1);changed!(t,t.markers[0].align+=1);
        changed!(t,t.markers[0].capacity=None);changed!(t,t.markers[0].capacity=Some(2));changed!(t,t.markers[0].row="pool");changed!(t,t.markers[0].action="OPEN");changed!(t,t.markers[0].actual_type="i64");
        changed!(t,t.events.swap(0,1));changed!(t,t.markers.swap(0,1));
        let mut t=synthetic();t.markers[0].capacity=None;let a=commitment(&t).0;t.markers[0].capacity=Some(0);assert_ne!(a,commitment(&t).0);
        for method in [Method::Empty,Method::Realloc,Method::Dealloc] {let mut t=synthetic();t.events[0].method=method;assert_ne!(commitment(&t).0,base.0);}
        println!("R13_FIELD_MUTATIONS count={count} plus_capacity_zero_and_method_variants=PASS");
    }
    #[test]
    fn scan_r13_compact_fixture_and_boundaries() {
        let t=synthetic();let mut out=Vec::new();report_to(&mut out,"SYNTHETIC_ONLY",&t).unwrap();
        let text=std::str::from_utf8(&out).unwrap();
        assert!(text.contains("flags=3"));assert_eq!(text.matches("R13_MARKER ").count(),2);
        assert_eq!(text.matches("R13_EVENT ").count(),1);assert!(text.contains("index=1 method=Dealloc"));assert!(!text.contains("index=0 method=Alloc"));
        let replay=super::census_replay(&t.events,1,None).unwrap();let mut rows=Vec::new();l0_to(&mut rows,&replay.at_start).unwrap();
        assert_eq!(std::str::from_utf8(&rows).unwrap(),"R13_L0 checked=true count=1\nR13_L0_ROW pointer=4096 generation=7 size=8 align=8\n");
        io::stdout().write_all(&out).unwrap();io::stdout().write_all(&rows).unwrap();
        let mut t=synthetic();t.markers[0].event_cursor=0;assert_eq!(range(&t),Some(0..2));
        t.markers[1].event_cursor=1;assert!(range(&t).is_none());let mut out=Vec::new();report_to(&mut out,"INVALID_RANGE",&t).unwrap();assert!(std::str::from_utf8(&out).unwrap().contains("R13_EVENT_RANGE NOT_AVAILABLE"));
        t=synthetic();t.markers.push(t.markers[0]);assert!(range(&t).is_none());t.markers.clear();assert!(range(&t).is_none());
        let mut limited=Limited{writer:Vec::new(),bytes:0,limit:3};limited.write_all(b"abc").unwrap();assert!(limited.write_all(b"d").is_err());assert_eq!(limited.writer,b"abc");
        let long: &'static str=Box::leak("x".repeat(257).into_boxed_str());let mut t=synthetic();t.events[0].row=long;
        assert!(std::panic::catch_unwind(||commitment(&t)).is_err());
        let mut t=synthetic();t.markers[0].actual_type=long;assert!(std::panic::catch_unwind(||commitment(&t)).is_err());
    }
    #[test]
    fn scan_r13_unreported_extraction_custody() {
        let mut s=Session::new(128,16,32).unwrap();let guard=s.arm().unwrap();
        super::scan_marker("FINAL_BEGIN");let v=Box::new([19u64;4]);std::hint::black_box(&v);drop(v);super::scan_marker("FINAL_END");drop(guard);
        let t=s.into_trace_unreported();
        assert_eq!((t.flags,t.live_requested,t.exported_generations,t.carry_in_generations),(0,0,0,0));
        assert_eq!(t.markers.len(),2);assert_eq!(t.markers[0].row,"FINAL_BEGIN");assert_eq!(t.markers[0].event_cursor,0);
        assert_eq!(t.markers[1].row,"FINAL_END");assert_eq!(t.markers[1].event_cursor,t.events.len());
        assert_eq!(t.events.len(),2);let b=t.events[0];let d=t.events[1];assert_eq!(b.method,Method::Alloc);assert_eq!(d.method,Method::Dealloc);
        assert_eq!((b.size,b.align,b.live_requested),(32,8,32));assert_eq!((d.old_pointer,d.generation,d.size,d.align,d.live_requested),(b.pointer,b.generation,32,8,0));assert!(b.completed && d.completed);
        let replay=super::census_replay(&t.events,0,None).unwrap();assert!(replay.at_start.is_empty());
        let later=Session::new(1,1,1).unwrap().into_trace_unreported();assert_ne!(t.epoch,later.epoch);assert!(later.events.is_empty());
        assert_eq!(t.events[0].pointer,b.pointer);println!("R13_EXTRACTION custody=PASS default_route=SOURCE_REVIEW_REQUIRED");
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_00_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:0,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_00_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:0,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_01_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:1,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_01_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:1,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_02_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:2,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_02_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:2,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_03_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:3,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_03_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:3,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_04_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:4,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_04_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:4,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_05_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:5,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_05_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:5,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_06_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:6,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_06_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:6,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_07_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:7,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_07_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:7,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_08_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:8,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_08_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:8,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_09_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:9,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_09_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:9,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_10_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:10,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_pool_10_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Pool{site:10,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_00_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:0,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_00_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:0,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_01_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:1,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_01_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:1,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_02_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:2,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_02_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:2,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_03_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:3,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_03_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:3,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_05_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:5,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_05_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:5,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_06_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:6,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_06_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:6,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_07_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:7,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_07_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:7,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_08_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:8,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_table_store_08_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::TableStore{site:8,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_loop_word_00_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Word{site:0,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_loop_word_00_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Word{site:0,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_loop_word_01_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Word{site:1,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_loop_word_01_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Word{site:1,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_loop_word_04_before() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Word{site:4,after:false});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_prefix_loop_word_04_after() {
    census_preparation_prefix(&module(),PreparationPrefixFault::Word{site:4,after:true});
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_q4_full() {
    census(&module(),&[11,23,37,41],4,10_000,2,None,0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_overflow() {
    let module=module();
    census(&module,&[11,9_223_372_036_854_775_800,37,41],2,10_000,2,None,0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_report_overflow() {
    let module=module();
    census(&module,&[i64::MAX,0,0,0],2,10_000,2,None,0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_fuel_scan() {
    let module=module();
    let (initial,steps)=path(&module,2);let a=association(&module);
    let (cut,_)=steps.iter().enumerate().find(|(_,s)|s.function==a.scan && s.writes==1 && s.owner==Some(5)).unwrap();
    census(&module,&[11,23,37,41],2,initial+cut as u64,2,None,0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_fuel_report() {
    let module=module();
    let (initial,steps)=path(&module,2);let a=association(&module);
    let (cut,_)=steps.iter().enumerate().find(|(_,s)|s.function==a.entry && matches!(s.site,FailureSite::Instruction{instruction,..} if matches!(module.functions[a.entry].instructions[instruction].operation,Instruction::CallIndirect{..})) && s.writes==2).unwrap();
    census(&module,&[11,23,37,41],2,initial+cut as u64,2,None,0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_depth_one() {
    let module=module();
    census(&module,&[11,23,37,41],2,10_000,1,None,0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_overflow_survivors() {
    let module=module();
    census(&module,&[11,9_223_372_036_854_775_800,37,41],2,10_000,2,Some(P0S2SourceFault::KeepConsumedArgument{calls:1}),2);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_pool_longest() {
    let module=module();
    census(&module,&[11,23,37,41],2,10_000,2,Some(P0S2SourceFault::ScanPool{site:10,after:true}),0);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn scan_r13_edge_success_survivors() {
    let module=module();
    census(&module,&[11,23,37,41],2,10_000,2,Some(P0S2SourceFault::KeepConsumedArgument{calls:1}),2);
}
