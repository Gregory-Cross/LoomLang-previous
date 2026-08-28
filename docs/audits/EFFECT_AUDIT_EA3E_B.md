# EffectAudit EA-3E-B Conformance Audit

Status: private source-wide propagation and projection authority complete;
stopped before EA-3E-C

Starting authority: `bbc33d353741e1677fbf7c68077079693b60550f`

Starting tag: `loom-v0.3.2-ea3e-a`

Contract authority: `21ff863b42c771e665efd73ff20d7c430b939518`
(`loom-v0.3.2-ea3e-contract-c2`)

Implementation commit:

- `c401036` — Add source-wide endpoint propagation authority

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
```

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
- Self and mutual recursion converge over the finite SCC/member relations and
  never fabricate divergence.
- OptionMap preserves the `None` continuation when the `Some` callback is
  proven nonreturning.
- VectorMap preserves allocation failure, exhausted success, callback routes,
  and publication. Callback nonreturn is scoped and cannot become a global
  witness.
- Iterate preserves left exit and right recurrence. Step-local evidence stays
  inside its occurrence and does not turn `GeneralRecursive` into divergence.
- Reused control nodes at two structural paths retain distinct stable
  occurrences.

## Refined projections and identity gate

Projection rebuilding is iterative. For acyclic bodies it combines retained
EA-3D local facts in exact structural order while replacing only
proven-unreachable occurrences with the empty projection. Recursive definitions
retain EA-3D's finite SCC projection without unfolding. May-failure indexes are
reconstructed from the refined ordered failure expression.

The production identity gate compares, per definition:

```text
ordered semantic effects
ordered recoverable failures and totality
ordered resource observations
projection completeness
may-failure known cases and contains_unknown
pending operational-bound obligations
```

Tests cover retained causal order, suffix-failure removal, duplicate failure
identity retention, fatal/recoverable separation, unknown propagation, and
exact production equality over control-free, control-bearing, open-explicit,
and maximal-unknown programs.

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

The 66 focused B tests map to the frozen contract as follows:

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
| focused `ea3e_b_` (serial) | 66 passed; 0 failed |
| focused `effect_endpoint::tests` (serial) | 89 passed; 0 failed |
| `effect_resolution` | 234 passed; 0 failed |
| `effect_preparation` (serial) | 166 passed; 0 failed |
| `effect_structure` | 15 passed; 0 failed |
| `effect_scc` | 38 passed; 0 failed |
| default library | 854 passed; 0 failed |
| callable materialization | 57 passed; 0 failed |
| all-feature library | 1,250 passed; 0 failed |
| all targets | 854 library; 1 binary; 7 characterization; 24 LIR golden; 67 native-JIT; 2 negative-ABI; 4 storage-legalization passed |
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
