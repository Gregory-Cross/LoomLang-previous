# Preserving constructors and matching

The Loom Compiler and Execution Contract. This informative companion follows the Language chapter's [Choice and Direction examples](../language/04-avs-constructors-and-matching.md). It introduces no governing rule, artifact schema or new implementation authorization.

## 1. Keep the bound constructor as the semantic subject

Binding identifies Choice, its Full constructor and the arm-local field binder. Elaboration follows those identities into the exact binary coproduct and product structure. Construction follows the selected constructor's semantic injection path. Matching eliminates the resulting coproduct through categorical `Case`; field extraction follows the selected arm's semantic component paths. A later pass cannot rediscover Full by its display name or substitute a same-spelled constructor owned by another declaration (`TARGET-PIPE-002`; `TARGET-AVS-002/003/005`).

```text
Empty source form
    -> introduce Empty's Unit alternative

Full(3)
    -> evaluate the I64 payload 3
    -> introduce Full's I64 alternative carrying 3

match item
    -> evaluate item once
    -> eliminate through complete Case
    -> supply only the active payload to the selected arm
```

The Unit in the Empty route is its nullary semantic payload, not a fabricated source argument or a general signature placeholder. Construction and elimination must agree about the same injection path. For Full(3), the Full arm receives its I64 payload; the Empty arm has no active I64 payload to read (`kernel_base` SEM-COPRODUCT-001).

The categorical interpretation also identifies the setting of its laws. Mathematical coproduct elimination describes selecting an alternative; using a law as an executable rewrite additionally requires the applicable failure, termination, effect and usage correspondence. A familiar equation is not permission to evaluate both match arms or erase a failing scrutinee (`TARGET-SEM-005/008`; LANG-OP-006; COMP-OP-011).

## 2. Preserve constructor identity through representation

The Direction example makes a shape-only reconstruction fail visibly:

```text
First(3)  -> Case selects First  -> 0
Second(3) -> Case selects Second -> 1
```

Both payloads have ValueSpace I64 and value 3. Field counts, payload shape and payload bytes therefore cannot identify the active semantic injection. Neither arena numbers nor prospective tag numbers may replace the bound constructor subject.

After executable evidence erasure, semantic-signature validation covers every definition-reachable position requiring a value or morphism signature, with the expressly allowed environment-schema exception. Constructor result, payload and Case-arm relationships must agree with their concrete semantic subjects; fabricated Unit signatures and foreign IDs cannot repair a gap (`TARGET-PIPE-005/006`). Static proof removal does not remove the runtime alternative selection needed by Case.

For a materialized closed family, the validated representation map connects constructor identity, semantic injection path, physical discriminant, active payload region and variant ownership profile. The first conforming representation profile permits only `StoredTag`; niche, sentinel and external-selector forms require later separate validation/lowering contracts. Tag values, offsets and dispatch strategy never enter AVS semantic identity (`TARGET-AVS-009`). An authorized transformation might avoid materializing the value, but it must still preserve whether the program selects First or Second and hence returns 0 or 1. This is not a universal runtime-tag requirement.

## 3. Preserve usage authority at arm entry

CallableMaterialization, EffectAudit and UsageLinearity retain distinct responsibilities. Ordered operational authority distinguishes payload construction from arm execution. Usage validation checks the actual borrowing or consuming elimination, arm-entry transfer and branch joins; a semantic signature proves none of these alone (`TARGET-PIPE-007`–`009`; `TARGET-AVS-006`).

For the Language chapter's stipulated linear Ticket field, a borrowing `Packed(_, count)` pattern leaves the Parcel obligation intact and exposes only dominated borrows. The wildcard supplies no consuming authority, but no child obligations transfer in borrowing mode.

For a proposed consuming `Packed(_, count)` arm, assume the predecessor artifacts and elimination request are otherwise valid, but do not assume successful arm usage. The dispatcher validates the active alternative while the parent remains live. The infallible arm-entry commit then kills the parent and publishes the complete active child set, including the unnamed Ticket obligation. A wildcard affects binding, not that transfer. The arm cannot validate unless every transferred obligation receives an authorized disposition. Failure before commit leaves the parent live; no recoverable halfway state may expose a dead parent with an incomplete child set.

## 4. Preserve the AVS-local observations

For the original Full(3) program, the contract-derived normal result is 4. For the Empty control with a failing Full arm body, the result remains 0 because the inactive arm does not run. For `Full(add_checked(MAX, 1))`, strict payload evaluation reports checked overflow before completed Full construction, so neither `Case` arm runs: the failure is not Empty and the match is not its handler (`TARGET-SEM-008/009`).

**Distinct questions.** Did construction complete? Which semantic injection was selected? Were the selected arm’s usage obligations fulfilled? A proposed transformation must preserve the applicable distinctions among these questions.

**Limit of value/status agreement.** Matching the value or status alone does not establish the required correspondence for constructor selection, cleanup or ownership. Checking a declared weaker projection does not establish a stronger claim.

The full account of observation projections, evidence reuse and phase composition remains in [Preserving an expression through compilation, §4](02-preserving-evaluation.md).

Required ownership, representation, LIR, cleanup and backend gates remain after these semantic checks. Transactional publication cannot expose a partly established successor (`TARGET-SEM-010`; COMP-OP-010). The suite's [implementation baseline](../implementation-baseline.md) remains unchanged: production lowering still stops at `UsageLinearityAuditUnavailable`, and these examples supply neither current source-to-native conformance nor a bypass around that stop. The retained target/profile map and [profiles register](../profiles.json) continue to own profile applicability; this chapter expands none of them. Opaque public-outcome projection and broader application order remain separate open decisions in the [transition account](../transition-map.md).

Sources: `TARGET-AVS-002/003/005/006/009`, `TARGET-SEM-008`–`010`, `TARGET-PIPE-002/005`–`009`; `kernel_base` SEM-COPRODUCT-001 and SEM-EVALUATION-ORDER-001. All source programs and results in this chapter are illustrative, contract-derived examples, not executed compiler evidence.

Next: [Effects, failure, and continuations](../language/05-effects-failure-and-continuations.md)
