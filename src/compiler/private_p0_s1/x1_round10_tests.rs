//! R10 source schedule controls. Every body is NOT RUN by the outside author.
use super::scan_preparation;
use super::transport::{PrivateOperation as Op, PrivateTransportProgram, PrivateValueOrigin};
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
        let path=std::env::temp_dir().join(format!("loom_x1_r10_{}_{}_{}.loom",std::process::id(),stamp,serial));
        let mut file=std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(SCAN.as_bytes()).unwrap();Self(path)
    }
}
impl Drop for SourceFile {fn drop(&mut self){let _=std::fs::remove_file(&self.0);}}
fn transport()->PrivateTransportProgram {
    let file=SourceFile::new();
    let context=SourceCompilationIdentityContextV1::new(vec!["codex".into(),"x1".into(),"r10".into()],vec!["main".into()],vec![]).unwrap();
    let target=SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(),context,target).unwrap()
}
#[test]
fn scan_r10_preparation_dependency_order_excludes_owner_barriers_and_is_topological() {
    let source=transport();let raw=source.transport();assert_eq!(raw.scan_preparations.len(),1);
    let row=raw.scan_preparations.values().next().unwrap();let schedule=&row.dependency_schedule;
    let positions=schedule.before_commit.iter().enumerate().map(|(p,id)|(*id,p)).collect::<BTreeMap<_,_>>();
    assert_eq!(positions.len(),schedule.before_commit.len());
    assert!(!positions.contains_key(&schedule.first_take));assert!(!positions.contains_key(&schedule.second_take));assert!(!positions.contains_key(&schedule.write));
    for &id in &schedule.before_commit {
        let inst=&row.source_function.instructions[id as usize];
        assert!(!matches!(inst.operation,Op::Call{..}|Op::ApplyStatic{..}|Op::MakeClosure{..}));
        for value in &inst.inputs {
            if let PrivateValueOrigin::Instruction(producer)=row.source_function.values[value.0 as usize].origin {
                assert!(positions[&producer]<positions[&id]);
            }
        }
    }
    let roots=row.saved.iter().map(|s|positions[&s.instruction]).collect::<Vec<_>>();
    assert!(roots.windows(2).all(|w|w[0]<w[1]));
    assert_eq!(schedule.header_guards,row.source_function.blocks[row.task_loop.region.header as usize].instructions);
    assert!(!schedule.fuel_guards.is_empty());
    assert!(!schedule.loan_end_dependencies.is_empty());
    for loan in &schedule.loan_end_dependencies {
        assert_eq!(loan.before_take,row.take_instructions[0]);
        assert!(positions[&loan.last_required_use]>=positions[&loan.projection]);
    }
    // This is source dependency evidence; no runtime loan end or reorder occurs.
    assert_ne!(row.original_schedule.as_slice(),row.required_schedule.as_slice());
    assert!(scan_preparation::require_realized(raw).is_err());
}
#[test]
fn scan_r10_dependency_and_loan_end_record_corruption_is_reconstructed_and_refused() {
    let source=transport();let raw=source.transport();let mut rows=raw.scan_preparations.clone();
    let row=rows.values_mut().next().unwrap();row.dependency_schedule.before_commit.reverse();
    assert!(scan_preparation::validate(raw,&rows).unwrap_err().to_string().starts_with("SCAN preparation/commit HELD"));
    let mut rows=raw.scan_preparations.clone();let row=rows.values_mut().next().unwrap();
    row.dependency_schedule.loan_end_dependencies[0].before_take=row.write_instruction;
    assert!(scan_preparation::validate(raw,&rows).is_err());
    scan_preparation::validate(raw,&raw.scan_preparations).unwrap();
}
