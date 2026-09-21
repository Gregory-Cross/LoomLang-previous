# EI44: retained-root accounting and inherited-leaf custody

September 17, 2026. **Accepted at its bounded corrected finite I3-A scope** by
the supplied EI44 reviews on source inventory
`9cfd05eb5c62e5d35fa55eece282d1d7843929080ff2fbe3a89d7b24f59cdcf5`,
archive SHA-256
`6a936eac577c33a2c3d9512d5f78dd0f26f5f6297bb29850bb6bef5b26da7ce9`.
Both EI43 holds below are resolved on that exact subject. No new root/custody
campaign or D/P replay is required. The large-lifecycle hold remains separate;
[EI45](LOOM_EI45_LARGE_LIFECYCLE_FEASIBILITY.md) assesses candidates, not a
selected production optimization or I3-B advance. The following correction and
verification account describes the submitted subject; historical submission
instructions do not mean another acceptance round is pending.

The supplied EI43 review held acceptance of source inventory
`ca727890f65eaf58825457386d926ee6c4a9ef7a6d8d2008fedb5e8a25c0bcca`.
Its archive SHA-256 remains
`6681a0830544fd54b446edde2e1dcbfc01e87bce9b59a1e2aa880bc03e19abe7`.
The review and exact preimages are retained with this correction's evidence.
Its linked reviewer-generated ZIP was not supplied locally; no execution of
those proposed controls is inferred.

## Corrected operation account

`i3a_entry::root` previously reserved `2 * domain.len()` comparison bytes even
though its delegate hashes the domain and complete retained bytes, then compares
one fixed `StableDigestV1`. The D/P envelope wrappers additionally compare the
Baseline/EntryV1 mode. That was an incorrect category/operand charge, not measured
comparison work or an optimization opportunity.

The corrected wrapper keeps one visit and `domain.len()+bytes.len()` hash reads.
Its explicit private discriminator reserves one lookup/scalar comparison for a
plain identity, two for a mode-aware envelope, and **zero domain comparison
bytes**. All reservations precede the same validator. Mode mismatch still occurs
before digest validation inside that validator; I3 retains its existing malformed
error mapping. Early mode failure may leave reserved hash/fingerprint work unused.
Denied charges remain atomic, earlier reservations remain, and no guarded
validator runs on denial. No redundant byte comparison was added.

The independent accounting regression uses retained roots from real committed
Baseline/Fixture and EntryV1/Production candidates and their actual D, P and
legacy validators. It pins the schema domains, states the seven category values
from the selected operation rules, permits zero comparison allowance, and checks
exact and one-under hash/scalar budgets before delegate execution. It does not
derive expectations from a successful adapter meter snapshot. A corrupted D
root also checks digest failure versus earlier wrong-mode failure and the existing
I3 error mapping. Candidate preservation is checked afterward.

All fourteen retained roots are covered by the three private call families:
six mode-aware D, three mode-aware P, five plain identities. Successful entry
therefore adds **23 I-lane lookup debits** and removes the former
`2 * sum(root domain lengths)` I-lane comparison debit. Reads, writes, visits,
graph/cleanup work, live/peak, A counters and identity bytes are unaffected by
this correction. Exact before/after observations and derivation belong in the
packaged `ROOT-ACCOUNTING-DELTA.json`; they are not transferred from EI43.
The meter implementation, all limits and P's historical counters are unchanged.

## Explicit guarantee allocation

This follow-through selects the review's recommended custody alternative for
the **complete inherited leaf tuple-to-identity relationship**, not merely leaf
digest consistency. D/P's completed producer checks establish it; the sole
immutable six-part candidate preserves it. The [contract §§3 and 5](../compiler/USAGE_LINEARITY_CM_I3_A_PRIVATE_V5_ADAPTER_AND_SCC_V3.md)
now state that allocation instead of promising fresh reconstruction of every
inherited leaf encoding at I3.

I3 freshly enumerates the typed core, compares projected tuple fields and retained
identity bytes with the witness, checks associations, reconstructs graph/SCC/
behavior aggregates using those IDs, independently derives P indexes, and
constructs/checks the new V3 authority. Agreement between retained views alone
does not prove the original ID encodes the tuple. New V3 tuple/encoding checks
are not weakened by preserving a completed inherited guarantee.

The review's proposed two-copy occurrence-path mutation is explicitly unexecuted
and outside the producer premise. It changes core and witness together while
retaining stale leaf IDs. This is not an admitted candidate that I3 claims to
authenticate. The existing witness-only mutation instead tests fresh disagreement
detection. No raw-parts constructor, mutable access, N/V/T replay, P/D rebuild,
or alternate semantic source is added. Accepted predecessor scopes stay closed.

## Three large scopes, no automatic optimization

| Subject | Retained EI43 endpoint | Still open |
|---|---|---|
| Real 16,384-owner chain and cycle | P denies preparatory scalar storage at 8,388,608 bytes, before commit/I3; source restoration checked | Whole source-to-committed-candidate/I3 lifecycle for both shapes |
| 16,384-vertex chain helper | I3 A comparison denial `536,870,566 + 1,104 > 536,870,912`; I counters zero; cleanup succeeds | Successful independent check and full helper lifecycle for this chain |
| 16,384-vertex cycle helper | Construction, independent check, late rejection and destruction complete on 512 KiB | Helper cannot establish real committed-candidate lifecycle at that size |

The successor receipts rerun these same scopes. A first denied request does not
measure the remaining completion cost. Changing P admission would not discharge
the chain helper's independent I3 limit, and passing its first denied comparison
would not prove completion. No ceiling increase, P repair or I3 optimization is
selected by this correction. With bounded acceptance now recorded, obtain an explicit owning disposition
for the outstanding lifecycle obligations; this document does not close them.

## Verification and stop

The review package binds the exact corrected source, independent debit test,
unchanged finite/locality/source-binding/failure-recovery controls, large-scope
observations and mandatory native edit/review checks. Results, counts, exclusions
and hashes are in `RESULTS.json` and `final-review/`; this record does not predict
success. Full EI43 matrices remain evidence only for their original bytes.

Legacy manifest exit **1** (101 historical missing paths), unchanged-HEAD
whitespace exit **2**, and the unrun manual categorical-optimizer benchmark keep
their separate dispositions, never a pass label. No new Kani/Verus or physical
performance result is claimed. Source-keyed external builds keep debug assertions;
no real index, HEAD, frozen specification or prior archive is modified.

Retain the owning adapter, separate Kosaraju/Tarjan SCC paths, grouping/order
checks, V3 grammar, finalized collision indexes and complete-candidate failure
recovery. **Bounded source acceptance is now recorded above; no unqualified I3-A completion,
I3-B, Open admission, public V5/UsageLinearity or completed capacity claim.**
