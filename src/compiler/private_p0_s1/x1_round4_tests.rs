//! A0220 additive controls, NOT RUN by the author. Runtime funding remains a
//! mechanism allowance; ALLOCATION_PLANS.md does not certify an independent U.
use super::sequence_ownership::PrivateSequenceAnalysisLimits;
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::ValueDefinition;
use crate::lir::ids::{BlockId, InstId, LirFunctionId};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::module::{LirModule, OwnershipClass};
use crate::lir::provenance::{BorrowRoot, EdgeOwnershipAction};
use crate::lir::types::{P0S1Profile, P0S2Operation};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const X1: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const X1QL: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1QL_R4.loom");
const FIND: &str = include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom");
const C10: &str = include_str!("../../../tests/fixtures/loops/W2_C10_MECHANISM_R4.loom");
const LIMITS: PrivateSequenceAnalysisLimits = PrivateSequenceAnalysisLimits {
    path_states: 16_384, steps: 1_048_576,
};

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("loom_x1_r4_{}_{}_{}.loom", std::process::id(), stamp, serial));
        let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
}
impl Drop for SourceFile { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(vec!["codex".into(), "x1".into(), "r4".into()], vec!["main".into()], vec![]).unwrap()
}
fn target() -> SelectedTarget { SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap() }
fn executable(source: &str) -> anyhow::Result<LirModule> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(), context(), target(), LIMITS)
}
fn sequence(source: &str) -> anyhow::Result<super::sequence_ownership::PrivateSequenceOwnershipProgram> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_sequence_ownership_for_target(file.0.to_str().unwrap(), context(), target(), LIMITS)
}
fn loop_function(module: &LirModule) -> LirFunctionId {
    let found = module.functions.iter().filter_map(|(id, function)|
        function.abi_signature.params.iter().any(|parameter| {
            let row = &module.representations.entries[parameter.representation];
            row.kind.is_p0_i64_sequence() && row.ownership == OwnershipClass::BorrowableReference
        }).then_some(id)).collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "the actual carried-loan owner must be unique");
    found[0]
}
fn loan_call(module: &LirModule) -> (LirFunctionId, InstId) {
    let found = module.functions.iter().flat_map(|(owner, function)|
        function.instructions.iter().filter_map(move |(id, data)| {
            let args = match &data.operation {
                Instruction::CallStatic { args, .. } => args,
                Instruction::CallIndirect { arguments, .. } => arguments,
                _ => return None,
            };
            args.iter().any(|value| crate::lir::task_loop::is_task(module, function, *value)).then_some((owner, id))
        })).collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "the actual source must have one lending occurrence");
    found[0]
}
struct Observation {
    result: Result<Vec<i64>, String>,
    receipt: (u32, u32, u32),
    first: Option<crate::lir::types::p0_s2::P0S2Failure>,
    phases: Vec<u8>,
}
fn run(source: &str, arena: usize, table: &[i64], input: &[i64], width: usize, zero_work: bool) -> Observation {
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter.initialize_p0_s1_root(initializer, P0S1Profile {
        root_records: 1, setup_request_bytes: 1024, payload_request_bytes: 0,
        initialization_words: 0, terminal_records: 1,
    }).unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = initialized.as_slice()
        else { panic!("X1 initializer must produce its complete callable"); };
    let (entry, environment) = (*entry, environment.clone());
    // Independent frame-path widths: X1 15, FIND 5, this C10 probe 3. This is
    // not an independently derived whole setup allowance: its base is replayed.
    let actual_width = module.functions.values().flat_map(|f| f.blocks.values()).map(|b|
        match b.terminator.as_ref().map(|t| &t.operation) {
            Some(Terminator::Jump { args, .. }) => args.len(),
            Some(Terminator::Branch { then_args, else_args, .. }) => then_args.len().max(else_args.len()),
            _ => 0,
        }).max().unwrap();
    assert_eq!(actual_width, width, "new emitted transfer extent requires a new plan");
    let profile = P0S1Profile {
        root_records: 3,
        setup_request_bytes: interpreter.p0_s1_setup_request(entry, 3).unwrap() + 8 + u64::try_from(width * 16).unwrap(),
        payload_request_bytes: u64::try_from(8 * (table.len() + input.len() + arena)).unwrap(),
        initialization_words: u64::try_from(2 * table.len() + 2 * input.len() + arena).unwrap(),
        terminal_records: 3,
    };
    if zero_work { interpreter.p0_s2_zero_normal_allowance_for_test(); }
    let result = interpreter.execute_with_p0_s2_tasks(entry,
        &[environment.clone(), RuntimeValue::I64(i64::try_from(arena).unwrap())], profile, &[table, input])
        .map(|values| values.iter().map(|v| v.as_i64().unwrap()).collect());
    let receipt = interpreter.p0_s1_receipt().unwrap();
    let first = interpreter.p0_s2_first_failure_for_test();
    let trace = interpreter.p0_s2_source_trace_for_test();
    assert!(!trace.cleanup_budget_overflow);
    let phases = trace.phases[..usize::from(trace.phase_count)].to_vec();
    let receipt = (receipt.published_roots, receipt.released_roots, receipt.live_roots);
    assert_eq!(receipt.0, receipt.1, "every published root must be discharged");
    assert_eq!(receipt.2, 0, "no store root may escape");
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
    Observation { result, receipt, first, phases }
}
fn success(source: &str, arena: usize, table: &[i64], input: &[i64], width: usize) -> Vec<i64> {
    let observed = run(source, arena, table, input, width, false);
    assert_eq!(observed.receipt, (3, 3, 0));
    assert!(observed.first.is_none());
    observed.result.unwrap()
}

const A_K2: [i64; 36] = [1, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2];
const A_K3: [i64; 66] = [1, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 1];
const C_K2_M8: [i64; 36] = [1, 1, 8, 8, 8, 1, 8, 8, 1, 8, 8, 8, 8, 1, 8, 8, 8, 8, 8, 8, 1, 1, 1, 1, 8, 8, 1, 8, 1, 8, 8, 8, 1, 8, 8, 8];
const N2_C03: [i64; 36] = [1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2];
fn comb(table: &[i64], n: i64, q: i64, report: i64, left: i64) {
    assert_eq!(success(X1, 224, table, &[n, q], 15), vec![report]);
    assert_eq!(success(X1QL, 224, table, &[n, q], 15), vec![report, left]);
}
#[test]
fn x1_r4_p1_report_and_actual_q_left() { comb(&A_K2, 9, 3061, 18683383668909059, 2749); }
#[test]
fn x1_r4_p2_report_and_actual_q_left() { comb(&A_K3, 12, 9967, 19045439270899616, 9302); }
#[test]
fn x1_r4_p3_report_and_actual_q_left() { comb(&C_K2_M8, 9, 3061, 18683383668909059, 2749); }
#[test]
fn x1_r4_p4_suspended_report_and_actual_q_left() { comb(&A_K2, 9, 311, 6639944757198482, 0); }
#[test]
fn x1_r4_p5_exact_fuel_report_and_actual_q_left() { comb(&A_K2, 9, 312, 18683383668909059, 0); }
#[test]
fn x1_r4_no_recipe_report_and_actual_q_left() { comb(&N2_C03, 9, 3061, 4426629838132321, 2788); }

#[test]
fn x1_r4_p6_complete_carried_read_census() {
    let module = executable(X1).unwrap();
    Interpreter::validate(&module).unwrap();
    let owner = loop_function(&module);
    let function = &module.functions[owner];
    let region = crate::lir::task_loop::physical_region(function).unwrap();
    let mut reads = 0;
    for (id, data) in function.instructions.iter() {
        if let Instruction::P0S2 { operation, operands } = &data.operation {
            assert_ne!(*operation, P0S2Operation::Import, "the helper must not manufacture a fresh task");
            if *operation != P0S2Operation::ReadTask { continue; }
            reads += 1;
            assert!(matches!(crate::lir::task_loop::exact_root(function, operands[0]).unwrap(), BorrowRoot::ExternalParameter { .. }));
            assert!(matches!(function.values[operands[0]].definition, ValueDefinition::InstructionResult { .. }));
            let block = function.blocks.iter().find_map(|(block, b)| b.instructions.contains(&id).then_some(block)).unwrap();
            assert!(region.blocks.contains(&block.as_u32()));
        }
    }
    assert_eq!(reads, 4, "all four loop-task sites must remain represented");
}

#[test]
fn x1_r4_find_contract_q_zero_through_five_and_threshold_100() {
    let expected = [vec![-1,0,2,0], vec![-1,1,2,0], vec![-1,2,2,0], vec![2,2,1,0], vec![2,2,1,1], vec![2,2,1,2]];
    for q in 0..=5 { assert_eq!(success(FIND, 4, &[11,23,37,41], &[q], 5), expected[q as usize]); }
    assert_eq!(FIND.matches(",30}").count(), 1);
    let alternate = FIND.replacen(",30}", ",100}", 1);
    assert_eq!(success(&alternate, 4, &[11,23,37,41], &[5], 5), vec![-1,4,1,1]);
}

#[test]
fn x1_r4_actual_lending_occurrence_joins_complete_source_targets() {
    for fixture in [X1, FIND] {
        let module = executable(fixture).unwrap();
        let (owner, call) = loan_call(&module);
        let targets = module.private_p0_s1.as_ref().unwrap()
            .task_call_targets(&module, &module.functions[owner], call).unwrap();
        assert_eq!(targets, vec![loop_function(&module)]);
        crate::lir::task_loop::validate_instruction(&module, &module.functions[owner], call,
            &module.functions[owner].instructions[call]).unwrap();
    }
}

#[test]
fn x1_r4_lending_call_arity_corruption_cannot_hide_behind_stored_authority() {
    let mut module = executable(FIND).unwrap();
    let (owner, call) = loan_call(&module);
    let operation = &mut module.functions[owner].instructions[call].operation;
    match operation {
        Instruction::CallStatic { args, .. } => { let value = args[0]; args.push(value); },
        Instruction::CallIndirect { arguments, .. } => { let value = arguments[0]; arguments.push(value); },
        _ => panic!("designated occurrence changed kind"),
    }
    let error = module.private_p0_s1.as_ref().unwrap()
        .task_call_targets(&module, &module.functions[owner], call).unwrap_err();
    assert!(error.to_string().contains("private executable instruction changed"), "{error:#}");
}

#[test]
fn x1_r4_unassociated_indirect_lending_stays_refused() {
    let mut module = executable(FIND).unwrap();
    let (owner, call) = loan_call(&module);
    let target = loop_function(&module);
    let signature = module.abi_signatures.iter().find_map(|(id, row)|
        (row == &module.functions[target].abi_signature).then_some(id)).unwrap();
    let args = match &module.functions[owner].instructions[call].operation {
        Instruction::CallStatic { args, .. } => args.clone(),
        Instruction::CallIndirect { arguments, .. } => arguments.clone(),
        _ => panic!("designated occurrence changed kind"),
    };
    let entry = module.functions[owner].entry_block.unwrap();
    let unassociated = module.functions[owner].blocks[entry].params[0];
    module.functions[owner].instructions[call].operation = Instruction::CallIndirect {
        callee: unassociated, signature, arguments: args,
    };
    module.private_p0_s1 = None;
    let error = crate::lir::task_loop::validate_instruction(&module, &module.functions[owner], call,
        &module.functions[owner].instructions[call]).unwrap_err();
    assert!(error.to_string().contains("task loan escapes through an instruction"), "{error:#}");
}

#[test]
fn x1_r4_preheader_read_is_refused_at_the_shared_scope_gate() {
    let mut module = executable(FIND).unwrap();
    let owner = loop_function(&module);
    let read = module.functions[owner].instructions.iter().find_map(|(id, row)|
        matches!(row.operation, Instruction::P0S2 { operation: P0S2Operation::ReadTask, .. }).then_some(id)).unwrap();
    for (_, block) in module.functions[owner].blocks.iter_mut() { block.instructions.retain(|id| *id != read); }
    let entry = module.functions[owner].entry_block.unwrap();
    module.functions[owner].blocks[entry].instructions.push(read);
    let error = crate::lir::task_loop::validate_instruction(&module, &module.functions[owner], read,
        &module.functions[owner].instructions[read]).unwrap_err();
    assert!(error.to_string().contains("outside the step region"), "{error:#}");
}

#[test]
fn x1_r4_semantic_preheader_read_is_refused_at_the_same_region() {
    let analysis = sequence(FIND).unwrap();
    let plan = &analysis.report().task_loops[0];
    let function = &analysis.source().transport().functions[&plan.definition];
    let (ordinal, instruction) = function.instructions.iter().enumerate().find(|(_, row)|
        matches!(row.operation, super::transport::PrivateOperation::Store { operation: crate::pcg::private_p0_s1::PrivateP0S1Operation::ReadTask, .. })).unwrap();
    let fields = std::collections::BTreeMap::from([(instruction.inputs[0],
        std::collections::BTreeMap::from([(vec![0], plan.root.clone())]))]);
    let error = super::task_loans::instruction(function, plan, &fields, 0,
        u32::try_from(ordinal).unwrap(), instruction).unwrap_err();
    assert!(error.to_string().contains("outside the step region"), "{error:#}");
}

#[test]
fn x1_r4_region_catalogue_refuses_multiple_headers_and_nonheader_reentry() {
    let parameters = vec![true,true,true,false,false,false];
    let mut edges = vec![vec![1], vec![3,4,5], vec![], vec![1], vec![2], vec![2]];
    crate::lir::task_loop::TaskLoopRegion::derive(&edges, &parameters, 0).unwrap();
    edges[3].push(3);
    assert!(crate::lir::task_loop::TaskLoopRegion::derive(&edges, &parameters, 0).unwrap_err().to_string().contains("S1"));
    let mut edges = vec![vec![1], vec![3,4,5], vec![], vec![1], vec![2], vec![2]];
    // D179-O02: create nonheader reentry from the exit; S3 rejects it.
    // This does not remove the exit or replace the separate missing-exit case.
    edges[2].push(3);
    assert!(crate::lir::task_loop::TaskLoopRegion::derive(&edges, &parameters, 0).is_err());
}

#[test]
fn x1_r4_retained_owner_action_cannot_use_the_logical_index() {
    let mut module = executable(FIND).unwrap();
    let owner = loop_function(&module);
    let region = crate::lir::task_loop::physical_region(&module.functions[owner]).unwrap();
    let header = BlockId::from_u32(region.header);
    let mut changed = false;
    for edge in &mut module.functions[owner].ownership_provenance.edge_plans {
        if edge.destination != header { continue; }
        for action in &mut edge.actions {
            if let EdgeOwnershipAction::MoveOwnedIntoPhi { destination_parameter, .. } = action {
                assert_eq!(*destination_parameter, 0);
                *destination_parameter = 1;
                changed = true;
                break;
            }
        }
        if changed { break; }
    }
    assert!(changed, "a genuine owner-to-header action must be reached");
    let error = module.private_p0_s1.as_ref().unwrap().validate_module(&module).unwrap_err();
    assert!(error.to_string().contains("ownership acquisition/drop plan changed"), "{error:#}");
}

#[test]
fn x1_r4_c10_temporary_task_and_length_loans_end_before_take_and_write() {
    let analysis = sequence(C10).unwrap();
    assert_eq!(analysis.report().task_loops.len(), 1);
    assert!(analysis.report().loop_edges.iter().all(|edge| edge.carried.values().all(|ticket| ticket.loan.is_none())));
    let module = executable(C10).unwrap();
    let owner = loop_function(&module);
    let writes = module.functions[owner].instructions.values().filter(|row|
        matches!(row.operation, Instruction::P0S2 { operation: P0S2Operation::Write, .. })).count();
    assert_eq!(writes, 2, "both guard arms must reach their own checked write");
    assert_eq!(success(C10, 4, &[11,23,37,41], &[4], 3), vec![7]);
}

#[test]
fn x1_r4_c10_live_arena_borrow_refuses_at_transfer() {
    sequence(FIND).unwrap();
    let take = "p0_take{p0_take{f,0},1}";
    let retaining = "p0_take{{p0_field{p0_field{f,0},1},p0_take{p0_take{f,0},1}},1}";
    assert!(FIND.matches(take).count() >= 2);
    let source = FIND.replacen(take, retaining, 1);
    let error = match sequence(&source) { Ok(_) => panic!("retained loan was consumed"), Err(error) => error };
    assert!(format!("{error:#}").contains("private sequence transfer overlaps a live loan"), "{error:#}");
}

#[test]
fn x1_r4_entered_find_index_failure_fixes_status_before_cleanup() {
    let observed = run(FIND, 4, &[11], &[2], 5, false);
    assert!(observed.result.is_err());
    assert_eq!(observed.first, Some(crate::lir::types::p0_s2::P0S2Failure::Index));
    assert_eq!(observed.receipt, (3,3,0));
    let fixed = observed.phases.iter().position(|phase| *phase == 1).unwrap();
    let cleaned = observed.phases.iter().position(|phase| *phase == 2).unwrap();
    assert!(fixed < cleaned);
}

#[test]
fn x1_r4_zero_work_early_stop_preserves_first_status_and_closes_roots() {
    // D179-O03: zero remaining ordinary work refuses before loop execution.
    // This is an early status/terminal control, not a reached operation cut.
    let observed = run(FIND, 4, &[11,23,37,41], &[5], 5, true);
    assert!(observed.result.is_err());
    assert_eq!(observed.first, Some(crate::lir::types::p0_s2::P0S2Failure::InterpreterWork));
    let fixed = observed.phases.iter().position(|phase| *phase == 1).unwrap();
    let finished = observed.phases.iter().position(|phase| *phase == 3).unwrap();
    assert!(fixed < finished);
}
