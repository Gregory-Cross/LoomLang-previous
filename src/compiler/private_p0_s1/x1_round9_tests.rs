//! A0225 boundary controls. Compilation is not execution; every control is NOT RUN.
//! These are requirement/rejection checks, not an admitted SCAN positive.
use super::scan_preparation::{self, PrivateScanSavedRole as Role};
use super::sequence_ownership::{PrivateSequenceAnalysisLimits, PrivateSequenceOwnershipProgram};
use super::transport::{PrivateOperation as Op, PrivateTransportProgram};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::private_p0_s1::PrivateP0S1Operation as P;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::collections::BTreeSet;
use std::io::Write;

const SCAN: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
const X1: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const FIND: &str = include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom");
struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("loom_x1_r9_{}_{}_{}.loom", std::process::id(), stamp, serial));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
}
impl Drop for SourceFile { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn transport(source: &str) -> PrivateTransportProgram {
    let file = SourceFile::new(source);
    let context = SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "x1".into(), "r9".into()], vec!["main".into()], vec![]).unwrap();
    let target = SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(), context, target).unwrap()
}
fn held(error: anyhow::Error) {
    assert!(error.to_string().starts_with("SCAN preparation/commit HELD"), "{error:#}");
}

#[test]
fn scan_r9_source_boundary_retains_exact_occurrences_roles_and_original_order() {
    let source = transport(SCAN);
    let raw = source.transport();
    assert_eq!(raw.scan_preparations.len(), 1);
    scan_preparation::validate(raw, &raw.scan_preparations).unwrap();
    let (definition, row) = raw.scan_preparations.iter().next().unwrap();
    assert_eq!(row.definition, *definition);
    assert_eq!(&row.source_function, &raw.functions[definition]);
    assert_eq!(row.saved.each_ref().map(|s| s.role),
        [Role::XWrite, Role::XNext, Role::SWrite, Role::INext, Role::SNext, Role::QNext]);
    assert_eq!(row.saved.iter().map(|s| s.instruction).collect::<BTreeSet<_>>().len(), 6);
    assert_eq!(row.saved.iter().map(|s| s.result).collect::<BTreeSet<_>>().len(), 6);
    assert_eq!(row.task_path, [0, 0]);
    assert_eq!(row.arena_path, [0, 1]);
    assert_eq!(row.index_path, [1, 0]);
    assert_eq!(row.sum_path, [1, 1, 0]);
    assert_eq!(row.fuel_path, [1, 1, 1]);
    let find = |id| row.occurrences.iter().find(|s| s.instruction == id).unwrap();
    let first = find(row.saved[0].instruction);
    let second = find(row.saved[1].instruction);
    assert_ne!(first.node, second.node);
    assert_ne!(first.instruction, second.instruction);
    for read in [first, second] {
        let Op::Store { operation: P::ReadTask, contract } = &read.operation else { panic!("actual READ required") };
        assert_eq!(read.operation_witness, contract.witness);
        assert!(!read.operation_witness.is_empty());
        assert_eq!(read.definition, *definition);
    }
    assert_eq!(row.required_schedule, [row.saved[0].instruction, row.saved[1].instruction,
        row.saved[2].instruction, row.saved[3].instruction, row.saved[4].instruction,
        row.saved[5].instruction, row.take_instructions[0], row.take_instructions[1], row.write_instruction]);
    // Pin the eager source order separately; deriving requirements moves nothing.
    assert_eq!(row.original_schedule, [row.take_instructions[0], row.take_instructions[1],
        row.saved[0].instruction, row.saved[2].instruction, row.write_instruction,
        row.saved[3].instruction, row.saved[1].instruction, row.saved[4].instruction, row.saved[5].instruction]);
    assert_ne!(row.original_schedule.as_slice(), row.required_schedule.as_slice());
    assert_eq!(row.held.len(), 10);
    assert_eq!(row.compiler_populations.occurrence_rows, row.occurrences.len());
}

#[test]
fn scan_r9_incomplete_requirements_refuse_before_custody_analysis() {
    let source = transport(&super::l2_round3_tests::two_calls(false));
    held(scan_preparation::require_realized(source.transport()).unwrap_err());
    let error = PrivateSequenceOwnershipProgram::analyze(source,
        PrivateSequenceAnalysisLimits { path_states: 16_384, steps: 1_048_576 }).err().unwrap();
    held(error);
}

#[test]
fn scan_r9_independent_population_and_occurrence_replay_rejects_corruption() {
    let source = transport(SCAN);
    let raw = source.transport();
    let baseline = raw.scan_preparations.clone();
    let definition = *baseline.keys().next().unwrap();
    let mut missing = baseline.clone();
    missing.clear();
    held(scan_preparation::validate(raw, &missing).unwrap_err());
    let mut redirected = baseline.clone();
    let row = redirected.get_mut(&definition).unwrap();
    row.saved[0].result = row.saved[1].result;
    held(scan_preparation::validate(raw, &redirected).unwrap_err());
    let mut changed = baseline.clone();
    changed.get_mut(&definition).unwrap().occurrences[0].position += 1;
    held(scan_preparation::validate(raw, &changed).unwrap_err());
    let mut suppressed = baseline.clone();
    suppressed.get_mut(&definition).unwrap().held.clear();
    held(scan_preparation::validate(raw, &suppressed).unwrap_err());
    // Complete owned-source transport replay independently rejects deletion.
    let mut carrier = raw.clone();
    carrier.scan_preparations.clear();
    assert!(source.validate_transport(&carrier).is_err());
    held(scan_preparation::require_realized(&carrier).unwrap_err());
    assert_eq!(raw.scan_preparations, baseline);
}

#[test]
fn scan_r9_exact_frame_header_deletion_cannot_erase_candidate_population() {
    let source = transport(SCAN);
    let mut raw = source.transport().clone();
    let (&definition, row) = raw.scan_preparations.iter().next().unwrap();
    let header = row.task_loop.region.header as usize;
    raw.functions.get_mut(&definition).unwrap().blocks[header].parameter = None;
    held(scan_preparation::derive(&raw).unwrap_err());
    assert!(source.validate_transport(&raw).is_err());
}

#[test]
fn scan_r9_nonmatching_x1_find_and_s1_retain_empty_requirement_population() {
    for text in [X1, FIND, "fn{main,{n},p0_drop{p0_zero{n}}}"] {
        let source = transport(text);
        assert!(source.transport().scan_preparations.is_empty());
        scan_preparation::require_realized(source.transport()).unwrap();
        source.validate_target(source.target()).unwrap();
    }
}
