# Loom `src/` reachability census (stage 1: measured reachability)

Cloud session 5 · 2026-11-05 · branch `cloud/reachability-census-1`, built from `mainline/w1-fnd` at
`ff1089143f3911c6c7572c4713630d53f6a5fee1`. Per-module data: `cloud-reports/REACHABILITY.json` (one row per `.rs` file in `src/`).

**Status:** stage 1 of 3. This version holds the measured reachability and sizes. The audit-input, duplication and thesis sections follow
in the next commits.

## The result in plain words

Of the 645,056 lines in `src/`, about **62,000 lines (9.6%) can run in production** today. Production means `src/main.rs` plus the public
compile driver (`Linker` and `CompilerPipeline`) up to the point where it always stops, `UsageLinearityAuditUnavailable`. Another **46,000
lines (7.1%)** are wired to the public API but cannot run, because they sit after that stop. **More than half of `src/` (334,000 lines,
52%) is test code**, and a further **102,000 lines (16%) are ordinary-looking code that only tests reach.** Optional pilot features hold
66,000 lines, almost all reached only by tests or by the example benchmarks. Truly dead code is small: about 3,900 lines that nothing
reaches, plus one orphan file and a nested separate crate (3,400 lines) that the Loom crate never compiles.

The usage-linearity handoff (`src/compiler/callable_materialization/usage_linearity_handoff_v5/`, 167 files, 168,000 lines with the files
it pulls in) is the largest single block: about **2,400 of its lines run in production**; 97,000 are test code and 61,000 are reached only by
tests.

| Line class (every line of `src/` counted once) | Lines | Share |
|---|---:|---:|
| Production, runnable (`prod_runnable`) | 61,743 | 9.6% |
| Production API, cannot run past the UsageLinearity stop (`prod_api_static`) | 45,777 | 7.1% |
| Reached only by unit tests (`test_only`) | 102,306 | 15.9% |
| Reached only by `tests/*.rs` or `examples/*.rs` (`integration_or_example`) | 3,049 | 0.5% |
| Test code itself (`#[cfg(test)]`, `test_code`) | 333,621 | 51.7% |
| Pilot features: reached only by tests / by examples | 43,214 / 20,970 | 6.7% / 3.3% |
| Pilot features: runnable / static API / pub-only | 858 / 649 / 577 | 0.3% |
| Dead: reached by nothing, even counting every `pub` item (`dead`) | 2,692 | 0.4% |
| Dead: `pub`, but nothing in production, tests or examples uses it (`pub_surface_only`) | 1,243 | 0.2% |
| Needs a cfg not enabled here (Windows, `kani`, `loom_c4_m2_link` alone) | 217 | 0.0% |
| Not compiled at all (orphan file; nested separate crate) | 3,372 | 0.5% |
| `use`/`mod` lines; blank and comment lines between items | 8,492 / 16,276 | 3.8% |
| **Total** | **645,056** | |

SOURCE for every number in this section: the census run described in "Method", over the files named in `REACHABILITY.json`.

## Method (how the classes were measured)

1. **Inventory (SOURCE, run here).** A scratch `syn` 2 tool, outside the repository, walked the module tree from `src/lib.rs` and
   `src/main.rs`, following `mod` declarations, `#[path]` attributes and item-level `include!`. It recorded 976 modules (749 file modules,
   227 inline) and 31,433 items with their line extents, own `#[cfg]` attributes and the `#[cfg]` chain of their enclosing modules.
2. **The compiler's own dead-code analysis (SOURCE, run here).** In a scratch copy, `src/lib.rs` was replaced by one that declares the top
   modules privately and re-exports only a chosen root set. `cargo check --locked --lib` then ran with `--force-warn dead_code
   --force-warn unused_macros`, which also overrides the source's own `#[allow(dead_code)]` attributes (44 sites). With the modules private,
   rustc treats only the chosen roots as live, so everything else it reports is unreachable from them.

   | Variant | Roots | Dead items reported |
   |---|---|---:|
   | `asis_def` | the crate as it is: every `pub` item (rustc's ordinary view) | 2,530 |
   | `main_def` | `src/main.rs` only (`Linker::new`) | 7,626 |
   | `pipe_def` | main + `Linker` + everything `pub` in `compiler::pipeline` (static public pipeline) | 4,224 |
   | `run_def` | main + the runnable driver only, with the UsageLinearity stop modeled (below) | 5,390 |
   | `pipe_def_test` | `pipe_def` + every unit test (`--profile test`) | 467 |
   | `asis_all`, `pipe_all`, `run_all` | as above, `--all-features` | 2,575 / 7,394 / 8,630 |
   | `integ_all` | `pipe_all` + every item imported by `tests/*.rs` and `examples/*.rs` | 6,279 |
   | `integ_all_test` | `integ_all` + every unit test | 578 |
   | `integ_all_test_m2` | the same with `--cfg loom_c4_m2_link` | 556 |

   Counts are matched items (a diagnostic naming several methods counts each). Fields and enum variants were not counted as lines.
3. **Modeling the stop (SOURCE + INFERENCE).** `CompilerPipeline::lower_to_lir` runs the effect audit and then always returns
   `CompilerPipelineError::UsageLinearityAuditUnavailable` (`src/compiler/pipeline.rs:733-742`). `LoweredCompilation` is constructed only at
   `pipeline.rs:776`, inside the `#[cfg(test)]` function `lower_to_lir_for_backend_regression` (`pipeline.rs:744-779`);
   `ValidatedCompilation`, `LegalizedCompilation` and `NativeCompilation` are constructed only inside the methods of the previous stage
   (`pipeline.rs:384, 435, 524`). So outside tests, `compile_to_backend_legal` and `compile_jit` can only return the stop error. In the
   `run_*` variants (scratch copy only) those two bodies and `LoweredCompilation::validate_lir` were reduced to that single reachable
   outcome; this does not change behavior outside `cfg(test)` (INFERENCE from the cited constructors). Without this step, rustc counts the
   whole native back end as reachable, because the stage types appear in public signatures.
4. **Line attribution (SOURCE).** Each source line is assigned to the innermost item covering it (attributes and doc comments included),
   and the item's class is decided from the variants: `prod_runnable` if live in `run_def`; else `prod_api_static` if live in `pipe_def`;
   else `integration_or_example` if live in `integ_all`; else `test_only` if live in a test variant; else `pub_surface_only` if live in
   `asis_def`; else `dead`. Code compiled only under pilot features gets the `feature_` versions; code compiled only under `cfg(test)` is
   `test_code`. Trait-impl members inherit the liveness of their self type (rustc does not lint them one by one).
5. **Toolchain:** rustc 1.97.0 (2d8144b78 2026-07-07), cargo 1.97.0, stable `x86_64-unknown-linux-gnu`; `cargo check` of the crate took
   6–75 s per variant. Indicative only: the owner's measurements use Windows and pinned GNU Rust 1.96.1, so `#[cfg(windows)]` code (about 15
   sites) is not compiled here and `#[cfg(unix)]` code is.

## Not compiled at all (SOURCE)

| File(s) | Lines | Why |
|---|---:|---|
| `src/external_tsp_checker/` (14 files) | 2,773 | A separate crate (`src/external_tsp_checker/Cargo.toml`, package `loom_external_tsp_checker`), not a module of Loom. |
| `src/codegen/translate_node_iterative_gemini.rs` | 599 | No `mod` declaration or `include!` names it. |

Four further files that look orphaned are compiled through `include!`: `i2p_c4_actual_peak_ledger.rs` (from `i2p_private_candidate.rs:71`),
`accounting_v2_tests.rs` and `invocation_compatibility_v2_tests.rs` (from `i2b_candidate_protocol_meet.rs:4989, 4992`), and
`src/lir/managed_group_transaction/tests/composition_driver.rs` (from
`src/compiler/representation_classifier/managed_sum_p2_tests/k3_direct_join_tests/k4f_prefix_entry_tests.rs:168`).
`src/loomlab/tsp/teacher_oracle_controls/oracle.rs` is compiled twice: as its own module and again through
`#[path = "../../teacher_oracle_controls/oracle.rs"]` at `src/loomlab/tsp/restricted_mask/tests/g09_controls.rs:17`.
