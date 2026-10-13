//! Demo 1, the first L1 run (Claude H card 0003). An outside patch on
//! L1_CUMULATIVE_R8; NOT RUN by the author. COMB_FINDER_F2 (work package G,
//! the F-2 form) compiles through the private store route and runs P1-P5 on
//! the Interpreter under L1 R3's loop prepared class. Oracles: Claude E card
//! 0002 EXPECTED.json. COMB_FINDER_F2QL is a test-only observation variant:
//! its main and comb are byte-identical to F2's, and report also returns q_left.
//! Rebased by Claude C card 0059 onto L1 R6, which needs W1 (nested number
//! tuples) to compile this program: R6 admits the comb's scalar value-position
//! joins (G07) and funds the loop class's 15-value transfer buffer (C220-04).
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::ValueDefinition;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::types::{P0S1Profile, P0S2Operation};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const COMB_F2: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_F2.loom");
const COMB_F2_QL: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_F2QL.loom");
/// X8: the arena length; the two label blocks are cells 38..44 and 134..140.
const M: i64 = 224;
/// L1's loop tests pass steps 65,536. The comb's step has 118 paths and about
/// 46,000 source-node visits over them (card 0003 ADMISSION_WALK.md), so this
/// run keeps L1's path-state bound and states a larger step bound explicitly.
const LIMITS: super::sequence_ownership::PrivateSequenceAnalysisLimits =
    super::sequence_ownership::PrivateSequenceAnalysisLimits {
        path_states: 16_384,
        steps: 1_048_576,
    };

// Task 0 cost tables (EXPECTED.json task_slot0, upper row-major).
const A_K2: [i64; 36] = [1, 1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2];
const A_K3: [i64; 66] = [1, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 1];
const C_K2_M8: [i64; 36] = [1, 1, 8, 8, 8, 1, 8, 8, 1, 8, 8, 8, 8, 1, 8, 8, 8, 8, 8, 8, 1, 1, 1, 1, 8, 8, 1, 8, 1, 8, 8, 8, 1, 8, 8, 8];
const N2_A_K2_C03: [i64; 36] = [1, 1, 1, 2, 2, 1, 2, 2, 1, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2];

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "loom_demo1_comb_{}_{}_{}.loom",
            std::process::id(),
            stamp,
            n
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}
impl Drop for SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["claude".into(), "h".into(), "demo1".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap()
}
fn target() -> SelectedTarget {
    SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap()
}
fn executable(source: &str) -> anyhow::Result<crate::lir::module::LirModule> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(file.path(), context(), target(), LIMITS)
}

/// One invocation on a fresh Interpreter. X7 entry main{m}; task 0 = costs and
/// task 1 = [n, q] (X8). The profile is L1 R3's loop-class plan rule
/// (ALLOCATION_PLANS.md sections 2-3): three roots, the module's own complete
/// setup request plus S2a's 8 B status slot, payload 8*(T+Q+A) and
/// initialization 2T+2Q+A words, with T = costs.len(), Q = 2 and A = m.
fn run(source: &str, costs: &[i64], n: i64, q: i64) -> (Result<Vec<i64>, String>, Option<(u32, u32, u32)>) {
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    // As L1 R3's run_scan: an independent excess allowance for the initializer,
    // which imports no task and creates no store root.
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            P0S1Profile {
                root_records: 1,
                setup_request_bytes: 1024,
                payload_request_bytes: 0,
                initialization_words: 0,
                terminal_records: 1,
            },
        )
        .unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] =
        initialized.as_slice()
    else {
        panic!("source root did not initialize a complete callable");
    };
    let (entry, environment) = (*entry, environment.clone());
    let t = costs.len();
    let a = usize::try_from(M).unwrap();
    // L1 R6 (C220-04): plus the loop class's transfer buffer, as wide as the
    // comb's widest transfer, its 15-value header jump (14 I64 + the arena):
    // 15 x 16 B = 240 B, an independent literal (L1 R6 ALLOCATION_PLANS.md).
    let profile = P0S1Profile {
        root_records: 3,
        setup_request_bytes: interpreter.p0_s1_setup_request(entry, 3).unwrap() + 8 + 240,
        payload_request_bytes: (8 * (t + 2 + a)).try_into().unwrap(),
        initialization_words: (2 * t + 2 * 2 + a).try_into().unwrap(),
        terminal_records: 3,
    };
    let input = [n, q];
    let result = interpreter
        .execute_with_p0_s2_tasks(
            entry,
            &[environment.clone(), RuntimeValue::I64(M)],
            profile,
            &[costs, &input[..]],
        )
        .map(|values| values.iter().map(|value| value.as_i64().unwrap()).collect());
    let receipt = interpreter
        .p0_s1_receipt()
        .map(|r| (r.published_roots, r.released_roots, r.live_roots));
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
    (result, receipt)
}

/// The exact report I64 (F2); report and q_left (F2QL); and for both a closed
/// receipt (3, 3, 0): both task roots and the arena are discharged, the arena
/// exactly once (a second drop refuses; a missing drop leaves a live root).
fn check(costs: &[i64], n: i64, q: i64, report: i64, q_left: i64) {
    let (result, receipt) = run(COMB_F2, costs, n, q);
    assert_eq!(result.unwrap(), vec![report], "F2 report, n = {n}, q = {q}");
    assert_eq!(receipt, Some((3, 3, 0)), "F2 receipt, n = {n}, q = {q}");
    let (result, receipt) = run(COMB_F2_QL, costs, n, q);
    assert_eq!(result.unwrap(), vec![report, q_left], "F2QL report and q_left");
    assert_eq!(receipt, Some((3, 3, 0)), "F2QL receipt, n = {n}, q = {q}");
}

// P1-A-K2 (A-k2 (n9), D1-P1): EXPECTED.json report 18683383668909059 (FOUND), q_left 2749.
#[test]
fn demo1_l1_f2_p1_a_k2_found() {
    check(&A_K2, 9, 3061, 18683383668909059, 2749);
}

// P2-A-K3 (A-k3 (n12), D1-P2): EXPECTED.json report 19045439270899616 (FOUND), q_left 9302.
#[test]
fn demo1_l1_f2_p2_a_k3_found() {
    check(&A_K3, 12, 9967, 19045439270899616, 9302);
}

// P3-C-K2-M8 (C-k2-M8 (n9), D1-P3): EXPECTED.json report 18683383668909059 (FOUND), q_left 2749.
#[test]
fn demo1_l1_f2_p3_c_k2_m8_found() {
    check(&C_K2_M8, 9, 3061, 18683383668909059, 2749);
}

// F4-A-K2-U-MINUS-1 (fuel = exact transitions - 1: SUSPENDED): EXPECTED.json report 6639944757198482 (SUSPENDED), q_left 0.
#[test]
fn demo1_l1_f2_p4_fuel_cut_suspends() {
    check(&A_K2, 9, 311, 6639944757198482, 0);
}

// F5-A-K2-U (fuel = exact transitions: completes with q_left 0): EXPECTED.json report 18683383668909059 (FOUND), q_left 0.
#[test]
fn demo1_l1_f2_p5_exact_fuel_completes() {
    check(&A_K2, 9, 312, 18683383668909059, 0);
}

// N2-A-K2-C03 (A-k2 with c(0,3)=1 only (D1-N2)): EXPECTED.json report 4426629838132321 (NO_RECIPE_MATCH), q_left 2788.
#[test]
fn demo1_l1_f2_seam_n2_a_k2_c03_no_recipe_match() {
    check(&N2_A_K2_C03, 9, 3061, 4426629838132321, 2788);
}

// P6 (L2 design section 4): TRI/TEETH read through an index containing `if`.
// The validated module has one looped function; at least one ReadTask uses an
// Import result defined in another block (dominance, not an edge value), and
// every ReadTask operand is an Import result. Interpreter::validate accepting
// the module is the shared-validator part of the check.
#[test]
fn demo1_l1_f2_p6_reads_use_imports_across_value_if_joins() {
    let module = executable(COMB_F2).unwrap();
    Interpreter::validate(&module).unwrap();
    let looped: Vec<_> = module
        .functions
        .values()
        .filter(|function| function.blocks.len() > 1)
        .collect();
    assert_eq!(looped.len(), 1, "exactly one looped function");
    let function = looped[0];
    let block_of = |instruction| {
        function
            .blocks
            .iter()
            .find_map(|(block, data)| data.instructions.contains(&instruction).then_some(block))
    };
    let (mut reads, mut across) = (0usize, 0usize);
    for (id, data) in function.instructions.iter() {
        let crate::lir::inst::Instruction::P0S2 { operation: P0S2Operation::ReadTask, operands } =
            &data.operation
        else {
            continue;
        };
        reads += 1;
        let ValueDefinition::InstructionResult { instruction: import, .. } =
            function.values[operands[0]].definition
        else {
            panic!("a task operand is not an instruction result");
        };
        assert!(matches!(
            function.instructions[import].operation,
            crate::lir::inst::Instruction::P0S2 { operation: P0S2Operation::Import, .. }
        ));
        if block_of(import) != block_of(id) {
            across += 1;
        }
    }
    assert!(reads >= 4, "the step's four read sites");
    assert!(across >= 1, "no read used an import across a value-if join");
}
