# EI75: fused writer and one packed-record schedule

Date: 2026-09-29. Scope: executable Python model, source-derived accounting and
documentation. **The revised packed-array candidate is rejected.** This is not
a Rust implementation, positive capacity screen or universal typed-view bound.

## Review disposition and plan

R2 says EI74's selected closed-table/separate-hash negative stands. The reviewer
checked the report, selected source and an independent digest transcription;
EI74 scripts, inventories and logs were not supplied to that review. Its reported
117 gate and 17 accounting controls are not independently reviewed native or
model results. The immutable EI74 evidence is now included alongside EI75 in one
self-contained handoff. Earlier bounded acceptances remain intact.

The selected continuation was one fused construction/hash writer with a concrete
physical descriptor layout, accounting reads and simultaneous retained state
together. No new architecture/adoption round is needed. No Rust may begin until
one candidate has a complete positive sixteen-counter and pre-F reservation
account. Once a mandatory prefix rejects a candidate, unexecuted later totals
remain unknown; finishing them cannot make that candidate fit.

## Exact streaming operation

The current mint constructs `canonical = domain || payload`, then computes
`stable_digest(domain, canonical)`. EI75 preserves the resulting feed
`domain || domain || payload`, with the original four-lane recurrence and the
absolute byte index continuing through domains, frames, child bytes and empty
chunks. Each separately authenticated parent still consumes its complete feed.
No cached child digest or prefix state replaces another parent's child bytes.

The model precharges the complete canonical output, then the complete digest
feed, before writing. Each child byte is loaded once into the emission loop,
written to the one final allocation and fed to all four digest lanes. This
removes the separate child-append traversal, not the canonical-read obligation
of hashing. Bulk append followed by a separate hash is a different schedule.
Failure retains earlier successful debits and does not publish a partial owner.
The collision history shares the final immutable buffer; complete equal and
unequal collision comparisons remain metered. Python's private buffer model is
not proof of Rust aliasing, allocation or immutable ownership.

For F, the unchanged actual mint population is 163,845. Its output is 40,124,664
bytes; the extra initial domain feed is 5,947,556, yielding 46,072,220 hash-feed
units. Equal collision comparisons add 2,768,766. Thus the prospective F
construction subtotal is **48,840,986 canonical reads**, versus EI74's
78,610,762. The 29,769,776 difference is precisely the eliminated duplicate child
traversal. All 184,288,880 lane updates remain; this is not a CPU speedup result.

`stream_writer.py` and `stream_controls.py` supply 36 named controls, including
508 chunk-partition equalities against a separate complete-buffer oracle.
Partitions split domains, length frames and children and insert empty chunks.
Omitting the repeated domain or resetting the offset gives distinguishing
failures. Reused children at different parent offsets are fully charged.
Exact/one-short output, feed, state, collision and retention checks preserve
owner custody, prior debits and sticky refusal; short/excess encodings cannot
publish. These finite controls establish the modeled writer invariant only.

## Physical layout and canonical account

The one screened layout retains an actual descriptor-row array and a separate
packed child-reference array. Each array element is a stored logical cell;
literal scalars are inline. The author reserves every cell and an independent
complete checker visits every cell. A streamed expected row is not an owning
canonical mint. Inferring such a physical layout merely from wire ordinals would
be invalid: this candidate explicitly selects it. An inline/computed-child
alternative does not inherit its cell count or rejection.

The closed E grammar includes F, direct roles, SCC-member copies and compact
graph/local/condensation authority. P behavior has its own complete source
terminal, owner and graph closure: no foreign ordinal, complete E embedding,
usage/profile field or redundant full SCC-authority capsule. Entry-family tags
do not become behavior inputs. Prospective V6/V2 domains distinguish revised
encodings; no new domain or type is installed in Rust.

EI75 corrects one EI74 catalogue annotation: `D.eligibility` has twelve literal
bytes and no children, rather than three child references and no literals.
Both encodings have the same 23-byte row width, so EI74's byte-based negative is
unchanged. The new reference census uses the corrected fields. The original
EI74 script/report is retained unchanged; this is not a native compiler defect.

For N=16,384, chain has K=N−1 calls, R=N components and T=N−1 condensation
pairs; cycle has K=N, R=1, T=0. Let Q=N+K. The complete E body is
`343N + 509K + 66R + 12T + 893`, plus its 25-byte domain. B's closed body is
`121N + 60K + 47R + 12T + 126`, plus its 42-byte domain. X adds 66 to E;
Y is X+B+60. Graph identities remain independently authenticated.

| Selected canonical bytes | Chain | Cycle |
|---|---:|---:|
| G graph | 2,408,482 | 2,408,500 |
| S, all SCC locals | 5,504,877 | 2,474,040 |
| C condensation | 196,642 | 46 |
| A graph authority | 8,175,580 | 4,882,633 |
| E complete topology | 15,237,517 | 13,960,152 |
| B behavior | 3,932,256 | 2,965,719 |
| X exact witness | 15,237,583 | 13,960,218 |
| Y binding | 19,169,899 | 16,925,997 |
| Surviving construction-read subtotal | 128,796,019 | 116,068,736 |
| Construction-output subtotal | 118,572,192 | 106,287,185 |

Those subtotals include each named mint's full hash feed, including repeated
domains, and F's equal collision comparisons. They exclude remaining checking,
ordering, V4 validation and other collisions. **They are neither full route
totals nor available headroom.** I3 source/envelope costs remain in their
separate A/I accounts, never folded into P limits; this candidate does not reach
them. The model retains all sixteen policy rows and refuses a positive gate when
any required total or independent reservation receipt is missing.

## Decisive record prefix

The physical census is:

```text
Rows RE = 10N + 20K + 2R + 47
References JE = 33N + 64K + 4R + T + 51
Cells CE = RE + JE = 43N + 84K + 6R + T + 98
Required prefix = CE author reservations + CE independent visits + 4Q A visits
```

The existing P observer maps both record reservations and visits to SourceRecords.
F retains author and independent traversal/ordinary A replay. Each replay calls
`owner_nodes_by_path_observed` before inactive-site skipping. Counting only its
inner path visit gives Q per replay; outer node visits and input validation are
omitted. Thus this is a lower bound, not a prediction of the first native refusal.
See `i2p_private_candidate.rs`'s observer and F caller chain and
`i2b_candidate_origin.rs`'s replay wrappers, raw replay and owner/path census.

| Mandatory operand | Chain | Cycle |
|---|---:|---:|
| RE rows | 524,315 | 491,569 |
| JE child cells | 1,671,154 | 1,589,303 |
| CE author reservations | 2,195,469 | 2,080,872 |
| CE independent visits | 2,195,469 | 2,080,872 |
| Four A path passes | 131,068 | 131,072 |
| Required SourceRecords | **4,522,006** | **4,292,816** |
| Unchanged cap | 4,194,304 | 4,194,304 |
| Excess | **327,702** | **98,512** |

The 16 schedule controls enumerate the actual chosen array populations, check
complete independent visits, model the unchanged-limit refusal and exact versus
one-short operand guard, and reconcile eight smaller catalogue shapes. They
check this prospective population/account, not semantic reconstruction or native
admission. Both mandatory prefixes already reject this physical layout.

## Residents and lifetime, assessed in the same schedule

The unchanged Baseline fixture recipes have source cells `5N+2K+3`, freshly
materialized V4 cells `4+5N+3K+R` (including all member cells), N fixture ordinals
and sixteen extent cells. The original source V4 is absent on this typed-fixture
path. Resident base R0 is therefore 278,546 chain / 262,168 cycle. A test harness
clone outside P is not silently counted as admission-owned storage or claimed
absent from physical process memory.

The acquisition envelope `4N+6K+64` includes two catalogue scans and two K-key
indexes; with R0 it is 442,444 / 426,072. Its 64 header allowance remains a
prospective envelope. F retains `64N+128` cells with `32N+261` temporary cells,
including four hash lanes and the continuing offset. For D, let I=2N+3K+4 and
J=2K+R+3 surviving canonical buffers. This layout's retained envelope is
`R0 + (64N+128) + CE + 4J + 4I + 128`; scratch is
`3RE + 32(N+K+R+T) + 1024 + 37`. The 37 covers five hash-state cells and at most
32 emitter frames. The old D envelope is replaced, not added to this table.

| Prospective logical envelope | Chain | Cycle |
|---|---:|---:|
| F with caller residents | 1,851,799 | 1,835,421 |
| D retained with caller residents | 4,047,143 | 3,850,656 |
| D author/checker scratch | 3,671,094 | 2,524,376 |
| D combined envelope | 7,718,237 | 6,375,032 |

These engineering envelopes include previously omitted source/V4/fixture
residents and the corrected SCC population. They are **not** independent proofs
of all six reservation maxima, pre-F admission, the scratch-byte gate or physical
memory. Unknown positive terms remain unknown. The record failure suffices to
stop this candidate; no lifetime subtotal can override it.

## Result, evidence and continuation

The writer controls and schedule controls pass under normal Python, `-O` and
`-OO`, with identical reports. The reviewer-supplied digest/arithmetic check is
also reproduced against its original EI71 and EI72/EI73 archives; its original
claim that EI74 scripts were unavailable remains historical review scope.
The combined package includes exact scripts, source pins, commands, stdout,
reports, entry/final inventories and full forward/reverse patch checks. Archive
verification is integrity/reproduction evidence, not source-review acceptance.

Carry the exact fused-writer invariant into the next finite layout account.
Avoid creating a separately stored reference population where bounded inline or
computed children can establish the same complete relationships; such a layout
must enumerate its actual reads, cells, visits, workspace and refusal lifetime.
Do not delete required visits, weaken independent checking, normalize identities
or alter producers to force the resource screen. No preliminary architecture
round is requested, and no unreviewed positive feasibility claim is made.

The ahead-of-Codex callable-readiness packet stays read-only. Separate missing
origin authority from a native Closed replay rejected as `V4ProjectionMismatch`
and from admitted origin authority lacking sufficient usage guarantees. F maps
the projection mismatch to `FrozenSourceFailure`; selected C also checks V4
projection. Existing replay already handles composition, products/projections
and branch joins; initial callable inputs and unsupported returned-origin cases
remain Open. Trace those boundaries before proposing another origin engine.
D1 construction-specific capabilities and D2 whole-environment let lowering must
be assessed with D4; future UL success cannot circularly authorize pre-UL
guarantees. Non-invoking misuse examples remain proposed discriminators, not
executed Loom programs. No D1–D4 change or new admission rule is selected.

Rust, Cargo, both broad suites, real large-route reruns, Kani and Verus are NOT
RUN. Cargo.lock, Rust source, HEAD and the real index remain unchanged. Historical
nonpasses stay nonpasses. EI53, both real large routes, completed-route capacity,
remaining I3-D obligations and I3-E remain open. No commit, push, publication,
cutover, quota increase or unrestricted completion is authorized by this result.
