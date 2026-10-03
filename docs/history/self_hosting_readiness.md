# Self-hosting readiness audit

This audit runs beside the semantic compiler roadmap. It records measured
bootstrap constraints without reviving the discarded universal-word runtime or
the former Phase 17 implementation plan.

## Bootstrap stages

1. **Stage 0 — Rust host:** the Rust Loom compiler owns the full pipeline.
2. **Stage 1 — hybrid frontend:** a Loom lexer, parser, or AST component runs
   inside the Rust-hosted middle end and backend.
3. **Stage 2 — hybrid semantic compiler:** Loom owns frontend and semantic
   passes; Rust still owns the native backend and runtime.
4. **Stage 3 — semantic self-host:** the Loom implementation builds the
   semantically important compiler pipeline.
5. **Stage 4 — fixed point:** repeated compiler builds are deterministic and
   artifact-compatible.

Stages 1 and 2 are deliberately called hybrid bootstrap stages, not completed
self-hosting.

## Baseline inventory (2026-07-17)

Run `tools/self_hosting_inventory.ps1` from the repository root to refresh the
source-size inventory.

- 152 Rust/Loom source and test files.
- 46,514 total Rust/Loom lines.
- Largest implementation module: `src/compiler/ssa_lowerer.rs` (5,222 lines).
- Largest native backend module: `src/codegen/native_jit/emitter.rs` (2,623
  lines).
- Largest integration suite: `tests/native_jit.rs` (4,248 lines before the
  Phase 8E additions).

These numbers replace the obsolete 110,000-line estimate from the recovered
bootstrap discussion. They are a scale baseline, not an optimization target.

## Current native/AOT boundary

The active backend is Cranelift JIT. It has declaration-first symbol
registration, a typed runtime ABI, ownership-validated backend LIR, and safe
host invocation wrappers.

`src/codegen/mod.rs` contains linker-driver and runtime-library plumbing, but
the `cranelift-object` dependency and former object backend are disabled. The
repository therefore does **not** currently have an end-to-end supported path
from backend-legal LIR to `.o`/`.obj` and a standalone Windows executable.
Object emission, runtime-symbol resolution, ABI-record validation, and an
executable smoke test remain explicit gates before a Loom-built compiler can
run outside the JIT host.

## Required scale measurements

The next audit slice should record, per compiler phase:

- wall time and peak memory;
- graph nodes and maximum traversal depth;
- definition, representation, function, and block counts;
- maximum closure schema, cleanup plan, and recursion-group size;
- generated native code size.

Generated stress inputs should cover deep syntax, products and sums, long
composition chains, large definition sets, mutual-recursion groups, large CFGs,
and large capture environments. Optimizations should respond to these measured
failures rather than historical estimates.

## Bootstrap collections

The initial compiler collection requirement is specialized, not a universal
`HashMap<K, V>` over erased words:

- session-owned string interning producing dense 32-bit `SymbolId`s;
- `SymbolMap<V>` for interned names;
- `EntityMap<K, V>` and `EntitySet<K>` for dense compiler IDs;
- a small-map representation for tiny lexical scopes.

The interner is compilation-session-owned so builds remain deterministic,
parallelizable, and reclaimable. Generic maps should wait for static hash and
equality evidence plus dictionary specialization.

## Observability contract

Future native execution tracing should use fixed, typed records keyed by
artifact IDs. It must not dereference arbitrary C strings or use allocation,
`RefCell`, or formatted output from fatal signal handlers. The existing
normalized interpreter/JIT ownership trace is the seed of this facility.

## Decision gate after Phase 8E

- If recursion and generated scale tests are healthy, continue into static
  evidence and dictionary erasure.
- If measured compiler-sized inputs expose memory or observability blockers,
  schedule the smallest measured infrastructure milestone first.
- Schedule object emission before an actual external bootstrap attempt, not as
  a prerequisite for semantic evidence work.

