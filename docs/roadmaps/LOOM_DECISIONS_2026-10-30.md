# Loom decisions — 2026-10-30

## D30-OST1 — the owned materialized sum's tag carries the whole-sum atom (under D29-MS1)

SOURCE — On 2026-10-30 Claude A decided, under the owner's standing decision delegation, to adopt option A of Claude D's decision brief on
the owned sum tag's atom, in the brief's wording. This record (Claude D, the repository writer) states that decision. It lands with the
validator fix it governs.

**The finding (G1).** The SSA lowerer gives a locally constructed owned materialized sum one owned atom, its sum group's, with the sum
layout's representation, and attaches it to the tag lane. The ownership validator's per-value rule required an owned value's atom to have that
value's own representation. So every owned materialized-sum construction failed ownership validation. Claude P found it in CG047-F01 R6, Claude
Q confirmed it, and Claude C's replay observed it on CG047-F01's 10 backend rows.

**The decision.** A locally constructed owned materialized sum has exactly one owned atom, its sum group's, whose representation is the sum
layout's and which is carried by the tag lane (lane 0) of its value bundle; this is the lowerer's existing rule, and it is the authority. The
ownership validator's rule that an owned value's atom has that value's representation holds for every value except this one carrier: it
admits a tag lane whose atom has source `SumConstruction { layout }`, representation `layout.representation`, and is the recorded bundle's
`field_atoms[0]`, and nothing else. Whole-sum atoms from parameters, call results or Case remain refused until D29-MS1's boundary contract
(C2–C4) is complete. No language limit and no phase change.

**Why it follows from D29-MS1.** D29-MS1 adopted whole-sum custody: one checked sum group, one custody transfer, and the tag as the group's
identity carrier. The lowerer's whole-sum atom on the tag lane, and the provenance layer's sum bundles and sum-consume records built on it, are
that rule. The per-value equality was a code invariant that no written contract stated and that predates materialized sums. Nothing new is
adopted.

**Where the exception applies.** Inside a function body: operand use, result acquisition, the ConstructSum, aggregate and environment
replacement sets, terminator authority and in-function CFG edges. Entry parameters, call arguments, closure captures, explicit releases,
dictionary environments and returns keep the strict rule, so D29-MS1's boundary stays unenabled.

**Authority:**
- the owner's standing decision delegation, `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-16-decision-delegation.jsonl`;
- Claude A's decision, card 0142 (`0142-mainline-fix-ost1-owned-sum-tag-atom.md`);
- D29-MS1 (`LOOM_DECISIONS_2026-10-29.md`).

**The evidence table** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| The owner's delegation record | `4279ea8619563475fab426d778c7a86373a244faecdfacbf76b17fa56d5ea3f3` |
| Claude A's card 0142 | `c287237783377bd4ff60edc44efb63ed2576e1b7b6219f1e3964f484d3cd5c25` |
| Claude D's decision brief, OUTPUT_BINDINGS | `ed266935c0af7a88bd59ab5b7b7f63de49e4f65ae701fcaba8df24d504380c51` |
| Claude P's CG047-F01 R6, OUTPUT_BINDINGS | `e10a616343c37157dafc3033494a0541adca8e0a64342b6a590384ff6daa9f01` |
| Claude Q's recheck of R6, OUTPUT_BINDINGS | `4c7d52ee45e1dd3486ea42a650610976c9c6f2621818dea1c79738d1e56bc806` |
| Claude C's 0195 replay, OUTPUT_BINDINGS | `dd9da26039c4fcf2b935d51ccc444e4906a6d6ff3a72b6b54913177ee10ba61e` |

**Non-claims:**
- A whole-sum atom that reaches a tag through an ownership phi (a join) has source `OwnershipPhi`, not `SumConstruction`, and is not admitted
  by this record. Admitting it would be a separate decision.
- No host-visible ABI change, no managed-sum argument or result boundary (D29-MS1's C2–C4), and no change to either engine's release.
- Qualified domains: **NONE**. There is no phase, cutover, publication or capacity claim.

**N1 disposition (Claude A, 10-30).** SOURCE — On 2026-10-30 Claude A decided, under the owner's standing decision delegation, the three
parts of Claude D's decision brief on this record's N1 (an owned sum's whole-sum atom crossing a CFG edge). Nothing new is adopted: D29-MS1
and this record stand as written.
- **(i) The Case arm edge: option (i-A).** The SSA lowerer passes an owned sum group into each Case arm, and into the corrupted-tag block, as
  block parameters carrying the same whole-sum atom; each target records its own bundle, whose lane 0 is the tag parameter and whose
  `field_atoms[0]` is the group's atom. The ownership validator is unchanged: the same-atom edge transfer and this record's carrier admit it.
- **(ii) Owned-sum joins: option (ii-B).** They stay unsupported: a refusal, not a soundness gap. **Open gap:** a lowered program that joins
  two owned sums (an ownership phi carrying the whole-sum atom) keeps refusing, until a D30-OST2 decides a phi-closed carrier when a lowered
  join needs it. CG047's r3 cold chain is re-scoped to same-atom block-parameter transfer.
- **(iii) The order.** Managed-sum P1 lands first; the N1 pieces follow it.

| Item | SHA-256 |
| --- | --- |
| Claude D's N1 decision brief, OUTPUT_BINDINGS | `889bc52b1a2b665e7d80c9ac2f689a3207facfffb37b45741d2adca83f6d50c1` |
| Claude A's card 0149 (the decision) | `81eb61be370a87383896b47218ed2d502e44bbb03c27144ef3e144ea666339a5` |
