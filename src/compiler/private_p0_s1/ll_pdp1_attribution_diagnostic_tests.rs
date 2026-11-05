//! New diagnostic sidecar. Frozen harness and records remain unchanged.
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::attribution;
use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
use crate::lir::module::LirModule;
use crate::lir::types::P0S1Profile;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use serde_json::{Value, json};
use std::io::Write;
use std::time::Instant;
// D4-E1: direction 4's E1 driver (arms A, B1, B2), a child of this module.
mod reuse_e1_tests;
const VALUE_BYTES: usize = 16;
const LIMITS: super::sequence_ownership::PrivateSequenceAnalysisLimits =
    super::sequence_ownership::PrivateSequenceAnalysisLimits {
        path_states: 512,
        steps: 2_097_152,
    };
/// One program's configuration (G117-N02): fuel is configuration, not data.
#[derive(Clone, Copy)]
struct Program {
    name: &'static str,
    source: &'static str,
    /// Arena cells (`main{m}`).
    arena: i64,
    /// Scalar lanes of the loop frame; the widest transfer is lanes + 1 (the
    /// arena), each a 16 B RuntimeValue.
    lanes: usize,
    fuel: i64,
    /// Interpreter step limit per invocation (BUDGETS.md).
    max_steps: u64,
    task0_len: usize,
    task1_len: usize,
    outputs: usize,
}

const RECEIVER_PROGRAM: Program = Program {
    name: "ll_pdp1_receiver",
    source: include_str!("../../../tests/fixtures/loomlab/LL_PDP1_ATTRIBUTION_RECEIVER.loom"),
    arena: 1,
    lanes: 13,
    fuel: 1_000,
    max_steps: 2_000_000,
    task0_len: 25,
    task1_len: 3,
    outputs: 8,
};
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bits.to_be_bytes());
    for chunk in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (x, y) in h.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn sha256_hex(data: &[u8]) -> String {
    hex(&sha256(data))
}

// ------------------------------------------------- the guard (R2 section 6)

/// R2 section 2: the 25 values row-major, each 8-byte big-endian two's
/// complement (200 bytes).
fn canonical_bytes(table: &[i64]) -> Vec<u8> {
    table.iter().flat_map(|v| v.to_be_bytes()).collect()
}
fn table_digest(table: &[i64]) -> String {
    sha256_hex(&canonical_bytes(table))
}
/// R2 section 2: R = 1000 for indices 0..19, 3 for 20..39.
fn registered_r(index: usize) -> i64 {
    if index < 20 { 1_000 } else { 3 }
}
/// The pre-call table guard (R2 section 6, steps 1 to 3): canonical digest
/// equal to the expected-table manifest's entry, length 25, zero diagonal,
/// symmetry, every off-diagonal value in 1..=r. Returns the digest.
fn guard_table(table: &[i64], r: i64, expected_digest: &str) -> Result<String, String> {
    if table.len() != 25 {
        return Err(format!("length {} != 25", table.len()));
    }
    for i in 0..5 {
        if table[5 * i + i] != 0 {
            return Err(format!("diagonal {i} nonzero"));
        }
        for j in 0..5 {
            if table[5 * i + j] != table[5 * j + i] {
                return Err(format!("asymmetric at ({i},{j})"));
            }
            if i != j && !(1..=r).contains(&table[5 * i + j]) {
                return Err(format!("({i},{j}) = {} outside 1..={r}", table[5 * i + j]));
            }
        }
    }
    let digest = table_digest(table);
    if digest != expected_digest {
        return Err(format!("digest {digest} != expected {expected_digest}"));
    }
    Ok(digest)
}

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
            "loom_ll_pdp1_d1_{}_{}_{}.loom",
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
fn context(program: &Program) -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["claude".into(), "s".into(), program.name.into()],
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
fn link(program: &Program) -> anyhow::Result<LirModule> {
    let file = SourceFile::new(program.source);
    Linker::new().link_p0_s1_executable_lir_for_target(
        file.path(),
        context(program),
        target(),
        LIMITS,
    )
}

/// Process CPU (user + kernel) in 100 ns units, for the execution-CPU label
/// (R2 section 8, G114-N01). None off Windows.
#[cfg(windows)]
fn process_cpu_100ns() -> Option<u64> {
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessTimes(
            process: *mut core::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    let mut t = [FileTime::default(); 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: the pseudo-handle needs no close; the four out-pointers are
    // distinct, live and correctly sized FILETIME records.
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) };
    if ok == 0 {
        return None;
    }
    let f = |x: FileTime| (u64::from(x.high) << 32) | u64::from(x.low);
    Some(f(t[2]) + f(t[3]))
}
#[cfg(not(windows))]
fn process_cpu_100ns() -> Option<u64> {
    None
}

/// The lifecycle stages of one row (R2 section 8), by index: 0 is the
/// caller's guard, then steps 2 to 8.
const STAGES: [&str; 8] = [
    "guard",
    "validate",
    "initialize",
    "profile",
    "execute",
    "receipt",
    "release_root",
    "finish",
];
/// A test-only injected failure at one stage (G119-F02 controls). Discovery
/// passes None.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Initialize,
    Profile,
}

/// One row's lifecycle record. Every attempted stage keeps its wall time
/// (None = not attempted); the first failure is kept, and cleanup errors are
/// kept apart from it (G119-F02).
#[derive(Debug)]
struct Invocation {
    outputs: Option<Vec<i64>>,
    first_error: Option<(String, String)>,
    cleanup_errors: Vec<(String, String)>,
    receipt: Option<(u32, u32, u32)>,
    steps_after_execute: Option<u64>,
    steps_after_finish: Option<u64>,
    wall_ns: [Option<u128>; 8],
    execution_cpu_100ns: Option<u64>,
    /// The steps the execution-CPU interval covers (G114-N01).
    cpu_scope: String,
}
impl Invocation {
    fn new(guard_ns: u128) -> Self {
        let mut wall_ns = [None; 8];
        wall_ns[0] = Some(guard_ns);
        Self {
            outputs: None,
            first_error: None,
            cleanup_errors: Vec::new(),
            receipt: None,
            steps_after_execute: None,
            steps_after_finish: None,
            wall_ns,
            execution_cpu_100ns: None,
            cpu_scope: "none".into(),
        }
    }
    fn lap(&mut self, stage: usize, t: &mut Instant) {
        self.wall_ns[stage] = Some(t.elapsed().as_nanos());
        *t = Instant::now();
    }
    fn fail(&mut self, stage: usize, message: String) {
        if self.first_error.is_none() {
            self.first_error = Some((STAGES[stage].into(), message));
        }
    }
    /// A clean row: no failure, no cleanup error, outputs, a closed receipt.
    fn clean(&self) -> bool {
        self.first_error.is_none()
            && self.cleanup_errors.is_empty()
            && self.outputs.is_some()
            && self.receipt == Some((3, 3, 0))
    }
}
/// The one failure finalizer (G119-F02), also the success path's close: the
/// receipt and the root release only when a root was published; finish only
/// when an Interpreter exists; never on what does not exist. It then closes
/// the execution-CPU interval and names the steps it covers.
fn close(
    out: &mut Invocation,
    interpreter: Option<&mut Interpreter<'_>>,
    root: Option<&RuntimeValue>,
    cpu0: Option<u64>,
    t: &mut Instant,
) {
    if let Some(interpreter) = interpreter {
        if let Some(root) = root {
            out.receipt = interpreter
                .p0_s1_receipt()
                .map(|r| (r.published_roots, r.released_roots, r.live_roots));
            out.lap(5, t);
            if let Err(e) = interpreter.release_root(root) {
                out.cleanup_errors.push(("release_root".into(), e));
            }
            out.lap(6, t);
        }
        if let Err(e) = interpreter.finish() {
            out.cleanup_errors.push(("finish".into(), format!("{e:?}")));
        }
        out.steps_after_finish = Some(interpreter.p0_s1_entry_state_for_test().0);
        out.lap(7, t);
    }
    out.execution_cpu_100ns = match (cpu0, process_cpu_100ns()) {
        (Some(a), Some(b)) => Some(b - a),
        _ => None,
    };
    let last = out.wall_ns.iter().rposition(Option::is_some).unwrap_or(0);
    out.cpu_scope = if last == 0 {
        "none".into()
    } else {
        format!("steps 2 to {}", last + 1)
    };
}
/// One row's lifecycle (R2 section 8). Step 1 (the guard) is the caller's;
/// its wall time is passed in. Steps 2 to 8 run on a fresh Interpreter of the
/// shared immutable module; every exit goes through `close`.
fn invoke(
    program: &Program,
    module: &LirModule,
    task0: &[i64],
    task1: &[i64],
    guard_ns: u128,
    fault: Option<Fault>,
) -> Invocation {
    // D4-E1: step 2's construction is a parameter of `invoke_with`; this arm
    // (and every existing caller) keeps `validate_with_limits` per invocation.
    invoke_with(
        program,
        module,
        task0,
        task1,
        guard_ns,
        fault,
        &mut |m, l| Interpreter::validate_with_limits(m, l),
    )
}
/// `invoke` with step 2's construction supplied (D4-E1 arms B1/B2 pass the
/// validated-module token's constructor). Steps 1 and 3 to 8 are unchanged.
fn invoke_with<'m>(
    program: &Program,
    module: &'m LirModule,
    task0: &[i64],
    task1: &[i64],
    guard_ns: u128,
    fault: Option<Fault>,
    construct: &mut dyn FnMut(&'m LirModule, InterpreterLimits) -> Result<Interpreter<'m>, String>,
) -> Invocation {
    assert_eq!(std::mem::size_of::<RuntimeValue>(), VALUE_BYTES);
    let mut out = Invocation::new(guard_ns);
    if (task0.len(), task1.len()) != (program.task0_len, program.task1_len) {
        out.first_error = Some((
            "shape".into(),
            format!("task lengths {} and {}", task0.len(), task1.len()),
        ));
        return out;
    }
    let cpu0 = process_cpu_100ns();
    let mut t = Instant::now();
    // Step 2.
    let limits = InterpreterLimits {
        max_call_depth: 1_024,
        max_steps: program.max_steps,
    };
    let validated = construct(module, limits);
    out.lap(1, &mut t);
    let mut interpreter = match validated {
        Ok(i) => i,
        Err(e) => {
            out.fail(1, e);
            close(&mut out, None, None, cpu0, &mut t);
            return out;
        }
    };
    // Step 3.
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let initialized = match fault {
        Some(Fault::Initialize) => Err("injected initialize fault".to_string()),
        _ => interpreter.initialize_p0_s1_root(
            initializer,
            P0S1Profile {
                root_records: 1,
                setup_request_bytes: 1024,
                payload_request_bytes: 0,
                initialization_words: 0,
                terminal_records: 1,
            },
        ),
    };
    out.lap(2, &mut t);
    let (entry, environment) = match initialized.as_deref() {
        Ok(
            [
                RuntimeValue::Function(entry),
                environment @ RuntimeValue::Environment(_),
            ],
        ) => (*entry, environment.clone()),
        Ok(other) => {
            out.fail(2, format!("not a complete callable: {other:?}"));
            close(&mut out, Some(&mut interpreter), None, cpu0, &mut t);
            return out;
        }
        Err(e) => {
            out.fail(2, e.clone());
            close(&mut out, Some(&mut interpreter), None, cpu0, &mut t);
            return out;
        }
    };
    // Step 4: the profile (Stage 0's formula).
    let transfer = u64::try_from((program.lanes + 1) * VALUE_BYTES).unwrap();
    let (t_len, q_len, a_len) = (
        task0.len(),
        task1.len(),
        usize::try_from(program.arena).unwrap(),
    );
    let setup = match fault {
        Some(Fault::Profile) => Err("injected profile fault".to_string()),
        _ => interpreter.p0_s1_setup_request(entry, 3),
    };
    out.lap(3, &mut t);
    let profile = match setup {
        Ok(setup) => P0S1Profile {
            root_records: 3,
            setup_request_bytes: setup + 8 + transfer,
            payload_request_bytes: (8 * (t_len + q_len + a_len)).try_into().unwrap(),
            initialization_words: (2 * t_len + 2 * q_len + a_len).try_into().unwrap(),
            terminal_records: 3,
        },
        Err(e) => {
            out.fail(3, e);
            close(
                &mut out,
                Some(&mut interpreter),
                Some(&environment),
                cpu0,
                &mut t,
            );
            return out;
        }
    };
    // Step 5.
    let executed = interpreter.execute_with_p0_s2_tasks(
        entry,
        &[environment.clone(), RuntimeValue::I64(program.arena)],
        profile,
        &[task0, task1],
    );
    out.steps_after_execute = Some(interpreter.p0_s1_entry_state_for_test().0);
    out.lap(4, &mut t);
    let values = executed.and_then(|values| {
        values
            .iter()
            .map(|value| {
                value
                    .as_i64()
                    .map_err(|_| format!("non-I64 output {value:?}"))
            })
            .collect::<Result<Vec<_>, _>>()
    });
    match values {
        Ok(values) => out.outputs = Some(values),
        Err(e) => out.fail(4, e),
    }
    // Steps 6 to 8.
    close(
        &mut out,
        Some(&mut interpreter),
        Some(&environment),
        cpu0,
        &mut t,
    );
    out
}

const TABLES_SHA: &str = "c7f26b8112908e0fc15139525549c1c2f88a0e20e03fdf339d45d8f71adec804";
const LEDGER_SHA: &str = "5b138e0f7339674e5656135c37e95eacaecccd70bf3a970fc7c5c5cc5da00556";
const ROWS_SHA: &str = "077db2ad22fd90dacbafab50bd601db85daf14bb9d29c84e7d5847d78ed5a087";
const ATTRIBUTION_PATCH_SHA: &str =
    "5ee07d6f087017781a91c63e4f69814f05b37edfd5a1dfae224cdd900bf00d46";
const RECEIVER_SHA: &str = "dcc6a10ce51581afb8e2ab02ee5b892a6b4b9f4f135959fac365d96172ed2eab";
const GB_SEAL: &str = "f4eae3d617f5a1c6764386f97d9c3944bf55232571191aa0859e831b7541408a";
const BASE_COMMIT: &str = "fa59ade8c54335cba020023f7c1ef92024b69d76";
const FROZEN_BUILD_SHA: &str = "6ccadd37e78921b13ae6c4c58003b16069f38f629a0021a62511ae3002984d2f";
const FROZEN_EXE_SHA: &str = "8fff3730ee42e7bcfede79c410e71fbea8f481b2183f0a2e3dc017cc7a4e11b8";
const PHASE_NAMES: [&str; 35] = [
    "Validation",
    "ValidatorReport",
    "TargetAndSourcePresence",
    "PrivateCorrespondence",
    "PrivateDerive",
    "PrivateCompare",
    "RuntimeIdentity",
    "AggregateRepresentations",
    "CallableRepresentations",
    "DictionaryRepresentations",
    "SumGroupMetadata",
    "PayloadGeometry",
    "ValueDomains",
    "FunctionStructure",
    "ClosureAndPlanMetadata",
    "OwnershipReport",
    "OwnershipConsistency",
    "Limits",
    "LocalSumCleanup",
    "FreshState",
    "Execute",
    "ExecuteAdmission",
    "Prepared",
    "PreparedStatic",
    "InstanceAdmission",
    "AcquireAndCopy",
    "SourceCall",
    "PreparedCleanup",
    "RollbackGuard",
    "OwnerFinish",
    "OwnerDropBody",
    "Initializer",
    "RootRelease",
    "Finish",
    "Invocation",
];
const FAMILY_NAMES: [&str; 3] = ["Other", "Validation", "Execution"];
type DResult<T> = Result<T, String>;

#[derive(Default)]
struct DriverProgress {
    rows_begun: usize,
    passes_attempted: usize,
    completed_pairs: usize,
}
impl DriverProgress {
    fn begin_off(&mut self) {
        self.rows_begun += 1;
        self.passes_attempted += 1;
    }
    fn begin_on(&mut self) {
        self.passes_attempted += 1;
    }
    fn complete_pair(&mut self) {
        self.completed_pairs += 1;
    }
    fn rows_not_attempted(&self, requested_rows: usize) -> usize {
        requested_rows - self.rows_begun
    }
}

struct PassData {
    native: Option<Invocation>,
    guard_error: Option<String>,
    report: Option<attribution::Report>,
    callback_outer_ns: u128,
    off_parent_ns: Option<u128>,
    whole_driver_ns: u128,
}

fn configuration() -> Value {
    json!({
        "program": RECEIVER_PROGRAM.name, "program_sha256": RECEIVER_SHA,
        "arena_cells": RECEIVER_PROGRAM.arena, "lanes": RECEIVER_PROGRAM.lanes,
        "fuel": RECEIVER_PROGRAM.fuel, "max_steps": RECEIVER_PROGRAM.max_steps,
        "max_call_depth": 1024, "task_shapes": [25, 3], "outputs": RECEIVER_PROGRAM.outputs,
        "modes": [0, 1], "rule_id": 3, "path_states": 512, "analysis_steps": 2097152,
        "transfer_bytes": 224, "setup_extra_bytes": 232, "payload_bytes": 232,
        "initialization_words": 57, "root_records": 3, "terminal_records": 3,
        "initializer_profile": {"root_records": 1, "setup_request_bytes": 1024,
            "payload_request_bytes": 0, "initialization_words": 0, "terminal_records": 1}
    })
}
fn provider_plan() -> Value {
    let s = attribution::diagnostic_type_layout();
    json!({
        "scope": "selected named types only; not complete TLS/stack/process backing",
        "thread_count": 1, "tls_state_bytes": s[0], "tls_refcell_state_bytes": s[1],
        "tls_fault_cell_bytes": s[2], "report_bytes": s[3], "frame_bytes": s[4],
        "optional_frame_bytes": s[5], "span_bytes": s[6], "capture_guard_bytes": s[7],
        "original_selected_type_sum_bytes": s[8], "selected_type_allowance_bytes": attribution::OBSERVER_ALLOWANCE,
        "pass_data_bytes": std::mem::size_of::<PassData>(), "live_pass_carriers": 2,
        "driver_progress_bytes": std::mem::size_of::<DriverProgress>(),
        "invocation_bytes": std::mem::size_of::<Invocation>(),
        "option_report_bytes": std::mem::size_of::<Option<attribution::Report>>(),
        "json_value_bytes": std::mem::size_of::<Value>(),
        "new_driver_never_returns_or_retains_a_span": true,
        "fixture_host_buffers_separate": true, "file_buffer_limit_bytes": 268435456,
        "request_limit_bytes": 1048576, "input_document_limit_bytes": 4194304,
        "record_limit_bytes": 1048576,
        "physical_stack_spill_unwind_os_tls_backing": "NOT MEASURED"
    })
}
fn collector_plan() -> Value {
    json!({
        "schema": "LL-PDP-1-ATTRIBUTION-SIDECAR-v1", "families": FAMILY_NAMES,
        "frozen_parent_reference_sha256": "2f4cde3afcea0c1eecdb5a640381d64cb0e5f68885b61a34c4f6a44522d1cecf",
        "frozen_child_reference_sha256": "55dfb4252488a8884bb9998dfc5695656e720d2a958a41013543dd9498a75668",
        "phases": &PHASE_NAMES[..], "max_depth": attribution::DEPTH,
        "max_span_starts": attribution::MAX_SPANS, "clock_read_bound": 512,
        "clock_bound_scope": "successful span starts only, not all rejected hooks/samples",
        "callback": "exact copied invoke including its common close; guard precedes capture",
        "order": "index ascending; mode0 then mode1; observer off then on",
        "flagged_row": "no timing attribution; counts and flags retained",
        "whole_driver_scope": "run_pass from guard start through returned native/report payload; excludes preflight/link/warmup/JSON IO",
        "whole_row_scope": "row loop entry through data-record encode/write; completion-record IO in process total",
        "source_call_scope": "evaluator and in-call frame/error work plus step snapshots",
        "cleanup_scope": "actual named bodies; automatic field drops remain parent residual"
    })
}
fn require(condition: bool, message: &str) -> DResult<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn read_bounded(path: &std::path::Path, limit: u64) -> DResult<Vec<u8>> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    require(meta.is_file() && meta.len() <= limit, "file size/type")?;
    std::fs::read(path).map_err(|e| e.to_string())
}
fn read_pin(request: &Value, name: &str, expected: Option<&str>) -> DResult<Vec<u8>> {
    let pin = &request["files"][name];
    let path = pin["path"].as_str().ok_or("missing file path")?;
    let wanted = pin["sha256"].as_str().ok_or("missing file SHA")?;
    require(
        wanted.len() == 64
            && wanted
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "SHA form",
    )?;
    if let Some(exact) = expected {
        require(wanted == exact, "frozen pin differs")?;
    }
    let bytes = read_bounded(std::path::Path::new(path), 4 * 1024 * 1024)?;
    require(sha256_hex(&bytes) == wanted, "file SHA differs")?;
    Ok(bytes)
}
fn check_request(request: &Value, selection: &str) -> DResult<()> {
    require(
        request["schema"] == "LL-PDP-1-ATTRIBUTION-REQUEST-v1",
        "request schema",
    )?;
    require(request["selection"] == selection, "selection differs")?;
    require(request["base_commit"] == BASE_COMMIT, "base commit")?;
    require(
        request["configuration"] == configuration(),
        "configuration differs",
    )?;
    require(
        request["provider_plan"] == provider_plan(),
        "type/provider plan differs",
    )?;
    require(
        request["collector_plan"] == collector_plan(),
        "collector plan differs",
    )?;
    require(request["gb_seal"] == GB_SEAL, "frozen G-B binding differs")?;
    require(
        request["frozen_executable_sha256"] == FROZEN_EXE_SHA,
        "frozen executable reference differs",
    )?;
    require(
        request["build"].is_object() && request["build"]["argv"].is_array(),
        "build binding absent",
    )?;
    Ok(())
}
fn native_value(pass: &PassData) -> Value {
    let Some(inv) = &pass.native else {
        return json!({"status": "GUARD_REFUSED", "guard_error": pass.guard_error});
    };
    json!({
        "status": if inv.clean() { "RAN" } else { "ERROR" }, "outputs": inv.outputs,
        "first_error": inv.first_error, "cleanup_errors": inv.cleanup_errors,
        "receipt": inv.receipt, "interpreter_steps_after_execute": inv.steps_after_execute,
        "interpreter_steps_after_finish": inv.steps_after_finish,
        "wall_steps": STAGES, "wall_ns": inv.wall_ns.map(|x| x.map(|n| n.to_string())),
        "execution_cpu_100ns": inv.execution_cpu_100ns.map(|x| x.to_string()),
        "execution_cpu_scope": inv.cpu_scope
    })
}
fn semantic_value(pass: &PassData) -> Value {
    let value = native_value(pass);
    json!({"status": value["status"], "outputs": value["outputs"],
        "first_error": value["first_error"], "cleanup_errors": value["cleanup_errors"],
        "receipt": value["receipt"],
        "interpreter_steps_after_execute": value["interpreter_steps_after_execute"],
        "interpreter_steps_after_finish": value["interpreter_steps_after_finish"]})
}
fn frozen_semantic(row: &Value) -> Value {
    json!({"status": row["status"], "outputs": row["outputs"],
        "first_error": row["first_error"], "cleanup_errors": row["cleanup_errors"],
        "receipt": row["receipt"], "interpreter_steps_after_execute": row["interpreter_steps_after_execute"],
        "interpreter_steps_after_finish": row["interpreter_steps_after_finish"]})
}
fn run_pass(
    module: &LirModule,
    table: &[i64],
    index: usize,
    mode: i64,
    digest: &str,
    observe: bool,
) -> PassData {
    let whole = Instant::now();
    let guard_start = Instant::now();
    let guard = guard_table(table, registered_r(index), digest);
    let guard_ns = guard_start.elapsed().as_nanos();
    if let Err(error) = guard {
        return PassData {
            native: None,
            guard_error: Some(error),
            report: None,
            callback_outer_ns: 0,
            off_parent_ns: None,
            whole_driver_ns: whole.elapsed().as_nanos(),
        };
    }
    let task1 = [mode, 3, RECEIVER_PROGRAM.fuel];
    let outer = Instant::now();
    let (native, report, off_parent_ns) = if observe {
        let (native, report) = attribution::capture(|| {
            invoke(&RECEIVER_PROGRAM, module, table, &task1, guard_ns, None)
        });
        (native, report, None)
    } else {
        let parent = Instant::now();
        let native = invoke(&RECEIVER_PROGRAM, module, table, &task1, guard_ns, None);
        let elapsed = parent.elapsed().as_nanos();
        (native, None, Some(elapsed))
    };
    let callback_outer_ns = outer.elapsed().as_nanos();
    PassData {
        native: Some(native),
        guard_error: None,
        report,
        callback_outer_ns,
        off_parent_ns,
        whole_driver_ns: whole.elapsed().as_nanos(),
    }
}
fn sample_one(sample: attribution::Steps) -> Option<u64> {
    if sample.samples == 1 && sample.first == sample.last {
        sample.first
    } else {
        None
    }
}
fn timing_valid(report: &attribution::Report) -> bool {
    if report.flags != 0
        || report
            .buckets
            .iter()
            .flatten()
            .any(|b| b.entered != b.closed)
    {
        return false;
    }
    let [Some(a), Some(b), Some(c), Some(d), Some(e)] = report.steps.map(sample_one) else {
        return false;
    };
    a <= b && b <= c && c <= d && d <= e
}
fn report_value(report: &attribution::Report) -> Value {
    let valid = timing_valid(report);
    let families: Vec<Value> = FAMILY_NAMES
        .iter()
        .enumerate()
        .map(|(family, name)| {
            let phases: Vec<Value> = PHASE_NAMES
                .iter()
                .enumerate()
                .map(|(phase, name)| {
                    let b = report.buckets[family][phase];
                    json!({"id": phase, "name": name, "entered": b.entered, "closed": b.closed,
                "inclusive_ns": if valid { Some(b.inclusive_ns.to_string()) } else { None },
                "self_ns": if valid { Some(b.self_ns.to_string()) } else { None }})
                })
                .collect();
            json!({"id": family, "name": name, "phases": phases})
        })
        .collect();
    let samples: Vec<Value> = report
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            json!({
                "id": i, "first": s.first, "last": s.last, "samples": s.samples
            })
        })
        .collect();
    let delta = |end: usize, start: usize| -> Option<u64> {
        if !valid {
            return None;
        }
        sample_one(report.steps[end])?.checked_sub(sample_one(report.steps[start])?)
    };
    json!({"valid": valid, "flags": report.flags, "span_starts": report.span_starts,
        "clock_reads": report.clock_reads, "families": families, "cumulative_samples": samples,
        "initializer_vm_steps": delta(1, 0), "source_call_vm_steps": delta(3, 2),
        "execute_exit_is_cumulative": report.steps[4].last})
}
fn pass_value(pass: &PassData) -> Value {
    let attribution = pass.report.as_ref().map(report_value);
    let on_parent = pass.report.as_ref().and_then(|r| {
        if timing_valid(r) {
            Some(u128::from(
                r.buckets[0][attribution::Phase::Invocation as usize].inclusive_ns,
            ))
        } else {
            None
        }
    });
    json!({"whole_driver_ns": pass.whole_driver_ns.to_string(),
        "callback_outer_ns": pass.callback_outer_ns.to_string(),
        "callback_parent_ns": pass.off_parent_ns.or(on_parent).map(|x| x.to_string()),
        "native": native_value(pass), "attribution": attribution})
}
fn write_record(file: &mut std::fs::File, value: &Value) -> DResult<()> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    require(bytes.len() <= 1024 * 1024, "record size limit")?;
    file.write_all(&bytes)
        .and_then(|_| file.write_all(b"\n"))
        .map_err(|e| e.to_string())
}
fn run_driver(selection: &str, indices: &[usize]) -> DResult<()> {
    let driver_start = Instant::now();
    let request_path = std::env::var("LL_PDP1_ATTR_DIAG_REQUEST").map_err(|e| e.to_string())?;
    let request_bytes = read_bounded(std::path::Path::new(&request_path), 1024 * 1024)?;
    let request: Value = serde_json::from_slice(&request_bytes).map_err(|e| e.to_string())?;
    check_request(&request, selection)?;
    require(
        sha256_hex(RECEIVER_PROGRAM.source.as_bytes()) == RECEIVER_SHA,
        "compiled receiver differs",
    )?;
    let work = std::path::Path::new(request["work_root"].as_str().ok_or("work root")?)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let tmp = std::env::temp_dir()
        .canonicalize()
        .map_err(|e| e.to_string())?;
    require(
        tmp.starts_with(&work),
        "TEMP/TMP must be in this new diagnostic work folder",
    )?;
    let output = std::path::PathBuf::from(
        std::env::var("LL_PDP1_ATTR_DIAG_OUTPUT").map_err(|e| e.to_string())?,
    );
    let parent = output
        .parent()
        .ok_or("output parent")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    require(
        parent.starts_with(&work),
        "output must be in the new work folder",
    )?;
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let expected_exe =
        std::path::Path::new(request["executable"]["path"].as_str().ok_or("exe path")?)
            .canonicalize()
            .map_err(|e| e.to_string())?;
    require(exe == expected_exe, "executable path differs")?;
    let exe_bytes = read_bounded(&exe, 256 * 1024 * 1024)?;
    require(
        Some(sha256_hex(&exe_bytes).as_str()) == request["executable"]["sha256"].as_str(),
        "executable SHA differs",
    )?;
    drop(exe_bytes);
    let tables: Value = serde_json::from_slice(&read_pin(&request, "tables", Some(TABLES_SHA))?)
        .map_err(|e| e.to_string())?;
    let ledger_bytes = read_pin(&request, "frozen_ledger", Some(LEDGER_SHA))?;
    let ledger: Vec<Value> = std::str::from_utf8(&ledger_bytes)
        .map_err(|e| e.to_string())?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    let report_rows: Value =
        serde_json::from_slice(&read_pin(&request, "frozen_report_rows", Some(ROWS_SHA))?)
            .map_err(|e| e.to_string())?;
    let _ = read_pin(&request, "attribution_patch", Some(ATTRIBUTION_PATCH_SHA))?;
    let _ = read_pin(&request, "driver_patch", None)?;
    let _ = read_pin(&request, "source_inventory", None)?;
    let _ = read_pin(&request, "frozen_build", Some(FROZEN_BUILD_SHA))?;
    require(
        ledger.len() == 82 && ledger[81]["status"] == "COMPLETE" && ledger[81]["rows"] == 80,
        "frozen ledger count/footer",
    )?;
    require(
        ledger[0]["gb_seal"] == GB_SEAL && ledger[0]["program_sha256"] == RECEIVER_SHA,
        "frozen header identity",
    )?;
    require(
        tables["H"] == ledger[0]["H"]
            && tables["phase"] == "utility"
            && tables["status"] == "COMPLETE",
        "frozen tables header",
    )?;
    let entries = tables["tables"].as_array().ok_or("tables")?;
    let rr = report_rows["utility"]["rows"]
        .as_array()
        .ok_or("report utility rows")?;
    require(entries.len() == 40 && rr.len() == 80, "input counts")?;
    let mut matrices = Vec::new();
    for (i, table) in entries.iter().enumerate() {
        require(
            table["index"] == i && table["R"] == registered_r(i) && table["status"] == "OK",
            "table index/R/status",
        )?;
        let values: Vec<i64> = table["values"]
            .as_array()
            .ok_or("values")?
            .iter()
            .map(|x| x.as_i64().ok_or("non-I64".to_string()))
            .collect::<Result<_, _>>()?;
        let digest = table["digest"].as_str().ok_or("table digest")?;
        guard_table(&values, registered_r(i), digest)?;
        for mode in 0..2 {
            let k = 2 * i + mode;
            require(
                ledger[k + 1]["index"] == i
                    && ledger[k + 1]["mode"] == mode
                    && ledger[k + 1]["table_digest"] == digest,
                "frozen row order/digest",
            )?;
            require(
                ledger[k + 1]["outputs"] == rr[k]["outputs_copied"]
                    && ledger[k + 1]["receipt"] == rr[k]["receipt"]
                    && ledger[k + 1]["status"] == rr[k]["row_status"],
                "report/ledger join",
            )?;
        }
        matrices.push(values);
    }
    let preflight_ns = driver_start.elapsed().as_nanos();
    let row_thread = std::thread::current().id();
    let warm_start = Instant::now();
    let (_, warm) = attribution::capture(|| ());
    let warm = warm.ok_or("warmup report missing")?;
    require(
        warm.flags == 0 && warm.span_starts == 1 && warm.clock_reads == 2,
        "same-thread TLS warmup",
    )?;
    let warm_ns = warm_start.elapsed().as_nanos();
    let link_start = Instant::now();
    let module = link(&RECEIVER_PROGRAM).map_err(|e| format!("link: {e:#}"))?;
    let link_ns = link_start.elapsed().as_nanos();
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .map_err(|e| e.to_string())?;
    write_record(
        &mut file,
        &json!({"claim": "SOURCE", "record": "header", "schema": "LL-PDP-1-ATTRIBUTION-SIDECAR-v1",
        "request_sha256": sha256_hex(&request_bytes), "request": request, "row_indices": indices,
        "row_thread": format!("{row_thread:?}"),
        "preflight_ns": preflight_ns.to_string(), "warmup_ns": warm_ns.to_string(),
        "warmup_flags": warm.flags, "warmup_span_starts": warm.span_starts, "warmup_clock_reads": warm.clock_reads,
        "link_ns": link_ns.to_string(), "frozen_header": ledger[0],
        "source_relation": "request/inventory/build asserted by controller; files/executable/types independently hashed/checked here; not a translation proof"}),
    )?;
    let mut progress = DriverProgress::default();
    let mut attributed = 0usize;
    let mut write_ns = 0u128;
    let batch = (|| -> DResult<()> {
        for &i in indices {
            require(i < 40, "index outside fixed rows")?;
            for mode in 0..2usize {
                let whole_row_start = Instant::now();
                require(
                    std::thread::current().id() == row_thread,
                    "row thread changed after preinitialization",
                )?;
                let digest = entries[i]["digest"].as_str().ok_or("digest")?;
                progress.begin_off();
                let off = run_pass(&module, &matrices[i], i, mode as i64, digest, false);
                if !off.native.as_ref().is_some_and(Invocation::clean) {
                    write_record(
                        &mut file,
                        &json!({"claim": "SOURCE", "record": "row", "index": i, "mode": mode,
                        "off": pass_value(&off), "on": null, "status": "STOPPED_AFTER_OFF", "remaining": "NOT_ATTEMPTED"}),
                    )?;
                    return Err("observer-off native failure/refusal".into());
                }
                progress.begin_on();
                let on = run_pass(&module, &matrices[i], i, mode as i64, digest, true);
                let frozen = &ledger[1 + 2 * i + mode];
                let equal = semantic_value(&off) == semantic_value(&on);
                let frozen_equal = semantic_value(&off) == frozen_semantic(frozen);
                let valid = on.report.as_ref().is_some_and(timing_valid);
                let costs: Vec<u128> = frozen["wall_ns"]
                    .as_array()
                    .ok_or("frozen costs")?
                    .iter()
                    .map(|x| {
                        x.as_str()
                            .ok_or("cost string")?
                            .parse::<u128>()
                            .map_err(|e| e.to_string())
                    })
                    .collect::<DResult<_>>()?;
                let cost: u128 = costs.iter().sum();
                let write_start = Instant::now();
                write_record(
                    &mut file,
                    &json!({"claim": "SOURCE", "record": "row", "index": i, "mode": mode,
                    "table_digest": digest, "task1": [mode as i64, 3, 1000], "R": registered_r(i),
                    "off": pass_value(&off), "on": pass_value(&on), "off_on_equal": equal,
                    "frozen_equal": frozen_equal, "timing_attributed": valid,
                    "logical_nodes": on.native.as_ref().and_then(|v| v.outputs.as_ref()).and_then(|v| v.get(2)),
                    "logical_premise_checks": on.native.as_ref().and_then(|v| v.outputs.as_ref()).and_then(|v| v.get(3)),
                    "frozen_cost_ns": cost.to_string(), "matched_pass_nominal_ns": (2 * cost).to_string()}),
                )?;
                write_ns += write_start.elapsed().as_nanos();
                write_record(
                    &mut file,
                    &json!({"claim": "SOURCE", "record": "row_completion", "index": i, "mode": mode,
                    "whole_driver_ns": whole_row_start.elapsed().as_nanos().to_string(),
                    "scope": "through row data encode/write; this completion write in process total"}),
                )?;
                progress.complete_pair();
                attributed += usize::from(valid);
                if !equal || !frozen_equal || !on.native.as_ref().is_some_and(Invocation::clean) {
                    return Err(
                        "native off/on/frozen outputs/status/counters/receipt differ".into(),
                    );
                }
            }
        }
        Ok(())
    })();
    file.flush().map_err(|e| e.to_string())?;
    write_record(
        &mut file,
        &json!({"claim": "SOURCE", "record": "footer", "rows_begun": progress.rows_begun,
        "passes_attempted": progress.passes_attempted, "completed_pairs": progress.completed_pairs,
        "completed_pair_passes": progress.completed_pairs * 2,
        "requested_rows": indices.len() * 2, "attributed_rows": attributed,
        "remaining_rows_not_attempted": progress.rows_not_attempted(indices.len() * 2),
        "status": if batch.is_err() { "STOPPED" } else if attributed == progress.completed_pairs { "COMPLETE" } else { "COMPLETE_WITH_INVALID_ATTRIBUTION" },
        "error": batch.as_ref().err(), "driver_through_rows_and_flush_ns": driver_start.elapsed().as_nanos().to_string(),
        "row_serialization_write_ns": write_ns.to_string(), "footer_and_close": "outside this elapsed; controller records complete process/drain wall",
        "frozen_records_modified": false, "GEN_evaluations": 0}),
    )?;
    file.sync_all().map_err(|e| e.to_string())?;
    batch
}

#[test]
#[ignore = "diagnostic metadata only; no pilot row"]
fn ll_pdp1_attribution_describe() {
    println!(
        "LL_PDP1_ATTRIBUTION_DESCRIPTOR {}",
        json!({"configuration": configuration(),
        "provider_plan": provider_plan(), "collector_plan": collector_plan(), "base_commit": BASE_COMMIT})
    );
}
#[test]
#[ignore = "author evidence: indices0 and1 only, each mode, off/on matched"]
fn ll_pdp1_attribution_author_two_rows() {
    run_driver("author_two_rows", &[0, 1]).unwrap();
}
#[test]
#[ignore = "measurer only after source/account/binding review: all80 semantic rows"]
fn ll_pdp1_attribution_full() {
    let indices: Vec<usize> = (0..40).collect();
    run_driver("full", &indices).unwrap();
}
#[test]
fn ll_pdp1_attribution_rejects_bad_request_shape() {
    assert!(check_request(&json!({}), "author_two_rows").is_err());
    // Keep both frozen harness fault variants type-checked without invoking a row.
    assert!(matches!(Fault::Initialize, Fault::Initialize));
    assert!(matches!(Fault::Profile, Fault::Profile));
}
#[test]
fn ll_pdp1_attribution_flagged_report_has_no_timings() {
    let (_, report) = attribution::capture(|| ());
    let mut report = report.unwrap();
    report.steps = [attribution::Steps {
        first: Some(0),
        last: Some(0),
        samples: 1,
    }; 5];
    assert!(timing_valid(&report));
    report.flags = 128;
    let value = report_value(&report);
    assert_eq!(value["valid"], false);
    for family in value["families"].as_array().unwrap() {
        for phase in family["phases"].as_array().unwrap() {
            assert!(phase["inclusive_ns"].is_null() && phase["self_ns"].is_null());
        }
    }
}

#[test]
fn ll_pdp1_attribution_failure_prefix_accounting() {
    for (requested, completed, expected) in [
        (80, 0, (1, 1, 0, 79)),
        (80, 2, (3, 5, 2, 77)),
        (4, 0, (1, 1, 0, 3)),
        (4, 2, (3, 5, 2, 1)),
    ] {
        let mut progress = DriverProgress::default();
        for _ in 0..completed {
            progress.begin_off();
            progress.begin_on();
            progress.complete_pair();
        }
        // The next OFF attempt fails/refuses; ON and pair completion never occur.
        progress.begin_off();
        assert_eq!(
            (
                progress.rows_begun,
                progress.passes_attempted,
                progress.completed_pairs,
                progress.rows_not_attempted(requested)
            ),
            expected
        );
    }
}
