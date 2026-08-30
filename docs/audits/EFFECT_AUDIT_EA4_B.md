# EffectAudit EA-4-B Conformance Audit

Status: private completed callable/control behavior authority complete; stopped
before EA-4-C publication

Starting authority: `b115a99071a9a2b3b5b8d16fd18473ab8ed46321`
(`loom-v0.3.2-ea4-a`)

Contract authority: `aabca1e01fd58b3ec6577bc5539fd2ae458b8c67`
(`loom-v0.3.2-ea4-contract-c2`)

Frozen EA-3E authority: `7d69eea54301f43cd7b71f96f12397ec9f5011c9`
(`loom-v0.3.2-ea3e`)

Implementation commit:

- `37d0de5` — Complete private EA-4-B behavior authority
- `c95788b` — Prove EA-4-B occurrence identity purity

## Result

EA-4-B adds one private child transaction beneath EA-4-A. It consumes the
complete private A session, independently validates A and its retained EA-3E
authority, then reconstructs a behavior-only coordinate map, one combined
callable/control dependency graph, finite SCC components, completed references,
direct manifests, one completed summary per definition, and one entry-bound
behavior identity per definition.

The checkpoint publishes no compiler typestate. It creates no origin proof,
conformance discharge, evidence manifest, final program identity,
`EffectAuditedMonoCatProgram`, pipeline transition, UsageLinearity authority,
or backend authority. Unsupported A policy outcomes do not affect B graph
membership or behavior identity. EA-4-C remains the sole finalization and
publication boundary.

## Private ownership and source validation

`EffectAuditBehaviorCompletionSession` is private and owns the complete A
session plus every B authority family
(`finalization/behavior.rs:347`). It has no `Clone`, `Default`, serialization,
raw-parts constructor, mutable accessor, or downstream-consumer API.

`prepare_ea4b` validates the complete A session before deriving B. A validation
reconstructs the A core twice, performs A's collision checks, reproduces A's
independent-reconstruction charge and readiness, and compares every stored A
table and usage value. B then derives its own complete core twice from the
retained EA-3E source, compares full structures and complete bytes, charges the
independent work, reconstructs readiness, and only then seals the private
session. A test-only independent session validator (`behavior.rs:664`) enables
adversarial corruption of each stored authority family without becoming a
production construction path.

## Behavior-only coordinates

`CompletedBehaviorCoordinateKind` (`behavior.rs:49`) has exactly two domains:

```text
CallableDefinition
    canonical definition identity

ControlEquation
    canonical owner identity
    owner-relative structural occurrence path
    exact control kind
    exact typed semantic context bytes
```

The typed context encodes semantic objects iteratively and replaces callable
object IDs with canonical protocol identities. Coordinates exclude local arena
IDs, retained bound declarations, origin policy, staged A outcomes, proof
provenance, targets, ABI/layout data, ownership, LIR, runtime data, and backend
authority.

`BehaviorCoordinateBinding` (`behavior.rs:74`) retains the exact private
three-way relation between the local anchor, EA-3E stable source coordinate,
and B behavior coordinate. Construction rejects duplicate local anchors,
source coordinates, or behavior bytes. Test `ea4_b_013` proves that changing
only copied A evidence/policy bytes cannot change the B core; the same mutation
correctly invalidates the owning A session. Test `ea4_b_112` uses two separately
valid test sources whose declaration-origin and A-policy bytes differ and
requires byte equality across every canonical B edge, reference, manifest,
component, summary, and behavior identity.

## Combined graph and exact edge census

The vertex inventory contains one callable vertex for every retained definition
and one control vertex for every required OptionMap, VectorMap, or Iterate
equation. All controls must be reachable from retained callable roots through
exact semantic edges; an unreferenced staged control is rejected.

`CompletedOperationalEdgeKind` is an exhaustive, no-wildcard 13-variant domain
with unique manual tags (`behavior.rs:86`). `CompletedSemanticEdge`
(`behavior.rs:154`) retains source, exact vertex or open-terminal target,
occurrence bytes, candidate arm, callback component path, and canonical bytes.
The census consumes the frozen propagation topology and the same shared
`InvocationExecutionAuthority` classifier used by EA-3E and EA-4-A. It does not
rediscover candidates or use A policy results.

Exact semantic edge records preserve parallel occurrences. SCC adjacency is a
separate derived set of source/target vertex pairs and may deduplicate only
that graph relation. `OpenExplicit` and `MaximalUnknown` remain distinct
terminal references and never become invented vertices.

The occurrence encoders at `behavior.rs:1910-2009` rebuild invocation and
control occurrences from canonical owner-definition identity, owner-relative
structural path, dispatch arm, candidate ordinal, callback component path,
control context, and edge/recurrence kind. No complete
`StableEndpointCoordinate`, endpoint source-authority identity, bound
declaration, claim origin, A policy outcome, or endpoint-proof bytes are
written. References reuse only those behavior occurrence bytes
(`behavior.rs:2456-2511`). Tests `ea4_b_113` through `ea4_b_116` independently
reject source-bound-coordinate injection, retain path multiplicity, prove role
and control-context sensitivity through completed identity, and guard the
canonical-writer source surface.

## Iterative SCCs and canonical components

`decompose_graph` (`behavior.rs:2017`) is an iterative Kosaraju decomposition.
Successors and predecessors are traversed in complete behavior-coordinate byte
order. Every SCC, including an acyclic singleton, becomes one component.

The condensation graph is processed dependency-first. Independent ready
components use a noncircular seed key made from complete member-coordinate and
edge-skeleton bytes. Neither numeric local IDs nor final recursive digests
authorize traversal or tie-breaking. A remaining condensation cycle fails
closed.

`canonicalize_components` (`behavior.rs:2234`) assigns dense member ordinals in
coordinate-byte order. It emits:

- internal references by target member ordinal only;
- external references by complete component identity and exact entry ordinal;
- open references by canonical protocol, explicit disposition, and occurrence.

Reference constructors are at `behavior.rs:2409-2457`. Internal references
contain no component self-digest. All variable fields use u64 framing, all enum
tags are manual, and all identity grammars carry explicit domain and version
bytes.

### External-reference storage complexity

The V1 external-reference encoder currently serializes the target component's
complete collision-checked identity bytes plus its exact entry ordinal
(`behavior.rs:2486-2496`). Those identity bytes themselves bind the target's
complete canonical component bytes. This is finite and authoritative, but an
acyclic dependency chain recursively retains downstream identity content and
therefore has superlinear aggregate storage growth.

Test `ea4_b_117` measures the current grammar rather than hiding that cost:

```text
2-component chain:  5,257 aggregate canonical bytes
3-component chain: 20,944 aggregate canonical bytes
4-component chain: 70,210 aggregate canonical bytes
```

The frozen 128 MiB component-byte budget fails closed before unbounded storage
can be published. A future fixed-size, collision-closed component content
address would require a separately versioned grammar; it is not silently
substituted during this identity-purity gate.

## Schema, summaries, and behavior identities

The bytes-first `CompletedBehaviorSchemaIdentity` is constructed at
`behavior.rs:756`. It binds the component, coordinate, member, reference,
OperationalSummary, endpoint view, may-failure, direct-manifest, and edge-kind
grammars. Fingerprints are index hints only; equal fingerprints naming unequal
complete bytes fail closed.

Retained recursive markers are validated iteratively against the complete
current SCC authority (`behavior.rs:1369`). A compact recursive fingerprint can
never authorize completion by itself. Completion means every callable/control
requirement becomes an internal, external component/entry, or explicit open
reference; it does not prove termination or eliminate conservative uncertainty.

`reconstruct_definition_summaries` (`behavior.rs:2617`) constructs exactly one
summary and identity for every callable definition. `construct_behavior_identity`
(`behavior.rs:2737`) binds the schema, component, exact entry ordinal, canonical
definition identity, refined summary, endpoint outcome, may-failure index, and
direct occurrence-sensitive manifest. It is deliberately entry-bound rather
than an extensional quotient.

## Controlled fixture counts

The readiness vector is ordered as:

```text
coordinates, vertices, semantic edges, SCC adjacency pairs,
components, members/index entries, internal refs, external refs,
open refs, completed definitions
```

| Fixture | Counts |
| --- | --- |
| identity | `1, 1, 0, 0, 1, 1, 0, 0, 0, 1` |
| closed candidate / mutual recursion | `2, 2, 2, 2, 1, 2, 2, 0, 0, 2` |
| OptionMap | `3, 3, 2, 2, 3, 3, 0, 2, 0, 2` |
| VectorMap | `3, 3, 2, 2, 3, 3, 0, 2, 0, 2` |
| Iterate | `2, 2, 2, 2, 2, 2, 1, 1, 0, 1` |
| nested traversal in Iterate | `4, 4, 4, 4, 4, 4, 1, 3, 0, 2` |
| OpenExplicit | `2, 2, 2, 1, 2, 2, 0, 1, 1, 1` |
| MaximalUnknown | `1, 1, 2, 1, 1, 1, 1, 0, 1, 1` |
| mixed callable/control recursion | `3, 3, 3, 3, 1, 3, 3, 0, 0, 2` |

Synthetic crucibles separately cover a direct edge, a self-recursive singleton,
a two-member mutual cycle, parallel semantic records with deduplicated
adjacency, dependency-first acyclic chains, and large mixed vertex domains.

## Resource and transaction authority

Seventeen resources use checked arithmetic (`behavior.rs:361-539`):

| Resource | Default limit |
| --- | ---: |
| behavior coordinates | 1,048,576 |
| callable vertices | 262,144 |
| control vertices | 262,144 |
| semantic edge records | 2,097,152 |
| SCC adjacency pairs | 2,097,152 |
| SCC work | 8,388,608 |
| condensation edges | 2,097,152 |
| completed components | 262,144 |
| component members | 1,048,576 |
| component references | 2,097,152 |
| component canonical bytes | 128 MiB |
| behavior-schema bytes | 1 MiB |
| completed-summary canonical bytes | 64 MiB |
| behavior identities | 262,144 |
| direct-manifest records | 2,097,152 |
| independent reconstruction work | 8,388,608 |
| aggregate B work | 256 MiB |

Every exact measured resource boundary succeeds and one below fails. Fifteen
failure stages (`behavior.rs:541-559`) cover A validation through private final
sealing. The first-edge injection applies uniformly to invocation-, control-,
and manifest-derived edges. Every injected failure returns without publishing a
session.

The iterative SCC and lifecycle crucibles run a 256-vertex acyclic chain, a
2,048-member recursive component, a mixed callable/control completion, and a
late independent-reconstruction failure on 512 KiB thread stacks.

## Focused crucible traceability

The focused B module contains 117 individually reported tests (87 named
crucibles plus generated per-resource and per-stage cases):

| Contract area | Tests |
| --- | --- |
| coordinate and graph authority | 001-023 |
| SCC/component canonicalization | 024-035 |
| schema and identity sensitivity | 036-052 |
| summaries and independent tamper reconstruction | 053-067 |
| A/B separation and private firewalls | 068-072, 079-080 |
| all 17 exact resource boundaries | 073a-073q |
| all 15 transaction failure boundaries | 074a-074o |
| 512 KiB lifecycle | 075-078 |
| controlled audit census | 081 |
| occurrence identity-purity gate | 112-116 |
| external-reference storage-growth measurement | 117 |

## Validation record

All commands use `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and
`CARGO_BUILD_JOBS=2`.

| Check | Result |
| --- | --- |
| Focused EA-4-B module, serial | 117 passed |
| Focused EA-4-A-R1 predecessor module, serial | 65 passed |
| Complete `compiler::effect_resolution` family, serial | 451 passed |
| `compiler::effect_preparation`, serial | 166 passed |
| `compiler::effect_structure` | 15 passed |
| `compiler::effect_scc` | 38 passed |
| `compiler::callable_materialization`, serial | 56 passed |
| Default-feature library, serial | 1071 passed |
| All-feature library, serial | 1467 passed |
| `cargo test --all-targets -j 2` | passed: 1071 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests |
| Focused LIR golden integration suite, serial | 24 passed |
| Focused native-JIT integration suite, serial | 67 passed |
| `cargo check --all-features -j 2` | passed; 112 existing warnings |
| `cargo fmt --all -- --check` | passed |
| `cargo xtask spec-check manifest` | passed |
| Matrix structure and key uniqueness | passed: 13 columns, 165 rows, 165 unique requirement keys |
| `TARGET-PIPE-008` evidence-path check | passed: one row; every cited path exists at gate commit `c95788b` |
| Markdown fence check | passed |
| `git diff --check` and implementation `git show --check` | passed |

The warning inventory was not changed as part of this bounded private-authority
checkpoint.

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`.

EA-4-A supplies private policy/final-disposition authority and EA-4-B now
supplies private finite completed-behavior authority. EffectAudit remains
incomplete until EA-4-C performs deterministic final discharge, constructs the
evidence manifest and final program identity, publishes
`EffectAuditedMonoCatProgram`, and applies the frozen pipeline cutoff.

## Explicit deferrals

Not implemented or started here:

- EA-4-C origin proofs, discharge records, evidence manifest, final program
  identity, or publication;
- `EffectAuditedMonoCatProgram` or any B-ready compiler typestate;
- UsageLinearityAudit;
- pipeline, Linker, target signing, optimizer, representation, ownership, LIR,
  runtime, or backend changes;
- new proof producers, origin verifiers, bound profiles, endpoint producers, or
  dynamic-dictionary lifecycle authority.
