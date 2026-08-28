# EffectAudit EA-3E-A Conformance Audit

Status: private endpoint-analysis authority complete; stopped before EA-3E-B

Starting authority: `21ff863b42c771e665efd73ff20d7c430b939518`

Starting tag: `loom-v0.3.2-ea3e-contract-c2`

Implementation commits:

- `769e57f` — Add endpoint profiles, fact algebra, and support authority
- `3381942` — Add finite proof extraction and payload-complete canonical identity
- `6910543` — Add exact production-identity path
- `52ff4bd` — Canonicalize EA-3E-A source coordinates

## Result

EA-3E-A implements one private endpoint-analysis module beneath
`effect_resolution`. It publishes no compiler typestate and is not referenced
by the production pipeline or any EA-4 consumer. The private implementation
contains versioned production and fixture profiles, proof-independent
conclusion identities, exact fact transitions, a canonical finite support
hypergraph, finite simple-proof extraction, global rooted-DAG minimization,
independent proof reconstruction, conservative endpoint outcomes, and a
production zero-root transaction.

Production profile V1 has an exactly empty producer registry. Its transaction
consumes and retains one `Ea3dReadyOperationalProgram` inseparably. It accepts
no detached summaries, equation sets, bounds, controls, witnesses, support
records, or profiles.

## Exact EA-3D source binding

`EndpointSourceBinding` retains a complete current-artifact snapshot alongside
the owned EA-3D authority. The snapshot includes:

- exact pass-through or control-bearing route;
- W1-CM V4 canonical topology bytes and ordered stable definition identities;
- exact retained structural occurrence trees and accounting;
- EA-3B V2 SCC records, condensation dependencies, and resolution order;
- the resolved expression arena and definition summaries;
- definition, protocol-bound, equation-set, may-failure, and dependency indexes;
- ordered effects, recoverable failures, resources, totality, and completeness
  through the exact retained summaries;
- all existing pending checks and obligations; and
- exact current control manifests and readiness counts.

The compact source identity is only a lookup hint. Validation reconstructs the
full snapshot from the retained object, revalidates SCC/bounds/control
relations, compares complete content, and fails closed on equal-digest unequal
bytes or any semantic mismatch.

Stable endpoint-coordinate bytes contain canonical definition identities,
owner-relative resolved-expression access paths, exact region/arm identities,
and semantic control-manifest coordinates. `DefId`, `MonoCatId`,
`ResolvedOperationalExprId`, `ResolvedControlEquationId`, `OperationalSccId`,
arena insertion order, and map iteration order remain private current-artifact
indexes and are never serialized into endpoint, conclusion, support, or proof
authority. Duplicate local-to-stable resolution fails closed.

## Canonical source-coordinate tag gate

The adversarial tag review found that the initial A encoder used a compact
source identity followed by a raw current-artifact ordinal. Prefixing an arena
ordinal with an identity did not prove semantic canonicality. Commit `52ff4bd`
replaced that representation with an explicit local-index/stable-coordinate
split.

Test 088 constructs equal artifacts with reversed definition and MonoCat arena
allocation, then completely renumbers the resolved-expression arena while
preserving every reference. It requires equal source, coordinate, conclusion,
support-hypergraph, rooted proof-DAG, and proof-rank bytes while first proving
that the relevant local IDs differ. Test 089 independently renumbers current
control-equation and SCC IDs and requires unchanged source and coordinate
bytes. Tests 010, 012, 071, and 088 retain negative sensitivity to fatal
payload, control outcome, source semantic content, and stable path changes.

## Production zero-root path

The production transaction structurally takes this path:

```text
validate exact retained EA-3D authority
    -> seal exact ProductionEndpointProfileV1
    -> construct exactly empty witness registry
    -> construct Unknown reachability/continuation facts
    -> seal exactly empty support hypergraph
    -> assert zero roots and skip general proof search
    -> construct Unknown endpoint-outcome views
    -> independently reconstruct exact EA-3D content
    -> privately validate the complete transaction
```

The observed production invariants are:

```text
accepted source witnesses = 0
positive support roots = 0
positive proof nodes = 0
pruned regions = 0
inapplicable uses = 0
```

The path is tested over control-free identity, recursive callable authority,
OptionMap, VectorMap, Iterate, OpenExplicit, MaximalUnknown,
KnownCandidateConformance, and OpenProtocolProvenance. Existing pending
obligations and control manifests compare exactly with EA-3D.

## Fact, support, and proof authority

Reachability and continuation use separate monotone fact domains. Unknown is
conservative; it never prunes. Conflicting positive and negative facts fail
closed, and private `Unresolved` state cannot survive validation.

`EndpointConclusionKey` includes the fact domain, proof-independent subject,
stable current-artifact coordinate, optional control outcome, and the complete
fatal identity when applicable. A compact digest never replaces canonical
bytes.

Support records are canonical semantic rule instances, not expansion history.
Premise order is retained. Duplicate edges, incomplete aggregates, wrong
witnesses, and foreign profile/source authority are rejected.

Fixture proof extraction enumerates finite simple paths with an explicit work
stack. A conclusion key cannot repeat on one premise path. Canonicalization
maximally interns complete node content before counting nodes. Root selection
uses the frozen rank:

```text
derivation height
then whole-root unique canonical node count
then complete canonical rooted-DAG bytes
```

Independent validation reconstructs heights, premise ordering, canonical node
content, interning, rank, and the global minimum. The sharing crucible proves a
locally larger premise can win because it yields the globally smaller rooted
DAG.

## Transaction, budgets, and lifecycle

Nineteen separate A-specific resources are checked with overflow-safe
arithmetic and an aggregate work limit. Tests exercise every resource exactly
at its configured limit and one charge above it. Specific low-budget tests also
prove failure before support or proof publication.

Twelve injected boundaries cover source validation, profile sealing, witness
collection, fact initialization, support construction, the four zero-root
proof boundaries, outcome construction, exact identity reconstruction, and
private final validation. Each returns only an error; no partial transaction is
observable.

Deep proof construction/validation and ordinary destruction are iterative. A
256-edge proof, a production transaction, and a late production failure all run
and clean up on a 512 KiB thread stack.

## Architecture firewall

- `EndpointRefinementTransaction` is private.
- No `Ea3eReadyOperationalProgram`, `Ea3eAReady`, or equivalent partial
  typestate exists.
- Fixture producers, profiles, capabilities, and witness construction exist
  only under `#[cfg(test)]`.
- The module imports no LIR, interpreter, runtime, native, target, layout, ABI,
  representation, ownership, or pipeline authority.
- No production caller can inject a profile, witness, support graph, detached
  EA-3D table, or endpoint fact.
- No source-wide endpoint propagation, use reconstruction, applicability
  publication, or EA-4 consumption is added.

## Focused coverage

The 89 focused tests map to the frozen crucible groups:

| Tests | Coverage |
| --- | --- |
| 001-009 | production/fixture profile and witness firewall |
| 010-025 | payload-complete keys, fact algebra, transfer, and support |
| 026-040 | finite proofs, recursion, interning, and global minimization |
| 041-046 | endpoint outcomes and bounded-stack proof lifecycle |
| 047-059 | zero-root production identity, conservative facts, and tampering |
| 060-068 | representative recursive/control/open EA-3D authority |
| 069-075 | budgets, zero proof work, lifecycle, and architecture firewall |
| 076-087 | atomic failure injection at every A boundary |
| 088-089 | local-allocation-independent coordinate, conclusion, support, and proof identity |

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| focused `effect_endpoint::tests` (serial) | 89 passed; 0 failed |
| `effect_resolution` | 168 passed; 0 failed |
| `effect_preparation` (serial) | 166 passed; 0 failed |
| `effect_structure` | 15 passed; 0 failed |
| `effect_scc` | 38 passed; 0 failed |
| default library | 788 passed; 0 failed |
| callable materialization | 56 passed; 0 failed |
| all-feature library | 1,184 passed; 0 failed |
| all targets | 788 library; 1 binary; 7 characterization; 24 LIR golden; 67 native-JIT; 2 negative-ABI; 4 storage-legalization passed |
| focused LIR golden (serial) | 24 passed; 0 failed |
| focused native-JIT (serial) | 67 passed; 0 failed |
| `cargo check --all-features -j 2` | passed; established warnings only |
| formatting and whitespace | passed |
| specification manifest | passed |

Established unrelated warnings remain unchanged.

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`.

EA-3E-A private authority is implemented. No source-reachable production
endpoint producer exists, and no EA-3E-ready publication exists. Source-wide
propagation and endpoint projections remain EA-3E-B. Complete bound-use replay,
applicability, and publication remain EA-3E-C. Obligation discharge and sealed
EffectAudited publication remain EA-4. UsageLinearityAudit, signing,
optimization, representation, ownership, LIR, runtime, and backend work are
unchanged.

## Stop condition

EA-3E-A is complete only as private analysis machinery. This checkpoint does
not authorize EA-3E-B, EA-3E-C, EA-4, or any production pipeline transition.
