# Generics and staged requirements

The Loom Language and Semantic Model. Draft component; exact assembly membership is recorded in the manifests.

An ordinary scan finds a minimum of a nonempty sequence. If that sequence is sorted in the selected order, its first element is already a minimum. The available justification determines which method is applicable; it need not require all data to be known during compilation.

The sequence interfaces are proposed examples, adding no generic syntax, sorted-sequence wrappers, or F01–F05 support. Mathematical arguments use finite immutable sequences and an exact total order `O`, with pure, total comparisons, unless explicitly stated otherwise.

## What a generic definition fixes

A generic definition names parameter roles and the relationships its body assumes. Instantiation supplies exact semantic substitutions and selected models. Invocation supplies ordinary data. These moments need not coincide.

For example, a proposed minimum schema can fix an element ValueSpace and ordering model at instantiation while receiving a different sequence at each invocation. Fixing integer order does not fix the sequence's length, values, nonemptiness, or sortedness. A runtime fact about one invocation therefore does not automatically create a new semantic specialization.

**Parameter roles.** The retained target distinguishes ValueSpace parameters, theory Sorts, theory parameters, universes, constructor parameters, and evidence/model parameters. Similar names do not make these roles interchangeable.

**Different scopes.** The target’s rank-1 generic profile is broader than the selected finite-algebra presentation. F01–F05 admits theory Sort declarations and their restricted signatures. Generic ValueSpace substitution follows its separately owned handoff.

**Limit of the exclusion.** The finite envelope excludes theory parameters. That exclusion does not mean that every future generic parameter is forbidden.

<!-- rule:LANG-OP-005 -->
<a id="LANG-OP-005"></a>
## Permission belongs to a particular use

Selection is deterministic and capability-specific. Explicit selection must name an eligible model. Implicit selection succeeds only with exactly one eligible candidate; zero or multiple eligible candidates are errors. Local-only selection admits explicit and local/module-scoped cases. Imported MasterGraph resolution requires its separately enabled authority.

At every relying call, bind the selected model, interpreted operation and actual arguments. Discharge the exact domain obligation or propagate it under an explicitly admitted callable/generic precondition contract before the relying boundary. Supporting facts retain context, branch and relevant-state applicability. Enabled direct, indirect and dictionary-method calls preserve these obligations.

A proposition is not a runtime Boolean. Runtime decision needs a separately declared decider and correctness evidence. Inability to establish a static domain fact does not permit an implicit effectful check or status fallback. Static models do not themselves create runtime dictionaries; dynamic model dispatch requires its separately enabled capability.
<!-- /rule:LANG-OP-005 -->

**Explanation.** The [model lesson](08-theories-models-and-interpretations.md) distinguished conjunction from disjunction on the same carrier. Generic substitution preserves that choice. A body checked using conjunction does not become a disjunction body because another model has matching argument and result ValueSpaces. The same discipline applies to ordering: changing `O` changes the property needed by the consumer.

## A requirement that can be established at different times

Write `Sorted(xs,O)` for adjacent nondecreasing order under the exact selected `O`, and let `n` be the sequence length. The proposed specialized method has the precondition

```text
n > 0 and Sorted(xs,O)
```

and returns `xs[0]`. For any valid index `k`, transitivity along the adjacent comparisons gives `xs[0] ≤_O xs[k]`; at `k = 0`, reflexivity applies. Thus the returned element is a minimum. Nonemptiness is essential because the empty sequence has no first element, even though its sortedness condition holds vacuously.

Three arrangements can establish the needed relationship. Compilation may establish it statically for the exact immutable sequence `[1,2,3]` under ordinary integer order. An explicit admitted check may establish it only within its successful branch. Or a proposed reusable checked interface may retain it for later uses of the same subject under its validity contract. These arrangements need not share a runtime representation: a branch-local fact need not allocate a token, and a static fact need not become a runtime field.

The fact concerns both `xs` and `O`. For the unchanged sequence `[1,2,3]`, ordinary nondecreasing order holds; nondecreasing order under the reversed comparison fails. A fact about another sequence, an obsolete mutable state, or the wrong order supplies no authority here. A function that arbitrarily returns `True` supplies none either. The relation between the admitted checking computation and its success outcome is what establishes the proposition.

## Recognition, decision, and production

A useful checker need not decide every instance of a property. Consider a proposed sufficient recognizer for nonempty integer sequences: accept only when every element equals the first. Reflexivity of the selected order makes every accepted sequence sorted. Its contract is one-way:

```text
accepted(xs,O) implies Sorted(xs,O)
```

It accepts `[2,2,2]`. It declines `[1,2,3]`, although that sequence is sorted in ordinary integer order. Its decline establishes no unsortedness. For `[1,3,2]`, sortedness is separately refutable because the adjacent requirement `3 <= 2` fails; the recognizer's decline alone is still not that proof.

An exact decider has a stronger completed-answer contract: its positive and negative answers settle the selected property. A transforming producer, such as a sort, has a different subject relationship again. It can return a sorted `ys` related to input `xs` by an established permutation contract; it has not thereby proved the original `xs` sorted. Interruption or execution failure is separate from all of these completed logical conclusions. These distinctions do not prescribe a universal result enumeration.

If sortedness merely enables an optional specialization, a declining recognizer can leave an independently valid minimum scan available. If the receiving interface requires sortedness, that precondition remains unmet until another admitted route establishes it. A general fallback is justified by its own contract; calling it a fallback cannot grant missing permission.

## The same consumer through four routes

Static establishment justifies the first-element method for the exact input and order. Branch-local checking justifies it within success; a reusable interface carries applicability across a boundary while preserving identity and validity. A proposed generic dispatcher can fix `O` statically while leaving `xs` dynamic, retaining the check and conditional choice.

The dispatcher can use an exact sortedness check and return the first element when it succeeds; otherwise it can use the general scan, provided nonemptiness and every scan requirement are independently established. It can also try the sufficient recognizer, interpreting decline as no conclusion. An empty input needs a separately specified outcome or rejection rather than an invented first element.

This example establishes applicability, not a speedup. Under the simple model counting only pure total comparisons on a nonempty length-`n` input, a full adjacent-order check uses `n-1` comparisons; a minimum scan also uses `n-1`. Checking sortedness solely to return the first element demonstrates no comparison advantage. A property already supplied by a producer or reused across several operations may support a different cost comparison, which must include acquisition and reuse costs.

## Transporting the property to a new subject

Let `ys = xs[i:j]` be a contiguous slice with `0 <= i <= j <= n`. Every adjacent pair in `ys` corresponds to an adjacent pair in `xs`, so `Sorted(xs,O)` establishes `Sorted(ys,O)` through that exact slice relationship. The slice is nonempty exactly when `i < j`. The minimum method therefore applies to a valid nonempty slice, and need not repeat the source's complete sortedness check under this stipulated contract.

The old fact was not simply renamed. A transformation relates two subjects and transports a particular property under the same order. For an immutable borrowed-buffer view, execution additionally needs the view's exact source correspondence, valid bounds, and lifetime/state guarantees. The mathematical sortedness argument supplies none of those borrowing obligations or a promise of zero copying.

Concatenation provides the next step. Sorted components `[1,4]` and `[3,5]` produce an unsorted concatenation because of the boundary pair. When both components are nonempty, adding `last(a) ≤_O first(b)` to their individual sortedness facts is sufficient. All interior pairs are already justified, and the added inequality handles the only new pair. If either component is empty, the result inherits the other's sortedness; no fabricated endpoint is needed. The [library continuation](10-structural-algorithms-and-library-contracts.md) and [P6 research account](../../../research/recovery/recovery-to-target-design.md) develop this boundary-conditioned composition.

<!-- rule:LANG-OP-010 -->
<a id="LANG-OP-010"></a>
## What remains after proof erasure

Static propositions and evidence do not become runtime parameters, captures, layout components, ownership atoms, stack slots, ABI fields or LIR values merely because they justified compilation. Erasure follows valid discharge or admitted obligation transfer. Exact model, operation, domain and use applicability remain compiler authority at every relying boundary.

Meaning-changing static selections and semantic substitutions belong to specialization identity. A different valid witness does not itself rename the operation or specialization. Ordinary invocation arguments and transient branch facts are not specialization inputs merely because they establish a call's domain. A compile-time parameter or assumption changing selected meaning is different.
<!-- /rule:LANG-OP-010 -->

**Explanation.** Static proof and computational information have different jobs. A proof that an admitted check is sound can disappear from runtime data. A success/failure discriminator still needed to choose a branch remains computational information. If success is known statically, specialization may remove that choice; deleting the check's computation additionally requires accounting for its observations. A pure check may be eliminated when justified. A check required to record an observable event can leave that event even when its dispatch disappears.

The [compiler companion](../compiler/09-specialization-witnesses-and-erasure.md) follows exact assumption transfer and residual checks. The open [early-erasure allocation](../../../adr/002-selected-f05-erasure-allocation.md), [public-outcome interface](../../../adr/003-public-outcome-information.md), and [application-order decision](../../../adr/004-application-evaluation-order.md) retain their existing scopes. These examples choose no physical witness format and settle none of those decisions.

## Sources and continuation

Retained authority: target `TARGET-GEN-001–007`, `TARGET-ALG-003–004`; generic G-01–G-04; local algebra LA-08–LA-10; Sorts `SORT-PIPE-002–004`. Proposed sequence contracts develop recovery priority P4 and both supplied CORE9 reviews, with views and boundary composition continuing into P7/P6.

Next: [Specialization, scoped witnesses, and erasure](../compiler/09-specialization-witnesses-and-erasure.md)
