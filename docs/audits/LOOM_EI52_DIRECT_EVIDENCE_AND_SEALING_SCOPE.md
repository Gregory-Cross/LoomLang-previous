# EI52: direct evidence and authoritative sealing scope

Status: **amended representation proposal; Rust feasibility remains on hold**.
**EI53 follow-through:** the supplied EI52 reviews now select this expanded
scope for concrete finalization. [The projection-table contract prototype](LOOM_EI53_PROJECTION_TABLE_CONTRACT.md)
records the canonical sharing rules, consumer/version obligations and explicit
descriptor/reservation accounting. Its finite controls are not the still-open
complete positive screen. The historical request for scope selection below is
superseded; no repeated owner decision or negative-bound-only review is needed.
The supplied EI51 reviews are adopted as corrections to the proposal, not as
acceptance of a new encoding. This investigation binds EI51 source inventory
`bb280a12f8c1c8133fca8c0330d9697201a7801c9463bf32f7d34753bf3242c4`.
Rust, frozen contracts, accepted checkpoints and all limits remain unchanged.

## 1. Disposition

Retain [EI51's SCC-index normalization and independent-checking direction](LOOM_EI51_NORMALIZED_INDEX_AND_VALIDATION_SUCCESSOR.md),
but withdraw its unconditional preservation of the direct evidence, complete
core and relying outer identity bytes. Shorter storage is not shorter canonical
encoding. Nor does removing expected-result mints remove authoritative mints.

I agree with both reviews. One further source screen below shows that **direct
evidence compaction alone is also insufficient**, even after allowing it zero
cost. The owning decision must address aggregate/predecessor sealing as well.
This is not permission to split sessions, change a quota or revise graph meaning.
Do not run the previously proposed Rust slice with premises already refuted here.

EI49's lookup acceptance and the earlier EI22/EI33/EI35/EI44/EI46/EI47/EI48
scopes remain closed. The real large-source observation still ends in F at the
EI49 output refusal. None of the following conditional bounds is a new runtime
endpoint or a claim that the first actual refusal would occur at that site.

## 2. Three newly reviewed direct-evidence bounds

On the selected successful static-call branch, count only explicitly selected
occurrences of the target's 125-byte owner identity:

| Constructed identity | Owner occurrences |
|---|---:|
| Declaration producer / declaration bridge | 1 / 2 |
| Code target / static invocation subject | 4 / 4 |
| Application / direct request / producer census | 8 / 8 / 8 |
| Successful outcome / usage relation | 24 / 32 |
| Total across the nine distinct mint calls | **91** |
| One core-family-8 row | **72** |
| Direct cross-relation / complete edge-keyed index-kind-7 row | **65 / 66** |

The direct cross-relation contains edge + application + outcome + successful
relation. Index kind 7 adds the complete edge key. Core family 8 contains code
target + subject + arguments + application + outcome + optional relation;
arguments contribute zero to this deliberately selected lower bound.

| Selected canonical contribution | Chain: 16,383 calls | Cycle: 16,384 calls |
|---|---:|---:|
| Nine authoritative direct mints, cumulative | 186,356,625 | 186,368,000 |
| Core family 8, within one core identity | 147,447,000 | 147,456,000 |
| Index kind 7, within one index identity | 135,159,750 | 135,168,000 |

All exceed D's 134,217,728 canonical-byte allowance and default I1's
67,108,864 cumulative allowance. I1 is **cumulative per session**, not merely a
maximum-individual-length test. One oversized identity is sufficient to fail
that policy; many smaller identities can fail it too. The nine mints also imply
at least their summed length in mandatory hash reads, above P's 134,217,728
SourceCanonicalBytes ceiling, before the additional digest-domain prefixes.

These counts omit domains, framing, other owner occurrences, protocols,
arguments, other core families and subsequent roots/checks. Distinct occurrence
edges prevent collapsing the index rows. Core family 8 is not SCC index kind 8.
Core family 19 and index kind 7 retain the cross-relation and must participate
in the revision; merely tabulating the nine old complete identities fails.

## 3. Additional screen: a direct-free authoritative D session still fails

The existing D session is created in `derive_native_with_order_selected_observed`
and passed through assembly, graph, SCC and predecessor construction. Even
granting **zero** cost to all direct evidence, all expected-result mints and
condensation, the following distinct authoritative mints remain.

Let N=16,384 and K=N-1 for the chain or N for the cycle. Count all selected owner
occurrences here, not just the target-owner subset used in section 2:

```text
occurrences:       K
direct edges:      2K
graph:             G = N + 3K
SCC records total: S = N + 2K (chain), N + K (cycle)
SCC authority:     G + S
sum:               4N + 13K (chain), 4N + 11K (cycle)
```

The chain has singleton SCCs with external references containing occurrence and
target owner. The cycle has one SCC with internal references containing the
occurrence and local member ordinals. The graph and SCC authority include their
children's full bytes. These are distinct mint inputs, so counting repeated
content in them is required, not double-counting one operation.

The authoritative predecessor root separately embeds shadow, A traversal,
A ordinary, B and C roots. B has one direct-definition requirement for **every**
definition, including the chain's terminal definition with no call. Its reviewed
scalar recipe gives a 1,077-byte requirement. C embeds the complete B root.
Counting only shadow owners and the two framed B requirement populations gives:

```text
predecessor selected floor = N*125 + 2*N*(8+1077) = 37,601,280
```

| Selected mint contribution | Chain | Cycle |
|---|---:|---:|
| Occurrence + edge + graph + SCC records + SCC authority | 34,814,375 | 30,720,000 |
| Authoritative predecessor subset | 37,601,280 | 37,601,280 |
| Same-session cumulative floor | **72,415,655** | **68,321,280** |
| Excess over default I1 67,108,864 | **5,306,791** | **1,212,416** |

This excludes core, outer, index, witness and readiness mints, most predecessor
content, framing and all direct evidence. It is independent of the section-2
obstruction; do not add the two floors as if they were disjoint whole lifecycles.
It assumes unchanged graph/SCC and predecessor bytes and one mint of each named
authoritative result in the current D session. EI51's no-result-mint checker
does not remove these authoritative obligations.

**Consequence:** a direct-only normalized successor with that authoritative
sealing schedule cannot clear the finite screen. Preserving graph identities
remains a sensible objective, but does not itself settle which enclosing
aggregates must be separately minted. No graph rewrite follows by implication.

## 4. Recommended representation decision, not an adopted grammar

Select a coupled **direct-evidence plus aggregate-sealing contract** for
finalization. My preference is checked typed intermediates within a complete,
versioned enclosing representation, not nine fully expanded standalone direct
identities plus more embeddings of them. The following choices are explicit
recommendations; they are not ready-to-install domain definitions.

| Object | Recommended treatment |
|---|---|
| Nine direct intermediates listed in section 2 | Preserve their distinct typed roles, fields and selection relationships; make them checked descriptors in a closed direct-evidence representation, rather than minting their old expanded identities |
| Unaffected semantic leaves, owner/occurrence/edge identities | Preserve complete content and current role/domain distinctions; never substitute a digest for content authority |
| Direct cross-relation | Checked edge-to-application/outcome/relation linkage in the same representation; retain optional-relation and outcome distinctions |
| Core families 8 and 19 | Carry the complete direct facts once plus locally bound references where repeated; preserve per-occurrence population and exact reverse relationship, not just a set of targets |
| D index kind 7 | May retain existing key/value framing if the new self-contained cross value fits; otherwise use an explicitly table-bound reference. Select by the whole-root screen, not by an assumption that ordinals are compulsory |
| D/P SCC indexes | Retain EI51's exact-authority/table-bound direction; integrate kind 7 and changed core/witness dependencies in the same revision |
| Authoritative predecessor and relying aggregate seals | Reconsider standalone mint status or complete encoding in the same contract; section 3 rules out leaving both bytes and mint schedule unconditional |

A closed representation must include every table needed to interpret its local
references, or use a typed access path bound to its exact owning representation.
An ordinal alone is not a stable identity. A table of the **old expanded**
intermediate identities, a digest-only dictionary, or a repeated full table per
row is not the recommended construction. No ambient arena, allocation order or
unrelated equal-looking table can resolve a reference.

Finalization must specify the field/variant grammar and deterministic ordering,
including whole arguments, producer namespace, declaration/semantic protocol,
matching policy/census, selected producer, disposition and optional relation.
Reject missing, foreign, duplicate or wrong-role references and noncanonical
tables. Do not collapse all outcomes to Requirement to match the large fixtures.
Static, tail, self, current-closure and separate initializer roles must keep their
contracts; any unmodified branch must have an explicit version boundary.

For intermediate values no longer separately minted, remove neither their
semantic checks nor their retained fields. State how each caller obtains the
same fact from checked typed access, and which enclosing root binds it. Do not
present the new descriptor as an old standalone identity. Every identity still
actually minted retains full digest/collision-history/length obligations.

The revision unit includes direct authority/cross-relations, core families 8/19,
assembly-core seal, Eligible/Blocked enclosing roots, changed blocker links,
D indexes/reconstruction witnesses, P behavior/binding/index/reconstruction
links, EntryV1 wrappers/cost census and I3-A's retained-adjunct checks. Distinguish
a changed nested byte value from a changed payload grammar, but make all
relying revision/mode checks explicit; no V1-as-new-format fallback.
The source-only exact witness need not acquire behavior or adjunct authority.

Preserve graph, SCC and condensation meaning and their existing bytes wherever
the selected sealing solution permits: D contract sections 6.3–7 exclude usage
and derivation evidence from those identities. A new direct/core encoding does
not authorize changed edges, SCC order or I3 V3 semantic identities. Old archives
and acceptances retain old bytes. Hard private cutover remains preferable to a
new persistence/migration API.

**Original EI52 choice, now resolved by the EI52 reviews:** the authoritative
aggregate/sealing scope is selected for finalization, not a changed owning
lifecycle/length policy. No quota increase, counter reset, session splitting,
required-source reduction or producer-integrity waiver is authorized. Simply
removing the predecessor mint is not yet a proven sufficient solution either.

## 5. Three separate checking obligations

### Stored root correspondence precedes descriptor congruence

Independent descriptors must reconstruct the expected semantic fields. In
addition, establish `stored_root_bytes = encode(stored_descriptor)` with exact
mode, domain/revision, field order, lengths, child spans and end-of-input.
Descriptor equality alone does not establish that premise.

Prefer a private immutable writer that issues the root and its descriptor as
one inseparable result. Any raw-root entrance must establish correspondence
once with a complete checked comparison/parse. A valid digest of a *different*
encoding does not help: matching descriptors for `(tag 1, A)` paired with a
correctly hashed root for `(tag 2, B)` must reject. Check truncation, trailing
bytes, wrong child span and wrong mode too. Child-pair congruence can then avoid
repeated expanded traversals; it cannot manufacture parent/root correspondence.

### Producer readiness is not the checker's execution account

B currently rejects `stored.readiness != reconstructed.readiness` with
`ReadinessReconstructionMismatch`. A cheaper checker needs both:

- expected producer readiness from independently reconstructed facts and the
  selected, deterministic production/accounting policy;
- actual descriptor/checker operations charged as they execute.

Keep the expected account as checked arithmetic, not fictional observer events.
Do not bill removed work, equate the two accounts or stop validating readiness.
The policy must cover all stored fields, including aggregate and reconstruction
work, with overflow/denial behavior explicit. Mutating only
`stored.readiness.aggregate` must reject. A correct producer checked with less
work must accept despite the different checker account. Any accounting-policy
meaning change needs an explicit revision, not a changed expected constant.

### Equality facts have concrete ownership horizons

The reverse-shadow result currently dies before A/B/C replay. Default to
ephemeral expected descriptors: discharge their comparison before destruction
and do not reuse that pair afterward. Reuse within an epoch requires both exact
immutable operands alive. Across epochs, reconstruct/recheck the expected
operand or select explicit owned retention and charge overlap and destruction.

When D retains new owners, a previously checked F pair does not automatically
prove the new D-owned bytes. Establish the exact ownership/provenance transfer
at construction, or check the new pair. Such a transfer must bind the actual
root/descriptor, source, mode, revision and typed role, not just content hashes.
Do not retain a borrow to an expected object that has already been destroyed.

P drops authoritative F before `frozen.consume`. Keep that boundary;
`CheckedDResult` carries no F borrow, old I1 session or observer handle. A longer
retention alternative is a separately costed choice, not presumed free reuse.
Authentication still originates in
`CheckedReservation::produce_authenticated_inputs`; descriptor consistency is
not an alternate raw-F authentication entrance. These are private constructor
invariants, not a general cache or persistent semantic certificate.

## 6. Exact next endpoint and evidence limits

Before a Rust feasibility slice, enumerate **every retained authoritative seal**
under the proposed grammar, with maximum individual length, cumulative length
per actual I1/D session, and mandatory hash/source-read totals. Include graph,
SCC, predecessor, core, both outcome branches, indexes and witnesses; account
for roots embedding roots. Independently expected computations have a separate
schedule. A failed selected lower bound stops the candidate immediately; a
passing lower bound does not substitute for this complete screen.

After that screen, measure actual storage/copy/traversal, descriptor work and
peak/drop overlap in the bounded implementation. Preserve all sixteen limits,
collision tests, exact rejection custody, finite/EntryV1 controls, both real
16,384-owner subjects and 512 KiB cleanup obligations. No I3-B or public cutover.

The companion `candidate_cost.py` reproduces sections 2–3 in normal Python,
`-O` and `-OO`, with identical results and pinned source hashes. The supplied
`direct_core_length_model.py` also passes unchanged in all three modes.
These are source-derived finite reference calculations, not a new Rust encoder,
a complete positive screen, physical measurements or native lifecycle success.
No Rust suites, Kani or Verus were run for this documentary increment.

The prior consumer map's `check_frozen` spelling was erroneous; the real function
is `i3a_entry.rs::check`, called from `i3a_private_adapter.rs::prepare`.
This corrects an earlier reused investigator report and its documentary
integration; it does not identify a Rust defect. Subagent scoring remains paused.
Source excerpts, exact hashes, review inputs, reference outputs and patch/package
checks accompany this proposal; they do not grant independent acceptance.
