# Effects, failure, and continuations

The Loom Language and Semantic Model. A runtime failure is one possible outcome of a computation, and its continuation inherits the completed path's effects, facts and permissions. The worked traces explain retained contracts; they add no recovery syntax or new governing obligations.

A call can fail after doing observable work. Its status tells us which failure was reported, but not everything that happened or everything the caller may do next. Continue the [callable story](03-functions-scope-and-callables.md) by following each path through four questions: **origin**, **observable prefix**, **available continuation state**, and **next obligation**. These are reading labels, not a runtime record format.

When those paths cross an opaque interface, ask what distinction the caller can actually use. Existing visible control flow can carry path-specific permission without a public provenance object, but a hidden pair of ownership outcomes returning only one status need not supply a usable continuation. The [module probe](06-modules-and-interfaces.md) compares that case and keeps possible remedies unselected. A weaker status observation cannot silently inherit the stronger cleanup and usage guarantees described here.

## 1. A failed attempt can leave an observable prefix

**Given.** In the illustrative sequence below, `record_event(A)` is an admitted operation that successfully records one observable event. The selected contract orders it before the addition and does not roll it back. The addition is the exact checked I64 operation; `MAX = 2^63 - 1`. Construction, invocation and required use permissions are valid. No general event API or exception syntax is admitted by this sketch.

```text
attempt():
    record_event(A)
    add_checked(MAX, 1)
```

**Derived — `EX-FAILURE-PREFIX`.** Exact `MAX+1` lies outside I64. The invocation reports integer overflow and publishes no normal result, but the event already happened.

| Question | First attempt |
|---|---|
| Origin | Checked addition after successful recording of A |
| Observable prefix | One A; the stipulated contract does not undo it |
| Available continuation state | No normal result; only the values and permissions preserved by the selected failure contract |
| Next obligation | Before another attempt, establish its input, lifetime, state and use requirements |

For the retry control, additionally stipulate that the failure contract leaves the required permissions available and that a separately admitted continuation makes a second call. Both recordings succeed, both additions are reached, and the operands remain `MAX` and `1`. The two-attempt prefix contains **two** A events and both additions fail. Permission to retry is not a prospect of progress, and neither establishes equivalence to one attempt. Under this observable event contract, replacing one attempt with two changes the trace. A stronger correspondence claim would need its own exact observation contract and evidence.

This is runtime behavior, not compiler transactionality. TARGET-SEM-010 isolates failed compiler phases and their shared authority; it does not make every runtime invocation atomic or roll back prior I/O. Runtime publication, rollback and resource observations have their own contracts (TARGET-EFFECT-001/002/003, TARGET-CHECK-008; `primitive` §3).

## 2. One status, two failure origins

**Given.** Use an already constructed callable, so no order between callee construction and argument computation is at issue. Its explicitly stipulated admitted protocol retains owned root `R` before entry, transfers the relevant obligation at a named entry commit after argument evaluation and guards succeed, and discharges it without replacement if its body later fails. For the common-handler extension below, R is linear and cannot be implicitly discarded. The argument computations do not access, consume or change R; other cleanup/access conditions are separately met. This is not a universal closure transfer point.

The body's addition uses captured `MAX`. In `EX-FAILURE-ORIGIN`, compare a failing argument expression with argument `1` followed by body failure:

**Pre-entry path.** Origin: argument `add_checked(MAX,1)` overflows; entry is not reached. Prefix: argument work only, no body observations. Available state: no argument or result; original R remains available and its obligation remains outstanding. Next obligation: establish a valid argument and use authority for another call, or discharge R through an authorized consumer before a reached exit that requires it.

**Post-entry path.** Origin: argument `1` succeeds, entry commits, then the body overflows. Prefix: entry transfer and reached body work, observable only as their contracts specify. Available state: no normal result or replacement; R's transferred obligation is discharged. Next obligation: a call requiring that permission needs separately authorized replacement or recovery.

Both paths report the same integer-overflow identity. Neither `overflow ⇒ body not entered` nor `overflow ⇒ environment consumed` is generally valid. Without the no-other-change assumption about argument work, absence of an invocation transfer alone would not establish that every pre-entry permission survived.

A failure signature records possible failure identities and conditions where known. The complete continuation depends on the origin, path and outcome contract too. This visible-control-flow example requires no new status code or public provenance object; an opaque delivery contract still needs to preserve usable continuation information (TARGET-EFFECT-002/005/009; TARGET-SEM-008; `primitive` §3).

**One handler, two incoming states — `EX-COMMON-FAILURE-HANDLER`.** Stipulate that both paths are feasible and reach the same handler H, which proposes to continue based only on the equal overflow status. Its use of R is the question being checked, not a shared prerequisite.

| Proposed handler action | Decisive path |
|---|---|
| Retry using original R on every overflow | Invalid after post-entry failure: original R has been discharged and no replacement exists |
| Ignore R and return a fallback, without any authorized consumer | Invalid after pre-entry failure: the still-owned linear obligation remains outstanding |
| Preserve the origin-to-permission distinction, or use separately admitted recovery | Can support a continuation only after each incoming path's actual use and discharge obligations are met |

Equality of status neither resurrects R nor discards it. Existing branch/control information can preserve the distinction; this example does not require a new status or provenance object. A no-op sink does not satisfy the stipulated linear contract. Neither retry nor fallback is universally forbidden: the negative cases deliberately omit the authority that would make the particular action valid.

## 3. Which facts survive an intervening call?

**Given.** Under an explicitly admitted state/read contract, a read of `R` produces immutable `v=False`. Call `h`, then suppose execution reaches a later use with its other availability and invocation obligations satisfied. Compare `p(v)` with `p(a fresh read of R)`, for the exact F05 operation requiring False. This extends `EX-STATE-VALIDITY`; it does not admit mutable captures or a general state API.

`EX-CALL-STATE` varies the established contract for `h`:

| Contract at the reached outcome of h | Fact about saved v | Justification for the fresh read |
|---|---|---|
| h may change R's relevant state | v remains False | The old read does not establish the new value; possible mutation is not a witnessed mutation |
| Admitted guarantee preserves the needed property of R at this outcome, under the read/access contract | v remains False | The preserved property can justify the fresh value being False |
| Required preservation is unestablished | v remains False | This justification is missing; no completed negative determination is implied |
| Guarantee covers normal return only, but h failed and an admitted recovery resumes control | v remains False | The normal-return guarantee does not apply to this failure path; establish a failure-specific fact or another justification |

Read the last row as an outcome trace: **origin**, recoverable failure in `h`; **prefix**, whatever its exact failure contract permits, not necessarily empty; **available state**, saved `v=False` plus only failure-applicable facts and permissions; **next obligation**, justify the fresh read before using it. If a fresh read is instead established True, the domain violation is known. That is a different result from merely lacking preservation evidence.

No visible assignment in the caller proves that `h` cannot affect `R`. An admitted callback or access path can matter. Conversely, not every call invalidates every fact: retain immutable-value facts and independently justified unaffected properties. No general frame-rule mechanism is introduced here (TARGET-OPT-008, TARGET-EFFECT-002/003; `generic` G-01/G-04; `algebra` LA-08).

## 4. Rejoining paths without manufacturing an accumulator

The retained canonical fold supplies a concrete transfer contract. Before its guarded entry commit the driver owns `S0`. On folder entry it transfers that obligation. Normal return consumes the old accumulator and publishes replacement `S1`; a declared folder failure after transfer performs an infallible authorized discharge and publishes no replacement. The driver cannot reuse old `S0` after that failure. A relevant or linear accumulator lacking that authorized infallible failure discharge is not admitted for this fold. Pre-entry guard failure is a different path (TARGET-STDLIB-003).

Now **suppose a separately admitted recovery arrangement** can bring paths to a common continuation. `EX-CONTINUATION-JOIN` compares four dispositions without choosing source syntax:

**Success branch only.** Origin: normal folder return. Prefix: that path's work. Available state: S1, with no claim about the failure branch. Next obligation: validate the use of S1 there.

**Join without recovery.** Origins: normal return or post-transfer failure. Prefix: each incoming path's actual work. Available state: S1 only on success, no accumulator on failure. Next obligation: reject the proposed common use needing an accumulator on both paths.

**Join after successful recovery.** Origins: normal return, or failure followed by construction of S2. Prefix: original failure and recovery observations remain on the recovery path. Available state: S1 or distinct S2, tied to the exact supplying path. Next obligation: check each supplied value's interface, lifetime and usage compatibility with the common use.

**Recovery fails.** Origin: failure while constructing S2. Prefix: original and recovery-failure observations under their contracts. Available state: no published S2; failure-specific cleanup/state only. Next obligation: follow that failure outcome, without entering the successful join using an invented value.

For the positive joined case, stipulate that both independently owned alternatives meet the continuation's requirements and that the selected value remains tied to its incoming path. It receives **one compatible accumulator from the selected path**, not the same root on all paths and not both roots at once. Equal layouts or ValueSpaces do not prove the permission or correlation. The recovery construction's own failures and cleanup need their contracts; recovering control is not automatically recovering an accumulator.

TARGET-EFFECT-005/006/009 retain branch/root/value correlation and compatible usage joins. A supported correlated join, an authorized promotion, a tagged branch or rejection at the unsupported-profile boundary are distinct admitted possibilities. This example selects no universal join algorithm or implicit ownership conversion. Runtime status remains distinct from the Loom coproduct `Result` (TARGET-EFFECT-007).

## 5. Follow cleanup to the completed failure return

The earlier traces can now be connected into one complete outcome, `EX-CLEANUP-RETURN`. **Given:** this particular invocation has entered and transferred R. Its admitted failure cleanup invokes the exact authorized consumer `close(R)`. Here close cannot report recoverable failure **and is guaranteed to complete successfully**; infallibility alone would not establish termination. It discharges R once, returns no replacement, records observable event C, and has permission to change a separately available external Boolean state S from False to True. Its reclamation of storage is not the definition of discharge. These are explicit example contracts, not a general close API or a claim that every release is observable.

An earlier admitted read saved immutable `v=False`. S remains False until this cleanup; the read/access permission for S remains available afterward. Body event recording succeeds; no other changes or cleanup effects are present at the boundary being examined.

```text
saved v=False; external S=False
invocation entry commits R
body records A
body add_checked(MAX,1) reports overflow internally
invocation's failure cleanup: close(R) completes, records C, sets S=True
F: this invocation returns overflow to its immediate caller, no normal result
H: that caller's handler continues under the failure-outcome contract
```

**Origin:** checked arithmetic in the entered body. **Prefix at F:** A then C. **Available state at F:** no result or replacement R; R is discharged, saved v is False, and S is True under the stipulated completed-cleanup contract. **Next obligation at H:** use only the values, facts and permissions actually supplied at F. F is this invocation's failure-return boundary, not the arithmetic instruction's local failure point. Nor does this say that every enclosing cleanup runs before every possible handler.

Compare a candidate that reports the same overflow and frees the allocation but omits semantic close. It has neither the exact authorized discharge nor C (and does not perform the stipulated S change). Status agreement and reclaimed bytes are insufficient. This checks cleanup and correspondence; neither is assumed valid in the candidate.

The state consequence, `EX-CLEANUP-STATE`, is decisive: `p(v)` retains its False-domain justification, while `p(a fresh read of S)` has argument True and is off-domain for fixed F05. Other call/read requirements are stipulated. A body-local fact `S=False` at arithmetic failure is not the state at F after cleanup. No general inference from “may mutate” to actual mutation is involved; this exact close contract establishes the change (TARGET-EFFECT-001/003/009, TARGET-LIR-007, TARGET-RT-004, TARGET-OPT-008).

## 6. A public failure contract describes that whole exit

The [Modules chapter](06-modules-and-interfaces.md) uses the same reached post-entry path as a negative interface control. A claim that R is discharged with no replacement at F agrees with this example. A claim that original R survives every overflow is refuted by it. The private contract is valid; the proposed public projection is not assumed valid. The pre-entry path still has its separate surviving obligation, so neither disposition may be flattened into an unconditional description of both origins.

A normal-result implication, such as “if this call succeeds, its result is True,” does not establish that it returns, that it succeeds, or which effects, failures and resources occur. Those are separate parts of the complete interface, including any guarantee about S at F. Naming the status alone cannot replace them.

## 7. An execution may have no return boundary

For `EX-NONRETURNING-PREFIX`, stipulate a separately admitted execution that records A and then continues forever, under its exact nonreturning contract. It has no normal or recoverable failure return; the caller's following continuation is not reached. A timeout is not the premise and would establish neither this divergence nor a language failure. No failure cleanup is inferred merely from the absence of a result.

**Resource obligation.** Continuing forever does not, by itself, discharge a resource.

**Safety and eventual consumption.** Finite transitions must remain safe, as must the invariants maintained as execution repeats. Any requirement that a resource eventually be consumed needs its separately applicable liveness authority: justification for that eventual consumption, beyond safety while execution continues (`TARGET-EFFECT-004`; `TARGET-PIPE-008`; `TARGET-LIR-006`). Recursion needs a fuller treatment of these questions.

**The four questions.** The origin is the stipulated nonreturning body, and the prefix starts with A. There is no returned continuation state, and no reached caller continuation can use an invented result.

The continuation is the connecting thread

The four questions let a caller distinguish “a failure was reported,” “nothing observable happened,” “the needed fact still holds,” and “this permission remains available.” None substitutes for the others. The [compiler companion](../compiler/05-preserving-effects-and-continuations.md) explains where those relationships are validated and retained. These examples are contract-derived, unexecuted illustrations; they do not report current source support or authorize implementation.

<!-- rule:LANG-OP-008 -->
<a id="LANG-OP-008"></a>
## 8. A runtime failure differs from an undefined application

Mathematical undefinedness does not permit undefined language behavior. Executable use needs discharged or explicitly admitted preconditions; a separately declared checked/status interface has its own semantics. Otherwise the unsupported relying use rejects.

A full realization guarantees the required correspondence and operational obligations on every input in the mathematical operation's exact domain, under the stated contract and admitted checking/proof method. This does not replace a permitted recoverable-failure contract with unconditional successful termination. It does not extend the mathematical domain. Off-domain code behavior cannot authorize an off-domain use of the mathematical operation. A wider interface requires a separately specified operation or wrapper. A guarantee covering only a proper subset is not full realization; a restricted capability would need its own admitted contract.

Lack of an off-domain correspondence guarantee is not permission to introduce an off-domain execution. Moving an application across a branch or other boundary must preserve its exact live call-domain authority and the required operational correspondence, as required by LANG-OP-005 and LANG-OP-006.

Executable failure/totality is separate from mathematical definedness. Unknown totality cannot satisfy a context requiring totality. An exact mathematical domain alone proves neither implementation termination nor realization correspondence.

Source `Result` is an ordinary coproduct, distinct from native recoverable status failure; translation requires an explicit specified wrapper. Checked primitive failure produces no consumable result and follows required cleanup. Fatal internal invariant violations are implementation failures, not additional ordinary source outcomes.
<!-- /rule:LANG-OP-008 -->

**Dependencies and provenance.** Domain/use and ordered evaluation remain owned by [Operations](07-operations-definedness-and-failure.md), including LANG-OP-005 and LANG-OP-006. The full-realization and domain-hoisting examples remain there. RuntimeFailure retains LANG-OP-008 as its definition owner. Sources: TARGET-SEM-008/009, TARGET-CHECK-008, TARGET-ENTITY-003, TARGET-EFFECT-002/007; algebra LA-08/09; charter_addendum CH-04; primitive §3.

Next: [Preserving effects and continuation authority](../compiler/05-preserving-effects-and-continuations.md)
