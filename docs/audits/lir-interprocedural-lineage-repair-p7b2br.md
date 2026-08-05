# Interprocedural borrow-lineage repair (P7B.2B-R)

## Scope and entry state

This bounded repair starts from
`b084bf60ac4e845fab267094f54108c66d25bf8a`, `Enforce LIR call and return
ownership conventions`. The pre-existing `src/lib.rs` edit remains excluded;
its SHA-256 is
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

P7B.2B-R completes actual static authority propagation, borrowed-return region
ancestry, Produced-result token uniqueness, helper arity, and entry-alias
diagnostics. CFG ownership convergence remains deferred to P7B.2C.

## Resolved borrow authority

Interprocedural sources resolve to exactly one private authority:

```text
ImmortalStatic
Borrowed { ultimate root, exact BorrowRegionId }
```

`Parameter(i)` and `HiddenEnvironment` select a source slot. The actual value
then determines whether authority is immortal or lexical. Static resolution
requires the complete static conjunction: compatible representation, Static
value ownership, immortal environment metadata where applicable, and an
ImmortalStatic atom for nontrivial shapes. No sentinel region or pointer
identity participates.

Call results derived from lexical authority must reuse the exact actual source
region. Results derived from a static actual remain Static even when the ABI
names `BorrowedFrom(Parameter(i))` or `BorrowedFrom(HiddenEnvironment)`.

## Return lineage

A lexical borrowed return must preserve the entry source's ultimate root and
use either its exact region or a descendant whose checked parent chain reaches
that region. Parent traversal is iterative and rejects missing regions,
cycles, root changes, unrelated siblings, and fabricated same-root regions.
Immortal entry authority requires a completely proven Static return.

## Produced-result authority

Produced call and return slots are validated as complete vectors. Every
Produced value must occur in an authoritative logical bundle whose exact field
atom agrees with the value's owned atom. The bundle-level atom remains only
the existing convenient summary and does not override per-field authority.
Two slots may share an atom only when distinct component values belong to one
such bundle; separate logical bundles and repeated transfer of one `ValueId`
fail closed.

The stricter invariant exposed one hand-authored interpreter fixture that
created valid heap atoms but omitted the corresponding one-value bundles. The
fixture now records that existing authority; execution semantics are
unchanged.

## Producer repair

SSA call-result annotation now checks the actual source value ownership and
atom origin together. Static sources produce Static results with complete
immortal environment metadata where required and no lexical region. Lexical
sources reuse the exact source region. Owned or contradictory sources fail
closed. No dictionary implementation change was required.

## Defensive totality

Entry and return counts now use structured ownership arity errors. Internal
consumption and CFG-transfer helpers prove exact positional lengths before
zipping. Duplicate consumed entry roots use
`ConsumedEntryParametersAliased`; no fabricated `InstId` is emitted.

## Crucibles

Focused tests cover:

- static actual authority through ordinary and hidden borrowed parameters;
- static/lexical call-result mismatches;
- exact and descendant borrowed returns;
- unrelated same-root regions, parent root changes, and parent cycles;
- multi-component Produced bundles and duplicate logical ownership;
- missing Produced bundle authority;
- call-consumption, edge-transfer, and return arity mismatches;
- duplicate consumed entry roots with the dedicated diagnostic.

Malformed fixtures execute under `catch_unwind` and return structured errors.
The existing exact lexical call-result and consume/borrow alias tests remain
green.

## Deferred authority

This repair does not implement per-edge ownership-state equivalence,
ownership-phi completeness, borrow-promotion joins, loop fixed points, cleanup
convergence, validated-LIR typestate construction, or backend routing. Those
remain P7B.2C and P7C.

## Validation

The stable MSVC matrix uses
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 269 tests |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: all library, binary, and integration targets |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 320; native JIT 65; all integration and doctest groups |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 504; native JIT 65; all integration and doctest groups |
| `cargo test --all-features -j 2` | Passed: library 664; native JIT 66; all integration and doctest groups |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

Pre-existing compiler warnings remain outside this repair.

## Later history: exact CFG ownership edges

P7B.2C1 subsequently replaces block-only ownership-phi inputs with exact
`CfgEdgeId` inputs and validates every derived edge action bidirectionally
against its stored plan. Parallel branch and switch edges, loop backedges, and
promoted ownership-trampoline paths therefore retain exact semantic identity.
The checkpoint does not alter this audit's interprocedural lineage result; see
`docs/audits/lir-ownership-edges-and-phis-p7b2c1.md` for the later CFG boundary.
