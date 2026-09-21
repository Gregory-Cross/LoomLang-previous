# EI49: canonical materialization assessment and owning decision boundary

Status: **read-only assessment; no output patch selected or implemented**.
The supplied EI48 reviews authorize B access work separately. This assessment
preserves all limits, both 16,384-owner recipes, independent reconstruction,
ordinary deep-copy contracts and the I3-B stop. It is not a new authority document
or an acceptance/capacity waiver.

## 1. Accepted findings and what they rule out

R1's conditional floor is 147,129,790 output units for a selected subset of two
fresh shadows even after excluding all shadow sorting copies and the two later
explicit payload re-encodings. R2's different conditional floor is 144,180,592
after excluding every collision-index and sorting copy while keeping current
precursor production, returned identities and later re-encodings. Both exceed
134,217,728. They have different counterfactual premises: do not add them or
subtract the same operation twice. Neither is an executed endpoint or a complete
capacity theorem. Supplemental calculation/source hashes are retained externally.

The actual sequence is:

1. Producers encode precursor payloads.
2. `I1Session::mint_with_meter` creates `domain || payload` in another buffer.
3. A new digest retains another complete owning buffer in the collision index.
4. Shadow encoding copies sorting populations and appends framed records.
5. Independent F validation freshly reconstructs another shadow, compares the
   complete typed records and roots, and materializes two more shadow payloads.

Passing a Vec by ownership does not currently reuse its storage. Even a prefix
insertion into its existing allocation still moves every payload byte. Allocation
reuse alone therefore cannot erase the current canonical-write work. A genuinely
single-emission producer API is a separate concrete successor, not an accounting
discount inside the existing mint.

## 2. Concrete candidate assessed, not selected

A coherent shadow/collision candidate has three parts:

- Strong collision registration sharing via an immutable `Arc<Box<[u8]>>`
  owner: wrapping the finalized Box moves its pointer, not its canonical bytes.
  Ordinary `StableCanonicalIdentityV1::Clone` remains explicitly deep; outer
  derived Clone implementations must still produce independent canonical buffers.
  Do not accidentally make `I1Session::Clone` shallow either. This is not global
  interning, weak-reference history, or digest-only collision acceptance.
- Sort borrowed slices in `canonical_shadow_payload_selected_observed`, keeping
  the complete byte ordering, duplicate multiplicity, all section/tag/framing
  rules and EntryV1 initializer duplicate checks. Account for borrowed-vector
  storage and ordering; a removed deep copy is not zero-cost temporary storage.
- Retain one exact canonical emitter with an owning sink and a checked comparison
  sink. P's two extra payload constructions could become complete, fallible
  grammar/length/content comparisons against the retained root payloads rather
  than new owning buffers. Fresh reverse shadow derivation, typed comparisons,
  full root-byte comparisons and domain/digest validation remain. This needs an
  explicit contract selection: it is not permission merely to delete checks.

Both lifetimes matter: returned identity bytes survive session destruction, and
session collision history survives the returned identity being dropped first.
Reuse the existing forced-digest collision control. Authoritative and independent
sessions must never share their expected results. Pointer inequality tests for
ordinary application/census clones remain real discriminators, not obsolete tests
to relax for a narrowly described collision change.

The directly affected code is I1's identity owner, minting/collision branch and
shadow encoder; P's `independently_validate_frozen_source_inputs_selected_observed`;
and the EntryV1 observer/census in `i2p_initializer_accounting.rs` and
`initializer_roots.rs`. D's separately contextual predecessor remint remains.
Both the stored-observer mint and caller-callback mint must describe the same
actual operation. I1's local canonical counter already counts each returned
identity once: removing index copies must not reduce that counter again.

P's independently derived successful-return census must change from retained
mint writes `x+x+b+b+r+r` to `x+b+r` only if those exact copies disappear, with
the corresponding one-copy corrections to temporary E/X/B/R remints. Keep
payload production, ordinary deep copies, hash reads and comparisons. Do not
derive expected costs from measured counters. New sharing metadata, allocation
failure/denial order and transient overlap need explicit coverage.

## 3. This candidate is still insufficient: B supplies a disjoint floor

Against current operations, strong registration sharing removes at least
58,458,628 units across the four owner-varying identity families and two shadow
roots. Borrowed sorting removes 26,181,878 from the two surviving fresh encodes.
Replacing the two extra payload constructions removes 53,412,524 including
their internal sorting copies; those internal copies cannot be added again.

Starting instead from R2's already collision/sort-free subtotal, removing only
its two remaining explicit payload writes leaves:

`144,180,592 - 2*13,615,323 = 116,949,946`.

Being below the ceiling is not enough. The unchanged B writer already supplies
another mandatory, disjoint population. For the selected scalar direct definition:

| Item | Exact source-derived bytes |
|---|---:|
| Direct subject identity | 36 + 1 + 8 + 125 = 170 |
| Direct producer identity | 37 + 2 = 39 |
| Candidate requirement payload | 1,040 |
| Returned candidate requirement identity | 37 + 1,040 = 1,077 |

`mint_requirement_observed` first writes the payload, clones it for minting,
mints the final identity, and copies that identity into the retained
`canonical_bytes` field. Excluding every collision copy, that is
`1,040 + 1,040 + 1,077 + 1,077 = 4,234` output units per definition.
One B pass therefore adds **69,369,856** units. The shadow/collision candidate
still has a selected floor of **186,319,802**, exceeding the unchanged limit by
**52,102,074**. All other B work and the second B pass are omitted.

An even smaller cross-check needs only B's 218-byte declaration and 365-byte
profile fields in its precursor and returned identity: adding
`2*16,384*(218+365)` to 116,949,946 gives **136,053,690**, already over the limit.
These are newly emitted B bytes, not a second count of their original shadow
construction. The preserved source-derived Python control parses the domains,
checks both formulas in normal/-O/-OO modes and does not execute a Rust mutant.
Primary verification corrected a one-byte arithmetic error in the worker's first
subject calculation; the original result and correction remain external evidence.

## 4. Recommended next decision

**Do not select the shadow/collision candidate as a complete large-route repair.**
It has plausible representation-preserving local benefits, but it is refuted
even before the rest of the route is included. Neither the output improvement
nor B's lookup repair closes the large lifecycle requirement.

The next owning review should choose between:

1. A separately bounded **producer/materialization successor that includes B**,
   with an exact account of precursor ownership, the duplicated requirement
   canonical field, mint/collision storage, and independent validation. Assess
   the reachable F/D/P sequence together before selecting writes. A domain-prefixed
   single-emission builder or checked immutable canonical view are candidates,
   not adopted APIs; do not silently change canonical content, ordinary Clone,
   charge policy, or introduce a universal identity framework.
2. An explicit **capacity/lifecycle disposition** stating which requirement or
   policy is retained, deferred or changed and what remains necessary for I3-A.
   No requirement or limit changes merely because the engineering cost is high.

This is a concrete decision boundary, not another invitation to implement several
independently evolving copy optimizations. EI49's B change remains independently
useful and reviewable. Its native endpoint is reported in the companion lookup
audit; no unexecuted representation candidate is described as a successful route.
