# TARGET/O0 R1 draft integration

Status: **applied drafts, not installed contracts**, October 1, 2026. The owner
approved the consumed-policy scope, separate successor file and deferred cutoff
decision, then supplied the audit-time recording and explicit N/A refinements.
This records those choices without advancing production or changing Rust.

## Selected decisions

| Decision | Disposition |
|---|---|
| D-G2a(i) | Signing verifies exactly the policy components actually consumed by relying audits. Missing required records reject. Target integrity and runtime/primitive baseline admission remain separate. No new policy values are selected. |
| D-G2b I-1 | Each audit receives policy through one target-free recording handle. The handle records each component before use; publication seals the complete audit-time record. Direct unrecorded reads must fail. No later reconstruction from output, surviving records or session settings. The API, schema and account remain implementation work. |
| D-G2c dependency | Retain the R-a planning route: EA's V5 manifest record requires the owner-authorized C10/I3-E switch. Therefore no positive TARGET/O0 evidence precedes C10 under this route. An expanded UL-C record of EA- and UL-consumed components is an unselected alternative, requiring authoritative proof of EA consumption. |
| D-F10c / M1 | Create a separate successor draft. Preserve the pinned base byte for byte. M2 in-place migration is not authorized. Applicability/crosswalk installation is still pending. |
| D-F12e | Deferred. The production cutoff and its current seal remain unchanged; reopening needs separate authorization of the concrete change. |

Other proposed defaults remain unselected, including G7 search availability/default
mode, regression-type coexistence details, wrapper layout and check-order finalization.
The present work selects no callable guarantee, optimization policy or phase exit.

## Applied material

- [Assembled optimizer successor](../../CERTIFIED_OPTIMIZER_PHASE_CONTRACT_successor-r1-DRAFT.md)
  preserves unchanged predecessor clauses and incorporates E1–E10.
- [Target-signing association](TARGET_SIGNING_ASSOCIATION_DRAFT.md)
- [Checked OriginalRetained amendment](ORIGINAL_RETAINED_AMENDMENT_DRAFT.md)
- [Transition and rejection matrix](TRANSITION_REJECTION_MATRIX_DRAFT.md)
- [Typestate correction overlay](TYPESTATE_DOC_CORRECTIONS.md)
- [Stops and decisions](STOPS_AND_GAPS.md)

The predecessor [optimizer contract](../../CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md)
remains SHA-256 `5b83dc46c7352d26965882a7f26275ec9a3674557c58f54c960c1a63b0ebeeda`.
The pinned [typestate document](../../pipeline-typestate-v1.0.md) is also unchanged.
The overlay is a scoped correction inventory, not an installed typestate successor.

## Review refinements

1. **N1:** O0 compares exactly the consumed components recorded in the signing binding.
   Row 2b is **N/A** when there is no qualifying verified non-primitive component.
   Its record must give that reason and the reactivation trigger: the first such
   component recorded by a relying audit and verified at signing. N/A contributes
   no pass and is never a silent zero selection. Applicable empty selections fail.
2. **N2:** R-a's C10 dependency applies to all positive TARGET/O0 evidence. The
   alternate UL-C route cannot invent earlier EA consumption after the audit.
3. **N3:** Matrix 2c fires **at** signing step 7; the grouping says “at or before”.
4. **N4:** C2 G3 may make the orphan-constructor runtime witness unreachable on its
   checked source path. Source and field seals still enforce non-planning signing.
   Unreachability is not a native pass or unrestricted raw-module coverage.
5. **N5:** Structural claims apply to the **non-test build, under every feature set**.
   Test-only regression artifacts require the named seals. This is a requirement,
   not an all-features execution claim.

The audit-time recording negative is specified in matrix §1B. The future audit must
reject an unrecorded policy read at its intended boundary; an unrelated subsequent
rejection does not satisfy it. Every proposed successor control remains **NOT RUN**.

## Provenance and verification scope

Original R1 files are preserved in
`C:\Users\grego\.codex\reviews\2026-10-01-CLAUDE-A-TARGET-O0-DRAFTS-R1`.
Independent delta review:
`2026-10-01-CLAUDE-B-REVIEW-TARGET-O0-R1\REVIEW.md`, SHA-256
`65ca47938f183dba844c786ecb53187d9b610827519f059d87203b7ad00487cd`.
It resolved all twelve original findings and found no new Medium-or-higher issue.
It covers the original R1; integration checks cover this applied revision separately.

All seven R1 deliverable hashes and all 42 repository paths in the original
[relied-file inventory](RELIED_FILES.txt) were rechecked before integration. They
match; none overlaps the dirty C2 source. The original
[finding dispositions](FINDINGS_DISPOSITION.md) are copied unchanged as provenance,
not as a new review of this revision. Source citations retain their original bound
snapshot meaning rather than claiming the entire dirty tree equals HEAD.

Integration receipts, the exact before/after delta and preservation checks are at
`C:\Users\grego\.codex\reviews\2026-10-01-TARGET-O0-DRAFT-INTEGRATION`.
Verification is documentation-only: source hashes, predecessor preservation,
decision consistency, links and whitespace. No native build or test is needed for
these drafts. No commit, push, freeze, contract installation or cutoff reopening
is performed by this work.

The old `i2pa-r1` route still has historical pin mismatches. It is not authority
for this successor draft and is not silently repinned here. P38's C2 contract
placement and S-1's EI77 placement have separate dispositions; restoring one pin
does not establish 41/41 authority verification or authorize v0.5 installation.

## Later S-1 disposition

The subsequent owner-selected [S-1 = R-A placement](../../../audits/LOOM_S1_P38_DOCUMENT_PLACEMENT_2026-10-01.md)
restores the other pinned predecessor and carries its two EI77 hunks in a separate,
un-routed addendum. The new route check passes 41/41. The intermediate mismatch
reported above remains the original integration result; its receipt is unchanged.
This later documentary check does not install these TARGET/O0 drafts.
