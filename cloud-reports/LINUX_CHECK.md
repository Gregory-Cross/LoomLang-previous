# Loom on Linux: build-and-test check (cloud session 3)

Status: IN PROGRESS. This file is updated after each stage; the final version replaces this one.

## Stage 1: build and check (done)

- SOURCE (run): `cargo build --locked` on Linux x86_64 succeeded: exit 0, 103 s wall, 0 errors, 175 warnings
  (Loom 172, lean_transpiler 2, master_graph_types 1).
- Toolchain: rustc 1.97.0 (2d8144b78 2026-07-07), cargo 1.97.0, host x86_64-unknown-linux-gnu. This is NOT the owner's
  pinned GNU Rust 1.96.1 Windows toolchain; results are indicative.
- Source: branch `mainline/w1-fnd` at `ff1089143f3911c6c7572c4713630d53f6a5fee1`.

Warnings by lint (build): dead_code 145, unused_mut 8, unused_imports 8, unused_variables 7, private_interfaces 4,
unused_parens 1, non_snake_case 1, dropping_copy_types 1.

Two of these look Linux-only (INFERENCE: the item is used only by Windows-gated code):
- `tools/lean_transpiler/src/pa/store.rs:30` constant `SLOT` is never used; its only user is
  `tools/lean_transpiler/src/pa/store/windows.rs:336`, compiled only under `cfg(windows)`.
- `src/codegen/mod.rs:63` `let mut candidates` does not need `mut`; the only mutation is the
  `#[cfg(target_os = "windows")]` block at `src/codegen/mod.rs:66-74`.

- SOURCE (run): `cargo check --lib --tests --locked` succeeded: exit 0, 98 s wall, 0 errors. Cargo's own summaries:
  Loom (lib) 172 warnings; Loom (lib test) 68 warnings, of which cargo marks 39 as duplicates of the lib's;
  lean_transpiler 2; master_graph_types 1. Diagnostics printed: 204, by lint: dead_code 153, unused_mut 14,
  unused_variables 13, unused_imports 10, private_interfaces 10, dropping_copy_types 2, unused_parens 1, non_snake_case 1.
  The test unit repeats the Linux-only `src/codegen/mod.rs:63` unused_mut warning; no other check warning sits in
  Windows-gated code.

## Stage 4: Windows-only assumptions (done; stage 2-3 test results follow in the final version)


Search scope: `src/`, `tests/`, and the two path dependencies compiled into the library (`tools/lean_transpiler`,
`tools/master_graph_types`). Searches find candidates; each row below was read at the cited lines.

### A. Code gated on Windows, with a Linux fallback (compiles on Linux; behaviour differs)

| # | Where (SOURCE) | What it assumes | Effect on Linux | Label |
|---|---|---|---|---|
| A1 | `src/codegen/mod.rs:66-74` | MinGW/MSYS2 `gcc.exe` at `C:\msys64\...` and `/c/msys64/...` as linker candidates | not compiled; Linux tries `gcc`, `clang`, `cc` from `PATH` | SOURCE |
| A2 | `src/codegen/mod.rs:83-95` | MSVC `link.exe` detection | not compiled on Linux | SOURCE |
| A3 | `src/codegen/mod.rs:121-143` | runtime library is `loom_runtime.lib` or `target/x86_64-pc-windows-gnu/*/libloom_runtime.a` | Linux looks only in `target/{release,debug}/libloom_runtime.a` | SOURCE |
| A4 | `src/codegen/mod.rs:236-261` | stack size by `-Wl,--stack,N` (sets the main-thread reserve on Windows) and 11 Windows system libraries | Linux passes `-Wl,-z,stack-size=N`; INFERENCE: that does not enlarge the main thread's stack on Linux (the `ulimit -s` limit governs it), so the "deep recursion" intent is not met | SOURCE + INFERENCE |
| A5 | `src/compiler/backend_regression/lir_golden.rs:53-91` | golden-file replacement by `MoveFileExW(REPLACE_EXISTING \| WRITE_THROUGH)` | Linux uses `fs::rename`, atomic but without write-through; only used when goldens are being updated | SOURCE |
| A6 | `src/compiler/private_p0_s1/ll_pdp1_attribution_diagnostic_tests.rs:222-257` | process CPU time from `GetProcessTimes` | returns `None` off Windows, so `execution_cpu_100ns` is recorded as null on Linux (no failure) | SOURCE |
| A7 | `src/pcg/phases/binding/cp008_stage2_tests.rs:182-210`, `src/pcg/phases/tco_detector/cp008_stack_tests.rs:49-83`, `src/compiler/hir_transform/cp008_stack_tests.rs:109-143`, `src/compiler/categorical_elaboration/cp008_stage2_tests.rs:402-430` | child processes call `SetErrorMode` and are spawned with `CREATE_NO_WINDOW` (0x08000000) to suppress Windows crash dialogs and console windows | not compiled on Linux; nothing equivalent is needed | SOURCE |
| A8 | `tools/lean_transpiler/src/pa/store.rs:17-23` (+ `store/windows.rs`, `store/unsupported.rs`) | the PA package store's disk transport exists only for Windows | every store operation returns `UnsupportedPlatform` on Linux; its tests `tools/lean_transpiler/tests/pa_store.rs:2` and `pa_cold_reopen.rs:2` are `#![cfg(windows)]` and compile to zero tests. Loom's `src/` does not call the store | SOURCE |

### B. Host-dependent values

| # | Where (SOURCE) | What | Effect on Linux | Label |
|---|---|---|---|---|
| B1 | `src/compiler/target_layout.rs:261-281` | `SelectedTarget::bootstrap_host()` takes `target_lexicon::Triple::host()` and its default calling convention | on this machine the bootstrap target is `x86_64-unknown-linux-gnu` with SystemV, not `x86_64-pc-windows-gnu` with WindowsFastcall; the target fingerprint and native identity are computed from these | SOURCE |

### C. Drive letters and backslashes

- `src/compiler/linker.rs:1395-1396` uses `C:/physical/a.loom` and `b.loom` only as map keys (never opened): portable.
- `src/pcg/source_identity.rs:2861,2870` feeds `C:\physical` to check that coordinates reject `\` and `:`
  (`src/pcg/source_identity.rs:827-843`): portable by design.
- Only other backslash-path literals: the MinGW candidates in A1.
- `src/compiler/effect_resolution/effect_endpoint/propagation/applicability.rs:2435` and the gq receiver
  tests normalise or reject `\` before comparing paths: portable.

### D. Line endings

- No `.gitattributes`. `git ls-files --eol` reports 1935 LF files, 28 CRLF and 1 mixed; the CRLF ones include
  8 `.rs` files and 7 JSON fixtures under `src/`.
- 8 sites normalise CRLF before comparing (`replace("\r\n", "\n")`); raw-byte pins exist
  (`src/release_source_architecture_tests.rs:43` compares `lib.rs` text exactly; 12 test files compare SHA-256
  of included files with fixed digests).
- INFERENCE: a Linux checkout gives the index bytes exactly. A Windows checkout gives the same bytes only when
  `core.autocrlf` is false; the CRLF files committed into the index suggest the owner's checkouts do not
  convert, so the pins should agree across platforms.

### E. File-name case

- 431 string literals in `src/` and `tests/` that name repository files were resolved against the tree: none
  resolves only case-insensitively (SOURCE: scripted check).
- `src/compiler/module_resolver.rs:70-90` maps import segments to file names exactly; on Windows a case
  mismatch would still resolve, on Linux it would not. The import tests write their own fixture files with
  matching case.

### F. Environment and processes

- No `std::os::unix` code anywhere; no `cfg(unix)` alternative paths.
- Child-process tests re-run the test binary (`std::env::current_exe()`) with `--exact`; portable.
- No assertions on child exit codes (codes are only printed: `src/codegen/native_jit/codex_i_cp001_f01_tests.rs:58`,
  `codex_i_cp001_tests.rs:988`).
- `src/compiler/private_p0_s1/ll_pdp1_attribution_diagnostic_tests/reuse_e1_tests.rs:386-395` (request-driven,
  not part of the default selection) says "TEMP/TMP must be in this new work folder"; on Linux
  `std::env::temp_dir()` follows `TMPDIR`.
- This run was as root (uid 0); no test in `src/` depends on file permissions.
