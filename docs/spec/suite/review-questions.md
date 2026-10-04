# Independent decision-sensitive review questions

Informative review prompts, not conformance vectors or executed semantic tests. Derive answers from the exact governing rule/definition closure and the ADR's scoped relationships **before** consulting `examples.json` or a previous reviewer's answer. State assumptions, the requested claim and the decisive rule. A matching expected-result field is not independent evidence.

## Traceability perturbations

1. Move an unchanged owning rule to another chapter. What stays stable, what path-bearing index changes, and why does the move neither adopt a new meaning nor prove the old interpretation remains valid under changed dependencies?
2. Keep a dependent rule's words fixed but change its governing definition or policy. Which interpretation/evidence claims need reassessment? Does a matching local rule digest settle compatibility?
3. A new ADR replaces a serialization decision only for a successor lane and exact authority version. Which frozen predecessor remains governing? What scope and effective-act information would be lost by a global `superseded=true`?
4. Attach passing evidence for source snapshot S to a claim about different snapshot S'. What exact transport or revalidation is missing? How does this differ from justified reuse of an unchanged relevant projection?
5. Label a proposal “accepted,” without identifying a scoped semantic adoption or implementation act. Which new permissions, if any, can a consumer infer?
6. Resolve a producer/validator allocation question without changing the underlying obligation. Which specifically blocked transition might advance after its remaining prerequisites are met? Why do unrelated rules neither change meaning nor become implementation-authorized?

Use the charter, existing [ADR conventions](../../adr/README.md), and transition account. The documentary checker tests link structure, pins, supported open-state fields and generated backlinks. Rich supersession/effect/evidence admission is not implemented by that checker: nonempty unsupported authority mechanisms reject. The scoped-supersession and resolved-allocation questions above still require semantic/owner review, not a claimed automated proof.

## Semantic boundary questions

7. An opaque operation returns only F after either retaining original linear R or discharging it. No other discriminator or continuation distinction reaches the caller. Can a handler settle any remaining obligation and return normally? Identify what each proposed interface alternative would have to establish; do not choose a new Result or status automatically.
8. A conditional realization theorem is fully established early. Which actual program premises can remain to be fulfilled, and which G-01/G-04 claims are already due before erasure? Show one missing-premise use that cannot publish the stronger successor without calling the conditional theorem false.
9. Compare source `A,C,F` with candidate `A,F`. Under which explicitly defined observation are they equal? Under which retained cleanup/usage claim are they not? In what direction may evidence be projected, and what else must still match?
10. Two phase reports concern intermediate programs M and M'. State the end-to-end relation sought and the additional binding needed before their relations compose. Explain why valid candidate audits alone cannot supply it.
11. In strict `fst(pair(f(x),g(x)))`, stipulate a normally returning f and a checked-failing g under the exact compared context. Which mathematical setting validates a projection law, and why does its familiar shape fail to license this executable deletion? Does the counterexample choose sibling order?
12. In the closed Choice example, Empty selects the zero arm while an unselected Full arm would overflow. Which facts come from the AVS/match contract, which from checked arithmetic, and which ownership/representation checks still remain? Why is the runtime active-alternative distinction different from erased proof representation?

These prompts cover deliberately small discriminating cases; they are not a completeness proof for the language, architecture decisions or compiler.

## Constructive-summary questions

13. Under strict pointwise dominance with shared compatibility, can the discarded
    candidate be optimal? Which stronger enumeration request still loses results?
    Replace the costs explicitly to construct an all-optima or canonical-witness
    counterexample without inheriting contradictory premises.
14. Why can a complete degree/cost boundary table lose global feasibility? State
    the admitted context family and requested answer before judging its sufficiency.
15. Derive the sorted-sequence annotation join and check both a preserving and a
    breaking persistent update. Why does an unchanged old root remain valid while
    equal root annotations fail to determine every slice?
16. For `([-4,1],1)` on `[-4,3]` and a nonnegative continuation, distinguish inputs
    0, −2 and 2. Which conclusion is logical precondition failure and which is
    execution failure? Does an exact decider's answer contract ensure completion?
17. Why do parity and increment modulo eight admit two abstract states, while
    adding halving requires eight? What claim survives for the old action profile?
18. State both directions of the restricted pseudometric TSP reduction. Which
    small quotient cases and source-witness requirements are not handled merely
    by preserving the optimum? What does zero optimum do to a ratio?
19. Derive exact dominance from certified enclosures without evaluating exact
    costs. What follows when intervals overlap, and what would justify refinement
    rather than silently weakening the requested answer?

The research constructions are proposed interfaces with stipulated hypotheses,
not newly governing rules or universal decision procedures. Use the books,
companion and exact source account before reading example expectations.

## Open design-direction questions

20. Elaborate a declared refinement R of a sort S, with condition
    `pending ∧ positive`, into ordinary sort, operation, domain and law
    declarations. Which obligations does a model certify, and where must a caller
    first establish the condition? Why does a missing derivation of the condition
    not show that R is empty? ([ADR 005](../../adr/005-sort-refinement-and-intersection.md))
21. Construct a program that needs one runtime value to inhabit two value spaces
    without conversion. Can a declared sort with explicit conversions express it?
    If not, which retained identity, usage, layout or matching contract would an
    intersection former amend?
22. Does `TARGET-EFFECT-008`'s "unless an explicit evidenced model states a
    different lawful operation" admit withdrawing a structurally derived
    capability, or only supplying another operation? For an `Open` state closed
    by `close`, state what an affine and a linear declaration would each reject,
    and which audit establishes it. ([ADR 006](../../adr/006-declared-usage-restriction.md))
23. A product holds a declared-linear field and an integer. Derive its
    capabilities by the product rule, then for a guarded recursive list of such
    products under Recursive AVS Profile A. Is the restricted equation still
    monotone for the greatest fixed point?

These questions concern open records. An answer selects no option, and the
owner's stated preferences are not adopted semantics.

Next: [Review notes](review-notes.md)
