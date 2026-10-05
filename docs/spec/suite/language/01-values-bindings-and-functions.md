# Values, bindings, and functions

The Loom Language and Semantic Model. Draft component; exact assembly membership is recorded in the manifests.

A program names values and describes computations involving them. Before considering models or evidence, we need to distinguish a value from its ValueSpace, a name from what it refers to, and a mathematical operation symbol from a concrete morphism. This chapter supplies those foundations for [operations and definedness](07-operations-definedness-and-failure.md).

**Worked example — from a value to a computation.** Write `False : Bool` to say that the value `False` inhabits Bool. Pair it with the integer `3`: the new value `(False, 3)` inhabits the ordered product `Bool × I64`. The pair is one structured value; forming it does not change `False` into a different kind of Boolean.

Now consider Boolean negation as a morphism `not : Bool → Bool`. Applying it to `False` yields `True`. We have described a value, a ValueSpace, a compound value and a computation without choosing a memory layout. A later compiler stage selects an explicit representation satisfying those meanings and contracts. These are mathematical examples, not proposed parser spellings or claims that these expressions were compiled.

<!-- rule:LANG-FOUND-001 -->
<a id="LANG-FOUND-001"></a>
## 1. A value's meaning comes before its representation

ValueSpaces and morphisms are target-independent semantic entities. Physical layout, ABI fields, storage locations and ownership actions belong to later compiler artifacts. Equal physical layout does not establish semantic equality; one semantic ValueSpace may have multiple explicit representations.

Value-space expressions preserve exact ordered structure. Product, coproduct, exponential and Unit expressions are distinct forms. Equal flattened component counts do not identify differently associated product expressions. An explicit isomorphism may support transport without making its endpoints identical.
<!-- /rule:LANG-FOUND-001 -->

**Explanation.**

`False` and `True` are values of Bool. Their semantic meaning does not depend on whether a selected backend represents them as bits, bytes or something else. Similarly, an integer's ValueSpace tells us more than the number of bytes that happens to store it.

Write `A × B` for an ordered product, `A + B` for a coproduct in mathematical notation, and an arrow for a morphism's source and target ValueSpaces. These are semantic forms, not a proposed parser syntax. `(A × B) × C` and `A × (B × C)` retain different associations even if a machine can store their components similarly.

Mathematical notation also carries a semantic setting. A law about products identifies its morphisms and equality; it is not automatically a rewrite for strict computations that can fail or consume resources. The [operation lesson](07-operations-definedness-and-failure.md) supplies a concrete projection-law counterexample. The [AVS lesson](04-avs-constructors-and-matching.md) uses product fields and coproduct alternatives in an ordinary program, keeping their semantic identity separate from runtime tags.

<details><summary>Provenance</summary>

`TARGET-SEM-001`, `TARGET-SEM-002`, `TARGET-SEM-007`, `TARGET-ENTITY-001`; `kernel_base` SEM-ISOMORPHISM-NOT-IDENTITY-001.

</details>

<!-- rule:LANG-FOUND-002 -->
<a id="LANG-FOUND-002"></a>
## 2. A morphism has more than an input and output shape

A concrete morphism has one exact source ValueSpace and codomain, together with its totality, effect, admitted failure, computability and provenance contracts. Here its source “domain” names the input carrier; an operation's exact mathematical domain is the subset where that partial operation is defined. These must remain distinct.

A function declaration denotes a morphism or morphism schema. Multiple parameters retain an explicit source application convention and derived product tree or curried structure. Arity and association must not be inferred from flattened physical components.
<!-- /rule:LANG-FOUND-002 -->

**Explanation.**

A function taking an integer and producing an integer might compute checked addition, wrapping addition or an unrelated function. The arrow alone does not identify that behavior or tell us whether it can fail. Likewise, two source parameters and one product parameter can be related without being the same application convention.

<details><summary>Provenance</summary>

`TARGET-ENTITY-003`, `TARGET-FN-001`.

</details>

<!-- rule:LANG-FOUND-003 -->
<a id="LANG-FOUND-003"></a>
## 3. A theory declares Sorts; an interpretation supplies meanings

A theory is static many-sorted semantic content declaring Sorts, operation and relation symbols, laws and admitted extensions. Its Sorts are owner-bound declarations, distinct from executable ValueSpaces and generic parameters. An operation symbol declares its sorted signature; the symbol is distinct from its interpretation and executable realization.

<!-- definition:DEF-INTERPRETATION -->
<a id="DEF-INTERPRETATION"></a>
An interpretation maps required Sorts and symbols to their concrete semantic meanings.
<!-- /definition:DEF-INTERPRETATION -->

Complete interpretation, model certification and executable realization retain separate obligations. Two Sorts may be interpreted by the same carrier without becoming the same declaration. A theory does not prescribe one runtime layout for its models.
<!-- /rule:LANG-FOUND-003 -->

**Explanation.**

In the later Boolean example, a theory declares a Sort named `B` and an operation symbol named `p`. An interpretation assigns Bool as the meaning of `B`. It also chooses a particular partial graph for `p`: which inputs `p` is defined on, and the result for each of those inputs.

A Sort declared by a second theory remains a different declaration even if its interpretation also uses Bool. That is why the operations chapter identifies both the declaration and the selected model when discussing a call.

The full theory/model language is developed later. This introduction supplies only the vocabulary required to read the example; it does not enable every theory form in the finite reference selection.

<details><summary>Provenance</summary>

`TARGET-ENTITY-005`, `TARGET-ENTITY-006`; `algebra` LA-02, LA-04; `kernel_addendum` K-01.

</details>

**Worked example — one declaration, two occurrences.** Imagine an expression that uses a parameter named `x` twice. Binding connects both occurrences to the same declaration:

```text
declaration d (spelled "x") → bound identity X
first occurrence r1       → X
second occurrence r2      → X
```

Read the picture this way:

- **Two uses, one meaning.** `r1` and `r2` are two separate places where `x` is written. Binding
  does not merge them. Each keeps its own occurrence identity, so later phases can still tell the
  uses apart, for example when checking how often a value is used, or pointing an error at the
  exact use.
- **Scope decides, not spelling.** Both uses mean `X` because, at each use, lexical scope resolves
  the name `x` to the declaration `d`. Matching spelling proves nothing. A parameter spelled `x`
  in another function, or an inner declaration that shadows `d`, has its own bound identity
  (say `Y`), and its uses mean `Y`, not `X`.
- **Notation only.** The labels `d`, `X`, `r1` and `r2`, and the arrows, are notation for
  explaining binding. They are not Loom syntax; no program writes them.

Section 4 states this as rule LANG-FOUND-004: names resolve to stable bound identities, and later
phases never look a declaration up again by its spelling.

<!-- rule:LANG-FOUND-004 -->
<a id="LANG-FOUND-004"></a>
## 4. Binding connects an occurrence to its declaration

Executable source names resolve under lexical scope, imports and shadowing to stable bound identities. Later phases must not rediscover declaration identity through display-string lookup. Module identity preserves ordered declarations, imports, exports and provenance; filesystem paths and timestamps remain diagnostic provenance rather than semantic identity.

The public language's abstract forms include declarations, local binding and application. Its syntax is structural and prefix-oriented; versioned punctuation does not replace the abstract forms' semantic contract. Multi-element bodies preserve the full ordered sequence, including elements preceding the final expression.
<!-- /rule:LANG-FOUND-004 -->

**Explanation.**

Example cluster `EX-SOURCE-BINDING` uses an existing repository fixture:

```text
fn{double_plus_one, {x},
    add{mul{x, 2}, 1}}
```

The occurrence `x` in `mul` refers to this function's parameter. Giving a parameter in another function the same spelling would not connect their bindings. The [baseline](../implementation-baseline.md) follows this actual fixture by source inspection and explains why `add` and `mul` resolve to checked primitives there. No execution result is claimed here.

<details><summary>Provenance</summary>

`TARGET-PIPE-002`, `TARGET-MOD-001`, `TARGET-PARSE-002`, `TARGET-PARSE-003`; target §5.1.

</details>

## 5. A callable carries obligations beyond its signature

The [Functions chapter](03-functions-scope-and-callables.md#LANG-FOUND-005) owns the callable rule. This introductory account explains why its additional obligations matter.

**Explanation.**

A captured function can depend on a value that must remain live. Learning that it has an integer-to-integer signature does not tell us how often it may be called or where it may escape. Later chapters develop those questions. The [operations chapter](07-operations-definedness-and-failure.md) first explains another such obligation: whether an actual argument lies in an operation's exact domain.

Before that, continue to [Expressions and evaluation](02-expressions-and-evaluation.md) to follow the ordinary checked-arithmetic program one step at a time.

<details><summary>Provenance</summary>

`TARGET-FN-002`, `TARGET-FN-003`, `TARGET-FN-004`.

</details>

Next: [Binding and semantic identities](../compiler/01-binding-and-semantic-identities.md)
