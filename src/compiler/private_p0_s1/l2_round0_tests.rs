//! L2 R0 compiler requirements controls. Outside-author compile only, NOT RUN.
//! R1 adds the source-backed physical owning parent through separate compiler
//! requirements types. Both integrated SCAN holds and every R0 body remain.
use super::{scan_preparation, scan_realization, sequence_ownership};
use super::scan_realization::SourceFault as Fault;
use super::transport::{PrivateTransportProgram, PrivateValueOrigin};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::collections::BTreeSet;
use std::io::Write;
const SCAN: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
const X1: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const FIND: &str = include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom");
struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(text: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("loom_l2_r0_{}_{}_{}.loom", std::process::id(), stamp, serial));
        let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(text.as_bytes()).unwrap(); Self(path)
    }
}
impl Drop for SourceFile { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn transport(text: &str) -> PrivateTransportProgram {
    let file = SourceFile::new(text);
    let context = SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "l2".into(), "r0".into()], vec!["main".into()], vec![]).unwrap();
    let target = SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(), context, target).unwrap()
}
fn limits() -> sequence_ownership::PrivateSequenceAnalysisLimits {
    // Analysis controls only; never U_I, source fuel or secured runtime backing.
    sequence_ownership::PrivateSequenceAnalysisLimits { path_states: 4096, steps: 65_536 }
}
fn component(source: &PrivateTransportProgram) -> scan_realization::PrivateScanSourceRealization {
    source.validate_transport(source.transport()).unwrap();
    let record = scan_realization::component_for_test(source.transport(), limits()).unwrap();
    scan_realization::validate_component_for_test(source.transport(), &record, limits()).unwrap(); record
}
fn reject(source: &PrivateTransportProgram, fault: Fault) {
    let mut candidate = component(source);
    let definition = *source.transport().scan_preparations.keys().next().unwrap();
    scan_realization::corrupt_component_for_test(&mut candidate, definition, fault);
    let error = scan_realization::validate_component_for_test(source.transport(), &candidate, limits()).unwrap_err();
    assert_eq!(error.to_string(), "L2 R0 source realization differs from complete reconstruction");
    source.validate_transport(source.transport()).unwrap();
}
#[test]
fn l2_r0_source_realization_preserves_complete_candidate() {
    let source = transport(SCAN); let raw = source.transport();
    let record = component(&source);
    assert_eq!(raw.scan_preparations.len(), 1);
    let row = raw.scan_preparations.values().next().unwrap();
    assert_eq!(row.source_function, raw.functions[&row.definition]);
    assert_eq!(row.held.len(), 10);
    assert!(!row.source_contract.is_empty()); assert!(!row.callable_contract.is_empty());
    assert_ne!(row.original_schedule.as_slice(), row.required_schedule.as_slice());
    scan_realization::validate_component_for_test(raw, &record, limits()).unwrap();
    for fault in [Fault::ChangeTarget, Fault::ChangeLayout, Fault::ChangeSourceContract, Fault::ChangeDemand, Fault::ChangeAnalysisLimits] { reject(&source, fault); }
}
#[test]
fn l2_r0_guard_read_calc_take_write_order_is_exact() {
    let source = transport(SCAN); let _baseline = component(&source); let raw = source.transport();
    let row = raw.scan_preparations.values().next().unwrap();
    let original = &raw.functions[&row.definition];
    let execution = scan_preparation::execution_function(raw, original).unwrap();
    assert_eq!(execution.instructions, original.instructions);
    assert_eq!(execution.values, original.values);
    assert_eq!(execution.contract, original.contract);
    let order = &execution.blocks[row.backedge_block as usize].instructions;
    let critical = row.required_schedule.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!(critical.len(), 9);
    assert_eq!(order.iter().filter(|id| critical.contains(id)).copied().collect::<Vec<_>>(), row.required_schedule);
    assert_ne!(row.saved[0].instruction, row.saved[1].instruction);
    assert_ne!(row.saved[0].result, row.saved[1].result);
    for (index, block) in original.blocks.iter().enumerate() {
        assert_eq!(execution.blocks[index].terminator, block.terminator);
        assert_eq!(execution.blocks[index].parameter, block.parameter);
        if index != row.backedge_block as usize { assert_eq!(&execution.blocks[index], block); }
    }
    for (position, id) in order.iter().enumerate() {
        for input in &original.instructions[*id as usize].inputs {
            if let PrivateValueOrigin::Instruction(producer) = original.values[input.0 as usize].origin {
                if let Some(produced) = order.iter().position(|id| *id == producer) { assert!(produced < position); }
            }
        }
    }
    for index in 0..9 { reject(&source, Fault::SwapCritical(index)); }
    for fault in [Fault::ReverseOrder, Fault::DeleteInstruction, Fault::DuplicateInstruction,
        Fault::RedirectSavedProducer, Fault::EraseGuard] { reject(&source, fault); }
    // CALC4 remains q-1 on the q>0 arm. No invented overflow/fault cut.
}
#[test]
fn l2_r0_semantic_backedge_exit_witnesses_are_complete() {
    let source = transport(SCAN); let _baseline = component(&source); let raw = source.transport();
    let report = sequence_ownership::scan_custody_draft_for_test(raw).unwrap();
    scan_preparation::validate_custody_schedule(raw, &report).unwrap();
    let row = raw.scan_preparations.values().next().unwrap();
    assert!(report.loop_edges.iter().any(|edge| edge.definition == row.definition && edge.backedge));
    assert_eq!(report.task_exits.iter().filter(|exit| exit.definition == row.definition).count(), 2);
    assert!(report.exit_transfers.iter().any(|exit| exit.origin.definition == row.definition));
    assert_eq!(row.task_path, [0, 0]); assert_eq!(row.arena_path, [0, 1]);
    assert_eq!(row.index_path, [1, 0]); assert_eq!(row.sum_path, [1, 1, 0]); assert_eq!(row.fuel_path, [1, 1, 1]);
    for fault in [Fault::DeleteTaskExit, Fault::ChangeTaskRoot, Fault::ChangeSuccessor] { reject(&source, fault); }
    let mut missing = report.clone(); missing.exit_transfers.retain(|exit| exit.origin.definition != row.definition);
    assert!(scan_preparation::validate_custody_schedule(raw, &missing).unwrap_err().to_string().contains("complete whole-source replay"));
    let mut foreign = report.clone(); foreign.loop_edges.iter_mut().find(|edge| edge.definition == row.definition).unwrap().header += 1;
    assert!(scan_preparation::validate_custody_schedule(raw, &foreign).unwrap_err().to_string().contains("complete whole-source replay"));
}
#[test]
fn l2_r0_task_and_cleanup_dependencies_keep_their_scope() {
    let source = transport(SCAN); let _baseline = component(&source); let raw = source.transport();
    let report = sequence_ownership::scan_custody_draft_for_test(raw).unwrap();
    scan_preparation::validate_custody_schedule(raw, &report).unwrap();
    let row = raw.scan_preparations.values().next().unwrap();
    assert!(!row.dependency_schedule.loan_end_dependencies.is_empty());
    for exit in report.task_exits.iter().filter(|exit| exit.definition == row.definition) {
        assert!(exit.task_end); assert_eq!(exit.header, row.task_loop.region.header);
    }
    let mut candidate = report.clone();
    candidate.task_exits.iter_mut().find(|exit| exit.definition == row.definition).unwrap().task_end = false;
    assert!(scan_preparation::validate_custody_schedule(raw, &candidate).unwrap_err().to_string().contains("complete whole-source replay"));
    let mut candidate = report.clone();
    let write = candidate.steps.iter_mut().find(|step| step.definition == row.definition && step.instruction == row.write_instruction).unwrap();
    write.failure_before_commit.clear();
    assert!(scan_preparation::validate_custody_schedule(raw, &candidate).unwrap_err().to_string().contains("complete whole-source replay"));
    // Semantic last uses and cleanup maps are not physical/kernel loan ends.
}
#[test]
fn l2_r0_deleted_or_foreign_population_cannot_disable_checks() {
    let source = transport(SCAN); let _baseline = component(&source); let raw = source.transport();
    for fault in [Fault::DeleteExecution, Fault::ForeignExecution] { reject(&source, fault); }
    let mut candidate = raw.clone(); candidate.scan_preparations.clear();
    assert!(scan_preparation::validate(&candidate, &candidate.scan_preparations).is_err());
    assert!(scan_realization::component_for_test(&candidate, limits()).is_err());
    assert!(source.validate_transport(&candidate).is_err());
    let mut candidate = raw.clone();
    let definition = *raw.scan_preparations.keys().next().unwrap();
    let view = scan_preparation::execution_function(raw, &raw.functions[&definition]).unwrap().into_owned();
    candidate.functions.insert(definition, view);
    candidate.scan_preparations = scan_preparation::derive(&candidate).unwrap();
    // A coherently changed local source cannot replace owned canonical authority.
    assert!(source.validate_transport(&candidate).unwrap_err().to_string().contains("complete owned-source replay"));
    source.validate_transport(raw).unwrap();
}
#[test]
fn l2_r0_integrated_scan_holds_and_predecessors_remain() {
    let source = transport(SCAN); let _baseline = component(&source);
    scan_preparation::require_realized(source.transport()).unwrap();
    sequence_ownership::PrivateSequenceOwnershipProgram::analyze(source, limits()).unwrap();
    for wider in [false, true] {
        let source = transport(&super::l2_round3_tests::two_calls(wider));
        let expected = if wider {
            "SCAN preparation/commit HELD: wider SCAN population (more than one single-leg candidate) is not admitted"
        } else {
            "SCAN preparation/commit HELD: SCAN is admitted only as one direct call outside every loop (single leg)"
        };
        assert_eq!(scan_preparation::require_realized(source.transport()).unwrap_err().to_string(), expected);
        assert_eq!(sequence_ownership::PrivateSequenceOwnershipProgram::analyze(source, limits()).err().unwrap().to_string(), expected);
    }
    for text in [X1, FIND, "fn{main,{n},p0_drop{p0_zero{n}}}"] {
        let source = transport(text); source.validate_transport(source.transport()).unwrap();
        assert!(source.transport().scan_preparations.is_empty());
        scan_preparation::require_realized(source.transport()).unwrap();
    }
    // The wider variants keep the source hold. This parent makes no native
    // physical-validation claim for the admitted single leg.
}

#[test]
fn l2_r0_physical_slots_edges_and_actions_are_exact() {
    use super::executable_lir::{self, L2PhysicalFault as Physical};
    let source = transport(SCAN);
    let baseline = executable_lir::scan_requirements(&source, limits()).unwrap();
    baseline.validate(&source, limits()).unwrap();
    executable_lir::assert_scan_requirements_baseline_for_test(&baseline);
    for (fault, expected) in [
        (Physical::SavedRole, "L2 physical source emission plan differs from independent reconstruction"),
        (Physical::CriticalOrder(0), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(1), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(2), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(3), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(4), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(5), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(6), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(7), "SCAN critical physical schedule differs"),
        (Physical::CriticalOrder(8), "SCAN critical physical schedule differs"),
        (Physical::TaskRoot, "SCAN invariant task root differs"),
        (Physical::CoherentPhiAction, "private executable ownership acquisition/drop plan changed"),
        (Physical::MissingSaved, "SCAN saved role/producer/result association differs"),
        (Physical::SavedDefinition, "SCAN saved role/producer/result association differs"),
        (Physical::Calc4Operand, "SCAN saved producer source inputs differ"),
        (Physical::CompletionGuard, "private executable terminator changed"),
        (Physical::FuelGuard, "private executable terminator changed"),
        (Physical::MissingExitLane, "private executable terminator changed"),
        (Physical::HeaderType, "SCAN saved/header/tail scalar acquired a different physical type or ownership"),
        (Physical::TaskEntry, "SCAN loan provenance differs"),
        (Physical::TailScalar, "SCAN complete tail/header transfer differs"),
        (Physical::ReadOperand, "SCAN saved producer source inputs differ"),
        (Physical::CalcOperand, "SCAN saved producer source inputs differ"),
        (Physical::WriteOperand, "SCAN WRITE source/result component association differs"),
        (Physical::PhiIncoming, "private executable ownership acquisition/drop plan changed"),
        (Physical::EdgeAction, "private executable ownership acquisition/drop plan changed"),
        (Physical::CallOperand, "private executable instruction changed"),
        (Physical::ReturnLane, "private executable terminator changed"),
        (Physical::MissingFunction, "L2 physical SCAN function absent"),
        (Physical::MissingMapping, "L2 physical source emission plan differs from independent reconstruction"),
        (Physical::ForeignSlot, "L2 physical source emission plan differs from independent reconstruction"),
        (Physical::Demand, "L2 physical demand differs from actual complete module"),
    ] {
        let mut candidate = executable_lir::scan_requirements(&source, limits()).unwrap();
        candidate.validate(&source, limits()).unwrap();
        executable_lir::assert_scan_requirements_baseline_for_test(&candidate);
        executable_lir::corrupt_scan_requirements_for_test(&mut candidate, fault);
        let error = candidate.validate(&source, limits()).unwrap_err();
        assert_eq!(error.to_string(), expected, "wrong owning refusal for {fault:?}: {error:#}");
        baseline.validate(&source, limits()).unwrap();
    }
    for (case, expected) in [
        (0, "L2 layout requirements differ from complete source replay"),
        (1, "L2 capture read requirements differ from complete source replay"),
        (2, "L2 ABI requirements differ from complete source replay"),
        (3, "L2 layout requirements analysis limits differ"),
    ] {
        let mut candidate = executable_lir::scan_requirements(&source, limits()).unwrap();
        candidate.validate(&source, limits()).unwrap();
        executable_lir::corrupt_scan_bridge_for_test(&mut candidate, case);
        let error = candidate.validate(&source, limits()).unwrap_err();
        assert_eq!(error.to_string(), expected, "bridge owning case {case}: {error:#}");
    }
    let foreign = transport("fn{main,{n},p0_drop{p0_zero{n}}}");
    assert!(baseline.validate(&foreign, limits()).unwrap_err().to_string().contains("complete owned-source replay"));
    scan_preparation::require_realized(source.transport()).unwrap();
    source.validate_transport(source.transport()).unwrap();
}
