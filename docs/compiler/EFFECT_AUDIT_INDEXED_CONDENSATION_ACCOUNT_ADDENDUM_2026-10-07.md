# EffectAudit indexed condensation account addendum, 2026-10-07

**SOURCE:** the owner approved the bounded indexed scheduler on October 7, 2026,
22:37:51 CT. The [decision record](../roadmaps/LOOM_G2_INDEXED_SCHEDULER_DECISION_2026-10-07.md)
binds the exact answer and the two independent paper reviews. **PROPOSED:** this
document is the reviewed-design companion for the implementation and its required
verification; it records no completed implementation, native pass or capacity result.

## 1. Relationship to installed contracts

SOURCE: this is an operation-account successor for the condensation scheduling
block of `src/compiler/effect_resolution/completed_behavior.rs`, not a new limit
selection. It preserves the following inputs byte-for-byte:

| Input | SHA-256 |
| --- | --- |
| `docs/compiler/EFFECT_AUDIT_EA4_FINALIZATION.md` | `1750c617cc16d569175a6b65975e03ee542ee99aad93d7d0e00b7ea81c2bdd42` |
| `docs/compiler/EFFECT_AUDIT_EA3_PREPARATION_AND_ROUTING.md` | `1d5306104ae68372e9dd3723498c169d997869b381d790092dbc4c84ef861756` |
| `docs/compiler/EFFECT_AUDIT_G2_LIMITS_ADDENDUM_2026-10-07.md` | `a93c590a7a55397c01f130fae3a850625b1fead7875ed12f5a6a2dcec6fdece4` |
| `docs/roadmaps/LOOM_G2_TARGET_LIMITS_DECISION_2026-10-07.md` | `b4aa3f8c546a9178bf3edd8d9fb28290101cd9ff75fa187be838e3851aecc4a7` |

The EA-4 contract's dependency-first decomposition, complete encodings, independent
reconstruction, checked resource guards and 512 KiB lifecycle obligation remain.
The numerical G2 addendum remains the source of its selected ceilings. Its original
exclusion of algorithm/account changes is historical scope, not authority for this
successor: the separate October 7 scheduler approval supplies that authority.

PROPOSED: only actual scheduling operations and their charges change. No accounting
is transferred to another meter, pooled, reset, waived or deduplicated. All seventeen
shared/native B resource indexes, active ceilings, source/edge populations, identity
grammars, full-byte checks, independent passes and public signatures remain. The
retained rank/index workspace is invocation-local; it is never a persistent cache
or a separately trusted authority. The writer binds the concrete patch subject and
rechecks the reviewed inputs before applying it.

## 2. Exact schedule and workspace

SOURCE: at the scheduler entrance, SCC discovery, sorted member lists and the
distinct inter-SCC dependency pairs already exist. Let `C` be the raw component
count and `D` the number of those distinct pairs. A pair `(from, to)` means **from
depends on to**. Intra-SCC edges do not enter this population. Distinct semantic
edges remain distinct in the canonical records even when they yield one readiness
pair; an exact duplicate semantic edge retains its earlier rejection.

PROPOSED: use these six `u32` buffers, with reservations in this order:

| Buffer | Requested cells | Lifetime/use |
| --- | ---: | --- |
| schedule | C | Returned to unchanged component emission |
| work | C | Rank-sort IDs, then CSR cursors, then ready min-heap; one allocation |
| priority | C | Exact total-order rank indexed by raw component ID |
| remaining | C | Number of not-yet-emitted dependencies |
| offsets | C+1 | CSR row boundaries |
| users | D | Dependents grouped by their dependency |

For `C > 0`, initialize every buffer except schedule. Use the existing fallible
`Backend::buffer`, `Sequence::push/pop` and `Backend::swap`. No ordinary unmetered
`Vec`, nested per-component vectors, infallible comparator, recursive helper or
`BinaryHeap` substitutes for these operations. Check `C`, `D`, `C+1`, narrowing,
products, offsets, cursors and heap index arithmetic before their effects. For
`C = 0`, require `D = 0` and construct only the empty schedule.

PROPOSED algorithm:

1. Sort `work = 0..C` with a scheduler-local fallible iterative heapsort using
   the existing sorter policy. A representative is exactly
   `source.vertex(order[raw[c].members[0]])`; it is not a newly chosen member.
   Read both representatives through the metered source reader, compare the
   eight little-endian length bytes lexicographically, then the complete key
   bytes only if those frames agree. On complete equality compare raw IDs.
   Thus length 256 precedes length 1. Numeric length, plain vertex rank, display
   name and fingerprint ordering are invalid substitutes.
2. Assign a unique numeric `priority` in that exact order. Checked production
   sources have distinct representatives. The raw-ID tie still reproduces the
   old helper's strict-Less choice on abstract equal-key inputs; it is not new
   serialized authority.
3. For each distinct pair, increment `remaining[from]` and `offsets[to+1]`.
   Prefix-sum offsets and require the terminal offset to equal `D`.
4. Reuse work cells as row cursors. Visit pairs in their existing sorted order,
   write `from` in the row for `to`, check each row bound and each final cursor.
   Each row is in ascending `from` order. Do not reverse it just because final
   schedule bytes would still agree.
5. Perform exactly `C` fallible pops to empty work's length while retaining its
   capacity and cleanup reservation. Reuse it as the ready heap. In raw-ID
   order, enqueue components with zero remaining dependencies.
6. Charge each schedule guard, including the final successful guard. If the
   schedule is incomplete, remove the minimum of the **current** ready set and
   append it. Drain just that component's user row; require positive counts,
   decrement once per pair, and enqueue only on the unique `1 -> 0` transition.
   Newly ready components compete immediately with the remaining heap. Do not
   finish an old ready batch before considering them.
7. An empty heap before completion yields `SemanticError::DependencyOrder`.
   No rescue scan, forced cycle member or retry after a denied operation is
   part of this account.

PROPOSED heap policy: push appends and compares/swaps upward only on Less. Pop
swaps root with last when length exceeds one, performs one fallible pop, then
sifts down if nonempty, selecting the smaller child and swapping only on Less.
Charge every iteration, including root/no-child/no-swap terminal checks. Heap
comparisons read numeric priorities only. The local rank sort returns the kernel's
combined semantic/backend error type; it must not erase comparator semantic errors
to fit the existing generic sorter's narrower error signature.

INFERENCE: remaining counts and the reverse rows maintain exactly the old eligible
set after every emitted prefix. Exact priorities select the old minimum, including
the abstract tie. Induction gives the same schedule on successful executions.
The immutable checked native/private sources support this argument; an arbitrary
trait implementation that changes keys between reads does not. Rebuild the index
and ranks for every independent construction, validation and retry.

## 3. Logical operation account

PROPOSED: charge `Backend::charge(SccWork, 1)` immediately before each event below.
Each per-item row is charged per visited item. No row hides a variable-length
traversal, key comparison, allocation or copy. Backend operations retain their
separate fallible charges.

| Event | Count on successful C > 0 execution |
| --- | ---: |
| Entry and checked population inspection | 1 |
| Buffer constructions, including zero-length users | 6 |
| Scalar initialization pushes | 4C+D+1 |
| Framed representative comparisons | Q |
| Rank assignments | C |
| Dependency count pass | D |
| Offset prefix pass, including final-total check | C |
| Cursor reuse assignments | C |
| User fill and checked cursor advance | D |
| Completed-row checks | C |
| Cursor-reuse pops | C |
| Initial-ready inspections | C |
| Schedule guards, including final guard | C+1 |
| Heap push/pop entries, including output append in its round | 2C |
| Heap iterations, including terminal checks | B |
| Numeric heap comparisons | N |
| Dependency drains | D |

Here `Q`, `B` and `N` are actual event counts under the specified policies. They
are not capacities. The exact successful marginal scheduler work is:

```text
Snew = 9 + 13C + 4D + Q + B + N       (C > 0)
Snew = 2                            (C = D = 0)
```

SOURCE/INFERENCE: the predecessor block charges `Sold = C + C*C + Vdep`, with
`Vdep` the dependency-loop iterations actually visited. Its key comparisons also
incur the private backend's physical work. Removed scans are not charged as though
they still execute. All work outside this scheduling block remains at its existing
site. Cyclic, malformed or refused invocations pay their accepted prefix; the
successful formula is not applied to them.

## 4. Physical account, storage and refusal prefixes

SOURCE: native V4 has fallible buffer allocation but no private physical byte-read
or live-memory meter. Its `SccWork` contributes to `AggregateWork`; an independent
replica also checks the owner's remaining `ReconstructionWork` before committing
its debit. Requested payload is not a native live-memory measurement.

PROPOSED, using the current private V5 adapter, for successful `C > 0`:

| Physical coordinate | Marginal scheduler demand |
| --- | --- |
| VISIT | `Snew + 6C + D + 1 + 2Q` |
| COMPARE | `16Q + X` |
| LOOKUP | `N + Qtie` |
| WRITE | `8 * (Wsort + Wheap)` |
| GRAPH | `2C` |
| CLEANUP | `5 + [D > 0]` |
| READ | 0 new scheduler canonical-byte READ under these adapters |

`X` sums both complete key lengths when the eight-byte length frames agree; it is
not a count only to the first different byte. `Qtie` counts equal complete-key
comparisons and is zero for valid checked representatives. `Wsort` and `Wheap`
count backend swaps, including extraction swaps. Logical scalar visits do not
invent a new physical byte-write API for raw indexed assignments. This convention
does not claim to meter every machine load/store.

SOURCE/PROPOSED: the seven coordinates sum once into combined work and every
applicable behavior window; requested live bytes are separate. The independent
lane enters both its applicable windows without duplicating the physical debit.
The empty helper has VISIT 2 and no new payload/cleanup/other physical demand;
pre-existing scope/source/predecessor storage still exists.

PROPOSED requested payload, using four-byte `u32` cells:

```text
Maximum local overlap, including output: 20C + 4D + 4
Workspace alone:                        16C + 4D + 4
Output retained after helper return:     4C
Predecessor done + schedule payload:     5C
Local maximum increase:                 15C + 4D + 4
```

These positive-C formulas exclude allocator excess, headers and OS memory. Drop
all five workspace buffers before the unchanged CondensationOrdering checkpoint
and before emission. Keep the output's existing lifetime. Work's sort/cursor/heap
uses share one reservation: a second allocation, hidden copy or capacity growth
violates this account. Retained source, SCC/member/order/adjacency/dependency
buffers and the caller's predecessor/first completion retain their real overlap.
No whole-route peak reduction follows from these local formulas.

**PROPOSED, B96-1 incorporated:** every physical exact/one-short ceiling includes
its independently enumerated pre-operation prefix, even in helper-only controls.
Opening a new behavior window does not reset cumulative physical combined work,
cleanup or live storage. Root construction alone prepays VISIT 1 and CLEANUP 1;
actual fixture setup can add more. These minima do not close the fixture's prefix.

The hand-counted helper with keys `[c,b,a]`, pair `(0,1)` and schedule `[2,1,0]`
has `Q=3`, `B=5`, `N=1`, `Wsort=3`, `Wheap=2`, hence SccWork 61, physical
coordinates `(87,54,1,40,6,6,0)` in the table's order, combined work 194 and
requested payload 68. These are **marginal**, not whole-Scope limits:

| Selected boundary | Exact / one short |
| --- | --- |
| Cumulative combined work | `P_combined+194` / `P_combined+193` |
| Fresh, otherwise empty behavior window only | `194` / `193` |
| Total live payload for the three-node helper | `P_live+68` / `P_live+67` |
| One positive scalar reservation's cleanup | `P_cleanup+1` / `P_cleanup` |
| That reservation's live payload | `P_live+4` / `P_live+3` |

Each `P` is the actual prefix for that coordinate at the chosen boundary, not a
shared constant or a counter replayed from the implementation under test. Other
guards must allow the intended operation to be reached. The writer completes
GSI-R11's native/independent/aggregate/private-window prefix ledgers before claiming
their integrated exact/one-short controls. No full owning limit is supplied by the
helper's 61 or 194.

PROPOSED: denied charges, comparisons, reservations, pushes, pops and swaps return
immediately without their effects or later fallback/checkpoint/publication. Earlier
accepted work and mutations remain. In particular, a denied pop after a successful
root/last swap preserves the state at that pop, not before extraction; failed later
physical authorization does not refund an earlier accepted logical reserve charge.
Dropping scratch releases live reservations only, not spent work or prepaid cleanup.
Native failure consumes/drops the owner and returns an error; private B returns its
immediate predecessor with spent Budget. Preserve both existing custody contracts.

## 5. Reconstructions, equality and readiness exceptions

SOURCE, at the reviewed source: one successful inspected native finalization
reaches six shared-kernel invocations: two in B preparation, two in the immediate
B validation, and two in final publication validation. Private B-to-C reaches two
in B construction/check and one further independent reconstruction in C. Later
validations/retries can invoke them again. This is a caller census, not six charges
into one retained owner or nine invocations in a single route.

PROPOSED: preserve every invocation, its complete source acquisition, comparison
and existing meter/window. Fresh writer bindings include private
`i3c_publication.rs`, whose direct completion call the original short source map
omitted (C119-I1). No independent index is borrowed from the first result.

INFERENCE: with nonscheduler contributions fixed on the same successful native
source, let `deltaS = Snew - Sold`. Retained B SccWork changes by `deltaS`, imported
independent ReconstructionWork by `deltaS`, and B AggregateWork by `2*deltaS`.
Native C's ordinary AggregateWork stays equal; WholeEa4AggregateWork changes by
`2*deltaS`. That whole coordinate is excluded from C's ordinary aggregate, so it
is not charged twice. This is not a private-work or total-CPU formula: private
comparisons, swaps, cleanup, physical windows and C's independent reconstruction
have their own changed account.

INFERENCE/PROPOSED: conditional on successful old/new execution within each actual
encoding profile, compare complete schedules, schemas, components, members,
references, manifests, summaries, identities, entry maps and final program/evidence
bytes. Their encoders and canonical inputs remain unchanged. Native B's structural
readiness remains equal. Raw V4 and V5 encodings need not equal each other; retain
their independently acquired fifteen-channel operational comparison separately.

SOURCE/PROPOSED, C119 readiness clarification: native C's readiness encoder keeps
its existing grammar. In its 128-byte trailer only the following eight-byte chunks
may differ under the stated unchanged-source/account-only premise:

| Field | Offset from trailer start |
| --- | ---: |
| `counts[11]`, whole EA-4 work | 88 |
| `work[1]`, B stage work | 104 |
| `work[3]`, whole EA-4 work | 120 |

The prefix, other counts, A work, ordinary C work and trailer width stay equal.
These are permitted differences, not a requirement that every subject's totals
change. Independently reconstruct the new values; do not mask other byte changes.

SOURCE/PROPOSED, C119-I2: private C instead retains inline typed readiness with no
final-readiness canonical encoder. Its `counts[11]` and `work[1..=3]` may change,
including C work because its fresh B reconstruction is charged in C's scope.
`work[0]` and other structural counts remain equal. Its completed authority bytes
exclude those fields. Whole-owner old/new readiness equality is not promised.

## 6. Required verification and reviewed notes

PROPOSED: every compiler control below is **NOT RUN in this document**. Bind the
exact names, nonzero selections, source/path byte widths, configuration, default
tables and executable in the writer's targeted profile. Use a test-only exact
predecessor scheduler oracle; production has one scheduler and no selection switch.

- Retain GSI-01..13 and GSI-R0..12 from the sealed specification: full within-profile
  bytes, LE-framed ordering, helper ties versus duplicate-source rejection, parallel
  edges, insertion perturbations, chain/SCC/disconnected/dense/branching populations,
  malformed cyclic helpers, owning failure/custody/retry paths and shared-kernel
  512 KiB lifecycle. Historical synthetic stack tests alone do not exercise the
  new shared scheduler. Select existing native/private B and publication regressions
  and the actual `forward_call` operational comparison.
- **C119-1:** pin a branching fixture's CSR fill/drain and ready-heap trace, a
  rank-sort trace beyond the three-node hand ledger, and the reservation/capacity
  identity across all three work-buffer uses. Schedule equality and D drains alone
  do not fix the work trace. The review's keys `[a,b,c,d,e,f]` and pairs
  `[(0,1),(0,3),(2,1),(4,1),(4,3),(5,0),(5,2),(5,4)]` have the same schedule
  `[1,2,3,0,4,5]` with reversed rows, but different heap iteration/swap counts.
- **C119-2:** inject comparator-returned `Semantic(Overflow)` and a distinct
  Backend refusal through the actual new local sorter after a known accepted
  prefix. Require the combined tag before adapter mapping and no later compare,
  swap or fallback. Reach a selected denied `Sequence::push`; require no append,
  unchanged length/cells at that operation, and preserved earlier expenditure.
  Use bounded injections, not impossible giant allocations. Select rank-sort and
  ready-heap swaps separately.
- **C119-3:** locate the full readiness/per-stage assertions before editing the
  patch. Existing publication-child tests may be selected unchanged; behavior
  sibling tests cannot access publication-private fields. If new child tests or
  a `cfg(test)` accessor are necessary, name and independently review that exact
  test-only scope extension before editing. This document does not expand the
  production API or silently add a fifth production edit.
- **B96-1:** use the cumulative `P+g` operands in section 4, separately reaching
  combined, local-window, cleanup and live boundaries. Add the independent owning
  prefixes; a marginal helper figure is not a literal total-Scope ceiling.

PROPOSED: the writer measures unchanged G2 sources K=1,2,4 plus each of K=6,7,8,9,10
(small controls plus the owner's K=6..10 range), with complete owner/independent/whole work,
relevant private windows, requested live overlap, OS memory and elapsed time.
Keep K10's historical SccWork refusal. Its successor may pass or refuse at a new
coordinate; record what actually occurs. A new refusal of previously passing
K6/K9 under unchanged defaults stops the implementation claim. Do not raise a cap,
alter a source/path for headroom, omit a control or fabricate a controller.

INFERENCE: after distinct pairs exist, index/drain work is O(C+D), rank and heap
operations O(C log C), and exact rank-key comparisons at most O(C log C*(L+1))
for maximum representative length L. Workspace is O(C+D). Small cases can cost
more and can refuse earlier; successful byte equivalence is not equal admission
at every custom limit. No wall-time gain, full-route fit, controller coverage,
identity-amplification repair or parked large-route completion follows on paper.

## 7. Bound source references

SOURCE: the spec and reviews bind `551e7725f30036d328146a67d4d4d1621ca064a1`.
The relied scheduler, adapter, publication and contract bytes were rechecked live
at `55c23b64f6bc066ebfa97dc39a88d450146c0436`; they match those reviewed inputs.
Line locators below refer to those pre-patch bytes, not future shifted lines.

| Repository-relative path | Relevant locators |
| --- | --- |
| `src/compiler/effect_resolution/completed_behavior.rs` | 328-367 sort policy; 568-580 framing; 834-843 duplicate coordinates; 1075-1161 pairs and predecessor scheduler; 1178-1474 emission |
| `src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior.rs` | 478-580 replica meter; 661-731 preparation/validation; 2985-3043 structural readiness |
| `src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior/shared_adapter.rs` | 130-171 immutable source; 220-347 buffers, comparisons and errors; 661-662 shared entry |
| `src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization/behavior/publication.rs` | 112-146 aggregate rule; 375-443 callers; 907-980 readiness trailer; 1048 B revalidation |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i3c_behavior.rs` | 89-160 backend; 464-547 windows, independent completion and custody |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i3a_meter.rs` | 286-394 root construction, with VISIT/CLEANUP at 324-325 and 371-372; 467-680 cumulative charges/windows; 735-750 comparisons; 772-887 and 1054-1062 allocation/drop |
| `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i3c_publication.rs` | 92-129 typed readiness; 310-443 and 638-672 authority; 1031-1033 whole count; 1191-1194 independent completion |

The companion decision records the specification/review seals. Later implementation
receipts must bind their own source; these locators and old paper checks are not
native verification of a changed tree. The existing status page, historical G2/K10
records, contract pins and suite/route/manifest inputs are outside this addition.
