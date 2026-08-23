# W1-CM-T: Traversal Candidate Recovery

Status: implemented, validated, and frozen at W1-CM-T-R2.

Starting authority: `c4b85ae1687da9d5bc6b63c95f377fab33258dbd`
(`Correct EffectAudit recursive authority`, frozen as EA-3C-R1).

Implementation lineage:

- `48c58e3` — initial traversal-candidate implementation;
- `36fa4bae56e0ad9bc0c1afb44a1e5b27cb0a42f8` — R1 semantic and
  authority hardening; and
- `6e20246cb9f58c736fab4b2fd744a2100ce2e5a1` — R2 lifecycle,
  inference, and resource hardening.

Parent authority: `CALLABLE_MATERIALIZATION_CONTRACT.md`, Loom target v0.3.2,
and roadmap v0.2.2.

## 1. Purpose and boundary

W1-CM-T is a bounded amendment to `CallableMaterialization`. It recovers the
callable values that flow to implicit traversal callback positions before the
call graph and recursion SCCs are frozen.

W1-CM-T owns:

- occurrence-sensitive callable-candidate value flow;
- exhaustive closed versus conservative open candidate disposition;
- nonempty canonical closed candidate sets;
- exact `OptionMap` and `VectorMap` callback occurrences;
- callback call-graph edges added before SCC construction;
- traversal-aware SCC membership and open-topology completeness;
- versioned canonical traversal topology bytes; and
- independent reconstruction of the preceding authority.

W1-CM-T does not own or infer:

- effects, failure, totality, resources, endpoint reachability, or
  unreachability;
- usage, linearity, callable capability, escape, or duplication authority;
- representation, layout, ABI, storage, ownership actions, LIR, or backend
  facts;
- optimizer facts or runtime observations; or
- EA-3D traversal behavior.

Candidate recovery is not a new public compiler phase. The production boundary
remains:

```text
SemanticallyTypedMonoCatProgram
    -> CallableMaterialization::run
    -> CallableMaterializedMonoCatProgram
```

The successor typestate may publish only after candidate flow, traversal
records, call edges, SCCs, derived indexes, and canonical bytes have all been
constructed and independently validated.

## 2. Current source fact and required amendment

At the starting commit, `CallableTraversalInvocation` is already one record per
structural occurrence and already carries primitive and protocol identity. Its
candidate field is always emitted as open. SCC construction and EA-3B already
consume closed traversal candidates when present.

The missing authority is therefore upstream candidate flow, not a second call
graph. W1-CM-T must populate exact traversal knowledge before the existing SCC
construction boundary.

The current node-based `CallableValueSite` records and type-oriented
`SemanticFlowTree` are not candidate authority. They cannot distinguish one
shared node reached at two occurrences with different incoming callable
values. W1-CM-T must not reinterpret either structure as if it already proved a
candidate set.

## 3. Published candidate knowledge

Every reachable traversal callback occurrence publishes exactly one result
equivalent to:

```rust
pub enum CallableCandidateKnowledge {
    Closed {
        protocol: CallableEntrySignatureId,
        candidates: Box<[TraversalCandidateArm]>,
    },
    Open {
        protocol: CallableEntrySignatureId,
    },
}

pub struct TraversalCandidateArm {
    pub ordinal: u32,
    pub definition: DefId,
}
```

`DefId` remains snapshot-local query authority. Canonical bytes use the exact
`CanonicalDefinitionIdentity` corresponding to each definition.

`Closed` means that every runtime callback candidate is known. Its candidate
list is nonempty, duplicate-free, and strictly ordered by complete canonical
definition identity. Ordinals are dense `0..candidate_count` in that order.
It is a finite exhaustive upper bound: every possible runtime target is in the
set and no unknown target remains. It need not be minimal when this phase lacks
accepted unreachability authority; an unproved dynamically impossible branch
may conservatively contribute a candidate, but no possible target may be
omitted.

`Open` means that the callable protocol is exact but the concrete candidate set
is not known exhaustively. Open knowledge creates no target declaration or fake
SCC member.

The analysis may use this private state:

```text
NoFlowYet
Closed(nonempty canonical set)
Open
```

`NoFlowYet` is a worklist bottom value only. It is neither unreachability nor an
empty callable set. It may not enter a published record. A reachable callback
left in `NoFlowYet` is a structured analysis failure.

`Closed([])` is invalid in constructors, validation, canonical encoding, and
loading. No current W1-CM authority can prove that a reachable callback
position is uninhabited.

## 4. Separate candidate-flow tree

W1-CM-T uses a dedicated candidate-flow tree. It does not overload semantic
object identity or `SemanticFlowTree::Unknown` with callable-target meaning.

Conceptually:

```text
CandidateFlowTree =
    NonCallable
  | Callable {
        exact protocol,
        NoFlowYet | Closed(nonempty set) | Open
    }
  | Product(ordered child trees)
  | Sum(ordered alternative payload trees)
```

The semantic signature determines whether a position is callable and supplies
its exact protocol. It never supplies a candidate definition. Product
association and component paths remain exact; Unit is one semantic value and
is not confused with an empty candidate set.

Analysis coordinates are occurrence-sensitive:

```text
CandidateFlowCoordinate {
    owner definition,
    exact root-to-node StructuralOccurrenceIndex path,
    exact semantic component path within the value-flow tree
}
```

For the current traversal signatures, the callback is the first component of
the two-field traversal input product. The input component path is part of the
validated flow coordinate. A shared `MonoCatId` reached by two root-to-node
paths is analyzed twice and may publish different dispositions.

Arena IDs may be used in private lookup tables. They are not stable flow
coordinates and do not enter canonical bytes.

## 5. Join algebra

For the same exact protocol:

```text
Closed(A) join Closed(B) = Closed(canonical union(A, B))
Closed(A) join Open      = Open
Open      join Closed(B) = Open
Open      join Open      = Open
NoFlowYet join X         = X
```

The union deduplicates by complete canonical definition identity, never by
`DefId`. Definition identity is complete bytes rather than a digest. Two
definitions with equal complete identity bytes fail earlier as
`DuplicateDefinitionCanonicalIdentity`; union may not collapse them. Only the
final `CallableTopologyFingerprint` is a collision-checked index hint.

Within one materialized snapshot, protocol compatibility means exact
`CallableEntrySignatureId` equality. Joining two callable flows with different
local protocol IDs is a structured error even if their canonical protocol bytes
compare equal. Canonical bytes are stable encoding authority, not permission to
substitute local protocol declarations. Structural normalization across
distinct local IDs would require coordinated changes to current candidate and
EffectAudit validation and is outside W1-CM-T.

Joining callable and noncallable positions at one semantic component is a
malformed-flow error, not Open.

All syntactic arms of `CatCase`, `CatIf`, and `CatSelect` participate in the
join. W1-CM-T owns no witnessed-unreachable authority and therefore cannot
discard an arm. The union never preserves discovery or source-arm order; it
sorts the identities that the independent definition prepass produced. Moving
a generated callable construction to another structural occurrence may
legitimately change that generated definition's identity, so W1-CM-T claims no
general source-arm permutation equivalence.

The lattice is finite: a closed set grows monotonically by canonical union and
may rise once to Open; Open never becomes closed.

## 6. Authoritative flow rules

### 6.1 Closed sources

The following already-authoritative values produce exact singleton candidates:

- `CatCurry`, `CatFix`, and supported `CatUncurry` constructions through their
  exact helper-definition authority;
- a static callable reference through the sealed
  `static_definition_targets` mapping, never through the constant's spelling;
- `CatCurrentClosure` in its validated active helper context; and
- an exact capture or projection whose source flow is already closed.

`CatFix` or `CatUncurry` is a closed singleton only after the frozen base W1-CM
construction and environment validation already accepts it. W1-CM-T does not
add captured `Fix` or captured `Uncurry` support.

`CatIdentity`, `CatCompose`, `CatFanout`, `CatFst`, `CatSnd`, and transparent
`Metadata`/`RcInc` structure propagate or project the exact tree. Structural
branches use the join algebra above.

Capture propagation follows construction-issued capture-source authority and
exact component projections. A bounded monotone worklist may carry a closed
value into a helper capture. Raw `BoundId` order is not capture authority.

### 6.2 Open sources

The following publish Open when their semantic position is callable:

- a definition parameter;
- a capture whose exact callable source cannot be reconstructed;
- any branch containing an open callable arm;
- an invocation result, because W1-CM-T defines no interprocedural closed
  callable-result summary;
- a dynamic dictionary method value when such a value is semantically present;
  the existing source-reachable dynamic-dictionary lifecycle firewall remains
  independently fail-closed; and
- a legal but unsupported propagation form whose exact protocol is available.

A malformed graph, a missing signature where W1-SIG requires one, missing
protocol authority, impossible component path, or protocol contradiction is
rejected. A legal signature-sparse transparent/internal node remains valid when
its exact shape and protocol are derivable from already-sealed structural
authority. W1-CM-T must not strengthen W1-SIG into a requirement that every
internal node carry a side-table signature. Malformation is not silently
converted to Open.

### 6.3 Prohibited inference

Candidates are never inferred from:

- source or definition names;
- constant spelling;
- domain/codomain shape or semantic type similarity alone;
- physical representation, pointer shape, ABI, or layout;
- EffectAudit, UsageLinearityAudit, optimizer results, LIR, or backend behavior.

Semantic signatures may identify and validate the protocol of a callable flow.
They cannot establish its candidate definitions.

### 6.4 Exhaustive MonoCat transfer dispositions

Candidate transfer is exhaustive over the current `MonoCatNode` vocabulary:

| Node | Candidate-flow disposition |
| --- | --- |
| `CatIdentity` | Output is the exact input tree. |
| `CatCompose { outer, inner }` | Analyze `inner` first with the parent input, then analyze `outer` with the inner output. Structural child numbering remains outer `0`, inner `1`; visitation order is not dataflow order. |
| `CatFanout { left, right }` | Analyze both children with the same input; output ordered `Product([left, right])`. |
| `CatFst` / `CatSnd` | Select the exact first/second product child; incompatible input shape is an error. |
| `CatUnit` | Produce signature-consistent noncallable Unit flow. |
| `CatInl` / `CatInr` | Produce ordered `Sum` flow. The selected payload receives the input; every other semantically callable alternative is conservatively Open. |
| `CatCase { left, right }` | Analyze both arms with their corresponding sum payload flow and join their outputs. No arm is dropped merely because analysis did not observe a producer. |
| `CatSelect` / `CatIf` | Analyze the condition for nested consumers, analyze both result arms with the same parent input, and join both outputs. Condition truth is not unreachability authority. |
| `CatPrimitive { OptionMap | VectorMap, .. }` | At each occurrence, extract the first input-product component as callback flow and publish its traversal disposition. The result follows sealed semantic shape; W1-CM-T does not track callable candidates inside a returned collection. |
| Other `CatPrimitive` | Use sealed semantic result shape. A callable result without explicit candidate-producing authority is Open. |
| `CatEvidenceOperation` | Reject; evidence erasure must already have removed it. |
| `CatConstant` | A sealed static-definition target is Closed singleton. A noncallable literal is NonCallable. A legal callable-typed value without exact target authority is Open; spelling is ignored. |
| `CatCurry`, `CatFix`, supported `CatUncurry` | Closed singleton for the exact helper definition after protocol validation. |
| `CatCurrentClosure` | Closed singleton only in the validated current-helper context. |
| `CatEval` | Analyze the closure and every argument with the same parent input for nested traversal consumers. A callable result is Open because this milestone has no interprocedural result-candidate contract. |
| `CatApplyStatic` / `CatTailRec` | Analyze the argument with the parent input where one exists. A callable result is Open because W1-CM-T defines no result-candidate authority. |
| `CatIterate` | Preserve the exact step occurrence authority. `capture_components` counts the flattened logical leaves of the input product, in left-to-right association-preserving order; it does not count immediate product fields or physical machine components. Candidate analysis enters `step` with that exact flattened capture prefix. Every callable leaf in the evolving state suffix is Open unless a separately sealed recurrence summary proves otherwise; W1-CM-T defines no such summary. The exact initial state is not authority for later iterations and cannot make a state-derived callback Closed. Analyze nested traversal consumers against this conservative tree. A callable result without separate authority is Open. No recurrence is resolved here. |
| `CatCaptureAccess` | Resolve the exact capture namespace and component projections as specified below; missing authority is an error. |
| `RcInc` | Preserve the candidate flow of `value`; analyze any cascade for nested consumers but do not treat it as the result. |
| `Drop` | Analyze children for nested consumers; do not propagate ownership-consumed `value` as a callable result. Any callable result demanded by a legal signature is conservatively Open. |
| `Metadata` | Transparently preserve target flow. Metadata text supplies no candidate authority. |

Sum alternatives are ordered by semantic constructor ordinal. W1-CM-T does
not publish a general sum-reachability proof. Alternatives lacking exact value
flow are conservatively shaped from semantic authority, with callable leaves
Open.

Capture selection preserves the two existing source namespaces:

- `LocalLexicalBinder { lexical_ordinal }` selects the exact logical lexical
  environment at that construction occurrence; and
- `CurrentEnvironmentSlot { capture_ordinal }` selects the owner closure's
  capture namespace.

The selected flow then follows the complete component projection path and is
joined into that helper capture slot. A definition-global flattened ordinal
heuristic is prohibited. Capture worklist convergence is validated separately
for every helper slot.

The namespaces are disjoint in resolution as well as encoding. Lexical ordinal
zero is resolved only against the construction occurrence's lexical/parameter
flow; environment ordinal zero is resolved only against the owner closure's
capture flow. Missing environment authority remains `Unknown`/Open where the
phase permits conservative knowledge and otherwise fails closed. Equal numeric
ordinals never authorize cross-namespace substitution.

The current W1-CM-T profile does not publish an occurrence-local candidate-value
binding across a separate generated-helper boundary. A callable capture whose
exact cross-helper value cannot be reconstructed therefore remains Open. This
is an explicit conservative profile, not exact cross-helper candidate recovery;
no candidate is inferred from type, name, or matching capture ordinal.

## 7. Candidate-flow algorithm

The bounded implementation is intraprocedural except for exact
construction-owned capture propagation. It does not solve arbitrary
interprocedural return flow.

The private builder must:

1. collect the existing deterministic structural-occurrence authority;
2. derive protocol and definition canonical identities in a read-only prepass;
3. seed definition inputs, exact constructions, static references, and current
   closure values;
4. propagate candidate-flow trees over exact occurrence coordinates;
5. monotonically join exact capture inputs until the worklist converges;
6. reconstruct the callback component at each traversal occurrence;
7. publish one Closed(nonempty) or Open traversal disposition;
8. add every closed candidate edge to call adjacency;
9. build SCC membership and completeness once from the complete adjacency;
10. encode versioned topology bytes; and
11. independently rerun candidate reconstruction and all derived-index checks
    before publishing `CallableMaterializedMonoCatProgram`.

A node-level memo keyed only by `(DefId, MonoCatId)` is prohibited for candidate
results. Worklist scheduling is deterministic and does not define semantic
order.

## 8. Cycle-safe canonical definition ordering

Closed candidate ordering uses the existing bytes-first
`CanonicalDefinitionIdentity`, but identity derivation must move to a pre-SCC
prepass. At the starting commit those bytes are computed only inside the final
topology encoder, which is too late for multi-candidate ordering before SCC
construction.

The prepass preserves the current identity algorithm byte-for-byte:

- source definitions use declaration identity, kind, parameter count, and
  stable provenance;
- `SourceAnchor::Derived.old_id` remains diagnostic and excluded;
- generated helper identities use canonical owner identity, the existing
  canonical construction-site path selected by the current first-visit identity
  algorithm, construction kind, and canonical protocol identity;
- neither traversal candidates, candidate arm order, call edges, SCC
  membership, nor final topology bytes contribute to a definition identity;
- duplicate complete identity bytes fail closed; and
- generated-origin dependency cycles with no resolvable origin continue to
  fail closed rather than acquiring allocation-order identity.

Definition identity construction checks the definition ceiling before key
derivation and uses a checked deterministic work budget for protocol records,
construction origins, definition visits, and generated-origin resolution.

Both candidate sorting and the final encoder consume the same prepass output.
Independent validation recomputes it. This staging breaks the otherwise
self-referential cycle:

```text
definition identity -> candidate order -> topology bytes
```

There is no reverse dependency from topology bytes to definition identity.
An extraction migration fixture must compare every old in-encoder definition
key with the new prepass key byte-for-byte, including shared-construction
fixtures. W1-CM-T does not change generated-definition identity to use the
complete occurrence set.

## 9. Traversal call and SCC authority

For a closed traversal occurrence owned by `A` with canonical candidates
`C0..Cn`, W1-CM-T adds all edges before SCC construction:

```text
A -> C0
...
A -> Cn
```

An open traversal adds no concrete edge and marks its owning SCC
`ContainsOpenIndirect`.

The required recursion crucible is:

```text
A contains VectorMap(callback C)
C calls A

=> A and C are members of one recursive callable SCC
```

The same rule applies to `OptionMap`.

Traversal kind is stable authority. Introduce or preserve an exact canonical
kind equivalent to:

```rust
pub enum CanonicalTraversalKind {
    OptionMap,
    VectorMap,
}
```

A closed traversal edge must retain that kind and remain distinguishable from
a direct call, `RecursiveCurrent`, an ordinary closed indirect candidate, and a
different traversal kind. EA-3B's current undifferentiated
`ClosedTraversalCandidate` edge is insufficient for the final dependency
tuple. Before EA-3D, EA-3B must rebuild under
`SCC_ENCODING_VERSION = 2`. In every V2 internal or external edge record, the
existing primary call-edge tag `0x04` continues to mean closed traversal
candidate and is followed immediately by one mandatory traversal-kind byte:
`0x01` for OptionMap or `0x02` for VectorMap. The existing optional dispatch-arm
field follows that kind byte. Non-traversal edge tags have no traversal-kind
field. The in-memory edge identity must carry the same exact kind.

W1-CM-T remains the only candidate and call-graph producer. EA-3B canonicalizes
and validates the resulting SCC authority; it does not rediscover candidates.

## 10. Canonical topology encoding

W1-CM-T bumps the callable-topology canonical header from V3 to V4:

```text
LOOM\0CALLABLE_TOPOLOGY\0V4
```

The V4 traversal record encodes, in fixed field order:

1. canonical owner-definition identity;
2. exact structural occurrence path;
3. exact callback component/value-flow context path;
4. canonical traversal-kind tag;
5. canonical callable-protocol identity;
6. explicit Open or Closed tag;
7. for Closed, a nonzero candidate count; and
8. each dense `u32-le` arm ordinal followed by the length-delimited complete
   canonical candidate-definition identity.

Every record, sequence, and byte-string count is `u32-le`. Structural
occurrence and callback component paths contain `u16-le` ordinals.
Traversal-kind tags are `0x01` OptionMap and `0x02` VectorMap. Candidate
disposition tags are `0x00` Open and `0x01` Closed. Closed is followed by a
nonzero `u32-le` arm count. Each stored arm ordinal must equal its zero-based
sequence position; the redundancy is deliberate and independently validated.
Complete identity bytes are `u32-le` length-prefixed.

Candidate arms are strictly increasing by canonical identity. Open records
encode no arm count or candidates. Each complete traversal record is itself
`u32-le` length-delimited in the sorted record sequence. `DefId`, `MonoCatId`,
SCC IDs, allocation order, hash-map iteration, pointers, and physical
identities are excluded.

Complete canonical bytes are authority. The topology fingerprint remains a
collision-checked index hint. The change to V4 is required even though V3 had
an optional candidate field: the producer normalization contract now derives
stronger occurrence-sensitive candidate authority.

Except for the global V4 header and the traversal-record shape/disposition
changes specified above, every non-traversal section retains the V3 field
order, tags, framing, and encoding grammar byte-for-byte. Semantic record
contents may still change when recovered traversal edges legitimately change
call adjacency or SCC membership. For a migration fixture whose independently
reconstructed call/SCC authority is unchanged, the byte comparison must isolate
its deltas to the header and traversal records; it must not silently redesign
unrelated canonical sections.

## 11. Independent validation

Validation must reconstruct, not trust:

- every occurrence and callback component coordinate;
- every candidate-flow source and join;
- protocol agreement;
- closed-set nonemptiness, uniqueness, stable order, and dense ordinals;
- traversal records and kinds;
- call adjacency, SCC membership, recursion, and completeness;
- canonical definition/protocol identities;
- canonical V4 bytes and fingerprint; and
- every derived lookup index.

It must reject stored `Closed([])`, duplicates, reversed stable order,
wrong protocol, missing occurrence, wrong traversal kind, missing/extra edge,
SCC disagreement, open topology with fabricated targets, and digest collision
with unequal complete bytes.

## 12. Deterministic limits and atomic publication

The default physical analysis limits are:

| Resource | Limit |
| --- | ---: |
| Structural occurrences | 65,536 |
| Structural path ordinals materialized across all occurrences | 16,777,216 |
| Occurrence/SCC traversal work steps | 1,048,576 |
| Candidate-flow `(occurrence, component-path)` coordinates | 262,144 |
| Candidate-flow worklist steps | 1,048,576 |
| Candidates in one closed set | 16,384 |
| Candidate memberships stored across all intermediate flow states | 1,048,576 |
| Candidate union insertion attempts | 4,194,304 |
| Total concrete candidate edges | 262,144 |
| Canonical topology bytes | 64 MiB |
| Definitions / SCC construction vertices | 16,384 |
| SCC construction edges | 262,144 |
| Canonical identity derivation work steps | 1,048,576 |
| Candidate/semantic temporary flow-tree lifecycle depth | 256 |
| Capture semantic-flow convergence work steps | 1,048,576 |
| Signature-sparse semantic-flow inference depth | 64 |
| Signature-sparse semantic-flow inference work steps | 1,048,576 |
| Semantic product/sum/callable nesting depth | 256 |
| Semantic shape/identity work steps | 1,048,576 |

All counters and byte arithmetic use checked operations. Limits are compiler
resource policy and do not enter semantic identity. Budget exhaustion is a
structured compiler-analysis diagnostic, never a Loom status or semantic
failure.

Occurrence collection, candidate-tree joins/opening, semantic-flow tree
construction/comparison, candidate propagation, and SCC construction use
stack-safe iterative algorithms. The transaction-local candidate and semantic
flow representations remain recursively owned, so every production constructor,
clone/equality boundary, occurrence-state store, replacement, and merge is
guarded by the 256-level lifecycle ceiling. Their ordinary success and error
destruction paths therefore have bounded native-stack depth. Signature-sparse
`infer_flow` recursion is independently limited to 64 levels and 1,048,576 work
steps. Recursive protocol/object identity encoding is permitted only behind the
checked semantic-depth ceiling and must check that ceiling before each recursive
descent. Structural occurrence counting is an O(1) checked monotone increment,
not a repeated sum over all accumulated paths.
Every path ordinal appended, cloned, or retained consumes the cumulative
structural-path budget, so a deep shared DAG cannot create unbounded quadratic
path storage below the occurrence count. The global membership and
union-insertion counters similarly bound copying and union work across all
intermediate states; the per-set limit alone is insufficient.
Applicable counters and ceilings have deterministic boundary tests. The flow
lifecycle crucible performs construction, clone, equality, join, leaf opening,
occurrence-slot merge/replacement, success destruction, and error destruction
on a 512 KiB thread stack without `ManuallyDrop` or `mem::forget`. A long-chain
graph/SCC test must terminate with valid authority or a structured limit
diagnostic, never a process stack overflow.

No partially populated candidate table, traversal record, call graph, SCC,
index, canonical byte stream, or successor typestate may escape. Failure leaves
the immutable input artifact unchanged.

## 13. Downstream regeneration after W1-CM-T

W1-CM-T intentionally changes upstream topology authority. The following
actions are mandatory before EA-3D. They are downstream regeneration
checkpoints after W1-CM-T publishes; they are not work performed inside
`CallableMaterialization::run`:

| Authority | Required action |
| --- | --- |
| Source graph and W1-SIG semantic signatures | Independently revalidate; no semantic change is expected. |
| Canonical protocol and definition identities | Recompute in the new prepass and require complete-byte equality when source/construction authority is unchanged. |
| W1-CM topology/materialized artifact | Rebuild under V4. |
| EA-1 primitive-local facts | Recompute or independently revalidate; candidate flow does not alter primitive facts. |
| EA-2 structural operational program | Rebuild because it copies exact traversal dispositions. |
| EA-3A call-resolution fixtures | Rerun against the rebuilt topology; no stale local IDs are reusable. |
| EA-3B SCC authority | Rebuild with traversal-kind-aware canonical edges and a bumped SCC encoding contract. |
| EA-3C for traversal/`Iterate`-free programs | Rebuild equations, summaries, manifests, may-failure indexes, readiness, and pending checks from the new EA-2/EA-3B authority. |
| Control-bearing programs | Do not claim standalone EA-3C readiness. Rebuild through EA-2 and EA-3B, then construct the sealed EA-3D-prepared input. The future combined EA-3C/EA-3D transaction creates equations, indexes, readiness, and pending checks. |
| Protocol operational bounds | Do not reuse a raw table across artifacts. The downstream EffectAudit preparation checkpoint constructs a fresh topology-bound snapshot whose records bind local protocol ID, complete canonical protocol identity, and maximum against the exact materialized artifact. |

Artifacts whose versioned encoding changes are rebuilt, not declared
byte-identical. Within the new contract, every rebuilt artifact is
independently reconstructed and compared byte-for-byte. Non-traversal semantic
behavior must remain equivalent; version headers or changed SCC authority may
legitimately change identity bytes.

## 14. Frozen downstream EA-3D preparation contract

The current `Ea3cReadyOperationalProgram` cannot be the universal EA-3D input.
Current EA-3C aborts on both traversal and `Iterate`, its resolved arena has no
deferred-control form, and the ready artifact retains no EA-2 structural tree.
Adding an `open_for_ea3d` accessor would therefore fabricate authority.

This section freezes a downstream EffectAudit integration boundary; it is not
code owned by `CallableMaterialization::run`. The implementation sequence is
split into two separately reviewable checkpoints:

1. W1-CM-T computes and publishes only occurrence flow, traversal candidates,
   call adjacency, SCCs, indexes, and the V4
   `CallableMaterializedMonoCatProgram`.
2. A later EA-3D preparation checkpoint consumes that completed materialized
   artifact, constructs EA-2/EA-3B authority and topology-bound operational
   bounds, performs full-structure routing, and may seal the prepared input.

`CallableMaterialization` must not import, accept, construct, or inspect
`ProtocolOperationalBounds`, EA-2 structure, EA-3B authority,
`Ea3dPreparedOperationalProgram`, or any EA-3D coordinator type.

W1-CM-T freezes this bounded handoff instead:

```text
Traversal/Iterate-free program
    -> Ea3cReadyOperationalProgram
    -> validated EA-3D pass-through
    -> Ea3dReadyOperationalProgram

Program containing Traversal or Iterate
    -> sealed Ea3dPreparedOperationalProgram
    -> atomic EA-3C + EA-3D coordinator
    -> Ea3dReadyOperationalProgram
```

The downstream EffectAudit checkpoint constructs bounds through an
artifact-bound builder created from the exact
`CallableMaterializedMonoCatProgram`. Each insertion accepts one local protocol
ID, the caller's originating complete canonical protocol identity, and the
maximum. It immediately resolves that ID in the bound artifact, compares the
complete supplied and resolved identities byte-for-byte, and only then stores a
sealed `TopologyBoundOperationalBound` containing:

```text
snapshot-local CallableEntrySignatureId
complete CanonicalCallableProtocolIdentity
operational maximum
```

The completed `TopologyBoundOperationalBounds` remains paired with that exact
materialized artifact; a digest alone is never sufficient. Binding happens at
insertion, not by retroactively wrapping a raw table. Existing raw
`ProtocolOperationalBounds` may remain legacy/fixture input, but its public
`new`/`insert` API is not production authority and it cannot enter either
coordinator route. An imported unsealed record is admissible only if it already
carries its originating complete canonical protocol identity, which the bound
builder compares before insertion. No production insertion accepts a bare
snapshot-local ID. A configuration keyed only by canonical identity may be
resolved only when that complete identity selects one unique local protocol in
the bound artifact. This is cross-artifact substitution
protection, not EA-4 proof provenance or a stable semantic identity for the
bound itself. Missing bounds retain the existing maximal-unknown semantics.

`Ea3dPreparedOperationalProgram` is then created only from the exact
materialized artifact and its sealed topology-bound snapshot. Its private
constructor binds:

- the complete W1-CM-T V4 topology authority;
- rebuilt EA-2 structural traversal/iteration coordinates;
- rebuilt traversal-kind-aware EA-3B SCC authority; and
- the sealed topology-bound operational snapshot described above.

The downstream coordinator first builds and validates the complete EA-2 structural
program, then scans every reachable operational occurrence for traversal or
`Iterate`. Only after that complete scan does it route the program. It invokes
the private/refactored EA-3C entry with the same sealed
`TopologyBoundOperationalBounds` only when no such control exists; otherwise
it seals `Ea3dPreparedOperationalProgram` with that snapshot. Today's raw
`RecursiveCallableResolution::resolve(..., &ProtocolOperationalBounds)` cannot
remain a production-authority entry. Catching the first
`TraversalResolutionDeferred` or `IterateResolutionDeferred` error is not
routing authority and is prohibited.

A future public façade may return:

```rust
pub enum Ea3ResolutionOutcome {
    Complete(Ea3cReadyOperationalProgram),
    RequiresControlResolution(Ea3dPreparedOperationalProgram),
}
```

W1-CM-T owns neither route selection nor prepared-input construction. The
separate EffectAudit preparation checkpoint owns those operations but does not
construct `Ea3dReadyOperationalProgram` or resolve traversal/`Iterate`; those
operations remain future EA-3D work.

For the prepared route, EA-3D owns traversal/`Iterate` substitution but invokes
the same private EA-3C equation, dependency, projection, may-failure, and
readiness checks in one atomic transaction. It publishes only after all EA-3C
invariants and all EA-3D control invariants hold. EA-3C's standalone public
transition remains traversal-free and is not redefined as a partial proof.

Neither EA-3D entry accepts `CallResolvedOperationalProgram`, raw
`RecursivelyResolvedOperationalProgram`, raw EA-2 structure, raw SCC records,
or separately caller-supplied topology. EA-3D consumes W1-CM-T candidates and
EA-3B SCCs; it never discovers either.

This is the smallest honest handoff amendment. Redefining EA-3C with unresolved
expression holes would require new projection, manifest, failure-index, and
partial-equation semantics and is rejected for this checkpoint.

## 15. Pending operational-bound checks

`PendingOperationalBoundCheck` is currently an artifact-local witness, not a
stable cross-generation semantic identity. It embeds local summary, bound,
equation-set, and member coordinates. EA-3D may add traversal-derived records.
Within one artifact, EA-3D and EA-3E may not discharge, drop, or weaken an
EA-3C record. EA-4 remains the sole final discharge and sealed-provenance
authority.

Existing records contain snapshot-local summary, bound, equation-set, and
member coordinates. Therefore:

```text
unchanged artifact/pass-through
    -> retain and revalidate the exact records

rebuilt W1-CM/EA authority
    -> supersede the old artifact and independently reconstruct the complete
       pending list from the freshly sealed topology-bound operational snapshot
       and new equation/member authority; copy or trust no old record
```

Recovered traversal edges may merge SCCs and change ordinals. Every new record
must resolve relationally to its new candidate summary, exact topology-bound
record, equation set, and member. Coincidentally equal numeric local IDs across
two builds are neither reuse authority nor a defect. A stronger
cross-generation equality claim requires a future canonical pending-obligation
key and is not made here. EA-4 alone decides whether a record in the current
artifact is discharged.

## 16. Required diagnostics

The implementation must provide structured errors equivalent to:

- reachable callback flow remained `NoFlowYet`;
- empty closed candidate set;
- candidate protocol mismatch;
- callable/noncallable flow mismatch;
- missing occurrence or component path;
- noncanonical, duplicate, or oversized candidate set;
- identity collision with unequal bytes;
- occurrence, structural-path, traversal-work, candidate-coordinate,
  worklist, aggregate-membership, union-insertion, edge, byte, vertex, or SCC
  budget exhaustion;
- independently reconstructed traversal or SCC disagreement; and
- source-reachable dynamic dictionary lifecycle.

The downstream EffectAudit preparation checkpoint additionally reports a
structured topology-bound protocol mismatch when a sealed snapshot is paired
with another artifact or an explicitly imported record's originating complete
canonical protocol identity disagrees with the protocol resolved in the exact
materialized artifact. A bare snapshot-local ID at a production insertion or
coordinator entry is a structured invalid-authority error.

## 17. Required test plan

1. `OptionMap` with an exact Curry callback publishes a closed singleton.
2. `VectorMap` with an exact Curry callback publishes a closed singleton.
3. An exact static callback reference publishes a closed singleton without a
   name lookup.
4. Exact `CurrentClosure` publishes a closed singleton.
5. A closed branch between two callbacks publishes their canonical union.
6. A duplicate candidate on two closed arms is deduplicated.
7. A callable parameter callback is Open.
8. A callable invocation result without closed result-flow authority is Open.
9. A closed/open branch joins to Open.
10. A protocol mismatch is rejected structurally.
11. One traversal node at two structural occurrences produces two independent
    occurrence records.
12. Candidate order follows canonical identity under deliberately reversed
    `DefId` allocation.
13. Arena/noise perturbation preserves V4 bytes, fingerprint, candidate order,
    and SCC membership.
14. Candidate mutation changes V4 bytes; if a test digest collides, complete
    byte comparison rejects the unequal records.
15. `A -> VectorMap(callback C)` plus `C -> A` puts `A` and `C` in one SCC
    before EA-3B.
16. A candidate outside the owner's SCC produces one exact owner-to-candidate
    call edge and distinct owner/candidate SCC membership, which is the exact
    external-edge input relation for downstream EA-3B regeneration.
17. Internal and external candidates form one canonical heterogeneous closed
    set with exact arms.
18. Open traversal creates no target, definition, concrete edge, or fake SCC.
19. Internal `NoFlowYet` cannot publish as `Closed([])`.
20. Every occurrence, structural-path, occurrence/SCC traversal-work,
    candidate-coordinate, worklist, membership, union-insertion, edge, byte,
    vertex, and SCC-edge budget fails transactionally at one over its bound and
    succeeds at the bound where a bounded synthetic fixture is feasible.
21. Candidate-set cardinality exhaustion fails transactionally.
22. Dynamic-dictionary lifecycle remains fail-closed.
23. A production architecture guard rejects name/type/layout/EffectAudit-based
    candidate inference.
24. V3 and V4 are distinguished and V4 independently reconstructs exactly. A
    fixture whose call/SCC authority remains unchanged proves that only the
    header and specified traversal record shape/disposition differ; a fixture
    whose recovered edges change SCCs proves that non-traversal grammar remains
    stable while independently derived record contents change.
25. With source/construction occurrences held fixed, permuting only candidate
    discovery or staging order leaves definition identities and the final
    canonical candidate order unchanged.
26. A traversal nested in `CatIterate.step` keeps an exact capture-sourced
    callback Closed while a callable callback sourced from evolving state is
    Open; the exact initial state cannot close the latter.
27. Extracted definition prepass keys equal the legacy in-encoder keys
    byte-for-byte, including a shared-construction fixture.
28. Distinct local protocol IDs with equal canonical protocol bytes are not
    silently joined or substituted.
29. A legal signature-sparse transparent/internal fixture retains its exact
    structurally derived flow.
30. A Compose fixture proves data flows through `inner` and then `outer` even
    though encoded child ordinals visit outer first.
31. Inl/Inr/Case and unknown sum alternatives follow the conservative sum
    transfer rules without an invented unreachable arm.
32. Equal numeric local/environment capture ordinals remain separate namespaces
    and select occurrence-local flow correctly.
33. A forced topology-fingerprint collision over unequal V4 bytes fails closed
    on complete-byte comparison.
34. A long-chain structural graph and SCC analysis complete iteratively or
    return a structured limit diagnostic without stack overflow.
35. Aggregate candidate memberships and union insertions are bounded even when
    every individual set and coordinate count remains below its own limit.
36. Candidate and semantic flow values clone, compare, join/open, merge, and
    drop normally on a 512 KiB thread stack at the configured lifecycle bound;
    one-over construction fails with the exact structured diagnostic.
37. Signature-sparse semantic-flow inference returns its exact configured depth
    diagnostic before exhausting the bounded test thread's native stack, and a
    shallow production inference fixture succeeds at its exact charged work
    limit and returns `SemanticFlowInferenceWorkBudgetExceeded` one step below.
38. A real converging capture-flow fixture measures charge `N`, succeeds with a
    test limit of `N`, and returns `CaptureFlowWorkBudgetExceeded` with limit
    `N - 1` without publishing partial topology.
39. Capture merge propagates `SemanticShapeDepthExceeded` rather than replacing
    it with `InconsistentCaptureSemanticFlow`.
40. A complete `build_topology` fixture carries elaboration-issued lexical zero
    and environment zero through published construction authority and derives
    their distinct Bool and I64 semantic flows without namespace substitution.

The separate downstream EffectAudit preparation checkpoint must prove that a
complete EA-2 scan constructs sealed prepared inputs for both traversal and
`Iterate` without invoking standalone EA-3C or accepting raw call-resolved
authority. It must preserve the exact EA-2 `Iterate` step, independently
reconstruct pending lists after SCC ordinal changes, and ignore all old pending
records while rejecting every missing, extra, or relationally mismatched stored
record. It must also reject a sealed bounds snapshot constructed for artifact
A when supplied to artifact B if both artifacts reuse the same numeric protocol
ID for different complete canonical protocol identities, and must reject every
raw unbound table or bare-ID insertion at the production preparation entry. A
separate crucible passes artifact A's `(local ID, canonical identity)` record
to artifact B's builder where the numeric ID is reused and requires complete
canonical-identity mismatch rejection.

Future EA-3D acceptance gates, not W1-CM-T exit gates, must prove `Iterate`
recurrence resolution without unrolling or SCC rediscovery, publication of
`Ea3dReadyOperationalProgram`, exact pending-check preservation on the
traversal-free pass-through, and addition (without loss) of traversal-derived
pending checks.

## 18. Explicit exclusions and exit gate

W1-CM-T does not implement EA-3D, `Iterate` operational recurrence, endpoint
facts, EA-3E, EA-4, usage/linearity, representation, ownership, LIR, or backend
work.

The W1-CM-T implementation checkpoint succeeds only when candidate flow and
all CallableMaterialization-derived authority pass the W1-CM-T tests above and
no traversal candidate is inferred outside W1-CM-T. It does not construct an
EffectAudit prepared input. Traversal-kind-aware EA-3B regeneration and the
downstream EffectAudit preparation checkpoint are separately reviewable
successors and must finish before EA-3D. Future EA-3D acceptance gates are not
W1-CM-T exit conditions.

This contract is implemented and frozen at W1-CM-T-R2. The checkpoint stops
before traversal-kind-aware EA-3B V2, EffectAudit preparation/coordinator work,
topology-bound operational bounds, and EA-3D production code. No normative
W1-CM-T decision remains open. Exact private collection types, module placement,
and whether a sealed prepared artifact owns or `Arc`-shares immutable inputs are
nonsemantic implementation details, provided the construction authority and
atomicity rules above remain enforceable.
