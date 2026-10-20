//! L1 R0/R1 private loop transport and sequence controls: NOT RUN by the
//! outside author.
//! Genuine textual source only. Each subject also carries a real store
//! operation, so it stays on the private store route rather than core-only.
use super::semantic::SemanticType;
use super::transport::{
    PrivateFunction, PrivateTerminator as T, PrivateTransportProgram, PrivateValueOrigin as V,
};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::private_p0_s1::PrivateP0MonoNode;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

// Scalar countdown: f = {k, acc}; one exit site and one backedge.
const COUNT: &str = concat!(
    "fn{main,{n},p0_field{{count{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
    "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
    "count{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}"
);
// Nested 2x2 frame: f = {{k, z}, {acc, d}}. Recursive flattening would lose it.
const WALK: &str = concat!(
    "fn{main,{n},p0_field{{walk{{{n,0},{0,1}}},p0_drop{p0_zero{n}}},0}}\n",
    "fn{walk,{f},if{eq{p0_field{p0_field{f,0},0},0},p0_field{p0_field{f,1},0},",
    "walk{{{sub{p0_field{p0_field{f,0},0},1},p0_field{p0_field{f,0},1}},",
    "{add{p0_field{p0_field{f,1},0},p0_field{p0_field{f,1},1}},p0_field{p0_field{f,1},1}}}}}}"
);
// FIND-style: two literal exit sites share one exit join.
const FIND: &str = concat!(
    "fn{main,{n},p0_field{{find{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
    "fn{find,{f},if{eq{p0_field{f,0},0},0,if{eq{p0_field{f,0},p0_field{f,1}},1,",
    "find{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}}"
);
// LF-SCAN R0 (L1_DESIGN.md section 4): f = {{i,{s,q}},a}, no task loan in the
// frame; task 0 holds T, task 1 holds [q]; exit e = {a,{i,{s,{q,r}}}}.
const SCAN: &str = concat!(
    "fn{main,{n},report{scan{{{0,{0,p0_task_read{p0_import{1},0}}},p0_zero{n}}}}}\n",
    "fn{scan,{f},if{eq{p0_field{p0_field{f,0},0},p0_length{p0_field{f,1}}},",
    "{p0_take{f,1},{p0_field{p0_field{f,0},0},{p0_field{p0_field{p0_field{f,0},1},0},",
    "{p0_field{p0_field{p0_field{f,0},1},1},1}}}},",
    "if{eq{p0_field{p0_field{p0_field{f,0},1},1},0},",
    "{p0_take{f,1},{p0_field{p0_field{f,0},0},{p0_field{p0_field{p0_field{f,0},1},0},{0,2}}}},",
    "scan{{{add{p0_field{p0_field{f,0},0},1},",
    "{add{p0_field{p0_field{p0_field{f,0},1},0},p0_task_read{p0_import{0},p0_field{p0_field{f,0},0}}},",
    "sub{p0_field{p0_field{p0_field{f,0},1},1},1}}},",
    "p0_write{p0_take{f,1},p0_field{p0_field{f,0},0},",
    "add{p0_field{p0_field{p0_field{f,0},1},0},p0_task_read{p0_import{0},p0_field{p0_field{f,0},0}}}}}}}}}\n",
    "fn{report,{e},p0_field{{{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{e,1},0},",
    "{p0_field{p0_field{p0_field{p0_field{e,1},1},1},1},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},",
    "add{add{p0_read{p0_field{e,0},0},mul{p0_read{p0_field{e,0},1},1000}},",
    "add{mul{p0_read{p0_field{e,0},2},1000000},mul{p0_read{p0_field{e,0},3},1000000000}}}}}}},",
    "p0_drop{p0_take{e,0}}},0}}"
);
const LIMITS: super::sequence_ownership::PrivateSequenceAnalysisLimits =
    super::sequence_ownership::PrivateSequenceAnalysisLimits {
        path_states: 16_384,
        steps: 65_536,
    };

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
            "loom_l1_r0_source_{}_{}_{}.loom",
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
        vec!["claude".into(), "l1".into(), "r0".into()],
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
fn transport(source: &str) -> anyhow::Result<PrivateTransportProgram> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_transport_for_target(file.path(), context(), target())
}
fn sequence(
    source: &str,
) -> anyhow::Result<super::sequence_ownership::PrivateSequenceOwnershipProgram> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_sequence_ownership_for_target(file.path(), context(), target(), LIMITS)
}
fn sequence_error(source: &str) -> String {
    match sequence(source) {
        Ok(_) => panic!("the loop sequence analysis admitted {source}"),
        Err(error) => format!("{error:#}"),
    }
}
fn executable(source: &str) -> anyhow::Result<crate::lir::module::LirModule> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(file.path(), context(), target(), LIMITS)
}
/// S-1: link with an exact selected root other than `main` (the M2 texts use
/// the translator's `m2_fn0`).
fn executable_rooted(
    source: &str,
    root: &str,
) -> anyhow::Result<crate::lir::module::LirModule> {
    let file = SourceFile::new(source);
    let context = SourceCompilationIdentityContextV1::new(
        vec!["claude".into(), "l1".into(), "s1".into()],
        vec![root.into()],
        vec![],
    )
    .unwrap();
    Linker::new().link_p0_s1_executable_lir_for_target(file.path(), context, target(), LIMITS)
}
/// `p0/tests.rs` executable_fund_setup: fund the module's own complete setup
/// reserve on top of the store request; no exact oracle is claimed.
fn fund(
    interpreter: &crate::lir::interpreter::Interpreter<'_>,
    entry: crate::lir::ids::LirFunctionId,
    mut profile: crate::lir::types::P0S1Profile,
) -> crate::lir::types::P0S1Profile {
    let store = crate::lir::types::P0S1Profile::setup_request(profile.root_records).unwrap();
    let complete = interpreter
        .p0_s1_setup_request(entry, profile.root_records)
        .unwrap();
    profile.setup_request_bytes = profile
        .setup_request_bytes
        .checked_add(complete - store)
        .unwrap();
    profile
}
/// `p0/tests.rs` executable_run for one store root: initialize, run the S1
/// profile, compare the I64 results and close every root.
fn run_s1(source: &str, n: i64, expected: &[i64]) {
    run_s1_module(&executable(source).unwrap(), source, n, expected, true);
}
/// S-1 (contract section 2.2a): the same run on an already linked module. A
/// store-free scalar loop publishes and releases no store root.
fn run_s1_module(
    module: &crate::lir::module::LirModule,
    source: &str,
    n: i64,
    expected: &[i64],
    store_root: bool,
) {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let mut interpreter = Interpreter::validate(module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            fund(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
        )
        .unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] =
        initialized.as_slice()
    else {
        panic!("source root did not initialize a complete callable");
    };
    let (entry, environment) = (*entry, environment.clone());
    let profile = P0S1Profile {
        root_records: 1,
        setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
        payload_request_bytes: 128,
        initialization_words: 16,
        terminal_records: 1,
    };
    let values = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(n)],
            fund(&interpreter, entry, profile),
        )
        .unwrap();
    assert_eq!(
        values
            .iter()
            .map(|value| value.as_i64().unwrap())
            .collect::<Vec<_>>(),
        expected,
        "{source}"
    );
    let receipt = interpreter.p0_s1_receipt().unwrap();
    let roots = if store_root { 1 } else { 0 };
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (roots, roots, 0)
    );
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}
fn jumps_to(function: &PrivateFunction, target: u32) -> Vec<u32> {
    function
        .blocks
        .iter()
        .enumerate()
        .filter_map(|(source, block)| match &block.terminator {
            Some(T::Jump { target: to, .. }) if *to == target => Some(source as u32),
            _ => None,
        })
        .collect()
}
/// A loop header is entered from an earlier block and from a later one (the
/// backedge). A value-position join is entered only from earlier blocks.
fn headers(function: &PrivateFunction) -> Vec<u32> {
    (0..function.blocks.len() as u32)
        .filter(|&header| {
            let incoming = jumps_to(function, header);
            incoming.iter().any(|&source| source < header)
                && incoming.iter().any(|&source| source > header)
        })
        .collect()
}
fn loop_function(program: &PrivateTransportProgram) -> &PrivateFunction {
    let mut loops = program
        .transport()
        .functions
        .values()
        .filter(|function| !headers(function).is_empty());
    let function = loops.next().expect("one lowered private loop");
    assert!(loops.next().is_none(), "exactly one lowered private loop");
    function
}
fn exit_block(function: &PrivateFunction) -> u32 {
    let returns: Vec<_> = function
        .blocks
        .iter()
        .enumerate()
        .filter_map(|(block, data)| match &data.terminator {
            Some(T::Return(value)) => Some((block as u32, *value)),
            _ => None,
        })
        .collect();
    assert_eq!(returns.len(), 1, "one normal return after the loop");
    let (block, value) = returns[0];
    assert_eq!(function.blocks[block as usize].parameter, Some(value));
    assert_eq!(function.values[value.0 as usize].origin, V::Join(block));
    block
}
fn header_state(function: &PrivateFunction) -> SemanticType {
    let header = headers(function);
    assert_eq!(header.len(), 1, "one loop header");
    let state = function.blocks[header[0] as usize]
        .parameter
        .expect("the header carries the declared state");
    assert_eq!(function.values[state.0 as usize].origin, V::Join(header[0]));
    function.values[state.0 as usize].semantic.clone()
}
fn pair() -> SemanticType {
    SemanticType::Product(vec![SemanticType::I64, SemanticType::I64])
}

// L1R0-T01
#[test]
fn l1_r0_private_tail_loop_lowers_to_header_backedge_and_exit() {
    let program = transport(COUNT).unwrap();
    program.validate_transport(program.transport()).unwrap();
    super::transport::validate_cfg_for_test(program.transport()).unwrap();
    let function = loop_function(&program);
    assert_eq!(header_state(function), pair());
    let header = headers(function)[0];
    assert_eq!(
        jumps_to(function, header).len(),
        2,
        "the entry edge and exactly one backedge"
    );
    let exit = exit_block(function);
    assert_eq!(jumps_to(function, exit).len(), 1);
    assert_eq!(function.contract.signature.output, SemanticType::I64);
    // Inl/Inr become edges: no Sum value is materialized anywhere.
    assert!(program.transport().functions.values().all(|function| {
        function
            .values
            .iter()
            .all(|value| !matches!(value.semantic, SemanticType::Sum(_)))
    }));
}

// L1R0-T02
#[test]
fn l1_r0_nested_product_frame_state_is_the_unflattened_parameter() {
    let program = transport(WALK).unwrap();
    let function = loop_function(&program);
    let state = header_state(function);
    assert_eq!(state, SemanticType::Product(vec![pair(), pair()]));
    // The state is exactly the helper's one declared parameter.
    let (_, parameters) = super::semantic::closure_body_parameters(
        function.contract.signature.input.clone(),
        1,
    )
    .unwrap();
    assert_eq!(parameters, vec![state]);
}

// L1R0-T03
#[test]
fn l1_r0_two_exit_sites_share_one_exit_schema() {
    let program = transport(FIND).unwrap();
    let function = loop_function(&program);
    assert_eq!(header_state(function), pair());
    let exit = exit_block(function);
    let sources = jumps_to(function, exit);
    assert_eq!(sources.len(), 2, "both inl sites reach one exit join");
    for source in sources {
        let Some(T::Jump { value, .. }) = &function.blocks[source as usize].terminator else {
            unreachable!("jumps_to returned a non-jump")
        };
        assert_eq!(
            function.values[value.0 as usize].semantic,
            function.contract.signature.output
        );
    }
    assert_eq!(jumps_to(function, headers(function)[0]).len(), 2);
}

// L1R3-T04 (flips R2's T04): LF-SCAN passes the loop sequence fixed point,
// emits one LIR block per private block with owned arena phis, admits under
// the loop prepared class and runs to completion: q = 4 completes the scan.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r3_lf_scan_runs_under_the_loop_prepared_class() {
    let program = transport(SCAN).unwrap();
    let function = loop_function(&program);
    let helper = function.definition;
    let header = headers(function)[0];
    let scalars = SemanticType::Product(vec![SemanticType::I64, pair()]);
    assert_eq!(
        header_state(function),
        SemanticType::Product(vec![scalars, SemanticType::P0I64Sequence])
    );
    let exit = SemanticType::Product(vec![
        SemanticType::P0I64Sequence,
        SemanticType::Product(vec![
            SemanticType::I64,
            SemanticType::Product(vec![SemanticType::I64, pair()]),
        ]),
    ]);
    assert_eq!(function.contract.signature.output, exit);
    assert_eq!(jumps_to(function, exit_block(function)).len(), 2);

    let analysis = sequence(SCAN).unwrap();
    analysis
        .validate_target(analysis.source().target())
        .unwrap();
    let report = analysis.report();
    let edges: Vec<_> = report
        .loop_edges
        .iter()
        .filter(|edge| edge.definition == helper)
        .collect();
    let entries: Vec<_> = edges.iter().filter(|edge| !edge.backedge).collect();
    let backedges: Vec<_> = edges.iter().filter(|edge| edge.backedge).collect();
    assert_eq!((entries.len(), backedges.len()), (1, 1));
    // The one arena slot: frame field 1, the helper's own parameter root,
    // carried loan-free on entry and back on the backedge.
    for edge in entries.iter().chain(&backedges) {
        assert_eq!(edge.header, header);
        assert_eq!(edge.carried.len(), 1);
        let (path, ticket) = edge.carried.iter().next().unwrap();
        assert_eq!(path, &vec![1u16]);
        assert!(ticket.loan.is_none());
        assert_eq!(edge.live.len(), 1);
    }
    assert_eq!(
        entries[0].carried.values().next().unwrap().root,
        backedges[0].carried.values().next().unwrap().root
    );
    assert_eq!(
        report
            .exits
            .iter()
            .filter(|exit| exit.definition == helper)
            .count(),
        2,
        "the complete and suspended exits"
    );

    let module = executable(SCAN).unwrap();
    // The loop helper is the one LIR function with more than one block; its
    // header and exit each take the arena through an owned phi.
    let looped: Vec<_> = module
        .functions
        .values()
        .filter(|function| function.blocks.len() > 1)
        .collect();
    assert_eq!(looped.len(), 1);
    assert_eq!(looped[0].ownership_provenance.phis.len(), 2);
    // R2 oracle (L_SLICE_R2.md:462-471): (s, i, reason, q_left, trace). The
    // loop class pre-creates the scan and report initializers' environments.
    // R5 (F0007-01): funded from the frozen plan, never the module. R6
    // (C220-04): 840 B = 760 + the 80 B transfer buffer (5 values of 16 B).
    assert_eq!(std::mem::size_of::<crate::lir::interpreter::RuntimeValue>(), 16);
    let run = run_scan(4, 840, None);
    assert_eq!(run.setup, 752);
    assert_eq!(run.result.unwrap(), vec![112, 4, 1, 0, 112_071_034_011]);
    assert_eq!(run.receipt, Some((3, 3, 0)));
    // R5 (F0007-02): both loop-class word buffers are observed once each and
    // released by identity; S2a's own capture record is never attempted.
    assert_eq!(run.trace.prefix.attempts & 16, 0);
    assert_eq!(run.words.words.attempts, 0b1_0011);
    assert_eq!(run.words.constructions, 2);
    for record in run.words.words.records[..2].iter().chain(&run.words.words.records[4..5]) {
        assert_eq!((record.acquired, record.released), (1, 1));
        assert_eq!(record.release_identity, record.identity);
    }
    // R6 (C220-04): every transfer moved through the one buffer secured
    // before entry (the exit join's 5 values are the widest); it never grew.
    assert_eq!(run.words.words.records[4].requested_bytes, 80);
    assert!(run.words.transfers > 0);
    assert_eq!(run.words.transfer_regrowths, 0);
    // R10 (C227-01): a successful run has no first status when the transfer
    // buffer's cleanup begins.
    assert_eq!(run.words.transfer_cleanup_entry_failure, None);
}

// L1R3-T17: the fuel cut. With q = 2 the scan suspends after two completed
// microsteps; fuel is program data, so this is the reason-2 exit, not an
// interpreter limit.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r3_lf_scan_fuel_cut_suspends_with_its_partial_trace() {
    for (q, expected) in [
        (0, vec![0, 0, 2, 0, 0]),
        (2, vec![34, 2, 2, 0, 34_011]),
        (5, vec![112, 4, 1, 1, 112_071_034_011]),
    ] {
        let run = run_scan(q, 840, None);
        assert_eq!(run.result.unwrap(), expected, "q = {q}");
        assert_eq!(run.receipt, Some((3, 3, 0)), "q = {q}");
    }
}

// L1R3-T18: a plan one byte short of the frozen loop-class setup (840 B in
// R6) refuses with SetupBudget before any acquisition (R5, F0007-01): no
// prefix attempt, and the entry state and previous receipt are unchanged.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r3_lf_scan_one_short_plan_refuses_before_preparation() {
    let run = run_scan(4, 839, None);
    assert_eq!(run.setup, 752);
    assert_eq!(run.result.unwrap_err(), "P0-S1 setup request is not funded");
    assert_eq!(run.trace.prefix.attempts, 0);
    assert_eq!(run.words.words.attempts, 0);
    assert!(!run.trace.source_entered);
    assert_eq!(run.state.0, run.state.1);
    assert_eq!(run.receipt, run.prior);
}

/// One LF-SCAN invocation's observations.
#[cfg(target_pointer_width = "64")]
struct ScanRun {
    result: Result<Vec<i64>, String>,
    receipt: Option<(u32, u32, u32)>,
    prior: Option<(u32, u32, u32)>,
    /// The module's own complete setup request for three roots (observed,
    /// never used as funding).
    setup: u64,
    /// `p0_s1_entry_state_for_test` before and after the invocation.
    state: (
        (u64, u32, u32, usize, usize, usize),
        (u64, u32, u32, usize, usize, usize),
    ),
    trace: crate::lir::interpreter::P0S2SourceTrace,
    words: crate::lir::interpreter::P0L1LoopWordTrace,
}

/// One LF-SCAN invocation on a fresh Interpreter. The profile is the loop
/// class plan (ALLOCATION_PLANS.md): three roots, payload 8*(T+Q+A),
/// initialization 2T+2Q+A words, and a literal setup amount (840 B is the
/// R6 plan: 640 + 56 + 64 + the 80 B transfer buffer). An optional loop-class
/// fault is armed.
#[cfg(target_pointer_width = "64")]
fn run_scan(
    q: i64,
    setup_request_bytes: u64,
    fault: Option<crate::lir::interpreter::P0L1LoopFault>,
) -> ScanRun {
    const T4: [i64; 4] = [11, 23, 37, 41];
    run_prepared(SCAN, &T4, &[q], setup_request_bytes, fault)
}

/// R6: the same invocation for any loop-class subject with entry main{n},
/// n = 4, task 0 = `table` and task 1 = `fuel`.
#[cfg(target_pointer_width = "64")]
fn run_prepared(
    source: &str,
    table: &[i64],
    fuel: &[i64],
    setup_request_bytes: u64,
    fault: Option<crate::lir::interpreter::P0L1LoopFault>,
) -> ScanRun {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    // As s2_source_tests::entry: an independent excess allowance for the
    // initializer, which imports no task and creates no store root.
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
    let setup = interpreter.p0_s1_setup_request(entry, 3).unwrap();
    let (t, q) = (table.len(), fuel.len());
    let profile = P0S1Profile {
        root_records: 3,
        setup_request_bytes,
        payload_request_bytes: (8 * (t + q + 4)).try_into().unwrap(),
        initialization_words: (2 * t + 2 * q + 4).try_into().unwrap(),
        terminal_records: 3,
    };
    let closed = |receipt: Option<crate::lir::types::P0S1Receipt>| {
        receipt.map(|r| (r.published_roots, r.released_roots, r.live_roots))
    };
    let prior = closed(interpreter.p0_s1_receipt());
    let before = interpreter.p0_s1_entry_state_for_test();
    interpreter.p0_l1_loop_fault_for_test(fault);
    let result = interpreter
        .execute_with_p0_s2_tasks(
            entry,
            &[environment.clone(), RuntimeValue::I64(4)],
            profile,
            &[table, fuel],
        )
        .map(|values| values.iter().map(|value| value.as_i64().unwrap()).collect());
    let receipt = closed(interpreter.p0_s1_receipt());
    let after = interpreter.p0_s1_entry_state_for_test();
    let trace = interpreter.p0_s2_source_trace_for_test();
    let words = interpreter.p0_l1_loop_trace_for_test();
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
    ScanRun {
        result,
        receipt,
        prior,
        setup,
        state: (before, after),
        trace,
        words,
    }
}

// L1R3-T16 (E05-1): only the contract's selected unary root becomes a loop.
// R5 (F0007-03) pins the outcome: the nested tail-recursive lambda builds no
// Iterate (it takes the recursive Curry; before L1 the private route ran no
// TCO, so it built none either).
#[test]
fn l1_r3_nested_tail_recursive_lambda_is_not_a_loop() {
    assert_eq!(iterates(COUNT).unwrap(), 1);
    let source = "fn{main,{n},let{g,fn{walk,{k},if{eq{k,0},0,walk{sub{k,1}}}},p0_field{{g{n},p0_drop{p0_zero{n}}},0}}}";
    assert_eq!(iterates(source).unwrap(), 0, "{source}");
}

// L1R0-T05
#[test]
fn l1_r0_loop_transport_mutations_refuse() {
    let program = transport(COUNT).unwrap();
    let definition = loop_function(&program).definition;
    let header = headers(loop_function(&program))[0];
    let exit = exit_block(loop_function(&program));

    // The header value claims to be the entry parameter.
    let mut changed = program.transport().clone();
    let function = changed.functions.get_mut(&definition).unwrap();
    let state = function.blocks[header as usize].parameter.unwrap();
    function.values[state.0 as usize].origin = V::Parameter;
    assert!(super::transport::validate_cfg_for_test(&changed).is_err());
    assert!(program.validate_transport(&changed).is_err());

    // The backedge delivers the state to the exit join instead of the header.
    let mut changed = program.transport().clone();
    let function = changed.functions.get_mut(&definition).unwrap();
    let backedge = jumps_to(function, header)
        .into_iter()
        .find(|&source| source > header)
        .unwrap();
    let Some(T::Jump { target, .. }) = &mut function.blocks[backedge as usize].terminator else {
        unreachable!("the backedge is a jump")
    };
    *target = exit;
    assert!(super::transport::validate_cfg_for_test(&changed).is_err());
    assert!(program.validate_transport(&changed).is_err());
}

fn iterates(source: &str) -> anyhow::Result<usize> {
    let file = SourceFile::new(source);
    let program = Linker::new().link_p0_s1_monomorphic_with_source_identity(file.path(), context())?;
    Ok(program
        .module()
        .graph
        .nodes
        .values()
        .filter(|node| matches!(node, PrivateP0MonoNode::Iterate { .. }))
        .count())
}

// L1R0-T06
#[test]
fn l1_r0_non_tail_and_two_parameter_recursion_are_not_loops() {
    // The positive keeps the negatives from passing vacuously.
    assert_eq!(iterates(COUNT).unwrap(), 1);
    for source in [
        concat!(
            "fn{main,{n},p0_field{{tri{n},p0_drop{p0_zero{n}}},0}}\n",
            "fn{tri,{n},if{eq{n,0},0,add{n,tri{sub{n,1}}}}}"
        ),
        concat!(
            "fn{main,{n},p0_field{{sum{n,0},p0_drop{p0_zero{n}}},0}}\n",
            "fn{sum,{n,acc},if{eq{n,0},acc,sum{sub{n,1},add{acc,n}}}}"
        ),
    ] {
        // Either refused earlier as before L1, or elaborated without Iterate.
        assert!(!matches!(iterates(source), Ok(count) if count > 0), "{source}");
    }
}

// L1R0-T07
#[test]
fn l1_r0_frame_task_loan_still_refuses_at_the_s2a_boundary() {
    let source = concat!(
        "fn{main,{n},p0_field{{tl{{p0_import{0},n}},p0_drop{p0_zero{n}}},0}}\n",
        "fn{tl,{f},if{eq{p0_field{f,1},0},0,tl{{p0_field{f,0},sub{p0_field{f,1},1}}}}}"
    );
    let error = match transport(source) {
        Ok(_) => panic!("a frame task loan crossed the S2a callable boundary"),
        Err(error) => format!("{error:#}"),
    };
    assert!(
        error.contains("S2a task loan cannot cross a source callable boundary"),
        "{error}"
    );
}

// L1R1-T08: first-profile admission (owner Q2). A step that acquires a store
// root refuses, whether it replaces the carried arena or leaves the new one
// outside the state. These would otherwise reach the backedge-differs and
// owner-outside-the-state transfer checks, which stay as defensive guards.
#[test]
fn l1_r1_loop_step_acquisition_refuses() {
    for source in [
        concat!(
            "fn{main,{n},p0_drop{p0_take{swap{{n,p0_zero{n}}},1}}}\n",
            "fn{swap,{f},if{eq{p0_field{f,0},0},{0,p0_take{f,1}},",
            "swap{{sub{p0_field{f,0},1},p0_take{{p0_zero{1},p0_drop{p0_take{f,1}}},0}}}}}"
        ),
        concat!(
            "fn{main,{n},p0_drop{p0_take{leak{{n,p0_zero{n}}},1}}}\n",
            "fn{leak,{f},if{eq{p0_field{f,0},0},{0,p0_take{f,1}},",
            "leak{{p0_field{{sub{p0_field{f,0},1},p0_zero{1}},0},p0_take{f,1}}}}}"
        ),
    ] {
        let error = sequence_error(source);
        assert!(
            error.contains("private loop step acquires storage outside the first loop profile"),
            "{error}"
        );
    }
}

// L1R1-T09: the next frame carries a borrowed arena field, not the owner.
#[test]
fn l1_r1_loop_transfer_of_a_borrowed_field_refuses() {
    let source = concat!(
        "fn{main,{n},p0_drop{p0_take{keep{{n,p0_zero{n}}},1}}}\n",
        "fn{keep,{f},if{eq{p0_field{f,0},0},{0,p0_take{f,1}},",
        "keep{{sub{p0_field{f,0},1},p0_field{f,1}}}}}"
    );
    let error = sequence_error(source);
    assert!(
        error.contains("private loop transfer carries a borrowed sequence field"),
        "{error}"
    );
}

// L1R1-T10: a step that calls another source function evaluates its
// initializer (a generated environment), so it refuses in the first profile.
#[test]
fn l1_r1_loop_step_call_refuses() {
    let source = concat!(
        "fn{main,{n},p0_field{{count{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
        "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
        "count{{sub{p0_field{f,0},1},inc{p0_field{f,1}}}}}}\n",
        "fn{inc,{x},add{x,1}}"
    );
    let error = sequence_error(source);
    assert!(
        error.contains("private loop step acquires storage outside the first loop profile"),
        "{error}"
    );
}

// L1R1-T11 (analysis level only; G04): the scalar loops pass the sequence
// fixed point with one entry and one backedge each, carrying no owner, and the
// report replays. Execution is admitted separately: since S-1 (contract
// section 2.2a) a scalar-only frame is an admitted scalar loop (L1R4-T13).
#[test]
fn l1_r1_scalar_loops_reach_the_header_fixed_point() {
    for source in [COUNT, WALK, FIND] {
        let analysis = sequence(source).unwrap();
        analysis
            .validate_target(analysis.source().target())
            .unwrap();
        let report = analysis.report();
        let entries = report.loop_edges.iter().filter(|edge| !edge.backedge).count();
        let backedges = report.loop_edges.iter().filter(|edge| edge.backedge).count();
        assert_eq!((entries, backedges), (1, 1), "{source}");
        assert!(
            report
                .loop_edges
                .iter()
                .all(|edge| edge.carried.is_empty() && edge.live.is_empty()),
            "{source}"
        );
    }
}

// L1R1-T12: an acyclic branch gets no loop records and still replays. This is
// not a report-equality control (G05): equality with the pre-L1 report rests
// on the S1 suite's own assertions for this fixture (p0/tests.rs:1203-1243).
#[test]
fn l1_r1_acyclic_branch_has_no_loop_records() {
    let analysis =
        sequence("fn{main,{n},if{eq{n,0},p0_drop{p0_zero{0}},p0_drop{p0_zero{n}}}}").unwrap();
    analysis
        .validate_target(analysis.source().target())
        .unwrap();
    assert!(analysis.report().loop_edges.is_empty());
    assert!(!analysis.report().exits.is_empty());
}

fn executable_error(source: &str) -> String {
    match executable(source) {
        Ok(_) => panic!("the loop emitter admitted {source}"),
        Err(error) => format!("{error:#}"),
    }
}

// L1R4-T13 (flips R2's T13; G04), S-1 (contract section 2.2a): a two-arena
// frame carried in place passes the sequence analysis but refuses at frame
// admission, the gate before any loop is emitted. The scalar-only frame
// (COUNT) is an admitted S-1 scalar loop and runs on S1; COUNT's own `main`
// still publishes and drops one store root. Renamed from
// `l1_r4_frame_admission_refuses_zero_and_two_arena_frames`.
#[test]
fn l1_r4_frame_admission_refuses_two_arenas_and_admits_s1_count() {
    let two = concat!(
        "fn{main,{n},both{two{{n,{p0_zero{n},p0_zero{n}}}}}}\n",
        "fn{two,{f},if{eq{p0_field{f,0},0},p0_take{f,1},",
        "two{{sub{p0_field{f,0},1},p0_take{f,1}}}}}\n",
        "fn{both,{p},p0_field{{p0_drop{p0_take{p,0}},p0_drop{p0_take{p,1}}},0}}"
    );
    assert!(sequence(two).is_ok(), "{two}");
    let error = executable_error(two);
    assert!(
        error.contains("private loop frame admission requires at most one exclusive arena"),
        "{error}"
    );
    assert!(sequence(COUNT).is_ok(), "{}", COUNT);
    for n in [0, 1, 4] {
        run_s1(COUNT, n, &[n]);
    }
}

// The one-arena S1 subject shared by L1R2-T14 and L1R4-T22.
const HOLD: &str = concat!(
    "fn{main,{n},fin{hold{{n,p0_zero{n}}}}}\n",
    "fn{hold,{f},if{eq{p0_field{f,0},0},{p0_length{p0_field{f,1}},p0_take{f,1}},",
    "hold{{sub{p0_field{f,0},1},p0_take{f,1}}}}}\n",
    "fn{fin,{e},p0_field{{p0_field{e,0},p0_drop{p0_take{e,1}}},0}}"
);

// L1R2-T14: the arena crosses the header and exit as owned phis. hold{{n,a}}
// takes the arena once per microstep and returns its length with it; fin reads
// the length and drops the arena exactly once.
#[test]
fn l1_r2_owned_arena_loop_executes_on_the_interpreter() {
    let source = HOLD;
    let module = executable(source).unwrap();
    let looped: Vec<_> = module
        .functions
        .values()
        .filter(|function| function.blocks.len() > 1)
        .collect();
    assert_eq!(looped.len(), 1);
    // Header and exit each take the arena through one owned phi, with one
    // incoming edge per predecessor jump: entry + backedge, and one exit.
    let phis = &looped[0].ownership_provenance.phis;
    assert_eq!(phis.len(), 2);
    let mut incoming: Vec<_> = phis.values().map(|phi| phi.incoming.len()).collect();
    incoming.sort();
    assert_eq!(incoming, vec![1, 2]);
    for n in [0, 1, 4] {
        run_s1(source, n, &[n]);
    }
}

// L1R2-T15: a checked fault inside the step, while the arena is owned by the
// header phi, refuses the invocation and still discharges the arena exactly
// once (the loop-site cleanup rows). One microstep completes normally.
#[test]
fn l1_r2_fault_inside_the_loop_releases_the_carried_arena() {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    // f = {{k, acc}, a}; acc grows by 2^62 per microstep, so the second
    // microstep's checked add overflows before the arena is taken.
    let source = concat!(
        "fn{main,{n},fin{boom{{{n,0},p0_zero{n}}}}}\n",
        "fn{boom,{f},if{eq{p0_field{p0_field{f,0},0},0},",
        "{p0_field{p0_field{f,0},1},p0_take{f,1}},",
        "boom{{{sub{p0_field{p0_field{f,0},0},1},",
        "add{p0_field{p0_field{f,0},1},4611686018427387904}},p0_take{f,1}}}}}\n",
        "fn{fin,{e},p0_field{{p0_field{e,0},p0_drop{p0_take{e,1}}},0}}"
    );
    run_s1(source, 1, &[4_611_686_018_427_387_904]);
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            fund(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
        )
        .unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] =
        initialized.as_slice()
    else {
        panic!("source root did not initialize a complete callable");
    };
    let (entry, environment) = (*entry, environment.clone());
    let profile = P0S1Profile {
        root_records: 1,
        setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
        payload_request_bytes: 128,
        initialization_words: 16,
        terminal_records: 1,
    };
    assert!(interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(4)],
            fund(&interpreter, entry, profile),
        )
        .is_err());
    let receipt = interpreter.p0_s1_receipt().unwrap();
    assert_eq!(
        (
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots
        ),
        (1, 1, 0)
    );
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}

// L1R4-T19 (G01): first-profile admission covers the exit arms as well as the
// continuing arm. A call, a store root and a store root inside an exit-value
// if, each only on an exit arm, refuse at the sequence analysis.
#[test]
fn l1_r4_exit_arm_acquisition_refuses() {
    for source in [
        concat!(
            "fn{main,{n},p0_field{{cnt{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
            "fn{cnt,{f},if{eq{p0_field{f,0},0},inc{p0_field{f,1}},",
            "cnt{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}\n",
            "fn{inc,{x},add{x,1}}"
        ),
        concat!(
            "fn{main,{n},p0_drop{p0_take{ex{{n,p0_zero{n}}},1}}}\n",
            "fn{ex,{f},if{eq{p0_field{f,0},0},{0,p0_take{{p0_zero{1},p0_drop{p0_take{f,1}}},0}},",
            "ex{{sub{p0_field{f,0},1},p0_take{f,1}}}}}"
        ),
        concat!(
            "fn{main,{n},p0_drop{p0_take{ey{{n,p0_zero{n}}},1}}}\n",
            "fn{ey,{f},if{eq{p0_field{f,0},0},",
            "{0,p0_take{{if{eq{p0_field{f,0},1},p0_zero{1},p0_zero{2}},p0_drop{p0_take{f,1}}},0}},",
            "ey{{sub{p0_field{f,0},1},p0_take{f,1}}}}}"
        ),
    ] {
        let error = sequence_error(source);
        assert!(
            error.contains("private loop step acquires storage outside the first loop profile"),
            "{error}"
        );
    }
}

// L1R4-T20 (G03): an acquisition-, let- and closure-free swap of two arenas
// reaches the backedge guard, which refuses (frame admission would refuse
// the two-arena frame later, at emission).
#[test]
fn l1_r4_two_arena_swap_reaches_the_backedge_guard() {
    let source = concat!(
        "fn{main,{n},p0_drop{sw{{p0_zero{n},p0_zero{n}}}}}\n",
        "fn{sw,{f},if{eq{p0_length{p0_field{f,0}},0},",
        "p0_take{{p0_take{f,0},p0_drop{p0_take{f,1}}},0},",
        "sw{{p0_take{f,1},p0_take{f,0}}}}}"
    );
    let error = sequence_error(source);
    assert!(
        error.contains("private loop backedge differs from the declared header state"),
        "{error}"
    );
}

// L1R4-T21 (G05): the existing ownership rules hold inside loop steps. A
// duplicate owner in one product (O05) and a stale predecessor taken after
// its discharge (O06) refuse at the sequence analysis.
#[test]
fn l1_r4_duplicate_and_stale_owners_inside_a_step_refuse() {
    let duplicate = concat!(
        "fn{main,{n},p0_drop{p0_take{dup{{n,p0_zero{n}}},1}}}\n",
        "fn{dup,{f},if{eq{p0_field{f,0},0},{0,p0_take{f,1}},",
        "dup{{p0_length{p0_field{{p0_field{f,1},p0_field{f,1}},0}},p0_take{f,1}}}}}"
    );
    let stale = concat!(
        "fn{main,{n},p0_drop{p0_take{st{{n,p0_zero{n}}},1}}}\n",
        "fn{st,{f},if{eq{p0_field{f,0},0},{0,p0_take{f,1}},",
        "st{{p0_field{{sub{p0_field{f,0},1},p0_drop{p0_take{f,1}}},0},p0_take{f,1}}}}}"
    );
    let error = sequence_error(duplicate);
    assert!(
        error.contains("private sequence duplicate-own product or argument"),
        "{error}"
    );
    let error = sequence_error(stale);
    assert!(
        error.contains("private sequence use after discharge or transfer"),
        "{error}"
    );
}

// L1R4-T22 (G05): the loop entry moves custody into the header parameter.
// The first header step sees the carried arena one generation after the
// entry record's ticket, so every pre-loop alias is stale inside the loop.
#[test]
fn l1_r4_loop_entry_bumps_the_carried_generation() {
    let analysis = sequence(HOLD).unwrap();
    let report = analysis.report();
    let entry = report
        .loop_edges
        .iter()
        .find(|edge| !edge.backedge)
        .expect("one loop entry record");
    let (_, ticket) = entry.carried.iter().next().expect("the carried arena");
    let first = report
        .steps
        .iter()
        .find(|step| step.definition == entry.definition && step.block == entry.header)
        .expect("a step in the loop header");
    assert_eq!(first.before.get(&ticket.root), Some(&(ticket.generation + 1)));
    assert_eq!(entry.live.get(&ticket.root), Some(&ticket.generation));
}

// L1R5-T23 (F0007-02): a loop-class word reservation fails before or after its
// actual acquisition. Every earlier buffer and S2a's four tables are released
// by their provisional guards; nothing is entered and the receipt is unchanged.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r5_loop_word_reservation_faults_release_every_acquired_buffer() {
    use crate::lir::interpreter::P0L1LoopFault;
    for site in 0..2u8 {
        for after in [false, true] {
            let run = run_scan(4, 840, Some(P0L1LoopFault::Words { site, after }));
            let error = run.result.unwrap_err();
            assert!(error.contains("allocation"), "{site} {after}: {error}");
            assert!(!run.trace.source_entered);
            for table in &run.trace.prefix.records[..4] {
                assert_eq!((table.acquired, table.released), (1, 1));
            }
            assert_eq!(run.trace.prefix.attempts & 16, 0);
            let words = run.words.words;
            assert_eq!(words.attempts, (1u16 << (site + 1)) - 1);
            for k in 0..usize::from(site) {
                assert_eq!((words.records[k].acquired, words.records[k].released), (1, 1));
            }
            let at = words.records[usize::from(site)];
            assert_eq!((at.acquired, at.released), (u8::from(after), u8::from(after)));
            assert_eq!(run.words.constructions, 0);
            assert_eq!(run.state.0, run.state.1);
            assert_eq!(run.receipt, run.prior);
        }
    }
}

// L1R5-T24 (F0007-02): an entered failure at the first and between the two
// loop-class constructions. Each unconstructed buffer is released through its
// own record by the post-call path (R4 reached S2a's site-4 assert here), and
// a constructed one through the observed release; all roots close.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r5_entered_loop_construction_failure_releases_both_buffers() {
    use crate::lir::interpreter::P0L1LoopFault;
    for n in 0..2u8 {
        let run = run_scan(4, 840, Some(P0L1LoopFault::Construction(n)));
        let error = run.result.unwrap_err();
        assert!(
            error.starts_with("P0-S2 status ")
                && error.ends_with("P0-S2 plan nonpass: prepared capture holder differs"),
            "{n}: {error}"
        );
        assert!(run.trace.source_entered);
        assert_eq!(run.words.construction_cut, Some(n));
        assert_eq!(run.words.constructions, n);
        assert_eq!(run.words.words.attempts, 0b1_0011);
        for record in &run.words.words.records[..2] {
            assert_eq!((record.acquired, record.released), (1, 1), "{n}");
            assert_eq!(record.release_identity, record.identity);
        }
        let (published, released, live) = run.receipt.unwrap();
        assert_eq!((published, live), (released, 0), "{n}");
        // R10 (C227-01): the plan-nonpass status is fixed before the transfer
        // buffer's cleanup begins.
        assert_eq!(
            run.words.transfer_cleanup_entry_failure,
            Some(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass),
            "{n}"
        );
    }
}

// L1R5-T25 (G07): until X6, a loop function joins only at its loop header and
// exit. An owned arena routed through a value-position if inside the step, and
// a scalar value-position if, pass the sequence analysis and refuse at the
// emission gate.
#[test]
fn l1_r5_value_position_if_in_a_loop_function_is_held() {
    // R6 (stated admission, Demo 1's F-2 form): a scalar-only value join is
    // admitted and runs; an arena through a value-position join stays HELD.
    let owned = concat!(
        "fn{main,{n},fin{hold{{n,p0_zero{n}}}}}\n",
        "fn{hold,{f},if{eq{p0_field{f,0},0},{p0_length{p0_field{f,1}},p0_take{f,1}},",
        "hold{{sub{p0_field{f,0},1},if{eq{p0_field{f,0},2},p0_take{f,1},p0_take{f,1}}}}}}\n",
        "fn{fin,{e},p0_field{{p0_field{e,0},p0_drop{p0_take{e,1}}},0}}"
    );
    let scalar = concat!(
        "fn{main,{n},fin{hold{{n,p0_zero{n}}}}}\n",
        "fn{hold,{f},if{eq{p0_field{f,0},0},{p0_length{p0_field{f,1}},p0_take{f,1}},",
        "hold{{if{eq{p0_field{f,0},3},sub{p0_field{f,0},1},sub{p0_field{f,0},1}},p0_take{f,1}}}}}\n",
        "fn{fin,{e},p0_field{{p0_field{e,0},p0_drop{p0_take{e,1}}},0}}"
    );
    assert!(sequence(owned).is_ok(), "{owned}");
    let error = executable_error(owned);
    assert!(
        error.contains("private loop function value join carrying an arena is HELD"),
        "{error}"
    );
    assert!(sequence(scalar).is_ok(), "{scalar}");
    for n in [0, 3, 4] {
        run_s1(scalar, n, &[n]);
    }
}

// The R6 wide subject: a 15-value frame {S, a} with S 14 nested I64 (k and
// v1..v13). It needs W1 (nested number tuples through P0 projection).
const WIDE: &str = concat!(
    "fn{main,{n},report{wide{{{p0_task_read{p0_import{1},0},{0,{0,{0,{0,{0,{0,{0,{0,{0,{0,{0,{0",
    ",0}}}}}}}}}}}}},p0_zero{n}}}}}\n",
    "fn{wide,{f},if{eq{p0_field{p0_field{f,0},0},0},{p0_take{f,1},p0_field{f,0}},wide{{{sub{p0_",
    "field{p0_field{f,0},0},1},{add{p0_field{p0_field{p0_field{f,0},1},0},1},{p0_field{p0_field",
    "{p0_field{p0_field{f,0},1},1},0},{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},",
    "1},0},{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},1},1},0},{p0_field",
    "{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},1},1},1},0},{p0_field{p0",
    "_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},1},1},1},1},0},{p0",
    "_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},",
    "1},1},1},1},1},0},{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field",
    "{p0_field{p0_field{f,0},1},1},1},1},1},1},1},1},0},{p0_field{p0_field{p0_field{p0_field{p0",
    "_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},1},1},1},1},1},1},",
    "1},0},{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0",
    "_field{p0_field{p0_field{f,0},1},1},1},1},1},1},1},1},1},1},0},{p0_field{p0_field{p0_field",
    "{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field",
    "{f,0},1},1},1},1},1},1},1},1},1},1},1},0},{p0_field{p0_field{p0_field{p0_field{p0_field{p0",
    "_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},",
    "1},1},1},1},1},1},1},1},1},1},0},p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_",
    "field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{p0_field{f,0},1},1},1},1},1},1",
    "},1},1},1},1},1},1},1}}}}}}}}}}}}}},p0_take{f,1}}}}}\n",
    "fn{report,{e},p0_field{{p0_field{p0_field{p0_field{e,1},1},0},p0_drop{p0_take{e,0}}},0}}",
);

// L1R6-T26 (C220-04; needs W1): a 15-value loop state runs 200 iterations
// under the loop prepared class. Every block transfer moves through the one
// buffer secured before entry (15 values: header and exit), which never
// grows, so no transfer allocates after entry.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r6_wide_loop_state_transfers_allocate_nothing_after_entry() {
    let module_setup = {
        let run = run_prepared(WIDE, &[0], &[200], 4096, None);
        run.setup
    };
    // Funding: the module's own S2a-class request is observed (this subject
    // has no frozen plan); the transfer part is the independent literal
    // 15 values x 16 B = 240 B, plus S2a's 8 B status slot.
    let run = run_prepared(WIDE, &[0], &[200], module_setup + 8 + 240, None);
    assert_eq!(run.result.unwrap(), vec![200]);
    assert_eq!(run.receipt, Some((3, 3, 0)));
    let buffer = run.words.words.records[4];
    assert_eq!(buffer.requested_bytes, 240);
    assert_eq!((buffer.acquired, buffer.released), (1, 1));
    assert_eq!(buffer.release_identity, buffer.identity);
    assert!(run.words.transfers >= 200, "{}", run.words.transfers);
    assert_eq!(run.words.transfer_regrowths, 0);
    // One byte short of the transfer funding refuses before any acquisition.
    let short = run_prepared(WIDE, &[0], &[200], module_setup + 8 + 239, None);
    assert_eq!(short.result.unwrap_err(), "P0-S1 setup request is not funded");
    assert_eq!(short.words.words.attempts, 0);
}

// L1R7-T27 (F0007-04, F0009-03): the loop class's single-target rule, by a
// unit mutation of the call association. Every call gains a duplicate of its
// one target, so the first call on the entry's path has two. A textual
// apply{inc} / apply{dec} subject would add two static construction plans and
// stop earlier, at S2a's plan-slot bound (environment_plan_slots <= 4).
#[test]
fn l1_r7_alternative_call_targets_refuse_the_loop_class() {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    const REFUSAL: &str = "P0-S2 HELD: loop prepared class requires single-target calls";
    let mut module = executable(HOLD).unwrap();
    let entry = {
        let mut interpreter = Interpreter::validate(&module).unwrap();
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
        let initialized = interpreter
            .initialize_p0_s1_root(
                initializer,
                fund(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
            )
            .unwrap();
        let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] =
            initialized.as_slice()
        else {
            panic!("source root did not initialize a complete callable");
        };
        let entry = *entry;
        interpreter.release_root(environment).unwrap();
        interpreter.finish().unwrap();
        entry
    };
    let source = module.private_p0_s1.as_mut().unwrap();
    // Unmutated, the loop class does not take this refusal.
    let before = source
        .prepared_loop_capture_plans(entry)
        .map_err(|error| error.to_string());
    assert_ne!(before.as_ref().err().map(String::as_str), Some(REFUSAL));
    let mut duplicated = 0usize;
    for targets in source.abi_mut_for_test().calls.values_mut() {
        assert_eq!(targets.len(), 1);
        let copy = targets[0].clone();
        targets.push(copy);
        duplicated += 1;
    }
    assert!(duplicated > 0);
    let error = source.prepared_loop_capture_plans(entry).unwrap_err();
    assert_eq!(error.to_string(), REFUSAL);
}

// L1R7-T28 (F0009-02): the L1 observer is inside an explicit fixed allowance,
// counted as S2a counts its own simultaneous copies: the loop-word prefix Cell
// and one transient copy (2 x 512 B), the retained P0L1LoopWordTrace and the
// copy returned to the harness (2 x 544 B), 2,112 B in all. With S2a's own
// fixed observer it stays inside S2a's literal 16 KiB harness allowance; the
// interpreter asserts the same sum at every prepared run.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r7_loop_observer_is_inside_the_fixed_allowance() {
    use crate::lir::interpreter::{Interpreter, P0L1LoopWordTrace, P0S2PrefixTrace};
    const L1_OBSERVER_BYTES: usize = 2_112;
    const OBSERVER_BYTES: usize = 16_384;
    assert_eq!(std::mem::size_of::<P0S2PrefixTrace>(), 512);
    assert_eq!(std::mem::size_of::<P0L1LoopWordTrace>(), 544);
    let l1 = 2 * std::mem::size_of::<P0S2PrefixTrace>()
        + 2 * std::mem::size_of::<P0L1LoopWordTrace>();
    assert_eq!(l1, Interpreter::p0_l1_observer_fixed_request_for_test());
    assert_eq!(l1, L1_OBSERVER_BYTES);
    assert!(Interpreter::p0_s2_observer_fixed_request_for_test() + l1 <= OBSERVER_BYTES);
}

// L1R8-T29 (Stop 1, the newly found site): two borrows of the same field of
// one owner in one function. Each P0 projection borrow must name its own
// source bundle (validator.rs validate_p0_project); before R8 the second
// borrow reused the first's region and refused at link with "P0-S1
// projection borrow lost its exact source component". Straight-line S1, no
// loop and no nested number field, so it needs neither W1 nor the loop class.
#[test]
fn l1_r8_repeated_field_borrow_keeps_its_exact_source() {
    let source = concat!(
        "fn{main,{n},both{{n,p0_zero{n}}}}\n",
        "fn{both,{e},p0_field{{add{p0_length{p0_field{e,1}},p0_length{p0_field{e,1}}},",
        "p0_drop{p0_take{e,1}}},0}}"
    );
    for n in [0, 3] {
        run_s1(source, n, &[2 * n]);
    }
}

// L1R10-T30 (C227-01): the first status is fixed before the loop class's
// transfer-buffer cleanup. A fixed fault skips LF-SCAN's one arena release, so
// that owner stays live in the prepared store and the run returns normally into
// S2a's defensive undisposed-root branch. The status recorded as the transfer
// buffer's cleanup begins is already InterpreterUndisposedRoot; the buffer is
// then released once, by identity, and every root closes.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_r10_undisposed_root_status_precedes_transfer_buffer_cleanup() {
    use crate::lir::interpreter::P0L1LoopFault;
    use crate::lir::types::p0_s2::P0S2Failure;
    let run = run_scan(4, 840, Some(P0L1LoopFault::KeepOwner));
    assert_eq!(
        run.result.unwrap_err(),
        P0S2Failure::InterpreterUndisposedRoot.to_string()
    );
    assert!(run.trace.source_entered);
    assert_eq!(
        run.words.transfer_cleanup_entry_failure,
        Some(P0S2Failure::InterpreterUndisposedRoot)
    );
    let buffer = run.words.words.records[4];
    assert_eq!((buffer.acquired, buffer.released), (1, 1));
    assert_eq!(buffer.release_identity, buffer.identity);
    let (published, released, live) = run.receipt.unwrap();
    assert_eq!((published, live), (released, 0));
}

// W2-C11 (C229-03; W2 round 1, WP-I): a prepared taking projection fails
// before effects. A fixed fault drives LF-SCAN's first take into
// source_transfer's checked generation increment at its exhausted bound. The
// typed first status Store(RequestOverflow) is fixed before the frame cleanup
// (phase 1 before the last phase 2) and is still the status when the transfer
// buffer's cleanup begins; the predecessor arena is discharged once and every
// root closes; the message is formatted once, after cleanup (phases 4, 5).
#[cfg(target_pointer_width = "64")]
#[test]
fn w2_c11_prepared_take_failure_status_is_fixed_before_cleanup() {
    use crate::lir::interpreter::P0L1LoopFault;
    use crate::lir::types::P0S1Failure;
    use crate::lir::types::p0_s2::P0S2Failure;
    let failure = P0S2Failure::Store(P0S1Failure::RequestOverflow);
    let run = run_scan(4, 840, Some(P0L1LoopFault::ExhaustTransfer));
    assert_eq!(
        run.result.unwrap_err(),
        format!("P0-S2 status {}: {failure}", failure.status())
    );
    assert!(run.trace.source_entered);
    let phases = &run.trace.phases[..usize::from(run.trace.phase_count)];
    let fixed = phases.iter().position(|p| *p == 1).unwrap();
    let cleanup = phases.iter().rposition(|p| *p == 2).unwrap();
    let store = phases.iter().position(|p| *p == 3).unwrap();
    assert!(fixed < cleanup && cleanup < store, "{phases:?}");
    assert_eq!(&phases[phases.len() - 2..], &[4, 5]);
    assert_eq!(run.words.transfer_cleanup_entry_failure, Some(failure));
    assert_eq!(run.receipt, Some((3, 3, 0)));
}

// PROPOSED EX fixture: F={a,{b,{i,q}}}, E={a,{i,{s,{q,reason}}}}. NOTRUN.
const EXIT_SUCCESSORS: &str = r#"fn{main,{n},report{exits{{p0_zero{n},{p0_task_read{p0_import{0},0},{0,p0_task_read{p0_import{1},0}}}}}}}
fn{exits,{f},if{eq{p0_field{p0_field{p0_field{f,1},1},1},0},{p0_take{f,0},{p0_field{p0_field{p0_field{f,1},1},0},{0,{0,2}}}},if{eq{p0_field{p0_field{f,1},0},0},{p0_write{p0_take{f,0},0,73},{10,{20,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},if{eq{p0_field{p0_field{f,1},0},1},{p0_write{p0_take{f,0},0,91},{30,{40,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},exits{{p0_take{f,0},{2,{add{p0_field{p0_field{p0_field{f,1},1},0},1},sub{p0_field{p0_field{p0_field{f,1},1},1},1}}}}}}}}}
fn{report,{e},p0_field{{{p0_read{p0_field{e,0},0},{p0_field{p0_field{e,1},0},{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},p0_field{p0_field{p0_field{p0_field{e,1},1},1},1}}}}},p0_drop{p0_take{e,0}}},0}}"#;
const EXIT_MISMATCH: &str = r#"fn{main,{n},report{exits{{p0_zero{n},{p0_task_read{p0_import{0},0},{0,p0_task_read{p0_import{1},0}}}}}}}
fn{exits,{f},if{eq{p0_field{p0_field{p0_field{f,1},1},1},0},{p0_take{f,0},{p0_field{p0_field{p0_field{f,1},1},0},{0,{0,2}}}},if{eq{p0_field{p0_field{f,1},0},0},{p0_write{p0_take{f,0},0,73},{10,{20,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},if{eq{p0_field{p0_field{f,1},0},1},{p0_write{p0_take{f,0},0,91},{30,{40,1}}},exits{{p0_take{f,0},{2,{add{p0_field{p0_field{p0_field{f,1},1},0},1},sub{p0_field{p0_field{p0_field{f,1},1},1},1}}}}}}}}}
fn{report,{e},p0_field{{{p0_read{p0_field{e,0},0},{p0_field{p0_field{e,1},0},{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},p0_field{p0_field{p0_field{p0_field{e,1},1},1},1}}}}},p0_drop{p0_take{e,0}}},0}}"#;
const EXIT_ARENA_LOAN: &str = r#"fn{main,{n},report{exits{{p0_zero{n},{p0_task_read{p0_import{0},0},{0,p0_task_read{p0_import{1},0}}}}}}}
fn{exits,{f},if{eq{p0_field{p0_field{p0_field{f,1},1},1},0},{p0_field{f,0},{p0_field{p0_field{p0_field{f,1},1},0},{0,{0,2}}}},if{eq{p0_field{p0_field{f,1},0},0},{p0_write{p0_take{f,0},0,73},{10,{20,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},if{eq{p0_field{p0_field{f,1},0},1},{p0_write{p0_take{f,0},0,91},{30,{40,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},exits{{p0_take{f,0},{2,{add{p0_field{p0_field{p0_field{f,1},1},0},1},sub{p0_field{p0_field{p0_field{f,1},1},1},1}}}}}}}}}
fn{report,{e},p0_field{{{p0_read{p0_field{e,0},0},{p0_field{p0_field{e,1},0},{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},p0_field{p0_field{p0_field{p0_field{e,1},1},1},1}}}}},p0_drop{p0_take{e,0}}},0}}"#;
const EXIT_BEFORE_WRITE_FAILURE: &str = r#"fn{main,{n},report{exits{{p0_zero{n},{p0_task_read{p0_import{0},0},{0,p0_task_read{p0_import{1},0}}}}}}}
fn{exits,{f},if{eq{p0_field{p0_field{p0_field{f,1},1},1},0},{p0_take{f,0},{p0_field{p0_field{p0_field{f,1},1},0},{0,{0,2}}}},if{eq{p0_field{p0_field{f,1},0},0},{p0_write{p0_take{f,0},0,add{9223372036854775807,p0_field{p0_field{p0_field{f,1},1},1}}},{10,{20,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},if{eq{p0_field{p0_field{f,1},0},1},{p0_write{p0_take{f,0},0,91},{30,{40,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},exits{{p0_take{f,0},{2,{add{p0_field{p0_field{p0_field{f,1},1},0},1},sub{p0_field{p0_field{p0_field{f,1},1},1},1}}}}}}}}}
fn{report,{e},p0_field{{{p0_read{p0_field{e,0},0},{p0_field{p0_field{e,1},0},{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},p0_field{p0_field{p0_field{p0_field{e,1},1},1},1}}}}},p0_drop{p0_take{e,0}}},0}}"#;
const EXIT_AFTER_WRITE_FAILURE: &str = r#"fn{main,{n},report{exits{{p0_zero{n},{p0_task_read{p0_import{0},0},{0,p0_task_read{p0_import{1},0}}}}}}}
fn{exits,{f},if{eq{p0_field{p0_field{p0_field{f,1},1},1},0},{p0_take{f,0},{p0_field{p0_field{p0_field{f,1},1},0},{0,{0,2}}}},if{eq{p0_field{p0_field{f,1},0},0},{p0_write{p0_take{f,0},0,73},{add{9223372036854775807,p0_field{p0_field{p0_field{f,1},1},1}},{20,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},if{eq{p0_field{p0_field{f,1},0},1},{p0_write{p0_take{f,0},0,91},{30,{40,{p0_field{p0_field{p0_field{f,1},1},1},1}}}},exits{{p0_take{f,0},{2,{add{p0_field{p0_field{p0_field{f,1},1},0},1},sub{p0_field{p0_field{p0_field{f,1},1},1},1}}}}}}}}}
fn{report,{e},p0_field{{{p0_read{p0_field{e,0},0},{p0_field{p0_field{e,1},0},{p0_field{p0_field{p0_field{e,1},1},0},{p0_field{p0_field{p0_field{p0_field{e,1},1},1},0},p0_field{p0_field{p0_field{p0_field{e,1},1},1},1}}}}},p0_drop{p0_take{e,0}}},0}}"#;

// PROPOSED: a separate one-cell profile. 4096 is an excess test allowance,
// never an inferred exact setup tariff, covered threshold or U_I qualification.
#[cfg(target_pointer_width = "64")]
fn run_exit_fixture(source: &str, b: i64, q: i64) -> ScanRun {
    assert!((0..=2).contains(&b) && (0..=1).contains(&q));
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter.initialize_p0_s1_root(initializer, P0S1Profile {
        root_records: 1, setup_request_bytes: 1024, payload_request_bytes: 0,
        initialization_words: 0, terminal_records: 1,
    }).unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] = initialized.as_slice()
        else { panic!("exit fixture initializer is not a complete callable"); };
    let (entry, environment) = (*entry, environment.clone());
    let setup = interpreter.p0_s1_setup_request(entry, 3).unwrap();
    let closed = |receipt: Option<crate::lir::types::P0S1Receipt>| {
        receipt.map(|r| (r.published_roots, r.released_roots, r.live_roots))
    };
    let prior = closed(interpreter.p0_s1_receipt());
    let before = interpreter.p0_s1_entry_state_for_test();
    let result = interpreter.execute_with_p0_s2_tasks(entry,
        &[environment.clone(), RuntimeValue::I64(1)], P0S1Profile {
            root_records: 3, setup_request_bytes: 4096,
            payload_request_bytes: 24, initialization_words: 5, terminal_records: 3,
        }, &[&[b], &[q]])
        .map(|values| values.iter().map(|value| value.as_i64().unwrap()).collect());
    let receipt = closed(interpreter.p0_s1_receipt());
    let after = interpreter.p0_s1_entry_state_for_test();
    let trace = interpreter.p0_s2_source_trace_for_test();
    let words = interpreter.p0_l1_loop_trace_for_test();
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
    ScanRun { result, receipt, prior, setup, state: (before, after), trace, words }
}

// EX01. PROPOSED independent recurrence oracle; all six cases NOTRUN.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_exits_complete_schema_and_distinct_successors() {
    let program = transport(EXIT_SUCCESSORS).unwrap();
    program.validate_transport(program.transport()).unwrap();
    let function = loop_function(&program);
    assert_eq!(function.loop_exit_origins.len(), 3);
    let expected = SemanticType::Product(vec![SemanticType::P0I64Sequence,
        SemanticType::Product(vec![SemanticType::I64,
            SemanticType::Product(vec![SemanticType::I64,
                SemanticType::Product(vec![SemanticType::I64, SemanticType::I64])])])]);
    for origin in &function.loop_exit_origins {
        assert_eq!(function.values[origin.value.0 as usize].semantic, expected);
    }
    assert_eq!(function.loop_exit_origins.iter().map(|origin| origin.exit)
        .collect::<std::collections::BTreeSet<_>>().len(), 1);
    let writes = function.instructions.iter().filter(|instruction| matches!(instruction.operation,
        super::transport::PrivateOperation::Store { operation: crate::pcg::private_p0_s1::PrivateP0S1Operation::Write, .. }))
        .map(|instruction| (instruction.node, instruction.result)).collect::<Vec<_>>();
    assert_eq!(writes.len(), 2);
    assert_ne!(writes[0].0, writes[1].0);
    assert_ne!(writes[0].1, writes[1].1);
    let ownership = sequence(EXIT_SUCCESSORS).unwrap();
    ownership.validate_report(ownership.report()).unwrap();
    assert_eq!(ownership.report().exit_transfers.len(), 3);
    for exit in &ownership.report().exit_transfers {
        assert_eq!(exit.returned.len(), 1);
        assert_eq!(exit.returned.keys().next().unwrap(), &[0]);
        let ticket = exit.returned.values().next().unwrap();
        assert_eq!(exit.live.get(&ticket.root), Some(&ticket.generation));
        assert!(ticket.loan.is_none() && exit.active_loans.is_empty());
        let location = &exit.locations[&ticket.root];
        assert_eq!((location.value, location.component), (exit.origin.value, 0));
        let row = &ownership.source().transport().representations[exit.origin.result_representation as usize];
        assert_eq!(row.components, [super::transport::PrivateComponent::SequenceOwner,
            super::transport::PrivateComponent::I64, super::transport::PrivateComponent::I64,
            super::transport::PrivateComponent::I64, super::transport::PrivateComponent::I64]);
    }
    let module = executable(EXIT_SUCCESSORS).unwrap();
    // The production checker binds these actual physical edges to source origins.
    let phis = module.functions.iter().flat_map(|(_, function)| function.ownership_provenance.phis.values())
        .filter(|phi| phi.incoming.len() == 3).collect::<Vec<_>>();
    assert_eq!(phis.len(), 1);
    assert_eq!(phis[0].incoming.iter().map(|incoming| incoming.atom)
        .collect::<std::collections::BTreeSet<_>>().len(), 3);
    for b in 0..=2 {
        for q in 0..=1 {
            let expected = match (b, q) {
                (_, 0) => vec![0, 0, 0, 0, 2],
                (0, 1) => vec![73, 10, 20, 1, 1],
                (1, 1) => vec![91, 30, 40, 1, 1],
                (2, 1) => vec![0, 1, 0, 0, 2],
                _ => unreachable!(),
            };
            let run = run_exit_fixture(EXIT_SUCCESSORS, b, q);
            assert_eq!(run.result.unwrap(), expected, "b={b}, q={q}");
            assert_eq!(run.receipt, Some((3, 3, 0)));
            assert!(run.trace.source_entered);
            let buffer = run.words.words.records[4];
            assert_eq!((buffer.acquired, buffer.released), (1, 1));
            assert_eq!(buffer.identity, buffer.release_identity);
        }
    }
}

// EX02. PROPOSED source replay mutations. LR schema diagnostic still needs measurement.
#[test]
fn l1_exits_origin_and_schema_mutations_refuse() {
    let program = transport(EXIT_SUCCESSORS).unwrap();
    program.validate_transport(program.transport()).unwrap();
    let definition = loop_function(&program).definition;
    for mutation in 0..9 {
        let mut changed = program.transport().clone();
        let other = *changed.functions.keys().find(|key| **key != definition).unwrap();
        let function = changed.functions.get_mut(&definition).unwrap();
        match mutation {
            0 => { function.loop_exit_origins.pop(); }
            1 => { let duplicate = function.loop_exit_origins[0].clone(); function.loop_exit_origins.push(duplicate); }
            2 => function.loop_exit_origins[0].definition = other,
            3 => function.loop_exit_origins[0].iterate = function.loop_exit_origins[0].inl,
            4 => function.loop_exit_origins[0].inl = function.loop_exit_origins[0].iterate,
            5 => function.loop_exit_origins[0].header = function.loop_exit_origins[0].exit,
            6 => function.loop_exit_origins[0].exit = function.loop_exit_origins[0].header,
            7 => function.loop_exit_origins[0].value = function.entry,
            8 => function.loop_exit_origins[0].result_representation = function.values[function.entry.0 as usize].representation,
            _ => unreachable!(),
        }
        let error = program.validate_transport(&changed).unwrap_err().to_string();
        assert!(error.contains("replay"), "mutation={mutation}: {error}");
    }
    // Missing q only in branch B changes E. Homogeneous scalar swaps are tested
    // through physical association and the runtime oracle, never as type errors.
    let error = match transport(EXIT_MISMATCH) { Ok(_) => panic!("branch B's missing q admitted"), Err(error) => format!("{error:#}") };
    assert!(error.contains("type") || error.contains("signature") || error.contains("constraint"), "{error}");
}

// EX03. PROPOSED call-local malformed emission; positive precedes each own checker.
#[test]
fn l1_exits_physical_transfer_mutations_refuse() {
    use super::executable_lir::{ExitFault as F, emit_with_exit_fault_for_test};
    let module = executable(EXIT_SUCCESSORS).unwrap();
    crate::lir::interpreter::Interpreter::validate(&module).unwrap();
    for fault in [F::MissingIncoming, F::ExtraIncoming, F::WrongAtom, F::WrongSlot,
        F::WrongPhi, F::MissingAction, F::WrongComponent, F::DuplicatePlan] {
        let error = emit_with_exit_fault_for_test(&module, fault).unwrap_err().to_string();
        assert!(error.contains("private physical exit"), "{fault:?}: {error}");
    }
}

// EX04. PROPOSED semantic-loan and separately reached R8 owner guards.
#[test]
fn l1_exits_arena_loan_and_extra_owner_refuse() {
    use super::executable_lir::{ExitFault as F, emit_with_exit_fault_for_test};
    transport(EXIT_ARENA_LOAN).unwrap();
    let loan = sequence_error(EXIT_ARENA_LOAN);
    assert!(loan.contains("private sequence borrowed field cannot be consumed or returned"), "{loan}");
    let module = executable(EXIT_SUCCESSORS).unwrap();
    let error = emit_with_exit_fault_for_test(&module, F::UntransferredOwner).unwrap_err().to_string();
    assert_eq!(error, "private loop edge leaves an owner outside its loop transfer");
    let scalar = concat!(
        "fn{main,{n},fin{hold{{n,p0_zero{n}}}}}\n",
        "fn{hold,{f},if{eq{p0_field{f,0},0},{p0_length{p0_field{f,1}},p0_take{f,1}},",
        "hold{{if{eq{p0_field{f,0},3},sub{p0_field{f,0},1},sub{p0_field{f,0},1}},p0_take{f,1}}}}}\n",
        "fn{fin,{e},p0_field{{p0_field{e,0},p0_drop{p0_take{e,1}}},0}}"
    );
    let module = executable(scalar).unwrap();
    let error = emit_with_exit_fault_for_test(&module, F::IdentityMismatch).unwrap_err().to_string();
    assert_eq!(error, "private loop join receives different owners on its incoming edges");
    let ownership = sequence(EXIT_SCALAR_DISCHARGE).unwrap();
    assert!(!ownership.report().exit_transfers.is_empty());
    for exit in &ownership.report().exit_transfers {
        assert!(exit.returned.is_empty() && exit.live.is_empty() && exit.locations.is_empty());
    }
    let module = executable(EXIT_SCALAR_DISCHARGE).unwrap();
    crate::lir::interpreter::Interpreter::validate(&module).unwrap();
    #[cfg(target_pointer_width = "64")]
    {
        let run = run_exit_fixture(EXIT_SCALAR_DISCHARGE, 2, 1);
        assert_eq!(run.result.unwrap(), [1]);
        assert_eq!(run.receipt, Some((3, 3, 0)));
    }
}

// EX05. PROPOSED two actual runtime overflow operands, NOTRUN.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_exits_current_successor_failure_cleans_once() {
    for source in [EXIT_BEFORE_WRITE_FAILURE, EXIT_AFTER_WRITE_FAILURE] {
        let run = run_exit_fixture(source, 0, 1);
        let failure = crate::lir::types::p0_s2::P0S2Failure::IntegerOverflow;
        assert_eq!(run.result.unwrap_err(), failure.to_string());
        assert!(run.trace.source_entered);
        assert_eq!(run.receipt, Some((3, 3, 0)));
        let buffer = run.words.words.records[4];
        assert_eq!((buffer.acquired, buffer.released), (1, 1));
        assert_eq!(buffer.identity, buffer.release_identity);
        assert_eq!(run.words.transfer_cleanup_entry_failure, Some(failure));
        let phases = &run.trace.phases[..usize::from(run.trace.phase_count)];
        assert!(phases.iter().position(|phase| *phase == 1).unwrap()
            < phases.iter().rposition(|phase| *phase == 2).unwrap());
    }
}

// EX07. PROPOSED sparse site-4 prefix and construction-cut buffer identities.
#[cfg(target_pointer_width = "64")]
#[test]
fn l1_exits_site4_acquisition_and_entered_releases() {
    use crate::lir::interpreter::P0L1LoopFault;
    for after in [false, true] {
        let run = run_scan(4, 840, Some(P0L1LoopFault::Words { site: 4, after }));
        assert!(run.result.unwrap_err().contains("allocation"));
        assert_eq!(run.words.words.attempts, 0b1_0011);
        for record in &run.words.words.records[..2] {
            assert_eq!((record.acquired, record.released), (1, 1));
            assert_eq!(record.identity, record.release_identity);
        }
        let buffer = run.words.words.records[4];
        assert_eq!((buffer.acquired, buffer.released), (u8::from(after), u8::from(after)));
        if after { assert_eq!(buffer.identity, buffer.release_identity); }
        assert!(!run.trace.source_entered);
        assert_eq!(run.words.constructions, 0);
        assert_eq!(run.state.0, run.state.1);
        assert_eq!(run.receipt, run.prior);
    }
    for cut in 0..2 {
        let run = run_scan(4, 840, Some(P0L1LoopFault::Construction(cut)));
        assert!(run.result.is_err());
        assert!(run.trace.source_entered);
        let buffer = run.words.words.records[4];
        assert_eq!((buffer.acquired, buffer.released), (1, 1));
        assert_eq!(buffer.identity, buffer.release_identity);
        assert_eq!(run.words.transfer_cleanup_entry_failure,
            Some(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass));
        let (published, released, live) = run.receipt.unwrap();
        assert_eq!((published, live), (released, 0));
    }
}

// EX08. PROPOSED actual source/sequence positives before the existing I64 guard.
#[test]
fn l1_exits_arena_only_and_bool_arena_frames_refuse() {
    let arena = concat!("fn{main,{n},p0_drop{hold{p0_zero{n}}}}\n",
        "fn{hold,{a},if{eq{p0_length{a},0},a,hold{a}}}");
    let boolean = concat!("fn{main,{n},p0_drop{hold{{eq{n,0},p0_zero{n}}}}}\n",
        "fn{hold,{f},if{p0_field{f,0},p0_take{f,1},hold{{p0_field{f,0},p0_take{f,1}}}}}");
    for source in [arena, boolean] {
        transport(source).unwrap();
        sequence(source).unwrap();
        let error = executable_error(source);
        assert!(error.contains("private loop frame admission requires scalar state with at least one I64"), "{error}");
    }
}

const EXIT_SCALAR_DISCHARGE: &str = concat!(
    "fn{main,{n},closed{{p0_zero{n},{p0_task_read{p0_import{0},0},{0,p0_task_read{p0_import{1},0}}}}}}\n",
    "fn{closed,{f},if{eq{p0_field{p0_field{p0_field{f,1},1},1},0},",
    "p0_field{{p0_field{p0_field{p0_field{f,1},1},0},p0_drop{p0_take{f,0}}},0},",
    "closed{{p0_take{f,0},{p0_field{p0_field{f,1},0},{add{p0_field{p0_field{p0_field{f,1},1},0},1},",
    "sub{p0_field{p0_field{p0_field{f,1},1},1},1}}}}}}}"
);

// PROPOSED W06: test-only census/cuts; runtime evidence belongs to W11.
#[cfg(target_pointer_width = "64")]
mod w06_ex06 {
    use super::*;
    use crate::lir::ids::{BlockId, InstId, LirFunctionId, ValueId};
    use crate::lir::inst::{Instruction, Terminator};
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    use crate::lir::types::{P0S1Operation, P0S1Profile, P0S2Operation};
    use std::collections::{BTreeMap, BTreeSet, VecDeque};

    #[derive(Debug)]
    struct Site {
        function: LirFunctionId,
        block: BlockId,
        instruction: Option<InstId>,
        operation: String,
        publishes_arena: bool,
        writes: bool,
        transfers: bool,
        exit_transfer: bool,
        report: bool,
    }

    // SOURCE: one ordinary debit per instruction and terminator. This census
    // walks immutable CFG/call sites, never Interpreter execution or its meter.
    // It does not evaluate arithmetic, ownership, primitives or store effects.
    // Branch choices come separately from EXIT_SUCCESSORS' three predicates.
    struct Census<'a> {
        module: &'a crate::lir::module::LirModule,
        loop_function: LirFunctionId,
        report_function: LirFunctionId,
        exit_blocks: BTreeSet<BlockId>,
        branches: VecDeque<bool>,
        sites: Vec<Site>,
    }

    impl Census<'_> {
        fn walk(
            &mut self,
            id: LirFunctionId,
            arguments: &[Option<LirFunctionId>],
            depth: usize,
        ) -> Vec<Option<LirFunctionId>> {
            assert!(depth < 8, "census encountered an unexpected call cycle");
            let module = self.module;
            let function = &module.functions[id];
            let mut block = function.entry_block.unwrap();
            let params = &function.blocks[block].params;
            assert_eq!(params.len(), arguments.len());
            // Only function/code identities flow here, never runtime integers
            // or owner tokens. Unknown indirect targets fail rather than guess.
            let mut codes: BTreeMap<ValueId, LirFunctionId> = params
                .iter()
                .zip(arguments)
                .filter_map(|(&p, &v)| v.map(|v| (p, v)))
                .collect();
            for _ in 0..64 {
                let data = &function.blocks[block];
                for &instruction in &data.instructions {
                    let inst = &function.instructions[instruction];
                    self.sites.push(Site {
                        function: id,
                        block,
                        instruction: Some(instruction),
                        operation: format!("{:?}", inst.operation),
                        publishes_arena: matches!(
                            inst.operation,
                            Instruction::P0S1 {
                                operation: P0S1Operation::NewZero,
                                ..
                            }
                        ),
                        writes: matches!(
                            inst.operation,
                            Instruction::P0S2 {
                                operation: P0S2Operation::Write,
                                ..
                            }
                        ),
                        transfers: false,
                        exit_transfer: false,
                        report: id == self.report_function,
                    });
                    let values = match &inst.operation {
                        Instruction::FunctionRef { function } => vec![Some(*function)],
                        Instruction::MakeEnvironment { captures, .. } => {
                            vec![captures.first().and_then(|v| codes.get(v).copied())]
                        }
                        Instruction::LoadCapture {
                            environment,
                            capture: 0,
                        } => {
                            vec![codes.get(environment).copied()]
                        }
                        Instruction::BorrowProjection { value } => vec![codes.get(value).copied()],
                        Instruction::P0Project { values, .. } => {
                            values.iter().map(|v| codes.get(v).copied()).collect()
                        }
                        Instruction::CallStatic {
                            function: target,
                            args,
                        } => {
                            let args = args
                                .iter()
                                .map(|v| codes.get(v).copied())
                                .collect::<Vec<_>>();
                            self.walk(*target, &args, depth + 1)
                        }
                        Instruction::CallIndirect {
                            callee, arguments, ..
                        } => {
                            let target = *codes.get(callee).expect("unresolved census call target");
                            let args = arguments
                                .iter()
                                .map(|v| codes.get(v).copied())
                                .collect::<Vec<_>>();
                            self.walk(target, &args, depth + 1)
                        }
                        _ => vec![None; inst.results.len()],
                    };
                    assert_eq!(inst.results.len(), values.len());
                    for (&result, known) in inst.results.iter().zip(values) {
                        codes.remove(&result);
                        if let Some(known) = known {
                            codes.insert(result, known);
                        }
                    }
                }
                let term = &data.terminator.as_ref().unwrap().operation;
                self.sites.push(Site {
                    function: id,
                    block,
                    instruction: None,
                    operation: format!("{term:?}"),
                    publishes_arena: false,
                    writes: false,
                    transfers: matches!(term, Terminator::Jump { .. } | Terminator::Branch { .. }),
                    exit_transfer: id == self.loop_function && self.exit_blocks.contains(&block),
                    report: id == self.report_function,
                });
                let (target, args) = match term {
                    Terminator::Return { values } => {
                        return values.iter().map(|v| codes.get(v).copied()).collect();
                    }
                    Terminator::Jump { target, args } => (*target, args),
                    Terminator::Branch {
                        then_target,
                        then_args,
                        else_target,
                        else_args,
                        ..
                    } => {
                        assert_eq!(id, self.loop_function, "unexpected non-loop branch");
                        if self
                            .branches
                            .pop_front()
                            .expect("source branch script exhausted")
                        {
                            (*then_target, then_args)
                        } else {
                            (*else_target, else_args)
                        }
                    }
                    other => panic!("unexpected census terminator: {other:?}"),
                };
                let values = args
                    .iter()
                    .map(|v| codes.get(v).copied())
                    .collect::<Vec<_>>();
                let params = &function.blocks[target].params;
                assert_eq!(params.len(), values.len());
                for (&param, known) in params.iter().zip(values) {
                    codes.remove(&param);
                    if let Some(known) = known {
                        codes.insert(param, known);
                    }
                }
                block = target;
            }
            panic!("census exceeded the separately bounded fixture path");
        }
    }

    #[test]
    fn l1_exits_instruction_cut_preserves_status_and_cleanup() {
        let module = executable(EXIT_SUCCESSORS).unwrap();
        let looped = module
            .functions
            .iter()
            .filter(|(_, f)| f.blocks.len() > 1)
            .collect::<Vec<_>>();
        assert_eq!(looped.len(), 1);
        let (loop_id, loop_body) = looped[0];
        let exit_phis = loop_body
            .ownership_provenance
            .phis
            .values()
            .filter(|phi| phi.incoming.len() == 3)
            .collect::<Vec<_>>();
        assert_eq!(exit_phis.len(), 1);
        let exit_blocks = exit_phis[0]
            .incoming
            .iter()
            .map(|i| i.edge.source)
            .collect::<BTreeSet<_>>();
        assert_eq!(exit_blocks.len(), 3);
        let reports = module
            .functions
            .iter()
            .filter(|(_, f)| {
                f.instructions.values().any(|i| {
                    matches!(
                        i.operation,
                        Instruction::P0S1 {
                            operation: P0S1Operation::Drop,
                            ..
                        }
                    )
                }) && f.instructions.values().any(|i| {
                    matches!(
                        i.operation,
                        Instruction::P0S2 {
                            operation: P0S2Operation::Read,
                            ..
                        }
                    )
                })
            })
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        assert_eq!(reports.len(), 1);
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
        let mut census = Census {
            module: &module,
            loop_function: loop_id,
            report_function: reports[0],
            exit_blocks: exit_blocks.clone(),
            branches: VecDeque::new(),
            sites: Vec::new(),
        };
        let returned = census.walk(initializer, &[], 0);
        assert_eq!(returned.len(), 2);
        let entry = returned[0].expect("initializer code word not independently resolved");
        assert_eq!(returned[1], Some(entry));
        let initialization = census.sites.len();
        assert!(initialization > 0);
        for (ordinal, site) in census.sites.iter().enumerate() {
            println!(
                "EX06 INIT site={ordinal} function={:?} block={:?} instruction={:?} operation={}",
                site.function, site.block, site.instruction, site.operation
            );
        }

        // PROPOSED independent source oracle, frozen before the first run.
        // q=0 exits immediately; b=0/1 select the two WRITE successors;
        // b=2,q=1 takes one backedge, decrements q, then exits with q=0.
        let mut plans = Vec::new();
        let mut seen_exits = BTreeSet::new();
        for b in 0..=2i64 {
            for q in 0..=1i64 {
                let choices = match (b, q) {
                    (_, 0) => vec![true],
                    (0, 1) => vec![false, true],
                    (1, 1) => vec![false, false, true],
                    (2, 1) => vec![false, false, false, true],
                    _ => unreachable!(),
                };
                census.sites.clear();
                census.branches = choices.into();
                census.walk(entry, &[Some(entry), None], 0);
                assert!(census.branches.is_empty());
                assert_eq!(census.sites.iter().filter(|s| s.publishes_arena).count(), 1);
                assert_eq!(
                    census.sites.iter().filter(|s| s.writes).count(),
                    usize::from(q == 1 && b < 2)
                );
                assert_eq!(census.sites.iter().filter(|s| s.exit_transfer).count(), 1);
                assert!(census.sites.iter().any(|s| s.report));
                for (ordinal, site) in census.sites.iter().enumerate() {
                    println!("EX06 CENSUS b={b} q={q} invocation_site={ordinal} {site:?}");
                    if site.exit_transfer {
                        seen_exits.insert(site.block);
                    }
                }
                plans.push((b, q, std::mem::take(&mut census.sites)));
            }
        }
        assert_eq!(seen_exits, exit_blocks);

        for (b, q, sites) in plans {
            let ordinary = sites.len();
            println!(
                "EX06 PLAN b={b} q={q} initialization={initialization} invocation={ordinary} total={}",
                initialization + ordinary
            );
            // Every instruction/terminator boundary, then exact S and S+1.
            // In particular this brackets all three exit transfers, the
            // post-WRITE current successor, backedge and report entry/return.
            for cut in 0..=ordinary + 1 {
                let total = u64::try_from(initialization + cut).unwrap();
                let mut interpreter = Interpreter::validate_with_limits(
                    &module,
                    InterpreterLimits {
                        max_call_depth: 1024,
                        max_steps: total,
                    },
                )
                .unwrap();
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
                let [
                    RuntimeValue::Function(actual),
                    environment @ RuntimeValue::Environment(_),
                ] = initialized.as_slice()
                else {
                    panic!("exit initializer did not return the callable");
                };
                assert_eq!(*actual, entry);
                let environment = environment.clone();
                let before = interpreter.p0_s1_entry_state_for_test();
                assert_eq!(before.0, u64::try_from(initialization).unwrap());
                let table = [b];
                let fuel = [q];
                let result = interpreter.execute_with_p0_s2_tasks(
                    entry,
                    &[environment.clone(), RuntimeValue::I64(1)],
                    P0S1Profile {
                        root_records: 3,
                        setup_request_bytes: 4096,
                        payload_request_bytes: 24,
                        initialization_words: 5,
                        terminal_records: 3,
                    },
                    &[&table, &fuel],
                );
                let after = interpreter.p0_s1_entry_state_for_test();
                let trace = interpreter.p0_s2_source_trace_for_test();
                let words = interpreter.p0_l1_loop_trace_for_test();
                let prefix = &sites[..cut.min(ordinary)];
                // SOURCE: both immutable task roots publish during preparation,
                // before source entry; only NewZero publishes the arena here.
                let published =
                    2 + u32::try_from(prefix.iter().filter(|s| s.publishes_arena).count()).unwrap();
                let receipt = interpreter.p0_s1_receipt().unwrap();
                assert_eq!(
                    (
                        receipt.published_roots,
                        receipt.released_roots,
                        receipt.live_roots
                    ),
                    (published, published, 0),
                    "b={b} q={q} cut={cut}"
                );
                assert!(trace.source_entered);
                assert_eq!(
                    trace.step_cut_reached, None,
                    "no runtime-derived cut hook is used"
                );
                assert_eq!(trace.caller_capture_before, trace.caller_capture_after);
                assert_eq!((table, fuel), ([b], [q]));
                assert_eq!(
                    after.0,
                    u64::try_from(initialization + cut.min(ordinary)).unwrap()
                );
                assert_eq!(after.2, 0);
                assert_eq!(
                    words.transfers,
                    u32::try_from(prefix.iter().filter(|s| s.transfers).count()).unwrap()
                );
                assert_eq!(words.transfer_regrowths, 0);
                let buffer = words.words.records[4];
                assert_eq!((buffer.acquired, buffer.released), (1, 1));
                assert_ne!(buffer.identity, 0);
                assert_eq!(buffer.identity, buffer.release_identity);
                // Covered store metadata and all three raw payload blocks,
                // including secured-but-unpublished arena backing, are gone.
                for record in &trace.prefix.records[5..9] {
                    assert_eq!((record.acquired, record.released), (1, 1));
                    assert_ne!(record.identity, 0);
                    assert_eq!(record.identity, record.release_identity);
                }
                let written = prefix.iter().any(|s| s.writes);
                assert_eq!(trace.write_identity.is_some(), written);
                if let Some((old, generation, new, successor)) = trace.write_identity {
                    assert_eq!(old, new, "WRITE preserves the payload identity");
                    assert_eq!(successor, generation.checked_add(1).unwrap());
                }
                if cut < ordinary {
                    let failure = crate::lir::types::p0_s2::P0S2Failure::InterpreterWork;
                    assert_eq!(
                        result.unwrap_err(),
                        failure.to_string(),
                        "b={b} q={q} cut={cut}"
                    );
                    assert_eq!(interpreter.p0_s2_first_failure_for_test(), Some(failure));
                    assert_eq!(words.transfer_cleanup_entry_failure, Some(failure));
                    assert!(trace.cleanup_budget_count > 0 && !trace.cleanup_budget_overflow);
                    for budget in &trace.cleanup_budgets[..usize::from(trace.cleanup_budget_count)]
                    {
                        assert_eq!(
                            (budget[0], budget[2]),
                            (total, total),
                            "cleanup used exhausted ordinary steps"
                        );
                        assert_eq!(
                            budget[1], budget[3],
                            "cleanup changed ordinary depth credit"
                        );
                    }
                    let phases = &trace.phases[..usize::from(trace.phase_count)];
                    assert!(
                        phases.iter().position(|p| *p == 1).unwrap()
                            < phases.iter().position(|p| *p == 2).unwrap()
                    );
                    println!(
                        "EX06 CUT b={b} q={q} c={cut} next={:?} receipt=({published},{published},0) first_status={failure:?} cleanup_steps=0 write={written}",
                        sites[cut]
                    );
                } else {
                    let expected = match (b, q) {
                        (_, 0) => vec![0, 0, 0, 0, 2],
                        (0, 1) => vec![73, 10, 20, 1, 1],
                        (1, 1) => vec![91, 30, 40, 1, 1],
                        (2, 1) => vec![0, 1, 0, 0, 2],
                        _ => unreachable!(),
                    };
                    let values = result
                        .unwrap()
                        .iter()
                        .map(|v| v.as_i64().unwrap())
                        .collect::<Vec<_>>();
                    assert_eq!(values, expected);
                    assert_eq!(interpreter.p0_s2_first_failure_for_test(), None);
                    assert_eq!(words.transfer_cleanup_entry_failure, None);
                    println!(
                        "EX06 SUCCESS b={b} q={q} c={cut} S={ordinary} values={values:?} receipt=(3,3,0)"
                    );
                }
                interpreter.release_root(&environment).unwrap();
                interpreter.finish().unwrap();
            }
        }
    }
}

// PROPOSED W07: Claude F0011's source-derived terms; runtime NOT RUN by G.
#[cfg(target_pointer_width = "64")]
mod w07_ex10 {
    use super::*;
    use crate::lir::inst::{Instruction, Terminator};
    use crate::lir::interpreter::{
        EnvironmentHandle, EnvironmentObject, Interpreter, OwnershipEvent, P0L1LoopFault,
        P0L1LoopWordTrace, P0S2FinalReleasePacket, P0S2PrefixRecord, P0S2PrefixTrace,
        P0S2SourceFault, P0S2SourceTrace, RuntimeValue,
    };
    use crate::lir::types::p0_s2::P0S2Failure;
    use crate::lir::types::{P0S1Failure, P0S1Profile, P0S2Operation};

    const EXACT: P0S1Profile = P0S1Profile {
        root_records: 3,
        setup_request_bytes: 840,
        payload_request_bytes: 24,
        initialization_words: 5,
        terminal_records: 3,
    };

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Resource {
        Prefix(u8),
        Words(u8),
    }

    // SOURCE allocation order, separate from either observer's local ordinals.
    const ORDER: [Resource; 11] = [
        Resource::Prefix(0),
        Resource::Prefix(1),
        Resource::Prefix(2),
        Resource::Prefix(3),
        Resource::Words(0),
        Resource::Words(1),
        Resource::Words(4),
        Resource::Prefix(5),
        Resource::Prefix(6),
        Resource::Prefix(7),
        Resource::Prefix(8),
    ];

    #[derive(Clone, Copy, Debug)]
    enum Case {
        Exact,
        Budget(P0S1Failure),
        Acquisition(Resource, bool),
        SavedLength(u8),
        Construction(u8),
        Overflow(bool),
    }

    fn original_layout(resource: Resource) -> (usize, usize, bool) {
        use std::mem::align_of;
        match resource {
            Resource::Prefix(0) => (168, align_of::<EnvironmentObject>(), false),
            Resource::Prefix(1) => (192, align_of::<OwnershipEvent>(), true),
            Resource::Prefix(2) => (8, align_of::<EnvironmentHandle>(), true),
            Resource::Prefix(3) => (32, align_of::<Option<EnvironmentHandle>>(), true),
            Resource::Prefix(5) => (96, align_of::<i64>(), false),
            Resource::Prefix(6..=8) => (8, align_of::<i64>(), false),
            Resource::Words(0 | 1) => (16, align_of::<RuntimeValue>(), true),
            Resource::Words(4) => (80, align_of::<RuntimeValue>(), true),
            _ => panic!("not an actual acquisition site"),
        }
    }

    fn check_prefixes(
        source: &P0S2SourceTrace,
        words: &P0L1LoopWordTrace,
        case: Case,
        entered: bool,
        disposed: bool,
    ) {
        let stop = match case {
            Case::Budget(_) => 0,
            Case::Acquisition(resource, _) => {
                ORDER.iter().position(|r| *r == resource).unwrap() + 1
            }
            _ => ORDER.len(),
        };
        let mut masks = [0u16; 2];
        let mut attempts = [0u8; 2];
        let mut acquisitions = [0u8; 2];
        for (index, resource) in ORDER.iter().copied().enumerate() {
            let (bank, site, record) = match resource {
                Resource::Prefix(site) => (0, site, &source.prefix.records[usize::from(site)]),
                Resource::Words(site) => (1, site, &words.words.records[usize::from(site)]),
            };
            if index >= stop {
                assert_eq!(
                    *record,
                    P0S2PrefixRecord::default(),
                    "{case:?} {resource:?}"
                );
                continue;
            }
            masks[bank] |= 1 << site;
            attempts[bank] += 1;
            assert_eq!(record.attempt_ordinal, attempts[bank]);
            let (request, alignment, advertised_capacity) = original_layout(resource);
            assert!(record.request_known);
            assert_eq!(
                (record.requested_bytes, record.alignment),
                (request, alignment),
                "{case:?} {resource:?}"
            );
            let acquired = !matches!(case, Case::Acquisition(at, false) if at == resource);
            assert_eq!(record.acquired, u8::from(acquired));
            if acquired {
                acquisitions[bank] += 1;
                assert_eq!(record.acquisition_ordinal, acquisitions[bank]);
                assert_ne!(record.identity, 0);
                let retained = entered && !disposed && matches!(resource, Resource::Prefix(0..=3));
                assert_eq!(
                    record.released,
                    u8::from(!retained),
                    "{case:?} {resource:?}"
                );
                assert_eq!(
                    record.release_identity,
                    if retained { 0 } else { record.identity }
                );
                if advertised_capacity {
                    assert!(record.usable_bytes.unwrap() >= request);
                } else {
                    assert_eq!(
                        record.usable_bytes, None,
                        "allocator usable size is NOT OBSERVED"
                    );
                }
            } else {
                assert_eq!(
                    (
                        record.identity,
                        record.release_identity,
                        record.released,
                        record.acquisition_ordinal
                    ),
                    (0, 0, 0, 0)
                );
                assert_eq!(record.usable_bytes, None);
            }
        }
        assert_eq!(
            (source.prefix.attempts, words.words.attempts),
            (masks[0], masks[1])
        );
        assert_eq!(
            (source.prefix.attempt_count, words.words.attempt_count),
            (attempts[0], attempts[1])
        );
        assert_eq!(
            (
                source.prefix.acquisition_count,
                words.words.acquisition_count
            ),
            (acquisitions[0], acquisitions[1])
        );
        assert_eq!(
            source.prefix.records[4],
            P0S2PrefixRecord::default(),
            "loop captures have their separate word bank"
        );
        for site in [2, 3, 5, 6, 7, 8] {
            assert_eq!(words.words.records[site], P0S2PrefixRecord::default());
        }
    }

    // PROPOSED R1 census: follow typed factory targets, not display names.
    fn constructor_target(
        module: &crate::lir::module::LirModule,
        factory: crate::lir::ids::LirFunctionId,
    ) -> crate::lir::ids::LirFunctionId {
        use crate::compiler::closure_plan::EnvironmentStorageClass;
        use crate::lir::function::FunctionOrigin;
        use crate::lir::types::LirType;

        let function = &module.functions[factory];
        assert!(function.abi_signature.params.is_empty());
        assert_eq!(function.blocks.len(), 1);
        let body = &function.blocks[function.entry_block.unwrap()];
        assert!(body.params.is_empty());
        assert_eq!(body.instructions.len(), 2);
        let code = &function.instructions[body.instructions[0]];
        let Instruction::FunctionRef { function: helper } = code.operation else {
            panic!("factory must reference its canonical helper");
        };
        assert_eq!(code.results.len(), 1);
        let environment = &function.instructions[body.instructions[1]];
        let Instruction::MakeEnvironment { plan, captures } = &environment.operation else {
            panic!("factory must construct exactly one environment");
        };
        assert_eq!(captures.as_slice(), code.results.as_slice());
        assert_eq!(environment.results.len(), 1);
        let pair = [code.results[0], environment.results[0]];
        assert_eq!(function.values[pair[0]].lir_type, LirType::FunctionRef);
        assert_eq!(function.values[pair[1]].lir_type, LirType::EnvironmentRef);
        let Terminator::Return { values } = &body.terminator.as_ref().unwrap().operation else {
            panic!("factory must return the complete callable");
        };
        assert_eq!(values.as_slice(), pair);
        assert_eq!(
            function
                .abi_signature
                .returns
                .iter()
                .map(|r| r.ty)
                .collect::<Vec<_>>(),
            [LirType::FunctionRef, LirType::EnvironmentRef]
        );
        let closure = module
            .private_p0_s1
            .as_ref()
            .unwrap()
            .closure(*plan)
            .unwrap();
        let FunctionOrigin::PrivateP0S1(owner) = function.origin else {
            panic!("factory must retain private source identity");
        };
        let FunctionOrigin::PrivateP0S1(target) = module.functions[helper].origin else {
            panic!("helper must retain private source identity");
        };
        assert_eq!(closure.owner, owner.definition());
        assert_eq!(closure.helper, target.definition());
        assert_eq!(closure.function, helper);
        assert_eq!(closure.storage, EnvironmentStorageClass::RcHeap);
        assert!(closure.runtime_fields.is_empty());
        assert!(closure.scalar_representations.is_empty());
        assert_eq!(
            module.abi_signatures[closure.signature],
            module.functions[helper].abi_signature
        );
        helper
    }

    // PROPOSED independent structural census. No budget helper supplies funding.
    fn census(
        module: &crate::lir::module::LirModule,
        entry: crate::lir::ids::LirFunctionId,
    ) -> ([u32; 2], u8) {
        use crate::lir::types::LirType;

        let main = &module.functions[entry];
        assert_eq!(main.blocks.len(), 1);
        let body = &main.blocks[main.entry_block.unwrap()];
        let mut publication_before_construction = [0; 2];
        let (mut arenas, mut constructors, mut imports, mut task_reads, mut calls) =
            (0, 0, 0, 0, 0);
        let mut constructors_before_arena = 0;
        let mut direct_constructors = 0;
        let mut factories = Vec::new();
        let mut applications = Vec::new();
        let mut arena = None;
        let mut reads = Vec::new();
        let mut loop_results = Vec::new();
        let mut report_results = Vec::new();
        for &id in &body.instructions {
            let instruction = &main.instructions[id];
            match &instruction.operation {
                Instruction::MakeEnvironment { .. } => direct_constructors += 1,
                Instruction::CallStatic { function, args } => {
                    assert!(args.is_empty());
                    assert_eq!(instruction.results.len(), 2);
                    let helper = constructor_target(module, *function);
                    let code = instruction.results[0];
                    let environment = instruction.results[1];
                    assert_eq!(main.values[code].lir_type, LirType::FunctionRef);
                    assert_eq!(main.values[environment].lir_type, LirType::EnvironmentRef);
                    assert!(constructors < 2);
                    publication_before_construction[constructors] = 2 + arenas;
                    constructors += 1;
                    if arenas == 0 {
                        constructors_before_arena += 1;
                    }
                    factories.push((code, environment, helper));
                    calls += 1;
                }
                Instruction::P0S1 {
                    operation: crate::lir::types::P0S1Operation::NewZero,
                    ..
                } => {
                    assert_eq!(instruction.results.len(), 1);
                    assert!(arena.replace(instruction.results[0]).is_none());
                    arenas += 1;
                }
                Instruction::P0S2 {
                    operation: P0S2Operation::Import,
                    ..
                } => imports += 1,
                Instruction::P0S2 {
                    operation: P0S2Operation::ReadTask,
                    ..
                } => {
                    assert_eq!(instruction.results.len(), 1);
                    reads.push(instruction.results[0]);
                    task_reads += 1;
                }
                Instruction::CallIndirect {
                    callee,
                    signature,
                    arguments,
                } => {
                    let index = factories
                        .iter()
                        .position(|(code, _, _)| code == callee)
                        .unwrap();
                    let (_, environment, helper) = factories[index];
                    assert_eq!(
                        module.abi_signatures[*signature],
                        module.functions[helper].abi_signature
                    );
                    let projection = main
                        .instructions
                        .values()
                        .find(|i| i.results.as_slice() == [arguments[0]])
                        .unwrap();
                    assert!(matches!(projection.operation,
                        Instruction::BorrowProjection { value } if value == environment));
                    let types = arguments
                        .iter()
                        .map(|v| main.values[*v].lir_type)
                        .collect::<Vec<_>>();
                    let results = instruction
                        .results
                        .iter()
                        .map(|v| main.values[*v].lir_type)
                        .collect::<Vec<_>>();
                    if applications.is_empty() {
                        // SOURCE: inner exits application carries (arena,b,i,q).
                        assert_eq!(index, 1);
                        assert!(module.functions[helper].blocks.len() > 1);
                        assert_eq!(
                            types,
                            [
                                LirType::EnvironmentRef,
                                LirType::EnvironmentRef,
                                LirType::I64,
                                LirType::I64,
                                LirType::I64
                            ]
                        );
                        assert_eq!(arguments[1], arena.unwrap());
                        assert_eq!(reads.len(), 2);
                        assert_eq!(arguments[2], reads[0]);
                        assert_eq!(arguments[4], reads[1]);
                        assert!(main.instructions.values().any(|i| {
                            i.results.as_slice() == [arguments[3]]
                                && matches!(i.operation, Instruction::IConst { value: 0 })
                        }));
                        assert_eq!(
                            results,
                            [
                                LirType::EnvironmentRef,
                                LirType::I64,
                                LirType::I64,
                                LirType::I64,
                                LirType::I64
                            ]
                        );
                        loop_results.extend_from_slice(&instruction.results);
                    } else {
                        // SOURCE: outer report consumes the complete (arena,i,s,q,reason).
                        assert_eq!(applications.len(), 1);
                        assert_eq!(index, 0);
                        let target = &module.functions[helper];
                        assert_eq!(target.blocks.len(), 1);
                        assert!(target.instructions.values().any(|i| matches!(
                            i.operation,
                            Instruction::P0S2 {
                                operation: P0S2Operation::Read,
                                ..
                            }
                        )));
                        assert!(target.instructions.values().any(|i| matches!(
                            i.operation,
                            Instruction::P0S1 {
                                operation: crate::lir::types::P0S1Operation::Drop,
                                ..
                            }
                        )));
                        assert_eq!(
                            types,
                            [
                                LirType::EnvironmentRef,
                                LirType::EnvironmentRef,
                                LirType::I64,
                                LirType::I64,
                                LirType::I64,
                                LirType::I64
                            ]
                        );
                        assert_eq!(&arguments[1..], loop_results.as_slice());
                        assert_eq!(results, [LirType::I64; 5]);
                        report_results.extend_from_slice(&instruction.results);
                    }
                    applications.push(index);
                    calls += 1;
                }
                _ => {}
            }
        }
        assert_eq!(
            (arenas, constructors, imports, task_reads, calls),
            (1, 2, 2, 2, 4)
        );
        assert_eq!(direct_constructors, 0);
        assert_eq!(factories.len(), 2);
        assert_ne!(factories[0].2, factories[1].2);
        assert_eq!(applications, [1, 0]);
        assert_eq!(publication_before_construction, [2, 2]);
        assert_eq!(constructors_before_arena, 2);
        let Terminator::Return { values } = &body.terminator.as_ref().unwrap().operation else {
            panic!("main must return the complete report");
        };
        assert_eq!(values.as_slice(), report_results.as_slice());
        let mut width = 0;
        for function in module.functions.values() {
            for block in function.blocks.values() {
                width = width.max(match &block.terminator.as_ref().unwrap().operation {
                    Terminator::Jump { args, .. } => args.len(),
                    Terminator::Branch {
                        then_args,
                        else_args,
                        ..
                    } => then_args.len().max(else_args.len()),
                    Terminator::Switch {
                        arms, default_args, ..
                    } => arms
                        .iter()
                        .map(|a| a.args.len())
                        .fold(default_args.len(), usize::max),
                    _ => 0,
                });
            }
        }
        assert_eq!(width, 5);
        assert_eq!(std::mem::size_of::<RuntimeValue>(), 16);
        assert_eq!(std::mem::size_of::<EnvironmentObject>(), 56);
        assert_eq!(std::mem::size_of::<OwnershipEvent>(), 16);
        assert_eq!(std::mem::size_of::<Option<EnvironmentHandle>>(), 8);
        assert_eq!(std::mem::size_of::<EnvironmentHandle>(), 4);
        println!(
            "EX10 CENSUS main_direct_constructions=0 factory_calls=2 application_calls=2 main_calls=4 reachable_constructions=2 capture_words=2 widest_transfer=5 literal_module=752 literal_setup=840 constructor_publication_prefixes={publication_before_construction:?} constructors_before_arena={constructors_before_arena}"
        );
        (publication_before_construction, constructors_before_arena)
    }

    fn run(
        module: &crate::lir::module::LirModule,
        source_id: &str,
        case: Case,
        b: i64,
        q: i64,
        profile: P0S1Profile,
    ) {
        // Named external test baseline. The conservative extra copy allowance
        // supplies no program-profile credit and is no observed stack high-water.
        let observer = Interpreter::p0_s2_observer_fixed_request_for_test()
            + Interpreter::p0_l1_observer_fixed_request_for_test()
            + 4 * std::mem::size_of::<P0S2SourceTrace>()
            + 2 * std::mem::size_of::<P0L1LoopWordTrace>()
            + 2 * std::mem::size_of::<P0S2PrefixTrace>();
        assert!(observer <= 32_768);
        let mut interpreter = Interpreter::validate(module).unwrap();
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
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
        let [
            RuntimeValue::Function(entry),
            environment @ RuntimeValue::Environment(_),
        ] = initialized.as_slice()
        else {
            panic!("exits initializer did not return the complete callable");
        };
        let (entry, environment) = (*entry, environment.clone());
        let (constructor_prefixes, constructors_before_arena) = census(module, entry);
        assert_eq!(
            interpreter.p0_s1_setup_request(entry, 3).unwrap(),
            752,
            "observation only, not funding"
        );
        assert_eq!(
            crate::lir::types::P0S1Profile::setup_request(3).unwrap(),
            320
        );
        assert_eq!(320 + 168 + 192 + 32 + 32 + 8, 752);
        assert_eq!(752 + 8 + 80, 840);
        let before = interpreter.p0_s1_entry_state_for_test();
        let prior = interpreter.p0_s1_receipt();
        let source_fault = match case {
            Case::Acquisition(Resource::Prefix(site), after) => {
                Some(P0S2SourceFault::Acquisition { site, after })
            }
            Case::SavedLength(slot) => Some(P0S2SourceFault::SavedLength(slot)),
            _ => None,
        };
        let loop_fault = match case {
            Case::Acquisition(Resource::Words(site), after) => {
                Some(P0L1LoopFault::Words { site, after })
            }
            Case::Construction(n) => Some(P0L1LoopFault::Construction(n)),
            _ => None,
        };
        interpreter.p0_s2_source_fault_for_test(source_fault);
        interpreter.p0_l1_loop_fault_for_test(loop_fault);
        let table = [b];
        let fuel = [q];
        let result = interpreter.execute_with_p0_s2_tasks(
            entry,
            &[environment.clone(), RuntimeValue::I64(1)],
            profile,
            &[&table, &fuel],
        );
        let trace = interpreter.p0_s2_source_trace_for_test();
        let words = interpreter.p0_l1_loop_trace_for_test();
        let entered = matches!(
            case,
            Case::Exact | Case::Construction(_) | Case::Overflow(_) | Case::SavedLength(2)
        );
        assert_eq!(trace.source_entered, entered, "{source_id} {case:?}");
        assert_eq!((table, fuel), ([b], [q]));
        let failure = match case {
            Case::Exact => None,
            Case::Budget(expected) => {
                assert_eq!(result.as_ref().unwrap_err(), &expected.to_string());
                None
            }
            Case::Acquisition(_, _) => Some(P0S2Failure::Store(P0S1Failure::Allocation)),
            Case::SavedLength(slot) => {
                assert_eq!(trace.consumer_reached, Some(slot));
                Some(P0S2Failure::PreparedShape)
            }
            Case::Construction(n) => {
                assert_eq!(words.construction_cut, Some(n));
                Some(P0S2Failure::InterpreterPlanNonpass)
            }
            Case::Overflow(_) => Some(P0S2Failure::IntegerOverflow),
        };
        assert_eq!(interpreter.p0_s2_first_failure_for_test(), failure);
        if let Some(failure) = failure {
            let message = if failure == P0S2Failure::IntegerOverflow {
                failure.to_string()
            } else {
                format!("P0-S2 status {}: {failure}", failure.status())
            };
            assert_eq!(
                result.as_ref().unwrap_err(),
                &message,
                "{source_id} {case:?}"
            );
        }
        if matches!(case, Case::Exact) {
            let expected = match (b, q) {
                (_, 0) => vec![0, 0, 0, 0, 2],
                (0, 1) => vec![73, 10, 20, 1, 1],
                (1, 1) => vec![91, 30, 40, 1, 1],
                (2, 1) => vec![0, 1, 0, 0, 2],
                _ => unreachable!(),
            };
            assert_eq!(
                result
                    .unwrap()
                    .iter()
                    .map(|v| v.as_i64().unwrap())
                    .collect::<Vec<_>>(),
                expected
            );
        }
        if !entered {
            assert_eq!(interpreter.p0_s1_entry_state_for_test(), before);
        }
        let new_receipt = match case {
            Case::Budget(_)
            | Case::Acquisition(Resource::Words(_), _)
            | Case::Acquisition(Resource::Prefix(0..=5), _) => {
                assert_eq!(interpreter.p0_s1_receipt(), prior);
                false
            }
            _ => true,
        };
        if new_receipt {
            let published = match case {
                Case::Acquisition(_, _) => 0,
                Case::SavedLength(slot) => u32::from(slot),
                Case::Construction(n) => constructor_prefixes[usize::from(n)],
                _ => 3,
            };
            let r = interpreter.p0_s1_receipt().unwrap();
            assert_eq!(
                (r.published_roots, r.released_roots, r.live_roots),
                (published, published, 0)
            );
            let allocated = match case {
                Case::Acquisition(Resource::Prefix(site @ 6..=8), after) => {
                    u32::from(site - 6) + u32::from(after)
                }
                _ => 3,
            };
            assert_eq!(
                (r.backing_allocations, r.backing_deallocations),
                (allocated, allocated)
            );
            assert_eq!(
                (r.metadata_request_bytes, r.metadata_released_bytes),
                (96, 96)
            );
            assert_eq!(
                r.initialized_bytes,
                if published < 3 {
                    u64::from(published) * 16
                } else {
                    40
                }
            );
        }
        let constructions = match case {
            Case::Exact | Case::Overflow(_) => 2,
            Case::Construction(n) => n,
            Case::SavedLength(2) => constructors_before_arena,
            _ => 0,
        };
        assert_eq!(words.constructions, constructions);
        if entered {
            assert_eq!(words.words.attempts, 0b1_0011);
            assert_eq!(words.transfer_regrowths, 0);
            assert_eq!(words.transfer_cleanup_entry_failure, failure);
            assert_eq!(trace.caller_capture_before, trace.caller_capture_after);
            assert_ne!(trace.caller_capture_before.0, 0);
            for record in &trace.predecessor_backings[..4] {
                if record.acquired == 1 {
                    assert_eq!(
                        (record.released, record.release_identity),
                        (1, record.identity)
                    );
                }
            }
        }
        if let Case::Overflow(written) = case {
            assert_eq!(trace.write_identity.is_some(), written);
        }
        check_prefixes(&trace, &words, case, entered, false);
        if entered {
            interpreter
                .p0_s2_release_root_observed_for_test(&environment)
                .unwrap();
            let released = interpreter.p0_s2_source_trace_for_test();
            assert_eq!(released.predecessor_backings[4].released, 1);
            assert_eq!(
                released.predecessor_backings[4].identity,
                trace.caller_capture_before.0
            );
            assert_eq!(
                released.predecessor_backings[4].release_identity,
                trace.caller_capture_before.0
            );
        } else {
            interpreter.release_root(&environment).unwrap();
        }
        let summary = interpreter.ownership_summary();
        assert_eq!(
            (summary.live_heap_objects, summary.live_root_tokens),
            (0, 0)
        );
        assert_eq!(summary.total_allocations, summary.total_destructions);
        interpreter.finish().unwrap();
        if entered {
            let mut packet = P0S2FinalReleasePacket::default();
            interpreter.p0_s2_dispose_observed_for_test(&mut packet);
            assert!(packet.disposed);
            check_prefixes(&packet.final_trace, &words, case, true, true);
            for record in &packet.final_trace.predecessor_backings {
                if record.acquired == 1 {
                    assert_eq!(
                        (record.released, record.release_identity),
                        (1, record.identity)
                    );
                }
            }
            for (site, record) in packet.final_trace.prefix.records.iter().enumerate() {
                println!(
                    "EX10 FINAL source={source_id} case={case:?} b={b} q={q} prefix_site={site} request={} alignment={} identity={} release_identity={} acquired={} released={} advertised_capacity={:?}",
                    record.requested_bytes,
                    record.alignment,
                    record.identity,
                    record.release_identity,
                    record.acquired,
                    record.released,
                    record.usable_bytes
                );
            }
        } else {
            // The original unmodified caller/table baseline is actually dropped;
            // the entered-only helper cannot attest its collection identities.
            drop(interpreter);
        }
        for (site, record) in words.words.records.iter().enumerate() {
            println!(
                "EX10 WORDS source={source_id} case={case:?} b={b} q={q} site={site} request={} alignment={} identity={} release_identity={} acquired={} released={}",
                record.requested_bytes,
                record.alignment,
                record.identity,
                record.release_identity,
                record.acquired,
                record.released
            );
        }
        if !entered {
            for (site, record) in trace.prefix.records.iter().enumerate() {
                println!(
                    "EX10 PREFIX source={source_id} case={case:?} site={site} attempt={} acquisition={} request={} alignment={} identity={} release_identity={} acquired={} released={}",
                    record.attempt_ordinal,
                    record.acquisition_ordinal,
                    record.requested_bytes,
                    record.alignment,
                    record.identity,
                    record.release_identity,
                    record.acquired,
                    record.released
                );
            }
        }
        println!(
            "EX10 CASE source={source_id} case={case:?} b={b} q={q} entered={entered} source_first_failure={failure:?} logical_roots=0 caller_released=true interpreter_disposed=true observer_allowance={observer}"
        );
    }

    #[test]
    fn l1_exits_account_threshold_and_final_release() {
        let module = executable(EXIT_SUCCESSORS).unwrap();
        for b in 0..=2 {
            for q in 0..=1 {
                run(&module, "EXIT_SUCCESSORS", Case::Exact, b, q, EXACT);
            }
        }
        for (failure, profile) in [
            (
                P0S1Failure::SetupBudget,
                P0S1Profile {
                    setup_request_bytes: 839,
                    ..EXACT
                },
            ),
            (
                P0S1Failure::PayloadBudget,
                P0S1Profile {
                    payload_request_bytes: 23,
                    ..EXACT
                },
            ),
            (
                P0S1Failure::InitializationBudget,
                P0S1Profile {
                    initialization_words: 4,
                    ..EXACT
                },
            ),
            (
                P0S1Failure::TerminalBudget,
                P0S1Profile {
                    terminal_records: 2,
                    ..EXACT
                },
            ),
        ] {
            run(
                &module,
                "EXIT_SUCCESSORS",
                Case::Budget(failure),
                0,
                1,
                profile,
            );
        }
    }

    #[test]
    fn l1_exits_all_acquisition_prefixes_release_once() {
        let module = executable(EXIT_SUCCESSORS).unwrap();
        for resource in ORDER {
            for after in [false, true] {
                run(
                    &module,
                    "EXIT_SUCCESSORS",
                    Case::Acquisition(resource, after),
                    0,
                    1,
                    EXACT,
                );
            }
        }
    }

    #[test]
    fn l1_exits_publication_prefixes_and_failure_disposal() {
        let module = executable(EXIT_SUCCESSORS).unwrap();
        for slot in 0..3 {
            run(
                &module,
                "EXIT_SUCCESSORS",
                Case::SavedLength(slot),
                0,
                1,
                EXACT,
            );
        }
        for n in 0..2 {
            run(
                &module,
                "EXIT_SUCCESSORS",
                Case::Construction(n),
                0,
                1,
                EXACT,
            );
        }
        for (source, source_id, written) in [
            (
                EXIT_BEFORE_WRITE_FAILURE,
                "EXIT_BEFORE_WRITE_FAILURE",
                false,
            ),
            (EXIT_AFTER_WRITE_FAILURE, "EXIT_AFTER_WRITE_FAILURE", true),
        ] {
            let module = executable(source).unwrap();
            run(&module, source_id, Case::Overflow(written), 0, 1, EXACT);
        }
    }
}

// S-1 (contract section 2.2a): Claude D 0051's store-free M2 loop texts, byte
// for byte, rooted at the translator's `m2_fn0`. Neither program has a store
// operation, so each run publishes no store root. Expected values, by hand:
// triple n = 3n; sumBelow n = 0 + 1 + ... + (n - 1) = n(n - 1)/2.
const M2_TRIPLE: &str = concat!(
    "fn{m2_fn0,{m2_arg0},m2_loop0{{{m2_arg0,0},0}}}\n",
    "fn{m2_loop0,{f},if{eq{p0_field{p0_field{f,0},0},0},p0_field{f,1},",
    "m2_loop0{{{sub{p0_field{p0_field{f,0},0},1},add{p0_field{p0_field{f,0},1},1}},",
    "add{add{add{p0_field{f,1},1},1},1}}}}}\n"
);
const M2_SUM_BELOW: &str = concat!(
    "fn{m2_fn0,{m2_arg0},m2_loop0{{{m2_arg0,0},0}}}\n",
    "fn{m2_loop0,{f},if{eq{p0_field{p0_field{f,0},0},0},p0_field{f,1},",
    "m2_loop0{{{sub{p0_field{p0_field{f,0},0},1},add{p0_field{p0_field{f,0},1},1}},",
    "add{p0_field{f,1},p0_field{p0_field{f,0},1}}}}}}\n"
);

#[test]
fn s1_m2_store_free_scalar_loops_execute() {
    let cases: [(&str, [(i64, i64); 5]); 2] = [
        (M2_TRIPLE, [(0, 0), (1, 3), (2, 6), (5, 15), (255, 765)]),
        (M2_SUM_BELOW, [(0, 0), (1, 0), (2, 1), (5, 10), (255, 32_385)]),
    ];
    for (source, rows) in cases {
        let module = executable_rooted(source, "m2_fn0").unwrap();
        for (n, value) in rows {
            run_s1_module(&module, source, n, &[value], false);
        }
    }
}

// S-1: a scalar-frame loop function that performs an S2 operation (a task
// READ in the step) refuses at frame admission.
#[test]
fn s1_scalar_loop_with_an_s2_operation_refuses() {
    let source = concat!(
        "fn{main,{n},count{{n,0}}}\n",
        "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
        "count{{sub{p0_field{f,0},1},add{p0_field{f,1},p0_task_read{p0_import{0},0}}}}}}"
    );
    assert!(sequence(source).is_ok(), "{source}");
    let error = executable_error(source);
    assert!(
        error.contains("private S-1 scalar loop performs an S2 operation"),
        "{error}"
    );
}

// S-1 keeps the I64 rule: a Bool-only scalar frame refuses at frame admission.
#[test]
fn s1_bool_only_scalar_frame_refuses() {
    let source = concat!(
        "fn{main,{n},hold{eq{n,0}}}\n",
        "fn{hold,{f},if{f,0,hold{f}}}"
    );
    assert!(sequence(source).is_ok(), "{source}");
    let error = executable_error(source);
    assert!(
        error.contains("private loop frame admission requires scalar state with at least one I64"),
        "{error}"
    );
}

// S-1: a scalar loop in a module on the prepared-S2 route stays HELD. `main`
// imports and reads a task (an S2 operation outside the loop function), so the
// program links and the S2 entrance refuses before any preparation.
#[cfg(target_pointer_width = "64")]
#[test]
fn s1_scalar_loop_on_the_prepared_s2_route_is_held() {
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::types::P0S1Profile;
    let source = concat!(
        "fn{main,{n},count{{add{p0_task_read{p0_import{0},0},n},0}}}\n",
        "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
        "count{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}"
    );
    let module = executable(source).unwrap();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            fund(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
        )
        .unwrap();
    let [RuntimeValue::Function(entry), environment @ RuntimeValue::Environment(_)] =
        initialized.as_slice()
    else {
        panic!("source root did not initialize a complete callable");
    };
    let (entry, environment) = (*entry, environment.clone());
    let error = interpreter
        .execute_with_p0_s2_tasks(
            entry,
            &[environment.clone(), RuntimeValue::I64(1)],
            P0S1Profile {
                root_records: 3,
                setup_request_bytes: 4096,
                payload_request_bytes: 24,
                initialization_words: 5,
                terminal_records: 3,
            },
            &[&[1], &[1]],
        )
        .err()
        .expect("an S-1 scalar loop must stay HELD on the prepared-S2 route");
    assert!(
        error.contains("P0-S2 HELD: S-1 scalar loop on the prepared route"),
        "{error}"
    );
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
}
