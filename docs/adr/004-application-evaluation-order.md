# ADR 004: Application evaluation order

Registry identity: ADL-RESEARCH-005. Status: ResearchOnly; decision state: Open. Deterministic source order is a reviewer preference, not a selected language rule. No semantic amendment, compiler change or phase advancement is authorized here.

## Question and governing constraints

Which order does the broader source application contract specify among effectful callee construction, sibling arguments, capture-producing work and partial-application stages? Scope: T07 adoption of that broader semantic rule and T05 implementation relying on it, across affected source forms/profiles. Existing local contracts remain governing; unrelated drafting does not wait.

Exact source pins and clauses are in [the registry](../architecture-decisions.toml): `target` TARGET-SEM-008, TARGET-FN-007, TARGET-STDLIB-003, TARGET-STDLIB-004, TARGET-CHECK-008; `kernel_base` SEM-EVALUATION-ORDER-001. Arguments-before-consumer, strict let/composition, selected branches and named vector/loop order do not by themselves choose every sibling/callee/capture schedule. An unresolved question does not mean that all schedules are permitted. Parameter positions and product association are not evaluation order.

## Alternatives and a decision-sensitive case

For abstract `make_callable()(argument_a(), argument_b())`, separately specify callee construction, argument evaluations and invocation; extend the definition to captures and early/later partial-application stages.

| Unselected option | What must be specified | Consequence |
|---|---|---|
| Deterministic source order | Exact order for every affected source form and failure prefix | Predictable caller reasoning; reordering requires admitted preservation |
| Deliberately unspecified order | The precise allowed behavior set, failure/short-circuit prefixes and refinement rules | More implementation freedom; portability and equivalence quantify over the set |
| Contract-specific order | Composition, interface visibility and caller rules for differing contracts | More conventions to compose; absence of a contract is not permission |

Discriminating hypothetical: callee construction records A then returns a callable; an argument reports declared failure F. Callee-before-argument can yield A then F; argument-before-callee can yield F without A. This compares proposed schedules under explicitly stipulated contracts—it is not a current Loom execution or adopted order. A similar case must cover capture effects and whether partial application performs work immediately or on later invocation. Pure scalar examples and historical traversal order cannot decide it.

## Effect, confirmation and reconsideration

No option is selected. Before adoption, give exact abstract forms, successful and failing observations, interaction with retained local ordering, compatibility/migration scope, and owning semantic decision. Before implementation, establish the selected phase-preservation contract and task authority. A test agreeing with one schedule is not adoption of that schedule.

Reconsider deterministic order if an admitted source form cannot express the chosen convention coherently, or it conflicts with an explicitly retained local contract. Optimization cost alone does not authorize changing source meaning; an admitted equivalence/refinement relation may permit reordering where justified. No universal purity or sibling-order claim is inferred from mathematical product laws.
