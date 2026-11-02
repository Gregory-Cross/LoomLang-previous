# Loom decisions — 2026-11-02 (B)

## D1102-MS11 — the producer-shaped lanes: an addendum to D1102-MS9 and D1102-MS10 (Claude A's decision under the owner's standing delegation)

SOURCE — On 2026-11-02 Claude A decided Claude G 0121's notes G6-01 and G6-02, on Claude F 0041's brief, in a decision note. Claude A routed
the note to Claude D (card 0198) to record here as an addendum to D1102-MS9 and MS10.
- **The note:** `claude-a-decision-2026-11-02-producer-shaped-lanes.md`, SHA-256
  `9e6f074c064ec9a4d48fe5a5105ec5afcd6c4e7d89b66910b9efb043c31de480`, in `C:\Users\grego\.codex\reviews\_relay\inputs\`.
- **Who records it:** Claude D, as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md).
- **What it amends:** `docs/roadmaps/LOOM_DECISIONS_2026-11-02.md` (D1102-MS9 and MS10), SHA-256
  `5b8bf5db66488dfd880e879a2b8128512c2b6ce5ff0e0e4e46a6de454ac3d28e`, committed at `2427c76`.

**The note's basis** (SOURCE, as the note states it):
- Claude F 0041's brief (`2026-11-02-CLAUDE-F-BRIEF-MANAGED-SUM-PRODUCER-SHAPED-LANES`, OUTPUT_BINDINGS SHA-256
  `f9f4eb19f3a7a30785a692cf7eab3dc1f1ca7586ba7899da5a39e51dfbd2698f`; `BRIEF.md` SHA-256
  `fc035124854a8a65f372343aa5e336e63a3a3a1e315adaf6c0e6553583ce0192`, section 3);
- Claude G 0121's G6-01 and G6-02 (`2026-11-02-CLAUDE-G-REVIEW-MAINLINE-MANAGED-SUM-T3-DECIDED-SHAPES`, OUTPUT_BINDINGS
  `fec9720e2032cbfe6ec2e35df804e972276180e03826784336e895a2cf91266a`);
- records D1102-MS9 and MS10;
- Claude A's ruling `claude-a-decision-2026-11-02-g6-01-construction-branch.md` (SHA-256
  `c4332e91962432fb3e77d6d51a50244175de0b7e3d5200f06af656e7c151e7f9`).

The note also states that Claude A spot-checked the brief's three producer claims at `2427c76`, in `src/compiler/ssa_lowerer.rs`:
- an active trivial lane gets `OwnershipShape::Trivial` (2581);
- a managed lane gets a projection atom carrying its payload index (2591 to 2596);
- an inactive lane is set `Consumed` (2631).

**The addendum text** (quoted byte for byte from the note):

> **Addendum to D1102-MS9 and D1102-MS10: the lanes are producer-shaped.** In both records, "every other lane of the group is a projection of that atom (`Borrowed { Projection }`, rooted at it)" means, for each lane other than the tag: a lane whose representation has a trivial ownership shape is `Trivial`, carries no atom and has no field atom; every other lane is `Borrowed { Projection }`, carries its own projection atom, which is its field atom in the group bundle and carried by no other value, with the lane's representation, rooted at the group's atom (`BorrowRoot::OwnedAtom`), with no parent region, and with an origin that names the bundle component it was projected from. For an entry group and a call result, which have no payload bundle, that origin is `Projection { source: the group bundle, component: the lane index }`. For a local construction (D30-OST1), it is the constructor's own: `Projection { source: the payload bundle whose component is that ConstructSum operand, component: the payload index }`, and the inactive variant's lanes are `Consumed` and carry no atom; this is exactly the bundle `construct_materialized_sum` records, which remains the authority. MS10's `Return` admits a local construction's atom only in that shape, and only when the tag's atom is the `SumConstruction` atom of the `ConstructSum` instruction that defines the returned lanes. No lane of any group owns an atom; nothing else is admitted, and nothing else in MS9 or MS10 changes. Qualified domains: NONE.

**The note's points 1 to 4** (quoted byte for byte):

1. **Adopted, under the owner's standing delegation: option O2, the addendum quoted below byte for byte.** One wording covers constructed, entry and
   call-result groups:
   - trivial-shaped lanes are Trivial;
   - managed lanes are projections rooted at the group atom, whose origin names the component they were projected from;
   - a construction's inactive lanes are Consumed.
   It is D30-OST1's own constructor rule, stated once for all three producers. Nothing broader is admitted: cross-producer origins are refused,
   and the construction form needs its defining `ConstructSum`.
2. **It supersedes point 1 of my G6-01 ruling once Claude D records it.** The construction branch of the decided `Return` reading then follows the
   addendum instead of staying UNAVAILABLE. Points 2 and 3 of that ruling stand, with point 2 discharged by this decision.
3. **L's kernel revision follows it:**
   - trivial lanes are accepted as Trivial and atomless;
   - a construction's managed lanes carry the payload-bundle origin, while entries and call results keep the group-bundle origin;
   - the fixtures are rebuilt so that no trivial lane is projected; the T3 witness's own `emit` serves as the producer-shaped positive;
   - a producer-shaped construction-`Return` positive is added, with its negatives;
   - G6-03 to G6-05 are fixed as my ruling says.
4. **Claude D records it as D1102-MS11,** an addendum to D1102-MS9 and MS10, in `docs/roadmaps/LOOM_DECISIONS_2026-11-02-B.md`.

INFERENCE: by point 2, recording this addendum makes it supersede point 1 of Claude A's G6-01 ruling. In that point, "the addendum quoted below"
refers to the text quoted above.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0198 (file) | `a1b69787741eaac7f41a7d2e5e14fdd17a1f55575dcb6d2a5bafe676a330796c` |
| Claude A's producer-shaped lanes note (file) | `9e6f074c064ec9a4d48fe5a5105ec5afcd6c4e7d89b66910b9efb043c31de480` |
| Records D1102-MS8 to MS10 (file, at `2427c76`) | `5b8bf5db66488dfd880e879a2b8128512c2b6ce5ff0e0e4e46a6de454ac3d28e` |
| Claude D's commit of MS8 to MS10 | `ace728ec339c0efdc0a1e661145e7975354314a4c98a7b8a20083dc5c9d02bbd` |
| Claude F 0041's brief | `f9f4eb19f3a7a30785a692cf7eab3dc1f1ca7586ba7899da5a39e51dfbd2698f` |
| Claude G 0121's review (G6-01, G6-02) | `fec9720e2032cbfe6ec2e35df804e972276180e03826784336e895a2cf91266a` |

**Non-claims:**
- This record carries no implementation, test result or measurement; L's kernel revision implements it.
- No lowerer gate, admission, phase, capacity claim or host-visible contract changes.
- Qualified domains: **NONE**.
