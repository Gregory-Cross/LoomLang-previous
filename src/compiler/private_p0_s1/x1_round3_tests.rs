//! A0218 controls: draft source and corruption controls; all NOT RUN by author.
//! Dynamic funding here is a generous mechanism probe, never a WP-P setup oracle.
use super::sequence_ownership::PrivateSequenceAnalysisLimits;
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::ValueOwnership;
use crate::lir::ids::BlockId;
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::provenance::{BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::{P0S1Profile, P0S2Operation};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const X1: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const SCAN_T: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
// Pinned contract dc28474e, lines 505-518, with actual p0_import binding.
const FIND_SHAPE: &str = include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom");
const LIMITS: PrivateSequenceAnalysisLimits = PrivateSequenceAnalysisLimits {
    path_states: 16_384, steps: 1_048_576,
};
struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("loom_x1_r3_{}_{}_{}.loom",std::process::id(),stamp,serial));
        let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
}
impl Drop for SourceFile { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(vec!["codex".into(),"x1".into(),"r3".into()],vec!["main".into()],vec![]).unwrap()
}
fn target() -> SelectedTarget { SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap() }
fn executable(source: &str) -> anyhow::Result<LirModule> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(),context(),target(),LIMITS)
}
fn sequence(source: &str) -> anyhow::Result<super::sequence_ownership::PrivateSequenceOwnershipProgram> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_sequence_ownership_for_target(file.0.to_str().unwrap(),context(),target(),LIMITS)
}
fn run(source: &str, arena: usize, table: &[i64], input: &[i64]) -> Vec<i64> {
    use crate::lir::interpreter::{Interpreter,RuntimeValue};
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter.initialize_p0_s1_root(initializer,P0S1Profile {
        root_records:1, setup_request_bytes:1024, payload_request_bytes:0,
        initialization_words:0, terminal_records:1,
    }).unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = initialized.as_slice()
        else { panic!("X1 initializer did not return its callable"); };
    let (entry,environment) = (*entry,environment.clone());
    let widest = module.functions.values().flat_map(|f| f.blocks.values()).map(|b|b.params.len()).max().unwrap();
    // Sufficient, replay-based funding only. WP-P must supply fresh independent
    // per-subject literals and one-short controls before budget qualification.
    let profile = P0S1Profile {
        root_records:3,
        setup_request_bytes:interpreter.p0_s1_setup_request(entry,3).unwrap() + 8 + u64::try_from(widest * 16).unwrap(),
        payload_request_bytes:u64::try_from(8 * (table.len()+input.len()+arena)).unwrap(),
        initialization_words:u64::try_from(2 * table.len()+2 * input.len()+arena).unwrap(),
        terminal_records:3,
    };
    let output = interpreter.execute_with_p0_s2_tasks(entry,
        &[environment.clone(),RuntimeValue::I64(i64::try_from(arena).unwrap())],profile,&[table,input]).unwrap();
    let output = output.iter().map(|value|value.as_i64().unwrap()).collect();
    let receipt = interpreter.p0_s1_receipt().unwrap();
    assert_eq!((receipt.published_roots,receipt.released_roots,receipt.live_roots),(3,3,0));
    interpreter.release_root(&environment).unwrap(); interpreter.finish().unwrap();
    output
}

const A_K2: [i64;36] = [1,1,2,2,2,1,2,2,1,2,2,2,2,1,2,2,2,2,2,2,1,1,1,1,2,2,1,2,1,2,2,2,1,2,2,2];
#[test]
fn x1_r3_comb_first_interpreter_positive() {
    assert_eq!(run(X1,224,&A_K2,&[9,3061]),vec![18683383668909059]);
}
#[test]
fn x1_r3_comb_zero_step_exits_and_closes_all_roots() {
    assert_eq!(run(X1,224,&A_K2,&[9,0]),vec![6639944757198482]);
}
#[test]
fn x1_r3_semantic_and_physical_task_maps_match() {
    let report = sequence(X1).unwrap();
    assert_eq!(report.report().task_loops.len(),1);
    let plan = &report.report().task_loops[0];
    assert_eq!(plan.path,vec![0,1]);
    assert!(report.report().loop_edges.iter().filter(|e|e.definition==plan.definition)
        .all(|e|e.task.as_ref()==Some(&(plan.path.clone(),plan.root.clone()))));
    assert!(!report.report().task_exits.is_empty());
    assert!(report.report().task_exits.iter().all(|e|e.task_end && e.header==plan.region.header && e.exit==plan.region.exit));
    let module = executable(X1).unwrap();
    let function = module.functions.values().find(|f|
        f.abi_signature.params.iter().any(|p|module.representations.entries[p.representation].ownership
            == crate::lir::module::OwnershipClass::BorrowableReference
            && module.representations.entries[p.representation].kind.is_p0_i64_sequence())).unwrap();
    let region = crate::lir::task_loop::physical_region(function).unwrap();
    assert_eq!(function.blocks[BlockId::from_u32(region.header)].params.len(),15);
    for edge in &function.ownership_provenance.edge_plans {
        if edge.destination == BlockId::from_u32(region.header) {
            assert!(edge.actions.iter().any(|a|matches!(a,crate::lir::provenance::EdgeOwnershipAction::MoveOwnedIntoPhi {
                destination_parameter:14,.. })));
        }
    }
    crate::lir::task_loop::validate_function(&module,function).unwrap();
}

#[test]
#[ignore = "held scan preparation/commit realization; the naive eager source is not contract R2"]
fn x1_r3_scan_task_frame_q0_to_q5_draft() {
    // Proposed oracles for this exact source, not native evidence. The eager
    // nested-frame order is an explicit open fixture risk in REMAINING.md.
    let expected = [vec![0,0,2,0,0],vec![11,1,2,0,11],vec![34,2,2,0,34011],
        vec![71,3,2,0,71034011],vec![112,4,1,0,112071034011],vec![112,4,1,1,112071034011]];
    for q in 0..=5 { assert_eq!(run(SCAN_T,4,&[11,23,37,41],&[q]),expected[q as usize]); }
}

#[test]
fn x1_r3_find_task_frame_preserves_the_contract_ordered_cases() {
    let expected=[vec![-1,0,2,0],vec![-1,1,2,0],vec![-1,2,2,0],vec![2,2,1,0],vec![2,2,1,1],vec![2,2,1,2]];
    for q in 0..=5 { assert_eq!(run(FIND_SHAPE,4,&[11,23,37,41],&[q]),expected[q as usize]); }
    assert_eq!(FIND_SHAPE.matches(",30}").count(),1);
    let threshold100=FIND_SHAPE.replacen(",30}",",100}",1);
    assert_eq!(run(&threshold100,4,&[11,23,37,41],&[5]),vec![-1,4,1,1]);
}

#[test]
fn x1_r3_find_arena_maps_logical_one_to_physical_zero() {
    let source=sequence(FIND_SHAPE).unwrap();
    let plan=&source.report().task_loops[0];
    assert_eq!(plan.path,vec![0,0]); assert_eq!(plan.entry_path,vec![1,0,0]);
    let module=executable(FIND_SHAPE).unwrap();
    let functions=module.functions.values().filter(|f|f.abi_signature.params.iter().any(|p|
        module.representations.entries[p.representation].kind.is_p0_i64_sequence()
        && module.representations.entries[p.representation].ownership==crate::lir::module::OwnershipClass::BorrowableReference)).collect::<Vec<_>>();
    assert_eq!(functions.len(),1);
    let function=functions[0]; let region=crate::lir::task_loop::physical_region(function).unwrap();
    let header=BlockId::from_u32(region.header);
    assert_eq!(function.blocks[header].params.len(),3);
    assert!(function.blocks[header].params.iter().all(|v|!crate::lir::task_loop::is_task(&module,function,*v)));
    let edges=function.ownership_provenance.edge_plans.iter().filter(|e|e.destination==header).collect::<Vec<_>>();
    assert!(edges.len()>=2);
    for edge in edges { assert!(edge.actions.iter().any(|a|matches!(a,
        crate::lir::provenance::EdgeOwnershipAction::MoveOwnedIntoPhi { destination_parameter:0,.. }))); }
}

#[test]
fn x1_r3_normal_return_before_the_exit_join_is_refused() {
    let mut module=executable(FIND_SHAPE).unwrap();
    let function=module.functions.iter().find_map(|(id,f)|f.abi_signature.params.iter().any(|p|
        module.representations.entries[p.representation].kind.is_p0_i64_sequence()
        && module.representations.entries[p.representation].ownership==crate::lir::module::OwnershipClass::BorrowableReference).then_some(id)).unwrap();
    let region=crate::lir::task_loop::physical_region(&module.functions[function]).unwrap();
    let arm=module.functions[function].blocks.iter().find_map(|(id,b)|
        matches!(b.terminator.as_ref().map(|t| &t.operation),Some(Terminator::Jump { target,.. }) if *target==BlockId::from_u32(region.exit)).then_some(id)).unwrap();
    let scalar=module.functions[function].values.iter().find_map(|(v,d)|
        (d.lir_type==crate::lir::types::LirType::I64 && d.ownership==ValueOwnership::Trivial).then_some(v)).unwrap();
    module.functions[function].blocks[arm].terminator.as_mut().unwrap().operation=Terminator::Return { values:smallvec::smallvec![scalar] };
    let error=crate::lir::task_loop::validate_function(&module,&module.functions[function]).unwrap_err();
    assert!(error.to_string().contains("normal return bypasses the loop exit join"),"{error:#}");
}

#[test]
fn x1_r3_header_transfer_refuses_changed_or_two_loans() {
    let source = sequence(FIND_SHAPE).unwrap();
    let plan = &source.report().task_loops[0];
    let mut fields = std::collections::BTreeMap::from([(plan.path.clone(),plan.root.clone())]);
    super::task_loans::header_transfer(plan,&fields).unwrap();
    fields.insert(plan.path.clone(),super::task_loans::PrivateTaskRoot::Import { definition:plan.definition,instruction:0 });
    assert!(super::task_loans::header_transfer(plan,&fields).unwrap_err().to_string().contains("changed"));
    fields.insert(plan.path.clone(),plan.root.clone()); fields.insert(vec![1,1],plan.root.clone());
    assert!(super::task_loans::header_transfer(plan,&fields).unwrap_err().to_string().contains("changed"));
}

#[test]
fn x1_r3_mt1_find_shaped_mixed_take_lends_task_and_takes_only_arena() {
    let module = executable(FIND_SHAPE).unwrap();
    let mut count = 0;
    for function in module.functions.values() {
        for (id,data) in function.instructions.iter() {
            if let Instruction::P0Project { owner:Some(arena),values,.. } = &data.operation {
                if let Some(position) = values.iter().position(|v|crate::lir::task_loop::is_task(&module,function,*v)) {
                    count+=1; assert_eq!(position,0); assert_eq!(values.len(),2);
                    assert_ne!(values[position],*arena);
                    assert!(matches!(function.values[data.results[1]].ownership,ValueOwnership::Owned { .. }));
                    assert_eq!(crate::lir::task_loop::exact_root(function,data.results[0]).unwrap(),
                        crate::lir::task_loop::exact_root(function,values[0]).unwrap());
                    crate::lir::task_loop::validate_instruction(&module,function,id,data).unwrap();
                }
            }
        }
    }
    assert!(count>0,"a genuine mixed take must be reached");
}

#[test]
fn x1_r3_mt2_mixed_take_after_exit_is_refused_at_shared_scope() {
    let mut module = executable(FIND_SHAPE).unwrap();
    let (function,id) = module.functions.iter().find_map(|(f,function)| function.instructions.iter().find_map(|(id,data)|
        matches!(&data.operation,Instruction::P0Project { owner:Some(_),values,.. }
            if values.iter().any(|v|crate::lir::task_loop::is_task(&module,function,*v))).then_some((f,id)))).unwrap();
    let region = crate::lir::task_loop::physical_region(&module.functions[function]).unwrap();
    for (_,block) in module.functions[function].blocks.iter_mut() { block.instructions.retain(|i|*i!=id); }
    module.functions[function].blocks[BlockId::from_u32(region.exit)].instructions.push(id);
    let data=&module.functions[function].instructions[id];
    let error=crate::lir::task_loop::validate_instruction(&module,&module.functions[function],id,data).unwrap_err();
    assert!(error.to_string().contains("outside the step region"));
}

#[test]
fn x1_r3_mt3_forged_mixed_take_is_refused() {
    for case in 0..4 {
        let mut module = executable(FIND_SHAPE).unwrap();
        // A preceding admission/resource refusal is never this negative's pass.
        crate::lir::validator::LirValidator::validate(&module).unwrap();
        crate::lir::ownership_validator::OwnershipValidator::validate(&module).unwrap();
        let (function,id,task,result,arena) = module.functions.iter().find_map(|(f,function)| function.instructions.iter().find_map(|(id,data)| {
            if let Instruction::P0Project { owner:Some(arena),values,.. }=&data.operation {
                values.iter().enumerate().find(|(_,v)|crate::lir::task_loop::is_task(&module,function,**v))
                    .map(|(position,v)|(f,id,*v,*data.results.get(position).unwrap(),*arena))
            } else { None }
        })).unwrap();
        assert_ne!(task,result,"the projected task must be a distinct result");
        let input_atom=module.functions[function].values[task].ownership_atom.expand().unwrap();
        let input_atom_before=module.functions[function].ownership_provenance.atoms[input_atom];
        let OwnershipAtomOrigin::Borrowed { region:input_region }=input_atom_before.origin else { panic!() };
        let input_region_before=module.functions[function].ownership_provenance.regions[input_region];
        let original_root=crate::lir::task_loop::exact_root(&module.functions[function],task).unwrap();
        let result_atom=module.functions[function].values[result].ownership_atom.expand().unwrap();
        let OwnershipAtomOrigin::Borrowed { region:result_region }=module.functions[function].ownership_provenance.atoms[result_atom].origin else { panic!() };
        let result_region_before=module.functions[function].ownership_provenance.regions[result_region];
        assert_ne!(input_region,result_region,"a result mutation must not alter its input");
        assert_eq!(result_region_before.parent.expand(),Some(input_region));
        assert_eq!(crate::lir::task_loop::exact_root(&module.functions[function],result).unwrap(),original_root);
        let provenance_before=module.functions[function].instructions[id].provenance.clone();
        crate::lir::task_loop::validate_instruction(&module,&module.functions[function],id,
            &module.functions[function].instructions[id]).unwrap();
        match case {
            0 => if let Instruction::P0Project { owner,.. }=&mut module.functions[function].instructions[id].operation { *owner=Some(task); },
            1 => { module.functions[function].values[result].ownership=ValueOwnership::Owned { origin:crate::lir::function::OwnedOrigin::CallResult }; },
            2 => {
                // MT3 result-root case: preserve t, forge only t-prime's root.
                let arena_atom=module.functions[function].values[arena].ownership_atom.expand().unwrap();
                module.functions[function].ownership_provenance.regions[result_region].root=BorrowRoot::OwnedAtom(arena_atom);
                assert_eq!(module.functions[function].ownership_provenance.atoms[input_atom],input_atom_before);
                assert_eq!(module.functions[function].ownership_provenance.regions[input_region],input_region_before);
                assert_eq!(crate::lir::task_loop::exact_root(&module.functions[function],task).unwrap(),original_root);
                assert_eq!(module.functions[function].ownership_provenance.regions[result_region].origin,result_region_before.origin);
                assert_eq!(module.functions[function].ownership_provenance.regions[result_region].parent,result_region_before.parent);
            },
            _ => {
                // Retained malformed-input case; this is not result-root coverage.
                let arena_atom=module.functions[function].values[arena].ownership_atom.expand().unwrap();
                module.functions[function].ownership_provenance.regions[input_region].root=BorrowRoot::OwnedAtom(arena_atom);
            },
        }
        assert_eq!(module.functions[function].instructions[id].provenance,provenance_before);
        let error=crate::lir::task_loop::validate_instruction(&module,&module.functions[function],id,
            &module.functions[function].instructions[id]).unwrap_err();
        let error=error.to_string();
        match case {
            0 => assert!(error.contains("does not exclusively take the distinct arena"),"{error}"),
            1 => assert!(error.contains("task leaf became owned"),"{error}"),
            2 => assert_eq!(error,"X1 task projection changed its root"),
            _ => assert!(error.contains("task projection changed its root")
                || error.contains("lost its exact borrowed entry lane"),"{error}"),
        }
    }
}

#[test]
fn x1_r3_task_edge_or_return_cannot_escape() {
    for returning in [false,true] {
        let mut module=executable(FIND_SHAPE).unwrap();
        let function=module.functions.iter().find_map(|(id,f)|
            f.values.iter().any(|(v,_)|crate::lir::task_loop::is_task(&module,f,v)
                && matches!(crate::lir::task_loop::exact_root(f,v),Ok(BorrowRoot::ExternalParameter { .. }))).then_some(id)).unwrap();
        let task=module.functions[function].values.iter().find_map(|(v,_)|
            crate::lir::task_loop::is_task(&module,&module.functions[function],v).then_some(v)).unwrap();
        let region=crate::lir::task_loop::physical_region(&module.functions[function]).unwrap();
        if returning { module.functions[function].blocks[BlockId::from_u32(region.exit)].terminator.as_mut().unwrap().operation=Terminator::Return { values:smallvec::smallvec![task] }; }
        else {
            let (_,block)=module.functions[function].blocks.iter_mut().find(|(_,b)|matches!(b.terminator.as_ref().map(|t| &t.operation),Some(Terminator::Jump { .. }))).unwrap();
            if let Some(Terminator::Jump { args,.. })=block.terminator.as_mut().map(|t| &mut t.operation) { args.push(task); }
        }
        assert!(crate::lir::task_loop::validate_function(&module,&module.functions[function]).unwrap_err().to_string().contains("edge or terminator"));
    }
}

#[test]
fn x1_r3_task_read_after_loop_is_refused_by_the_shared_rule() {
    let mut module=executable(X1).unwrap();
    let (function,id)=module.functions.iter().find_map(|(f,function)| function.instructions.iter().find_map(|(id,i)|
        matches!(&i.operation,Instruction::P0S2 { operation:P0S2Operation::ReadTask,operands }
            if matches!(crate::lir::task_loop::exact_root(function,operands[0]),Ok(BorrowRoot::ExternalParameter { .. }))).then_some((f,id)))).unwrap();
    let region=crate::lir::task_loop::physical_region(&module.functions[function]).unwrap();
    for (_,block) in module.functions[function].blocks.iter_mut() { block.instructions.retain(|i|*i!=id); }
    module.functions[function].blocks[BlockId::from_u32(region.exit)].instructions.push(id);
    let error=crate::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(&module,function,id).unwrap_err();
    assert!(error.to_string().contains("outside the step region"));
}

#[test]
fn x1_r3_source_backedge_cannot_substitute_a_fresh_import() {
    sequence(FIND_SHAPE).unwrap();
    let original="find{{{p0_field{p0_field{f,0},0},";
    assert_eq!(FIND_SHAPE.matches(original).count(),1);
    let changed=FIND_SHAPE.replacen(original,"find{{{p0_import{1},",1);
    let error=match sequence(&changed) { Ok(_)=>panic!("a changed backedge task was admitted"),Err(e)=>e };
    assert!(format!("{error:#}").contains("changed the declared task loan"),"{error:#}");
}

#[test]
fn x1_r3_two_task_source_is_outside_the_selected_admission() {
    sequence(FIND_SHAPE).unwrap();
    let source=concat!(
        "fn{main,{n},walk{{{{p0_import{0},p0_import{1}},p0_zero{n}},0}}}\n",
        "fn{walk,{f},if{eq{p0_field{f,1},0},p0_field{{7,p0_drop{p0_take{p0_take{f,0},1}}},0},",
        "walk{{p0_take{f,0},sub{p0_field{f,1},1}}}}}"
    );
    let error=match sequence(source) { Ok(_)=>panic!("two task lanes were admitted"),Err(e)=>e };
    assert!(format!("{error:#}").contains("task loan cannot cross a source callable boundary"),"{error:#}");
}
