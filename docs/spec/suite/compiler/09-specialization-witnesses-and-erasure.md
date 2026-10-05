# Specialization, scoped witnesses, and erasure

The Loom Compiler and Execution Contract. Draft component; exact assembly membership is recorded in the manifests.

Specialization turns a generic meaning into a selected concrete meaning while preserving the obligations that justify its uses. The [language sequence story](../language/09-generics-and-staged-requirements.md) fixed an ordering model but left input data dynamic. This chapter follows what the compiler knows before invocation, what an explicit check can establish during invocation, and what disappears when static proof representation is erased.

The sequence interfaces remain proposed mathematical miniatures, not admitted sortedness wrappers or current implementation claims. The inherited rules retain the finite/static scope of their governing contracts. Record sketches below describe responsibilities, not required runtime objects, new identity grammars, or additional mandatory passes.

## Bind meaning before relying on it

<!-- rule:COMP-OP-006 -->
<a id="COMP-OP-006"></a>
## Bind the model and the actual call

Filter candidates for requested semantic/executable capability before applying deterministic selection. Explicit selection validates exact eligibility; implicit selection requires exactly one eligible candidate. Missing imported authority does not permit a guess. Certification without required realization cannot pass executable selection.

At a relying call, establish the exact model/operation/actual-argument domain proposition or propagate it under an admitted callable/generic precondition contract. Preserve context, branch and relevant-state applicability across enabled direct, indirect and dictionary calls.

Theory/model/operation selection, semantic substitutions and meaning-changing assumptions identify specialization. Ordinary call arguments are not specialization inputs merely because they participate in domain checking. Witness/checker/run identities and transient domain facts ordinarily belong to evidence/authorization. Missing assumptions or stale facts remain errors.
<!-- /rule:COMP-OP-006 -->

**Explanation.** An executable generic instantiation first resolves its ordered semantic substitutions and exact model/operation selections. Its eligibility includes realization and the applicable operational authorities. At an ordinary call, the data can remain dynamic while the actual-domain question binds those arguments to the selected operation in its live context.

For the Boolean partial operation, the meaningful sketch is `this M.p; this actual argument; this branch and state; this domain obligation`. It is not a globally reusable label saying “p passed.” With graph `{False -> True}` and exact domain `{False}`, a call on `False` and a call on `True` ask different questions even when they share specialized code. Conversely, replacing `M.p` by a same-named operation changes the subject even if the argument stays fixed.

The retained generic contract separates semantic specialization from use authorization. Exact substitutions, selected operations, and explicitly named meaning-changing assumptions belong to specialization. Alternative proof bytes, checker runs, ordinary invocation arguments, and transient branch facts ordinarily belong to authorization. This permits shared code without allowing that code to bake in an unstated assumption. Replacing one accepted justification with another need not rename the program's meaning.

## Transfer an assumption instead of losing it

A generic or callable body can be checked under a declared precondition. In the earlier schematic example, `g(x) = M.p(x)` relies on `x = False`. Checking the body under that assumption does not establish it for every caller. Checked instantiation relates the formal binder and exact selected operation to each actual call. The caller establishes the instantiated condition or carries it through another specifically admitted precondition contract before a relying boundary.

Thus `g(False)` can supply the needed fact. A known `True` argument refutes it. An unknown argument without admitted transfer leaves it unestablished. These conclusions remain distinct even if all three calls reach the same source spelling. Strict partial-term substitution also retains the selected logic's denotation obligations, including for unused images; specialization is not permission to discard an inconvenient binder condition.

The same pattern explains the proposed minimum method. The body may rely on `Nonempty(xs)` and `Sorted(xs,O)` because its interface declares those assumptions. Each consumer must establish them for the actual sequence and exact order. An interface for an arbitrary nonempty sequence instead needs its own valid scan or explicit checking behavior.

## Establish a runtime fact for the scope that needs it

A proposed admitted check can establish `Sorted(xs,O)` in its success branch. The compiler preserves the relation between that branch and the checked subject. No separate allocated witness is required merely to explain the local authority. The fact remains valid only while the relevant input state, selected ordering, and dependencies remain the ones checked.

A reusable checked interface has a further task: retain enough subject and validity information for a later consumer. An immutable wrapper, region-bound handle, or another admitted interface may eventually serve that purpose; this chapter selects none. A fact for an old mutable sequence cannot survive an unaccounted-for mutation. Even immutable `[1,2,3]` fails the sortedness requirement if the requested order changes from ordinary to reversed order.

Success derives its force from the checker contract. An arbitrary `True` value is not evidence. A sufficient all-equal recognizer can establish sortedness on `[2,2,2]` and decline sorted `[1,2,3]`. Its decline has no negative logical force. A separately checked adjacent inversion in `[1,3,2]` refutes ordinary sortedness. A complete decider, an incomplete recognizer, and a producer returning a newly sorted sequence therefore expose different guarantees. Interruption or failure supplies none of their completed answers by default.

## Keep the runtime work that remains necessary

Consider a generic dispatcher with a statically selected `O`, dynamic nonempty `xs`, an explicit property check, and a general minimum scan. If checking establishes sortedness, the first-element method is applicable. Otherwise the scan is usable only because its own contract handles arbitrary nonempty input. A required sortedness interface has no such escape merely because checking declined.

With only `O` fixed, the check still has work to do at runtime. Removing part of the dispatcher needs a more specific justification.

**Known check outcome.** If an admitted static argument establishes that this exact check succeeds, the dispatch choice can disappear.

**Exact decider.** When an exact decider completes with a decision, a true property determines its positive answer. To establish that the runtime check actually reaches that answer, also establish the applicable termination and operational-success conditions.

**Sufficient recognizer.** A true property need not make this recognizer accept. The all-equal recognizer still declines the sorted sequence `[1,2,3]`. Replacing the whole dispatcher with an applicable specialized method therefore needs a separate correspondence argument; it cannot be justified by saying that the old recognizer accepted.

**Branch removal.** Removing an impossible negative-decision branch must leave the check’s other contracted outcomes intact. This alone does not justify skipping the check and proceeding directly.

**Check removal.** Under this example’s pure, total checking contract, with no required observations, eliminating the check can be justified. The example adds no further failure mode. A different admitted checking interface may need separate treatment of interruption or execution failure.

**Required event.** If the check must record `Checked`, knowing its Boolean result does not remove that event. In this example, a transformed program may emit the corresponding `Checked` event and enter the independently established branch only if it preserves the exact event/state relationship and every remaining failure, effect, resource and usage obligation.

Knowing that the property is true establishes neither the sufficient recognizer’s acceptance nor the correspondence required for that event-preserving replacement.

This example stipulates the check-before-consumer sequence. It does not choose the broader ordering of effectful callee construction and sibling arguments. Nor does it infer a performance benefit: a full adjacent-order check and a minimum scan each use `n-1` comparisons under the language chapter's simple comparison model. The dispatch illustrates usable conditional authority, not measured acceleration.

## Transport and lifetime are separate obligations

For a checked sorted `xs`, a slice `xs[i:j]` with `0 <= i <= j <= n` inherits sortedness under the same `O` by its exact index correspondence. A consumer requiring nonemptiness additionally needs `i < j`. The compiler account retains source identity, index relation, selected order, and the premises for the transported fact; it does not attach the original assertion unchanged to an unrelated object.

For a borrowed view, the realization separately establishes that reads observe the corresponding source elements for the required lifetime. A valid mathematical slice cannot repair a dangling view. For concatenation, sortedness of two nonempty components plus `last(a) ≤_O first(b)` justifies the combined sequence; empty cases avoid endpoint observations. These are examples of small, specific property-transfer contracts. They do not require a universal witness calculus or establish a collection's representation costs.

## Maintain checked relationships during construction

The [summary lesson](../language/11-summaries-observations-and-reusable-answers.md)
owns the annotation and its construction argument; the
[library consumer example, §3](../language/10-structural-algorithms-and-library-contracts.md)
contrasts updates that preserve and break permission for the first-element
minimum method. Specialization does not turn their dynamic roots into constants.
Each relying use still needs the exact root, order and applicable realization
and validity contract. A negative sortedness annotation cannot authorize that
method, although another interface may establish minimum by its own route.

What survives staging is the justified relationship needed by the consumer,
not a blanket success bit from an old root. A retained summary can omit detail
needed for an arbitrary slice; equal summaries do not authorize substituting
different source subjects. The [incremental checking lesson](11-checking-summaries-and-incremental-answers.md)
follows construction correspondence and renewed support to the actual result.

More generally, an admitted producer can establish scoped semantic postconditions
on normal return: a sort supplies both order and input/output permutation, not
just a result tagged as sorted. Bind the exact input, result, order, realization,
success and applicable state/lifetime support. These semantic byproducts may
serve later consumers without a second property scan when the contract justifies
it. They neither mandate runtime proof objects nor survive unsupported mutation,
failure or interruption. This uses the existing successful-result distinction;
it does not adopt a new effect or witness calculus.

This is proposed property maintenance, not a new pass, mandatory witness object,
or admitted runtime collection profile.

## Erase proof representation after establishing authority

<!-- rule:COMP-OP-007 -->
<a id="COMP-OP-007"></a>
## Retain the reason for an erased proof

Resolve enabled concrete substitutions, static model/operation selection, specialization identity and deterministic authorization before the relying representation boundary. Unresolved executable parameters reject before representation planning. Discharge or validly propagate obligations before any consumer relies on them; display strings cannot recover missing authority.

Replace static evidence by selected concrete operations or unobservable compiler metadata. Reject residual runtime static-evidence values before callable materialization. Retain exact use-bound domain discharge or admitted transfer, including scope.

Semantic signature derivation validates definition-reachable executable topology by role, including helper references and callable associations. Missing/contradictory signatures, foreign semantic IDs, unresolved helpers and sentinel defaults fail closed. Contracted environment-bearing positions use their semantic environment schema, not fabricated scalar/Unit signatures. No raw typed constructor may assume the required validation.
<!-- /rule:COMP-OP-007 -->

**Explanation.** Early concreteness does not require all runtime data to be constants. It requires the executable semantic parameters and selections due at that boundary to be resolved. Unknown layout is not repaired by silently boxing, discarding a parameter, or inventing a dictionary. Static model use does not activate the separately enabled Dynamic Model Capability.

The evidence-free boundary verifies both absence of residual static proof values and the retained coverage of selected-use authority. Passing only the first check is insufficient. A computational tag, resource-state value, or distinct continuation needed by an outcome contract is not erased just because a theorem justified its meaning. The compiler must leave an admitted way for the running consumer to make the required distinction.

The [early-erasure ADR](../../../adr/002-selected-f05-erasure-allocation.md) leaves exact producer/independent-validator allocation open for the selected F05 handoff. It does not defer G-01/G-04 obligations past their relying boundaries. The [public-outcome ADR](../../../adr/003-public-outcome-information.md) concerns what an opaque continuation can know or do, and the [application-order ADR](../../../adr/004-application-evaluation-order.md) concerns broader source scheduling. No runtime witness example resolves those choices or changes frozen predecessor contracts.

## Continue to executable consumption

### A recovered failure mode already has a target home

Draft9 RC-499/500 reinforces this chapter's distinction, not another
specialization architecture. A schematic empty sequence begins with a scoped
unknown element parameter; `Cons(1,Nil)` constrains it. That unknown is neither
an empty semantic carrier nor permission to choose a Bottom layout. A source
use still underconstrained at its relying executable boundary rejects under
the selected generic contract.

Two instantiations with the same result type can select different operations.
The target's `TARGET-GEN-003–004` therefore binds complete ordered substitutions,
the exact selected model/operation and relevant meaning-changing behavior,
not only an expected result or an arena node. Its recursive group protocol
reserves identities privately, completes and validates all members, then publishes
atomically. Same-key recursion uses the reservation; unsupported different-key
recursion cannot observe or publish a half-typed helper. G-03 retains the need
for its owning recursive implementation contract; this convergence is not a
claim that current source generics already work.

A different proof of the same fixed law can change authorization without changing
semantic specialization. A changed operation cannot. A decision object's tag or
a selected model method can remain computationally relevant after a proof field
erases; visibility or the word “evidence” does not decide runtime relevance.
The [Lean/MM companion](../../../research/recovery/lean-import-and-memory-contracts.md#convergence)
connects these target answers with bounded recursion-family and importer leads.

After specialization and erasure, callable, effect, usage, target, representation, and backend consumers still require their own authority. The [checked-transformation continuation](10-checked-transformation-and-consumption.md) follows how a candidate's established relationship reaches the actual downstream consumer. The [research companion](../../../research/recovery/recovery-to-target-design.md) develops reusable witnesses and staged dispatchers as bounded proposals.

Retained sources are generic G-01–G-04, local algebra LA-08–LA-10, target `TARGET-GEN-003–007`, `TARGET-PIPE-004–006`, and Sorts `SORT-PIPE-002–004`. Sequence recognition, property transport, and observation-preserving check elimination develop the supplied CORE9 reviews; they are not reports of compiler execution.

Next: [Structural algorithms and library contracts](../language/10-structural-algorithms-and-library-contracts.md)
