# Loom `src/` reachability census

Cloud session 5 · 2026-11-05 · branch `cloud/reachability-census-1`, built from `mainline/w1-fnd` at
`ff1089143f3911c6c7572c4713630d53f6a5fee1`. Per-module data: `cloud-reports/REACHABILITY.json` (one row per `.rs` file in `src/`).
Tools and raw scans: `cloud-reports/census-tools/`.

**Labels.** SOURCE: read at a cited path and line, or measured by the census run (my own run, on Linux; see Method). INFERENCE: my
reasoning. PROPOSED: my suggestion, for the owner to decide. Sections 5–8 also use findings from read-only helper agents; I kept their labels
and checked the decisive ones (section 8). Terminology: Loom has no types; "type" below means a Rust construct only.

## 0. The result in plain words

1. **About 59,000 lines of `src/` (9.2%) can run in the product today.** The product is `src/main.rs` plus the public compile driver
   (`Linker` and `CompilerPipeline`). Its route is: parse and bind, elaborate, derive semantic signatures, materialize callables, prepare and
   resolve effects, finalize the effect audit, and then stop, always, with `UsageLinearityAuditUnavailable`
   (`src/compiler/pipeline.rs:204-252, 733-742`). Most of the running code is the effect audit: `effect_resolution` alone is 20,010 lines.
2. **The physical-representation half of the compiler never runs in the product.** The native back end (LIR validation, storage
   legalization, the native JIT, the private P0-S1 executable LIR: 45,777 lines, 7.1%) is wired to the public API but sits after the stop.
   The representation classifier and SSA lowering are reached only by tests and by the `#[cfg(test)]` route
   `lower_to_lir_for_backend_regression` (`pipeline.rs:744-779`).
3. **Half of `src/` is test code** (333,621 lines, 51.7%), and **another 102,306 lines (15.9%) are ordinary code that only tests reach.**
   Optional pilot features add 66,249 lines (10.3%), nearly all reached only by tests or by the example benchmarks; LoomLab is all pilot.
4. **Truly dead code is small:** 3,935 lines nothing reaches (0.6%), one orphan file and a nested separate crate (3,372 lines), and 1,712
   lines kept in every binary only by four `#[used]` statics that no code reads.
5. **The usage-linearity handoff is the largest block, and almost none of it runs.**
   `src/compiler/callable_materialization/usage_linearity_handoff_v5/` holds 167 files and 168,246 lines, counting the files it pulls in with
   `include!`. None of it is called on the production route; rustc keeps 254 of its lines live only through trait-impl rules and 1,712
   only through the `#[used]` statics; 96,638 lines are test code and 60,712 are reached only by tests. <<AUDIT_SUMMARY>>
6. <<DUP_SUMMARY>>
7. <<THESIS_SUMMARY>>

## 1. Every line of `src/`, by what reaches it

| Line class | Lines | Share |
|---|---:|---:|
| **Runnable production** (`prod_runnable`) | 59,382 | 9.2% |
| Public API, cannot run past the UsageLinearity stop (`prod_api_static`) | 45,777 | 7.1% |
| Kept in every binary only by `#[used]` statics nothing reads (`prod_kept_by_used_static`) | 1,712 | 0.3% |
| Non-test code reached only by unit tests (`test_only`) | 102,306 | 15.9% |
| Reached only by `tests/*.rs` or `examples/*.rs` (`integration_or_example`) | 3,049 | 0.5% |
| **Test code itself**, compiled only under `cfg(test)` (`test_code`) | 333,621 | 51.7% |
| Pilot features (all reachability classes; table 3.5) | 66,249 | 10.3% |
| Dead: nothing reaches it, even counting every `pub` item (`dead`) | 2,692 | 0.4% |
| Dead: `pub`, but no production code, test or example uses it (`pub_surface_only`) | 1,243 | 0.2% |
| Needs a cfg not enabled here (`windows`, `kani`, or `loom_c4_m2_link` without `test`) | 217 | 0.0% |
| Not compiled at all (section 4) | 3,372 | 0.5% |
| `use`/`mod`/macro lines and `macro_rules!` definitions; blank or comment lines between items | 25,436 | 3.9% |
| **Total** | **645,056** | |

SOURCE: the census run (Method); the per-file split is the `line_classes` field of each row in `REACHABILITY.json`.

**By module (file).** Each row of `REACHABILITY.json` also carries one `class`: the best class among the file's own non-test items, so a
file with one runnable function and 2,000 lines of tests counts as production. By that rule, 121 files are production (most also carry
inline tests), 16 are reachable only through the `#[used]` statics, 10 only through the static API, 78 only through tests, 103 are
pilot-only, 411 are test code, 1 is `pub`-surface-only, 11 hold only `mod`, `use` and macro definitions, and 15 are not compiled. Prefer the
line split for sizes.

## 2. Method

1. **Inventory (SOURCE).** A scratch `syn` 2 tool (`census-tools/modmap/`) walked the module tree from `src/lib.rs` and `src/main.rs`,
   following `mod` declarations, `#[path]` attributes and item-level `include!`. It recorded 976 modules (749 file modules, 227 inline
   modules) and 31,433 items with their line extents, own `#[cfg]` attributes and the `#[cfg]` chain of their enclosing modules.
2. **The compiler's own dead-code analysis (SOURCE).** In a scratch copy outside the repository, `src/lib.rs` was replaced by one that
   declares the top modules privately and re-exports only a chosen root set (`census-tools/lib_*_roots.rs.txt`). `cargo check --locked
   --lib --message-format=json` then ran with `RUSTFLAGS="--force-warn dead_code --force-warn unused_macros"`. `--force-warn` also
   overrides the source's own `#[allow(dead_code)]` attributes (44 sites, including `#![allow(dead_code)]` over the whole handoff at
   `usage_linearity_handoff_v5.rs:2`). This matters twice: an allowed item is silent, and rustc also treats it as a liveness seed, so its
   callees go unreported. Under `--force-warn` neither happens; the runs report dead items inside the allowed handoff (1,964 dead lines
   there in `asis_def`), which shows the override took effect. With the modules private, rustc keeps only what the chosen roots reach.

   | Variant | Roots | Dead items |
   |---|---|---:|
   | `asis_def` | the crate as it is: every `pub` item (rustc's ordinary view) | 2,530 |
   | `main_def` | `src/main.rs` only (`Linker::new`) | 7,626 |
   | `pipe_def` | main + `Linker` + everything `pub` in `compiler::pipeline` | 4,224 |
   | `run_def` | main + the runnable driver, with the stop modeled (step 3) | 5,390 |
   | `run_def_nounused` | `run_def` with the four `#[used]` attributes removed | +81 diagnostics |
   | `pipe_def_test` | `pipe_def` + every unit test (`--profile test`) | 467 |
   | `asis_all`, `pipe_all`, `run_all` | as above, `--all-features` | 2,575 / 7,394 / 8,630 |
   | `integ_all` | `pipe_all` + every item that `tests/*.rs` and `examples/*.rs` import | 6,279 |
   | `integ_all_test` | `integ_all` + every unit test | 578 |
   | `integ_all_test_m2` | the same with `--cfg loom_c4_m2_link` | 556 |

   "Dead items" counts inventory items matched to a diagnostic; a diagnostic naming several methods counts each. Fields and enum variants
   were not counted as lines.
3. **Modeling the stop (SOURCE for the facts, INFERENCE for the equivalence).** `CompilerPipeline::lower_to_lir` runs the effect audit and
   then returns `UsageLinearityAuditUnavailable` unconditionally (`pipeline.rs:733-742`). `LoweredCompilation` is built only at
   `pipeline.rs:776`, inside the `#[cfg(test)]` function `lower_to_lir_for_backend_regression`; each later stage value is built only inside
   the previous stage's method (`pipeline.rs:384, 435, 524`). So outside tests, `compile_to_backend_legal` and `compile_jit` can only return
   the stop error. In the `run_*` variants those two bodies and `LoweredCompilation::validate_lir` were reduced to that one outcome
   (`census-tools/pipeline_stop_model.diff`, scratch copy only), and the roots were the driver's entry methods named one by one
   (`census-tools/lib_runnable_roots.rs.txt`). Without this, rustc counts the whole native back end as reachable, because the stage values
   appear in public signatures. Section 8 records the independent check of this step.
4. **Line attribution (SOURCE).** Each source line goes to the innermost item covering it, with attributes and doc comments. An item is
   `prod_runnable` if live in `run_def` (and still live without `#[used]`); else `prod_api_static` if live in `pipe_def`; else
   `integration_or_example` if live in `integ_all`; else `test_only` if live in a test variant; else `pub_surface_only` if live in
   `asis_def`; else `dead`. Items compiled only under pilot features get the `feature_` classes; items compiled only under `cfg(test)` are
   `test_code`. rustc does not lint trait-impl members one by one, so they take the liveness of their self type (INFERENCE; a small
   over-count of live code is possible). A `macro_rules!` definition counts as structure, not as runnable code, because rustc marks a
   macro used whenever any compiled code expands it (649 lines; unused macros stay dead).
5. **Toolchain (SOURCE).** rustc 1.97.0 (2d8144b78 2026-07-07), cargo 1.97.0, stable `x86_64-unknown-linux-gnu`; 6–76 s per variant.
   Indicative only: the owner measures on Windows with pinned GNU Rust 1.96.1. Here `#[cfg(windows)]` code (about 15 sites) is not compiled
   and `#[cfg(unix)]` code is.

## 3. Sizes: the largest areas in each class

An "area" is a top-level module file plus its directory; the handoff is shown apart from the rest of `callable_materialization`.

**3.1 Runnable production code, by area (top 20)**

| Area | Lines in this class | Area lines | Share of area |
|---|---:|---:|---:|
| `src/compiler/effect_resolution` | 19,990 | 53,311 | 37% |
| `src/compiler/callable_materialization` | 6,156 | 13,407 | 46% |
| `src/compiler/source_entry_transport` | 3,422 | 5,400 | 63% |
| `src/compiler/effect_control` | 3,099 | 5,893 | 53% |
| `src/compiler/effect_preparation` | 2,882 | 6,245 | 46% |
| `src/compiler/semantic_signature` | 2,753 | 7,854 | 35% |
| `src/compiler/categorical_elaboration` | 1,846 | 4,656 | 40% |
| `src/compiler/effect_scc` | 1,527 | 3,171 | 48% |
| `src/parser` | 1,392 | 1,970 | 71% |
| `src/pcg/source_identity` | 1,291 | 3,003 | 43% |
| `src/pcg/phases` | 1,202 | 2,437 | 49% |
| `src/codegen/native_jit` | 1,188 | 32,226 | 4% |
| `src/compiler/private_p0_s1` | 1,133 | 44,602 | 3% |
| `src/compiler/effect_structure` | 993 | 1,743 | 57% |
| `src/lir/backend_legal` | 840 | 3,804 | 22% |
| `src/compiler/pipeline` | 677 | 2,023 | 33% |
| `src/compiler/linker` | 577 | 2,134 | 27% |
| `src/compiler/monomorphization` | 523 | 850 | 62% |
| `src/compiler/hir_transform` | 498 | 1,973 | 25% |
| `src/compiler/effect_audit` | 471 | 731 | 64% |
| *all areas* | 59,382 | | |

**3.2 Public-API code that cannot run past the stop, by area**

| Area | Lines in this class | Area lines | Share of area |
|---|---:|---:|---:|
| `src/codegen/native_jit` | 11,312 | 32,226 | 35% |
| `src/compiler/private_p0_s1` | 10,757 | 44,602 | 24% |
| `src/lir/ownership_validator` | 7,190 | 37,669 | 19% |
| `src/compiler/storage_legalizer` | 3,668 | 4,657 | 79% |
| `src/lir/validator` | 3,558 | 6,252 | 57% |
| `src/lir/backend_legal` | 2,707 | 3,804 | 71% |
| `src/lir/provenance` | 1,817 | 5,154 | 35% |
| `src/lir/module` | 1,739 | 2,507 | 69% |
| `src/compiler/closure_plan` | 364 | 1,775 | 21% |
| `src/lir/task_loop` | 287 | 346 | 83% |
| `src/lir/types` | 255 | 884 | 29% |
| `src/compiler/representation_classifier` | 214 | 29,870 | 1% |
| *all areas* | 45,777 | | |

**3.3 Non-test code that only unit tests reach, by area (top 15)**

| Area | Lines in this class | Area lines | Share of area |
|---|---:|---:|---:|
| `src/compiler/callable_materialization/usage_linearity_handoff_v5` | 60,712 | 168,246 | 36% |
| `src/lir/ownership_validator` | 18,319 | 37,669 | 49% |
| `src/lir/interpreter` | 8,115 | 24,494 | 33% |
| `src/compiler/ssa_lowerer` | 6,027 | 11,760 | 51% |
| `src/compiler/private_p0_s1` | 1,798 | 44,602 | 4% |
| `src/pcg/source_identity` | 905 | 3,003 | 30% |
| `src/codegen/native_jit` | 715 | 32,226 | 2% |
| `src/compiler/effect_preparation` | 682 | 6,245 | 11% |
| `src/compiler/effect_resolution` | 682 | 53,311 | 1% |
| `src/lir/managed_group_transaction` | 643 | 1,588 | 40% |
| `src/compiler/dictionary` | 514 | 1,444 | 36% |
| `src/lir/printer` | 506 | 510 | 99% |
| `src/lir/p0_s2` | 485 | 1,059 | 46% |
| `src/compiler/evidence` | 296 | 1,305 | 23% |
| `src/compiler/introspection` | 227 | 445 | 51% |
| *all areas* | 102,306 | | |

**3.4 Test code, by area (top 15)**

| Area | Lines in this class | Area lines | Share of area |
|---|---:|---:|---:|
| `src/compiler/callable_materialization/usage_linearity_handoff_v5` | 96,638 | 168,246 | 57% |
| `src/compiler/effect_resolution` | 30,536 | 53,311 | 57% |
| `src/compiler/private_p0_s1` | 29,058 | 44,602 | 65% |
| `src/compiler/representation_classifier` | 26,778 | 29,870 | 90% |
| `src/compiler/backend_regression` | 23,128 | 23,930 | 97% |
| `src/lir/interpreter` | 15,327 | 24,494 | 63% |
| `src/lir/ownership_validator` | 10,080 | 37,669 | 27% |
| `src/codegen/native_jit` | 9,636 | 32,226 | 30% |
| `src/loomlab/tsp` | 8,227 | 17,296 | 48% |
| `src/compiler/callable_materialization` | 7,012 | 13,407 | 52% |
| `src/loomlab/sre_study` | 6,883 | 15,936 | 43% |
| `src/compiler/ssa_lowerer` | 5,290 | 11,760 | 45% |
| `src/compiler/semantic_signature` | 4,628 | 7,854 | 59% |
| `src/compiler/vector_element_ownership` | 3,145 | 6,664 | 47% |
| `src/lir/provenance` | 2,828 | 5,154 | 55% |
| *all areas* | 333,621 | | |

**3.5 Pilot-feature code (compiled only with optional Cargo features), by area (top 15)**

| Area | Feature-only lines | Only tests reach | Only examples or integration tests reach | Runnable / static API / pub-only |
|---|---:|---:|---:|---|
| `src/loomlab/sre_study` | 8,615 | 8,509 | 0 | 40 / 0 / 66 |
| `src/loomlab/experiment` | 8,498 | 177 | 8,291 | 22 / 0 / 8 |
| `src/loomlab/tsp` | 8,304 | 4,619 | 3,674 | 5 / 0 / 6 |
| `src/codegen/native_jit` | 8,044 | 7,487 | 551 | 0 / 0 / 6 |
| `src/loomlab/atomic_metric` | 3,639 | 154 | 3,230 | 133 / 0 / 122 |
| `src/compiler/vector_element_ownership` | 3,327 | 3,219 | 0 | 0 / 0 / 108 |
| `src/loomlab/sre_model` | 2,413 | 2,410 | 0 | 0 / 0 / 3 |
| `src/compiler/categorical_egraph` | 2,260 | 2,197 | 0 | 51 / 12 / 0 |
| `src/compiler/managed_vector_trace` | 2,004 | 2,004 | 0 | 0 / 0 / 0 |
| `src/compiler/vector_map_retained` | 1,925 | 1,872 | 0 | 0 / 0 / 53 |
| `src/compiler/vector_map_managed` | 1,856 | 1,816 | 0 | 0 / 0 / 40 |
| `src/egraph` | 1,276 | 1,212 | 0 | 56 / 0 / 8 |
| `src/compiler/vector_map_consumed` | 1,138 | 1,098 | 0 | 0 / 0 / 40 |
| `src/compiler/vector_i64` | 932 | 33 | 889 | 0 / 0 / 10 |
| `src/compiler/option_fusion` | 858 | 802 | 0 | 47 / 9 / 0 |
| *all areas* | 66,249 | | | |

**What the runnable route is (SOURCE, `pipeline.rs:204-252`).** `EffectAuditPipeline::run`: evidence validation, then
`semantic_signature::derive`, then `CallableMaterialization::run`, then `EffectAuditPreparationSession::begin` and `resolve`, then EA-3D,
EA-3E and `EffectAuditFinalization::run`. Ahead of it, `Linker` parses, resolves, binds, elaborates and monomorphizes
(`src/compiler/linker.rs:99-200`). The runnable lines in `codegen/native_jit` (1,188) and `lir/backend_legal` (840) are definitions that the
session and target signing share with the back end, such as target and runtime-ABI identities (INFERENCE from the classes; not traced
line by line).

**Unit tests (SOURCE).** The inventory finds 5,405 `#[test]` functions with all features: 1,019 in the handoff, 737 in
`representation_classifier`, 544 in `effect_resolution`, 511 in `private_p0_s1`, 303 in `backend_regression`, 270 in `lir/interpreter`.

## 4. Not compiled, and code behind cfgs this census did not enable (SOURCE)

| File(s) | Lines | Why |
|---|---:|---|
| `src/external_tsp_checker/` (14 files) | 2,773 | A separate crate (`src/external_tsp_checker/Cargo.toml`, package `loom_external_tsp_checker`), not a module of Loom. |
| `src/codegen/translate_node_iterative_gemini.rs` | 599 | No `mod` declaration or `include!` names it. |

- Four files that look orphaned are compiled through `include!`: `i2p_c4_actual_peak_ledger.rs` (from `i2p_private_candidate.rs:71`),
  `accounting_v2_tests.rs` and `invocation_compatibility_v2_tests.rs` (from `i2b_candidate_protocol_meet.rs:4989, 4992`), and
  `src/lir/managed_group_transaction/tests/composition_driver.rs` (from
  `src/compiler/representation_classifier/managed_sum_p2_tests/k3_direct_join_tests/k4f_prefix_entry_tests.rs:168`).
- `src/loomlab/tsp/teacher_oracle_controls/oracle.rs` is compiled twice: as its own module, and again through
  `#[path = "../../teacher_oracle_controls/oracle.rs"]` at `src/loomlab/tsp/restricted_mask/tests/g09_controls.rs:17`.
- The custom cfg `loom_c4_m2_link` is declared in `Cargo.toml:8` and never set by default. 13 files hold code compiled only with it, all of
  it test code: `src/c4_m2_allocator_probe.rs` (1,324 lines, `cfg(all(test, loom_c4_m2_link))`, `src/lib.rs:21-22`), parts of
  `src/compiler/source_entry_transport.rs`, `src/lir/interpreter/scan_admitted_tests.rs`, and handoff test files. The
  `integ_all_test_m2` variant covered it.

## 5. The usage-linearity audit's inputs

<<AUDIT>>

## 6. Duplication

<<DUP>>

## 7. Map to the thesis

<<THESIS>>

## 8. Verification of this census

<<VERIFY>>

## 9. Limits and non-claims

- **Static, not dynamic.** Apart from the modeled stop, "runnable" means reachable in the call graph from the production roots; it does
  not mean exercised by any particular program. Code that is runnable may still be dead for every real input.
- **One platform.** Linux x86_64 and rustc 1.97.0 only; Windows-only cfg code was not compiled.
- **Trait impls** inherit their self type's liveness (step 4); derived impls were not inventoried as items.
- **Public API choice.** "Production" uses `main.rs` plus the compile driver. Under the crate's literal public surface (every `pub` item),
  rustc reports only 2,530 dead items (`asis_def`), because all 13 top modules are `pub mod` in `src/lib.rs`; `REACHABILITY.json` keeps
  every variant's verdict, so other root choices can be re-sliced from it.
- **No authority.** This census makes no conformance, acceptance or adoption claim, opens no phase and changes no source. The proposals
  in sections 5–7 are for the owner to decide.
