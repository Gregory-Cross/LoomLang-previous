# Ownership-validated LIR sealing — P7C

## Checkpoint

- Starting commit: `8b157bac8db452b22a92db414ce448e6a39d`
- Scope: complete logical LIR proof construction and storage-legalization handoff
- Protected user edit: `src/lib.rs`, SHA-256
  `466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`

## Authority inventory

| Surface | Prior disposition | P7C disposition |
|---|---|---|
| `LirValidator::validate` | borrowed diagnostic validation | retained; delegates once to report-producing validation and discards the report |
| `OwnershipValidator::validate` | ownership-only borrowed diagnostic | retained for focused diagnostics |
| `OwnershipValidator::validate_with_report` | compiler-private report producer | retained compiler-private; constructs exactly one function report per function |
| `OwnershipValidatedLirModule::validate` | consuming wrapper over raw LIR only | sole public proof constructor; stores unchanged LIR plus exact report |
| `OwnershipValidatedLirModule::into_inner` | crate-wide raw extraction | removed |
| `legalize_storage` | consumed validated wrapper then extracted raw LIR | consumes sealed pair through private capability |
| direct validator tests | diagnostic-only borrowed validation | retained |
| malformed fixtures | phase-local raw LIR | retained; cannot mint proof on error |
| storage/native tests | explicit consuming validation | retained and forced through sealed artifact |
| `LoweredCompilation::into_lir` | pre-proof compatibility extraction | retained before validation only |

No raw storage-legalizer overload, caller-supplied report constructor, mutable
proof accessor, test-only proof constructor, serialization, or default report
construction was introduced.

## Complete validation sequence

`LirValidator::validate_with_report` first checks selected-target integrity and
then runs the existing structural/domain checks, per-function checked-ID and
CFG validation, reachability/order/dominance validation, entry/call/return ABI
validation, and closure metadata checks. It invokes ownership validation
exactly once. That ownership pass performs the existing interprocedural
ownership, edge/phi, canonical-frame, normal cleanup, failure atomicity, and
exceptional cleanup analysis and returns the complete report.

An independent final consistency check proves:

- every module function key has exactly one report;
- no nonexistent function has a report;
- every embedded report identity equals its map key;
- module and report function counts agree.

Missing, extra, count-mismatched, and identity-mismatched reports have distinct
structured errors. The check does not rerun ownership analysis.

## Sealed proof state

`OwnershipValidatedLirModule` has two private fields: the validated `LirModule`
and `OwnershipValidationReport`. Its public surface contains only consuming
`validate`, shared `module`/`selected_target` inspection, and a concise
non-exhaustive `Debug`. Compiler-private report inspection is immutable and
reserved for the next backend checkpoint.

Diagnostic `LirValidator::validate` cannot mint this state. It simply delegates
to the same complete entrypoint and discards the report. Mutation of a raw LIR
after diagnostic validation therefore grants no authority; consuming proof
construction validates the moved module again.

## Storage legalization capability

`legalize_storage` remains the public semantic-to-backend transition and takes
only `OwnershipValidatedLirModule`. A non-cloneable
`StorageLegalizationAccess` token opens the proof into an opaque
`StorageLegalizationInput` owned by the legalizer. Both module and exact report
move together. The report remains alive through logical-to-backend mapping and
final target validation; P7C does not yet interpret it as physical cleanup
authority.

## Compilation result transition

`LoweredCompilation::validate_lir(self)` moves its raw module into the proof
constructor without cloning and returns `ValidatedCompilation`. The latter
retains the exact optimizer reports and target identity from the same
compilation. Failure preserves the complete structured validator error as its
source and publishes no partial result.

## Crucibles and guards

Focused tests cover empty-module sealing, immutable shared inspection, report
count retention, pipeline target/report preservation, consuming extraction of
the sealed artifact, missing/extra/identity-mismatched report rejection, and
the storage capability boundary. Existing validator, golden, storage, ABI, and
native-JIT suites cover scalar, closure, recursion, sums/drop glue,
dictionaries, recoverable failures, fatal invalid-sum handling, and successful
storage legalization.

Source architecture guards are scoped to the relevant implementations. They
reject raw extraction, mutable accessors, public result fields, raw-LIR
legalizer overloads, and any proof constructor that bypasses
`LirValidator::validate_with_report`.

## Deferred authority

This proof state establishes complete **logical** LIR ownership and cleanup
authority. It does not establish:

- storage-legal instruction/terminator cleanup bindings;
- cleanup-pad machine schemas or operand ordering;
- backend status propagation or fatal-terminal realization;
- physical ABI legality;
- JIT/AOT executable correctness.

P8A will map this retained logical report to exact backend cleanup sites.
P2B.3 remains deferred until that backend authority exists.

### Later history: P8A.1

P8A.1 consumes this retained report during storage legalization, records exact
logical-to-backend instruction expansions and terminal origins, validates
ordered cleanup dispositions and backend-neutral status identities, and
publishes the logical report together with an immutable
`BackendCleanupValidationReport`. Native cleanup/status realization remains
deferred to P8A.2.

### Later history: P2B.3A

P2B.3A preserves this exact validated authority through the canonical result
chain. `ValidatedCompilation::legalize(self)` moves the sealed
`OwnershipValidatedLirModule` directly into storage legalization, inherits its
exact target, and returns `LegalizedCompilation`. The resulting wrapper keeps
the original optimizer reports beside `BackendLegalLirModule`; the logical
ownership report and backend cleanup report remain sealed inside that backend
artifact and cannot be independently replaced or extracted.

## Validation

The stable MSVC matrix used
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 296 tests |
| `cargo test --lib lir::validator::tests -j 2` | Passed: 47 tests at entry; covered again by the complete library suite |
| `cargo test --lib lir::ownership_validator::tests -j 2` | Passed: 37 at entry, 38 after the P7C consistency crucible |
| `cargo test --test characterization -j 2` | Passed: 7 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24/24 |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --test storage_legalization -j 2 -- --test-threads=1` | Passed: 3 tests |
| `cargo test --all-targets -j 2` | Passed: all library, binary, and integration targets |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: 347 library, 65 native-JIT, and all integrations/doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: 531 library, 65 native-JIT, and all integrations/doctests |
| `cargo test --all-features -j 2` | Passed: 692 library, 66 native-JIT, and all integrations/doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

No LIR snapshots changed. Existing unrelated compiler warnings remain outside
this checkpoint.
