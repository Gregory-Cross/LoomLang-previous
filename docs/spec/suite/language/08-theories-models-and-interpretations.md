# Theories, models, and interpretations

The Loom Language and Semantic Model. Draft component; exact assembly membership is recorded in the manifests.

A combining algorithm can work with many kinds of values while requiring surprisingly little mathematics. To regroup a nonempty combination, it needs an associative operation. To combine an empty sequence as well, it also needs an identity element. Choosing the required theory tells us which questions to ask of an implementation, but does not choose what the operation means.

This chapter develops that distinction through the selected finite Boolean models. The later retained-object example is a stipulated mathematical miniature and proposed capability illustration. Marked inherited rules retain their existing scope; the surrounding exposition adds no checking method or source syntax to F01–F05.

## From a presentation to a particular meaning

A Semigroup presentation declares a Sort `Element`, a total binary operation `combine`, and associativity. Monoid extends that presentation with a nullary operation `unit` and left and right identity laws. These declarations describe what an interpretation is required to supply. They do not yet say whether combining `False` and `True` gives `False` or `True`.

The [foundations definition of interpretation](01-values-bindings-and-functions.md#DEF-INTERPRETATION) supplies the bridge from declarations to meanings. Here `Element` is interpreted by the semantic Bool ValueSpace. The following complete tables distinguish the selected conjunction and disjunction interpretations:

| First argument | Second argument | BoolAnd combine | BoolOr combine |
|---|---|---|---|
| False | False | False | False |
| False | True | False | True |
| True | False | False | True |
| True | True | True | True |

We write `and_B` for the selected BoolAnd operation in the continuing algorithm story. BoolAndMonoid has `unit() = True`; BoolOrMonoid has `unit() = False`. The unit takes zero arguments. Interpreting its result Sort by Bool does not turn its declaration into a concrete Bool signature or introduce a Unit argument.

For conjunction, both parenthesizations of three inputs yield `True` exactly when all three inputs are `True`. This establishes the mathematical associativity argument. `True AND x = x = x AND True` establishes the unit laws. Disjunction has the corresponding argument with “at least one input is True,” and `False` is its unit. This explanation of the tables is distinct from supplying the evidence demanded by a selected checker.

<!-- rule:LANG-OP-003 -->
<a id="LANG-OP-003"></a>
## A complete interpretation can describe a partial operation

A complete interpretation maps every effective required sort, operation and relation exactly once, including inherited members. Completeness does not require every operation to be total or every abstract carrier inhabited.

In a validated complete finite partial-function graph, an absent input tuple means undefinedness. In a validated complete relation, an absent tuple means falsity. Those meanings do not apply to missing declarations, dangling references, partly constructed tables or open databases with incomplete contents.
<!-- /rule:LANG-OP-003 -->

**Explanation.** Completeness concerns the interpretation's coverage of required declarations and their exact meanings. It is compatible with a partial operation: the [earlier Boolean example](07-operations-definedness-and-failure.md) completely describes `p(False) = True` and undefinedness at `True`. A missing declaration is not that intentional absence of a graph row. Similarly, two theory Sorts can both be interpreted by Bool while remaining distinct source declarations.

<!-- rule:LANG-OP-004 -->
<a id="LANG-OP-004"></a>
## What makes an interpretation an admitted model

A law declaration is not evidence that an interpretation satisfies it. Certification requires complete interpretation and admissible evidence for every required law and both domain directions under the selected evidence policy. A theory axiom expresses an assumption on models; it cannot certify an arbitrary candidate interpretation.

Property tests and finite enumeration may provide `Tested` evidence without creating or strengthening a law. Certification requires the evidence/checking contract admitted for that capability. Unsupported evidence does not become admissible because it produces the expected answer.

Certification establishes the mathematical claim. Semantic-only models can serve admitted mathematical queries without executable implementations. Executable eligibility additionally requires checked realization and applicable effect, failure, resource, usage and call-domain contracts.
<!-- /rule:LANG-OP-004 -->

**Explanation.** A presentation asks for associativity; it cannot answer its own question about every proposed table. A candidate can be well formed yet nonassociative. For example, replacing conjunction by NAND gives `True` for the left grouping and `False` for the right grouping on `(True, True, False)`. It therefore cannot supply the requested Semigroup model. This counterexample changes the operation, not the law being requested, and is an informative control outside the selected five fixtures.

The useful positive result is now specific: under the selected evidence policy, BoolAndSemigroup or BoolOrSemigroup can support consumers requiring the corresponding certified mathematical operation. Executable use additionally needs a checked realization and the actual call's obligations. A theorem about the table and code that happens to use the word `combine` do not establish that correspondence.

## Asking for only the needed structure

A nonempty associative reduction needs the Semigroup structure. An empty-capable reduction also needs a unit. This difference gives inclusion and reduct a practical purpose.

**Presentation direction.** The bounded inclusion goes from the parent Semigroup presentation to the child Monoid presentation. It preserves the parent’s declarations, signatures, domains and laws.

**Model direction.** A reduct takes a certified child interpretation and keeps the parent’s part. This goes from Monoid to Semigroup. For BoolAndMonoid, the resulting parent view supplies conjunction with the Semigroup obligations. Its interface omits the extra unit.

**When the view is requested.** Under the retained bounded contract, an explicit request for this reduct triggers projection and fresh certification under the parent contract. Certifying the child does not eagerly publish every parent view.

**What the view retains.** It keeps its inclusion path and provenance even when its projected content equals another view’s content. It is neither a synthetic named parent declaration nor an automatically registered implicit candidate. [Local algebra, LA-07](../../../compiler/LOCAL_STATIC_ALGEBRA_AND_THEORY_INTERPRETATION_SPEC.md) governs these details.

Explicit structure and recognition are both useful ways to reach a consumer. A user can select the conjunction model directly. In a proposed recognizer interface, a tool could inspect the exact operation table, propose its correspondence to conjunction, and submit that relationship for the consumer's required checks. It would discover usable structure without making a recognizer's success flag authoritative. A proposed constructor could instead assemble an operation from justified components and establish the resulting correspondence. Recognition finds a relationship; construction produces a candidate with a relationship to establish. Neither has to precede the other universally.

## Three different kinds of alternatives

Fix an explicitly selected BoolAndSemigroup and its exact associativity claim. Supplying a second independently complete, admissible witness for that same claim gives another justification. It does not create a second model. The selected finite policy permits multiple complete witnesses; an illustrative proof through a different theorem system would need its own admission and is not added here.

This names mathematical model content. A [LoomLab representation/evidence
instance](../../../research/loomlab/01_representation_graph.md) can instead bind
the particular witness and have a different research identity; an admission
receipt can bind the checking attempt and policy. Neither replaces the model's
semantic identity. These qualifications preserve the existing research replay
domain, not prescribe a shared new identity schema.

Now extend a permitted implicit candidate scope containing only eligible BoolAndSemigroup to also contain eligible BoolOrSemigroup. There are two mathematical choices. Both use Bool and satisfy Semigroup, but their results differ on `(False, True)`. The unique-candidate requirement now fails for a new implicit request; explicit conjunction selection still identifies conjunction. Registration order cannot choose the meaning.

Finally, suppose two implementations are independently shown to realize that already selected conjunction operation, one through a table lookup and one through conditional code. Under a stipulated matching operational contract, an implementation policy could choose between them while preserving the mathematical selection. Those additional realization routes are illustrative, not newly admitted F01–F05 realization methods. A disjunction implementation is not an alternative realization of conjunction merely because it too is associative.

## Useful mathematics without enumeration or execution

Consider a separate, stipulated semantic miniature over mathematical integers. Retain an opaque predicate `P` and the exact definition

```text
S = { z in Integers | P(z) and z >= 0 }.
```

Suppose this miniature supports definition expansion and conjunction elimination, but supplies no enumerator for `S`, no executable decider for `P`, and no native realization of the collection. Asked whether membership implies nonnegativity, it returns the exact theorem `z in S implies z >= 0`: substitute the membership definition and take its second conjunct. The result answers a useful query without deciding whether any particular integer satisfies `P`. Failure to enumerate `S` does not prevent this derivation. This is a proposed demonstration with explicitly stipulated rules, not a new actual Loom query profile.

Representation, observation, enumeration, checking, and execution thus answer separate questions. Retaining an exact definition supports the stated symbolic observation and check; it does not supply the other capabilities. Similarly, in a pure, total mathematical-integer miniature, `M.f(x) + (2 * 3)` can become `M.f(x) + 6` while preserving the selected `M.f`, its argument, and context. An equally named `N.f` cannot replace it. Unequal residual syntax alone does not establish unequal denotations.

The [MG/SSG/PSG proposal](../../drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md) organizes this ambition: MasterGraph retains reusable mathematics, a Session Structure Graph pins what a session may consider, and a Program Structure Graph records particular commitments. Working proposals and checked local results have their own scope; they do not silently revise old selections. These are conceptual responsibilities, not a demand for a universal intermediate representation. The [research companion](../../../research/recovery/recovery-to-target-design.md) develops recognition, construction, and retained mathematics further. Next, [establishing model authority](../compiler/08-establishing-model-authority.md) follows the finite example into the compiler's exact checking responsibilities.

## Bringing the selected model across a language boundary

The same BoolAndMonoid/BoolOrMonoid example explains a useful proposed import
boundary. A retained Lean model can expose its unit through a projection, but
the receiver is part of the term: projecting from BoolAndMonoid yields True,
while projecting from BoolOrMonoid yields False. Keeping only `Monoid.unit`
loses which mathematical model was selected. An operation may project to a
lambda rather than a globally named function; that expression still carries
meaning. A discovery index can offer both models without binding either one.

Faithful retention keeps the selected export's universes, binders, dependencies
and model arguments even where Loom cannot yet interpret or execute them.
A selected interpretation then explains the target carriers, operations and
propositions. Executable realization is a further question, not a consequence
of retaining or proving the mathematics. These responsibilities may reuse
existing representations; they do not mandate three new IRs.

For one finite negative, a valid source law `True AND x = x` becomes false if
translation substitutes OR: at x=False the left side is True. Source proof
validity and parseable target syntax cannot detect that lost correspondence
by themselves. The [compiler continuation](../compiler/08-establishing-model-authority.md)
develops a bounded checking interface. The [Lean recovery companion](../../../research/recovery/lean-import-and-memory-contracts.md)
also develops sequence-index and quotient interfaces through explicit admitted
operations, rather than phantom names or universal canonical representatives.
These are informative future constructions, not additions to F01–F05.

## Sources and continuation

Retained authority: target `TARGET-ALG-001–006`, `TARGET-MG-001–007`; local algebra LA-01–LA-09; schema S-01–S-04; Sorts `SORT-MAP-001–003` and `SORT-KNOW-001–003`. Proposed examples develop recovery priorities P1/P2, ledger §§21.5, 22.1–22.2, 28.4–28.5, and the CORE9 reviews' distinction between evidence, models, and implementations.

Next: [Establishing model authority](../compiler/08-establishing-model-authority.md)
