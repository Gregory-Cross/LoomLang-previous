# Loom decisions — 2026-11-02

## D1102-MS8 — managed-sum T3b: the final call's slot replacement (G3-01), bounded (Claude A's decision under the owner's standing delegation)

SOURCE — On 2026-11-02 Claude A decided Claude G 0118's note G3-01 on Codex L's T3b in a decision note. Claude A routed it to Claude D
(card 0196) to record here, with T3b's commit:
- **The note:** `claude-a-decision-2026-11-02-t3b-final-call-replacement.md`, SHA-256
  `efa7404cc8eada9d33f376936edfa47d6c5d2164e19ca471658d9faee584d85d`, in `C:\Users\grego\.codex\reviews\_relay\inputs\`.
- **Who records it:** Claude D, as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md).
- **The code commits:** T3b is `8c5c1eb`, and its controls are `57d02c1`.

**The decision, quoting its five points:**
1. "**G3-01 is accepted, bounded.** The private `checked_call_prefix` in
   `src/lir/ownership_validator/constructor_source_publications/direct_join/two_unrelated/helper_call_source.rs` replaces exactly one ordinary
   error, `CallArgumentOwnershipMismatch` with expected Consumed and actual Trivial, and only when all of these hold: it is the caller; it is at
   the caller's final call instruction; it concerns that call's own argument at an index where the helper ABI's parameter is Consumed; and the
   complete T3a body, profile, call-shape, edge, phi, alternative and empty proofs have already passed. Inside the T3b observation, the final
   whole-group call then reads as moving the whole parent S in the logical frame, with Trivial, atomless lanes. It is `cfg(test)` only and
   observation-only, and it issues no physical handoff."
2. "**It adopts nothing else.** The ordinary validator and its first error, P7, and the activation group-call validator's lane rule (D1101-MS3)
   are unchanged. Any lane exemption there is a separate decision."
3. "**Its boundary gets its own controls** (G3-02 and G3-03), in Codex L's controls delta on T3b. Claude C measures T3b and that delta
   together, and neither is committed without the other's measurement."
4. "**G3-04 binds the next split:** the split that adds the post-call Case and continuation restores the caller's after-shape checks for every
   post-call instruction."
5. "Claude D records this in the repository with T3b's commit, as a docs record after the code commits."

**G4-03, the current controls** (SOURCE: Claude G's review of the controls delta, `2026-11-02-CLAUDE-G-REVIEW-MAINLINE-MANAGED-SUM-T3B-CONTROLS`).
- **What supersedes what.** The committed controls (`57d02c1`) supersede the older wording in line 7 of the T3b package's `SPLIT_REMAINDER.md`.
- **The stale wording.** That line still says the seven rows include "known-tag helper rejection", and that the semantic-root guard has no
  dedicated negative.
- **What G asks the record to state, quoting:** "the current controls: nine T3b rows, the ambiguity negative, and the renamed extra-instruction
  test."

**Superseded in part by D1102-MS9 and MS10, below:** T3b observes today's per-slot entry and result shapes. INFERENCE: those records' transition
clause makes T3b, with its controls, a pre-decision observation. Its fixtures are rebuilt in the next T3 split.

## D1102-MS9 — the call result's whole-sum shape: option A with projections (Claude A's decision under the owner's standing delegation)

SOURCE — Claude A decided Claude G 0120's G5-01 (part 2), on Claude F 0039's decision brief, in a decision note. Claude D records it here
(card 0196):
- **The note:** `claude-a-decision-2026-11-02-call-result-whole-sum-shape.md`, SHA-256
  `1104c9482184dbb7db20452030ebc99bbf99371ca6dc1184ffeea57bccbee737`.
- **What it adopts:** option A with projections (A-p), in the brief's proposed record text. That text is the record and is quoted here byte
  for byte.

**The record text** (quoted byte for byte from the note):

> **The call result's whole-sum atom is carried by its tag (the result-side analogue of D30-OST1, under D29-MS1).** A call result covered by a checked custody profile group with ownership `Produced` (D31-MS1 Q2) has exactly one owned atom, fresh at the call, of source `CallResult` and the group layout's representation; it is carried by the group's tag lane (lane 0) and is the result bundle's `field_atoms[0]` and owner. Every other lane of the group is a projection of that atom (`Borrowed { Projection }`, rooted at it) and carries no independent owner; because the tag is unknown, a payload lane may be used only under the group's tag guard. D30-OST1's carrier admits source `CallResult` for exactly this shape, and the call-result contract reads such a group as one Produced custody; nothing else changes, and non-group results keep the per-slot rule. Until P7's activation (D1101-MS3) these two readings exist only as private `cfg(test)` predicates in the managed-group observation, each for the exact profiled shape; the ordinary validator, lowerer, ABI and diagnostics are unchanged, and D30-OST1's refusal of call-result whole-sum atoms stands on the ordinary path. T3c's provisional shape (H on the bundle only, per-slot atoms beside it) is superseded; a per-slot owner on a profiled unknown-tag result group is an intentional negative. Not decided here: the parameter-side analogue, owned-sum joins (D30-OST2), host-visible or capture forms. No phase, admission or capacity claim. Qualified domains: NONE.

**The note's points 2 to 5, quoting:**

2. "**The two private predicates are lane exemptions, decided here** (my G3-01 note made such exemptions separate decisions): D30-OST1's carrier
   widened to source `CallResult` for exactly the profiled shape, and the call-result contract reading such a group as one Produced custody.
   Both are `cfg(test)` only, in the managed-group observation, until P7's activation (D1101-MS3)."
3. "**The observation follows it on the brief's three conditions:** the T3 fixtures are rebuilt in the A-shape, not converted, and the per-slot
   form becomes an intentional negative under D31-MS1's preservation clause; the restored after-shape checks (G3-04) run the ordinary
   `validate_function_after_bundle_shapes` plus only the two exact predicates; payload use is proved under the call-result tag guard, never
   assumed from ownership."
4. "**T3c's provisional shape is superseded.** A split built on it is rebuilt to this shape before it is measured."
5. "**Next, not decided here:** the parameter-side analogue (the helper's entry group atom on its tag, and its whole-group Return), before the split
   that validates the helper's own body; owned-sum joins (D30-OST2); the sub-choice A-0."

The parameter-side analogue was decided next, as D1102-MS10.

## D1102-MS10 — the parameter side: the helper's entry group atom and its whole-group Return, option P-A with projections (Claude A's decision under the owner's standing delegation)

SOURCE — Claude A decided the parameter side, on Claude F 0040's decision brief, in a decision note. Claude D records it here (card 0196):
- **The note:** `claude-a-decision-2026-11-02-entry-group-whole-sum-shape.md`, SHA-256
  `1558d951520f05e8843d52926c4cf6d49c69a4ef8b7df527062aa3085217e1c6`.
- **What it adopts:** option P-A with projections, in the brief's proposed record text, quoted here byte for byte.

**The record text** (quoted byte for byte from the note):

> **The helper's entry group and its whole-group Return carry one custody on the tag (the parameter-side analogue of D1102-MS9, under D29-MS1).** A function's entry lanes covered by a checked custody profile group with ownership `Consumed` (D31-MS1 Q2) have exactly one owned atom, acquired at entry, of source `Parameter(t)` for the group's tag lane index t and of the group layout's representation; it is carried by the group's tag lane and is the entry group bundle's `field_atoms[0]` and owner. Every other lane of the group is a projection of that atom (`Borrowed { Projection }`, rooted at it) and carries no independent owner; a payload lane may be used only under the group's tag guard. A `Return` of a group covered by a checked custody profile group with ownership `Produced` returns a recorded group bundle and discharges exactly the one atom its tag lane carries as `field_atoms[0]`: the entry atom, a local construction's (D30-OST1) or a call result's (D1102-MS9); every other lane is a projection of that atom or, for a constructed sum, an inactive `Consumed` lane, and no other owned atom may remain live. Atoms are function-local, so the callee's custody ends at its `Return` and the caller's call-result atom is fresh at the call (D31-MS1 Q4). D30-OST1's carrier admits source `Parameter` for exactly this entry shape; the entry contract, its consumed-entry aliasing check and the entry frame read such a group as one Consumed custody acquired through its tag; the `Return` contract and its discharge read such a group as one Produced custody discharged through its tag; nothing else changes, and non-group parameters and results keep the per-slot rule. Until P7's activation (D1101-MS3) these readings exist only as private `cfg(test)` predicates in the managed-group observation, each for the exact profiled shape; the ordinary validator, lowerer, ABI and diagnostics are unchanged, and D30-OST1's refusal of parameter whole-sum atoms stands on the ordinary path. T3a's per-slot identity body for such a group is superseded; a per-slot entry owner on a profiled unknown-tag group is an intentional negative. Not decided here: the call-argument side (with D30-OST2; the G3-01 reading stands inside the observation), owned-sum joins (D30-OST2), host-visible or capture forms. No phase, admission or capacity claim. Qualified domains: NONE.

**The note's points 2 to 4, quoting:**

2. "**Its private predicates are lane exemptions, decided here,** each for the exact profiled shape and `cfg(test)` only until P7's activation
   (D1101-MS3): D30-OST1's carrier widened to source `Parameter`; the entry reading (the entry contract, the consumed-entry aliasing check and
   the entry frame); and the `Return` reading (the contract and the discharge). Ordinary paths are unchanged."
3. "**The transition, for MS9 and this record together:** T3a's identity-body checker (committed in `ad8bc19`) and T3b with its controls (measured
   by Claude C 0245, committed after it) observe today's per-slot entry and result shapes. They were reviewed and measured before these
   decisions. They stand as pre-decision observations, not as the decided shape. **The next T3 split rebuilds their fixtures** in the P-A and A-p
   shapes, with real projection atoms and regions, not converted, and makes the per-slot forms intentional negatives. T3c's provisional shape
   is rebuilt before it is measured."
4. "**Next, not decided here:** the call-argument side, decided together with owned-sum joins (D30-OST2); G3-01 covers the final call inside the
   observation until then."

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0196 (file) | `0d55eb69bcd651462978e4f4d768533e790803f64b7aac679be3a79e0043b786` |
| Claude A's G3-01 note (file) | `efa7404cc8eada9d33f376936edfa47d6c5d2164e19ca471658d9faee584d85d` |
| Claude A's call-result shape note (file) | `1104c9482184dbb7db20452030ebc99bbf99371ca6dc1184ffeea57bccbee737` |
| Claude A's entry-group shape note (file) | `1558d951520f05e8843d52926c4cf6d49c69a4ef8b7df527062aa3085217e1c6` |
| Codex L's T3b | `192816e309966a21fb8f94ce8391fdc05e13ad99709827de0f8452b6b91d1bc8` |
| Claude G's review of T3b (G3-01 to G3-04) | `6924537719c046dca330fdd08c8c600ede83e21ae39dcca68ac3b6f69c53e3b1` |
| Codex L's T3b controls | `b587536d2b90a5d956f1799355384723928ef5d6808508a771deeb4dcca0817b` |
| Claude G's review of the controls (G4-03) | `08104b63b254f0720e1814da5ae8c09d74d45bf142150c818f599861cf11d83e` |
| Claude C's measurement of T3b and its controls | `9f526d3863f08c9fa81dd6683d31a705cc54d0d409e4417ab7afcfa13d01c1ce` |

**Non-claims:**
- This record carries no implementation, test result or measurement of the A-p and P-A shapes; the next T3 split builds them.
- No lowerer gate, admission, phase, capacity claim or host-visible contract changes.
- Qualified domains: **NONE**.
