# EI39: checked D-result handoff into P

Selection update, 2026-09-16: the supplied EI39 reviews select the narrow
successor with producer-bound F provenance and an actual-P paired control.
[EI40 implementation](LOOM_EI40_CHECKED_D_RESULT_HANDOFF.md) records that
follow-through and its source-bound results, pending acceptance. The proposal
below is retained historically; its raw-F authentication sketch is superseded
by the selected producer-bound issuing interface, not implemented as written.

Status: **source-bound successor proposal; no production change or capacity
acceptance**. Recommend selecting the narrow D-return/P-consumer change below.
The supplied EI38 reviews authorize this investigation, not immediate removal
of checking calls. Keep both smaller [EI38 candidates](LOOM_EI38_CHECKED_INPUT_REUSE_PROPOSAL.md)
unimplemented as standalone repairs; sparse publication remains parked.

The source implication and a conservative logical-capacity account support this
candidate without combining those smaller optimizations. Implementation must
still demonstrate the actual sealed return and discriminating failures. This
does not reopen accepted EI36, EntryV1, EI33 or EI22, change Open admission,
raise any limit, or authorize public V5/UsageLinearity cutover.

## Subject and source map

Input is EI38's 814-file inventory
`1976c2cd35418d9746e22c15e0c0dbac4de6c35a9e0acc9bc1f0aa0b84faee74`,
at HEAD `b01e32dba7489bfe59bed1a28823ad70172f1687` plus retained dirty work.
The incoming selective ZIP SHA-256 is
`e221ed84290ebb36ec3dfde347cbb830e7b4d5e93546435f339e569f39fe58a6`.
Nine of its ten selected retained files match. P differs only by EI37's
inspected `cfg(test)` post-D native-disposition hook. All production functions
relied on below match the retained inspection. The reviews are report-level
recommendations, not independent acceptance of EI37/EI38 source or execution.

Abbreviations below name existing functions/files, not new compiler phases:

- **D:** `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs`.
- **P:** D's `i2b_prospective_topology/i2p_private_candidate.rs` child.
- **R:** D's `i2b_prospective_topology/i2p_complete_reservation.rs` child.
- **N:** `derive_native_with_order_selected_observed` in D.
- **V:** `independently_validate_native_i2b_d_selected_observed` in D.
- **T:** `compare_native_i2b_d_with_v4_selected_observed` in D.

| Existing producer/check | Proposed controlled-consumer guarantee | Still required |
| --- | --- | --- |
| P authenticates F against the exact module/mode before D (P:6005–6039) | Only that authenticated F can enter the new checked constructor under the same reservation/context | All current F authentication, observation and failure behavior |
| D wrapper runs N, then V, then T and assembles their exact outputs (D:14504–14562) | Own the same native, reconstruction report and V4 report; none can be replaced through the checked API | First fresh reverse N, full native comparison, local-protocol validation, witness/report construction and V4 correspondence |
| Selected profile binds module, registries, eligibility and default D limits (R:24–214, 311–319, 486–513) | Consumer gets mode/context from the checked result, never an independent argument | Exact Baseline/EntryV1 selection and reservation/acquisition checks |
| P borrows the result for two censuses, observes peak, then drops F (P:6059–6115) | Same result remains owned and unchanged; F is not retained by the result | Both censuses, bound comparison, peak charge and current drop point |
| Outer D validator's terminal tail (D:14692–14723) | Both entrances use one shared tail | Core, graph, SCC authority, condensation, every SCC record, predecessor and V4 identities; mode and record-visit charges |
| P census/meter reclamation and branch-specific consumers (P:5613–5860, 6116–6158) | Normal raw D products proceed only after checked-result consumption | Independent meter comparison, common restoration, complete Blocked sealing and Eligible-only witness/binding/index/readiness reconstruction |

The ordinary private path currently repeats V and T in P's outer D validation,
comparing each fresh complete report to the stored one. The controlled route
would instead preserve those already completed results. This is not EI31's
removed inner reverse-wrapper cycle, and it is not a self-comparison of stored
reports. General supplied/altered-wrapper validation still executes fresh V,
complete reconstruction-report comparison, fresh T, complete V4-report
comparison, then the shared terminal tail.

## Exact custody, including the authenticated-F premise

`CheckedReservation::derive` currently accepts raw `&FrozenI2paSourceInputsV1`.
Its type alone therefore does **not** establish F authentication. P establishes
that premise separately. The checked-result constructor must preserve it, not
infer it from the reservation's name.

Proposed private API progression (names illustrative, not compiled interfaces):

1. `reservation.authenticate(inputs, observer)` runs P's existing F validator
   with **that reservation's module and mode**. Only success returns a private
   `AuthenticatedFrozenInputs` borrowing both this reservation and these inputs.
   A free-standing authenticated-F marker plus a separately supplied reservation
   is insufficient: authentication under context A must not authorize context B.
2. Consuming that view derives D through the existing full wrapper. It obtains
   module, mode, registries, eligibility and limits from the bound reservation;
   it accepts no replacement context/input arguments. Failure in N, V or T
   returns no checked result. Preserve existing error mapping and charges.
3. Success returns a private, non-Clone `CheckedDResult` owning the **one existing
   wrapper** and borrowing the selected reservation/context. The result lifetime
   is independent of the temporary F borrow. No raw-to-checked conversion,
   public constructor, mutable access, replaceable report or detached marker.
4. Narrow immutable accessors supply the existing post-D censuses and test-only
   disposition observation. Drop F at its current point. Neither accessor nor
   the result retains F, an old I1 session, an observer clone or diagnostic
   payload buffer.
5. P consumes the result inside its existing source-validation failure wrapper.
   Run the shared terminal tail with its bound mode. On success, move the raw
   owned wrapper into the existing P census/meter and authority-preparation
   path; on failure use the existing common rejection/restoration path.

Implement the checked types in a narrow private module with private fields;
expose only the operations above to P. Preserve raw/general APIs where their
current callers need them, but they cannot issue this stronger result without
the authenticated route. There is no universal or persistent validation API.

The initial V checks the actual local protocol coordinates against the semantic
map, including fields intentionally omitted by origin-invocation `PartialEq`.
The constructor clones the exact authenticated predecessors; V then validates
the owned native. Custody of those **same outputs**, not equality with a different
object, preserves this relationship through P. Report scalar fields are also
preserved by custody, not silently excluded from the guarantee.

The immutable module borrow includes the **freshly rebuilt V4 topology** used by
T. It must remain valid until checked consumption finishes. P later restores
the separately retained original topology. Consume/drop the checked token
before that assignment; no token escapes as a claim about the restored module.
The ordinary Prepared/Blocked products retain only their existing identities
and reports. Do not add a canonical identity or serialization for the token.

## Capacity account from completed initial D

This is a **conditional conservative upper bound**, not an executed handoff,
an exact V4 identity length, a physical-memory/time measurement or accepted
capacity result. It uses the corrected EI38 instrumentation run with the
original fixture path, bytes and compilation context. Its receipts, source
inventory and retained executable hash were rechecked; no new compiler build
was needed. Do not use EI38's earlier scratch-path-mismatched run.

Measured completed work for `make_adder`:

```text
First reverse-N entry source bytes                     65,967,047
Initial D complete / P source-validation entry        105,358,921
Completed intervening tail T                           39,391,874
Native stored-side structural bound B                   6,099,675
One completed root-check group G                          701,684
One completed contextual replay group C                 8,539,354
Unchanged source-byte limit                           134,217,728
Available after initial D                              28,858,807
```

B is directly measured by `native_outcome_structural_equality_bound` on the
stored post-D native, not inferred from aggregate comparison work. Its recursive
fields include every native identity buffer occurrence consumed by the terminal
tail (D:2028–2062, 2948–3037). Each minted buffer includes its own validation
domain prefix. Hence native terminal buffer reads **plus domain reads** are at
most `2B`; repeated SCC records are counted separately.

The V4 identity is separate. A useful upper bound follows from already completed
work, without inventing its actual length. In the first completed reverse-N
through V/T interval, two root groups, one contextual group and at least B of
full native-comparison precharge are disjoint and precede V4 payload minting.
Removing those lower bounds leaves at most:

```text
T - 2G - C - B = 23,349,477
```

T's final payload consists of a one-byte tag and three eight-byte-length-framed
children: native identity, projection bytes and V4 topology bytes (D:11550–11568).
The append helper reads the child bytes; I1 minting reads its domain and complete
domain-prefixed identity. For identity length L, these two operations together
read exactly `2L - 25`. Fresh tag/framing emissions are not source reads. Other
work is nonnegative. Therefore `L <= floor((23,349,477 + 25)/2) = 11,674,751`.
The EntryV1 V4 validation domain is **52 bytes**, parsed from its exact Rust
byte literal, not estimated. The surviving terminal bound is:

```text
U = 2B + L_upper + 52                         <= 23,874,153
105,358,921 + U                              <=129,233,074
Headroom under unchanged 134,217,728 limit      >= 4,984,654
```

The subtracted completed groups establish an upper bound on a retained buffer;
they are **not** separately claimed savings. The proposed path starts at the
completed D boundary and retains its entire existing computation. It removes
only the later repeated V/T plus their fresh-report comparisons. No EI38 input
factoring, counter refund or discounted charge for executed work is included.

### Other categories and ownership

The unchanged initial D counters are bounded componentwise by EI38's later
observed denial prefix, because the counters are monotone. Use that deliberately
loose prefix for categories other than the exactly measured initial source
bytes. The retained tail adds no canonical writes, ordering, mint/session work
or new semantic objects. It adds four operations (outer entrance plus three
mode checks) and one record visit per SCC record. Each record contributes at
least its 27-byte domain to B, so the visit count is at most `floor(B/27)=225,913`.

| Category | Conservative proposed endpoint bound | Unchanged limit |
| --- | ---: | ---: |
| Source records | 245,013 | 4,194,304 |
| Source canonical bytes | 129,233,074 | 134,217,728 |
| Canonical output bytes | 109,401,860 | 134,217,728 |
| Canonical ordering work | 15,069 | 134,217,728 |
| Reconstruction work | 124,420 | 134,217,728 |
| Aggregate work | 267,587,679 | 536,870,912 |
| Peak live authority records | 1,126 | 12,582,912 |

The other nine counters remain zero on this Blocked branch: owners, occurrences,
concrete relations, open dependencies, iterations, path components, SCC records,
SCC references and derived-index entries. Their existing limits also remain.
All sixteen explicit bounds and margins are retained in the external arithmetic
receipt. This calculation is specific to this fixture; it does not predict
Eligible-side costs for other programs.

The peak premise is an unchanged logical ownership schedule, not free evidence.
The temporary authenticated view holds two shared references; the checked result
moves the existing wrapper and holds a context reference. Neither adds another
owning authority generation or keeps F alive. The reservation already survives
through source validation today. Existing censuses remain authoritative; do not
hide a new owning record, heap allocation, observer handle or canonical payload
inside the wrapper and continue citing this bound. No production count scan is
added just to reproduce this external calculation.

Initial D's local/session limits already completed. The retained tail starts no
D construction or I1 mint session, so it adds no such local work. Keep the current
reservation formula, independent checking, fixed 8 MiB acquisition allowance
and admission ceiling unchanged. The Blocked branch only moves existing fields
into the sealed rejection after meter/census reconciliation; it does not execute
the Eligible witness stage. Any added charged operation, longer lifetime or
new output in the concrete patch must be included before relying on this bound.

## Proposed patch boundary and required implementation evidence

The requested successor is **D's checked return guarantee together with P's
controlled consumption**, not a D-only optimization. Expected production paths
are D (shared terminal-tail factoring), R (authenticated construction and sealed
result custody) and P (authenticated entry, read-only census access and checked
consumption). Existing source-eligibility, diagnostic and reservation tests can
host the bounded controls. No canonical grammar/domain, baseline formula, public
IR or general-wrapper acceptance rule needs changing. Keep governing frozen
contract bytes unchanged; record an explicitly selected successor responsibility
in the active audit rather than retroactively rewriting its predecessor.

The governing [D contract](../compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md)
sections 4, 10 and 11 still require valid complete outcomes, checked resource
accounting and terminal-only V4 correspondence. The [P contract](../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md)
sections 4 and 16–18 still require exact predecessor reuse, stable failure
boundaries, transactional restoration and independent provisional-authority
reconstruction. The requested successor changes how the controlled first
source-validation entrance obtains its D-result guarantee; it does not waive
the separate section-18 Eligible reconstruction or authorize stored values as
expected witness/index/readiness authority.

Implementation must retain both `EligibilityValidation` and
`SuccessfulSourceValidation` injection points and the existing observed-error
mapping. Failures before D returns remain under the current derivation boundary;
terminal failures remain source-validation failures. Every exit restores the
original source/topology. The continuing path still releases the observer before
reclaiming the sole meter. No checked handoff bypasses post-D census/peak or
independent meter checks.

Required discriminators (not executed in EI39):

1. Invalid F cannot produce an authenticated view. The API cannot combine a
   view/result with another reservation, native, report, module, mode, profile
   or fresh V4 subject. Demonstrate the no-substitution API/visibility boundary
   and keep applicable changed-context general-validator negatives.
2. Initial V finishes but initial T is denied: no checked result is issued.
   Retain a direct witness that the first reverse-native comparison executed;
   reuse existing observation/failure hooks, not a new injection framework.
3. After a checked result exists, denial in the retained terminal tail and the
   existing later failure injections reject with exact source restoration.
   Verify F dropped at the same point and meter/census reclamation succeeds.
4. On small completing subjects, retain the general validator and reject a
   changed reconstruction-report scalar, changed V4-report scalar and invalid
   actual local protocol coordinate. Preserve full general report comparisons;
   do not substitute self-comparison or capacity failure for these checks.
5. Run the unchanged eight-source corpus. Preserve `forward_call`, composition,
   scalar and earlier-negative endpoints. `make_adder` must reach the actual
   **fully checked sealed BlockedSource**, retaining complete blocker records,
   occurrence/dependency bindings, multiplicities, reports and restoration.
   EI37's kind-only diagnostic is insufficient as that oracle. Check the sealed
   result against independently checked complete expected content/local bindings,
   not merely another kind list or a weakened "any later error" assertion.
6. Record actual final counters in every category under unchanged limits and
   independent census checks. Preserve source-bound baseline/Entry regressions
   and the applicable Rust implementation review matrix. If a different real
   blocker remains, report its exact continuation without expanding this patch.

## EI39 verification and stopping point

This increment changes only this proposal, the live roadmap and the active lane
brief. Evidence is retained under the task's external `ei39/`: exact preimages,
input reviews/ZIP, scope routing, source/receipt applicability, arithmetic checker
and its normal/`-O`/`-OO` results, changed postimages and preservation receipts.
The checker verifies operand/receipt integrity and arithmetic; the source
implication, disjointness and ownership analysis are explicitly model judgments,
not automated formal proofs or independent human acceptance.

No Rust edit, new compiler execution, full-suite rerun, Kani/Verus claim, Git
publication or gate completion occurs here. Existing compiler receipts remain
on their own source subjects. **Next: select this exact D-return/P-consumer
successor, then implement and run the named controls.** No further architectural
planning or small-reuse experiment is indicated by the current evidence.
