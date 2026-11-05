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
