# EI58 C V2 source-review acceptance

Recorded 2026-09-27 (America/Chicago). Status: **C V2 IMPLEMENTATION ACCEPTED
at its selected, bounded private scope.** The owner supplied the source-review
disposition in this chat and explicitly instructed that acceptance and bounded
completion be recorded. This records that decision; it does not infer acceptance
from tests or issue another semantic adoption.

## Exact accepted subject

- Source inventory SHA-256: `5353979219945e329b152d41a8630a23a3e0b75662c4251e9405b1eb1ff6c6d2` (873 files).
- Review archive: `LOOM-EI58-C-V2-ACCOUNTING-REVIEW.zip`.
- Archive SHA-256: `62b65fd8bbe48c0c848c18fe610dfbfa32c7bbd1d86a5753b71b4b2f25f1e9dc`.
- Source HEAD: `78702e9750f7393d3c5b6863a22cc1588bf8d4d5`; the inventory includes its uncommitted postimages, so HEAD alone is not the accepted subject.

Before this documentary update, the live private checkout matched all 873
inventoried source files. The archive manifest and source members were checked
against that inventory. The original archive, logs, and source-bound receipts
remain unchanged. This acceptance document and current-status edits form a later
documentary postimage; they do not redefine the accepted inventory or claim that
its hash includes this record.

## Disposition and closed holds

The supplied disposition states:

> I accept the bounded C V2 accounting correction and close my previous accounting hold on the adopted C V2 successor.

The corrected copy, validation, and comparison boundaries have no remaining
blocking finding in that review. The complete owned-buffer census authorizes
retained copies, the second canonical assembly, and complete comparisons before
the operations execute. Whole-derivation comparison includes the separately
retained B root without adding the old EntryV1 allowance again. D delegates to
the shared census and preserves its historical overflow mapping. The decisive
implementation is in `accounting_v2.rs`, `canonical_census.rs`, and
`i2b_candidate_protocol_meet.rs`.

The `accounting_v2_tests.rs` controls independently enumerate owned buffers;
their expected amounts do not come from the emitted event total. Exact allowances
complete the named operation. One-short allowances interrupt there with
`ObservationInterrupted`, rather than an unrelated semantic rejection. The
review accepts those controls as sufficient for this bounded correction.

Both the former distinct-owner profile-comparison hold and the subsequent
accounting hold are **closed for the verified finite C V2 route**. Historical V1
owner-profile rejection remains a V1 result, not a renewed C V2 blocker. The
[adopted compatibility rule](LOOM_EI58_COMPATIBILITY_SUCCESSOR_PROPOSAL.md), exact
first-contributor representative, and existing C/D/P version routing remain
selected; none requires another adoption decision. No further repair or review
cycle is required by these findings.

## Corrected P readiness and verification scope

Retain the corrected P readiness evidence with this accepted source. Its changed
counters are expected accounting consequences; preserving C and endpoint
semantics does not require the predecessor implementation's readiness identity.
The owning `i3b_endpoint_tests.rs` regression checks corrected readiness encoding
and source recovery after resource refusal. It remains part of the accepted
subject, not a reason to restore predecessor counters or identities.

The supplied reviewer reports checking the archive manifest, all 873 source
files, the ten-path delta against the previous C V2 package, and command/log
bindings; reproducing narrow and cumulative patch round trips; and rerunning the
seven Python controls under normal Python, `-O`, and `-OO`. Rust/Cargo were
unavailable in that review environment. Native results therefore remain supplied
execution evidence, not an independently reproduced native run.

The disposition accepts the documented task-specific targeted-verification
scope in the [accounting correction record](LOOM_EI58_C_V2_ACCOUNTING_CORRECTION.md).
The omitted all-targets/all-features test suites remain omitted, and the historical
manifest/HEAD-whitespace nonpasses remain nonpasses. Overlapping selected test
groups are not summed as distinct tests. Recording this acceptance does not rerun
Rust or Python tests, convert omitted checks into passes, or reopen the review.

## Bounded completion and retained stop

| Item | Current disposition |
| --- | --- |
| Adopted C V2 compatibility semantics and routing | Already adopted; unchanged |
| Corrected C V2 implementation at the selected finite private scope | Accepted; the two named holds are closed |
| Corrected P readiness and resource-refusal recovery evidence | Retained with the accepted source |
| Unrestricted I3-B/capacity completion | Not established |
| EI53 and both unchanged real 16,384-owner whole routes | Separate, unfinished obligations; required before I3-E |
| I3-C / EA-4 | Stop retained; not authorized by this acceptance |
| Production cutover, Open admission, quotas, Git publication | No authority granted by this acceptance |

This task records acceptance and updates the bounded completion status only.
It neither freezes/commits the dirty checkout nor authorizes the next compiler
phase. The [live roadmap](../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md) and
[active brief](USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md)
carry this same boundary.
