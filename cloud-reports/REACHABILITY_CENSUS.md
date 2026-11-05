# Loom `src/` reachability census

Cloud session 5 · 2026-11-05 · branch `cloud/reachability-census-1`, built from `mainline/w1-fnd` at
`ff1089143f3911c6c7572c4713630d53f6a5fee1`. Per-module data: `cloud-reports/REACHABILITY.json` (one row per `.rs` file in `src/`).
Tools and raw scans: `cloud-reports/census-tools/`.

**Labels.** SOURCE: read at a cited path and line, or measured by the census run (my own run, on Linux; see Method). INFERENCE: my
reasoning. PROPOSED: my suggestion, for the owner to decide. Sections 5–7 also use findings from read-only helper agents; I kept their labels and checked the decisive ones (section 8). Terminology: Loom has no types; "type" below means a Rust construct only.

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
   only through the `#[used]` statics; 96,638 lines are test code and 60,712 are reached only by tests. Gating it `#[cfg(test)]` would change no production behavior; about 64,000 of its lines meter the compiler's own memory and work rather than prepare inputs about Loom programs (section 5).
6. **Duplication is mostly structural, not copy-paste.** Function-level copies total about 10,600 redundant lines, mostly in tests. The large duplication is whole stages built twice or three times: a second private compiler route (`private_p0_s1`, 44,602 lines), N-version re-derivations inside the handoff, five near-copy empty-marker analyses in the LIR ownership validator, and LIR operands enumerated three or four times (section 6).
7. **Against the thesis:** what runs is almost all operational permissions (the effect audit) plus the graph front end; mathematical meaning is small (about 27,000 lines, 5,900 runnable); physical representation is the largest dimension (237,000 lines) and none of it runs in the product; 163,000 lines serve none of the three (section 7).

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

**3.6 What the runnable route is (SOURCE, `pipeline.rs:204-252`, `linker.rs:99-200`).** `Linker` parses, resolves, binds, elaborates and
monomorphizes; then `EffectAuditPipeline::run` validates evidence, derives semantic signatures (`semantic_signature::derive`), runs
`CallableMaterialization::run`, prepares and resolves effects (`EffectAuditPreparationSession`, EA-3D, EA-3E) and finalizes the audit
(`EffectAuditFinalization::run`). The runnable lines, grouped by stage (SOURCE, census; grouping by path is mine):

| Stage on the production route | Runnable lines |
|---|---:|
| Parse, resolve, bind (parser, PCG phases and identities, module resolver, HIR transform, source-entry transport, linker driver) | 10,835 |
| Elaborate and monomorphize (categorical elaboration, monomorphization, MonoCat phases, dictionaries, primitives, evidence) | 3,105 |
| Semantic signatures | 2,753 |
| Callable materialization (V4 callable topology) | 6,410 |
| Effect audit (preparation, resolution, control, SCCs, structure, finalization) | 29,375 |
| Pipeline and errors | 846 |
| Shared with the back end (LIR definitions, native-JIT identities, target layout, private P0-S1 gate) | 6,058 |
| **Total** | 59,382 |

Half of the code that can run is the effect audit. The last row is definitions the session and target signing share with the back end,
such as target and runtime-ABI identities and the private P0-S1 rejection gate (INFERENCE from the classes; not traced line by line).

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

**In plain words.** The usage-linearity audit would decide what a program may copy and drop. It is not written. The 168,246 lines in
`usage_linearity_handoff_v5/` prepare its inputs, and nothing on the production route calls them: every door into the subtree is a
`#[cfg(test)]` wrapper (`src/compiler/callable_materialization.rs:29-62`), and `CallableMaterialization::run` takes `#[cfg(not(test))]`
branches that never enter it (`callable_materialization.rs:497-574`). The module says so itself: "This module has no production caller"
(`usage_linearity_handoff_v5.rs:1`, SOURCE). Yet it is declared without a cfg (`callable_materialization.rs:24`), so its non-test code
(about 64,600 lines: 60,712 reached only by tests, 1,964 dead, 1,966 kept only by `#[used]` or trait-impl rules) compiles into every
production build, and four `#[used]` statics put their bytes into every binary with no reader
(`i2p_complete_reservation.rs:224-225` says "no observer, authority or runtime path reads it").

**5.1 What the inputs are, and what reaches them.** Layers as the two helper agents described them (INFERENCE from module docs, with
citations in their findings); line counts and reachability are the census's (SOURCE).

| Layer | Files | Lines | Test code | Non-test, only tests reach | Kept only by `#[used]` / by trait-impl rules | Dead |
|---|---:|---:|---:|---:|---:|---:|
| Measurement scaffolding: neutral diagnostics, authority observation, CC1 baselines, budget adapters | 25 | 12,952 | 11,526 | 620 | 91 / 47 | 0 |
| Topology self-metering: reservations, catalogues, censuses, capacity, admission, size pricing | 54 | 51,114 | 35,152 | 12,576 | 1,040 / 78 | 82 |
| I3D: V4/V5 comparison (all test code) | 26 | 14,357 | 13,805 | 0 | 0 / 0 | 0 |
| I3A-I3C: private re-run of effect-audit stages EA-1 to EA-4 over V5 | 31 | 23,842 | 12,442 | 10,483 | 0 / 117 | 0 |
| I2P-A: production-shaped V5 candidate, exact-source witness, P roots | 6 | 13,327 | 3,971 | 8,625 | 99 / 12 | 76 |
| D layer: prospective V5 callable topology (call graph, SCCs) and its tests | 8 | 26,311 | 9,196 | 15,143 | 149 / 0 | 794 |
| I2B-C: candidate protocol meets, V2 compatibility | 4 | 7,616 | 2,325 | 4,584 | 0 / 0 | 455 |
| I2B-A: candidate-origin replay, second source scanner | 9 | 8,285 | 3,616 | 3,952 | 116 / 0 | 206 |
| I2B-B: subject requirements | 2 | 2,519 | 277 | 1,911 | 0 / 0 | 229 |
| I1 shadow: usage modes, captures, recursion, initializer entries | 2 | 7,923 | 4,328 | 2,818 | 217 / 0 | 122 |
| **Total** | 167 | 168,246 | 96,638 | 60,712 | 1,712 / 254 | 1,964 |

The last-but-one column counts lines rustc keeps live without any production call: 1,712 through the four `#[used]` statics, and 254
through trait-impl rules (`Drop`, `From`, `Default`, `Deref` impls of types those statics or other impls mention, and the small helpers
those impls call). No layer has a production caller (SOURCE: the helper agents' caller traces, `callable_materialization.rs:24-62, 497-574`; INFERENCE for the 254-line residue).

- **I1 shadow** (`usage_linearity_handoff_v5.rs`, `initializer_entry.rs`): for each callable, each parameter's usage mode
  (Trivial, Consumed or Borrowed, `usage_linearity_handoff_v5.rs:2011-2015`), the result's mode (Produced or BorrowedFrom), capture
  lifetimes, recursion, and the initializer entries usage counting starts from. These are the audit's core per-callable facts.
- **I2B-A** (`i2b_candidate_origin.rs`, `c4_source_scan.rs`): which callable values, from which construction, can reach each call site.
- **I2B-B** (`i2b_subject_requirement.rs`): what each call subject requires of its candidates.
- **I2B-C** (`i2b_candidate_protocol_meet.rs`): whether each candidate's protocol meets each use site.
- **D layer and I2P-A** (`i2b_prospective_topology.rs`, `i2p_private_candidate.rs` and kin): a "V5" callable topology (call graph,
  recursion groups, path components) built beside the production "V4" one, with readiness records and canonical bytes.
- **I3A to I3C**: a private re-run of effect-audit stages EA-1 to EA-4 over V5 sources; **I3D**: tests comparing V4 and V5.
- **Self-metering and measurement** (two rows, about 64,000 lines): reservations, catalogues, censuses, capacity diagnostics, admission
  arithmetic, size pricing, neutral diagnostics and authority observation. They measure the compiler's own memory and work, not Loom
  programs.

**5.2 The audit's specification (NOT RUN).** A helper agent assigned to read the audit's specification and propose alternative
designs was stopped before it finished, when the session ran short of credits. What the audit must decide according to the installed
specification is therefore not summarized here; see the continuation report. Earlier session 1 placed the four-class usage lattice in
the target spec (`TARGET_SPEC_v0.5.0-review.2.md:977-986, 1886`, as cited by `origin/cloud/redesign-review-1:cloud-reports/CODE_MAP.md`;
not re-read here).

**Downstream of the audit, too (INFERENCE, helper agent).** The LIR ownership-validator observation chain (`src/lir/ownership_validator/`,
about 26,700 lines) and its managed-sum P2 tests (about 22,900 lines, filed under `representation_classifier/managed_sum_p2_tests/`)
reconstruct per-lane facts after lowering from LIR control-flow shapes: which variant is live, which lanes are empty, who owns a carrier,
where reference counts are acquired. If the usage-linearity audit published, per value at MonoCat level, whether it is consumed, borrowed,
copied or dropped, and lowering carried those facts as LIR declarations, much of that chain could become one check (PROPOSED).

**5.3 What could be simplified or dropped if the audit were designed differently (PROPOSED).** Ordered by size of the saving.

1. **Gate the subtree `#[cfg(test)]`, or move it out, until an audit consumes it.** This removes about 64,600 non-test lines and the four
   `#[used]` statics from production builds without changing behavior, since nothing in production calls them. Remove
   `#![allow(dead_code)]` at `usage_linearity_handoff_v5.rs:2` and `i2p_private_candidate.rs:5` so rustc reports what is unused.
2. **Drop the self-metering stack (about 64,000 lines, 46,700 of them test code).** It exists to prove, before allocating, that each build
   fits fixed caps. Ordinary fallible allocation under one budget would make the reservations, catalogues, censuses, admission
   arithmetic and capacity diagnostics unnecessary. Its caps look like placeholders: powers of two such as `MAX_D_*` from 2^20 to 2^27
   (`i2b_prospective_topology.rs:57-63`), `I2paLimitsV1` defaults from 2^20 to 2^34 that a test helper shows were scaled by 32 as a policy
   step (`i2p_private_candidate.rs:276-314`), and an owners limit of 16,384 in `i3a_meter.rs:147-176` against 1,048,576 in
   `I2paLimitsV1` for the same count (SOURCE for the values; INFERENCE that they are placeholders).
3. **Drop the second and third implementations.** Most derivations exist as `derive_*`, `independently_reconstruct_*` and `*_native_*`
   (for example `i2b_candidate_protocol_meet.rs:4239-4510`), plus independent censuses and checks (`i2p_c4_census_check.rs`,
   `i3a_check.rs`, `i3a_legacy.rs`, `i2p_source_transport_encoding_account.rs`). One implementation with ordinary tests would do.
   The handoff-top agent also counted 78 functions that nothing calls, not even tests (INFERENCE from a name-based call graph).
4. **Do not re-derive what production already publishes.** I3A to I3C re-run effect-audit stages EA-1 to EA-4 over V5 sources; an audit
   could read the production effect audit's output instead. I2B-A re-walks candidate flow that V4 already recovers, and
   `c4_source_scan.rs` re-walks what `collect_occurrence_paths` walks (`callable_materialization.rs:1141-1451`); an audit that read the
   published V4 `CallableTopology` would need neither (INFERENCE).
5. **What a redesigned audit would still need** (INFERENCE): the I1 usage modes, captures and recursion facts; the I2B-B requirements;
   one implementation of the I2B-C meets; and, only if V5 topology replaces V4, the D layer's call-graph and recursion-group derivation.
   By the census's measure, I1, I2B-B and I2B-C hold about 11,000 lines outside test code, and the D layer's root file about 15,400 more,
   before the simplifications above.


## 6. Duplication

**6.1 Mechanical scan (SOURCE, census run; raw output `census-tools/duplication_scan.json`).** The inventory tool hashed every function
body of 40 tokens or more twice: once exactly, and once with identifiers and literals replaced by placeholders, so renamed copies match.

| Kind | Groups | Redundant copies | Redundant lines | In production code | In pilot code | In code only tests reach, or dead | In test code |
|---|---:|---:|---:|---:|---:|---:|---:|
| Identical bodies | 162 | 242 | 3,674 | 179 | 371 | 713 | 2,411 |
| Renamed copies (same token shape) | 296 | 505 | 6,954 | 931 | 490 | 1,846 | 3,687 |

"Redundant" counts every copy after the first in each group. Function-level copying is therefore modest, about 10,600 lines, and mostly in
tests. The larger duplication is structural: whole stages implemented twice or three times, which a token hash does not see. A
shared-line scan of file pairs found those (6.2).

**6.2 Structural duplication (helper agents' findings; SOURCE where they cite lines, not all re-checked by me).** Largest first.

1. **A second compiler route.** `src/compiler/private_p0_s1/` (44,602 lines) re-implements categorical elaboration
   (`private_p0_s1/categorical_elaboration.rs`, "Derived from the pinned core source algorithm with distinct graph/node IDs") beside
   `categorical_elaboration.rs`, monomorphization beside `monomorphization.rs`, and the semantic-signature solver (`SemanticType` exists at
   `semantic_signature.rs:698` and `private_p0_s1/semantic.rs:20`). Its `Linker::link_p0_s1_*` entries are all `#[cfg(test)]`
   (`linker.rs:210-392`). The file-pair scan confirms the overlap: 306 shared lines between the two elaboration files, 160 between the
   two monomorphization files, 187 between the two semantic files.
2. **Two and three implementations inside the handoff** (section 5.3 item 3): `derive_*`, `independently_reconstruct_*`, `*_native_*`,
   independent censuses, `i3a_check` with a second Tarjan SCC, the I3A-I3C re-run of EA-1 to EA-4, and I2B-A's copy of V4 candidate flow
   (`OriginFlowTree` at `i2b_candidate_origin.rs:484` vs `CandidateFlowTree` at `callable_materialization.rs:1667`, with matching
   join/merge/assign functions).
3. **Five near-copy empty-marker analyses** in `src/lir/ownership_validator/` (stationary, scalar, prelude, comparison,
   source_acquisition; about 5,600 lines), each exporting the same family of about nine items. After renaming, prelude and comparison
   differ in 146 of about 2,060 lines. The function scan matches it: `incoming_paths`, `check_append`, `fresh_operand`, `advance`,
   `verify_path`, `birth_proof`, `replay` are copied across these files. PROPOSED: one analysis parameterized by source kind.
4. **Operands of LIR instructions enumerated three or four times**: `ownership_validator.rs:7391, 7459`, `operand_uses.rs:30, 146`,
   `validator.rs:2089, 2221`, plus `backend_legal.rs:500-503`. PROPOSED: one exhaustive visitor with roles.
5. **Per-stage budgets and meters**: about 30 `*Budget`/`*Meter`/`*Limits` structs outside the handoff, several structurally identical
   (`ApplicabilityMeter` at `applicability.rs:290-303` vs `PropagationBudgetMeter` at `propagation.rs:3043-3056`), plus about 61
   `*_DOMAIN` byte constants with module-local canonical encoders; `write_len` alone is defined in 7 files, and 13 files carry their own
   FNV-style hashing (session 1).
6. **Frozen reference copies for tests**: `ssa_lowerer/cp008_stage6_tests.rs` shares 80% of its lines with `ssa_lowerer.rs`; similar
   `cp008_stage*_tests.rs` copies exist for binding, TCO detection, semantic signatures and the classifier. Test-only.
7. **Interpreter and native runtime implement LIR semantics twice** (by design), and the private S2/L1 protocols exist on both sides;
   all reached only by tests.
8. **Test families**: 19 `*_raw_parent_controls.rs` files (2,443 lines; two of them differ in 4 of 142 lines), three census-window test
   files with the same 236-line test, `SourceFile::new` in 15 `private_p0_s1` test files; `oracle.rs` compiled twice (section 4).

A dedicated duplication agent was stopped before finishing (NOT RUN); items 1-8 come from the other agents and the scans.

## 7. Map to the thesis

Primary dimension per area: the helper agents' assignments (INFERENCE, from module docs and callers), with the handoff split by layer as
in 5.1 (self-metering and measurement to "none"; D layer, I2P-A and I2B-A to the graph substrate; the rest to permissions). Lines are
the census's classes (SOURCE). Mapping file: `census-tools/thesis_map.json`; aggregation: `census-tools/thesis_agg.py`.

| Dimension | Total | runnable | static_only | used_static_only | tests_or_examples | test_code | pilot | dead | not_compiled | other |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| representation | 237,313 | 6,604 | 45,110 | 0 | 40,047 | 114,196 | 21,344 | 954 | 0 | 9,058 |
| none | 163,313 | 304 | 0 | 1,131 | 13,590 | 99,969 | 37,435 | 485 | 3,372 | 7,027 |
| permissions | 144,238 | 36,000 | 287 | 217 | 21,800 | 78,908 | 1,068 | 874 | 0 | 5,084 |
| graph_substrate | 73,372 | 10,603 | 306 | 364 | 28,884 | 28,404 | 8 | 1,532 | 0 | 3,271 |
| meaning | 26,820 | 5,871 | 74 | 0 | 1,034 | 12,144 | 6,394 | 90 | 0 | 1,213 |
| total | 645,056 | 59,382 | 45,777 | 1,712 | 105,355 | 333,621 | 66,249 | 3,935 | 3,372 | 25,653 |

Columns: `tests_or_examples` = non-test code reached only by tests or examples; `pilot` = feature-gated code; `other` = structure and
blank/comment lines.

What the table says (INFERENCE):
- **Permissions is what the product runs.** 36,000 of the 59,382 runnable lines serve operational and resource permissions, nearly all
  of it the effect audit and V4 callable materialization. The usage half of permissions (copy and drop) has no runnable code.
- **Meaning is small and partly disconnected.** 26,820 lines, 5,871 runnable (elaboration, monomorphization, semantic signatures,
  evidence). The law-justified rewriting (categorical e-graph, reassociation, fusion pilots) is reachable only through
  `#[cfg(test)]` optimizer entries even with features on (`categorical_egraph.rs:496-537`, helper agent).
- **Representation never runs in the product.** 237,313 lines, of which 6,604 runnable lines are only shared definitions; 45,110 are
  the static-only back end and the rest tests, test-only code or pilots.
- **The graph substrate** (parser, PCG, linker, source-entry transport, and the handoff's topology layers) is 73,372 lines; 10,603 run.
- **"None" is the second-largest group**: 163,313 lines of test harnesses (`backend_regression`), LoomLab research (all pilot), the
  compiler's self-metering inside the handoff, review probes and the separate checker crate.

Further observations (helper agents, SOURCE as cited): `pcg/phases/flow.rs:10-52` runs on every compile but always assigns `FullEscape`
after a full graph clone; module nesting follows checkpoint names (`effect_resolution/.../publication/comparison/full_v4/` is nine
levels deep); `src/lib.rs:6-13` exports every top module `pub mod`, which hides all of this from rustc's ordinary dead-code warnings.

## 8. Verification of this census

**What was checked (SOURCE, my own reading):**
- The stop: `lower_to_lir` returns `UsageLinearityAuditUnavailable` unconditionally (`pipeline.rs:733-742`); `LoweredCompilation` is
  built only at `pipeline.rs:776` in the `#[cfg(test)]` route; later stage values only inside the previous stage's method
  (`pipeline.rs:384, 435, 524`). Two helper agents independently reached the same conclusion from the source.
- Spot checks against known facts: `SSALowerer::lower` is test-only; `CallableMaterialization::run`, `semantic_signature::derive` and the
  `Linker` entries are runnable; `OwnershipValidatedLirModule::validate` is static-only; `RepresentationClassifier::classify` is reached
  only through `tests/negative_abi.rs`.
- The handoff: the census's first pass showed 2,405 runnable lines there; both handoff agents traced no production caller. Reconciling
  them found three method artifacts, all now corrected: four `#[used]` statics (measured by removing them in a scratch copy: 1,712
  lines), `macro_rules!` definitions (649 lines crate-wide, reclassified as structure), and trait-impl members (254 lines remain).
- A helper agent called `src/lir/managed_group_transaction/tests/composition_driver.rs` and three handoff files orphans; they are
  compiled through `include!` (section 4), so that claim is refuted.
- `--force-warn` overrode the source's `#[allow(dead_code)]`: dead items were reported inside the allowed handoff subtree.

**NOT RUN:** the adversarial verification workflow (two refuters over the stop model and a seeded sample of 33 classified functions,
listed in `census-tools/verify_samples.json`) was stopped before reporting, to save credits. No independent review of this census
exists yet.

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
