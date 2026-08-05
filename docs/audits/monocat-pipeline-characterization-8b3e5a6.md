# MonoCat Pipeline Characterization at 8b3e5a6

## Scope

This audit records behavior observed at compiler base commit `8b3e5a6`
(`Migrate benchmarks to immutable target accessors`). It is a characterization
checkpoint, not a repair. Tests assert existing desirable and undesirable
behavior so the suite remains green before pipeline hardening.

No non-test production behavior was changed. The pre-existing unstaged
`src/lib.rs` edit was excluded from this checkpoint.

## Toolchain

```text
rustc 1.96.1 (31fca3adb 2026-06-26)
cargo 1.96.1 (356927216 2026-06-26)
host/target: x86_64-pc-windows-msvc
LLVM 22.1.2
CARGO_BUILD_JOBS=2
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
```

The default toolchain is `stable-x86_64-pc-windows-gnu`; P0 explicitly uses
`+stable-x86_64-pc-windows-msvc`.

## Observed behavior

| Feature or hazard | Observed result | Classification | Intended later behavior |
|---|---|---|---|
| Surviving `CatEvidenceOperation` at erased boundary | Structured rejection | Valid boundary | Preserve through sealed evidence typestate |
| Resolved compound evidence operation | Existing fixture rewrites to `CatApplyStatic` | Valid | Preserve signatures and provenance |
| Raw empty MonoCat module | Direct signing succeeds | Typestate bypass | Private validating constructor |
| Constant callable and dynamic `CatEval` | Distinct shapes survive | Valid | Total callable identities/signatures |
| `CatCurry` | Monomorphization creates closure helper | Existing behavior | Materialization validates/finalizes helper |
| `CatUncurry` | Creates helper and leaves `CatUncurry` | Incomplete | Exact adapter protocol |
| `CatFix` | Monomorphization creates closure helper | Existing behavior | Validate recursive protocol/context |
| Captured Curry | Source `BoundId` survives | Phase-identity hazard | Monomorphic capture identity/schema |
| `CatCurrentClosure` | Survives without context proof | Validation gap | Restrict to compatible helper |
| `CatIterate` | Carries physical `capture_components` | Phase leak | Semantic capture schema identity |
| Fanout of `div` then `mod` | Order preserved; no failure/effect summary | Rewrite gap | Summary authorizes rewrites |
| Complete remap with colliding numeric IDs | Children map to copied source nodes | Valid | Exhaustive remapping API |
| Missing imported child remap | Original `SurfaceId` silently retained | Semantic hazard | Structured error |
| Orphan LIR instruction | Accepted | Validator gap | Reject unowned instruction |
| Instruction in two blocks | Accepted | Validator gap | Global exact ownership |
| Invalid `Switch` target | Accepted | Validator gap | Structured target error |
| `Switch` argument mismatch | Accepted | Validator gap | Validate every edge |
| Same-block use before definition | Accepted | SSA gap | Ordering plus dominance |
| Abort/exit effects | Not executed in-process | Safety constraint | IR or isolated subprocess |

## Repair status

The historical observations above remain the behavior recorded at `8b3e5a6`.
P1A repairs **Missing imported child remap — original `SurfaceId` silently
retained** at `fb4eff0`'s successor checkpoint. Imported surface graphs now pass
through exhaustive child traversal and a read-only validation plan; a missing
mapping returns `MissingImportedNodeMapping`, and the target graph remains
unchanged. Other characterization findings remain open unless separately
marked by their own repair audits.

P1B.1 separately repairs the elaboration fallbacks found during the follow-up
pipeline inventory: unsupported `BoundNode` variants no longer become
`CatNode::Identity`, unresolved binders no longer become identity or invented
constants, malformed graph access returns typed `ElaborationError` values, and
let bodies now receive the exact extended lexical environment. This note does
not rewrite the historical P0 observations.

P1B.2 repairs the fabricated pre-monomorphic signature mechanism. `CatGraph`
no longer stores a concrete-signature side table, categorical elaboration no
longer emits `StructureId(0) -> StructureId(0)` through `dummy_sig()`, and
monomorphization no longer unwraps or copies those placeholders into helper
definitions. Concrete signatures are now absent until
`semantic_signature::derive` establishes them on `MonoCatModule`. The raw
signing typestate bypass was subsequently repaired by P2A.

P2A seals the five currently implemented MonoCat transitions. The module and
its `StructureGraph` now move together through private-field, consuming
typestates; evidence-free validation precedes semantic signature derivation;
optimization always produces an explicit target-bound result, including its
disabled pass-through path; and target signing inherits that exact target
without a second caller-supplied argument. The historical **Raw empty MonoCat
module - direct signing succeeds** observation is therefore repaired: raw
packaging establishes only the monomorphized state, and signing cannot be
called until evidence validation, signature derivation, and target-bound
optimization have succeeded. See
`docs/audits/monocat-typestate-sealing-p2a.md`.

P2A-R later reconciled the golden harness after P2A accidentally replaced its
controlled concrete late-phase fixtures with the public source pipeline. Ten
fixtures were underconstrained at that boundary and twelve experienced
deterministic `StructureId` allocation-order drift. Restoring the layered
fixture while retaining every sealed P2A transition returned the suite to its
P0.5 baseline of 24/24 without changing snapshots or production lowering. The
historical P0 matrix below remains a record of behavior at `8b3e5a6`.

P7A repairs the four function-structure and CFG-edge gaps recorded above.
Instructions now have exactly one owning block; orphaned, duplicated, and
multiply owned instructions are structured rejections. `Switch` validates
every arm and its default edge, including targets and exact argument lists.
Malformed function-local IDs return `LirStructuralError` through the public
validator's source chain instead of panicking. Same-block use before definition
remains the preserved P7B characterization boundary. See
`docs/audits/lir-structural-validator-p7a.md`.

P7B.1 repairs the historical **Same-block use before definition - Accepted**
observation without rewriting the P0 table. The public validator now rejects
same-block ordering violations with `UseBeforeDefinition`, rejects dead blocks,
and requires every cross-block definition to dominate its exact use site.
Diamonds and loops cross values through block parameters instead of direct
non-dominating references. See
`docs/audits/lir-ssa-dominance-validator-p7b1.md`.

P7B.2A adds a public malformed-return characterization without rewriting the
historical P0 table. `LirValidator::validate` now rejects an ABI/result-count
disagreement without panic and preserves `LirCallContractError` through the
error source chain. Exact entry, static-call, indirect-call, function-reference,
and return shape is documented in
`docs/audits/lir-call-return-contracts-p7b2a.md`.

P7C seals the repaired logical validation boundary without rewriting the
historical P0 observations. `LirValidator::validate` remains diagnostic-only;
the consuming `OwnershipValidatedLirModule::validate` transition is the sole
public constructor of a proof state containing both the unchanged `LirModule`
and its exact complete ownership report. Backend cleanup binding and physical
legality remain explicitly deferred to P8A.

## Fixtures

Integration fixtures live in `tests/characterization.rs`. Private behavior is
covered by test modules in `src/compiler/linker.rs` and
`src/lir/validator.rs`. Existing direct-static evidence coverage is provided by
`compound_evidence_operation_erases_to_direct_static_application`.

## Validation matrix

```powershell
cargo +stable-x86_64-pc-windows-msvc test --lib
cargo +stable-x86_64-pc-windows-msvc test --all-targets
cargo +stable-x86_64-pc-windows-msvc test --features categorical-egraph-pilot
cargo +stable-x86_64-pc-windows-msvc test --features heap-vector-pilot
cargo +stable-x86_64-pc-windows-msvc test --all-features
cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
git diff --check
```

Focused and full-library execution passed 12 new characterization tests before the
full matrix.

### Matrix results

| Command | Result |
|---|---|
| `cargo test --lib` | Passed: 183 tests |
| `cargo test --all-targets` | Library and characterization tests passed; pre-existing `lir_golden` mismatch: 1 passed, 22 failed |
| `cargo test --features categorical-egraph-pilot` | 232 unit and 5 characterization tests passed; same 22 stale `lir_golden` snapshots failed |
| `cargo test --features heap-vector-pilot` | 416 unit and 5 characterization tests passed; same 22 stale `lir_golden` snapshots failed |
| `cargo test --all-features` | 576 unit and 5 characterization tests passed; same 22 stale `lir_golden` snapshots failed |

**P0.5 correction:** subsequent deterministic double-printing, interpreter
validation, and line-ending-normalized comparison proved that these 22 P0
failures were CRLF/LF comparator failures, not LIR semantic drift. The table
above is preserved as the observation reported at P0, but its original
classification is superseded by P0.5.

At P0 these failures were incorrectly classified as byte-for-byte LIR
golden-output drift introduced before P0. P0 did not update those snapshots or
alter production lowering. P0.5 later established the corrected green 24-test
baseline.

## Pre-existing warnings and state

The baseline emits existing warnings for unused imports/variables, duplicated
`no_mangle` attributes, unnecessary `unsafe`, dead target accessors, and the
non-snake-case crate name. P0 does not alter unrelated modules to suppress them.

The only pre-existing edit is the first-line comment correction in
`src/lib.rs`. Entry hash:

```text
SHA-256 466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

It must remain byte-for-byte unchanged and unstaged at completion.
