# LIR structural validator hardening (P7A)

## Scope and entry state

P7A starts from `b61133c042752a4f0769df91ea9c56166236dd74`,
`Consolidate the MonoCat-to-LIR driver`. The protected, pre-existing
`src/lib.rs` edit remains outside this checkpoint with SHA-256:

```text
466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C
```

This checkpoint repairs only function-local structural integrity and complete
terminator-edge validation. It does not claim SSA dominance, instruction-order
validity, call/return ownership joins, or validated-LIR construction authority.

## Repaired characterization defects

The P0 baseline recorded four accepted malformed forms:

| Defect | P7A result |
|---|---|
| Instruction present in the arena but no block | `OrphanInstruction` |
| One instruction referenced by two blocks | `InstructionOwnedByMultipleBlocks` |
| `Switch` arm/default targets a missing block | `InvalidCfgTarget` |
| `Switch` arm/default arguments disagree with the target | Structured CFG argument error |

The same-block use-before-definition characterization deliberately remains
accepted. Instruction ordering and dominance belong to P7B.

## Exact instruction ownership

For each `LirFunction`, validation reconstructs one global instruction-owner
map from block instruction lists. Every instruction arena entry must occur
exactly once:

```text
zero owners       -> OrphanInstruction
one owner         -> valid ownership shape
two block owners  -> InstructionOwnedByMultipleBlocks
twice in one block -> DuplicateInstructionInBlock
missing arena ID  -> MissingInstruction
```

The reconstruction is derived. No caller-supplied ownership index is trusted.

## Complete CFG-edge validation

Every target-bearing terminator is handled explicitly:

```text
Jump
Branch then edge
Branch else edge
every Switch arm
Switch default edge
```

Each edge validates the target block, exact argument count, existence of every
argument and target parameter, exact `LirType`, and exact representation ID.
`Return`, `Branch` conditions, `Switch` discriminants, and
`AbortInvalidSumTag` operands also use checked value lookup.

`Trap` and `Unreachable` have no graph references. The terminator match has no
wildcard, so adding a new terminator requires an explicit validation
disposition.

## Checked function-local IDs

The validator exhaustively visits all `Instruction` variants and checks every
function-local `ValueId` operand before representation-specific validation or
ownership validation can inspect it. It also verifies both directions of:

```text
block parameter <-> ValueDefinition::BlockParameter
instruction result <-> ValueDefinition::InstructionResult
Retain result <-> ValueDefinition::OwnershipAlias
```

Function values and ABI components must reference declared representations.
The public module validator performs this domain preflight for every function
before any function can inspect another function's ABI.

## Structured failures and panic isolation

`LirStructuralError` identifies structural failures without reducing them to
strings. `LirValidator::validate` adds function-name context with an anyhow
source chain, preserving downcast access to the structured error.

Focused tests wrap malformed operands and `Switch` targets in `catch_unwind`.
They require a structured rejection and prove that malformed arena IDs do not
panic the validator.

The first native regression run also exposed a diagnostic compatibility
detail: generic anyhow context displayed only the function name through
`to_string()`. P7A therefore uses a typed function-context wrapper whose
display includes the underlying diagnostic and whose `source` retains the
structured error. Existing negative-diagnostic tests and typed source-chain
inspection now both pass.

## Deferred to P7B and P7C

P7A intentionally does not implement:

```text
same-block use-before-definition rejection
cross-block SSA dominance
reachability policy
call/return semantic and ownership joins
linearity or cleanup-join strengthening
validated-LIR typestate construction
backend routing
```

P7B owns SSA ordering, dominance, call/return, and ownership-join validation.
P7C may seal validated-LIR construction authority only after those contracts
are complete.

## Validation

| Command | Result |
|---|---|
| Focused `lir::validator::tests` | Passed: 14 tests |
| `cargo test --lib -j 2` | Passed: 225 tests |
| `cargo test --test characterization -j 2` | Passed: 5 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --all-targets -j 2` | Passed: 225 library, 5 characterization, 24 golden, 64 native, 2 negative-ABI, and 3 storage-legalization tests |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: 276 library, 5 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, and 4 doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: 460 library, 5 characterization, 24 golden, 65 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo test --all-features -j 2` | Passed: 620 library, 5 characterization, 24 golden, 66 native, 2 negative-ABI, 3 storage-legalization, 4 ordinary doctests, and 5 vector compile-fail doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed (only Git's expected LF-to-CRLF working-copy notices) |

No LIR snapshot update is authorized by P7A.

## Later history: P7B.1

P7B.1 completes the function-local structural proof by requiring every block
to be entry-reachable, every same-block operand to follow its definition, and
every cross-block definition to dominate its use. Edge arguments are checked
at predecessor terminators and loop-carried values use explicit block
parameters. See `docs/audits/lir-ssa-dominance-validator-p7b1.md`.

## Later history: P7B.2A

P7B.2A extends checked call and return references beyond ID-domain safety.
Function entries, function references, static calls, indirect calls, and
returns now match authoritative ABI slots exactly by count, order, type, and
representation. Indirect calls additionally require unique callable-protocol
authority. See `docs/audits/lir-call-return-contracts-p7b2a.md`.
