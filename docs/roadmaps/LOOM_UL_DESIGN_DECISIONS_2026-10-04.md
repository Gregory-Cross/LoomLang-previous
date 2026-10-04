# Delegated UL design selections — 2026-10-04

Status: selected paper design, under relay 0078 and the existing delegation to
Codex A. These selections do not authorize UL implementation, issue a readiness
receipt, admit a producer, change a limit, or complete a compiler gate.

The owner’s [Q1–Q5 applicability decisions](LOOM_UL_APPLICABILITY_DECISIONS_2026-10-03.md)
remain controlling. This supplement leaves that dated record and the installed
contracts unchanged. It resolves their subsequently delegated choices, rather
than rewriting their historical “unselected” statements.

## Reviewed design and precedence

The selected design is Claude B’s consolidated UL R1, amended by R2 and R3,
under `C:/Users/grego/.codex/reviews/`:

| Input | HANDOFF SHA-256 |
|---|---|
| `2026-10-03-CLAUDE-B-UL-DESIGN-R1` | `db6f1f2f098bd64a074b507c9a1152f6fbae2da69e4cf5c` — full binding in this decision’s external receipt |
| `2026-10-04-CLAUDE-B-UL-DESIGN-R2` | `dd66538b…` — full binding in the receipt |
| `2026-10-04-CLAUDE-B-UL-DESIGN-R3` | `6fb3d4f9…` — full binding in the receipt |

R3 overrides only the passages it identifies in R2; R2 likewise overrides its
listed R1 passages. R0 and Erratum 1 remain historical inputs to R1. The record’s
external receipt binds every relied design and review member, including the
initial catalogues, rule annexes, staged calls, FND-18 and rejection matrices.

Codex C’s R3 recheck is CLOSED, and Codex D’s is CLOSED WITH NOTES. Codex B’s R2
recheck remains its historical NOT CLOSED verdict: its shared carry residual is
closed by C’s R3 review, and its comparison-debit note by D’s R3 review. This
record does not relabel B’s earlier review or convert paper models into native
results. All proposed compiler controls remain NOT RUN.

## UL-A

| Choice | Selection and reason |
|---|---|
| DC-1 | Use the reviewed `LOOM\0USAGE_*\0V1` domains; keep identities distinct by semantic purpose. |
| DC-2 | Select R1’s tag catalogues with the explicit R2/R3 additions and corrections. Pin their exact grammar in implementation controls; never reuse or renumber a tag. |
| DC-3 | Ordinary occurrences use the definition anchor and exact EA path; controls frame the complete `ControlEquation` coordinate. A display name or reduced coordinate is insufficient. |
| DC-4 | Require an exact elimination context for every Fst/Snd. Select no scalar or capability-bit exemption. This retains the installed contract and fails closed. |
| DC-5 | Issue elimination mode from the logical parameter/body contract through A2R1’s checked plan. UL does not infer it from representation, capability bits or LIR. |
| DC-6 | Select the root-partitioned ancestor-stack sweep of equal-path groups and choice-tagged Phi alternatives, including all R2/R3 corrections below. |
| DC-7 | Elaboration’s product constructor supplies empty-product/Unit equivalence, evidence kind 4. UL checks that upstream evidence. |
| DC-8 | Select the revised annexes’ exact static rule-name tables. |
| DC-9 | Use the precise-free-capture, one-shot generated Curry/Eval realization as the first bounded C6 implementation candidate. The initializer runs first; per-occurrence single-use authority precedes reliance. Borrowed-capture machinery or equivalent scoped access is required when an admitted restricted borrow-only subject needs it, not for every scalar or zero-capture subject. Generated Let helpers acquire no C8 discard promise. This is not a measured capacity result; full accounting and the C6 controls precede integration. A non-closure realization remains a separately scoped alternative. |
| DC-10 | Exhaustively match `MonoCatNode` variants with no wildcard. Cross-check EA’s rule kinds with the pinned one-to-one population; an EA tag table cannot replace UL’s exhaustive match. |
| DC-11 | Retain EA’s exact `structural_path`; do not reconstruct a convenient substitute. |
| DC-12 | Bind the EA-1 primitive registry identity into UL’s primitive registry. |

For DC-6, roots are compared after their own debit; only equal roots proceed to
the separately precharged path phase. One comparison unit is a paired position
(one element from each operand and its comparison) or the terminal end check.
Use checked `min(lengths)+1` bounds. A path refusal retains the paid root work.
Root changes reset the stack; equal paths form one group; ancestor overlap and
choice compatibility are checked completely. Charge sorting, grouping,
comparisons, stack operations, pair tests and scratch at their actual boundaries.
No extra prefix comparison may hide behind a charged grouping operation. UL-C
implements its own reconstruction and applies the same units.

## Callable and UL-B choices

**OD-8: owned declared-function references.** Select owned values with checked
UL-local static capability, rather than manufacturing Static-root borrows. This
keeps callable references within the ordinary ownership model. It is a design
selection: the capability producer, propagation, S-2/E1 entry closure and owner-pinned D01
combination map remain prerequisites. Under Q4, the genuine Static-root borrowing
positive moves to its named later profile when this choice supplies no admitted
Static-borrow subject. An owned reference is never counted as that positive.

**OD-9 / DB-1: CL-1 Part B with r4’s PUBLISH correction.** Select the corrected
composite transaction, while retaining physical intermediate construction and
failure duties. The exact r4 input is
`2026-10-01-CODEX-C-CALLABLE-INTEGRATION/CL1_R4.md`, SHA-256
`225a990142b2c715ba44dbae2f8e85c0d24af5d750963d53f1be3654a7932922`.
At PUBLISH, an existing prior container is retired and its captures plus the
newest argument transfer into the published residual. This paragraph explicitly
selects that correction; citation alone would not. The checked application/stage
producer and its complete census are required before reliance. The exposed
protocol does not gain a new AtMostOnce/Consumed promise.

Intermediate containers are custody records, not additional obligations. A
container is created once and retired exactly once **on each reachable path**.
Normal and recoverable-failure retirement groups are mutually exclusive, and
both must be present when reachable. Each group handles the exact contents;
failure publishes nothing. Apply R2’s kind-18 unwind and R3’s outcome-keyed
bidirectional incidence check. A global one-retiring-group count is incorrect.

| Choice | Selection and reason |
|---|---|
| NL-1 / DB-2 | Retain N-a: ordinary projections and Open classification for captured selected Let uses. Select no new Closed transport here. If D01 needs the captured partial-application family, scope N-b with C7 and the B12 census/account before admission; do not silently admit an Open call. |
| DB-3 | Replace DefIds by exact EA-4 definition coordinates; retain EA’s arm order. |
| DB-4 | Meet owned predecessor capabilities componentwise, with predecessors ordered by complete identity bytes and an explicit arm association. |
| DB-5 | Place an authorized Discard at the end of each arm that abandons an affine value, not at the join. |
| DB-6 | Check declared recursive contracts modularly as a post-fixed point of the body check. This proves partial correctness of finite transitions, not a least fixed point or eventual consumption. |
| DB-7 | The trivial hidden-payload rule depends on the payload’s capability evidence, never its route tag. |
| DB-8 | The loop frame discharges SourceProduct captures at exit; hidden captures stay with their closure. |
| DB-9 | Select D03’s checked-add-after-scalar-closure-construction shape, with overflow and successful alternatives, after entry and cleanup authority exist. The source spellings are still NOT RUN. |
| DB-10 / DB-15 | Attempt D02-A’s C5 duplication pair first, but establish both admission and exposure traces before calling it a FND-18 subject. Preserve D02-B/C7 as the bounded fallback after reporting the actual dependency. |
| DB-11 | HostResult admits scalars and finite products of scalars until a checked host contract admits more. |
| DB-12 | LetBind is a custody move: the initializer’s lineage and Live obligation remain the binder’s. It is not a callable interface. Check its generated single-use helper per occurrence. |
| DB-13 | Select (a), deferred disposition, only for the exact reviewed step-frame payload routes. The rationale and limits follow. |
| DB-14 | Trace the actual producers of `CallableMemberRequirement` and `ControlEquationRequirement` before supporting them. Until that closure, reject them as outside the supported fragment. Tag/adapter presence is not a producer proof. |

DB-13 applies the installed atomic preparation law: current obligations remain
Live during preparation, and transfer/discharge occurs at the non-fallible
commit or exact exit. ULA’s projection rule requires authorized disposition of
abandoned siblings but does not itself require a terminal semantic record at the projection. Within atomic preparation, that record belongs to the exact frame boundary.
Within the reviewed carry context, a projection carries custody to the frame
boundary; it does not publish an ordinary local terminal record. Outside that
context, the ordinary projection rule is unchanged. No primitive, call,
construction or other ordinary rule may consume a current obligation during
preparation. Borrowing, evidenced duplication and checked payload custody moves
remain the selected routes.

Discharge sets are independently derived for each successful injection point
and each failure point. Carrying at one successful point exempts a value only
from that point’s own discharge set. A failure must include every still-owned
current value, including a pending carry, and every prepared payload source already created, frame-owned capture
and live temporary still held at that failure point. Backedge uses K11, not K10. R2’s H1–H3
unsupported route holds remain; H4 is specific to unselected DB-13(b).
Restricted-state controls remain NO SUBJECT until entry closure identifies a
genuine admitted producer. A future need to consume nonduplicable state through
a fallible operation would require reconsidering the installed law; this choice
does not permit that change.

D02-A’s finite entry work must record actual parsing/typing and production-shaped
V5 EA admission for **both** sources, the selected C5 duplication contract-fill and DB-12 authority, C8 issuer
and conformance prerequisites, the exact callable supply, and how both positive
copies end. An unassociated returned callable stays Open. A difference in outer
identity is not the relevant permission change. Require the same compared
operation/protocol shape, then assess the retained P10 criterion after entry
closure. If that criterion needs amendment, bring the concrete amendment to the
owner. This paper record commissions no native run or producer shortcut.

## UL-C and private readiness

| Choice | Selection and reason |
|---|---|
| DC-C1 | Record genuine C-PRIM consumption through a recording handle, lazily at the first dependent rule. A primitive-free subject has a verified empty set, not a missing record. |
| DC-C2 | Put cross-stage status inside R-b and therefore the manifest. Missing EA R-a remains explicit and unverified. |
| DC-C3 | The independent checker may share frozen encoders and static registries, not the producer’s semantic derivation. |
| DC-C4 | Use a separately metered checker sub-session within the whole UL account; destroy it after comparison. Price overlap and avoid recounting producer events. |
| DC-C5 | Name the milestone **W1-UL-PRIVATE-READY**. Naming it issues no receipt. |
| DC-C6 | Receipt identity contains the reviewed semantic references and source/test/review bindings. Timing, counter and machine execution receipts remain outside it. |
| DC-C7 | Bind the companion obligation report to its audited program: disposition at every reachable exit, promotions, loop plans and host disposition. |
| DC-C8 | Keep fault injection in module-local `cfg(test)` hooks, with no public hook. |

Issuing W1-UL-PRIVATE-READY requires a genuine post-switch predecessor,
independent reconstruction, the applicable positive/negative/tamper and budget
evidence, a genuine UL R-b record, and independent peer confirmation. Missing
applicable evidence is not a pass. Only the owner’s named later-profile portions
may use their explicit NotYetApplicable disposition and reopening conditions.

Formal W1-UL remains open until the authorized production transition and its
exit conditions. C9’s owner triggers, C10 prerequisites, TARGET signing’s fresh
EA R-a requirement, physical-discharge evidence and Foundation acceptance remain
separate. No production cutoff, limit, capacity claim or frozen contract changes.

Verification for this record is documentary: checked design/review bindings,
the installed local and loop laws, exact r4 bytes, and repository preservation.
No new native, model or broad-suite result is supplied.
