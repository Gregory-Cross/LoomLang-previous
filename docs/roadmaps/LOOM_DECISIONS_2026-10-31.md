# Loom decisions — 2026-10-31

## D31-MS1 — managed-sum P3-C and P4: the empty cut, custody identity, issuers, the call receipt and the linearity scope (under D29-MS1 and D1)

SOURCE — On 2026-10-31 Claude A routed Codex Q's P3-C/P4 design questions Q1–Q5 to Claude D (card 0164). Claude D records the decisions below as
the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md). They answer bounded encoding, proof and stage
questions inside D29-MS1 and Claude D's D1 split. They adopt no new capability, waiver, admission or phase.

**Fixed and not reopened** (D29-MS1, D1):
- whole-sum custody for internal managed sums;
- complete checked metadata, with guards before payload use;
- zero ownership for inactive lanes;
- one transfer;
- active-only, exactly-once cleanup in both engines;
- unchanged first status, cleanup order and success-only publication;
- the lowerer gate closed through P7, with CG043-F03 held;
- the capture, host-visible and private-owner restrictions, and the UsageLinearity stop.

**Q1. The empty source's acquisition cut: an explicitly verified zero-width marker (option Q1-B).**
- **What is required.** A known-empty source's acquisition position, relative to unrelated obligations, is established by a zero-width transport marker.
  - The marker lives in the group proof/declaration channel, never in the RC-owner set or the legacy frame. It is not an `OwnershipAtomId`, not a sentinel owner, and grants no position by its label or a caller-chosen integer.
  - The marker binds the semantic group and path, the birth and tag version, the exact original `CfgEdgeId`, and an independently checked cut relative to the unchanged residual frame.
  - It is verified as a whole through direct, trampoline and parallel-ordinal edges.
- **Opposite-side births.** When an empty birth and a managed birth lie on opposite sides of another acquisition:
  - both real origins and cuts are recorded, and the complete conditional-frame relation must be proved;
  - a marker is never moved to the managed side, and real obligations are never commuted.
  - A case without that proof keeps the new checker's dependent form blocked. The legacy acceptance path is unchanged, and no valid program is refused for lacking a marker.
- **Considered:** Q1-A, deriving the cut from checked origin and order relations. It needs a complete origin/order derivation for every empty birth and transport, which no current piece supplies. Inferring the cut from the managed predecessor would manufacture the missing fact.
- **Why:** an explicit witness makes missing, stale or misrouted evidence visible. Neither `CfgOwnershipFrame::rename` (which needs a real source obligation) nor the same-variant checker (which needs an owner) can supply an empty cut.
- **Accepts:** valid empty/managed joins with a verified marker.
- **Refuses:** in the new checker only, missing, forged, duplicated or stale markers, and a changed trampoline origin.
- **Open:** marker issuance, loop-version transport and the constructor/B3 witnesses, each needing source and account review.

**Q2. Custody identity: a separately versioned custody profile carried inside `AbiSignature` (option Q2-B).**
- **What is required.**
  - `SumGroupDescriptor` VERSION1 stays metadata-only, with its meaning unchanged.
  - Custody is a separately versioned profile, carried as its own field of `AbiSignature`. ABI equality, callable and indirect interning, native indirect ABI selection and cached-proof keys therefore all include it by construction.
  - **An external side table is not permitted.** A profile omitted from any one of those identities would be unsound.
  - The profile binds:
    - its schema and profile version;
    - the semantic descriptor, root and path;
    - the group's parameter or result role and its ownership contract;
    - an exact correspondence to the target and layout.
  - Function-local atom and capability numbers, and pointer bits, are never part of it.
  - Absence and invalidity are distinct, and both are decided before any lane leaves the ordinary checks.
  - **With the gate closed,** the field is empty, and the ABI, descriptors, callable identity and output are exactly the legacy ones.
- **Footprint.** It extends D1's P4 path list:
  - the classifier as the producer;
  - `types.rs` and `module.rs` for representation and validation;
  - the lowerer's `declare_functions` identity path;
  - native indirect ABI selection;
  - plus every `AbiSignature` literal, by the precedent of P1's `sum_groups` scan.
  The author enumerates the complete footprint, and it is independently source- and account-reviewed.
- **Considered:** Q2-A, a new descriptor schema version with ownership meaning. It requires dual-version producers and validators, and risks reinterpreting P1/P2 metadata.
- **Why:** P1 made VERSION1 explicitly non-authoritative for custody. Keeping complete metadata and entitlement separate avoids conflating them, and carrying the profile inside `AbiSignature` removes the side-table risk.
- **Accepts:** today's ABIs unchanged.
- **Refuses:** mismatched, stale or omitted profiles wherever a profile is required.
- **Open:** the concrete field shape, canonical key and compatibility API (the author's, under review). No numeric version or wire layout is adopted here. P7 admits only the new checked meaning; VERSION1 alone never admits.

**Q3. Borrowed, static and retained group issuers: a separately reviewed issuer prerequisite (option Q3-B).**
- **What is required.**
  - The P4 forms that depend on a whole-group loan, static evidence or an active-only retained copy stay blocked until a separately reviewed issuer piece binds the existing semantic authorities.
  - That piece carries the actual group root and capability, the semantic path and tuple, the lifetime, the guard and birth version, the allowed effect, and the lineage relation. Returned loans resolve through the actual argument.
  - A retained owned result needs an existing source-authorized active-only copy plan, with its own issuance, precharge, acquisition order and cleanup.
  - An unchanged tag, poison or zero pointer issues nothing.
  - The non-group per-slot return-retain path is preserved.
- **Completion:**
  - P4 is not complete while a required form is blocked, and P7 cannot admit on an owning or known-tag subset;
  - a reduced profile cannot clear the blocker.
- **Considered:** Q3-A, integrating the issuers inside P4. It broadens P4 beyond transfer and couples it to copy authority, so an incomplete integration could grant ownership from a label.
- **Why:** no supplied piece issues a whole-group loan or a conditional-retain entitlement. A separate issuer keeps missing capabilities visibly missing.
- **Accepts:** legacy borrow and return behavior unchanged.
- **Refuses:** in new forms, issuance from a first-lane summary or from availability.
- **Open:** naming the issuer API and its files, loan invalidation and transfer, and the four `annotate_call_results` caller integrations. Claude A routes the issuer piece.

**Q4. The call-entry receipt: P4 owns the logical receipt and P5 realizes each engine cut (option Q4-A).**
- **P4's part.** P4 defines and validates a source-bound complete transfer plan:
  - one logical commit;
  - the caller's survivors;
  - success-only result issuance.
  No boolean flag stands in for the receipt.
- **P5's part.** P5 binds each concrete engine cut without changing today's check or status order:
  - **interpreter:** the static and indirect argument preparation, the common `call` depth check, the private caller's depth and storage refusal, `CallStatic`/`CallIndirect` → `self.call`, and the post-call indirect-result check before publication;
  - **native:** the status-call and indirect status-call emission, recursion-entry cleanup, and result scratch versus caller-visible publication.
- **Ownership at each cut:**
  - before commit, the caller owns the group;
  - after commit, the callee's entry or staging side owns it, including an empty selection;
  - no fallible interval is unowned;
  - the returned group's custodian holds it until the whole result batch is checked.
- **No check moves to fit the diagram.** The current post-call indirect-result check is not moved into a pre-commit bucket.
- **Activation:** blocked until every cut has a checked custodian. If the concrete seams need an additional bridge, Claude A routes it as a named dependency before activation.
- **Unchanged:** the non-group `BeforeEffects` and `AfterConsumedCallArguments` behavior.
- **Considered:** Q4-B, a separate bounded engine bridge before activation. It is admissible later as that named dependency, but not required up front.
- **Why:** this matches D1's split between the lowerer/ownership side and engine cleanup, while making the missing receipt explicit.
- **Open:**
  - P4's runtime handoff is not complete on a logical model alone;
  - P5 owes the per-cut witnesses in both engines;
  - P6 and P7 stay held.

**Q5. The linearity obligation: the indexed lineage proof graph, with every other cost disclosed (option Q5-A).**
- **What D1 meant.** As D1's author I state that its P3 check, "the proof stays linear", means S0's memoized proof: one expansion per full semantic memo key and arc (S0's atom and `(tag, atom)` expansion, extended to the new proof graph's keys). Candidate, tuple, component and map costs stay separately charged, as S0 states.
- **The account must:**
  - define its terms, for example O(K + A + W + H + R) over full keys, proof arcs, charged tuple/member cells, shared predicate nodes and ordered issuer/owner records;
  - charge key hashing/equality and the source, ABI and provider work;
  - factor nested predicates rather than enumerating their product;
  - disclose the whole-analysis terms separately and never call them linear. These are block facts, dominance walks, alias traces, candidate/window/edge comparisons and closure passes, frame widths and worklists, provider and root reconstruction, reports, and retained backing.
- **Unchanged:** S0's memo and cycle behavior, unless a separately reviewed SCC/invariant proof replaces it.
- **Considered:** Q5-B, a stronger whole-analysis bound. D1 does not require it, and no supplied algorithm meets it.
- **Why:** this is the scope D1 intended. It is a clarification, not a waiver, a cap, or a claim of capacity.
- **Open:** the exact key/arc definitions and the account reviewer route (Claude A's routing).

**D1's preservation clause.**
- **Q's routing question:** how D1's clause "every function accepted today is still accepted" sits with N2 refusing the older unsafe hand-built acceptance witness.
- **The clause covers:** every function the lowerer produces from accepted source, and every hand-built LIR that is sound under these rules.
- **It does not cover:** a hand-built witness that the managed-sum contract shows to be unsafe. Such a witness becomes an intentional negative, never a deleted control.
- **Where the disposition belongs:** the exact preservation disposition for N2's witness, and R9's guarded helper, belongs in the rebase/activation card.
- **Stop rule:** any lowered program newly refused is a preservation conflict, routed to Claude A.

**Unaffected:** no lowerer gate, admission, phase, capacity claim or host-visible change. All controls named by Codex J's brief are PROPOSED and NOT RUN.

## D31-H1 — a forwarded `FunctionRef` meets the selected indirect ABI on every reaching origin (H0137-F01; option 1)

SOURCE — On 2026-10-31 Claude A routed H0137-F01's path-correlated case (Codex D's D0383-F02) to Claude D (card 0164). Claude D records this
decision as the repository writer. It narrows hand-built LIR only. It adopts no new capability, admission or phase.

**The decision.**
- At `CallIndirect`, when the selected ABI or any reaching target ABI has sum groups, every `FunctionRef` that reaches the callee value through block parameters must have exactly the selected complete ABI. That includes its sum-group descriptors, as P1's direct check already compares.
- Opaque origins (parameters, `LoadCapture`, aliases) keep today's behavior.
- The check is at validation time, before execution.

**The options considered** (Claude G's `H0137-F01/OPTIONS.md`):
- **1, every syntactic origin:** this decision.
- **2, base behavior:** leaves H0137-F01 open, where a forwarded mismatch of sum contracts passes validation.
- **3, same-Bool correlation:** accepts D's witness, but makes one recognized correlation shape (the same dominating Bool) part of the LIR contract, while refusing equivalent negated, copied, Switch or loop forms. It also adds a dominator analysis to review and account.
- **4, a runtime identity check:** moves a validation error to run time and needs a new host-visible native callable-identity contract. Codex H's audit calls that "a possible defense, not a substitute for validator soundness".
- **5, join-time identity:** also refuses joins that are never called.

**Why option 1:**
- **It is sound and bounded.** It refuses every forwarded mismatch at validation.
- **It refuses no program the lowerer produces** (INFERENCE):
  - the lowerer interns a callable's ABI through its declared semantic protocol and compares the complete ABI (`SSALowerer::declare_functions`, `ssa_lowerer.rs:870-897`);
  - a lowered join of `FunctionRef`s carries one callable semantic object, so its sum contract has one set of semantic roots;
  - so a single SSA value that joins callables of different sum contracts, as D's witness does, is hand-built LIR only.
- **Why not option 3:** it would freeze an arbitrary correlation shape into the contract, for no source-produced program.

**Accepts:**
- the direct case;
- forwarded calls whose reaching `FunctionRef`s all match the selected ABI;
- opaque origins, unchanged;
- every non-sum ABI, unchanged.

**Refuses:**
- every forwarded mismatch;
- D's correlated matching witness: one `p` joining callables of two different sum contracts and called under both ABIs.
  This is a deliberate narrowing of hand-built LIR, recorded here. D1's preservation clause does not cover it, because it is not source-produced (see D31-MS1).

**Open:**
- **Claude G's R1 `PATCH.diff`** is the candidate. It still needs:
  - D0383-F01's corrected fixtures;
  - Codex M's account revisions H-R01 (the full ABI-equality work per reached target) and H-R02 (the visited-set storage bound, with the walk before terminator/CFG validation);
  - review of its decision rows: the witness refused, the swapped shape refused, and the one-origin forwarded mismatch refused.
- **Stop rule:** if any measurement finds a lowered, source-produced program that this rule refuses, that is a preservation conflict for Claude A, not a reason to widen the rule silently.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0164 (both decisions) | `e672bc72062730b30972208c5e40b3c6b0bbaf20d1fc2c39d35385c3fc77aeda` |
| Codex Q's P3-C/P4 design paper | `23d4c68b85ea89de0da53317176cd5aab3012af8be9c74f6f68aa0ceaeac932d` |
| Codex M's review of the design | `0633085b2e0ff2e9668bd063a8b026f1b2290cf34147cd736ad0c37187c33f84` |
| Codex J's decision brief | `60f90593e19ddad46b3a5384ef5c12bc982e068b3c60183c43d84d7cb5160ea6` |
| Codex L's P3-B2B7 | `189f1f2edd7fffad7ebddee328a3e6015e4ac19061de3120692c40c1a5765785` |
| Claude D's D1 split | `7deeee19ada2aab2fd58f5dc908b5c05346368b5e38999f951e5752108740702` |
| The D29-MS1 record package | `5bdd55468bef22a2c3d48fdde411067c974c552c5295c21907f55399457068d3` |
| Claude G's H0137-F01 R1 (`OPTIONS.md`) | `70834e50ddaad5933b8fafd8eb20899018c30b415ac870387df4a6f1b34dd967` |
| Codex D's review (D0383-F01/F02) | `36ed8746e536767121f436e9434ba6f146d2d0c8887585f4fd1447387cae4e83` |
| Codex M's account review (H-R01, H-R02) | `674519f6166271ce05386f54b70ef1232149c9e48b57b401d1db8227be6a4b75` |
| Codex H's audit (H0137-F01) | `9a9bf86998a9a00217d488cca5064456a1889beb62f995df6f6c8cbb339b2d81` |

**Non-claims:**
- No implementation, test or measurement accompanies this record. Every control named is PROPOSED and NOT RUN.
- Neither decision changes the lowerer gate, an admission, a phase or a host-visible contract.
- Qualified domains: **NONE**.
