# Loom decisions — 2026-10-29

## D29-MS1 — the managed-sum boundary: whole-sum custody, option (ii), for Loom-internal managed-sum arguments and results (CG044-F01)

SOURCE — On 2026-10-29 at 13:19 CT the owner adopted Claude A's recommendation on the managed-sum boundary (CG044-F01), the third of three
pending decisions: option (ii), whole-sum custody. This record (Claude D, the repository writer) states that decision. It changes no compiler
path.

**The choice.** For Loom-internal managed-sum arguments and results, the compiler transfers one checked sum group, and the group's tag
determines which payload resources it owns.
- A trivial active alternative owns no resources.
- The tag is an identity carrier, never a pointer to release.
- This changes the compiler's internal ABI ownership meaning. Today each possible environment slot of a function interface is treated as
  independently owned, while sum construction puts the parent owner on the tag.
- The adopted active-only source semantics are unchanged.

**Required properties.** Each one is an acceptance condition for the implementation:
- checked complete-group metadata;
- callee tag guards before any payload use;
- no owner and no release for inactive fields;
- one custody transfer;
- active-only, exactly-once cleanup in both engines (the interpreter and native);
- D's four controls:
  - failure between construction and Case;
  - failure before Case on `Right(42)`;
  - both arms of an `F+F` parameter;
  - a merged-tag sum passed and returned;
- failure status, cleanup order and success-only publication preserved.

**Not admitted:** host-visible managed sums, a new capture profile, oracle policy, an ordinary-compiler cutover or any phase.

**The order of work:**
- **D1 first.** The independent D1 review settles the implementation split and the exact checks before any patch.
- **F03 stays held** until the complete contract works.
- **CG047-F01's local release may come earlier.** The adopted addendum page proposes that a locally constructed owned sum that fails before Case
  be repaired first. That repair keeps today's argument and result ownership and boundary refusals, and it is checked by control C1 in both
  engines. C2 to C4 remain required for the complete boundary contract and must not be enabled by the local fix.
- **Deferred:** the stack and intrinsic-thunk repairs.
- **For D1 (PROPOSED by Claude D's 0100 review):**
  - N1: closure captures as a custody boundary;
  - N2: the option-neutral pieces that may precede the boundary work, each keeping today's refusals as a backstop.

**Context (operational; recorded in Claude A's coordination state):** the same owner message adopted two program decisions. It funds the one
bounded proven-discovery attempt, to start once its prerequisites are real. It also funds finishing Loom's ordinary compile path as a separate
compiler project, starting with a source-and-cost assessment.

**Authority:** the owner record
`C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-29-three-decisions-recommendations.jsonl`.
- The owner's line is "let's go with your recommendations on the 3 decisions": session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, transcript
  line 174666, a human line.
- Its raw-line SHA-256 and the hashes of the decision pages it binds are in the table below. Claude D verified each.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The decision page and contract | Codex A, D0 | `14c48c4a…` |
| The addendum: CG047-F01 and the local release | Codex A, D0 addendum | `0706e944…` |
| Review of D0 and the addendum | Claude D 0100, SUPPORTED WITH NOTES | `8868c138…` |
| Review of the inactive-sum brief, which moved the (i)/(ii) choice to D0 | Claude D 0097 | `9de17216…` |

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| The owner record | `54b31622f7a843fc3fe21449e609af6988ae17bb9b26287d2d8e0fe92287d583` |
| The owner's raw transcript line | `4d7c453a3e37c617490dbcd7e8522e2464ed5980c0f77dd97fefd0179df0e6c5` |
| D0 `OWNER_DECISION.md` | `882fc383122d3922786c253200fea09cfe776f77332251ae6c293ac982348184` |
| D0 addendum `OWNER_DECISION.md` | `c1ddc96cdca7f00d10d693df8adaabfa01b849de9138ffa45856ebf27d6b344e` |
| Codex A D0 OUTPUT_BINDINGS | `14c48c4ae8923d41433bfb080afe0933b6d3dcff7a12df575a635752f223a0bb` |
| Codex A D0 addendum OUTPUT_BINDINGS | `0706e944db64e087f4094802b6a893c8402e9c428766b18a98de5ac541bb4602` |

**Non-claims:**
- This is a docs-only record. No compiler path, test or measurement changes or is accepted by it.
- No implementation of (ii) exists yet, and D1 has not run.
- No host-visible ABI change is admitted.
- Qualified domains: **NONE**. There is no phase, cutover, publication or capacity claim.
