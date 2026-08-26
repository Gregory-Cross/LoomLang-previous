# EffectAudit EA-3P-C Conformance Audit

Status: implementation and validation complete; stopped before EA-3D

Starting authority: `e65461e802aa22cd133719c1cb5eedf8f8bb9f05`

Starting tag: `loom-v0.3.2-ea3p-b`

Implementation commits:

- `0a0dbfb` — integrate prepared control-free EA-3C resolution
- `7f57ce8` — publish the sealed EA-3 resolution outcome and current review input

Normative contract:
`docs/compiler/EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md`

## Result

EA-3P now has one consuming crate-private production transition:

```text
EffectAuditPreparationSession::resolve(self)
    -> one EA-3P-B preparation/finalization transition
    -> Ea3ResolutionOutcome::Complete(Ea3cReadyOperationalProgram)
       or
       Ea3ResolutionOutcome::RequiresControlResolution(
           Ea3dPreparedOperationalProgram
       )
```

The outcome remains provisional EffectAudit authority. No public external API
or downstream compiler phase accepts it, and it is not an
`EffectAuditedMonoCatProgram`.

## Single-finalization and route authority

`resolve` invokes `prepare_control_route` exactly once. That existing EA-3P-B
transition remains the sole snapshot-finalization owner. The sealed snapshot
records one finalization, and the Route-A test-only counter proves exactly one
top-level prepared EA-3C invocation for each control-free input. Closed/open
traversal, `Iterate`, and mixed control-bearing fixtures perform zero EA-3C
invocations and retain their unresolved prepared authority unchanged.

`ControlFree` carries a private `ControlFreedomWitness` built only after the
complete inventory comparisons succeed. Validation independently proves zero
EA-2 traversal/`Iterate` occurrences, zero reachable W1 traversal/iteration
authority, zero EA-3B traversal internal/external/open records, an empty sealed
inventory, and exact topology bytes plus fingerprint. A contradiction fails
closed; it never reroutes.

## Prepared EA-3C authority

The sole production ready constructor consumes `Ea3pControlFreePrepared`.
It accepts no detached program, topology, EA-2, EA-3B, route, snapshot, raw
`ProtocolOperationalBounds`, or prior resolved artifact. It resolves from the
retained EA-2 expression authority and EA-3B V2 SCC authority and keeps the
entire prepared value inside `Ea3cReadyOperationalProgram` beside the newly
derived arena, summaries, equations, dependency manifests, may-failure
indexes, and pending obligations.

The controlled outcomes are:

| Fixture | Definitions / summaries | Equation sets | Pending known / open |
| --- | ---: | ---: | ---: |
| empty program | 0 / 0 | 0 | 0 / 0 |
| direct static call | 2 / 2 | 0 | 0 / 0 |
| direct self-recursion | 1 / 1 | 1 | 0 / 0 |
| explicit open protocol | 1 / 1 | 0 | 0 / 1 |
| recursive closed candidate | current fixture definitions / exact summaries | current SCC equations | 1 / 0 |

## Contract lookup and conformance

Prepared resolution reads only the retained
`SealedTopologyBoundOperationalContracts`. Complete summaries are compared
immediately under `OperationalBoundProfileV1`; recursive or
equation-dependent summaries create fresh `KnownCandidateConformance`
obligations. Open invocations with explicit records create fresh
occurrence-bound `OpenProtocolProvenance` obligations. Missing records remain
maximal unknown with no synthetic record or obligation.

Ready validation reconstructs and compares the exact current W1 invocation and
candidate arm, canonical candidate definition, current summary, required
equation/member entries, protocol, bound record, claim origin, and resolved
occurrence. Focused corruption tests reject a foreign claim origin and a
duplicate relational obligation. Existing EA-3C-R1 dependency and coordinate
tamper tests remain green.

The legacy raw resolver now returns the distinct
`LegacyEa3cFixtureProgram`. Only `resolve_ea3c_from_prepared` can construct the
production `Ea3cReadyOperationalProgram`.

## Transaction, resource, and lifecycle evidence

Prepared resolution preserves every existing recursive resolution limit and
adds checked limits for pending-obligation count, independent relational
validation work, and aggregate work. Each new limit succeeds at its exact
measured charge and rejects one less. Failures return no outcome or ready
artifact.

The complete Route-A lifecycle runs at the declared EA-2 depth ceiling on a
512 KiB stack through session construction, snapshot finalization, EA-2 and
EA-3B construction, EA-3C resolution, summary/equation/index construction,
ready validation, outcome publication, and ordinary destruction. An injected
late failure after resolved authority construction also cleans up normally on
the same bounded stack.

## EA-3P-B source verification

The required bounded verification found no P-B repair:

- duplicate control relations cannot publish a successful inventory;
- an `Iterate` step must have the exact owning occurrence as a strict prefix,
  leaving a nonempty relative suffix;
- the Route-B type has private fields, is created only after complete relation
  validation, and rejects an empty sealed inventory; and
- route-bearing EA-2 authority is produced only through the depth/work-bounded
  structural construction path.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-release-repair-msvc
CARGO_BUILD_JOBS = 2
```

| Exact command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_preparation:: -j 2` | 43 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 65 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_structure:: -j 2` | 15 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 38 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_audit:: -j 2` | 10 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 56 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 562 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 958 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 562 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check e65461e..HEAD` | passed |
| `git diff --check` | passed |
| `git show --check --oneline HEAD` | passed |

The repository's established warning baseline remains visible. No warning was
promoted to an error and the all-feature compiler check passed.

## Conformance disposition and deferrals

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`. EA-3P-A, B, and C
are complete and the honest dual-route preparation outcome exists, but EA-3D
control resolution, EA-3E completeness/endpoint refinement, EA-4 obligation
discharge, and sealed `EffectAuditedMonoCatProgram` publication remain
unfinished.

No traversal or `Iterate` operational behavior, `Ea3dReadyOperationalProgram`,
EA-3E, EA-4, UsageLinearityAudit, target signing, optimization,
representation, ownership, LIR, runtime, or backend work was started.
