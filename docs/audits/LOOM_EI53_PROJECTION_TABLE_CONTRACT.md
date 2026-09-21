# EI53: projection-local tables and the remaining feasibility gate

Status: **selected scope; executable contract prototype, not a cleared Rust slice**.
The EI52 reviews select concrete finalization of direct evidence, aggregate and
predecessor sealing, normalized indexes and the relying checkers. That scope no
longer awaits another owner decision. The reviews do **not** waive the complete
positive resource screen. It is unfinished here; neither the model below nor
the earlier negative bounds is a substitute.

This increment binds EI52 inventory
`ae8d395d58d513912600355060cbc2cf700cf1533f67afa11fbeaa31ba6c8748`
(842 files). Compiler source, frozen contracts, accepted subjects, limits,
required source recipes, HEAD and real index are preserved. The incoming
selective ZIP is supplemental source evidence, not another authority document.

## 1. Decisions made in this increment

Use **closed, projection-local typed tables**, not a global arena, persistent
cache, new compiler IR or one identity containing every field of an owner.
Separate behavioral, semantic-outcome and validation projections. Sharing a
Rust owner does not merge their dependencies.

Intern equal target facts; retain each occurrence-specific application. A target
is equal only when its complete owner, declaration, semantic protocol, producer
and bridge facts agree. The same target used twice therefore has one target row
and two applications. Allocation sharing and insertion order are not semantic
inputs. All configured registry producers remain in the core population,
including unselected ones; unused allocation-only rows do not.

Replace mint-based descriptor accounting with explicit construction/family
guards and actual mint accounting. Revise the affected pre-F reservation
equations and bind the constructor/accounting revision; do not infer coverage
from fewer bytes, from the old `14 + 3a + 3g + 2h` term, or from a completed D
census. No acquisition, policy-limit or session-layout redesign is selected.

Use the predecessor pair `(shadow view, meets view)`, with the exact B/C grammar
revisions and three contextual equalities below. Removing a redundant seal does
not remove contextual reconstruction or readiness checking.

The compatibility-first sealing candidate retains actual semantic leaf and
graph/SCC/condensation mints, and actual P exact-source and binding mints. It
replaces repeated direct and intermediate aggregate identities with typed views.
This is a candidate schedule to cost, **not a claim that retaining all those
mints fits**. A retained-mint ledger must establish that before implementation;
this document does not authorize silently dropping further surviving seals.

## 2. Concrete reference-table rules

For encoding revision 2, each projection has a fixed domain, entry mode, schema
and ordered root roles. The reference control uses its own `EI53_TABLE_CONTROL`
domain; it is deliberately not a production Loom identity domain.

```text
header := domain || u32le(2) || u8(entry_mode) || u32le(row_count)
row    := u16le(role) || u8(variant)
          || u32le(literal_length) || literal_bytes
          || u32le(child_count) || u32le(child_ordinal)...
footer := u32le(root_count) || u32le(root_ordinal)...
```

All arithmetic/conversions are checked before allocation or indexing. Each
role/variant has a fixed field schema: literal widths, terminal namespaces,
child roles, optional branches and repeated-field ordering. Length framing is
not permission for an arbitrary untyped payload. Complete terminal source
authority is retained, not replaced by its digest.

The table contains exactly the transitive closure of the required projection
roots. Required populations are selected from independently established facts,
not discovered by following whatever references the stored table happens to
contain. The common core explicitly roots its complete registry/profile tables.
Consequently, an unselected registry producer is reachable authoritative content;
an unrelated spare allocation is not.

Canonicalize children before parents. Height is zero for a terminal and one plus
the greatest child height otherwise. Within a height, sort by the tuple
`(role, variant, literal_bytes, canonical_child_ordinals)` and assign dense u32
ordinals, interning equal tuples. Ordinals in this tuple are compared as numeric
values, not lexicographic little-endian byte strings. The rule is recursive
resolved-content equality because child ordinals have already been uniquely
canonicalized in the same closed table. It is **not** comparison of unrelated
arenas' raw handles. It deliberately need not reproduce old expanded-identity
lexicographic row order; any retained legacy byte projection must separately
preserve its specified old collection ordering.

Set fields and sequence fields are distinct. The reference registry, census
match population, core cross-membership and behavioral edge membership are
canonical sets: sort their resolved canonical ordinals and reject duplicate
required members. Arguments and genuinely ordered production fields retain
order and multiplicity; production inherited-current fields must follow their
own selected schema, not a blanket set conversion. Interning equal child values
does not remove distinct application occurrences or required memberships.
Reject missing/foreign/forward references, cycles in the encoding, wrong roles
or namespaces, noncanonical ordering, duplicate wire rows, extra unreachable
wire rows, wrong mode/revision, truncation and trailing bytes. Recursive programs
remain valid graph data; they do not require recursive encoding references.

After decoding, independently compare the **complete expected population and
relationships**, not just shape or reference validity. An in-range reference to
the wrong application/owner is structurally well formed but semantically wrong.
An outward view binds the exact immutable owner plus schema and checked selector.
Its internal ordinal does not contain the owner's root in its own preimage.

### Production schema closure

The following field groups must retain their current semantic distinctions.
The existing typed writers, on the pinned source, supply the field order and
variant meanings; a production translation must make each mapping explicit.

| Role | Required content / multiplicity | Pinned producer in `i2b_prospective_topology.rs` |
|---|---|---|
| Declaration producer / bridge / target | Owner, exact declaration and semantic protocol, producer namespace and bridge; one row per complete target fact | `code_target_observed` |
| Invocation subject | Static, self and current-closure variants; retain inherited requirement/capture relationships | `invocation_subject_observed` |
| Arguments | Whole semantic values, selected source/coordinate, logical order; no product flattening | `explicit_arguments_observed`, `current_input_arguments_observed` |
| Application / request | Occurrence and kind, target, subject, parameter profile, result, ordered arguments, exact-match/adapter distinction and request class | `mint_application_observed`, `direct_rule_request_observed` |
| Registry / profile / census | All configured producers, mode/policy, namespace, request and complete match population | `mint_census_observed`, selected profile construction |
| Outcome / success relation | Requirement versus unavailable stage, producer/census/disposition; relation present exactly when established | `derive_direct_outcome_observed` |
| Cross-relation | Exact edge/application/outcome and optional success relation; one per applicable occurrence | `mint_cross_relation_observed` |
| Core/index | All nineteen family meanings; family 8 and 19 relations; D kind 7 cross links; D/P SCC membership references | `c4_core_families_selected_observed`, retained index builders |

The executable reference currently covers the static-call sharing/linkage
subset, Requirement and unavailable outcomes. It does **not** yet translate
self/current/tail/adapter/initializer variants, all nineteen families or all
production schemas. Unknown variants fail rather than silently using the static
grammar. Initializer code-entry authority must remain distinct. Production
schema completeness is an open item, not a completed check inferred from this
table or the reference tests.

## 3. Predecessor basis and seal consumers

The candidate two-view basis depends on C including B, and B including both A
roots. The current source checks these identity relationships:

```text
B.traversal_root == A_traversal.root
B.ordinary_root  == A_ordinary.root
C.subject_requirement_root == B.root
```

In the successor, B's checked view contains exact strong typed references to the
still-minted A roots. C's checked view refers to the exact B view and its complete
resolved fields. The D core/outcome must own that whole closure, with checked
transfer of the actual immutable objects; it cannot retain a borrow into F that
dies before P consumption. These are new view fields, not empty or forged V1
root slots. A reconstructed hypothetical B/C digest cannot authenticate them.
The remaining per-field translation must demonstrate those bindings before
calling this candidate basis seal-compatible.

Also independently reconstruct all five typed products in their exact source,
mode and profile, and validate their expected producer readiness. If a later
B/C revision removes either embedding, this basis is invalid until its binding
changes. A shorter pair does not authenticate arbitrary F inputs.

Candidate F shadow/B/C intermediates become distinct private checked views of
their complete typed facts and legacy encoding grammar. They are not old V1
identity objects with missing digests. A logical byte view need not own a flat
legacy buffer; any requested flat export must be explicit, fallible and charged.
Where a stored buffer really exists, prove correspondence to the descriptor
before compositional equality. Do not claim such correspondence for an unrelated
raw buffer merely because the descriptor matches expected semantic facts.

| Removed or revised item | Required replacement / relying consumer |
|---|---|
| Nine expanded direct identities and direct cross seal | Role-safe core rows; direct builders, core families 8/19, cross validation and D index kind 7 resolve exact rows |
| Standalone predecessor seal | Fixed typed shadow/meets basis bound by core/outcome and validation projections; D witness and I3 entry no longer expect a V1 predecessor ID |
| Standalone core seal | Core view inside the sole Eligible **or** Blocked outcome encoding; no separate core digest standing in for complete content |
| D index/readiness seals | Bound views in a versioned D-validation projection; independent D and `i3a_entry::check` resolve and fully validate them |
| D reconstruction witness | Versioned D-validation seal binds outcome, predecessor basis, graph/SCC, normalized index, expected readiness and complete checked-family relationships |
| P index/readiness/reconstruction adjuncts | Versioned P-validation projection; P checker and I3 independently establish membership and link coverage |
| P behavior | Compact behavioral projection only; no usage, producer choice, blockers, readiness or validation fields |
| P exact-source and source/behavior binding | Retain actual separately minted identities in the compatibility-first candidate; revise domains/schema and complete nested inputs |

One canonical closed table per projection can share repeated child content
*within* that projection. References across projections must be resolved through
an exact bound typed owner or carry the required complete closure; a bare digest
or coincident ordinal is not enough. The final length model must say which is
used at each field. This last per-field choice is not filled in by the prototype.

The dependency order remains:

```text
semantic predecessors + graph/SCC facts -> core -> blockers -> Eligible OR Blocked
                                             -> indexes/readiness -> D validation
Eligible + independent P behavioral projection -> exact/binding -> P validation
```

Blockers do not enter their own prerequisite core; independent validation does
not enter the authority it checks. Behavioral identities remain independent of
usage and profile changes.

### I3 compatibility is a concrete consumer, not an assumed exemption

`i3a_private_adapter.rs::prepare` frames exact-source and binding identity bytes
into V3 `SOURCE`; it also supplies behavior bytes to operational-record building.
`i3a_entry.rs::check` checks old domains and reconstructs old payloads, while
`indexes` independently reconstructs the P indexes. All must select the new
typed input revision explicitly. The V3 field framing/domain need not change,
but **nested-input and resulting V3 bytes can change**. Do not claim byte-stable
I3 identities merely because its outer grammar is unchanged. Old source-bound
acceptance remains about old bytes, and no I3-B task follows.

## 4. Counters and pre-F reservation

Descriptor construction must run its applicable semantic-family guard **before**
retaining/publishing the corresponding population. Target sharing saves duplicate
target storage; it does not collapse two Applications or skip matching/census
work. Retained row/reference/membership cells and temporary construction/search
state need their own coverage under the existing resource model.

Use a revisioned account, rather than retaining the current aliases:

- `records`: actual retained semantic/descriptor records, including separately
  retained row/reference structures under the selected logical-record convention.
- `total_identities_minted`: actual surviving identity mint calls only. Removing
  a mint removes its canonical-length/hash events; it does not remove a family
  guard. No phantom mint is introduced for a descriptor.
- `peak_live_authority_records`: conservative simultaneous live-record bound,
  including construction, sorting, collision history, expected descriptors,
  copied views and rejection cleanup. Not an alias for cumulative records.

An independently computed expected **producer** account must validate stored
readiness. Actual checker operations are charged separately. Include the
readiness record/seal's own work in the specified snapshot order without a
self-dependent encoding. An amended counter meaning selects a new receipt
policy/revision; old readiness bytes are not relabeled.

Choose revision of the affected reservation terms, not presumed old coverage.
For each protected prefix, derive retained tables/references `Qret` and temporary
overlap `Qtmp` from dimensions acquired **before F**. Replace the current direct
bundle allowance `14 + 3*profile_arity + 3*arguments + 2*inherited_current`,
its prefix/copy maxima, and changed predecessor/core terms. Propagate those terms
through the existing assembly/native/validator/wrapper maxima. `Qtmp` is the
maximum over success **and every rejection prefix**, not over completed products.
The exact coefficients for the eventual Rust layout remain to be enumerated.

`Policy`, `CheckedReservation`, the selected constructors and expected-readiness
calculator must agree on the representation/accounting revision; mismatch
rejects before the protected work. Post-D census is a check on a completed
product, not retroactive authorization. Checked acquisition, sticky denial,
failed-precharge semantics, source restoration and F destruction before
`frozen.consume` stay intact. No F borrow/session/observer enters `CheckedDResult`.

## 5. Evidence and the exact unfinished work

The external `closed_tables.py` prototype passes **27 finite controls** in normal
Python, `-O` and `-OO`: round trip, allocation/insertion invariance, two calls to
one target, unused storage, unselected registry retention, behavioral separation,
outcome distinction, complete expected-content checking, malformed/reference
cases, checked ordinal arithmetic, family denial with ample byte allowance,
no phantom mint, sticky denial and registry order/duplicate handling. Its
714-byte two-call example is synthetic;
it is not a length estimate for either required Rust subject.

The separate source-pinned `candidate_cost.py` starts the surviving-call ledger.
For either fixed large recipe it enumerates 147,459 retained F leaf mint events:
17,744,034 bytes in the shadow session and 21,069,824 in B, totaling 38,813,858.
Actual repeated-domain hash reads and equal-byte collision scans for those
events total 46,956,670. Duplicate result/producer mint sites are retained, not
silently interned. This excludes aggregate/replay roots, temporary lookup mints,
all other construction/copy/check work and all D/P/I3 work. These exact selected
populations are **not** a complete F cost or positive screen. The script reports
`PARTIAL_LEDGER_NOT_CLEARED` with `rust_slice_ready: false` and names missing work.

The positive screen remains **NOT CLEARED**. Required completion is one ledger
of every surviving call instance, not more selected-subset success claims:

| Ledger part | Required evidence before a Rust feasibility slice |
|---|---|
| F authoritative | Exact leaf/aggregate selection, current sessions, single-emission and collision-retention costs; no silently free legacy views |
| F independent | Full expected semantic reconstruction and stored correspondence; concrete equality lifetimes; no expected-result mint and no uncharged comparisons |
| D common | Profiles/registries, direct descriptors, argument roles, graph/SCC, predecessor/core closure; each surviving seal and each copied/read byte |
| D outcome | Common + actual Eligible tail **or** Blocked tail, with correct index/readiness/witness work; for whole-domain bounds use common + max(tails) |
| P and relying I3 entrance | Exact, behavioral, binding and validation projections; normalized indexes, V4 comparison, complete raw-entry checks and explicit exports |
| Shared observation | Sum actual surviving reads/output across the existing sessions; local session fit does not imply global fit |
| Reservation | Changed retained/reference/temporary population equations cover every protected prefix under the selected revision |

No unknown ledger entry may be treated as zero. In particular, a finite codec
pass does not establish a source-derived population, a small root does not bound
all minted lengths, and a removed hash does not remove copies or comparisons.

There is no new Rust endpoint. Both real 16,384-owner sources retain EI49's
recorded F output refusal; D/P/I3 have not been rerun. No full Rust suites,
Kani, Verus or physical measurements were run for this documentary/model step.
The current task is to finish this ledger and production-schema mapping, then
take the already authorized bounded slice **if it passes**. Another review is
not required merely to repeat scope selection or the old negative bounds.
