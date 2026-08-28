# EffectAudit EA-3E-C Conformance Audit

Status: explicit-bound use applicability and provisional EA-3E publication
complete; stopped before EA-4

Starting authority: `ce1026003fc5bf7548e7050ac23d54430954106c`

Starting tag: `loom-v0.3.2-ea3e-b`

Contract authority: `21ff863b42c771e665efd73ff20d7c430b939518`
(`loom-v0.3.2-ea3e-contract-c2`)

Implementation commit:

- `b7f1e69` — Publish provisional EA-3E ready authority
- `ce9b1c8` — Close EA-3E-C freeze verification gates

## Result

EA-3E-C consumes the exact retained `Ea3dReadyOperationalProgram`, constructs
the frozen A and B authorities, reconstructs all sealed explicit-bound
declarations and all actual occurrence-sensitive bound-bearing executable
relations, derives endpoint-aware decisions, rebuilds current-artifact pending
obligations, independently reconstructs every C table, and publishes the sole
crate-private `Ea3eReadyOperationalProgram` atomically.

Production remains conservative:

```text
accepted endpoint witnesses = 0
generated support edges = 0
selected positive proofs = 0
pruned observations = 0
proven-inapplicable explicit uses = 0
```

EA-3E-C performs no obligation discharge, creates no final completed-summary
identity, publishes no `EffectAuditedMonoCatProgram`, and has no downstream
consumer. EA-4 remains the next authority boundary.

## Declaration authority

`ExplicitBoundDeclarationSet` is reconstructed only from the retained
`SealedTopologyBoundOperationalContracts` (`applicability.rs:596-712`). Each
record binds the complete EA-3D source identity and complete sealed-bounds
authority to the topology-relative protocol ordinal, canonical protocol,
contract bytes, claim-origin bytes, and both schema identities. Records are
canonically sorted by complete bytes; compact fingerprints are rechecked
against those bytes.

Independent validation reconstructs the full set again. Missing, extra,
duplicate, conflicting, foreign-authority, altered-contract, altered-origin,
and equal-fingerprint/unequal-byte cases fail closed. An unused declaration is
retained and reported but creates no use, decision, or obligation.

Test 030 proves the frozen local-identity rule: two distinct local protocol
declarations with equal canonical protocol content produce two distinct
declaration records. They are not deduplicated or cross-substituted.

Test 031 closes the executable-use half of that rule. Two distinct local
protocols with equal canonical content each resolve only to their own
declaration; their use bytes differ; both cross-pairings fail; removing one
local mapping does not fall through to the equal-canonical declaration; and
the asymmetric one-use fixture leaves the second declaration unused.

## Actual executable uses

`ExplicitBoundUseSet` is reconstructed from B invocation relations and retained
current control manifests (`applicability.rs:713-921`), never from the old
EA-3D pending list. The implemented use kinds are:

```text
ClosedInvocationCandidate
ClosedTraversalCandidate
OpenInvocation
OpenTraversal
```

MaximalUnknown has no declaration, use, decision, or explicit-bound
obligation. A declaration alone creates no use.

Use canonical bytes bind the complete source authority, use-kind tag, stable B
occurrence coordinate, declaration bytes, topology-relative protocol identity,
canonical invocation identity, candidate identity/arm when present, callback
path, and exact control-equation coordinate when present. Local IDs remain
private lookup anchors.

During focused testing, ordinary recursive fixtures exposed that B retains a
detached canonical invocation root in addition to its structurally reachable
occurrence. C now treats the detached root as coverage authority only when no
structural occurrence exists. Genuinely control-owned detached traversal
candidates remain executable uses (`applicability.rs:883-920`). Tests 023 and
024 prove one exact ordinary open use and one exact ordinary closed candidate
use; this prevents double publication of semantically identical obligations.

## Applicability and decisions

Every use receives exactly one decision (`applicability.rs:1046-1292`):

- an exact selected `ProvenUnreachable` proof at the use coordinate creates one
  proof-backed `ProvenInapplicable` record and no pending obligation;
- `MayExecute` and `Unknown` remain applicable;
- open uses create fresh `OpenProtocolProvenance`;
- exact acyclic candidate summaries are compared again under
  `OperationalBoundProfileV1` and either match immediately or reject the whole
  transaction;
- recursive/equation-dependent and conservative candidate summaries create
  fresh `KnownCandidateConformance` authority with current summary and exact
  callable/control requirements.

Fixture-positive proof construction remains `#[cfg(test)]` and returns the
private `FixtureApplicabilityResult`, never production readiness. The base
EA-3D history is retained unchanged beside the C overlay.

## Fresh pending semantic-core bijection

C does not translate or reuse old numeric obligation IDs. Each applicable use
builds a fresh record carrying a C-owned `ExplicitBoundUseId`. Production then
projects both the retained EA-3D collection and the fresh C collection into
complete `PendingObligationSemanticCore` bytes and requires canonical sorted
bijection equality (`applicability.rs:1293-1358`).

The semantic core covers kind, occurrence, callback/traversal context,
candidate definition and canonical identity, current refined summary,
callable equation entries, control equations, protocol, bound, and claim
origin. The C-owned relational use ID is validated independently and is not
mistaken for old identity authority.

## Atomic publication and independent readiness

The sole production entry is `resolve_ea3e` (`applicability.rs:421-480`). It
accepts only an owned `Ea3dReadyOperationalProgram`; callers cannot supply A/B
transactions, profiles, witnesses, declarations, uses, decisions, proofs, or
pending records.

The final type (`applicability.rs:170-179`) retains exactly once:

```text
complete B propagation transaction and retained EA-3D source
declaration set
use set
decision set
fresh applicable pending obligations
proof-backed inapplicable uses
complete matches
unused declarations
readiness witness
```

There is no `Clone`, `Default`, serialization, raw-parts constructor, or
detached overlay constructor. Before publication, C reconstructs the complete
authority and readiness a second time and compares full structures and bytes.
Test 011 scans the compiler source and proves that no downstream module names
the provisional type.

## Resource and lifecycle authority

Seventeen independent C limits cover declarations and bytes, lookup and use
enumeration, declaration/use relations, applicability/proof work, immediate
comparison, candidate/open obligations, pending bytes, inapplicable and unused
records, readiness work, and aggregate work (`applicability.rs:196-349`).

Test 025 measures every limit on a fixture that exercises it, succeeds at the
exact measured charge, and fails one below. Every charge uses checked
arithmetic and occurs before the corresponding publication.

Fifteen injectable transaction stages cover retained-B validation through
final sealing. Test 009 visits all stages exercised by its open fixture; tests
019 and 020 exercise candidate and immediate-comparison boundaries. Tests 021
and 022 prove successful publication/destruction and late-failure cleanup on a
512 KiB thread stack.

## Focused crucible traceability

The 107 contractual assertions are grouped into individually named or
table-driven executable tests without claiming 107 separate Rust functions:

| Contract assertions | Executable evidence |
| --- | --- |
| 1-12 declaration inventory | C tests 005, 014-016, 027, 030, 031; complete independent reconstruction |
| 13-32 use inventory | C tests 002-004, 010, 014, 017, 023, 024, 026, 028, 031; A/B occurrence tests remain green |
| 33-45 applicability | C tests 006, 007, 026; frozen A/B fact/proof crucibles remain green |
| 46-57 decisions | C tests 003, 004, 012, 013, 019, 020, 024, 026 |
| 58-70 pending reconstruction | C tests 002, 003, 018, 023, 026, 029; semantic-core bijection gate |
| 71-82 production identity | C tests 004, 006, 014, 018, 026; B test 069 |
| 83-90 fixture-positive isolation | C tests 007 and 013; frozen A proof-boundary tests |
| 91-101 publication/firewalls | C tests 001, 004, 006, 011, 018, 026; source guards |
| 102-105 budgets/transaction/lifecycle | C tests 008, 009, 019-022, 025 |
| 106-107 predecessor regression | 89 A tests, 70 B tests, and complete predecessor suites |

The focused C module contains 31 tests. Test 026 finalizes the same eleven
production carriers frozen by B test 069 and requires zero witnesses, support,
proofs, pruning, and inapplicable uses for every carrier.

## Validation record

| Check | Result |
| --- | --- |
| Focused EA-3E-C module | 31 passed |
| Complete `compiler::effect_resolution` family | 269 passed |
| `compiler::effect_preparation` | 166 passed |
| `compiler::effect_structure` | 15 passed |
| `compiler::effect_scc` | 38 passed |
| `compiler::callable_materialization` | 56 passed |
| `cargo test --all-targets -j 2` | passed: 889 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests |
| `cargo test --lib --all-features -j 2` | 1285 passed |
| `cargo check --all-features -j 2` | passed; 111 existing warnings |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| Matrix structure and key uniqueness | passed: 13 columns, 165 rows, 165 unique requirement keys |
| `TARGET-PIPE-008` evidence-path check | passed: one row; every cited path exists at implementation/evidence commit `ce9b1c8` |
| Markdown fence check | passed |
| `git diff --check` and `git show --check` | passed |

All final freeze commands used stable `x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-ea3e-c-freeze`, and
`CARGO_BUILD_JOBS=2`. The warning inventory was not changed as part of this
bounded authority checkpoint.

## Pre-freeze verification reconciliation

The frozen B audit reported 57 callable-materialization tests. Running the
exact filter and list command at detached B commit `ce10260` produced 56 tests;
the same exact current command produced the same 56 names. No
callable-materialization source, module declaration, Cargo manifest, or lock
file changed between B and the original C conformance commit. The B value was
therefore an audit typo, not a lost, renamed, moved, or feature-gated test.

The exact all-target inventories were:

```text
B ce10260: 858 library, 1 binary, 7 characterization, 24 LIR golden,
           67 native-JIT, 2 negative-ABI, 4 storage-legalization

C ce9b1c8: 889 library, 1 binary, 7 characterization, 24 LIR golden,
           67 native-JIT, 2 negative-ABI, 4 storage-legalization
```

The 31-library-test difference is exactly the final EA-3E-C focused module.
All integration-target inventories are unchanged. B and C verification used
separate Cargo target directories so a detached worktree could not supply a
stale test executable to the current checkout.

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`.

EA-1 through EA-3D and EA-3E A/B/C are implemented. EA-3E now has explicit
declaration/use/applicability authority, fresh obligation reconstruction, and
the sole provisional ready typestate. It is not complete EffectAudit authority
until EA-4 validates final claim provenance, discharges every applicable
obligation, creates completed operational-summary identities, and publishes
`EffectAuditedMonoCatProgram`.

## Explicit deferrals

Not implemented or started here:

- EA-4 obligation discharge or claim-origin proof validation;
- final completed-summary canonical identity;
- `EffectAuditedMonoCatProgram`;
- usage/linearity audit or any downstream compiler transition;
- target signing, optimization, representation, ownership, LIR, runtime, or
  backend integration;
- production endpoint producers;
- Print, Panic, or Never restoration;
- ordinary traversal lowering or general multi-component Iterate lowering.
