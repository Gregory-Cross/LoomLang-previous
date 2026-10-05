# Preserving effects and continuation authority

The Loom Compiler and Execution Contract. Companion to [Effects, failure, and continuations](../language/05-effects-failure-and-continuations.md). Its explanations add no artifact grammar or compiler capability.

## 1. Start with a path, not a failure-name set

**What the summary tells us.** In the event-then-overflow example, a summary containing `IntegerOverflow` names a reported failure possibility. It does not say whether A occurs before that failure, whether the body was entered or which ownership transfer committed.

**What carries those relationships.** Under `TARGET-PIPE-008`, the authoritative account is given by finite, ordered operational equations or graphs. Aggregate may-failure sets are query views derived from that account.

**What the compiler retains.** The compiler keeps the relationships required by the exact operational and usage contracts. A failure name alone does not supply them.

The chapter's four reading questions can guide inspection without becoming a new record schema:

| Relationship to inspect | Concrete discriminator | Owning check |
|---|---|---|
| Origin and prefix | A occurs before overflow; a second permitted attempt can record another A | Ordered effect/failure/resource authority, TARGET-PIPE-008 |
| Entry and transfer | Argument overflow precedes entry; body overflow follows the stipulated commit | Exact invocation/usage protocol and path fulfillment, TARGET-PIPE-007/009 |
| Facts after a call | Saved v remains False; a fresh read needs outcome-applicable preservation | Exact use/state bindings and scoped refinement authority, G-04 and TARGET-OPT-008 |
| Joined continuation | Incoming success supplies S1; successful recovery supplies S2; unrecovered failure supplies neither | Correlated compatible branch usage, TARGET-EFFECT-005/006/009 |

The hypothetical callable entry commit belongs only to its stipulated protocol. The canonical fold's entry commit is a separately retained concrete contract. Neither should be generalized to every callable. Compiler-phase transactional publication under TARGET-SEM-010 likewise cannot supply rollback semantics for an arbitrary runtime call.

## 2. Follow the evidence to later fulfillment

**Available here:** a signature-validated, callable-materialized semantic predecessor, selected policy, complete ordered operational input and the exact invoked contracts. A valid predecessor does not by itself establish every later use or transformation.

**Checked here by EffectAudit:** effect, failure/totality and resource-observation authority as separate dimensions, with sequencing, branch/invocation scope, nonreturning behavior and localized unknowns retained. In `EX-FAILURE-PREFIX`, that includes the ordering of A before the checked failure. The audit's declared exact or conservative guarantee determines what a result establishes; a may-change summary is not proof that mutation actually occurred.

**Carried forward:** exact validated operational relationships and retained usage requirements, including each failure path's relationship to entry and transfer in `EX-FAILURE-ORIGIN`. Visible control flow may retain that distinction without a public provenance object; an opaque caller still needs admitted usable outcome permission. [Modules §6](../language/06-modules-and-interfaces.md) owns the counterexample and unselected remedies.

**Not yet established:** actual usage fulfillment, target/backend legality or source-to-candidate correspondence. UsageLinearity separately validates consumption, borrows, captures and joins on the paths that can reach them. Neither audit assumes its own successful result while constructing its input (TARGET-PIPE-008/009).

## 3. Check joins in both directions

For the fold, the source protocol determines the semantic transition from S0, not a guessed rule based on pointer shape. If a common continuation demands an accumulator and post-transfer failure supplies none, accepting that use would invent authority. Returning the old S0 or reading an unpublished result area cannot repair it.

The positive recovery case is equally important. When the supported arrangement supplies S1 on success and S2 on successful recovery, validate each incoming value's usage/lifetime/interface conditions and retain the path-to-value-to-permission relation. Do not require S1 and S2 to be identical merely to avoid representing alternatives. Do not flatten the alternatives into two simultaneously available owners. If this representation is outside the selected supported contract, reject at that boundary rather than choosing a predecessor arbitrarily.

If S2 construction fails, its failure path has its own remaining obligations and observations. A cleanup block's mere existence is not proof that it discharges the right semantic obligation. TARGET-EFFECT-009 separates immutable lineage/obligation identity from outcome-dependent state; TARGET-EFFECT-005 preserves correlated supplying roots.

Later OwnershipElaborator derives physical obligations from accepted semantic usage. LIR ownership validation checks transfers, join compatibility, borrows and every relevant normal/recoverable cleanup edge. The native result area is unpublished on failure; cleanup executes exactly once under its owning contract (TARGET-PIPE-013/016; TARGET-RT-003/004). Those downstream checks realize semantic permission; they cannot create a missing accumulator or retrospectively make an unaudited event unobservable.

## 4. Carry only the preservation guarantee that applies

In `EX-CALL-STATE`, a normal-return guarantee about R cannot cross h's failure edge merely because an admitted recovery later resumes execution. Check the guarantee's outcome, subject, scope and relevant access/effect dependencies. Keep the immutable v fact where still applicable. If h may change R, that establishes a possibility bound, not that a particular fresh value is True; if preservation is merely unestablished, do not label it a proved negative.

The exact questioned statement matters here just as in `EX-RESULT-COMPOSITION`. With fixed F05, an unconditional all-Bool call claim has counterexample True. A particular authorization attempt that completed neither proof nor negative determination remains unestablished. Neither result follows simply from seeing a symbolic variable (TARGET-CHECK-005/007; `algebra` LA-08).

At these edges, value/status-only checking does not establish cleanup C or resource lineage. Apply the [formal preservation account, §4](02-preserving-evaluation.md) for projection and reuse conditions; independently valid effect and usage reports still establish only their advertised guarantees, not a transformation theorem.

## 5. Transformation permission is another question

Both one-attempt and two-attempt programs can have valid local contracts while differing observably. Under the example's trace contract, one produces A once and the other twice. Retry permission is not transformation equivalence. TARGET-CHECK-008 requires the selected equivalence/refinement statement to preserve causal prefixes, dynamic occurrences, path correlations, statuses, resources and usage as applicable, including failing executions.

The [preservation chapter](02-preserving-evaluation.md) remains the home of general source-to-candidate checking. No new analysis algorithm, frame-rule system, recovery type, rollback policy or implementation is installed here. The unchanged [baseline](../implementation-baseline.md) still records the production stop at `UsageLinearityAuditUnavailable`; documentary examples cannot bypass it.

## 6. Validate the completed cleanup edge

Use the Language chapter's exact `EX-CLEANUP-RETURN` contract. **Available:** the bound entered invocation, R's obligation and its authorized close consumer, A and checked overflow, plus close's successful-completion, C-observation and permitted S-mutation guarantees. The source contract is the input; the candidate's cleanup correctness and correspondence are not premises.

**Checked:** preserve the ordered body-to-cleanup-to-return path. EffectAudit retains A before overflow and C before the named invocation return F, including the state/resource observations. UsageLinearity separately checks the exact obligation's authorized discharge and the absence of a replacement. Physical ownership/cleanup validation must realize those accepted obligations on this recoverable edge exactly once. A freed allocation is not an alternate semantic consumer (TARGET-EFFECT-009; TARGET-PIPE-008/009/013/016; TARGET-LIR-007; TARGET-RT-004).

**Carried to F and H:** no normal result, R discharged, trace A then C, saved v=False and externally available S=True under the admitted contract. The body-local S=False fact cannot cross the mutating cleanup unchanged; kill or re-establish affected refinements. **Not established by matching status:** complete cleanup, state preservation, resource permission, or source-to-candidate correspondence. The candidate that only frees storage fails both discharge and observable correspondence, even though its status and allocation count match.

F is the completed failure return from this invocation to its immediate caller's H. An inner handler, an outer caller and their cleanup scopes have their own boundaries. A public projection must describe the outcome at the boundary it actually exports; validating a body-local failure state cannot certify a different post-cleanup state.

## 7. Check every incoming handler state and every promised outcome

In `EX-COMMON-FAILURE-HANDLER`, both feasible overflow paths reach H. Its proposed use is not prevalidated. The pre-entry edge carries original linear R with an outstanding obligation; the post-entry edge carries no R or replacement because the obligation was discharged. Equal status cannot join these into one unconditional ownership fact. Retrying original R fails on the latter edge; returning a fallback without discharging original R fails on the former. Retain the correlation or validate separately admitted recovery. Existing control flow can do this when the relevant continuation distinction remains available; an opaque interface returning only F does not automatically preserve it (TARGET-EFFECT-004/005/009). `EX-OPAQUE-CONTINUATION` in the interface companion isolates that stronger problem without choosing a new failure-provenance artifact.

The [interface companion](06-validating-module-interfaces.md) checks the proposed public failure promise against this complete outcome. Private validity is an input, public correspondence is a result to establish. “Original R survives every overflow” is refuted by the reached post-entry exit. A success-only result implication does not establish failure-state facts, return existence, termination or resource discharge.

For `EX-NONRETURNING-PREFIX`, the admitted infinite execution has no returned edge to H. Preserve its A prefix and applicable nonreturning behavior; do not synthesize a failure return or cleanup from a timeout. Missing return is not consumption, and finite safety and separately applicable liveness obligations remain. Candidate validity and transformation correspondence are still different checks (TARGET-EFFECT-004; TARGET-CHECK-008).

<!-- rule:COMP-OP-008 -->
<a id="COMP-OP-008"></a>
## 8. Establish operational and usage authority

Callable materialization establishes complete callable/topology authority. EffectAudit independently establishes ordered operational meaning with separate effect, failure/totality and resource-observation dimensions. Aggregate summaries cannot replace sequencing, branch/path correlations, invocation, divergence or localized unknown dependencies. Each analysis declares exactness or conservativeness and validates its complete input universe.

UsageLinearityAudit separately establishes semantic usage permission. Effects or LIR ownership checks do not replace it. Enabled dictionary obligations neither defer ordinary callable/indirect/traversal obligations nor automatically enable dynamic dictionaries. Target signing follows both semantic audits and binds already established semantics to target, runtime ABI and relevant realization/physical policies.
<!-- /rule:COMP-OP-008 -->

**Dependencies and provenance.** The semantic predecessor is established in [Operations](09-specialization-witnesses-and-erasure.md#COMP-OP-007); [callable authority](03-establishing-callable-authority.md) remains distinct from operational and usage fulfillment. Target signing follows both audits. Sources: TARGET-PIPE-007 through TARGET-PIPE-010.

**Editorial history.** CORE6 relocated COMP-OP-008 here unchanged from Operations; the stable rule and its sole ownership remain unchanged.

Next: [Modules and usable interfaces](../language/06-modules-and-interfaces.md)
