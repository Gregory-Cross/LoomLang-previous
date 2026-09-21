# EI51: normalized indexes and checked validation lifecycle

Status: **concrete contract candidate; not a selected Rust implementation**.
**EI52 correction:** the original M2 scope is insufficient. Read the
[direct-evidence and authoritative-sealing amendment](LOOM_EI52_DIRECT_EVIDENCE_AND_SEALING_SCOPE.md)
before using this proposal. It includes direct mints, core families 8/19, index
kind 7 and a further same-session predecessor/graph bound. No Rust feasibility
slice is cleared by the index normalization below. The archived EI51 retains
the original wording; this working copy marks the superseded premises.
The supplied EI50 reviews retain M1's insufficiency result. EI49 remains accepted
on its exact subject. This increment binds unchanged Rust from EI50 inventory
`7bbf8ba3eec1549c44355a825486d4af98c498a98bca6e61f3895f10d5300650`.
It prepares the coupled successor below; it does not amend frozen contracts,
raise limits, reduce either 16,384-owner recipe or authorize I3-B.

## 1. Revised decision: storage alone is not the right boundary

I agree with the later review's correction. Retain the first review's complete
B → C → D/P consumer map, but **do not select byte-preserving segmentation as a
potentially complete repair under all the old lifecycle/length premises**.

Two separate source constraints establish this:

- D's `derive_scc_authority_observed` puts every complete member identity into
  the SCC record. `derive_retained_indexes_selected_observed`, kind 8, then puts
  that complete SCC identity behind every member key. The required cycle is one
  SCC. Counting member bytes alone, one index root has logical length at least
  `16384 * 16384 * 125 = 33,554,432,000`: 250 times D's 134,217,728 canonical-byte
  allowance and 500 times its default I1 session's 67,108,864 allowance. Different
  owner keys prevent deduplication from removing the repeated values. A compact
  storage representation does not change that expanded length.
- The same fresh-mint sequence used for EI50's selected 137,855,492 output
  subtotal incurs at least that many hash-input reads. I1 charges each complete
  identity plus the additional digest-domain prefix; both F derivations feed the
  same P observer. Its SourceCanonicalBytes limit is 134,217,728. This is already
  3,637,764 over, excluding the prefixes and all other reads/comparisons.

These are conditional source bounds, not newly executed runtime endpoints.
They do not predict which refusal occurs first. The large-source observations
still stop in F at the accepted EI49 output endpoint.

**Recommendation:** review M2 as one coupled change: version the duplicated
D/P indexes and relying witnesses; select a precise no-result-mint validation
schedule; use scoped immutable aggregate storage only where its consumers and
accounts are included. Index normalization alone is not a complete repair either.

## 2. M2 canonical index contract

`bytes(x)` means u64 little-endian length followed by all x bytes. An ordinal is
u32 little-endian, checked before conversion; it is never an arena ID. A canonical
SCC table contains every complete existing SCC-record identity exactly once,
ordered by complete canonical bytes. Each identity must already have valid typed
mode/domain/digest relationships. For valid identities this agrees with the
current identity ordering; malformed digest fields are not ignored to obtain order.

### D: explicit table, then the existing index entries

Proposed payload under the new D index domain:

```text
u32 schema = 2
u8 entry mode (0 Baseline, 1 EntryV1)
bytes(complete existing SCC-authority identity)
u64 SCC-table count
    bytes(complete existing SCC-record identity), in canonical order
u64 index-entry count
    u8 kind; bytes(key); u64 value count; bytes(value)...
```

The SCC-specific change retains current kind order, key order and per-kind
multiplicities, changing kind 8 to owner identity → one u32 SCC-table ordinal.
EI52 withdraws preservation of kind 7's old complete direct cross values; their
encoding and any necessary row revision belong to the coupled successor.
D's kind 7 is cross-relations, not P's SCC table; do not conflate the two schemas.
EntryV1 kinds 12–14 retain their existing meaning and mode restrictions.

The complete SCC-authority identity binds graph, records and condensation; it
is not a digest-only surrogate. The table is also inside the index's complete
encoding, so an ordinal is self-contained there. Opening an index in a candidate
checks that both authority and table equal the exact core's validated authority
and SCC-record population. An index
cannot supply a different table merely because its own internal references fit.
Do not add a repeated full core or table commitment to every row.

### P: use its existing section 7

Set P's index schema to 2, followed by one length-framed complete SCC-authority
identity from the exact checked behavior source. Keep its nine sections and the
current section/row framing.
Section 7 remains complete SCC-record identity → dense canonical u32 ordinal.
Change section 8 only to owner identity → one u32 ordinal into that **same
section 7**. Validate dense ordering and equality to the exact behavior witness's
canonical SCC population. There is no second P SCC table and no ambient table.

Each header's authority is retained once, not once per membership row. Its full
length, traversal and possible storage overlap remain explicit costs. The table
must reproduce that authority's exact record population and the candidate's
graph/condensation relationship; matching record counts alone is insufficient.

For both indexes, independently enumerate SCC membership from the established
graph/SCC authority, not from the stored index. Reject missing or foreign owners,
duplicate membership, duplicate/noncanonical table rows, empty SCC records,
out-of-range or wrong in-range ordinals, and cross-table substitution. Every
owner has exactly one row; every table row corresponds to the required SCC
population. Empty graphs can have empty tables; individual SCCs cannot be empty.

This changes canonical grammar, not graph reachability, SCC membership or meet
semantics. Complete SCC records remain available once; a child digest is not a
replacement for their authority. The membership relation recovered by resolving
the ordinal must equal the old complete-value relation.

### Version and reliance boundary

Proposed domains change the terminal `V1` to `V2` for:

| Family | Baseline domain stem after `LOOM\0` | Required successor |
|---|---|---|
| D derived index | `CALLABLE_TOPOLOGY_DERIVED_INDEXES` | V2 index payload above; EntryV1 has the separate `\0ENTRY_V1` suffix |
| D reconstruction witness | `CALLABLE_TOPOLOGY_RECONSTRUCTION_WITNESS` | V2 envelope; `u32 schema=2`, `u8 mode=0/1`, then existing ordered link/family/blocker/work fields; require V2 index |
| P derived index | `PRIVATE_I2PA_DERIVED_INDEXES` | V2 domain and schema 2 |
| P reconstruction witness | `PRIVATE_I2PA_RECONSTRUCTION_WITNESS` | V2 domain; `u32 schema=2`, `u8 mode=0/1`, then existing seven ordered link fields; require V2 P index and V2 D witness; preserve EntryV1 domain suffix |

Use a separate encoding-revision discriminator, not a new language Entry mode.
Propose a hard **private constructor** cutover, not a new dual-format persistence
or migration API. Both existing entry modes use the new adjunct revision; old
archives retain their V1 bytes.
No decoder, wrapper or verifier may interpret a V1 index/witness as V2 from its
shape, length or a permissive fallback. Old source-bound records remain V1.
Do not relabel old acceptance or component-oracle outputs.

Keep unaffected I1/A/B/C leaf identities and graph/SCC/condensation meaning.
Preserving graph/SCC/condensation identity bytes remains the preferred boundary.
EI52 withdraws the original unconditional core/outer-identity byte preservation:
direct evidence, cross-relations and authoritative aggregate sealing need an
explicit revision decision. Nineteen-family semantic meaning remains distinct
from its encoding. Exact-source, behavior and binding grammars do not acquire
validation indexes merely because the adjuncts change.
Readiness values and source-bound execution receipts change with actual work;
preserving their counter units/field grammar does not require a new domain just
because values differ. Rebase their expected accounts, and explicitly version any
counter meaning or receipt policy that the eventual patch actually changes.

## 3. M2 independent checking: no result mint is not no validation

The proposed schedule below is a **changed private validation contract**. Merely
deleting reverse construction, hashing or collision checks is not its implementation.
Public/raw-source validation retains its complete obligations.

1. Authoritative construction derives and publishes the required identities.
   Every published identity retains full content, the current repeated-domain
   digest recurrence, strong collision checking/history and its applicable local
   encoded-length/count checks. Single-emission producers may remove actual
   precursor copies; passing a Vec alone earns no such saving.
2. Independent F validation recomputes semantic facts and relationships from the
   exact source in the existing independent order. It produces checked expected
   descriptors, **not another owning identity merely to compare and discard it**.
   It compares every primitive field, variant, child relationship, ordering,
   multiplicity and exact length required by the grammar.
3. A private, invocation-local validation context may retain a completed equality
   result for an immutable, exact pair of children. Bind it to the actual source
   and F subject, entry mode, grammar revision, child role, complete checked
   content/digest relationship and consumed allocation/lifetime. No digest-only
   key, unrelated equal-looking owner, raw caller assertion, arena ordinal or
   in-progress recursive comparison can supply that fact.
4. Parent equality follows compositionally only from the same grammar, checked
   scalar/framing fields and already-established child equalities. The expected
   descriptor is derived independently; it is not built by returning the stored
   parent's descriptor. First establish the separate stored-root-to-descriptor
   correspondence required by EI52; descriptor equality alone is insufficient.
   With that premise, this proves the same complete byte sequence without
   re-reading each expanded child occurrence solely to prove equality again.
5. D's temporary shadow remint, reverse B aggregate checks and independently
   expected C4 family checks are subsequent named consumers of that method.
   They retain their source-specific reconstruction obligations. P's terminal
   custody and EI40 checked D-return boundary are preserved, not replaced by an
   arbitrary raw-F authentication entrance.

An unproved/raw child needs the ordinary complete check. A merely streamed full
comparison can still read as much as the removed hash: **do not count removal of
minting alone as removal of the pre-D/P read obstruction**. The eventual event
ledger must identify which expanded traversals congruence actually eliminates,
which leaf reads remain, and which independent semantic computations still run.

No new identity is registered for a successful expected descriptor. Its equality
to an already validated identity establishes the same digest by the unchanged
deterministic recurrence; it is not permission to register unequal content under
that digest. Unequal expected content rejects. Every actually minted identity
still participates in collision history, including after the caller drops it.
Preserve required observable rejection distinctions and complete source recovery;
audit changed internal failure order explicitly instead of promising identical
historical counters. Sticky denial and failed atomic precharge do not roll back.

## 4. Storage boundary and complete consumer map

Keep small leaf identity storage and ordinary deep Clone guarantees. For selected
aggregates, assess a flat descriptor array of immutable **flat byte owners** plus
framing bytes. Embedding copies descriptors/retains owners, not complete child
bytes. Do not create recursive `Concat(previous, next)` ownership chains.

Expose checked logical length and ordered byte traversal. No hidden flattening
inside the old slice-returning `canonical_bytes()`. A required flat export is
explicit, fallible and charged before its allocation/copy. Storage-only changes
preserve canonical order and repeated occurrences; EI52's direct/core/sealing
grammar revisions must be accounted separately, not claimed as storage savings.

Select explicit immutable retention only at the named aggregate sites; do not
make ordinary leaf or session Clone shallow through a derived Arc implementation.
Deep aggregate clones that remain keep their actual expanded copy charge. New
descriptor vectors, strong handles, temporary overlap and destruction require
their own existing-family resource coverage. Normalize empty spans after charging
their construction visits; arbitrary empty spans are not bounded by byte length.

Paths below abbreviate the sibling I1 file and its v5 subtree. These are one
connected implementation scope, not independent completion claims:

| Producer/consumer | Required treatment |
|---|---|
| I1 mint and shadow | Domain-first final emission, unchanged stable digest, strong collision history; typed independent descriptors and complete child checks |
| B subject/requirement/root | Distinct precursor move and duplicate-field removal; retain actual subject/protocol/profile/result checks and precharge rebases |
| C production root | `derive_with_order_selected_observed` embeds complete B then use collections and retains B again, even with empty meets; use the view/explicit aggregate retention, preserve both canonical occurrences later seen in D |
| D predecessor | `derive_predecessor_bundle_selected_observed`: shadow/A/B/C roots plus five retained components; separate logical comparison extent from actual copy/retention cost |
| D core families | `c4_core_families_selected_observed`, `independently_expected_c4_core_families_selected_observed`, `encode_c4_core_families_observed`; family 12 includes B subject/requirement identities and must not secretly flatten them |
| D witness | `family_witness_payload_observed`, `seal_reconstruction_witness_selected_observed`: retain complete family/content obligations under the V2 index/witness contract; include all repeated family and root occurrences in logical traversal costs |
| D index | `derive_retained_indexes_selected_observed` and independent expected-index validation: canonical table, kind 8 ordinals, full coverage, new domain and census |
| P index/witness | `authoritative_index_entries`, `independently_expected_index_entries`, both index encoders, reconstruction construction/checking and readiness: section 7 binding, section 8 ordinals and V2 closure |
| I3-A entry consumer | `i3a_entry.rs::check`, called by `i3a_private_adapter.rs::prepare`, reencodes the D index/witness and checks their domains/links; `indexes` independently reconstructs P's sections, including SCC membership. Update those exact adjunct consumers, not only D/P; preserve independent local SCC/rank checks and V3 identities |
| EntryV1 root census | `initializer_roots.rs`, `i2p_initializer_roots.rs`, `i2p_initializer_accounting.rs` and P root wrappers: selected revision/mode checks and operation-derived expected costs, not subtraction from measured counters |

A byte iterator must preserve digest position across chunks. Rust `Hash` is a
separate obligation: arbitrary `Hasher::write` boundaries need not be invisible.
Prefer no `Hash` implementation on a new private aggregate-view type until a
consumer requires one; any selected implementation must use the same logical
call protocol for equal values. Preserve current bytes-then-stored-digest ordering
and the enclosing Baseline/EntryV1 variant ordering, not only byte-stream order.
See the official [Rust Hasher contract](https://doc.rust-lang.org/std/hash/trait.Hasher.html).

## 5. Resource account and implementation endpoint

The normalized **selected kind-8 contribution**, with n owners and SCC table T,
is linear: D adds `sum(8 + len(T[i]))` once for its table and exactly
`154*n` for 125-byte owner entries, plus fixed headers, the complete authority
field `8 + len(SccAuthority)` and all other kinds. P already has its table in
section 7; section 8 becomes `153*n` plus its header, with the new complete
authority field also counted once.
Do not add a second copy of the complete table to each reference or replace
expanded canonical length with unique backing storage. These formulas are not
whole-index or whole-route upper bounds.

Maintain separate event columns for logical encoded length, newly written bytes,
source/hash/comparison reads, descriptor/record work, local session counters and
peak live ownership. Counts follow occurrences; physical storage sharing follows
actual owners. Cover authoritative F, independent F, native D, independent D,
the C4-family/witness branch and complete P preparation/validation/failure/drop.
Use the unchanged sixteen limits and checked arithmetic throughout.

The finite companion model checks the reference relationship, insertion-order
invariance, twelve malformed cases, and both 16,384-owner abstract shapes. Its
synthetic SCC bytes omit real call-reference content. Its sizes therefore do
**not** establish headroom for the Rust subjects. The supplied segmentation model
likewise establishes no resource bound. No Rust candidate was executed here.

Before calling M2 a complete capacity repair, require a source-derived event
account plus a narrow executable vertical slice covering **both** normalized
indexes and the changed F validation schedule. Check all actual resource
categories and local-session limits, not just output. If another required final
identity alone cannot fit, report that exact identity and obtain its owning
scope decision; do not silently normalize additional semantic families.

The subsequent selected implementation's endpoint is the unchanged real chain
and cycle through P, independent validation, private I3-A, late rejection and
bounded-stack cleanup, with existing finite/EntryV1 controls preserved. An earlier
genuine blocker remains an exact result, not permission to weaken a test or claim
completion. Changed Rust requires its owning matrix and source-bound review.

## 6. Decision requested and current stop

The original request to select M2 for a bounded feasibility slice is superseded
by EI52. Finalize the **direct-evidence, aggregate-sealing, index/witness and
private checking/retention scope together**, then clear the complete mandatory
identity/session/hash-read screen before a Rust feasibility build.
Do not approve an isolated SCC-index patch as the complete repair. Production
installation follows only once its exact constructor/checker/accounting contract
and useful-capacity evidence are ready for source-bound review.

The alternative is an explicit owner disposition of the lifecycle/length policy.
If old complete index bytes, expanded-length limits and the required cycle all
remain mandatory, that combination is infeasible under storage-only changes.
No such requirement change is recorded here by implication. This documentary
increment leaves compiler source, governing specifications, accepted checkpoints,
test records, real HEAD/index and Git publication untouched.
