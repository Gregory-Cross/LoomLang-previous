//! R11 execution/custody component controls. Every body is NOT RUN by the outside author.
use super::{scan_preparation, sequence_ownership};
use super::transport::{PrivateTransportProgram, PrivateValueOrigin};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::collections::BTreeMap;
use std::io::Write;
const SCAN: &str=include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new()->Self {
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let serial=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path=std::env::temp_dir().join(format!("loom_x1_r11_{}_{}_{}.loom",std::process::id(),stamp,serial));
        let mut file=std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(SCAN.as_bytes()).unwrap();Self(path)
    }
}
impl Drop for SourceFile {fn drop(&mut self){let _=std::fs::remove_file(&self.0);}}
fn transport()->PrivateTransportProgram {
    let file=SourceFile::new();
    let context=SourceCompilationIdentityContextV1::new(vec!["codex".into(),"x1".into(),"r11".into()],vec!["main".into()],vec![]).unwrap();
    let target=SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(),context,target).unwrap()
}

#[test]
fn scan_r11_execution_view_orders_real_roots_and_keeps_source_guard_blocks() {
    let source=transport();let raw=source.transport();let row=raw.scan_preparations.values().next().unwrap();
    let original=&raw.functions[&row.definition];
    let view=scan_preparation::execution_function(raw,original).unwrap();
    assert!(matches!(&view,std::borrow::Cow::Owned(_)));
    let actual=&view.blocks[row.backedge_block as usize].instructions;
    let critical=row.required_schedule.iter().copied().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(actual.iter().filter(|id|critical.contains(id)).copied().collect::<Vec<_>>(),row.required_schedule);
    assert_ne!(actual,&original.blocks[row.backedge_block as usize].instructions);
    assert_eq!(view.instructions,original.instructions);assert_eq!(view.values,original.values);
    assert_eq!(view.contract,original.contract);
    for (id,block) in original.blocks.iter().enumerate() {
        assert_eq!(view.blocks[id].terminator,block.terminator);
        assert_eq!(view.blocks[id].parameter,block.parameter);
        if id!=row.backedge_block as usize {assert_eq!(&view.blocks[id],block);}
    }
    let positions=actual.iter().enumerate().map(|(i,id)|(*id,i)).collect::<BTreeMap<_,_>>();
    for &id in actual {
        for value in &original.instructions[id as usize].inputs {
            if let PrivateValueOrigin::Instruction(producer)=original.values[value.0 as usize].origin {
                if let Some(position)=positions.get(&producer) {assert!(*position<positions[&id]);}
            }
        }
    }
    assert!(scan_preparation::require_realized(raw).is_err());
}
#[test]
fn scan_r11_non_candidate_keeps_borrowed_original_function() {
    let source=transport();let raw=source.transport();
    let original=raw.functions.iter().find(|(id,_)|!raw.scan_preparations.contains_key(id)).unwrap().1;
    let view=scan_preparation::execution_function(raw,original).unwrap();
    assert!(matches!(&view,std::borrow::Cow::Borrowed(_)));
    assert!(std::ptr::eq(view.as_ref(),original));
}
#[test]
fn scan_r11_deleted_or_corrupted_requirements_cannot_choose_execution() {
    let source=transport();let raw=source.transport();let definition=*raw.scan_preparations.keys().next().unwrap();
    let mut candidate=raw.clone();candidate.scan_preparations.remove(&definition);
    assert!(scan_preparation::execution_function(&candidate,&candidate.functions[&definition]).is_err());
    let mut candidate=raw.clone();candidate.scan_preparations.get_mut(&definition).unwrap().dependency_schedule.before_commit.reverse();
    assert!(scan_preparation::execution_function(&candidate,&candidate.functions[&definition]).is_err());
    source.validate_transport(raw).unwrap();
}
#[test]
fn scan_r11_execution_view_cannot_replace_retained_source_authority() {
    let source=transport();let raw=source.transport();let definition=*raw.scan_preparations.keys().next().unwrap();
    let view=scan_preparation::execution_function(raw,&raw.functions[&definition]).unwrap().into_owned();
    let mut candidate=raw.clone();candidate.functions.insert(definition,view);
    candidate.scan_preparations=scan_preparation::derive(&candidate).unwrap();
    assert!(source.validate_transport(&candidate).is_err());
    source.validate_transport(raw).unwrap();
}
#[test]
fn scan_r11_semantic_custody_generations_and_temporary_loan_ends_use_execution_order() {
    let source=transport();let raw=source.transport();
    let report=sequence_ownership::scan_custody_draft_for_test(raw).unwrap();
    let row=raw.scan_preparations.values().next().unwrap();
    let steps=report.steps.iter().filter(|s|s.definition==row.definition && s.block==row.backedge_block).collect::<Vec<_>>();
    let critical=row.required_schedule.iter().copied().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(steps.iter().filter(|s|critical.contains(&s.instruction)).map(|s|s.instruction).collect::<Vec<_>>(),row.required_schedule);
    let commits=[row.take_instructions[0],row.take_instructions[1],row.write_instruction].map(|id|*steps.iter().find(|s|s.instruction==id).unwrap());
    let (root,g)=commits[0].before.iter().next().unwrap();
    assert_eq!(commits[0].after.get(root),Some(&(g+1)));
    assert_eq!(commits[1].after.get(root),Some(&(g+2)));
    assert_eq!(commits[2].after.get(root),Some(&(g+3)));
    assert!(commits.iter().all(|s|s.active_loans.is_empty()));
    assert_eq!(report.task_exits.iter().filter(|e|e.definition==row.definition && e.task_end).count(),2);
    // Analysis component only: no executable/source-entry positive follows.
    assert!(scan_preparation::require_realized(raw).is_err());
}
#[test]
fn scan_r11_semantic_boundary_forgery_is_requeried_and_refused() {
    let source=transport();let raw=source.transport();
    let baseline=sequence_ownership::scan_custody_draft_for_test(raw).unwrap();
    let row=raw.scan_preparations.values().next().unwrap();
    let mut candidate=baseline.clone();
    let step=candidate.steps.iter_mut().find(|s|s.definition==row.definition && s.instruction==row.write_instruction).unwrap();
    *step.after.values_mut().next().unwrap()+=1;
    assert!(scan_preparation::validate_custody_schedule(raw,&candidate).is_err());
    let mut candidate=baseline.clone();candidate.task_exits.retain(|e|e.definition!=row.definition);
    assert!(scan_preparation::validate_custody_schedule(raw,&candidate).is_err());
    scan_preparation::validate_custody_schedule(raw,&baseline).unwrap();
}

#[test]
fn scan_r11_coherent_commit_generation_shift_cannot_supply_its_own_authority() {
    let source=transport();let raw=source.transport();
    let baseline=sequence_ownership::scan_custody_draft_for_test(raw).unwrap();
    let row=raw.scan_preparations.values().next().unwrap();
    let mut candidate=baseline.clone();
    let commits=[row.take_instructions[0],row.take_instructions[1],row.write_instruction];
    for step in candidate.steps.iter_mut().filter(|s|s.definition==row.definition && commits.contains(&s.instruction)) {
        for live in [&mut step.before,&mut step.after,&mut step.failure_before_commit,&mut step.failure_after_commit] {
            for generation in live.values_mut() {*generation+=7;}
        }
    }
    // All three local +1 transitions, same root and pre/post commit equalities
    // still agree. The actual source-derived producer must reject the shift.
    let error=scan_preparation::validate_custody_schedule(raw,&candidate).unwrap_err();
    assert!(error.to_string().contains("complete whole-source replay"));
    scan_preparation::validate_custody_schedule(raw,&baseline).unwrap();
}
