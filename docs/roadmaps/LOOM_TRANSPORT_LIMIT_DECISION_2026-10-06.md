# Source-transport limit decision, 2026-10-06

**Status: PROPOSED postimage by Claude D; not a repository file until the repository writer applies it after review.**
This is an operational limit decision under the October 5 provisional limits policy. It adopts no Foundation,
capacity, cutover or conformance result. Labels: SOURCE = a checked record or file; PROPOSED = in the patch.

## Decision

1. **Owner instruction (SOURCE).** On 2026-10-06 the owner said to assume the per-program work limit "wasn't derived,
   raise it", and to see how high it can go (Claude A log line 34421, raw-line SHA-256
   `bc7f326f9e7356794f72c268eefa84834e1eaee9dd0458bd3826375b1139be46`).
2. **Supersession (SOURCE).** The September 30 Foundation decision
   (`LOOM_FOUNDATION_DECISIONS_2026-09-30.md`, B12-N1, "Do not raise the cap") is superseded for this limit by that
   instruction. Claude A asked the owner exactly this at log line 35064 and the owner answered "Yes to the question" at
   line 35191 (2026-10-06T23:45:23Z, raw-line SHA-256
   `6c71f375f13f24ac4ce63d8d73736cf53bd2746b4805fd85cb6eb13ae805123c`; copy
   `_relay/inputs/owner-record-2026-10-06-claude-a-lines-35064-35191.jsonl`, SHA-256
   `6e6f6e567148b211789d633b4f483e308447e9f438221d4de957a1331e8e8ec4`). The 09-30 file is not edited.
   The measurement that note asked for is partly done, not discharged: see "What remains open".
3. **New constants (PROPOSED).** `TRANSPORT_WORK_LIMIT = 8_388_608` (Visit and Operation share it; was 1,048,576) and
   `TRANSPORT_RESERVE_LIMIT = 1_048_576` (unchanged), in `src/compiler/source_entry_transport.rs`. A meter denial is
   `TransportError::QuotaExceeded(TransportQuota)` and the B12 diagnostic names the meter and its own limit.
   Both values are provisional and not derived.

## Evidence (SOURCE)

- Codex B (CAP-ATTRIB-01 account) found no derivation of 1,048,576.
- EXP-TRANSPORT-01 (Claude B; HANDOFF `05d345c3fa3ee5d98ab5a80d701d3c805a57e0c17a01cd1aa37fff94017edd91`): with both
  meters raised to 2^30, flat programs of 142, 160, 200 and 225 functions cleared the pipeline cutoff
  (`UsageLinearityAuditUnavailable`) under its working-set rule and with paging; the largest used 1,799,708 work units
  (4.66x under 2^23) and 43,686 Reserve units (4.17% of the old Reserve limit). Realistic K=2 used 335,661 work units and
  refused at EA-4-B ReconstructionWork. The 2^30 runs are not a 2^23 run.
- Codex D's review (`2026-10-06-CODEX-D-REVIEW-TRANSPORT-RAISE-01`, HANDOFF `1beed0d3…`) recommended raising only the work
  meter and keeping Reserve, which is why the constants are separate.

## What still binds

INFERENCE: with the split constants, the transport work meter is no longer the first refusal for the flat programs of 142
to 225 functions that EXP-TRANSPORT-01 completed under its 2^30 settings, because every completed maximum is below 8,388,608
work units and below the unchanged 1,048,576 Reserve limit. That is a replay of recorded charges, not a 2^23 native run, a
full compile, a memory guarantee, or admission of every size in that interval.

This record changes no memory or accounting machinery and no other ceiling: EA-4-C IndependentReconstructionWork and EA-4-B
ReconstructionWork (8,388,608 each), the Reserve limit, the I2-P-A outer `SourceRecords` limit (4,194,304, charged by
transport Visit and Reserve units on that route) and the checker's other structural limits are as before. Memory use can rise
where more work or more programs are now admitted: the raised runs paged, and residency at the new limit is unmeasured. The
231-, 237- and 250-function runs were stopped by the experiment's own working-set rule (its operator calls `taskkill`, `xt.py`
lines 181-187), not by an operating-system failure, and they are not a threshold for all larger programs; they have no
completed transport totals.

The three production callers without an outer transport observer now admit more metered checker work. Semantic-signature
local reconstruction was observed in the old refusal; SSA and native-lowering costs and a per-caller split were not measured.

## What remains open

- The structural occurrence/edge threshold pair and the per-reconstruction Visit/Operation/Reserve split that the 09-30
  note asked for were not produced by EXP-TRANSPORT-01 (Codex D ANSWERS.md).
- Wall time and overlapping resident bytes at the new limit are unmeasured.
- Whether a fixed limit should survive Foundation is a spec question, not decided here.

Account: `2026-10-06-CLAUDE-D-TRANSPORT-RAISE-01-R2/ACCOUNT.md` (SHA-256 `df2e7831399ac3f739920bf62c6a25eb012b87c965bcc672e9ad57abbcef6b4b`), the reviewed correction of the R1 account.
