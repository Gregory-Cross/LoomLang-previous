# EI73: compact behavioral encoding plan and execution

Current disposition (2026-09-29): R2 accepts the bounded reference-codec and
conditional resource-screen results. [EI74](LOOM_EI74_INTEGRATED_TYPED_VIEW_ACCOUNT.md)
hardens the complete-population predicate within the continuing integrated
descriptor account. This is not a separate EI73 repair/review gate. The
historical report's unknown totals and NOT CLEARED result remain correct and
unchanged. No Rust feasibility or capacity acceptance follows from this review.

## Owner selection and implementation plan

The owner selected EI72's versioned compact graph/SCC encoding recommendation
with “Go for it. plan first then execute.” This clears that representation
choice. Graph meaning, current limits and both unchanged 16,384-owner recipes
remain intact. EI71's separate bounded source review is now accepted. LoomLab
code stays deferred.

Execute the following bounded capacity work in order:

1. Define explicit closed behavioral graph and local-SCC grammars. Preserve all
   call kinds, complete owner/occurrence identities, path distinctions, targets,
   candidate ordinals, open dependencies, SCC relationships and condensation.
   Local identity cannot depend on an unrelated component's table ordinals.
2. Trace the D/P/I3 readers and retained ownership. Select each revised input
   explicitly; no compact payload may masquerade as old V5 bytes or a digest-only
   identity. Reconstruct expected facts independently of stored compact records.
3. Implement an executable reference encoder, decoder and semantic checks.
   Exercise correspondence, completeness, ordering, cross-table substitution,
   local invariance, malformed/reference cases and bounded refusal behavior.
4. Screen both required source recipes. Account complete retained and temporary
   populations, construction, checking, hashing, copies and failure cleanup under
   the existing resource model. Keep component measurements distinct from the
   complete F/D/P/I3 screen. Unknown terms cannot clear the gate.
5. Proceed to the already selected Rust feasibility slice only when the complete
   integrated screen passes. A concrete failed premise stops that candidate;
   neither a smaller codec nor an optimistic selected subtotal supplies headroom.

The primary owns all writes and verification. Independent read-only work covers
the semantic/locality grammar, downstream consumers and remaining F accounting.
Targeted reference controls and preservation checks are the initial verification
profile. Native compile/tests become applicable at the Rust step; all-targets
and all-features need a specific coverage reason, not this planning record.

Source, model, commands and results are retained outside the repository in
`C:\Users\grego\.codex\reviews\Loom\2026-09-29-EI73-COMPACT-BEHAVIOR`.
This plan was recorded before reference implementation. The execution below
implements and checks that reference grammar; no Rust consumer has changed.

## Concrete behavioral grammar

Use a distinct private encoding revision. The executable control has separate
`EI73\0GRAPH_CONTROL\0`, `LOCAL_SCC_CONTROL`, `CONDENSATION_CONTROL`,
`AUTHORITY_CONTROL` and `ITERATION_CONTROL` domains, each followed by byte `1`.
They are control domains, not production Loom identities. Production domains and
their exact mint costs remain part of the integrated implementation account.

This is a specialized closed-table grammar, **not** a reinterpretation of EI53's
generic revision-2 rows. Fixed typed arrays make row roles implicit; each section
has one schema and order. All counts/references are checked little-endian u32;
paths have a u32 component count and u16 components. A complete terminal/capsule
has a u32 byte length followed by exactly that many bytes. Lengths, arithmetic,
population limits and reference bounds must be checked before access/allocation.

The graph body consists of these six counted arrays, in order:

| Array | Row fields | Canonical order / roots |
|---|---|---|
| Owners | Complete owner canonical bytes | Strict byte order; every source-established definition, including isolated owners |
| Open protocols | Complete semantic protocol canonical bytes | Strict byte order; exactly protocols used by open rows |
| Occurrences | Owner ordinal, path, kind:u8, callback option:u8 and optional callback path | Complete resolved owner/path/kind/callback tuple |
| Direct edges | Occurrence ordinal, target-owner ordinal | Complete occurrence then target |
| Candidate edges | Occurrence ordinal, candidate ordinal, target-owner ordinal | Complete occurrence then numeric candidate ordinal then target |
| Open dependencies | Occurrence ordinal, protocol ordinal | Complete occurrence then complete protocol |

References point only to earlier typed arrays; recursive *call graphs* remain
legal and do not create recursive encoding references. Required populations come
from independent source reconstruction, not whichever roots a supplied buffer
happens to contain. Duplicate required records, spare protocol rows and missing
or extra source facts reject. Different source paths to the same target remain
different occurrences. Equal protocols may share one terminal row.

Kinds 1–7 remain static, tail-to-definition, tail-self, current-closure,
ordinary-indirect, option traversal and vector traversal. Kinds 1–5 have no
callback path; 6–7 require it, including a distinct `Some([])` representation.
Kinds 1–4 require exactly one direct edge. Tail-to-definition differs from its
source owner; self/current targets equal their source. Kinds 5–7 require either
a nonempty closed candidate population or exactly one open dependency. Candidate
ordinals are dense and follow the canonical unique target-owner sequence.
The current-closure producer premise remains an independent source check.

Each **local SCC capsule** contains the same six arrays restricted to that SCC's
source occurrences and dependencies, then a counted sequence of member-owner
ordinals. Its owner dictionary is exactly members plus external target owners.
No occurrence is owned outside its members. Member order is complete owner-byte
order, supplying dense local member coordinates.

Internal/external classification, source/target member coordinates, call kind,
candidate-option presence, open kind and completeness are recovered exactly from
these checked facts. External target entry is **0**, as in the pinned producer;
a future nonzero entry needs a new schema. Omitting redundant wire fields does
not permit an old retained redundant field to disagree with the reconstructed
value. This recovers legacy field content, not the old reference-array byte
ordering or identity bytes. `Closed` means the local open population is empty. Full checking must also
prove the partition is the actual maximal SCC partition, not merely a collection
of structurally valid local tables.

Local capsules contain no whole-graph ordinal, graph root, target-SCC identity,
condensation, entry mode, usage/profile, readiness or validation projection.
Adding an unrelated lower-sorted component therefore cannot change an existing
local SCC identity. Incoming edges do not become part of their target's local
identity. Behavior-identical Baseline/Initializer selections cannot acquire a
new behavior dependency merely through the encoding header.

After sorting complete local capsule bytes, their positions supply global SCC
ranks. Condensation encodes component count, sorted unique caller/callee pairs,
and the deterministic callee-first sequence with smallest-ready-rank tie breaking.
The authority capsule frames the complete graph, counted complete local capsules,
and complete condensation. It retains a separately identifiable condensation
capsule; removing that surviving mint is not assumed by the length ledger.

Iterate remains a separate counted behavior population: complete owner, path,
and capture-components:u16. It is not another call kind or SCC edge. Calls inside
its step still contribute their actual occurrences through source reconstruction.

Owner/protocol terminals in production must validate their existing namespaces,
schemas and independent source association. The Python controls deliberately use
opaque complete terminal bytes, including synthetic width-correct large owners.
They do not implement source acquisition, namespace validation, current-closure
admission or a new production closed-multi-candidate result. Those remain native
obligations; the model is not evidence clearing I3-D coverage limitations.

## Consumer and ownership mapping

The source-bound trace resolves the following named consumers. It is a bounded
dependency map, not a claim that a search alone exhausted every repository caller.
All relied source hashes are in the external control reports.

| Layer | Concrete affected paths / operations | Required successor behavior |
|---|---|---|
| D producer | `i2b_prospective_topology.rs`: `derive_graph_identity_observed`, `derive_scc_authority_observed`, core families 16–18, owner-to-SCC index kind 8, independent SCC validation and reconstruction witness | Explicit old/new input selection; complete source-derived fields and rank mapping; preserve common core in both Eligible and Blocked outcomes |
| P projection/checker | `i2p_private_candidate.rs`: `project_scc_records`, `behavior_payload`, index sections 7/8, `validate_scc_projection`, independent reconstruction | Resolve complete bound content; old zipped order cannot silently pair a new row with an unrelated old rank; keep behavior and validation dependencies separate |
| I3 entrance | `i3a_entry.rs::check` / `indexes`, `i3a_legacy.rs::reconstruct`, `i3a_private_adapter.rs::prepare` | Select explicit revision; rebuild expected relationships and nested inputs; old branch still consumes old bytes, new branch cannot masquerade as them |
| Ownership | D's predecessor construction; `CheckedDResult::consume`; P's `drop(inputs)` before consumption | D owns the exact complete F closure by checked move/strong handles; no selector borrowing destroyed F data; both failure custody and successful lifetime are covered |

The current byte consumers do not inherently require a separately allocated old
SCC buffer in a new branch. A checked bound view is possible, but every requested
flat export, copy and comparison must be explicit and charged. Strong internal
handles do not change ordinary deep-`Clone` semantics. Independent sessions remain
independent. I3's outer V3 framing can remain unchanged while its nested and final
bytes change; no old acceptance or byte-stability claim transfers automatically.

## Executed controls and sizes

`compact_behavior.py` implements the encoder, strict decoder, local projection,
iterative Kosaraju producer, iterative Tarjan partition checker and complete
expected-source comparison. Structural decoding alone grants no SCC authority.
`controls.py` passes **51 named controls** in normal Python, `-O` and `-OO`.
All modes have identical semantic results, sizes and byte hashes.

The controls include all seven modeled kinds; nonempty candidate/open
exclusivity; dense ordinals; callback and target distinctions; malformed lengths,
versions, references and populations; coherent wrong-target and wrong-local
content; exact condensation; disconnected/incoming-edge locality; and separate
Iterate encoding. A third, transitive-closure oracle checks both SCC algorithms
on all **512 three-owner directed graphs**; a set-selection oracle checks ordering.
The large cycle exposed a tuple-membership quadratic scan during inspection; the
final implementation builds a membership set once. Neither graph algorithm uses
recursion proportional to source size.

Exact/one-short byte controls enumerate operands independently of event totals.
They distinguish final buffer-copy refusal, final u32 decode refusal and child
copy refusal after an earlier read/length debit. Earlier expenditure remains;
denial is sticky and the original immutable subject can be retried. This narrow
meter counts codec visits/copies, not all compiler comparisons, allocation,
hashing, destruction, family guards or live-record reservations.

Both unchanged *population recipes* were modeled at 16,384 owners. The native
fixtures remain unexecuted and retain their historical endpoint. The fixed-width
models use 125-byte distinct owners, empty root occurrence paths and no Iterate.

| Encoded component, bytes | Chain | Cycle |
|---|---:|---:|
| Graph | 2,408,474 | 2,408,492 |
| All local SCC capsules | 5,439,341 | 2,474,036 |
| Condensation | 196,639 | 43 |
| Whole SCC authority | 8,110,026 | 4,882,611 |
| Preserved old occurrence/direct-edge mint lengths | 8,584,692 | 8,585,216 |
| Selected graph-family total | **24,739,172** | **18,350,398** |

For comparison, EI72's same selected old graph family was 48,298,036 / 41,353,636
bytes. This is a representation-size comparison using control domains, not a
measured Rust saving, total route cost or production mint allocation. The model
continues to account for the surviving old occurrence/edge identities separately;
it has not silently removed them.

## Resource disposition and the next implementation boundary

**The integrated resource screen is NOT CLEARED.** `resource_screen.py` verifies
the source/control bindings, parses all sixteen live P limits and records unknown
totals as null. It cannot turn a partial subtotal into a positive result. Its
five gate controls distinguish unknown counter/reservation, one-over limits and
an exact allowance. Pre-F admission reservation remains separately required.

The known F subset, including its retained mint/hash/domain/collision reads and
B's six child appends, is 63,045,758 reads and 38,813,858 single-emission output
bytes. Preserving current D occurrence/edge mints adds 949 reads and 524 output
bytes per call. Thus the fixed selected F-plus-D-leaf subset is 78,593,225 /
78,594,174 reads for chain/cycle. These are lower subsets, not whole-route totals.

There is also a concrete **conditional schedule rejection**. Combine that fixed
subset with the reference's flat-capsule copy/decode visits and one separate
complete-buffer hash per new graph/SCC/condensation/authority mint. The chain
already uses 125,090,514 reads. One additional separate read of each retained B
requirement adds 16,384 × 1,077 = 17,645,568, reaching **142,736,082**, or
**8,518,354 above** the unchanged 134,217,728 ceiling, before other work.

The B width is independently enumerated: 37 domain bytes, six u64-framed children
of widths 170/39/218/99/365/91, rule byte, six policy/lifetime bytes, two absent
option bytes and disposition byte. This rejection fixes the flat-copy/decoder
schedule and the extra B scan. It is **not a lower bound on every permitted typed
view**, not a proof that both compact routes fail, and not authority to raise limits.

Continue with the already selected constructor-checked descriptor/typed-view
schedule instead of installing the rejected flat schedule. For B, bind the exact
immutable canonical owner and every framed segment to its checked child/field.
Independently reconstruct expected typed fields, ordered relationships, owner and
producer links. Remove duplicate `canonical_bytes` storage or an extra parent
rehash only when this binding proves stored-byte correspondence throughout its
lifetime. A digest or unbound descriptor is insufficient. Remaining complete
child/descriptor comparisons, collision distinctions and handle costs are real
operations; they are not zero merely because a parent scan is removed.

The remaining integrated ledger is finite and explicit:

| Schedule | Still required before Rust |
|---|---|
| F author/checker | Remaining source/semantic visits, two A roots, exact leaf/aggregate lifetimes, B/C relationships and C V2 when reached, independent descriptor comparisons, producer readiness |
| D common | Exact profile/registry/argument/application/outcome/census/cross schemas and all nineteen family populations; predecessor ownership; graph mint/domain/collision operations and ordering |
| D tails | Common + actual Eligible **or** Blocked, each index/readiness/witness; author and independent operations separately; max of tails for domain bounds |
| P/I3 | Exact-source, binding, behavior and validation fields/exports, normalized indexes, raw-source and V4 checks, nested I3 inputs |
| Reservation | Retained/reference cells and temporary sort/graph/descriptor/hash state at every success/rejection prefix; revised pre-F receipt/accounting agreement |

No quota reset, session split, source reduction, omitted family guard or phantom
expected mint is selected. This completes the behavioral reference increment and
rejects the specified flat execution schedule. It does not finish EI53's full
production-schema/accounting work or justify beginning the Rust feasibility patch.

## Verification scope and preservation

The controls bind eleven source/contract files to the 954-file pre-edit inventory.
Only this audit, the live roadmap and EI72's appended owner-selection note change
in the repository. All compiler source, Cargo.lock, tracked authority contracts,
HEAD and real index are preserved. External scripts/reports/logs contain the
reproducible reference implementation and ledger; initial control output is kept
separately from the final source-bound results.

Native compilation/tests, all-targets, all-features, Kani, Verus and physical
performance/capacity measurements are **NOT RUN** for this model/documentation
increment. No native compiler change exists to test. EI71's bounded source review
is now accepted separately; no I3-D/E completion, capacity acceptance, LoomLab execution, commit,
push or publication follows.
