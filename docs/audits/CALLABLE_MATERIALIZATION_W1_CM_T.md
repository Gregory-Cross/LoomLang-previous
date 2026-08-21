# W1-CM-T Traversal Candidate Recovery

Status: implemented and validated.

## Checkpoint authority

- Starting commit: `b032e3484845b78ae29fb0cc043ae3b5eb9c6d22`
  (`Specify traversal candidate recovery`).
- Implementation commit: `48c58e3` (`Recover traversal callback candidates`).
- Input typestate: `SemanticallyTypedMonoCatProgram`.
- Output typestate: `CallableMaterializedMonoCatProgram`.
- Canonical topology encoding: `LOOM\0CALLABLE_TOPOLOGY\0V4`.

## Implemented boundary

CallableMaterialization now derives canonical definition identities in a
read-only pre-SCC pass, recovers callable candidates independently at each
structural occurrence and semantic component coordinate, adds every closed
candidate edge before SCC construction, and publishes the complete topology in
one transaction. Final validation independently reconstructs candidate flow,
call adjacency, SCC authority, V4 bytes, and the fingerprint before publication.

The public candidate disposition is:

- `Closed`: a finite, nonempty, duplicate-free exhaustive upper bound ordered
  by complete canonical definition identity, with dense arm ordinals;
- `Open`: no finite exhaustive target set was established;
- `NoFlowYet`: private worklist state that cannot be published.

Closed sets can be conservatively non-minimal when this phase has no accepted
unreachability witness. They may never omit a possible runtime callback target.

The dedicated association-preserving candidate-flow tree distinguishes
noncallable values, callable values, ordered products, and ordered sums. Flow is
keyed by owner definition, exact structural occurrence path, and exact semantic
component path. It does not reuse semantic-type flow as candidate authority.

## Source rules and transfer behavior

- Accepted `Curry`, static definition reference, and `CurrentClosure` values
  produce closed singletons.
- Accepted `Fix`/`Uncurry` values can produce singletons only within the frozen
  W1-CM construction/environment boundary; captured variants were not added.
- Callable parameters and callable invocation results without sealed result-flow
  authority are Open.
- `Compose` follows runtime data flow from inner to outer despite encoded child
  order; `Fanout`, `Fst`, and `Snd` preserve product association.
- `Case`, `If`, and `Select` join all syntactic arms. Sums remain conservative
  without witnessed-unreachable authority.
- `Iterate` preserves exact capture-prefix candidate flow while callable leaves
  in the evolving state suffix become Open.
- Names, representation, ABI facts, EffectAudit, optimization, LIR, and backend
  behavior cannot create candidates.

The strongest current capture crucibles cover exact same-occurrence capture
prefix flow and distinct lexical/environment namespaces. Exact closed candidate
propagation across a separate generated helper remains unavailable because the
current frozen capture authority does not publish an occurrence-local candidate
value binding across helper boundaries. Such unresolved callable captures stay
Open; no target is guessed.

## Canonical identity and bytes

The extracted identity prepass preserves the former V3 definition-key bytes.
Generated keys remain owner-relative to the existing canonical first-visit
construction-site path. `SourceAnchor::Derived.old_id`, arena IDs, call edges,
candidate order, SCC IDs, allocation order, and final topology bytes remain
excluded. Duplicate complete identities fail closed.

V4 traversal records encode the canonical owner identity, structural occurrence
path, callback component path, traversal kind, canonical protocol identity,
Open/Closed tag, and—when closed—the nonzero dense arm sequence and complete
canonical candidate identities. All non-traversal field grammars remain V3
compatible apart from the global version header; derived record contents may
change when recovered edges change SCC authority. Full canonical bytes are
authoritative and fingerprint matches are verified by byte equality.

## Edges, SCCs, and completeness

Each closed traversal arm contributes an exact owner-to-candidate call edge
before SCC construction. Open traversal sites contribute no fabricated edge and
mark the owning SCC `ContainsOpenIndirect`. Production crucibles prove both
OptionMap and VectorMap callback cycles merge owner and callback into one
recursive SCC, external candidates remain in distinct SCCs, and a mixed closed
set preserves its exact internal and external relations.

Across the explicit candidate-disposition crucibles, authority includes closed
singletons, closed two-candidate sets, and Open sites. These are fixture-local
counts rather than a repository-global program census; CallableMaterialization
publishes per-program totals through the traversal record and SCC query surfaces.

## Deterministic resource bounds

The implementation uses checked counters for:

- 65,536 structural occurrences;
- 16,777,216 cumulative structural-path ordinals;
- 1,048,576 traversal/SCC work units;
- 262,144 candidate-flow coordinates;
- 1,048,576 worklist steps;
- 16,384 candidates per closed set;
- 1,048,576 aggregate candidate memberships;
- 4,194,304 union insertion attempts;
- 262,144 candidate edges;
- 64 MiB canonical bytes;
- 16,384 SCC vertices and 262,144 SCC edges.

Occurrence traversal, identity-path traversal, semantic-shape traversal, and SCC
construction are iterative. Limit exhaustion is a structured compiler-analysis
failure and cannot partially publish a successor.

## Focused crucibles

The 45 callable-materialization tests include exact OptionMap and VectorMap
Curry callbacks, static and CurrentClosure callbacks, a canonical two-candidate
branch, duplicate elimination, reversed `DefId` allocation, callable parameter
and invocation-result Open cases, Closed/Open joining, local-protocol mismatch,
occurrence-sensitive shared nodes, internal/external mixed sets, recursive SCCs,
Iterate capture versus state flow, conservative sum/case flow, V3/V4 framing,
private-state publication rejection, resource ceilings, long-chain stack safety,
arena perturbation, candidate sensitivity, fingerprint-collision fail-closed
behavior, and prohibited-inference architecture guards.

The existing 58 effect-resolution and 23 effect-SCC tests remain green. Their
source changes are compatibility adaptation and fixture typing only; this
checkpoint did not regenerate traversal-kind-aware EA-3B V2 authority.

## Validation record

All commands used `stable-x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair-msvc`, and at most
two build jobs.

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::callable_materialization:: -j 2` | 45 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_resolution:: -j 2` | 58 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib compiler::effect_scc:: -j 2` | 23 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib -j 2` | 486 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib --all-features -j 2` | 882 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --all-targets -j 2` | 486 library, 1 binary, 7 characterization, 24 golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests passed; 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test lir_golden -j 2 -- --test-threads=1` | 24 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc test --test native_jit -j 2 -- --test-threads=1` | 67 passed, 0 failed |
| `cargo +stable-x86_64-pc-windows-msvc check --all-features -j 2` | passed with the existing warning baseline |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |

## Explicitly deferred

- traversal-kind-aware EA-3B SCC encoding V2 and regenerated authority;
- the EffectAudit-owned preparation/coordinator and topology-bound bounds;
- `Ea3dPreparedOperationalProgram`;
- EA-3D traversal/Iterate control resolution;
- EA-3E, EA-4, usage/linearity, representation, ownership, LIR, runtime, and
  backend work.

The existing EffectAudit compatibility adapters do not constitute downstream
regeneration. W1-CM-T stops at callable topology V4 and its reconstructed SCC
authority.
