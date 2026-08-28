# EffectAudit EA-3E-B Conformance Audit

Status: private source-wide propagation and projection authority complete;
stopped before EA-3E-C

Starting authority: `bbc33d353741e1677fbf7c68077079693b60550f`

Starting tag: `loom-v0.3.2-ea3e-a`

Contract authority: `21ff863b42c771e665efd73ff20d7c430b939518`
(`loom-v0.3.2-ea3e-contract-c2`)

Implementation commit:

- `c401036` — Add source-wide endpoint propagation authority
- `aa91b65` — Refine finite recursive endpoint projections

## Result

EA-3E-B extends the frozen private EA-3E-A transaction with a complete stable
coordinate inventory over the retained EA-3D source, deterministic relations,
a monotone finite propagation fixed point, source-derived support, canonical
fixture proofs, endpoint-outcome views, refined operational projections, and
independent reconstruction.

It publishes no compiler typestate. Production V1 still has an empty witness
registry and therefore produces zero positive support, zero positive proofs,
and zero pruning. Every production refined effect, failure, resource,
totality, completeness, and may-failure projection compares exactly with its
retained EA-3D authority before the private transaction can complete.

The pre-freeze recursive-member gate found one bounded defect in `c401036`:
recursive definitions copied the retained EA-3D projection instead of applying
occurrence filtering to the finite member equation. `aa91b65` now visits the
selected member root exactly once. Recursive invocations remain finite marker
projections, so the repair adds no SCC unfolding.

## Source-wide coordinate authority

The inventory includes stable coordinates for:

- definition entries and endpoint projections;
- every structural expression occurrence, including repeated arena nodes at
  distinct owner-relative access paths;
- sequence children and choice regions/arms;
- direct, recursive, open-explicit, and maximal-unknown invocations;
- callable SCCs and members; and
- control equations and every ordered OptionMap, VectorMap, and Iterate
  outcome.

Raw `DefId`, resolved-expression IDs, control-equation IDs, SCC IDs, and arena
allocation order are retained only as private lookup anchors. Canonical
topology bytes encode stable definition identities, exact owner-relative paths,
region/arm identities, invocation targets, control outcomes, and canonical
relation order. Test 013 perturbs source allocation order. Test 064 proves
that canonical conclusion, support, and selected-proof bytes remain unchanged
while local IDs differ.

The stable B coordinate grammar at
`src/compiler/effect_resolution/effect_endpoint/propagation.rs:205-229` is:

```text
length-framed domain = loom.effect-audit.ea3e-b.coordinate
schema/version = IDENTITY_VERSION as little-endian bytes
length-framed exact EA-3D source-authority canonical bytes
coordinate-kind tag = one byte in 0x01..0x0c
length-framed kind-specific canonical payload
```

Definition roots begin with a separately length-framed expression-access
domain, version, and canonical owner-definition identity. Child paths append
domain-specific tags and fixed-width ordinals; region, invocation, SCC/member,
control-equation, and control-outcome records add their canonical semantic
identities. Canonical topology authority then length-frames every stable
coordinate and relation record (`propagation.rs:1053-1156`). The endpoint
profile is not part of a coordinate: it is bound separately into witnesses,
support, and proofs. This prevents profile policy from changing source
occurrence identity.

Test 070 proves coordinate-kind separation and payload-length framing. The
frozen EA-3E-A collision guard at
`src/compiler/effect_resolution/effect_endpoint.rs:2678-2691`, exercised by
its equal-fingerprint/unequal-bytes test at lines 2944-2950, fails closed on a
compact-identity collision with unequal complete canonical bytes.

## Propagation and support

The fixed point uses distinct reachability and continuation facts. Unknown is
conservative and never prunes. It propagates through exact predecessor,
sequence, choice, call, recursive-member, control, and definition/SCC
relations. All iterations are deterministic and budgeted; recursive bodies are
never unfolded.

Support hyperedges are derived from the live topology and propagated facts.
The fixture entry accepts only exact conclusion keys and creates accepted
fixture witnesses under the frozen test-only capability. Neither production
nor fixture callers can supply support edges. Aggregate choice support retains
all ordered premises.

Production V1 observes:

```text
accepted source witnesses = 0
generated support edges = 0
selected positive proofs = 0
pruned observations = 0
unresolved final facts = 0 (no unresolved published fact variant exists)
```

Production still performs conservative propagation. Test 069 recorded:

| Carrier | Coordinates | Reachability Unknown / MayExecute / ProvenUnreachable | Continuation Unknown / MayContinue / ProvenNoContinuation |
| --- | ---: | ---: | ---: |
| control-free direct call | 15 | 6 / 9 / 0 | 4 / 11 / 0 |
| direct recursion | 8 | 5 / 3 / 0 | 8 / 0 / 0 |
| mutual recursion | 23 | 9 / 14 / 0 | 19 / 4 / 0 |
| OptionMap | 21 | 6 / 15 / 0 | 5 / 16 / 0 |
| VectorMap | 25 | 6 / 19 / 0 | 7 / 18 / 0 |
| Iterate | 9 | 3 / 6 / 0 | 4 / 5 / 0 |
| nested traversal inside Iterate | 26 | 10 / 16 / 0 | 7 / 19 / 0 |
| OpenExplicit | 11 | 2 / 9 / 0 | 5 / 6 / 0 |
| MaximalUnknown | 11 | 2 / 9 / 0 | 5 / 6 / 0 |
| KnownCandidateConformance | 29 | 9 / 20 / 0 | 4 / 25 / 0 |
| OpenProtocolProvenance | 11 | 2 / 9 / 0 | 5 / 6 / 0 |

`Unknown` is a conservative final fact, not an unresolved work item. These
counts are validation evidence only and do not enter semantic identity.

Controlled production fixture measurements are:

| Fixture | Coordinates | Predecessors | Sequences | Choices | Invocations | Controls | Definitions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| identity | 4 | 1 | 0 | 0 | 0 | 0 | 1 |
| sequence | 8 | 5 | 1 | 0 | 0 | 0 | 1 |
| choice | 9 | 6 | 0 | 1 | 0 | 0 | 1 |
| direct call | 15 | 8 | 1 | 0 | 2 | 0 | 2 |
| OptionMap | 21 | 14 | 2 | 0 | 1 | 1 | 2 |
| VectorMap | 25 | 18 | 2 | 0 | 1 | 1 | 2 |

All six production fixtures have zero witnesses, support, proofs, and
pruning.

## Sequence, choice, call, recursion, and controls

- A proven sequence barrier preserves the exact prefix and privately removes
  only the proven-unreachable suffix.
- One unreachable choice arm does not affect its sibling. Choice-wide
  noncontinuation requires every remaining reachable arm and complete
  aggregate support.
- Closed direct calls propagate exact callee authority; open-explicit and
  maximal-unknown calls remain nonpositive.
- Self and mutual recursion converge over finite SCC/member relations and never
  fabricate divergence. Each refined recursive definition visits its finite
  entry-member root once, retains recursive marker projections/backedges, and
  never unfolds an SCC. Test 067 composes recursion, a choice, a proven sequence
  barrier, and a checked overflow suffix: the recursive arm and requirement
  remain, while the suffix and its sole `IntegerOverflow` case are removed.
- OptionMap preserves the `None` continuation when the `Some` callback is
  proven nonreturning.
- VectorMap preserves allocation failure, exhausted success, callback routes,
  and publication. Callback nonreturn is scoped and cannot become a global
  witness.
- Iterate preserves left exit and right recurrence. Step-local evidence stays
  inside its occurrence and does not turn `GeneralRecursive` into divergence.
- Reused control nodes at two structural paths retain distinct stable
  occurrences. Test 068 additionally constructs one ordinary
  `ResolvedOperationalExprId` in two sibling choice arms. The paths,
  conclusion keys, support, and selected proof remain isolated; the unwitnessed
  sibling continues; and fact-coordinate substitution fails reconstruction.

## Refined projections and identity gate

Projection rebuilding is iterative. For acyclic and recursive entry-member
bodies it combines retained EA-3D local facts in exact structural order while
replacing only proven-unreachable occurrences with the empty projection.
Recursive calls yield finite marker projections; member bodies are not
unfolded. May-failure indexes are reconstructed from the refined ordered
failure expression.

The production identity gate compares, per definition:

```text
ordered semantic effects
ordered recoverable failures and totality
ordered resource observations
projection completeness
may-failure known cases and contains_unknown
pending operational-bound obligations
```

Test 069 is the explicit production identity matrix. One test invocation covers
all eleven required carriers and calls the complete equality validator for
every row:

| Carrier | Exact evidence |
| --- | --- |
| control-free direct call | test 069, row 0 |
| direct recursion | test 069, row 1 |
| mutual recursion | test 069, row 2 |
| OptionMap | test 069, row 3 |
| VectorMap | test 069, row 4 |
| Iterate | test 069, row 5 |
| nested traversal inside Iterate | test 069, row 6 |
| OpenExplicit | test 069, row 7 |
| MaximalUnknown | test 069, row 8 |
| KnownCandidateConformance | test 069, row 9 plus exact obligation-variant assertion |
| OpenProtocolProvenance | test 069, row 10 plus exact obligation-variant assertion |

For every row, `validate_production_identity` compares complete ordered effects,
ordered failures and totality, ordered resources, completeness, every
definition's may-failure index, and retained pending-obligation content and
order. The test separately requires zero witnesses, support, proofs, positive
facts, fatal/divergent outcomes, and pruning. It does not claim applicability;
EA-3D pending obligations are merely retained content-equal for EA-3E-C.

## Independent reconstruction, budgets, and lifecycle

Independent validation reconstructs the topology, facts, support graph,
selected proofs, outcome views, refined summaries, completeness, and
may-failure indexes from the retained EA-3D source and fixture witness registry.
Tampering with each authority fails closed.

EA-3E-B meters 21 specific resources plus aggregate work:

```text
coordinate inventory; endpoint coordinates; predecessor edges;
sequence relations; region/arm relations; invocation relations;
callable equation references; control relations; fixed-point work;
fact refinements; generated support; proof work; outcome construction;
effect, failure, resource, totality, completeness, and may-failure projection;
independent reconstruction; aggregate work.
```

Arithmetic is checked. Tests prove exact direct limits, one-above rejection,
measured transaction rejection, and an exact reconstruction limit.

Sixteen injected boundaries cover coordinate inventory through private final
validation. Every failure returns only an error. Successful destruction and a
late failure both clean up on a 512 KiB thread stack.

## Focused coverage

The 70 focused B tests map to the frozen contract as follows:

| Contract cases | Focused evidence |
| --- | --- |
| 1-8 conservative production | 001-007, 022-029, 065 |
| 9-22 sequences and choices | 011-017, 023, 030-037 |
| 23-30 calls and recursion | 007, 014, 024, 027-028, 038-040 |
| 31-39 controls | 004-006, 041-047 |
| 40-50 projections | 010, 017, 029-034, 043, 048-051 |
| 51-60 tamper rejection | 008-009, 052-061 |
| 61-64 resources/transactions/lifecycle | 018-020, 062-064 |
| 65-66 architecture firewalls | 021, 066 |
| pre-freeze recursive composition | 067 |
| ordinary shared-expression occurrence isolation | 068 |
| complete production identity matrix | 069 |
| coordinate grammar separation | 070 |

All 89 frozen EA-3E-A tests remain mandatory regression evidence.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS = 2
```

| Exact command scope | Result |
| --- | --- |
| focused `ea3e_b_` (serial) | 70 passed; 0 failed |
| focused `effect_endpoint::tests` (serial) | 89 passed; 0 failed |
| `effect_resolution` | 238 passed; 0 failed |
| `effect_preparation` (serial) | 166 passed; 0 failed |
| `effect_structure` | 15 passed; 0 failed |
| `effect_scc` | 38 passed; 0 failed |
| default library | 858 passed; 0 failed |
| callable materialization | 57 passed; 0 failed |
| all-feature library | 1,254 passed; 0 failed |
| all targets | 858 library; 1 binary; 7 characterization; 24 LIR golden; 67 native-JIT; 2 negative-ABI; 4 storage-legalization passed |
| focused LIR golden (serial) | 24 passed; 0 failed |
| focused native-JIT (serial) | 67 passed; 0 failed |
| `cargo check --all-features -j 2` | passed; established warnings only |
| formatting, whitespace, manifest, and conformance uniqueness | passed |

## Architecture firewall and disposition

- `EndpointPropagationTransaction` and every B-owned authority remain private.
- Production accepts no caller-selected endpoint profile, witness, conclusion,
  support, proof, or detached source table.
- Fixture producer authority remains under `#[cfg(test)]`.
- No `Ea3eReadyOperationalProgram` or other final/partial EA-3E typestate
  exists.
- No explicit-bound use reconstruction or obligation-applicability publication
  exists.
- EA-4, signing, optimization, representation, ownership, LIR, interpreter,
  runtime, and backend modules consume no B authority.

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`. EA-3E-B is complete
only as private propagation and projection machinery. EA-3E-C and EA-4 were
not started.
