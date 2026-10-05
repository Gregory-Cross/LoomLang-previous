# Expressions and evaluation

The Loom Language and Semantic Model. Draft component; exact assembly membership is recorded in the manifests.

The [foundations](01-values-bindings-and-functions.md) introduced values, ValueSpaces and morphisms. Now we follow a computation. An expression describes work that may produce a value; a ValueSpace expression describes the semantic space in which a value belongs. Reading both as merely “a type” loses the distinction between doing work and describing its result.

We will use the same small program in both volumes:

```text
fn{double_plus_one, {x},
    add{mul{x, 2}, 1}}
```

This spelling comes from the existing fixture discussed in the [baseline](../implementation-baseline.md). In the interpretation used here, `x` is an I64 parameter and `add` and `mul` select checked integer primitives. The following results are derived from their contracts, not observed executions of the fixture. The [compiler companion](../compiler/02-preserving-evaluation.md) follows what each boundary must preserve.

## 1. Start with the values that a computation needs

To apply `add`, we need its argument values. One is the result of `mul{x, 2}`; the other is the integer `1`. To apply `mul`, we need the value supplied for `x` and the integer `2`. These dependencies are visible before choosing registers, memory locations or a calling convention.

<!-- rule:LANG-EVAL-001 -->
<a id="LANG-EVAL-001"></a>
### Rule: preserve the semantic shape of application

As subordinate restatements of LANG-FOUND-001 and LANG-FOUND-002, product values retain ordered semantic component structure, and a function has an exact source ValueSpace and codomain with an explicit source application convention. Multiple source arguments and one product argument are not interchangeable merely because they flatten to the same physical fields. A semantic projection identifies a component path, not a byte offset. Reassociation requires its explicit semantic transport; equal flattened size does not establish identity.
<!-- /rule:LANG-EVAL-001 -->

**Explanation.** **Mathematical input:** uncurried integer addition takes its two integers together as one ordered pair in `I64 × I64`.

**Source parameters:** that mathematical description does not say that every declaration with two source parameters is a declaration with one tuple-valued parameter.

**Their connection:** the declared source application convention determines how the supplied arguments correspond to the morphism's input.

**Worked example.** At `x = 3`, the multiplication needs `(3, 2)` and yields `6`; the addition then needs `(6, 1)` and yields `7`. The pair `(6, 1)` is structured semantic input. Flattening it for a backend cannot turn the second component into the first or recover a missing source convention.

The nearby negative is structural, not numerical: `(A × B) × C` and `A × (B × C)` can have corresponding values without becoming the same ValueSpace expression. An explicit isomorphism can connect them. Treating them as identical because each has three flattened fields skips that connection.

<details><summary>Provenance and ownership</summary>

Canonical introductory owners: [LANG-FOUND-001](01-values-bindings-and-functions.md#LANG-FOUND-001), [LANG-FOUND-002](01-values-bindings-and-functions.md#LANG-FOUND-002). Retained sources: `TARGET-SEM-007`, `TARGET-ENTITY-001`, `TARGET-FN-001`; `kernel_base` SEM-PRODUCT-001. This rule does not redefine those concepts or expand constructor support.

</details>

### Choose the source tree before justifying another grouping

Parsing association and algebraic reassociation answer different questions.
A source convention determines which application tree a spelling denotes.
Once that tree and its operation bindings are fixed, a proposed replacement
needs a relationship to that exact meaning. A parser's left- or right-grouping
convention supplies no associativity theorem. Conversely, a theorem does not
silently change what the source notation originally selected.

For a mathematical illustration, `(10−3)−2` gives 5 and `10−(3−2)` gives 9.
These are two explicit trees over subtraction, not competing interpretations
that a compiler may freely interchange. This example proposes no infix syntax,
precedence table or new source application convention for Loom. The existing
grammar still owns parsing; semantic binding identifies the actual operation.

The positive case is the [Boolean AND construction in §1](10-structural-algorithms-and-library-contracts.md).
Its finite equation relates two already identified trees. To use that equation
for executable replacement, also establish the chosen realization and required
evaluation, failure, resource and usage observations. Even an associative
mathematical operation does not by itself permit reordering the computations
that produce its operands. This separates three useful responsibilities:
faithfully recover the source tree, establish the applicable mathematical
relationship, and justify the proposed executable change at its consumer.

## 2. Value dependencies constrain evaluation

For the successful case, the specified evaluation proceeds as follows:

```text
x = 3 → checked multiply by 2 → 6 → checked add 1 → 7
```

Each arrow relies on the previous step producing the value it needs. Mathematical replacement of a variable, source binding and executing an expression are different activities: resolving `x` tells us which parameter it names; executing the body performs the operations.

<!-- rule:LANG-EVAL-002 -->
<a id="LANG-EVAL-002"></a>
### Rule: retain strictness and selected control flow

LANG-OP-006 owns evaluation order. Applied here, arguments are evaluated before application, a let-bound expression before its body, and the inner morphism before the outer in composition. A conditional evaluates its condition and exactly one selected branch; a match evaluates its scrutinee once and exactly one selected arm. Required observable effect and failure order is preserved. Dropping a source use does not by itself authorize dropping the work that produced its value.
<!-- /rule:LANG-EVAL-002 -->

**Explanation.** This gives dependency and control-flow order, not an invented universal left-to-right rule for sibling arguments. Where the selected source or operation contract imposes additional observable ordering, that ordering is retained. The example's inner multiplication must precede the outer addition regardless of how harmless literal arguments are scheduled.

**Worked example — an unused result still comes from work.** In `EX-STRICT-BODY`, use the following abstract notation, not a proposed Loom spelling:

```text
let unused = double_plus_one(MAX) in 0
```

`MAX` denotes the largest I64. Checked multiplication by two fails, so the body does not yield `0`. Replacing the whole expression by `0` merely because the local result is unused changes the behavior. This is an operational argument; the logical simultaneous-substitution rule used for theory terms is not a license to erase a source computation.

**Worked example — selection matters.** `EX-SELECTED-EVALUATION` uses another symbolic expression:

```text
if flag then double_plus_one(MAX) else 0
```

For `flag = False`, the failing call is not evaluated and the expression yields `0`. For `flag = True`, the selected call reports overflow. Eagerly computing that call before inspecting `flag` changes the False case. A match has the analogous selection boundary, with the additional explicit requirement that the scrutinee be evaluated once. The AVS/pattern module will supply the fuller construction and exhaustiveness account; this paragraph introduces neither new pattern syntax nor an exception to it.

The condition in this sketch is an executable Boolean. A proposition about `flag` is not automatically a runtime Boolean or a new runtime decision procedure; the retained [operation rules](09-generics-and-staged-requirements.md#LANG-OP-005) govern that separate question.

<details><summary>Provenance and ownership</summary>

Canonical owner: [LANG-OP-006](07-operations-definedness-and-failure.md#LANG-OP-006). Retained sources: `TARGET-SEM-008`; `kernel_base` SEM-EVALUATION-ORDER-001, SEM-EFFECT-001, SEM-PARTIALITY-001. The unused-result example also relies on the primitive contract §§2–3 and the ordinary local-binding/call prerequisites; it is not an executed negative test.

</details>

## 3. Producing a value is not the only declared outcome

An integer result and a recoverable failure are different observations. To understand `double_plus_one`, knowing only “I64 in, I64 out” is therefore insufficient.

<!-- rule:LANG-EVAL-003 -->
<a id="LANG-EVAL-003"></a>
### Rule: keep the selected operation and its failure contract

LANG-OP-007 owns the distinct integer families. Plain `add` and `mul` select checked operations; overflow reports the declared recoverable failure and produces no result. Explicit wrapping operations have their separate modulo-`2^64` meaning. Neither a mutable ambient mode nor a later representation choice may exchange those identities. A host panic, exception or hardware trap must not replace the primitive's contracted boundary behavior.

Under the failure distinctions of LANG-OP-008 and SUITE-CONV-005, a declared runtime failure is not a parser error, an unestablished static claim, mathematical undefinedness or an implementation invariant failure. An executable transformation must preserve the applicable outcome and ordering obligations, not only values on successful executions.
<!-- /rule:LANG-EVAL-003 -->

**Explanation.** `EX-DOUBLE-PLUS-ONE` changes one fact at a time, assuming the stated source/binding/typing prerequisites and an executable implementation satisfying the primitive contracts:

| Actual input and selected operations | Contract-derived observation |
|---|---|
| `x = 3`, checked multiply and add | Multiplication yields `6`; addition yields `7` |
| `x = MAX`, same checked operations | Multiplication reports overflow; the outer addition has no multiplication result to consume |
| `x = MAX`, explicitly wrapping multiply and add | Multiplication yields `-2`; addition yields `-1` |

The last row deliberately describes a different program using different operation identities. It does not repair or reinterpret the checked program. The checked failure row is a runtime-outcome example, not a claim that all compiler configurations must accept every spelling or statically known failing program.

**Why the distinction matters.** A rewrite that is correct for mathematical integers can be wrong for bounded checked integers. The [reassociation example](07-operations-definedness-and-failure.md#LANG-OP-007) compares two parenthesizations whose checked outcomes differ. The compiler must retain the selected operation and justify any change to evaluation, even when both versions are well typed.

**Observation scope matters.** Equal returned values or status do not establish preservation of every observable behavior. [Effects, failure, and continuations](05-effects-failure-and-continuations.md) explains effect prefixes, cleanup, ownership and applicable nontermination observations. The [compiler preservation account, §4](../compiler/02-preserving-evaluation.md) owns the formal projection and evidence-reuse conditions; neither account creates a universal observation policy.

<details><summary>Provenance and ownership</summary>

[LANG-OP-007](07-operations-definedness-and-failure.md#LANG-OP-007), [LANG-OP-008](05-effects-failure-and-continuations.md#LANG-OP-008), [SUITE-CONV-005](../README.md#SUITE-CONV-005); retained `TARGET-CORE-002`, `TARGET-SEM-009`, `TARGET-CHECK-008`; `primitive` §§2–3, 6; `kernel_base` SEM-PARTIALITY-001. Syntax, usage, resource and executable-admission obligations remain in scope under their own owners.

</details>

## 4. What support this chapter does—and does not—promise

Strict ordered evaluation is a baseline obligation across adopted profiles. The retained profile map assigns parser/source obligations to the admitted Foundation subset and full Public Language scope, and compiler preservation/primitive obligations to their named Core Compiler scope. Merely mentioning ValueSpace expressions does not require every entity or schema variant in every profile.

These rules describe common semantic obligations on the road toward Public Language/W2. They do not declare a W2 preview, choose the Foundation release subset, admit generics or dynamic dictionaries, or claim current source-to-native completion. The [baseline](../implementation-baseline.md) remains the implementation account. The next [compiler chapter](../compiler/02-preserving-evaluation.md) distinguishes a valid computation, sufficient compiler authority and an authorized successor.

Next: [Preserving an expression through compilation](../compiler/02-preserving-evaluation.md)
