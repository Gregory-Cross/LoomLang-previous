# Reachability census: continuation report

Cloud session 5 · 2026-11-05 · branch `cloud/reachability-census-1` (from `mainline/w1-fnd` at `ff1089143f3911c6c7572c4713630d53f6a5fee1`).
The session stopped early when credits ran short. This file says what is done, what is not, and how to finish.

## Status

**PARTIAL.** The measured census is complete; the interpretive sections are complete except the items below.

| Task item | Status |
|---|---|
| 1. Classify every module | **Done.** `REACHABILITY.json`, 766 rows, rustc dead-code analysis in 14 build variants. |
| 2. Sizes per module and class; largest test-only and dead areas | **Done.** Report sections 1, 3, 4. |
| 3. The audit's inputs | **Done** (spec summary added in `AUDIT_SPEC_SUMMARY.md`); was **mostly done**. Layers, reachability and simplification proposals (section 5). **Missing:** the summary of what the installed spec says the audit must decide, and alternative designs from the spec (agent stopped). |
| 4. Duplication | **Done from scans and two agents' findings** (section 6). The dedicated duplication agent was stopped; items are not all re-checked. |
| 5. Thesis map | **Done** (section 7), dimension per area from helper agents (INFERENCE). |
| 6. Report | **Done:** `REACHABILITY_CENSUS.md`, `REACHABILITY.json`, tools in `census-tools/`. |
| Independent verification | **NOT RUN.** The refuter workflow was stopped before reporting. |

## Headline (SOURCE, census run; rustc 1.97.0, Linux, indicative only)

- 59,382 lines (9.2%) of `src/` can run in the product (main.rs plus the public driver up to the `UsageLinearityAuditUnavailable` stop).
- 45,777 lines (7.1%) are public back-end API that cannot run past the stop; 333,621 lines (51.7%) are test code; 102,306 (15.9%) are
  non-test code only tests reach; 66,249 (10.3%) are pilot features; 3,935 are dead; 3,372 are not compiled.
- The usage-linearity handoff (168,246 lines) has no production caller; about 64,000 of its lines are self-metering and measurement.

## Next steps, in order

1. **Independent check (highest value).** Rerun the stopped verification: the stop model (`census-tools/pipeline_stop_model.diff`) and
   the 33 sampled functions in `census-tools/verify_samples.json`, by a reviewer who did not write the census.
2. **Audit specification (section 5.2).** Read `docs/compiler/USAGE_LINEARITY_*.md`, `docs/spec/` (target spec lines 977-986, 1886)
   and the module docs of the handoff; summarize what the audit must decide, its minimal inputs, and which handoff layer each input needs.
3. **Duplication follow-up.** Confirm items 6.2.1 to 6.2.8 by reading, and size the `private_p0_s1` overlap precisely.
4. **Windows check.** Rerun the variants on the owner's toolchain (GNU Rust 1.96.1, Windows), since `#[cfg(windows)]` code was not
   compiled here.

## How to rerun the measurement

1. Build `census-tools/modmap` and run it on the repository: `cargo run --release -- <repo> inventory.json`.
2. Copy the repository outside itself; for each variant, replace `src/lib.rs` with the matching `census-tools/lib_*_roots.rs.txt` (and,
   for the runnable variants, apply `pipeline_stop_model.diff`); run `cargo check --locked --lib --message-format=json` with
   `RUSTFLAGS="--force-warn dead_code --force-warn unused_macros"` (`run_variants.sh`, `run_runnable_variants.sh`). For the
   `*_nounused` variants also comment out the four `#[used]` lines.
3. Run `join.py`, `rows.py` and `thesis_agg.py` (paths at the top of each script point to the old scratch directory; edit `S=`).

## Non-claims

No source was changed; the branch holds only `cloud-reports/`. Nothing here is a review, acceptance, conformance or phase decision.
Proposals in the report are for the owner.
