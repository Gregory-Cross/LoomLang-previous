# Loom decisions — 2026-11-02 (C)

## D1102-MS12 — the call-argument side carries one custody on the tag, and owned-sum joins (D30-OST2): option C-A, with J-A named and deferred (Claude A's decision under the owner's standing delegation)

SOURCE — On 2026-11-02 Claude A decided the call-argument side and owned-sum joins, on Claude F 0043's brief, in a decision note. Claude A
routed the note to Claude D (card 0200) to record here.
- **The note:** `claude-a-decision-2026-11-02-call-argument-and-joins.md`, SHA-256
  `39f421a2db7366dcf9271be2d48e35d4e626a5a11b38d757c7342dad10564999`, in `C:\Users\grego\.codex\reviews\_relay\inputs\`.
- **Who records it:** Claude D, as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md).
- **What it extends:** D1102-MS8 to MS10 (`docs/roadmaps/LOOM_DECISIONS_2026-11-02.md`, SHA-256
  `5b8bf5db66488dfd880e879a2b8128512c2b6ce5ff0e0e4e46a6de454ac3d28e`) and D1102-MS11 (`docs/roadmaps/LOOM_DECISIONS_2026-11-02-B.md`, SHA-256
  `f152353f52416a0d35e2c5dc21b648b21a32b0afdfea7fe6882fe8f743ce078f`), both committed at `c7cbf1a`.

**The note's basis** (SOURCE, as the note states it):
- Claude F 0043's brief (`2026-11-02-CLAUDE-F-BRIEF-MANAGED-SUM-CALL-ARGUMENT-AND-JOINS`, OUTPUT_BINDINGS SHA-256
  `8ba9589e8226d309768757cefbad5da35a9af842880df08c88ffe6cee1a49926`; `BRIEF.md` SHA-256
  `70ffd877790b60340828da42c6d77a78382817dd040f7c211e3a84b085be537d`, section 7);
- records D1102-MS8 to MS11.

The note also states that Claude A spot-checked two of the brief's claims at `c7cbf1a`, in `src/lir/ownership_validator.rs`:
- a Consumed call argument must be `Owned` with a unique ultimate root (2979 to 2996);
- the frame consumes one atom per Consumed lane (5397 to 5405).

That per-lane rule is what C-A replaces, for the profiled shape only.

**The record text** (quoted byte for byte from the note):

> **The call-argument side carries one custody on the tag (the caller analogue of D1102-MS10, under D29-MS1); owned-sum joins (D30-OST2).** A call whose callee's checked custody profile (D31-MS1 Q2) has a group with ownership `Consumed` takes, at that group's argument positions and in lane order, the lanes of one recorded group bundle, and consumes exactly the one owned atom that bundle's tag lane carries as `field_atoms[0]`: a local construction's (D30-OST1), the caller's own entry atom (D1102-MS10) or a call result's (D1102-MS9). Every other lane is accepted in its producer shape (D1102-MS11) — `Trivial` and atomless, `Borrowed { Projection }` rooted at that atom, whose use ends at the call, or a construction's inactive `Consumed` lane — and no lane is consumed on its own. The consumed-argument aliasing check counts the group once, by that atom, and refuses any other argument rooted at it; the frame consumes that atom once. The callee's `Parameter(t)` entry atom is fresh, so one custody crosses the call. At a join of one owned and one known-empty alternative with opposite-side births, no ordinary frame or phi joins them: the two complete conditional frames of D31-MS1 Q1 and D1101-MS6 K-c stand, and this reading applies in each — in the owned history the call consumes the tag atom; in the known-empty history it requires the verified marker transported to the call and consumes no owner, the callee's entry atom being acquired all the same, since a trivial active alternative owns no resources and cleanup is active-only (D29-MS1). No marker moves and no owner is commuted. G3-04 (D1102-MS8) means that every post-call instruction passes the ordinary after-shape checks in each complete conditional frame; a merged frame is never formed. A join of two owned sums keeps refusing (D30-OST1 N1 (ii-B)); its phi-closed carrier — an ownership phi carried by the destination tag lane as `field_atoms[0]`, moved from each incoming tag atom, with the destination lanes producer-shaped from it as for an entry group — is the shape D30-OST2 will decide when a lowered join or a witness needs it. Until P7's activation (D1101-MS3) these readings exist only as private `cfg(test)` predicates in the managed-group observation, each for the exact profiled shape; the ordinary validator, lowerer, ABI and diagnostics are unchanged, and the ordinary `CallArgumentOwnershipMismatch` (expected `Consumed`, actual `Trivial`) stays the first ordinary error at such a call. For the decided shape this reading supersedes D1102-MS8's G3-01 replacement, and a per-lane owned group argument is an intentional negative. No phase, admission or capacity claim. Qualified domains: NONE.

**The note's points 1 to 5** (quoted byte for byte):

1. **Adopted, under the owner's standing delegation: option C-A, in the brief's main record text, quoted below byte for byte.** The owned-plus-owned
   join's phi-closed carrier (J-A) is **named and deferred**, not adopted. The brief's alternative sentence is not used.
2. **The brief's correction stands:** T3's caller joins one owned and one known-empty alternative with opposite-side births. That join stays two
   complete conditional frames (D31-MS1 Q1, D1101-MS6 K-c), so C-A and G3-04 apply in each frame, and no merged frame is formed.
3. **Its private predicates are lane exemptions, decided here,** `cfg(test)` only until P7's activation (D1101-MS3): the group call-argument reading,
   in each conditional frame; and the G3-04 per-frame reading.
4. **The next T3 split implements it** for the caller in the decided shapes, and runs the after-shape checks per frame. For the decided shape it
   supersedes D1102-MS8's G3-01 replacement, which stays only as a pre-decision observation; a per-lane owned group argument is an intentional
   negative.
5. **Not decided here:** the J-A carrier, host-visible and capture forms, and loops.

The note's point 6 directs Claude D to record it as D1102-MS12, in `docs/roadmaps/LOOM_DECISIONS_2026-11-02-C.md`.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0200 (file) | `0fd14008d16b3552a6e4e7e7de4f4096eb09fa9424ff2b06b529f4f2bd4a0120` |
| Claude A's call-argument and joins note (file) | `39f421a2db7366dcf9271be2d48e35d4e626a5a11b38d757c7342dad10564999` |
| Records D1102-MS8 to MS10 (file, at `c7cbf1a`) | `5b8bf5db66488dfd880e879a2b8128512c2b6ce5ff0e0e4e46a6de454ac3d28e` |
| Record D1102-MS11 (file, at `c7cbf1a`) | `f152353f52416a0d35e2c5dc21b648b21a32b0afdfea7fe6882fe8f743ce078f` |
| Claude D's commit of MS11 | `24822edf76e6f40f8673bd3753d8e2dbc4860efcc0d247a618cb9179a93a62b2` |
| Claude F 0043's brief | `8ba9589e8226d309768757cefbad5da35a9af842880df08c88ffe6cee1a49926` |

**Non-claims:**
- This record carries no implementation, test result or measurement; the next T3 split implements it.
- J-A is named and deferred, not adopted.
- No lowerer gate, admission, phase, capacity claim or host-visible contract changes.
- Qualified domains: **NONE**.
