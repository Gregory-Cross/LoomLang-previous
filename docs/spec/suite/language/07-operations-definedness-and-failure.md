# Operations, definedness, evidence, and failure

The Loom Language and Semantic Model. Draft component; exact assembly membership is recorded in the manifests.

This chapter assumes values, function application, and theory-declared Sorts. The [foundations chapter](01-values-bindings-and-functions.md) introduces them. No knowledge of compiler graphs or runtime layouts is needed.

Consider a Boolean operation with one unusual rule: on `False` it returns `True`, and on `True` it has no mathematical result. Now consider code that returns `True` for either input. Could that code implement the operation? It could agree on the operation's permitted input. Could we therefore use the operation at `True`? The code's extra behavior does not change the mathematical meaning.

We will work through three questions: what result the operation means, what establishes that an interpretation satisfies its theory, and what permits a particular implementation at a particular call. The reference contract names this example **F05**; the narrative calls it the Boolean operation defined only on `False`.

The [suite conventions](../README.md) distinguish mathematical outcomes, static establishment, runtime behavior and implementation defects. Marked rule blocks have normative intent; surrounding examples and explanations are informative. The governing documentary combination remains in force.

<!-- rule:LANG-OP-001 -->
<a id="LANG-OP-001"></a>
## 1. What a signature and domain tell us

A theory operation has ordered argument Sorts and a result Sort. Sorts belong to their theories. Two Sorts interpreted using the same ValueSpace remain distinct declarations. A nullary operation has zero arguments, not one implicit Unit argument.

<!-- definition:DEF-EXACT-DOMAIN -->
<a id="DEF-EXACT-DOMAIN"></a>
An exact operation domain states which argument tuples have a mathematical result. It is a proposition under an identified logical schema and formal argument context. The domain condition must be sufficient and necessary for definedness.
<!-- /definition:DEF-EXACT-DOMAIN -->

A merely sufficient condition may serve as a precondition, but must not be described as the exact domain.

The broader semantic record admits schema-bound domain propositions. The selected `LoomPartialHornV1` logic and admitted checking methods restrict what can be checked; that restriction does not make Horn syntax the permanent universe of domain propositions.
<!-- /rule:LANG-OP-001 -->

**Explanation.**

For our example, the argument and result Sort are both `B`, interpreted by Bool. This tells us what kinds of values are involved, before asking which inputs have results.

Write `p : B ⇀ B` for a possibly partial mathematical operation. The symbol `⇀` does not name a runtime status interface. Let `D_p(x)` be the declared domain proposition and `Defined(p(x))` mean that the application denotes. Exactness asks for both implications, abbreviated `D_p(x) ⇔ Defined(p(x))`. This is mathematical notation, not Loom punctuation or a new inference rule.

<details><summary>Provenance</summary>

`TARGET-SEM-004`, `TARGET-SEM-005`; `algebra` LA-02; `kernel_addendum` K-01, K-04.

</details>

<!-- rule:LANG-OP-002 -->
<a id="LANG-OP-002"></a>
## 2. Why an undefined term does not equal itself

In `LoomPartialHornV1`, an application denotes only when its arguments denote and their tuple belongs to the interpreted operation's graph. Equality holds only for denoting terms with equal values. A relation holds only for denoting arguments whose tuple belongs to the relation.

Here `Defined(t)` abbreviates `t = t`; it is not unrestricted reflexivity. Simultaneous substitution respects the complete ordered context and requires every substituted image to denote, including images for unused variables. Admitted renaming or exchange must remap the context correctly; it does not turn the context into an unordered set.
<!-- /rule:LANG-OP-002 -->

**Explanation.**

The expression `p(True)` has no mathematical result. Writing `p(True) = p(True)` does not create two equal values: there are no denotations to compare. By contrast, `p(False)` denotes `True`, so its definedness can be established in this interpretation.

Substituting an undefined expression for an unused variable cannot silently erase the premise that the substitution is defined. Valid context transformations follow the selected logic, not a textual search for a variable name.

**Worked example — empty is not always zero.** In `EX-EMPTY-CONTEXT`, let `E` be an empty abstract carrier. The empty context `[]` has exactly one valuation: the empty assignment. The context `[x:E]` has no valuations, because there is no value to assign to `x`.

Let `c` be a nullary operation whose result Sort is interpreted by the empty carrier `E`. Its algebraic arity is zero and its formal argument context is `[]`. If `c` were total, it would have to return a value for the sole empty argument tuple. Since `E` has no value, that interpretation cannot be a model. A nowhere-defined partial nullary operation is different: its graph can be empty and its exact domain false on that tuple.

The related categorical realization has a **derived** semantic source Unit. That does not give the algebraic operation a Unit argument or imply a unary source-level call. Keep arity zero, context `[]`, and the derived categorical source distinct. These mathematical contexts and carriers do not introduce empty source datatypes or expand the selected reference capability (`kernel_addendum` K-01, K-02; `algebra` LA-04).

<details><summary>Provenance</summary>

`algebra` LA-03; `kernel_addendum` K-02, K-03; `TARGET-SEM-007`.

</details>

## Why both domain directions are needed

The governing rule [LANG-OP-003](08-theories-models-and-interpretations.md#LANG-OP-003) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

Example cluster `EX-F05-MODEL` fixes the interpretation:

```text
Sort B is interpreted by Bool = {False, True}
graph(p) = {(False, True)}
declared domain D_p(x) = (x = False)
```

This fully specifies the partial operation. It intentionally has no entry at `True`. Hold the graph fixed and compare three proposed domains:

| Proposed domain | Every admitted input is defined: sufficiency | Every defined input is admitted: necessity | Exact? |
|---|---|---|---|
| Empty set | Yes, vacuously | No: it omits `False` | No |
| `{False}` | Yes | Yes | Yes |
| `{False, True}` | No: it includes `True` | Yes | No |

Sufficiency alone would allow us to prohibit every call. Necessity alone would allow a call with no mathematical result. Both directions are needed. These counterfactual domain proposals explain the existing example; they add no model to the selected fixture inventory.

<details><summary>Provenance</summary>

`TARGET-ALG-002`; `algebra` LA-04, LA-05; `kernel_addendum` K-01, K-04.

</details>

## What makes an interpretation an admitted model

The governing rule [LANG-OP-004](08-theories-models-and-interpretations.md#LANG-OP-004) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

Formation establishes that a table has the required structure and sorts. Certification establishes that it satisfies the theory and declared domain. A structurally valid table can still be the wrong table.

The five-model **F01–F05 reference selection** uses a particular finite checking method. It is smaller than the **Public Language delivery profile**; neither denotes the **Foundation Executable Preview release claim**. The [compiler chapter](../compiler/08-establishing-model-authority.md#COMP-OP-004) gives the selected method's inputs and trust boundary. Source users need to know which evidence is admitted without first memorizing receipt fields.

<details><summary>Provenance</summary>

`TARGET-ALG-002`, `TARGET-ALG-006`; `algebra` LA-06, LA-09; `kernel_addendum` K-05.

</details>

## Permission belongs to a particular use

The governing rule [LANG-OP-005](09-generics-and-staged-requirements.md#LANG-OP-005) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

Example cluster `EX-F05-USE` changes only the actual argument. Given the same admitted model and realization, `p(False)` has the needed domain fact. Exact finite evaluation establishes that the domain proposition at `True` is false, so that use rejects at domain authorization. A parser error would not demonstrate this intended negative.

Evidence for one model cannot automatically justify another operation with the same carrier. A fact known inside one branch cannot escape that scope without the required justification. Each fact answers a particular question about a particular use.

**Worked example — checking a body under an admitted precondition.** `EX-CONDITIONAL-USE` assumes the same eligible model and realization for `p`, and an explicitly admitted callable-precondition contract. In symbolic notation:

```text
g(x) = p(x)
admitted precondition for g: x = False
```

The body may rely on `x = False` in its admitted checking context to discharge the domain obligation for `p(x)`. At a call `g(a)`, the caller must establish `a = False`, or transfer that obligation through another explicitly admitted precondition contract before the relying boundary. `g(False)` supplies the domain fact; `g(True)` contradicts it. An arbitrary `g(a)` without an established fact or admitted transfer remains unauthorized. Conditional checking moves an obligation through a checked contract; it does not erase it or make a branch-local fact globally reusable.

Here the predicate is a sufficient admitted precondition, not a claim that the complete exact domain of `g` has been established. The sketch adds no Loom syntax, implemented callable/generic capability, implicit runtime test or status wrapper (`generic` G-04; `algebra` LA-10).

<details><summary>Provenance</summary>

`TARGET-SEM-004`, `TARGET-ALG-003`, `TARGET-ALG-004`; `algebra` LA-08, LA-10.

</details>

<!-- rule:LANG-OP-006 -->
<a id="LANG-OP-006"></a>
## 6. Evaluation includes order

Arguments are evaluated before application. A let-bound expression is evaluated before its body. Composition evaluates the inner morphism before the outer. A conditional evaluates its condition and exactly one selected branch. A match evaluates its scrutinee once and exactly one selected arm. Every compiler phase preserves required observable effect and failure order.

Extensional algebra alone does not authorize operational changes. Failure order, observable rounding or traps, allocation observations and ownership timing require the operational authority specified by the transformation contract. Applicable nontermination behavior must also be preserved.
<!-- /rule:LANG-OP-006 -->

**Explanation.**

If a subexpression reports recoverable failure, evaluating a different failing subexpression first can change what the caller observes. Agreement on successful final values leaves this question unanswered. The next example uses only integers to make the difference visible.

**A familiar law still needs its semantic setting.** `EX-LAW-SETTING` considers the projection equation `pi1 ∘ <f,g> = f`. It may be a valid mathematical equation in its declared category, for its admitted morphisms and equality. Now interpret the similarly shaped program expression `fst(pair(f(x), g(x)))` strictly. If `f(x)` returns normally and `g(x)` reports checked overflow, constructing the pair reaches that failure, while replacing the expression by `f(x)` returns normally. The mismatch does not depend on which sibling is evaluated first: strict construction must obtain both pair components before projection can return.

This does not reject the mathematical law. It shows that executable use must identify the law's category, morphisms and equality, the correspondence from the program operations to that setting, and the operational premises under which the rewrite preserves the required observations. A name or familiar equation is not rewrite authority. No optimizer rule or new law-catalogue format is selected by this example.

<details><summary>Provenance</summary>

`TARGET-SEM-008`, `TARGET-CHECK-008`; `kernel_base` SEM-OPTIMIZATION-AUTHORITY-001.

</details>

<!-- rule:LANG-OP-007 -->
<a id="LANG-OP-007"></a>
## 7. Addition can mean three different operations

Unqualified fixed-width integer arithmetic selects the checked family. Explicit wrapping and saturating names denote other operations. A mutable ambient mode must not choose among them; identities and permitted laws remain distinct through compilation.

Signed 64-bit checked addition reports the specified recoverable failure on overflow and produces no result. Wrapping addition is total modulo `2^64`, interpreted as signed two's complement. Saturating addition clamps to the signed range. Wrapping laws do not automatically apply to the other operations. The retained primitive contract owns the full operation/status table.
<!-- /rule:LANG-OP-007 -->

**Explanation.**

Example cluster `EX-CHECKED-ORDER` lets `MAX = 2^63 - 1`:

```text
(MAX +checked 1) +checked (-1)     → overflow in the inner addition
MAX +checked (1 +checked (-1))     → MAX
```

The first expression cannot obtain the inner value needed for its outer addition. In the second, the inner expression yields zero. Reassociation changes the checked outcome. Both wrapping groupings yield `MAX`. Saturating left and right groupings yield `MAX - 1` and `MAX`, respectively, demonstrating why saturation also cannot inherit wrapping reassociation.

These spellings identify operations, not infix source syntax. All outcomes here are contract-derived examples; they have not been executed for this revision.

<details><summary>Provenance</summary>

`TARGET-CORE-002`; `primitive` §§2–4, 7; `kernel_base` SEM-OPTIMIZATION-AUTHORITY-001.

</details>

## 8. Follow runtime failure into Effects

The [Effects chapter](05-effects-failure-and-continuations.md#LANG-OP-008) owns the runtime-failure rule. Here the domain and realization examples show why mathematical definedness and executable failure remain distinct.

**Explanation.**

An operation may be guaranteed to return, guaranteed to return under a precondition, permitted to report specified recoverable failure, or capable of nontermination. The target uses these names; the table is a reading aid, not a single ranking of capabilities:

| Classification | Reading |
|---|---|
| `ProvenTotal` | The required totality guarantee is established |
| `TotalUnderPrecondition(P)` | The guarantee relies on the stated proposition |
| `StatusPartial(signature)` | The operation has declared recoverable failure behavior |
| `GeneralRecursive` | General recursion may fail to terminate absent further proof |
| `Unknown` | The required totality claim has not been established |

Constant-`True` code can agree with our partial operation on `False` without authorizing any outcome for `p(True)`. A hypothetical checked wrapper could specify that `True` reports domain failure. This would be a different interface needing its own decision and operational contract. The F01–F05 selection does not admit that wrapper merely because we can describe it. Any `Outcome` notation in a wrapper sketch would also need to identify source coproduct versus status semantics.

Full-domain coverage is a logical guarantee. It does not mandate enumerating arbitrary carriers. The applicable evidence policy determines how that guarantee may be established.

**Setup.** `EX-DOMAIN-HOIST` assumes the exact F05 model, full realization and all other executable prerequisites.

**Original computation.** In an abstract conditional, the `x = False` branch validly establishes the domain fact before evaluating `p(x)`. The other branch returns a separately valid value without calling `p`.

**Proposed movement.** Moving `p(x)` ahead of the branch choice would also call it when `x = True`. That new call is unauthorized, even if the implementation returns `True` for either input.

**When this particular objection does not apply.** Suppose `x = False` has been independently established and is in force on every path reaching the proposed new location. That is the dominating fact needed here. The movement is then not rejected for this missing-domain reason, but it still needs every other transformation and operational obligation.

This explanatory sketch adds neither source punctuation nor a runtime domain-test fallback.

<details><summary>Provenance</summary>

`TARGET-SEM-008`, `TARGET-SEM-009`, `TARGET-CHECK-008`, `TARGET-ENTITY-003`, `TARGET-EFFECT-002`, `TARGET-EFFECT-007`; `algebra` LA-08, LA-09; `charter_addendum` CH-04; `primitive` §3.

</details>

<!-- rule:LANG-OP-009 -->
<a id="LANG-OP-009"></a>
## 9. What an unfinished check tells us

A completed exact negative query can establish falsity in its admitted scope. Failure to obtain positive evidence does not itself establish falsity. Rejected evidence, insufficient precision, unsupported checking, deterministic admission rejection and interrupted execution retain their distinct meanings. None grants the missing use permission.

A negative result in a declared abstraction must not be reported as a stronger statement about all concrete executions. An unestablished answer cannot support successful relying phase publication.
<!-- /rule:LANG-OP-009 -->

**Explanation.**

Example cluster `EX-INCOMPLETE-CHECK` fixes an admitted query against the exact F05 model and its current certification, complete content, context, domain formula and valuation. It contrasts completed exact evaluation at `False`, completed exact evaluation at `True`, and cancellation before completion. The first establishes domain truth, the second establishes falsity, and the third establishes neither. Candidate evaluation without model certification does not supply that admitted-query authority. Expected answers cannot stand in for completed evidence.

The [compiler outcome account](../compiler/07-establishing-operation-authority.md#COMP-OP-009) owns the selected names `False`, `NotEstablished`, `AdmissionRejected` and `ExecutionInterrupted`, with their phase-publication consequences. They describe static checking outcomes, not values returned by `p`.

A hard OS termination can leave neither an answer nor a completion receipt. It is an environmental observation, not evidence that the proposition is false or that the compiler violated its contract. A malformed published artifact, by contrast, is judged against the implementation guarantee. The [suite's outcome perspectives](../README.md#SUITE-CONV-005) keep those questions separate.

<details><summary>Provenance</summary>

`TARGET-CHECK-007`; `algebra` LA-08; `kernel_addendum` K-06.

</details>

## What remains after proof erasure

The governing rule [LANG-OP-010](09-generics-and-staged-requirements.md#LANG-OP-010) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

An admitted `p(False)` call can execute without a proof object passed as an argument. The compiler retains why that use was justified and what remains required of later consumers. The [companion chapter](../compiler/07-establishing-operation-authority.md) follows that information through the concrete checking responsibilities.

Proof representation and computational information are different. A theorem witness justifying a branch may disappear, while a branch tag, status payload, resource-state value or distinct control edge needed to produce the promised observable outcome must remain available in an admitted runtime form. Compiler-only authority can establish why retaining or transforming that information is sound; it cannot serve as the runtime discriminator after erasure. This distinction introduces no runtime theorem object or implicit dictionary.

Concrete producer/validator allocation is discussed in the [selected-F05 compiler account](../compiler/03-establishing-callable-authority.md). Its open allocation question does not authorize deferring an obligation due before erasure.

<details><summary>Provenance</summary>

`TARGET-SEM-006`, `TARGET-PIPE-004`, `TARGET-PIPE-005`; `algebra` LA-10; `kernel_addendum` K-08.

</details>

Next: [Establishing operation authority](../compiler/07-establishing-operation-authority.md)
