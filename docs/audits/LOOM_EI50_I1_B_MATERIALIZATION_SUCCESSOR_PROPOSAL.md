# EI50: I1/B materialization successor and concrete capacity decision

Status: **proposal and feasibility disposition only; no Rust implementation selected**.
EI49's lookup task is accepted on inventory
`1d989326e9a88d53b0fb2970d0595c9ae31c26a261a42c3e03cf679d18d5f476`.
This document closes the requested investigation of one concrete materialization
candidate. It does not grant a quota change, corpus reduction, independent-check
waiver, production cutover or I3-B. All current source endpoints remain intact.

### EI50 review follow-through

The supplied reviews retain M1's conditional insufficiency result on inventory
`7bbf8ba3eec1549c44355a825486d4af98c498a98bca6e61f3895f10d5300650`.
The later review strengthens the next-step boundary: byte-preserving segmentation
alone cannot fit the required cycle's quadratic owner-to-SCC index under unchanged
expanded-length limits, and the old fresh-mint schedule exceeds the hash-read
budget as well. The historical storage-first recommendation below is superseded
by [EI51's coupled normalized-index and validation proposal](LOOM_EI51_NORMALIZED_INDEX_AND_VALIDATION_SUCCESSOR.md).
No M1 implementation, new canonical format or lifecycle waiver is selected by
recording that correction. EI49's lookup acceptance remains closed at its scope.

## 1. Recommendation and exact decision

The review is right about both B copies and the repeated-domain digest. The
coherent flat-buffer successor below, **M1**, is technically definable without
changing canonical content or ordinary deep Clone. However, its own surviving
aggregate-root construction rules it out as a complete large-route capacity
repair, even under more favorable assumptions than the proposed patch.

**Do not schedule M1 on the promise that it completes the 16,384-owner lifecycle.**
It may be selected explicitly for bounded local materialization improvement,
with a known remaining hold, but this document does not make that selection.
The useful owning choice is now precise:

- Keep the large-route requirement and authorize a separately bounded examination
  of **aggregate canonical-root representation/consumption**, including the I1
  shadow and B derivation roots and their actual D/P consumers. Retaining all
  those roots as fresh flat buffers cannot be assumed to work. Canonical content,
  digest convention and independent derivation remain obligations; a segmented
  representation is a candidate, not an adopted new identity framework.
- Or make an explicit **capacity/lifecycle disposition** stating what requirement
  or policy is retained, deferred or changed, with its evidence and remaining
  I3-A prerequisites. Do not implement a different limit or corpus by implication.

I prefer resolving the aggregate-root representation boundary before spending a
full implementation/matrix cycle on M1. This is one concrete feasibility stop,
not a request to keep enumerating ever-larger lower bounds. No architecture-wide
redesign, automatic sharing of every identity, or general framework is selected.

## 2. M1: one ownership and construction boundary

### Final canonical owner and collision history

Use a private immutable owner around the **completed Vec allocation**, for
example `Arc<Vec<u8>>` with no public mutable access. Moving the Vec header into
that owner does not copy its canonical bytes. Do not convert `Vec<u8>` into an
`Arc<[u8]>` and assume the byte relocation is free. An `Arc<Box<[u8]>>` variant
would need its conversion/ownership account stated just as explicitly.

The identity and its session's collision registration may hold strong handles
to that same completed owner. Ordinary `StableCanonicalIdentityV1::clone` remains
an explicit deep copy; derived enclosing clones retain that behavior. A session
clone, if retained, must explicitly deep-copy its collision buffers rather than
silently inherit Arc sharing. No cross-session expected-answer cache is introduced.

Equality, ordering and Hash retain the existing value/content semantics, not
pointer equality. Digest hits still compare complete bytes and reject unequal
content. Registration remains alive after a caller drops its identity; returned
identities remain valid after their session drops. Use the existing forced-digest
collision control for the first lifetime direction as well as the second.

### One emitter, exact finalization, unchanged digest

Factor only the selected I1/B grammars into private emitters, with a counted
length pass and an owning sink. They express the same tags, little-endian u64
framing, complete child encodings, section order and multiplicity. The length
pass traverses the actual immutable typed inputs, checks arithmetic and charges
its own scalar/record work; it is not a cached guessed length or semantic solver.
The writer reserves its final capacity and begins with the domain **before**
payload emission, then writes each selected final byte once. There is no precursor
Vec, post-hoc prefix insertion or uncharged retry/growth after a length mismatch.

The constructor's semantic prerequisites must run in their selected order before
the corresponding effects. Local identity/count/byte-limit checks, observer
precharges and buffer reservation have an explicit failure schedule. Denial
propagates through the existing restoration path; no partial identity enters the
collision index. Accepted prior work remains charged, and sticky observer failure
is not rolled back. Successful finish checks exact length and consumes the writer.

**Keep hashing simple in M1:** finalize with the unchanged
`stable_digest(domain, complete_canonical_bytes)`, after its complete read charge.
Stored bytes remain `domain || payload`; digest input remains
`domain || domain || payload`. Incremental hashing is unnecessary for this
candidate. If proposed later, chunk position must continue across fragments;
the finite Python model is not a substitute for exercising the new Rust entrance.

Legacy Vec-based minting can delegate to the same finalizer while retaining its
actual payload-copy debit. Only ported producers earn the removed precursor-write
saving. Both stored-observer and scoped-callback minting entrances must describe
their actual effects, without charging the same destination twice or ignoring
one caller. I1's local canonical-byte count still counts each final identity once.

### Selected producer set, not a universal encoder rewrite

The proposed port set is the I1 identities used to build a shadow (semantic
objects/protocols, owners, direct/construction declarations and producers,
application/parameter/result profiles, captures/current closure, selected
initializer forms and shadow root), plus B's subjects, requirements and derivation
root. Existing mode/role distinctions stay exact. The common owner/finalizer is
visible to other identity wrappers, whose legacy emitters retain their remaining
operations and are tested for unchanged bytes/digests and deep clone behavior.

B's payload clone is first removed by moving the unused Vec into legacy minting
where that legacy entrance remains. A producer port instead eliminates the
precursor itself. **These are alternative stages, not additive savings.**

`CandidateSubjectRequirementV1` removes only its duplicate owning
`canonical_bytes` field and offers a borrowed accessor to its identity bytes.
Other records with that field name are outside this change. The impossible
two-copy disagreement needs no self-comparison through the accessor. Fresh
reverse B construction, full typed requirement comparison and identity validation
remain independent obligations. A tampered typed field or identity must still
reject; do not turn the removed redundancy check into the only validator.

### Aggregate emission and comparison

Borrow shadow sorting records rather than copying every canonical buffer. Keep
all section and initializer rules, duplicate handling and complete ordering.
Use checked temporary-slot accounting and the existing logical sorting policy;
borrowing does not make pointer-vector storage or comparisons free.

The same typed grammar can feed a checked comparison sink instead of a temporary
payload Vec in P's shadow validation **and B's derivation validation**. This is
included in M1's assessment, not an unnoticed later add-on. Each stored and fresh
reconstructed root is checked against its own typed fields, with exact domain,
framing, byte content and final length; root equality and digest validation remain.
An unchecked root slice cannot serve as its own expected grammar.

The sink checks bounds before slicing, compares every expected fragment under
the owning caller's read/comparison policy, and accepts only after `finish`
confirms that no stored suffix remains. Wrong byte, truncated/extra suffix,
missing section and empty-fragment boundaries must discriminate. It avoids an
owning output buffer, not reconstruction, reads or all work. Existing typed
forward/reverse comparisons remain; no materialized reconstruction is replaced
with the authoritative result.

## 3. Surviving sequence: why even this M1 does not fit

The native EI49 runs stop before F returns. The following is a **conditional
source account**, not execution of M1. Use the unchanged scalar chain/cycle
recipes, N = 16,384, and the same 134,217,728 output limit. Favor M1 by deleting
all precursor, collision, sorting-copy and temporary comparison-payload writes,
including both B validation payloads. Even disregard all ordinary typed-field
clones. Retain only these independently constructed flat buffers:

| Surviving population | Multiplicity | Selected output units |
|---|---:|---:|
| Five I1 identity families per definition (125+218+245+365+91 = 1,044), plus final shadow root of 13,615,362 | Two fresh shadows | 61,440,516 |
| Final B requirement identity, 1,077 per definition | Two fresh B derivations | 35,291,136 |
| Those identities, each with 8-byte framing, newly embedded in each final B derivation root | Two fresh B roots | 35,553,280 |
| DirectDefinition subject identity, 170 per definition | Two fresh B derivations | 5,570,560 |
| **Selected mandatory output subtotal** | | **137,855,492** |

This exceeds the limit by **3,637,764** before the excluded work. The B-root row
counts only newly written framed requirement fields, not its whole root. It is
disjoint from the separately returned requirement identities. Likewise, writing
a subject into a requirement does not eliminate the independently returned subject
identity that B's typed record retains.

The first two rows alone are not a capacity forecast. The decisive addition is
the aggregate-root lifecycle the original local-copy assessment did not include.
Both B constructions really occur: F constructs its forward subjects, and P's
independent F validation invokes B's fresh reverse derivation. The stored/fresh
payload-check Vecs are additional operations and have already been generously
removed from this table; they are not either final B root.

Ordinary B field clones alone add a further 38,240,256 under M1's retained clone
contract: two populations of owner125 + declaration218 + semantic99 + parameter
profile634 + result91. The profile634 includes convention245, logical object24
and profile identity365. These are excluded above, not savings permitted by
collision sharing. All A/C work, other I1/B identities, D reconstruction/core/
graph/SCC/index/report bytes, P witnesses and I3 are also excluded. No whole-route
upper bound or physical heap guarantee is claimed.

Consequently, refining a D/P tail estimate cannot rescue M1 under its stated
premises. Such an estimate is required for a broader selected root-representation
successor, but implementing one more local copy deletion first is not needed to
discover this M1 feasibility result.

The surviving downstream sequence is nevertheless identified: D's native
construction and independent-native validation each call
`derive_predecessor_bundle_selected_observed`. Each call remints the shadow root,
runs a fresh reverse B reconstruction and deep-copies all five predecessor
components. Those costs are additional to the table, not another name for F's
two constructions. P's EntryV1 census separately covers retained X/B/R roots,
the temporary eligible-root remint and expected X/B/R remints; its Baseline branch
returns no EntryV1 surcharge. No EntryV1-only amount is added to the scalar
Baseline subtotal. A successor that changes aggregate representation must follow
these actual consumers, not stop at F's local savings.

## 4. Exact consumer and accounting closure for any selected successor

The source paths below are relative to
`src/compiler/callable_materialization/usage_linearity_handoff_v5/`, except I1
which is the sibling `usage_linearity_handoff_v5.rs`.

| Boundary | Current source / required preservation or rebase |
|---|---|
| I1 owner, mint and digest | Sibling I1 `StableCanonicalIdentityV1`, `I1Session::mint_with_meter`, `stable_digest`; strong history, exact byte/digest convention, ordinary deep clones, both metering entrances |
| I1 shadow producers | Sibling I1 `derive_shadow_with_order_selected_observed`, its producer helpers and `canonical_shadow_payload_selected_observed`; both modes, full grammar and charged borrowed sorting |
| B subjects/requirements/aggregate | `i2b_subject_requirement.rs`: `direct_subject_observed`, `mint_requirement_observed`, `derive_with_order_selected_observed`, `canonical_derivation_payload_observed`; no accidental role/default permission changes |
| B reverse validation | Same B file `independently_reconstruct_subject_requirements_selected_observed`; fresh reverse construction, whole typed equality, roots/digests and complete streamed grammar checks |
| D B-account consumer | `i2b_candidate_protocol_meet/i2b_prospective_topology.rs`: `subject_requirement_structural_equality_bound`, `subject_derivation_structural_equality_bound` and `predecessor_components_canonical_bytes`; remove the duplicate field term only if the field is removed; preserve all other child/identity contributions, ordinary deep clones and precharges |
| P F validation | `i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs`: `independently_validate_frozen_source_inputs_selected_observed`; exact mode/source, fresh shadow then A/B/C validation, independent root checks and owner lifetimes |
| P scoped root mint/census | `i2b_candidate_protocol_meet/i2b_prospective_topology/initializer_roots.rs` and `i2p_initializer_accounting.rs`: retained mint writes `x+x+b+b+r+r` become `x+b+r` only when the index copies disappear; update corresponding temporary remints, not unchanged copy/hash/read terms |
| C mutation fixture | `i2b_candidate_protocol_meet.rs`: the test-only requirement remint must construct the new single-owner record; keep typed-field/identity mismatch controls rather than assigning a removed duplicate field |

Use the existing sixteen resource dimensions and observation policy. New length
traversal, sharing metadata, live handles and borrowed sort storage require named
pre-entry/temporary coverage, not a new resource framework or physical-byte claim.
For a future successor, recalculate independent cost expectations from owned fields
and the selected operations, never measured counters. Preserve overflow checks,
failed atomic-charge behavior and source restoration. Any new earlier refusal
must report its actual stage and counters; do not promise historical thresholds.

## 5. Verification contract if implementation is selected later

- Compare old/new stored bytes, digests and complete typed results through every
  newly ported entrance and both modes. Extend the existing domain-prefix test
  through the new emitter; testing only legacy mint is insufficient.
- Retain forced-collision checks, both lifetime directions, ordinary clone pointer
  distinction and forward/reverse construction separation.
- Compare legacy materialization with the new checked sink, including wrong byte,
  missing/extra suffix, empty fragments, exact length and overflow. Test denials
  before each named write/comparison/registration effect and after prior work.
- Independently rederive B/D clone bounds and P root-cost expectations. Preserve
  all baseline component-oracle outputs not legitimately changed by the selected
  representation/account. Keep changed accounting separate from semantic identity.
- Run unchanged source controls and both 16,384 recipes, recording the real next
  endpoint and exact restoration. Do not change tests to accept any later error.
  Apply the owning default/all-feature matrix to changed Rust; local success is
  not independent review, unqualified I3-A completion or I3-B permission.

## 6. This documentary increment's evidence and stop

No Rust, contract grammar, quota, corpus or production phase was changed. The
incoming 43-member supplemental manifest was checked. Its fixed Linux source-root
literal was adapted externally to the exact unchanged Windows source; the original
script/ZIP remain intact. Its 1,136 chunk correspondences, 15 omitted-domain
controls and conditional B arithmetic agree under normal Python, `-O` and `-OO`.
They are reference evidence, not a proposed Rust writer execution.

The selected M1 feasibility calculation is separately reproducible and pinned to
the same source. Native results are inherited only for the exact EI49 Rust bytes;
no full-suite rerun is needed to record acceptance and prepare this proposal.
The source/package preservation checks and documentary-only delta are recorded
in the EI50 handoff. Stop for the concrete scope/lifecycle decision above.
