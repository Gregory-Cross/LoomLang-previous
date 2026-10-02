# C3 origin weighting and source census — October 1, 2026

Bounded implementation and design-conformance reviews are complete. The
subsequent verification/documentation follow-up is recorded below for checkpoint
preparation; no phase, capacity, cutover or checkpoint acceptance is asserted.

The entry is F-PRE checkpoint `425187ff41b86b0faa917a3a22caa22fa9e038b0`.
The executed subject is inventory
`3cbb128a0f36c47bbe420bae000b6ac1085bfd60e53c9b25fe85fcf42db9c42c`
(1,031 files). The original final documentation update did not change executed Rust or
Python. The later conformance follow-up changes seven ordinary test-comment
lines only, preserving line counts and all non-comment source; no new compiled
result is claimed for changed Rust bytes. Python remains byte-identical. Full source, commands, logs, failed attempts and bindings are in
[the local C3 handoff](C:/Users/grego/.codex/reviews/2026-10-01-C3-IMPLEMENTATION/HANDOFF.md).

## Selected implementation

Claude B's C3 R1/R2 and Codex B's paper concurrence supply the design.
Codex A selected Q1-a and Q2–Q6 in the handoff's SCOPE.md: logical-record peak
authorization for the new storage, distinct transported-origin weighting,
unchanged source producers and keys, and the conservative retained allowance.
No V4 count check or terminal comparison is retired.

P checks an allocated-node census and independently walks source occurrences.
The early reservation covers overlapping predecessor/fresh topology, structural
workspace, transport checking and both provisional seed buffers before their
allocation. Captured transport seeds are independently requeried and compared
over all nine fields before issuance. Temporary arrays survive the reverse
catalogue check; one is reused in place and the other temporary arrays are
released. The retained allowance is an upper bound, not a measured heap peak.

Per-owner c′ includes path-distinct local constructions, current-closure
contributions and distinct transported origins. K′ combines contributions for
the same helper. Several use/result keys for one transported origin do not
multiply the origin count; their separate seed count still prices storage and
checking. After A, the consuming boundary checks per-owner populations and exact
origin membership before B. Complete identity comparisons, owner lookups
including misses, and bounded search steps are charged before their operations.

Source node kind determines whether an ordinary call must be checked. A missing
V4 association cannot turn it into absent work. A stale lookup index now returns
`MissingOrdinaryCallSite` rather than indexing outside the table. CaptureAccess
waits for an unavailable child result; a present wrong shape or invalid component
is a conclusive refusal. Existing V4 protocol and correspondence checks remain.

## Executed evidence

One isolated GNU 1.96.1 locked/offline build per attempt; final build used
16 jobs, opt1/debug0, assertions and overflow checks, and took 254.8 seconds.
Both the non-test library and test artifacts compiled. Tests ran serially.

- **184/184 exact native selections passed** on the executed subject. This
  includes C2/N1 regressions, C3 authorization/accounting/custody controls, all
  eight controls covering the six retained V4 entrances, and the stale-index
  refusal. The coherent wrong-association corruption preserves numeric (c,K)
  validity and reaches the intended later source-association rejection.
- W1/W2/W2p/W5 connect actual origins to checked catalogue rows: repeated
  transported uses, two constructions of one helper, one shared construction
  at two distinct paths, and tail/non-tail self-reapplication. W2/W2p are raw
  fixtures. W1/W5 use genuine textual acquisitions; their complete P preparations
  use the existing finite EI80 diagnostic budgets, not a default-capacity claim.
- Genuine production-source `forward_call` still compares 85 records per side,
  24 endpoints, fifteen equal channels and zero coverage gaps.
- Fourteen independent Python model controls pass under normal Python, `-O`
  and `-OO`. Eighteen emitted native reservation records independently reconcile
  under each of those modes.
- Both unchanged real 16,384-definition recipes were explicitly executed on the
  existing 512 KiB worker. Both preserve source custody and refuse at
  `FrozenSourceDerivation / I2-P-A canonical output bytes`, limit134,217,728.
  Their I3 construction/check/drop lifecycle is **not reached**.

The large-route refusal counters are:

| Counter | Chain | Cycle |
| --- | ---: | ---: |
| Source records | 759,536 | 759,544 |
| Source canonical bytes | 91,607,197 | 91,607,197 |
| Canonical output bytes before refused append | 134,217,699 | 134,217,699 |
| Canonical ordering work | 1,474,562 | 1,474,562 |
| Reconstruction work | 69,588,954 | 69,558,882 |
| Aggregate work | 297,647,948 | 297,617,884 |

The isolated C3 delta and historical N1/C2 pin drift are separately explained
in `counter-account/ACCOUNT.md` and `HISTORICAL_PIN_RECONCILIATION.md`. The latter
adds the preexisting 4D visits and 537 work omitted from old literal pins.
Updating those observations does not establish a complete capacity account.
The smaller occurrence diagnostic's record/work changes remain explicitly
observational; its canonical/ordering deltas are independently derived.
P1/P4, seed capture/requery and selected owner-lookup controls derive operands
independently. Whole-boundary and search exact/one-short allowances use replayed
debit totals; their independent iteration bounds do not establish an independent
whole-boundary price. That optional strengthening remains open (CF-C3-1).

Memory sampling recorded transient low commit margin, a minimum of390,057,984
bytes available, and no configured sustained warning. Paging and user-interface
responsiveness were not measured; no controlled build-speed comparison is claimed.

## Review and limits

Codex C cleared the source06 implementation/native evidence and original final
documentary inventory. Claude B's final review `f00243c7...` CONFORMS at the
bounded scope with no blocking discrepancy and nine nonblocking findings. The
follow-up below needs its own narrow review. Authors do not grant their own
acceptance. No C3 commit or push occurred.

W3's one genuine-source attempt stops during semantic derivation with an
unsupported non-numeric `let` constant. Its test pass means the finite attempt
was recorded, **not** a two-origin positive or proof that no valid alternative
exists. IR1 records ordinary retained lower bounds2,357/2,351; old and new
predictions saturate. It establishes neither actual insufficient reservation nor
complete fit. Those coverage qualifications remain open without a new producer
or unrestricted fixture search.

All prior failed native/compile attempts and the rejected source04 corrupted
handoff remain in RUN_HISTORY.md. Final Rust comes from source06; no superseded
pass replaces its execution. Broad all-targets/all-features suites are NOT RUN
under the owner's targeted-verification policy. Limits, canonical identity
formats, Cargo.lock, F-PRE's admission limitations, make_adder's capacity/borrowed
record gap, EI53, the two real large-route successes and the complete
sixteen-counter/six-horizon account remain separate. B12 independence and I3-E
cutover are not established.

## Conformance follow-up before checkpoint

CF-C3-8 prompted 95 additional exact regressions on the verified source06
executable: fms1 3/3, transport_lookup 2/2 and D-side tests89/90. **94/95 pass**;
the union with run-06 is **278 passes and one nonpass across279 distinct tests**.
No rebuild or broad suite was needed. `i2pa_tamper_collision_and_checked_overflow_fail_closed`
returns `BehaviorWitnessMismatch` at its unwrap. One exact replay on the retained
F-PRE executable reproduces the same error and source location; all frozen
F-PRE Rust was verified equal to the C3 predecessor. This is a pre-existing,
unresolved nonpass, not a newly claimed pass or a diagnosed production defect.
The inner failing subcase is not identified by that outer result. Both receipts
and preserved sources are in the handoff's conformance-followup directory.

CF-C3-7's counter account now binds the verified source06 diagnostic and owning
run-06 log. Rejected source04 is not used as final evidence. Original leaf
documents remain preserved. Source05's cycle prediction is explicitly historical;
run-06 observed it. The stale diagnostic comment now labels289 as a historical
baseline expression and acknowledges P0/C2 visits without transport seeds.
CF-C3-6's corrected C3-only delta is2N+2D records and4N+130D+254 work; the earlier
+131k figure priced B12-S proper only. Large-route fit remains OPEN.

The following paper controls are deliberately deferred in this targeted profile,
as permitted by the bounded conformance disposition. They remain **NOT IMPLEMENTED**
or partial, not passed or waived. Additional evidence would be required before
claiming any of their specific branches/refusal boundaries as executed:

| Open control | Reason for bounded deferral and exact limitation |
| --- | --- |
| S3-P | Associated-protocol comparison remains in source; no new protocol rule or check retirement. Its own mismatched-protocol negative has not run; seed-protocol checks do not substitute. |
| X-5 | Additional unary declared-self source subject is outside the completed fixtures. Two-stage W5 and raw local containment do not establish L-only/T-empty X-5. |
| O-1'/2'/3' first-refusal recordings | Direct checker omission negatives exist; source identifies the earlier fresh-V4 entrance. No claim of native prepare-level first-refusal recording for those mutations. |
| RC-1 production ceiling and P2 frames | Independently derived fixture peaks and shared Pending helper refusals cover the selected operations. They do not execute the production12,582,912 exact/one-over boundary or the B12 P2 frame path. Those owning controls remain open. |
| Ordinary S3-M | Source checks ordinary Eval membership; current mutations exercise traversal membership. No ordinary forged-non-Eval rejection is claimed. |
| P0 CatConstant exact count | The extra precharged constant lookup is visible in both orders; no independently counted constant-branch fixture was selected. Aggregate pins are not its exact-control evidence. |
| W-5 old-c inequality | Genuine self-transport positives ran, but they do not assert the prescribed same-subject old-c comparison. Retain as partial; no capacity or new CurrentClosure claim. |

These decisions bound this checkpoint's evidence, not a broader acceptance gate.
At E2/E5 the new step-2 node classification refuses before the retained V4
ordinary count sub-operation; no claim that those counts were the refusing check
is made. All V4 checks remain. CF-C3-3's diagnostic label, CF-C3-4's duplicated
child-count helper, CF-C3-5's conservative precharge and CF-C3-9's pre-existing
unchecked construction-table access remain recorded follow-ups without changes.
The full control map, exact omissions, evidence limits and future triggers are
retained in conformance-followup/OMISSIONS_PROPOSED.md and the disposition receipt.
