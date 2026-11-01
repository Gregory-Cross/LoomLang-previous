# Loom decisions — 2026-11-01 (B)

## D1101-MS4 — the lowerer's atomless empty alternative of a managed layout: refusing it is intended until activation (under D29-MS1 and D1)

SOURCE — On 2026-11-01 Claude A routed Codex L's B16B2B1 gate report to Claude D (card 0173). Claude D records the decisions below as the
repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md). D29-MS1, D1, D31-MS1, D31-H1 and D1101-MS1 to
MS3 stand. These records clarify meaning and sequencing. They adopt no new capability, waiver, admission or phase, and do not change what ordinary
compilation accepts before activation.

**The facts** (SOURCE, `mainline/w1-fnd` at `0f97442`):
- **The lowerer.** `construct_materialized_sum` collects the payload's managed source atoms. When there are none it sets `parent_atom = None` (`src/compiler/ssa_lowerer.rs:2485-2491`) and records the construction's whole result bundle with no ownership atom.
- **The shape this produces.** That is exactly what the lowerer emits when a sum whose layout has a managed component is constructed through an alternative whose payload has no managed source. Example: `Right(42) : F + I64`, where F is a closure.
- **The refusal.** `validate_bundle_shapes` refuses every bundle whose representation has a non-trivial ownership shape and no ownership atom: `ProvenanceError::ManagedBundleHasNoAtom` (`src/lir/provenance.rs:1137-1144`).
  - The ownership validator runs this check for every function before its other ownership checks.
  - The existing row `cg043_f03_empty_managed_alternative_still_requires_its_atom` asserts the refusal.

**The decision.** Refusing that shape is the intended behavior until P7 activation; it is not a gap.
- **Where it sits in D1:**
  - It is D1's restriction R-D (CG043-F03): "`ManagedBundleHasNoAtom` and the impossible-arm join".
  - D1's P6 keeps it ("`ManagedBundleHasNoAtom` stays for anything else") with its gate off.
  - D1's P7 lifts R-D only for verified groups.
- **No accepted program is affected.**
  - INFERENCE: the check is unconditional, so no program accepted today contains an atomless managed bundle, whether lowered from source or hand-built.
  - Keeping the refusal until activation therefore keeps "accepts everything accepted today".

**The options considered:**
- **Intended until activation.** Adopted.
- **A gap to fix now in ordinary validation.** Refused.
  - Accepting the bundle before the known-empty witness, the transport proofs and the engine cuts exist would admit an unchecked managed group.
  - It would change ordinary acceptance before activation.
- **Give the empty alternative an owner atom.** Refused. D29-MS1 and D31-MS1 Q1 forbid a fabricated or sentinel owner for an empty group.

**Accepts and refuses.**
- **Accepts:** nothing new in ordinary validation.
- **Refuses:** exactly today's set. ManagedBundleHasNoAtom keeps its message and its first-error position.

**Open.** The lift at P7 (D1101-MS5).

## D1101-MS5 — how P3 proceeds: the known-empty construction is Q1's marker issuer, in the optional analyses and the private driver only

**The decision.** The optional P3 analyses (the K machinery) and the D1101-MS2 private driver may recognize the lowerer's atomless empty alternative, and issue D31-MS1 Q1's verified zero-width marker for it. This is P6's known-empty witness construction, which Codex A's reviewed design merges into K. It is built now, with its gate off.

**The recognition rule.** A bundle is a *known-empty managed construction* only when all of the following hold:
1. Its values are exactly the results of one `ConstructSum` instruction, in order: the tag first, then both regions.
2. The bundle is that construction's recorded bundle.
3. The layout's representation has a non-trivial ownership shape.
4. In the layout's `VariantOwnershipProfile`, the constructed variant has an empty managed-component set.
5. No active payload value carries an ownership atom.
6. The bundle's ownership atom and every field atom are empty.
7. The inactive region's lanes are the construction's Consumed results.

**What the marker carries.** For such a bundle, the analyses may issue a Q1 marker bound to:
- that construction (its birth instruction), the layout, the variant and the semantic group;
- its acquisition cut: the construction's actual position relative to the unrelated obligations of the residual frame at that instruction.

**Restrictions on the marker:**
- Every other check of `validate_bundle_shapes` still runs on the bundle.
- The marker is issued by this recognition only. It is never issued by a label, an integer chosen by a caller, the tag, the layout, or a managed predecessor.
- It is never placed in the owner set.
- Across an edge, a block parameter, a phi or a call, it travels only with Q1's per-edge proof.
- An atomless managed bundle that is not a direct construction gets no marker. This covers block parameters, phis, call results and projections.

**What stays refused until activation:**
- **Ordinary paths are unchanged:** ordinary ownership validation, `LirValidator`, `Interpreter::validate` and storage legalization keep refusing every atomless managed bundle with `ManagedBundleHasNoAtom`, at the same first-error position.
- **The recognizer is never reachable from them.**
- **Analysis output on refused input is not acceptance evidence.** An analysis or driver output for a module that ordinary validation refuses is labelled as such (`ordinary_validation_refuses: ManagedBundleHasNoAtom`). It is observation only.
- **Other refusals keep their error.** Every other atomless managed bundle gets the exact upstream error in the analyses too.
- **Related refusals that also stay:**
  - the lowerer's refusal of a managed/trivial ownership join (`normalize_join_bundles`; Codex A's FIRST_WITNESS);
  - every boundary refusal.

**At P7 activation.** The ordinary provenance check lifts `ManagedBundleHasNoAtom` exactly for a known-empty managed construction that carries its verified marker, and then for its proved transports. It keeps the refusal for everything else. This is D1's R-D lift, under D1101-MS3's activation bar.

**The options considered:**
- **Recognize the construction in the optional analyses and the private driver now.** Adopted. It needs no change to ordinary validation and lets the first real-source witness proceed.
- **Require P6's witness as a separate earlier stage.** Not adopted as a separate stage. The recognizer is P6's witness construction, merged into K and built first.
- **Change ordinary provenance validation now.** Refused, because it changes ordinary acceptance before activation (D1101-MS4).

**Why.** Q1 requires an explicit verified marker and forbids inferring an empty cut from absence alone. The construction instruction is a positive, checked fact: the birth, the variant's empty managed set and the Consumed inactive lanes. So the marker comes from a real issuer, not from a missing atom.

**Accepts and refuses.**
- **Accepts:** in the optional analyses and the private driver only, markers for direct known-empty managed constructions.
- **Refuses:** markers for any other atomless managed bundle. Ordinary compilation is unchanged.

**Open:**
- The recognizer's exact code, and its negatives: a block parameter, a phi, a call result, a managed active payload, a present atom, a mismatched variant and a stale bundle. These are PROPOSED and NOT RUN.
- Its independent source and account review.
- The P7 lift.

## D1101-MS6 — the first witness and the order of K's next parts

**The decision.** K's next parts run in this order. Every part is optional analysis with its gate off, and observation-only through the private driver where the engines are needed.

1. **K-a, the recognizer and marker issuer of D1101-MS5,** with its negatives. All refusals stay unchanged on the ordinary path.
2. **K-b, same-layout mixed origins.**
   - Both real `ConstructSum` publications of one managed layout: the owned alternative, with its whole parent S and S's leaf recipe, and the known-empty alternative, with its marker.
   - Their actual before and after frames and cuts, in both source orders.
   - This extends B16B2B1, which used a different all-trivial layout for the empty side.
3. **K-c, the join.** The complete group declaration on every incoming edge: all lanes and both origins and cuts, the unrelated owner U's phi, and both complete resulting conditional frames. No marker moves, and no owner is commuted. The lowerer's join refusal stays on the ordinary path.
4. **K-d, guard before use, Case consumption, liveness, and B3's prevention of reuse after transfer.**
5. **The T and E parts.** The custody profile inside `AbiSignature`, the issuers, the receipt and the engine cuts (D31-MS1 Q2–Q4). These are exercised through the private driver on Codex A's internal-helper extension of the same witness.

**The first witness.**
- It is Codex A's FIRST_WITNESS: `if c { f = mk_f(x); g = Left(f); u = mk_u(y) } else { u = mk_u(y); g = Right(42) }`, then the join, and `Case(g)`.
- It is producer-shaped hand-built LIR until P7, because the lowerer still refuses the managed/trivial join. Ordinary validation also still refuses its `Right(42)` bundle.
- It is therefore a K and driver subject before activation, and an ordinary positive only at activation.

**Why this order.** Each part supplies the facts the next one consumes: the marker, then the origins and cuts, then the join frames, then consumption, then the boundary custody.

**Open.** Everything that D1's P3–P7, D31-MS1 and D1101-MS3 leave open.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0173 | `4d27165998c9f637795d1b4e3f69dfe2a271599a83cecd57e9b67fe6763cd3e0` |
| Codex L's B16B2B1 (`SOURCE_GATE_REPORT.json`) | `5b11f58a809d2631468df31f4dd550e2434816512e644274712535e5ad4f3ec7` |
| Codex A's P3 organization design (`FIRST_WITNESS.md`) | `4149bcd57476b14f70ad3827b3580e4a3027311993165f5108b1426b5a6094b3` |
| Codex C's assessment of that design | `4a15d298081d739d310b2ac5063cbd6605422f4d3d166481ecbf084074d1e761` |
| Claude D's decision record IV | `d0d0cf7b01c0c9c87f9861bcf846182830462c9088319f66896d1c5571f53935` |
| Claude D's decision record III (D31-MS1) | `659cce4eea55331c3f6148328c885e92fc37d28b1789f5bf9d4cc233d59f6ae4` |
| Claude D's D1 split | `7deeee19ada2aab2fd58f5dc908b5c05346368b5e38999f951e5752108740702` |
| Codex Q's P3-C and P4 design | `23d4c68b85ea89de0da53317176cd5aab3012af8be9c74f6f68aa0ceaeac932d` |

**Non-claims:**
- No implementation, test or measurement accompanies this record. Every control named is PROPOSED and NOT RUN.
- Ordinary compilation accepts exactly what it accepts today.
- No lowerer gate, admission, phase or host-visible contract changes.
- Qualified domains: **NONE**.
