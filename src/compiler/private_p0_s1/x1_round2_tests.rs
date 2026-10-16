//! X1 round 2: representation and the source boundary only. All NOT RUN by
//! the outside author. The first executable X1 positive belongs to round 3.
use super::lir_abi::PrivateLirAbiProgram;
use super::transport::PrivateTransportProgram;
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::ValueOwnership;
use crate::lir::inst::Instruction;
use crate::lir::module::{LirModule, OwnershipClass};
use crate::lir::types::{LirType, P0S2Operation, ParameterOwnership};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const LOAN_LOOP: &str = concat!(
    "fn{main,{n},walk{{p0_zero{n},{p0_import{0},n}}}}\n",
    "fn{walk,{f},if{eq{p0_field{p0_field{f,1},1},0},",
    "p0_field{{p0_task_read{p0_field{p0_field{f,1},0},0},p0_drop{p0_take{f,0}}},0},",
    "walk{{p0_take{f,0},{p0_field{p0_field{f,1},0},sub{p0_field{p0_field{f,1},1},1}}}}}}"
);
const LOCAL_IMPORT: &str =
    "fn{main,{n},p0_field{{p0_task_read{p0_import{0},0},p0_drop{p0_zero{n}}},0}}";
const S1: &str = "fn{main,{n},p0_drop{p0_zero{n}}}";
const LIMITS: super::sequence_ownership::PrivateSequenceAnalysisLimits =
    super::sequence_ownership::PrivateSequenceAnalysisLimits {
        path_states: 16_384,
        steps: 65_536,
    };

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!(
            "loom_x1_r2_{}_{}_{}.loom", std::process::id(), stamp, next
        ));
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
    SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "x1".into(), "r2".into()], vec!["main".into()], vec![]
    ).unwrap()
}
fn target() -> SelectedTarget {
    SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap()
}
fn transport(source: &str) -> anyhow::Result<PrivateTransportProgram> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_transport_for_target(file.path(), context(), target())
}
fn abi(source: &str) -> PrivateLirAbiProgram {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_lir_abi_for_target(file.path(), context(), target(), LIMITS).unwrap()
}
fn executable(source: &str) -> LirModule {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(file.path(), context(), target(), LIMITS).unwrap()
}

pub(super) fn loop_mono_for_test() -> super::monomorphic_graph::PrivateMonoModule {
    let file = SourceFile::new(LOAN_LOOP);
    Linker::new().link_p0_s1_monomorphic_with_source_identity(file.path(), context())
        .unwrap().module().clone()
}

// R01: the true Import result and the arena retain equal geometry but distinct
// representation authority. The ordinary source and shared validators run.
#[test]
fn x1_r2_import_has_a_distinct_borrowable_representation() {
    let program = abi(LOCAL_IMPORT);
    let owner = program.abi().sequence_representation.unwrap();
    let task = program.abi().task_loan_representation.unwrap();
    assert_ne!(owner, task);
    let owned = &program.representations().entries[owner];
    let borrowed = &program.representations().entries[task];
    assert_eq!((owned.kind, owned.size, owned.alignment, owned.passing),
        (borrowed.kind, borrowed.size, borrowed.alignment, borrowed.passing));
    assert_eq!(owned.ownership, OwnershipClass::Managed);
    assert_eq!(borrowed.ownership, OwnershipClass::BorrowableReference);
    assert_eq!(borrowed.components.as_slice(), &[LirType::EnvironmentRef]);
    let module = executable(LOCAL_IMPORT);
    let imports: Vec<_> = module.functions.iter().flat_map(|(f, function)| {
        function.instructions.values().filter_map(move |instruction| {
            matches!(instruction.operation, Instruction::P0S2 { operation: P0S2Operation::Import, .. })
                .then(|| {
                    assert_eq!(instruction.results.len(), 1, "actual Import must have exactly one result");
                    (f, instruction.results[0])
                })
        })
    }).collect();
    assert_eq!(imports.len(), 1);
    let (function, value) = imports[0];
    let value = &module.functions[function].values[value];
    assert_eq!(value.representation, task);
    assert!(matches!(value.ownership, ValueOwnership::Borrowed { .. }));
    crate::lir::validator::LirValidator::validate(&module).unwrap();
}

// R02: exactly the two P0 ownership classes freeze; unrelated classes and
// malformed geometry still refuse. Freeze is not source or execution approval.
#[test]
fn x1_r2_freeze_accepts_both_classes_and_rejects_malformed_loans() {
    let program = abi(LOCAL_IMPORT);
    let task = program.abi().task_loan_representation.unwrap();
    program.representations().to_builder().freeze().unwrap();
    let mut table = program.representations().to_builder();
    table.entries[task].ownership = OwnershipClass::Trivial;
    assert!(table.freeze().unwrap_err().to_string().contains("malformed nominal P0-S1 sequence"));
    let mut table = program.representations().to_builder();
    table.entries[task].size *= 2;
    assert!(table.freeze().unwrap_err().to_string().contains("malformed nominal P0-S1 sequence"));
}

// R03: a coherent equal-shape table is insufficient at the actual Import gate.
// The owning baseline runs first, and the diagnostic probe reaches that gate.
#[test]
fn x1_r2_import_guard_refuses_the_old_managed_representation() {
    let mut module = executable(LOCAL_IMPORT);
    let (function, instruction, value) = module.functions.iter().find_map(|(f, data)| {
        data.instructions.iter().find_map(|(i, instruction)| {
            matches!(instruction.operation, Instruction::P0S2 { operation: P0S2Operation::Import, .. })
                .then(|| {
                    assert_eq!(instruction.results.len(), 1, "actual Import must have exactly one result");
                    (f, i, instruction.results[0])
                })
        })
    }).unwrap();
    let owner = module.representations.entries.iter().find_map(|(id, row)| {
        (row.kind.is_p0_i64_sequence() && row.ownership == OwnershipClass::Managed).then_some(id)
    }).unwrap();
    let task = module.functions[function].values[value].representation;
    let atom = module.functions[function].values[value].ownership_atom.expand().unwrap();
    crate::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
        &module, function, instruction
    ).unwrap();
    module.functions[function].values[value].representation = owner;
    module.functions[function].ownership_provenance.atoms[atom].representation = Some(owner);
    let error = crate::lir::validator::LirValidator::validate_private_p0_s1_instruction_guard_for_test(
        &module, function, instruction
    ).unwrap_err();
    assert_eq!(error.to_string(), "P0-S2 import lacks exact host-task loan provenance");
    module.functions[function].values[value].representation = task;
    module.functions[function].ownership_provenance.atoms[atom].representation = Some(task);
    crate::lir::validator::LirValidator::validate(&module).unwrap();
}

// R04/T1-1: actual source transport plus independently materialized ABI. A
// Borrowed task argument passes through the same exact call-argument join as
// every other component; it is never Consumed or Trivial.
#[test]
fn x1_r2_selected_loop_helper_lends_the_task_in_its_abi() {
    let transport = transport(LOAN_LOOP).unwrap();
    let program = abi(LOAN_LOOP);
    let task = program.abi().task_loan_representation.unwrap();
    let owner = program.abi().sequence_representation.unwrap();
    let mut loan_parameters = 0;
    let mut owner_parameters = 0;
    for declaration in program.abi().declarations.values() {
        for parameter in &declaration.abi.params {
            if parameter.representation == task {
                assert_eq!(parameter.ownership, ParameterOwnership::Borrowed);
                assert_eq!(parameter.ty, LirType::EnvironmentRef);
                loan_parameters += 1;
            }
            if parameter.representation == owner {
                assert_eq!(parameter.ownership, ParameterOwnership::Consumed);
                owner_parameters += 1;
            }
        }
        assert!(declaration.abi.returns.iter().all(|result| result.representation != task));
    }
    assert_eq!((loan_parameters, owner_parameters), (1, 1));
    assert_eq!(transport.transport().callables.values().filter(|c| c.signature.input.contains_task_loan()).count(), 1);
    let loan_calls = program.abi().calls.values().flatten().filter(|call| {
        call.abi.params.iter().any(|parameter| parameter.representation == task)
    }).count();
    assert_eq!(loan_calls, 1);
    let mut forged = program.abi().clone();
    let parameter = forged.declarations.values_mut().flat_map(|d| &mut d.abi.params)
        .find(|p| p.representation == task).unwrap();
    parameter.representation = owner;
    assert_eq!(program.validate_abi(&forged).unwrap_err().to_string(),
        "private LIR ABI differs from owned-source replay");
}

// T1-1-N: ordinary callables, generated lets/captures, task-bearing results,
// curried functions and invalid first-profile frames keep the refusal.
#[test]
fn x1_r2_other_callable_boundaries_stay_refused() {
    transport(LOAN_LOOP).unwrap();
    // R8: constrain the otherwise unused main parameter to I64 in the first
    // three subjects. The bad task boundary remains unchanged; an earlier
    // unresolved callable-domain error is not this owning rejection.
    for source in [
        "fn{main,{n},p0_field{{read{p0_import{0}},p0_drop{p0_zero{n}}},0}}\nfn{read,{t},p0_task_read{t,0}}",
        "fn{main,{n},p0_field{{let{t,p0_import{0},p0_task_read{t,0}},p0_drop{p0_zero{n}}},0}}",
        "fn{main,{n},p0_field{{p0_import{0},p0_drop{p0_zero{n}}},0}}",
        "fn{main,{n},walk{{p0_zero{n},{p0_import{0},n}}}}\nfn{walk,{f},if{eq{p0_field{p0_field{f,1},1},0},p0_field{p0_field{f,1},0},walk{f}}}",
        "fn{main,{n},read{p0_import{0},n}}\nfn{read,{t,n},p0_task_read{t,n}}",
        "fn{main,{n},walk{{p0_import{0},n}}}\nfn{walk,{f},if{eq{p0_field{f,1},0},p0_task_read{p0_field{f,0},0},walk{{p0_field{f,0},sub{p0_field{f,1},1}}}}}",
        "fn{main,{n},walk{{p0_zero{n},{{p0_import{0},p0_import{1}},n}}}}\nfn{walk,{f},if{eq{p0_field{p0_field{f,1},1},0},p0_field{{17,p0_drop{p0_take{f,0}}},0},walk{{p0_take{f,0},{p0_field{p0_field{f,1},0},sub{p0_field{p0_field{f,1},1},1}}}}}}",
    ] {
        let error = match transport(source) {
            Ok(_) => panic!("an unselected task boundary was admitted: {source}"),
            Err(error) => error,
        };
        assert!(format!("{error:#}").contains("S2a task loan cannot cross a source callable boundary"),
            "{source}: {error:#}");
    }
}

// R05: S1-only programs allocate no new representation. The ABI has the same
// single managed nominal entry; no source-body or runtime change is required.
#[test]
fn x1_r2_s1_keeps_its_single_managed_entry() {
    let program = abi(S1);
    assert!(program.abi().task_loan_representation.is_none());
    let rows: Vec<_> = program.representations().entries.values()
        .filter(|row| row.kind.is_p0_i64_sequence()).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ownership, OwnershipClass::Managed);
    let module = executable(S1);
    crate::lir::validator::LirValidator::validate(&module).unwrap();
}
