# W1-CM-T Contract Review Input

## Checkpoint

- Exact starting commit: `c4b85ae1687da9d5bc6b63c95f377fab33258dbd`
  (`Correct EffectAudit recursive authority`).
- Starting freeze: EA-3C-R1, tag `loom-v0.3.2-ea3c-r1`.
- Proposed next implementation checkpoint: W1-CM-T traversal candidate
  recovery.
- Scope of this commit: documentation and live conformance-ledger correction
  only.
- Production Rust changed: no.

Normative draft:
`docs/compiler/CALLABLE_MATERIALIZATION_W1_CM_T_TRAVERSAL_CANDIDATE_RECOVERY.md`.

Implementation remains blocked until this contract receives adversarial
review.

## Source-grounded findings

| Finding | Current evidence | Contract consequence |
| --- | --- | --- |
| Traversal occurrences already exist | `CallableTraversalInvocation` carries owner, structural occurrence, primitive, protocol, and an optional candidate set. | Preserve one record per occurrence; do not invent a second traversal graph. |
| Candidate recovery is absent | `callable_materialization.rs` emits `closed_candidates: None` for every `OptionMap`/`VectorMap` occurrence. | W1-CM-T must derive Closed/Open before SCC construction. |
| SCC integration already exists | `build_sccs` adds all closed traversal candidates to adjacency and marks open owners incomplete. | Populate exact candidates before the existing SCC boundary; do not patch SCCs afterward. |
| Current value/type flow is insufficient | `CallableValueSite` is node-based; `SemanticFlowTree` tracks type/product shape, not candidate identity. | Add a separate occurrence-sensitive candidate-flow tree. |
| Definition keys are cycle-safe but late | Canonical definition keys exclude call/candidate/SCC/final topology data, but are currently built inside final encoding. | Extract the same identity derivation into a read-only pre-SCC prepass. |
| Empty closed sets currently slip through W1-CM | `Some([])` passes the current producer's window check but is rejected downstream by EA-3B. | Reject `Closed([])` at construction and independent W1-CM validation. |
| Closed traversal kind is lost in EA-3B | Open dependencies distinguish Option/Vector, while the closed edge uses one undifferentiated `ClosedTraversalCandidate` kind. | Carry canonical traversal kind in closed EA-3B edge identity before EA-3D. |
| EA-3C cannot hand traversal to EA-3D | `resolve_occurrence` returns `TraversalResolutionDeferred`/`IterateResolutionDeferred`; `Ea3cReadyOperationalProgram` retains neither EA-2 structure nor deferred controls. | Preserve EA-3C as traversal-free and freeze a separate downstream EffectAudit preparation/coordinator route; do not put it inside CallableMaterialization. |
| Pending bound coordinates are local | Pending checks contain local summary, bound, equation-set, and member coordinates. | Supersede the old artifact and independently reconstruct the new artifact-local pending list after W1-CM-T/SCC rebuild; never copy or trust old records. |
| Raw protocol bounds are not artifact-bound | `ProtocolOperationalBounds` is publicly constructible and records only local protocol ID plus maximum. Equal numeric IDs across artifacts do not prove equal protocols. | The downstream preparation checkpoint uses an artifact-bound builder that requires local ID plus the originating complete canonical protocol identity, compares that identity against the exact artifact, and seals it with the maximum at insertion. It never launders a bare ID or prebuilt raw table into production authority. |
| Current deep traversals are not stack-safe | Occurrence collection and SCC DFS are recursive; occurrence accounting repeatedly recomputes accumulated path length. | W1-CM-T requires iterative algorithms, O(1) monotone counters, cumulative path storage/work limits, and structured long-chain behavior. |

## Proposed typestate boundary

W1-CM-T does not add a new public callable phase:

```text
SemanticallyTypedMonoCatProgram
    -> CallableMaterialization::run
    -> CallableMaterializedMonoCatProgram
```

The materialized successor is unavailable until occurrence candidate flow,
traversal records, call adjacency, SCCs, V4 bytes, and reconstructed indexes
all validate.

The future handoff below is a separate EffectAudit integration checkpoint.
`CallableMaterialization::run` neither imports nor accepts operational bounds,
EA-2/EA-3B artifacts, or EA-3D typestates. That checkpoint uses an
artifact-bound builder created from the exact materialized artifact. Each bound
insertion must supply both its local protocol ID and originating complete
canonical protocol identity. The builder resolves that ID in its exact artifact
and compares complete identities before pairing them with the maximum. No bare
local-ID insertion exists; binding is not retroactively wrapped from today's
unbound table. The raw
`ProtocolOperationalBounds` API is legacy/fixture-only and cannot enter either
production coordinator route.

The future operational handoff has two honest routes:

```text
no Traversal/Iterate
    -> Ea3cReadyOperationalProgram
    -> validated pass-through
    -> Ea3dReadyOperationalProgram

Traversal/Iterate present
    -> sealed Ea3dPreparedOperationalProgram
    -> atomic shared EA-3C invariants + EA-3D control resolution
    -> Ea3dReadyOperationalProgram
```

The coordinator builds the complete EA-2 structure and scans all reachable
controls before routing; it never invokes EA-3C and treats the first deferred
error as a routing probe. Both branches consume the same sealed topology-bound
snapshot; the traversal-free branch uses a private/refactored EA-3C entry, not
today's raw-bounds resolver. No EA-3D constructor accepts raw EA-2,
`CallResolvedOperationalProgram`, raw `RecursivelyResolvedOperationalProgram`,
caller-supplied SCC records, or a separately substitutable topology.

## Candidate-flow lattice

Published:

```text
Closed(exact protocol, complete nonempty canonical candidate arms)
Open(exact protocol)
```

Private analysis only:

```text
NoFlowYet
Closed(nonempty set)
Open
```

For one protocol, Closed joins by canonical union and any Open operand makes the
result Open. Protocol equality in this bounded checkpoint means exact local
`CallableEntrySignatureId` equality; equal canonical bytes do not authorize
substitution between distinct local protocol IDs. `NoFlowYet` never publishes
and is not unreachability authority.

## Closed and open source rules

Closed singleton sources are exact Curry/Fix/supported Uncurry constructions,
sealed static-definition references, and valid CurrentClosure values. Exact
identity/composition/product/projection/transparent wrappers preserve closed
flow. Exact captures may preserve it through the bounded capture worklist. All
potentially executable branch arms join; none is pruned as unreachable.

Callable parameters, opaque captures, open branch inputs, and invocation
results without a separately sealed result-candidate contract are Open.
Malformed graph/signature/protocol authority is rejected rather than converted
to Open.

For `CatIterate`, the exact capture prefix enters `step` unchanged, while every
callable leaf in evolving state is Open absent a sealed recurrence summary.
W1-CM-T defines no such summary: an exact first-iteration state cannot publish
a Closed state-derived callback for later iterations. Nested traversal
consumers in `step` use that conservative tree.

Candidate discovery never uses a name, source spelling, type-shape match,
physical layout, ABI, EffectAudit, optimizer, LIR, or backend observation.
Signature-sparse transparent/internal nodes remain legal when sealed structural
authority derives exact flow; a side-table signature is required only where
W1-SIG or the candidate transfer actually requires it.

## Occurrence and canonical identity

The flow key is:

```text
owner definition
+ exact StructuralOccurrenceIndex root-to-node path
+ exact semantic component path
```

The traversal record persists the exact traversal occurrence and callback
component context. Shared node IDs do not collapse occurrences.

Candidate order uses complete `CanonicalDefinitionIdentity` bytes. The current
identity algorithm is extracted byte-for-byte into a pre-SCC prepass. Generated
keys retain the current first-visit canonical construction-site path; they do
not change to the full occurrence set. Keys do not depend on call edges,
candidate lists, discovery order, SCCs, or final topology bytes. Candidate flow
consumes identity; identity never consumes candidate flow. A migration fixture
compares every old in-encoder key with the extracted-prepass key.

## Canonical encoding

The callable topology normalization header becomes:

```text
LOOM\0CALLABLE_TOPOLOGY\0V4
```

Each traversal record includes owner identity, traversal occurrence, callback
component context, Option/Vector kind, protocol identity, Open/Closed tag, and
for Closed a nonzero ordered arm sequence with explicit dense `u32-le` arm
ordinals and complete candidate identities.

Counts and byte-string lengths are `u32-le`; occurrence/component ordinals are
`u16-le`; kind tags are Option `0x01` and Vector `0x02`; disposition tags are
Open `0x00` and Closed `0x01`. A stored arm ordinal must equal its zero-based
sequence position.

Apart from the global V4 header and the specified traversal record changes,
all non-traversal sections retain the V3 grammar byte-for-byte. Their semantic
record contents may change when recovered edges alter adjacency or SCCs. A
migration fixture with unchanged call/SCC authority must isolate its byte
deltas to the intended header and traversal records.

EA-3B must also bump its canonical SCC encoding contract when it adds exact
closed traversal kind. The frozen successor is V2: the current closed-traversal
edge tag `0x04` is followed by a required kind byte (`0x01` OptionMap, `0x02`
VectorMap), then the existing optional dispatch-arm field. This is a downstream
implementation/regeneration task, not production work in this contract-only
checkpoint.

## SCC integration

Every closed candidate creates an owner-to-candidate edge before SCC
construction. Open callbacks create no concrete edge and mark the owner SCC
`ContainsOpenIndirect`.

The decisive fixture is:

```text
A contains VectorMap(callback C)
C calls A
=> {A, C} is one recursive SCC
```

EA-3B rebuilds canonical internal/external/open dependencies from this frozen
W1-CM-T authority. EA-3D consumes those records and validates the exact
traversal dependency tuple; it does not infer candidate targets.

## Limits and transaction

The proposed defaults are:

- 65,536 structural occurrences;
- 16,777,216 structural path ordinals materialized across all occurrences;
- 1,048,576 occurrence/SCC traversal work steps;
- 262,144 `(occurrence, component-path)` candidate-flow coordinates;
- 1,048,576 candidate-flow worklist steps;
- 16,384 candidates in one closed set;
- 1,048,576 candidate memberships across all intermediate flow states;
- 4,194,304 candidate union insertion attempts;
- 262,144 total candidate edges;
- 64 MiB canonical topology bytes;
- 16,384 SCC vertices; and
- 262,144 SCC edges.

All operations are checked and deterministic. Occurrence collection, candidate
propagation, and SCC construction are stack-safe and iterative; occurrence
counting is O(1), not a repeated global sum. Every retained, appended, or
cloned path ordinal consumes the cumulative path budget, preventing quadratic
path storage below the occurrence limit. Global membership and union-work
budgets prevent bounded individual sets from creating unbounded aggregate
work. Each boundary has at-limit/one-over tests, and long chains cannot cause a
process stack overflow. Budget exhaustion is an analysis diagnostic. Candidate
flow through final typestate publication is one atomic transaction.

## Downstream regeneration plan

After W1-CM-T implementation:

1. revalidate source and W1-SIG authority;
2. recompute and complete-byte-compare canonical protocol/definition identities;
3. rebuild W1-CM under V4;
4. recompute/revalidate EA-1 local facts;
5. rebuild EA-2 traversal structure;
6. rerun EA-3A fixtures;
7. rebuild traversal-kind-aware EA-3B SCC authority;
8. for traversal/Iterate-free programs, rebuild all EA-3C equations, summaries,
   manifests, may-failure indexes, readiness, and pending checks;
9. for control-bearing programs, stop before standalone EA-3C; in a separate
   EffectAudit preparation checkpoint, construct the sealed EA-3D-prepared
   input from rebuilt EA-2/EA-3B authority; and
10. in that checkpoint, construct bounds through an artifact-bound builder,
    requiring each insertion's local protocol ID, originating complete
    canonical identity, and maximum and rejecting disagreement with the exact
    artifact. Do not accept a bare local ID or today's raw unbound table as
    production authority on either coordinator route.

Old local IDs are never migration authority. Versioned artifacts that change
are rebuilt; independent validation compares their complete new-contract bytes.

## Pending bound obligations

Within an unchanged traversal-free artifact, exact pending records are carried
and revalidated. Across W1-CM-T/EA regeneration, the old artifact is
superseded; the new resolver reconstructs its complete list from the exact
sealed topology-bound snapshot and new equation/member authority without
copying or trusting old records. Every new local coordinate must resolve
relationally in the new artifact. Coincidentally equal integers across fresh
arenas are not evidence of reuse and are not rejected merely for equality.

EA-3D may add obligations but cannot remove or discharge an EA-3C obligation.
EA-3E carries them. EA-4 alone performs final equation-aware discharge and
publishes sealed bound provenance.

## Complete required test inventory

1. OptionMap + exact Curry -> closed singleton.
2. VectorMap + exact Curry -> closed singleton.
3. Static-definition reference -> closed singleton without name inference.
4. CurrentClosure -> closed singleton.
5. Closed branch -> canonical two-candidate union.
6. Duplicate branch candidate -> one candidate.
7. Callable parameter -> Open.
8. Invocation result without result-flow authority -> Open.
9. Closed/Open branch -> Open.
10. Protocol mismatch -> structured rejection.
11. Shared traversal node at two paths -> two independent records.
12. Reversed `DefId` allocation -> canonical identity order.
13. Arena perturbation -> identical V4 bytes/fingerprint/SCC authority.
14. Candidate mutation -> changed V4 bytes or collision-checked rejection.
15. VectorMap callback backedge -> pre-EA-3B SCC merge.
16. Candidate outside the owner SCC -> exact owner-to-candidate call edge and
    distinct SCC membership; downstream EA-3B later publishes the external
    edge record.
17. Internal/external candidates -> one heterogeneous canonical set.
18. Open callback -> no fake target/edge/SCC.
19. `NoFlowYet` cannot publish `Closed([])`.
20. Every occurrence, path, coordinate, worklist, membership, union, edge,
    byte, vertex, and SCC-edge budget passes at its bound where practical and
    fails transactionally at one over.
21. Candidate-cardinality exhaustion -> transactional failure.
22. Dynamic-dictionary lifecycle remains fail-closed.
23. Architecture guard excludes prohibited inference.
24. V3/V4 distinction and exact V4 reconstruction: an unchanged-call/SCC
    fixture isolates the header/traversal deltas, while an SCC-changing fixture
    preserves grammar but permits reconstructed record-content changes.
25. Definition ordering prepass independence from candidate discovery/staging
    order with source construction occurrences held fixed.
26. A traversal nested in Iterate keeps an exact capture-sourced callback
    Closed but treats an evolving-state-sourced callback as Open.
27. Extracted identity keys byte-match legacy in-encoder keys, including shared
    constructions.
28. Structurally equal canonical protocols with distinct local IDs do not
    silently interoperate.
29. Legal signature-sparse transparent flow remains accepted.
30. Compose proves inner-then-outer dataflow despite outer-first child ordinals.
31. Sum injection/case follows conservative alternative flow.
32. Local lexical and current-environment capture namespaces cannot alias.
33. Forced equal topology fingerprints over unequal V4 bytes are rejected by
    complete-byte comparison.
34. Long-chain occurrence and SCC analysis is stack-safe and ends normally or
    with a structured limit diagnostic.
35. Aggregate candidate memberships and union work are bounded independently
    of per-set and coordinate limits.

The separate downstream EffectAudit preparation checkpoint covers the full
EA-2 scan, construction of traversal/Iterate prepared inputs, preservation of
the exact Iterate step, independent pending-list reconstruction after
SCC/member changes, relational mismatch rejection, rejection of a sealed bounds
snapshot reused across artifacts with the same local ID but different canonical
protocols, rejection of artifact A's local-ID/canonical-identity record by
artifact B even when the numeric ID is reused, and rejection of raw unbound
tables or bare-ID insertion at the production entry. Iterate
operational resolution, `Ea3dReady` publication, and exact traversal-free
pending pass-through remain future EA-3D acceptance gates.

## Decisions presented for adversarial review

The draft intentionally chooses:

1. a separate candidate-flow tree rather than overloading `SemanticFlowTree`;
2. internal reconstructible flow facts with only traversal dispositions
   persisted;
3. conservative all-arm branch joins without unreachable pruning;
4. no interprocedural invocation-result candidate summary in this bounded
   milestone;
5. V4 callable topology encoding;
6. a pre-SCC extraction of the unchanged canonical definition identity;
7. fail-closed preservation of generated-origin cycles with no base origin;
8. traversal-kind-aware EA-3B edges and downstream encoding regeneration; and
9. a separately owned EffectAudit preparation/coordinator path rather than
   reopening the current incomplete `Ea3cReady` payload or importing
   EffectAudit authority into CallableMaterialization; and
10. an artifact-bound operational-bounds snapshot that prevents coincidental
    local protocol IDs from authorizing cross-artifact substitution without
    claiming EA-4 provenance.

No normative decision is deliberately left unresolved. Reviewers should reject
the contract if any chosen boundary is unsound. Private collection types,
module placement, and owned versus `Arc`-shared immutable storage remain
nonsemantic implementation choices.

## Adversarial review questions

- Can any legal callable value reach a traversal without becoming Closed or
  Open under the stated rules?
- Can a shared node still collapse two distinct incoming flows?
- Can candidate order influence the identity used to order it?
- Can any closed traversal edge enter SCC authority without an exact traversal
  kind and occurrence?
- Can the sealed EA-3D path bypass an EA-3C invariant?
- Can a pending check disappear or retain a stale local coordinate after an SCC
  merge?
- Can any budget failure leak partial topology authority?

## Validation record

Commands used the stable MSVC toolchain,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-release-repair-msvc`, and at most
two build jobs.

| Command | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| `git diff --check` | passed |
| tracked-plus-untracked path audit | 11 changed files; all under `docs/`; 0 production files |

No compiler tests were rerun because this checkpoint changes documentation and
the live conformance ledger only. The EA-3C-R1 test matrix remains recorded in
`EFFECT_AUDIT_EA3C_R1.md`; none of those counts is presented as W1-CM-T
implementation evidence.
