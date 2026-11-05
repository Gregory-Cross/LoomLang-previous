//! Direction 4, E1 (Claude D card 0215; design and rules fixed in advance in
//! `tests/fixtures/loomlab/LL_PDP1_REUSE_E1_DESIGN.json`; Claude A's ruling of
//! 2026-11-04). Arms A (validate per invocation), B1 (validate once per
//! artifact) and B2 (a measurement arm only: B1 plus the prepared route's replay
//! satisfied from the token) at n = 5, over G's 40 frozen tables and both modes,
//! observer off, counterbalanced. A child of G's driver: it reuses that driver's
//! guard, invoke, pins, records and frozen checks unchanged.
use super::*;
use crate::lir::interpreter::validate_once_for_test::{ConstructionNs, ValidatedModuleForTest};

const E1_REQUEST_SCHEMA: &str = "LL-PDP-1-REUSE-E1-REQUEST-v1";
const E1_SIDECAR_SCHEMA: &str = "LL-PDP-1-REUSE-E1-SIDECAR-v1";
const E1_BASE_COMMIT: &str = "e1b47ade717e154b0e4564e9a5e1a0e8b92d3292";
const DRIVER_PATCH_SHA: &str = "683a3b5532ae10fa71820e710eea1470f116f8e75a90bd6fe3ccf24d97799301";
const E1_DESIGN: &str =
    include_str!("../../../../tests/fixtures/loomlab/LL_PDP1_REUSE_E1_DESIGN.json");
const E1_DESIGN_SHA: &str = "96fd023128e659a2f47b716bcf69e117ae8d7368e5de98ecccfd30a8c80709e9";

fn design() -> Value {
    serde_json::from_str(E1_DESIGN).expect("E1 design fixture")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    A,
    B1,
    B2,
}
impl Arm {
    fn name(self) -> &'static str {
        match self {
            Arm::A => "A",
            Arm::B1 => "B1",
            Arm::B2 => "B2",
        }
    }
}
const ARMS: [Arm; 3] = [Arm::A, Arm::B1, Arm::B2];
/// The design's arm order (R1, G141-01): the permutation of (A, B1, B2) chosen
/// by index mod 6 for the index's first mode, and its reverse for the second
/// mode, the three-arm form of EXPERIMENT.md's ABBA/BAAB, so every pair of arms
/// runs in both orders within every index.
fn arm_order(index: usize, mode_position: usize) -> [Arm; 3] {
    const P: [[usize; 3]; 6] = [
        [0, 1, 2],
        [1, 2, 0],
        [2, 0, 1],
        [0, 2, 1],
        [2, 1, 0],
        [1, 0, 2],
    ];
    let mut order = P[index % 6].map(|k| ARMS[k]);
    if mode_position == 1 {
        order.reverse();
    }
    order
}
/// The design's mode order: mode 0 first when index mod 4 is 0 or 1.
fn mode_order(index: usize) -> [usize; 2] {
    if index % 4 < 2 { [0, 1] } else { [1, 0] }
}
fn limits() -> InterpreterLimits {
    InterpreterLimits {
        max_call_depth: 1_024,
        max_steps: RECEIVER_PROGRAM.max_steps,
    }
}

/// One timed (or observer-on) pass of one arm.
struct ArmPass {
    native: Option<Invocation>,
    guard_error: Option<String>,
    report: Option<attribution::Report>,
    construction: Option<ConstructionNs>,
    b2_satisfied: Option<u64>,
    whole_driver_ns: u128,
}

/// Step 2's constructor for one arm: A validates; B1 and B2 build from the token.
fn run_invocation<'m>(
    arm: Arm,
    module: &'m LirModule,
    token: &ValidatedModuleForTest<'m>,
    table: &[i64],
    task1: &[i64],
    guard_ns: u128,
    fault: Option<Fault>,
    construction: &mut Option<ConstructionNs>,
) -> Invocation {
    match arm {
        Arm::A => invoke(&RECEIVER_PROGRAM, module, table, task1, guard_ns, fault),
        Arm::B1 | Arm::B2 => invoke_with(
            &RECEIVER_PROGRAM,
            module,
            table,
            task1,
            guard_ns,
            fault,
            &mut |m, l| {
                token.interpreter(m, l).map(|(interpreter, ns)| {
                    *construction = Some(ns);
                    interpreter
                })
            },
        ),
    }
}

/// G's `run_pass` for one arm: the same guard and whole-driver scope. B2's guard
/// is taken after the table guard and released after the invocation, inside the
/// whole-driver interval.
fn run_arm_pass<'m>(
    arm: Arm,
    module: &'m LirModule,
    token: &ValidatedModuleForTest<'m>,
    table: &[i64],
    index: usize,
    mode: i64,
    digest: &str,
    observe: bool,
) -> ArmPass {
    let whole = Instant::now();
    let guard_start = Instant::now();
    let guard = guard_table(table, registered_r(index), digest);
    let guard_ns = guard_start.elapsed().as_nanos();
    let refused = |error: String, whole: Instant| ArmPass {
        native: None,
        guard_error: Some(error),
        report: None,
        construction: None,
        b2_satisfied: None,
        whole_driver_ns: whole.elapsed().as_nanos(),
    };
    if let Err(error) = guard {
        return refused(error, whole);
    }
    let task1 = [mode, 3, RECEIVER_PROGRAM.fuel];
    let b2 = if arm == Arm::B2 {
        match token.b2_replay_guard(module) {
            Ok(g) => Some(g),
            Err(error) => return refused(error, whole),
        }
    } else {
        None
    };
    let mut construction = None;
    let (native, report) = if observe {
        attribution::capture(|| {
            run_invocation(
                arm,
                module,
                token,
                table,
                &task1,
                guard_ns,
                None,
                &mut construction,
            )
        })
    } else {
        (
            run_invocation(
                arm,
                module,
                token,
                table,
                &task1,
                guard_ns,
                None,
                &mut construction,
            ),
            None,
        )
    };
    let b2_satisfied = b2.as_ref().map(|g| g.satisfied());
    drop(b2);
    ArmPass {
        native: Some(native),
        guard_error: None,
        report,
        construction,
        b2_satisfied,
        whole_driver_ns: whole.elapsed().as_nanos(),
    }
}

fn as_pass_data(pass: &ArmPass) -> PassData {
    PassData {
        native: pass.native.as_ref().map(|inv| Invocation {
            outputs: inv.outputs.clone(),
            first_error: inv.first_error.clone(),
            cleanup_errors: inv.cleanup_errors.clone(),
            receipt: inv.receipt,
            steps_after_execute: inv.steps_after_execute,
            steps_after_finish: inv.steps_after_finish,
            wall_ns: inv.wall_ns,
            execution_cpu_100ns: inv.execution_cpu_100ns,
            cpu_scope: inv.cpu_scope.clone(),
        }),
        guard_error: pass.guard_error.clone(),
        report: None,
        callback_outer_ns: 0,
        off_parent_ns: None,
        whole_driver_ns: pass.whole_driver_ns,
    }
}
fn construction_value(ns: &Option<ConstructionNs>) -> Value {
    ns.map_or(Value::Null, |ns| {
        json!({"identity_ns": ns.identity_ns.to_string(), "limits_ns": ns.limits_ns.to_string(),
            "clone_ns": ns.clone_ns.to_string(), "fresh_ns": ns.fresh_ns.to_string(),
            "total_ns": (ns.identity_ns + ns.limits_ns + ns.clone_ns + ns.fresh_ns).to_string()})
    })
}
fn validate_step_ns(pass: &ArmPass) -> Option<u128> {
    pass.native.as_ref().and_then(|inv| inv.wall_ns[1])
}

// ------------------------------------------------- the statistics (design)

/// One completed (index, mode) row's timings.
#[derive(Clone, Copy, Debug)]
struct RowTimes {
    a_ns: u128,
    b1_ns: u128,
    b2_ns: Option<u128>,
    a_validate_ns: u128,
    b1_construction_ns: u128,
}
struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}
fn share(rows: &[RowTimes], mint_ns: f64, b: impl Fn(&RowTimes) -> u128) -> f64 {
    let a: u128 = rows.iter().map(|r| r.a_ns).sum();
    let x: u128 = rows.iter().map(b).sum();
    1.0 - (x as f64 + mint_ns) / a as f64
}
fn median(mut v: Vec<u128>) -> f64 {
    v.sort_unstable();
    let n = v.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        v[n / 2] as f64
    } else {
        (v[n / 2 - 1] as f64 + v[n / 2] as f64) / 2.0
    }
}
fn mean(v: &[u128]) -> f64 {
    v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64
}
/// The design's bootstrap: `resamples` resamples of the rows with replacement
/// (row = next() mod rows), S per resample, sorted; returns (2.5%, 97.5%).
fn bootstrap(
    rows: &[RowTimes],
    mint_ns: f64,
    seed: u64,
    resamples: usize,
    b: &dyn Fn(&RowTimes) -> u128,
) -> (f64, f64) {
    let mut rng = SplitMix64(seed);
    let mut s = Vec::with_capacity(resamples);
    let mut pick = Vec::with_capacity(rows.len());
    for _ in 0..resamples {
        pick.clear();
        for _ in 0..rows.len() {
            pick.push(rows[(rng.next() % rows.len() as u64) as usize]);
        }
        s.push(share(&pick, mint_ns, b));
    }
    s.sort_by(f64::total_cmp);
    (s[resamples / 40 - 1], s[resamples - resamples / 40 - 1])
}
/// The design's verdict on A against B1 (B2 is reported, never judged). The
/// observer checks are reported, not a success gate (R1, G141-02).
fn statistics(rows: &[RowTimes], mints: &[u128], observer_ok: bool, exact: bool) -> Value {
    let d = design();
    let threshold = d["threshold"].as_f64().unwrap();
    let seed = d["statistics"]["bootstrap"]["seed"].as_u64().unwrap();
    let resamples = d["statistics"]["bootstrap"]["resamples"].as_u64().unwrap() as usize;
    if rows.is_empty() || mints.is_empty() {
        return json!({"verdict": "NOT_A_RESULT", "reason": "no completed rows or no mint"});
    }
    let mint = mean(mints);
    let s = share(rows, mint, |r: &RowTimes| r.b1_ns);
    let (lo, hi) = bootstrap(rows, mint, seed, resamples, &|r: &RowTimes| r.b1_ns);
    let p: Vec<u128> = rows.iter().map(|r| r.b1_construction_ns).collect();
    let saving: Vec<u128> = rows.iter().map(|r| r.a_validate_ns).collect();
    let (p_mean, p_median, s_mean, s_median) = (
        mean(&p),
        median(p.clone()),
        mean(&saving),
        median(saving.clone()),
    );
    let premise_stop = p_mean >= s_mean || p_median >= s_median;
    let dominance_stop = s < threshold;
    let verdict = if !exact {
        "STOP_CORRECTNESS"
    } else if premise_stop {
        "STOP_PREMISE"
    } else if dominance_stop {
        "STOP_DOMINANCE"
    } else if lo >= threshold {
        "SUCCESS_SHARE"
    } else {
        "NO_SUCCESS"
    };
    let b2_rows: Vec<RowTimes> = rows.iter().copied().filter(|r| r.b2_ns.is_some()).collect();
    let b2 = if b2_rows.is_empty() {
        Value::Null
    } else {
        let s2 = share(&b2_rows, mint, |r: &RowTimes| r.b2_ns.unwrap());
        let (l2, h2) = bootstrap(&b2_rows, mint, seed, resamples, &|r: &RowTimes| {
            r.b2_ns.unwrap()
        });
        let s1 = share(&b2_rows, mint, |r: &RowTimes| r.b1_ns);
        json!({"rows": b2_rows.len(), "S_B2": s2, "bootstrap_95": [l2, h2],
            "replay_cost_share_S_B2_minus_S_B1_same_rows": s2 - s1,
            "label": "the replay's cost only; never evidence that omitting the replay is safe"})
    };
    json!({"rows": rows.len(), "mints": mints.len(), "mean_mint_ns": mint, "S": s, "bootstrap_95": [lo, hi],
        "P_mean_ns": p_mean, "P_median_ns": p_median, "saving_mean_ns": s_mean, "saving_median_ns": s_median,
        "premise_stop": premise_stop, "dominance_stop": dominance_stop, "observer_checks_ok": observer_ok,
        "exact": exact, "threshold": threshold, "seed": seed, "resamples": resamples, "verdict": verdict, "b2": b2})
}

// ------------------------------------------------- the request and the run

fn check_e1_request(request: &Value, selection: &str) -> DResult<()> {
    require(request["schema"] == E1_REQUEST_SCHEMA, "request schema")?;
    require(request["selection"] == selection, "selection differs")?;
    require(request["base_commit"] == E1_BASE_COMMIT, "base commit")?;
    require(
        request["configuration"] == configuration(),
        "configuration differs",
    )?;
    require(request["design"] == design(), "design differs")?;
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
/// Phase entry counts from an observer report (bucket entered).
fn entered(report: &attribution::Report, family: usize, phase: attribution::Phase) -> u64 {
    report.buckets[family][phase as usize].entered
}
fn observer_expected(arm: Arm, pass: &ArmPass) -> bool {
    let Some(report) = pass.report.as_ref() else {
        return false;
    };
    let validation = entered(report, 1, attribution::Phase::Validation);
    let exec_corr = entered(report, 2, attribution::Phase::PrivateCorrespondence);
    match arm {
        Arm::A => validation == 1 && exec_corr == 1,
        Arm::B1 => validation == 0 && exec_corr == 1,
        Arm::B2 => validation == 0 && exec_corr == 0 && pass.b2_satisfied.unwrap_or(0) >= 1,
    }
}

fn run_e1(selection: &str, indices: &[usize]) -> DResult<()> {
    let driver_start = Instant::now();
    require(
        sha256_hex(E1_DESIGN.as_bytes()) == E1_DESIGN_SHA,
        "design fixture differs",
    )?;
    let request_path = std::env::var("LL_PDP1_REUSE_E1_REQUEST").map_err(|e| e.to_string())?;
    let request_bytes = read_bounded(std::path::Path::new(&request_path), 1024 * 1024)?;
    let request: Value = serde_json::from_slice(&request_bytes).map_err(|e| e.to_string())?;
    check_e1_request(&request, selection)?;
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
        "TEMP/TMP must be in this new work folder",
    )?;
    let output = std::path::PathBuf::from(
        std::env::var("LL_PDP1_REUSE_E1_OUTPUT").map_err(|e| e.to_string())?,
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
    let _ = read_pin(&request, "attribution_patch", Some(ATTRIBUTION_PATCH_SHA))?;
    let _ = read_pin(&request, "driver_patch", Some(DRIVER_PATCH_SHA))?;
    let _ = read_pin(&request, "e1_patch", None)?;
    let _ = read_pin(&request, "source_inventory", None)?;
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
    require(entries.len() == 40, "input counts")?;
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
            require(
                ledger[2 * i + mode + 1]["index"] == i
                    && ledger[2 * i + mode + 1]["mode"] == mode
                    && ledger[2 * i + mode + 1]["table_digest"] == digest,
                "frozen row order/digest",
            )?;
        }
        matrices.push(values);
    }
    let preflight_ns = driver_start.elapsed().as_nanos();
    let row_thread = std::thread::current().id();
    let (_, warm) = attribution::capture(|| ());
    let warm = warm.ok_or("warmup report missing")?;
    require(
        warm.flags == 0 && warm.span_starts == 1 && warm.clock_reads == 2,
        "same-thread TLS warmup",
    )?;
    let link_start = Instant::now();
    let module = link(&RECEIVER_PROGRAM).map_err(|e| format!("link: {e:#}"))?;
    let link_ns = link_start.elapsed().as_nanos();
    // The token mints (design: 5; the first is used).
    let mut mint_ns = Vec::new();
    let mut token = None;
    let mints = design()["token_mints"].as_u64().ok_or("token_mints")? as usize;
    for _ in 0..mints {
        let t = Instant::now();
        let minted = ValidatedModuleForTest::mint(&module, limits())?;
        mint_ns.push(t.elapsed().as_nanos());
        if token.is_none() {
            token = Some(minted);
        }
    }
    let token = token.ok_or("no token")?;
    require(
        std::ptr::eq(token.module(), &module),
        "token module identity",
    )?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)
        .map_err(|e| e.to_string())?;
    write_record(
        &mut file,
        &json!({"claim": "SOURCE", "record": "header", "schema": E1_SIDECAR_SCHEMA,
        "request_sha256": sha256_hex(&request_bytes), "request": request, "row_indices": indices,
        "design_sha256": E1_DESIGN_SHA, "row_thread": format!("{row_thread:?}"),
        "preflight_ns": preflight_ns.to_string(), "link_ns": link_ns.to_string(),
        "mint_ns": mint_ns.iter().map(|x| x.to_string()).collect::<Vec<_>>(), "frozen_header": ledger[0]}),
    )?;
    let mut times = Vec::new();
    let mut b2_live = true;
    let mut b2_inequal_at: Option<(usize, usize)> = None;
    let mut exact = true;
    let mut begun = 0usize;
    let batch = (|| -> DResult<()> {
        for &i in indices {
            require(i < 40, "index outside fixed rows")?;
            for (mode_position, mode) in mode_order(i).into_iter().enumerate() {
                require(
                    std::thread::current().id() == row_thread,
                    "row thread changed",
                )?;
                let digest = entries[i]["digest"].as_str().ok_or("digest")?;
                let frozen = frozen_semantic(&ledger[1 + 2 * i + mode]);
                begun += 1;
                let mut row: [Option<ArmPass>; 3] = [None, None, None];
                for (position, arm) in arm_order(i, mode_position).into_iter().enumerate() {
                    if arm == Arm::B2 && !b2_live {
                        write_record(
                            &mut file,
                            &json!({"claim": "SOURCE", "record": "pass", "index": i, "mode": mode,
                            "arm": arm.name(), "position": position, "status": "B2_DROPPED_AFTER_INEQUALITY"}),
                        )?;
                        continue;
                    }
                    let pass = run_arm_pass(
                        arm,
                        &module,
                        &token,
                        &matrices[i],
                        i,
                        mode as i64,
                        digest,
                        false,
                    );
                    let data = as_pass_data(&pass);
                    write_record(
                        &mut file,
                        &json!({"claim": "SOURCE", "record": "pass", "index": i, "mode": mode, "arm": arm.name(),
                        "position": position, "table_digest": digest, "whole_driver_ns": pass.whole_driver_ns.to_string(),
                        "native": native_value(&data), "construction": construction_value(&pass.construction),
                        "b2_replays_satisfied": pass.b2_satisfied, "frozen_equal": semantic_value(&data) == frozen}),
                    )?;
                    row[arm as usize] = Some(pass);
                }
                let sem = |k: usize| row[k].as_ref().map(|p| semantic_value(&as_pass_data(p)));
                let (a, b1, b2) = (sem(0), sem(1), sem(2));
                let a_ok = a.as_ref() == Some(&frozen)
                    && row[0]
                        .as_ref()
                        .and_then(|p| p.native.as_ref())
                        .is_some_and(Invocation::clean);
                let b1_ok = b1.as_ref() == Some(&frozen) && b1 == a;
                if let Some(b2v) = &b2 {
                    if Some(b2v) != a.as_ref() {
                        b2_live = false;
                        b2_inequal_at = Some((i, mode));
                    }
                }
                write_record(
                    &mut file,
                    &json!({"claim": "SOURCE", "record": "row", "index": i, "mode": mode,
                    "a_frozen_equal": a_ok, "b1_equal": b1_ok, "b2_equal": b2.as_ref().map(|v| Some(v) == a.as_ref()),
                    "b2_live": b2_live}),
                )?;
                if !a_ok || !b1_ok {
                    exact = false;
                    return Err("A or B1 differs from the frozen row or from each other".into());
                }
                let (pa, pb1) = (row[0].as_ref().unwrap(), row[1].as_ref().unwrap());
                let c = pb1.construction.ok_or("B1 construction missing")?;
                times.push(RowTimes {
                    a_ns: pa.whole_driver_ns,
                    b1_ns: pb1.whole_driver_ns,
                    b2_ns: if b2_live {
                        row[2].as_ref().map(|p| p.whole_driver_ns)
                    } else {
                        None
                    },
                    a_validate_ns: validate_step_ns(pa).ok_or("A validate step missing")?,
                    b1_construction_ns: c.identity_ns + c.limits_ns + c.clone_ns + c.fresh_ns,
                });
            }
        }
        Ok(())
    })();
    // The observer-on check pass per arm (index 0, mode 0), after the timed rows.
    let mut observer_ok = batch.is_ok();
    if batch.is_ok() {
        let digest = entries[0]["digest"].as_str().ok_or("digest")?;
        let frozen = frozen_semantic(&ledger[1]);
        for arm in ARMS {
            let pass = run_arm_pass(arm, &module, &token, &matrices[0], 0, 0, digest, true);
            let met = observer_expected(arm, &pass);
            let equal = semantic_value(&as_pass_data(&pass)) == frozen;
            if arm != Arm::B2 {
                observer_ok &= met && equal;
            }
            write_record(
                &mut file,
                &json!({"claim": "SOURCE", "record": "observer_check", "arm": arm.name(),
                "expectation_met": met, "frozen_equal": equal, "b2_replays_satisfied": pass.b2_satisfied,
                "attribution": pass.report.as_ref().map(report_value)}),
            )?;
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    let stats = if batch.is_ok() {
        statistics(&times, &mint_ns, observer_ok, exact)
    } else {
        json!({"verdict": "STOPPED", "reason": batch.as_ref().err()})
    };
    write_record(
        &mut file,
        &json!({"claim": "SOURCE", "record": "footer", "requested_rows": indices.len() * 2, "rows_begun": begun,
        "completed_rows": times.len(), "status": if batch.is_err() { "STOPPED" } else { "COMPLETE" },
        "error": batch.as_ref().err(), "b2_inequal_at": b2_inequal_at, "statistics": stats,
        "driver_through_rows_ns": driver_start.elapsed().as_nanos().to_string(), "frozen_records_modified": false}),
    )?;
    file.sync_all().map_err(|e| e.to_string())?;
    batch
}

// ------------------------------------------------- selections

#[test]
#[ignore = "E1 metadata only; no row"]
fn ll_pdp1_reuse_e1_describe() {
    println!(
        "LL_PDP1_REUSE_E1_DESCRIPTOR {}",
        json!({"configuration": configuration(), "design": design(), "design_sha256": E1_DESIGN_SHA,
        "base_commit": E1_BASE_COMMIT})
    );
}
#[test]
fn ll_pdp1_reuse_e1_design_fixture_is_pinned() {
    assert_eq!(sha256_hex(E1_DESIGN.as_bytes()), E1_DESIGN_SHA);
    let d = design();
    assert_eq!(d["arms"], json!(["A", "B1", "B2"]));
    assert_eq!(d["statistics"]["bootstrap"]["resamples"], 10_000);
    assert_eq!(d["threshold"], 0.5);
}
#[test]
fn ll_pdp1_reuse_e1_rejects_bad_request_shape() {
    assert!(check_e1_request(&json!({}), "full").is_err());
    let mut ok = json!({"schema": E1_REQUEST_SCHEMA, "selection": "full", "base_commit": E1_BASE_COMMIT,
        "configuration": configuration(), "design": design(), "gb_seal": GB_SEAL,
        "frozen_executable_sha256": FROZEN_EXE_SHA, "build": {"argv": []}});
    assert!(check_e1_request(&ok, "full").is_ok());
    ok["design"]["threshold"] = json!(0.4);
    assert!(check_e1_request(&ok, "full").is_err());
}
#[test]
fn ll_pdp1_reuse_e1_order_is_counterbalanced() {
    let mut position = [[0usize; 3]; 3];
    let mut before = [[0usize; 3]; 3];
    let mut mode_first = [0usize; 2];
    for i in 0..40 {
        let mut index_before = [[0usize; 3]; 3];
        for k in 0..2 {
            let order = arm_order(i, k);
            for (p, arm) in order.into_iter().enumerate() {
                position[arm as usize][p] += 1;
                for later in &order[p + 1..] {
                    before[arm as usize][*later as usize] += 1;
                    index_before[arm as usize][*later as usize] += 1;
                }
            }
            let mut sorted = order.map(|a| a as usize);
            sorted.sort_unstable();
            assert_eq!(sorted, [0, 1, 2]);
        }
        // Within every index, every pair of arms runs in both orders.
        for x in 0..3 {
            for y in 0..3 {
                if x != y {
                    assert_eq!(index_before[x][y], 1, "index {i}");
                }
            }
        }
        mode_first[mode_order(i)[0]] += 1;
    }
    // Over the 80 rows: each pair 40/40; each arm 26 to 28 times in each position.
    // Reversing a permutation keeps its middle arm, so B2, the middle arm of
    // (B1,B2,A) and (A,B2,B1), is in the middle 28 times (R2, G142-01).
    for x in 0..3 {
        for y in 0..3 {
            if x != y {
                assert_eq!(before[x][y], 40, "{before:?}");
            }
        }
    }
    assert_eq!(position, [[27, 26, 27], [27, 26, 27], [26, 28, 26]]);
    assert_eq!(mode_first, [20, 20]);
}
#[test]
fn ll_pdp1_reuse_e1_statistics_rules() {
    let row = |a: u128, b1: u128, v: u128, c: u128| RowTimes {
        a_ns: a,
        b1_ns: b1,
        b2_ns: Some(b1 / 2),
        a_validate_ns: v,
        b1_construction_ns: c,
    };
    // A large share: S = 1 - (80 * 1 + 10) / (80 * 10) = 0.8875.
    let rows: Vec<RowTimes> = (0..80).map(|_| row(10, 1, 9, 1)).collect();
    let s = statistics(&rows, &[10], true, true);
    assert!((s["S"].as_f64().unwrap() - 0.8875).abs() < 1e-12, "{s}");
    assert_eq!(s["verdict"], "SUCCESS_SHARE");
    // The same seed gives the same interval; it brackets S.
    let again = statistics(&rows, &[10], true, true);
    assert_eq!(s["bootstrap_95"], again["bootstrap_95"]);
    // Per-invocation work dominates: S = 1 - (80 * 8 + 0) / 800 = 0.2.
    let rows: Vec<RowTimes> = (0..80).map(|_| row(10, 8, 2, 1)).collect();
    assert_eq!(
        statistics(&rows, &[0], true, true)["verdict"],
        "STOP_DOMINANCE"
    );
    // The premise costs at least the saving.
    let rows: Vec<RowTimes> = (0..80).map(|_| row(10, 1, 9, 9)).collect();
    assert_eq!(
        statistics(&rows, &[10], true, true)["verdict"],
        "STOP_PREMISE"
    );
    // Inexact rows never yield a share verdict; a failed observer check is
    // reported but does not gate success (R1, G141-02).
    let rows: Vec<RowTimes> = (0..80).map(|_| row(10, 1, 9, 1)).collect();
    assert_eq!(
        statistics(&rows, &[10], true, false)["verdict"],
        "STOP_CORRECTNESS"
    );
    let unobserved = statistics(&rows, &[10], false, true);
    assert_eq!(unobserved["verdict"], "SUCCESS_SHARE");
    assert_eq!(unobserved["observer_checks_ok"], false);
    // A share whose interval reaches below the threshold is not a success.
    let rows: Vec<RowTimes> = (0..80u128)
        .map(|k| row(10, if k % 2 == 0 { 1 } else { 9 }, 9, 1))
        .collect();
    let wide = statistics(&rows, &[0], true, true);
    assert_eq!(wide["verdict"], "NO_SUCCESS", "{wide}");
    assert_eq!(
        statistics(&[], &[10], true, true)["verdict"],
        "NOT_A_RESULT"
    );
    // A varied population: the interval brackets S.
    let rows: Vec<RowTimes> = (0..80u128)
        .map(|k| row(100 + k, 5 + k % 7, 90, 1))
        .collect();
    let s = statistics(&rows, &[50], true, true);
    let (lo, hi, x) = (
        s["bootstrap_95"][0].as_f64().unwrap(),
        s["bootstrap_95"][1].as_f64().unwrap(),
        s["S"].as_f64().unwrap(),
    );
    assert!(lo <= x && x <= hi, "{s}");
}
/// The token controls (one link pair and one mint): the identity check refuses
/// a different module (another link of the same program), the nonzero-limits
/// check keeps the production message, the B2 guard is module-bound, exclusive
/// and cleared on drop, and both injected faults keep A's first-error, cleanup
/// and receipt prefix under B1 and B2.
#[test]
#[ignore = "E1 control: two links and three validations (about 2 minutes); the measurer runs it alone"]
fn ll_pdp1_reuse_e1_token_controls() {
    use crate::lir::interpreter::validate_once_for_test::b2_replay_satisfied;
    let x = link(&RECEIVER_PROGRAM).unwrap();
    let y = link(&RECEIVER_PROGRAM).unwrap();
    assert!(!std::ptr::eq(&x, &y));
    let token = ValidatedModuleForTest::mint(&x, limits()).unwrap();
    assert_eq!(
        token.interpreter(&y, limits()).err().as_deref(),
        Some("validated-module token is for a different module")
    );
    assert_eq!(
        token.b2_replay_guard(&y).err().as_deref(),
        Some("validated-module token is for a different module")
    );
    let zero = InterpreterLimits {
        max_call_depth: 0,
        max_steps: 1,
    };
    let production = Interpreter::validate_with_limits(&x, zero).err();
    assert_eq!(
        production.as_deref(),
        Some("interpreter limits must be nonzero")
    );
    assert_eq!(token.interpreter(&x, zero).err(), production);
    assert!(token.interpreter(&x, limits()).is_ok());
    {
        let guard = token.b2_replay_guard(&x).unwrap();
        assert_eq!(
            token.b2_replay_guard(&x).err().as_deref(),
            Some("a B2 replay guard is already active")
        );
        assert!(!b2_replay_satisfied(&y));
        assert!(b2_replay_satisfied(&x));
        assert_eq!(guard.satisfied(), 1);
    }
    assert!(!b2_replay_satisfied(&x));
    let table = vec![0i64; 25];
    for fault in [Fault::Initialize, Fault::Profile] {
        let task1 = [0, 3, RECEIVER_PROGRAM.fuel];
        let a = invoke(&RECEIVER_PROGRAM, &x, &table, &task1, 0, Some(fault));
        let mut c = None;
        let b1 = run_invocation(Arm::B1, &x, &token, &table, &task1, 0, Some(fault), &mut c);
        assert!(c.is_some());
        let guard = token.b2_replay_guard(&x).unwrap();
        let b2 = run_invocation(Arm::B2, &x, &token, &table, &task1, 0, Some(fault), &mut c);
        drop(guard);
        for other in [&b1, &b2] {
            assert_eq!(other.first_error, a.first_error, "{fault:?}");
            assert_eq!(other.cleanup_errors, a.cleanup_errors, "{fault:?}");
            assert_eq!(other.receipt, a.receipt, "{fault:?}");
            assert_eq!(other.outputs, a.outputs, "{fault:?}");
            assert_eq!(other.steps_after_finish, a.steps_after_finish, "{fault:?}");
            assert_eq!(
                other.wall_ns.map(|w| w.is_some()),
                a.wall_ns.map(|w| w.is_some()),
                "{fault:?}"
            );
        }
        assert!(a.first_error.is_some(), "{fault:?}");
    }
}
#[test]
#[ignore = "author evidence: index 0 only, both modes, all three arms; needs a request"]
fn ll_pdp1_reuse_e1_author_one_index() {
    run_e1("author_one_index", &[0]).unwrap();
}
#[test]
#[ignore = "measurer only after review: all 40 indices, both modes, all three arms"]
fn ll_pdp1_reuse_e1_full() {
    let indices: Vec<usize> = (0..40).collect();
    run_e1("full", &indices).unwrap();
}
