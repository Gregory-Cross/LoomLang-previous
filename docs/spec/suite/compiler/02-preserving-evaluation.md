# Preserving an expression through compilation

The Loom Compiler and Execution Contract. Draft component; exact assembly membership is recorded in the manifests.

The [language chapter](../language/02-expressions-and-evaluation.md) followed `double_plus_one` from argument values through checked multiplication and addition. A compiler may give that program several representations. Its task is not to keep the same spelling or allocate one internal node for every source token; its task is to preserve the meaning and establish each consumer's required authority.

The [binding companion](01-binding-and-semantic-identities.md) owns the introductory frontend and semantic-identity account. Here we follow the same program across those boundaries and ask what becomes established at each one. This is the target contract, not an execution trace from the current compiler.

## 1. Preserve the question before trying to answer it

For our recurring fixture, losing `mul{x, 2}` while retaining only the final-looking `add` would not be a minor formatting error. The input question itself would have changed. Likewise, a parser that assigns arithmetic meaning before the binding/semantic contract requires it can silently answer the wrong question.

<!-- rule:COMP-EVAL-001 -->
<a id="COMP-EVAL-001"></a>
### Rule: source fidelity precedes semantic authorization

As subordinate restatements of COMP-FOUND-001 and COMP-FOUND-002, preserve the complete ordered body, spans, literal/container distinctions required by the selected grammar and module provenance. Parsing does not establish binding, model selection or representation. Binding resolves executable names under lexical scope, imports and shadowing; subsequent phases follow stable bound identities rather than repeat display-string lookup. Identifying a final expression must not discard preceding source elements.
<!-- /rule:COMP-EVAL-001 -->

**Explanation.** Source order and binding identity answer different questions. The former retains what the program said, including earlier elements; the latter establishes which declaration an occurrence refers to. A successfully bound occurrence is not proof that its operation is total or that its use is authorized.

**Worked example.** The occurrence `x` inside `mul` refers to the parameter of `double_plus_one`. Another function may spell a parameter `x` without sharing that binding. After this connection is established, later phases must not consult the displayed spelling to reconstruct it.

| Boundary | Established | Not established by this boundary alone |
|---|---|---|
| Complete source form | Ordered syntax and provenance are retained | Binding, operation choice, execution permission |
| Binding | Each executable name has its declared scoped identity | Concrete executable signature, totality, usage permission |
| Concrete semantic-signature validation | Reachable positions satisfy their role-specific semantic signature contracts | Effect/usage audits or backend legality |

The last row is a forward reference to COMP-FOUND-003, not a claim that binding already performed specialization. An explicitly contracted environment-bearing position is validated under its semantic environment schema; a compiler must not invent a scalar or Unit signature merely to fill a table.

<details><summary>Provenance and ownership</summary>

[COMP-FOUND-001](01-binding-and-semantic-identities.md#COMP-FOUND-001), [COMP-FOUND-002](01-binding-and-semantic-identities.md#COMP-FOUND-002), [COMP-FOUND-003](01-binding-and-semantic-identities.md#COMP-FOUND-003); retained `TARGET-PARSE-001`, `TARGET-PARSE-002`, `TARGET-PIPE-001`, `TARGET-PIPE-002`, `TARGET-PIPE-006`.

</details>

## 2. Replace source notation without losing operational structure

A categorical account can express the fixture through composition, products, projections and primitive morphisms. These are semantic dataflow constructions, not physical register or stack-slot choices. The source argument to the inner multiplication must remain connected to the correct parameter; its result must remain connected to the outer addition.

<!-- rule:COMP-EVAL-002 -->
<a id="COMP-EVAL-002"></a>
### Rule: preserve ordered meaning through semantic analysis

The evaluation obligations owned by LANG-OP-006 survive elaboration, specialization, optimization and lowering. COMP-FOUND-003 keeps CatGraph target-independent and reserves concrete executable signature authority for its validated boundary. No fabricated signature, sentinel identity or physical layout may stand in for missing semantic authority.

Under COMP-OP-008, EffectAudit validates ordered operational authority with distinct effect, failure/totality and resource-observation dimensions. Aggregate may-failure summaries do not replace sequencing, branch/path correlations, invocation, divergence or localized unknown dependencies. Each analysis declares its exact or conservative guarantee and validates its complete authoritative input/equation universe. A resource-limited incomplete attempt is not a semantic answer; EffectAudit alone does not establish UsageLinearity or optimization permission.
<!-- /rule:COMP-EVAL-002 -->

**Explanation.** Knowing that a function “may overflow” does not tell us whether overflow occurs before a value is produced, only in one branch, or after another observable event. Exact reconstruction of a finite abstract relation is also not a proof of perfect concrete reachability. The requested guarantee and the analyzed object must be named.

**Worked example.** For the checked `double_plus_one(MAX)` case, the multiplication failure prevents its result from reaching the addition. For `if False then double_plus_one(MAX) else 0`, that multiplication is not executed. An aggregate set containing `overflow` cannot replace these different branch-sensitive operational accounts. This explains `EX-DOUBLE-PLUS-ONE` and `EX-SELECTED-EVALUATION`; it does not require a particular internal graph allocation or one pass per line of prose.

**What this establishes.** A valid ordered audit supplies the operational authority specified by its guarantee. **What it does not establish.** It does not make an unknown analysis exact, satisfy usage obligations, choose physical layout or prove a proposed rewrite equivalent to its source.

For the current implementation, the unchanged [baseline](../implementation-baseline.md), under “Five independent dimensions,” records its exact documentary/source-review scope and the production stop at `UsageLinearityAuditUnavailable`. This chapter issues no new implementation acceptance. The target ordering described here does not bypass that stop or publish production CallableTopology V5.

<details><summary>Provenance and ownership</summary>

[LANG-OP-006](../language/07-operations-definedness-and-failure.md#LANG-OP-006), [COMP-FOUND-003](01-binding-and-semantic-identities.md#COMP-FOUND-003), [COMP-OP-008](05-preserving-effects-and-continuations.md#COMP-OP-008); retained `TARGET-SEM-008`, `TARGET-PIPE-003`, `TARGET-PIPE-006`, `TARGET-PIPE-007`, `TARGET-PIPE-008`; `kernel_base` SEM-EVALUATION-ORDER-001. Current implementation observations are informative and remain separate from these target obligations.

</details>

## 3. A valid replacement still needs a relation to its source

Consider the unused-result example. Both the original expression and the proposed replacement `0` can be structurally well formed. Yet one can report overflow and the other produces zero. Checking the replacement alone cannot detect that it answered a different question.

<!-- rule:COMP-EVAL-003 -->
<a id="COMP-EVAL-003"></a>
### Rule: transformation requires correspondence, not just fresh validity

COMP-OP-011 owns the checked optimization disposition. A transformed successor requires current valid candidate reports and the admitted source-to-candidate equivalence or refinement under its declared direction and observations. Preserve applicable finite, infinite and failing behavior, event scope, causal prefixes, branch/path correlation, status/resource behavior and relevant/linear obligations. Equal successful final values alone are insufficient.

An unestablished transformation cannot receive transformed authority. If the exact valid input remains safely available, an admitted OriginalRetained disposition can preserve it without claiming a rewrite; required downstream representation, ownership, LIR, cleanup and backend gates still apply. Publication remains transactional under COMP-OP-010: either a complete validated successor is published or no successor is published, without corrupting previously published authority.
<!-- /rule:COMP-EVAL-003 -->

**Explanation.** The relation to check can be pictured as two routes whose required observations must correspond:

```text
source program    ── evaluation ──► source observations
      │                                   │
candidate transformation          required correspondence
      ▼                                   ▼
candidate program ── evaluation ──► candidate observations
```

This is an explanatory square, not a new proof calculus or an assertion that every transformation preserves literal event identity. The owning statement chooses equivalence or a direction of refinement and defines the observations to preserve.

**Worked negative — establish the comparison first.** For `EX-STRICT-BODY.2` and `EX-SELECTED-EVALUATION.3`, assume an exact valid target-signed, callable-materialized, effect-audited and usage-audited original, plus current valid candidate callable/effect/failure/resource/usage reports. The proposed claim is equivalence preserving returned values and declared status outcomes on the same inputs. All other applicable observation and correspondence obligations remain; agreement on these two observations alone would not authorize an arbitrary transformation.

Under that claim, transforming `let unused = double_plus_one(MAX) in 0` into `0` removes the checked overflow. Hoisting the failing call out of the False branch introduces overflow where the original returned `0`. The differing value/status observations refute each proposed equivalence at source-to-candidate correspondence. The current compiler is not claimed to have reached these assumed target boundaries. A parser error or missing predecessor audit would not demonstrate either intended negative.

**Worked positive.** Deliberately retaining the original valid program with search disabled can be a valid checked disposition. It establishes no transformed-program theorem and requires no invented optimization evidence. The existing `EX-OPTIMIZATION-DISPOSITION` cases state its prerequisites and the different unavailable-input case.

### First successful transformation: constant folding

Use mathematical pseudocode for an admitted closed checked-I64 expression:

```text
add_checked(2, 3)  →  5
```

**Common prerequisites for both controls.** Assume exact valid target-signed, callable-materialized, effect-audited and usage-audited source and candidate artifacts with current reports. Fix the exact primitive, context, policy and compared observations. The proposition to check is source-to-candidate equivalence, including all applicable value/status, termination, effect, resource, dynamic-event, path and usage relationships. Equivalence itself is **not** a premise. Required downstream representation, ownership, LIR and backend gates remain.

For the positive case in `EX-CONSTANT-FOLD`, choose a closed scalar context whose admitted contracts establish no external state, user effects, captures, borrows, finalizers or observable scalar allocation/cleanup on either route. There is no runtime quota or instruction-count observation in this context. Its scalar operations and values have the required usage/discard authority. These scoped context facts supply the frame for the proof; they do not follow merely from calling an expression “pure.”

| Step | Reasoning for `add_checked(2,3)` and literal `5` |
|---|---|
| Exact operation | The source selects `I64AddChecked`, not a host operator or wrapping operation |
| Arithmetic | Exact integer addition gives `2 + 3 = 5` |
| Range | `5` lies within the I64 bounds |
| Result and failure | The checked contract therefore returns `5` without overflow for these operands; the candidate literal denotes the same I64 value |
| Remaining obligations | Both scalar evaluations terminate; the chosen context contracts exclude relevant effects/resource events and the stated capture, borrow or usage differences; dynamic event/causal/path obligations retain their exact applicable scope |
| Conclusion | These value/status and remaining-obligation checks establish the specified equivalence for this instance; independent validation can issue the corresponding preservation evidence |

The applicable independent checker must validate those steps and their exact context binding before a `Transformed` disposition is issued. The teaching derivation is not an executed test, a general optimizer mandate or a claim that equality of final values suffices in another context.

The negative control uses the same kind of valid artifacts and comparison statement, not the positive case's successful-result facts. Exact `MAX + 1` is outside I64: the source reports checked overflow with no result, while the candidate wrapping integer is a returned value. The proposition is **refuted** at the range/failure correspondence step. It does not contradict its own prerequisites.

Unchecked host arithmetic cannot justify either step. The retained primitive contract supplies exact range/status behavior, a backend-neutral evaluator and cross-tier agreement obligations (`primitive` §§2–3,5). A host implementation must satisfy that contract, not treat its overflow mode as the semantic oracle.

### Second successful transformation: omit unobservable strict work

Only after establishing the first case, consider:

```text
let unused = add_checked(2, 3) in 0  →  0
```

`EX-DEAD-COMPUTATION` uses the common valid-artifact and exact-comparison prerequisites for the **whole** let-expression. In its positive case, the checked arithmetic reasoning above establishes successful terminating initialization. The chosen context also establishes that the binding is unused and that evaluating/discarding the scalar introduces no relevant effect, resource event, hidden borrow, finalizer or unfulfilled consumption/discard obligation. The source evaluates its initializer strictly, then returns `0`; the candidate returns the same `0`. Those facts discharge the required correspondence for this instance, including the extra discard step.

In the negative control, the required resource correspondence has **not been established**. No actual mismatch is supplied. The result is `NOT_ESTABLISHED`, not `REFUTED`, and transformed authority cannot issue from that evidence. This case does not assume the positive case's unobservability fact. An independently demonstrated relevant resource or usage mismatch would instead refute the corresponding preservation claim; missing evidence alone does not do so.

Neither case is blanket dead-code elimination. The earlier failing initializer is a separate established behavioral counterexample. Valid source/candidate reports, case-specific facts and the proposition being checked remain distinct in both prose and `examples.json`.

Strict source semantics thus constrains permitted observations and their required order; it does not require one runtime instruction for every syntactic operation whose omission has been proved equivalent. This explanation adds no new permission beyond COMP-OP-011 and the retained preservation contracts.

<details><summary>Provenance and ownership</summary>

[COMP-OP-011](10-checked-transformation-and-consumption.md#COMP-OP-011), [COMP-OP-010](07-establishing-operation-authority.md#COMP-OP-010); retained `TARGET-CHECK-008`, `TARGET-PIPE-011`, `TARGET-SEM-010`; `primitive` §6; `kernel_base` SEM-OPTIMIZATION-AUTHORITY-001. This is a subordinate preservation account, not a new optimization or publication permission.

</details>

### Sharing code does not identify its results

Suppose an admitted helper implements checked integer increment. Calling that
same code on 1 produces 2; calling it on 2 produces 3. Sharing the helper's
compiled body is compatible with those different results. A source graph node
describing the helper is not a runtime value computed once for every use.
The [capture example in §2](../language/03-functions-scope-and-callables.md)
adds the same distinction for two environments sharing one body.

Now consider reusing an already computed SSA value for a later occurrence.
The proposed consumer must establish the relevant actual operands and captured
environment, that the defining value is available on every reaching path, and
the effects, failures and usage permissions required by the replacement.
Dominance supplies a control-flow availability condition, not all these semantic
premises. Even equal operands do not license deleting a required event, changing
failure position or duplicating a consumed resource. Runtime memoization adds
its own lifetime, key and invalidation obligations; a shared code address is
not such a key.

This does not demand a separate runtime allocation for each source occurrence.
It distinguishes reusable code, a particular execution result and reusable
justification. A successful optimization can share any of them when its exact
contract permits it. The existing observation and accepted-root boundaries
decide which claim has been established; physical sharing alone decides none.

## 4. Reuse the checked observation contract without strengthening it

The source-to-candidate statement includes what its consumer observes. Consider `EX-OBSERVATION-SCOPE`, using the admitted cleanup example: source trace `A, C, failure F`, candidate trace `A, failure F`. A projection that retains only the final status returns F for both. The stronger contract also observes required cleanup C, so it distinguishes them. Status agreement neither establishes authorized discharge nor licenses reuse as complete preservation evidence.

A weaker observation keeps a specified part of a stronger one. Write this as `Oweak = pi(Ostrong)`, where `pi` is the exact declared projection. If two strong observations are equal, their weak projections are equal too. The reverse does not follow: in the cleanup example, the same final status does not show that both executions performed cleanup C.

Evidence for the stronger statement can support the projected weaker statement only while its subject, assumptions, trust, policy and applicability remain established. Keeping the same program hash does not turn evidence about final value or status into evidence about cleanup, ownership or nontermination.

This argument is about equality. For a refinement claim, separately justify how the required relation and its direction carry across the projection; equality's projection argument is not a general refinement rule.

This explains existing exact-statement, precision and reuse obligations (COMP-OP-001/011; TARGET-CHECK-001/006/008; TARGET-REUSE-003). It does not add a runtime observer or impose every possible observation on every profile. Observations that an owning contract makes mandatory cannot be projected away just to approve a transformation.

### End-to-end preservation: match the intermediate contract

Different encodings can carry the same information: each may be obtainable from the other by an allowed observation projection. Before treating those mutually projectable observations as equivalent, the projection relationship is a preorder. Group them into equivalence classes, and the relationship between the classes is a partial order for the stated domains and allowed projections.

That does not automatically provide a lattice. In particular, the ordering need not provide a most informative common projection or a least informative common strengthening for every pair of observations: the corresponding meets and joins need not be available.

An observation of final values must say how it handles outcomes with no final value, or restrict its domain. The consumer-relative research account develops these alternatives; none allows a required observation to be discarded.

For `EX-PHASE-COMPOSITION`, suppose one checked stage relates source S to intermediate M and another relates M to target T. Define their *sequential composition* explicitly:

```text
(s,t) belongs to RSM ; RMT iff there exists m with RSM(s,m) and RMT(m,t).
```

Follow the two stages S to M and M to T. For the applicable subjects and contexts, every source/target pair connected by those two stage relations must also satisfy the claimed end-to-end relation RST. This is what `(RSM ; RMT) subset_of RST` means.

The two reports must refer to the same intermediate semantic subject. If they refer to different subjects, an independently established transport between them is needed. Their contexts, remaining premises, trust, observation mappings and refinement directions must also fit together.

Two individually valid reports about M and a different M' cannot simply be chained. Nor can a stage that preserves only final status supply the missing preservation of cleanup C required by a later claim.

As a positive abstract control, same-domain equality relations compose by transitivity when all those inputs agree. For different source/target observation domains, the exact mapping or relation composition must instead be justified. A phase that only establishes candidate validity supplies no missing preservation relation. These are explanatory mathematics and proposed review criteria for the eventual end-to-end compiler account, not a selected proof calculus, a new certificate type or a claim that the current compiler has implemented it.

The contribution of each earlier lesson is now explicit: binding preserves the selected source subject; specialization/erasure retains semantic and use bindings; effect and usage audits establish their distinct validity guarantees; transformation checking supplies correspondence; representation and backend contracts preserve the required outcome under their admitted mappings. No composition argument may omit a mandatory boundary or assume its result while building its predecessor.

## 5. Read a rejection at the boundary that owns it

A malformed source body, a missing binding, an unestablished operational claim and a disproved transformation have different owners. Declared runtime overflow is different again. The [five perspectives](../README.md#SUITE-CONV-005) and [static establishment account](../language/07-operations-definedness-and-failure.md#LANG-OP-009) keep those outcomes separate.

A compiler may reject an unsupported executable request at its owning boundary or refuse an unestablished transformation. That does not waive any positive support required by the applicable profile. `TARGET-SEM-008` applies across adopted profiles; the retained profile map assigns frontend, primitive, audit and transformation obligations to their exact source scopes. An O0 route need not perform heuristic search, but it retains the required audits and downstream gates.

The language and compiler descriptions therefore answer complementary questions: what behavior the expression means, and what has been established before an implementation may rely on a particular artifact. Neither a chapter nor a successful documentary check establishes a Public Language/W2 release claim.

Next: [Functions, lexical scope, and callable interfaces](../language/03-functions-scope-and-callables.md)
