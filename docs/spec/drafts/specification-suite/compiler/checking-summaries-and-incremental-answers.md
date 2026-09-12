# Checking summaries and incremental answers

This lesson pairs with [summaries, observations and reusable answers](../language/summaries-observations-and-reusable-answers.md).
It applies retained checking, transformation and reuse boundaries to proposed
summary interfaces. It adds no production pass, checker authority or W2 gate.
The [implementation baseline](../implementation-baseline.md) remains unchanged.

## 1. Separate the mathematical construction from permission to use it

The language lesson defines a summary for pure finite integer sequences.
Its mathematical claim has exact premises: the sequence domain, ordinary order,
empty/nonempty cases, concatenation, summary operation and result query.
A compiler use additionally needs the selected realization and its applicable
effects, usage, ownership, failure and resource contracts.

The relevant questions are distinct:

| Boundary | Question to establish |
|---|---|
| Formation | Do the subject, summary and query satisfy their declared interfaces? |
| Construction | Does this summary correspond to this exact source under the selected order? |
| Sufficiency | Does the requested result factor through the retained information? |
| Realization | Does the selected implementation preserve the required observable behavior? |
| Use | Are support, admission, lifetime and residual premises valid for this consumer? |

This is an explanatory decomposition, not a mandatory five-stage compiler
pipeline. A named existing check may establish several facts, but one fact
cannot silently substitute for a different missing guarantee.

## 2. Check both composition and result reconstruction

For a proposed list summary h with operation ⊗ and identity e, establish
h([])=e and h(x++y)=h(x)⊗h(y) over the declared domain. Then establish
F(x)=g(h(x)) for the result query F and reconstruction g.

The first equation does not imply the second. The original annotation in the
language lesson composes correctly, yet cannot answer unrestricted minimum.
The pair [0,2,1] and [0,−1,1] is a valid refutation of that proposed factorization.
An enriched minimum field repairs this example because its construction and
query equations have their own inductive justification.

A bounded experiment can test candidate operations and find counterexamples.
It must distinguish complete checking of its finite declared universe from a
general theorem. If its universe limits sequence length, only concatenations
that remain in that universe are covered unless a separately justified total
algebra is supplied. An empty test set or an attractive example is not a
sufficiency result.

A complete summary of one weak observation does not justify a stronger use.
The checked translation summary retains final value or common overflow, not
the position of the first failing step. The [observation account](preserving-evaluation.md)
explains projections and matching intermediate contracts. A consumer cannot
drop mandatory cleanup or event observations to make a proposed summary fit.

## 3. Bind an incremental answer to the new query

Consider an exact, single-answer query F over an immutable subject x. An admitted change d produces
the exact successor apply(x,d). A proposed maintenance procedure must establish
that its answer equals the applicable reference answer for that successor,
under the declared observation and context.

A useful mathematical model is

```text
F(apply(x,d)) = apply_answer(F(x), DF(x,d)).
```

Here DF is a proposed change-to-answer construction, not an adopted Loom type.
The source and answer change operations, domains and hypotheses must be defined
before this equation has meaning. Full recomputation is a valid reference
implementation; calling it a derivative does not demonstrate saved work.

Not every result contract designates one answer. For a contract admitting
several results, maintenance instead establishes the requested relation between
the new subject and its returned result. It includes every required completeness,
precision, canonicality and selection condition, not just one sound property:

| Requested result | What maintenance preserves |
|---|---|
| Exact minimum value | That mathematical minimum |
| Designated canonical minimizing witness | The specified witness-selection rule as well as optimality |
| Any minimizing witness | A feasible witness attaining the minimum, even if a reference solver selects a different tied optimum |
| Any sound lower bound | The required bound inequality and any other promised strength or conditions |
| Strongest established bound in an exact inventory | Soundness and the specified inventory-relative greatest-bound or selection condition |

For a fixed minimization problem, suppose 2 is an established lower bound and
a new proof establishes 3. Returning 2 can still satisfy an any-sound-bound
request with unchanged support. It cannot satisfy a strongest-inventory-bound
request when 3 is available in that inventory and the requested ordering ranks
3 above 2. Changing the feasible problem would require checking the bounds anew.
Agreement with one reference producer is a useful test for an exact query, not
automatically the entire contract for a relation with several valid answers.
The receiving contract selects the comparison; this distinction never permits
weakening an exact query into an approximate or merely sound one.
If the comparison is a partial order, incomparable maximal bounds need not
include a greatest bound. The request must distinguish those guarantees rather
than treating any maximal result as the strongest one.

Suppose a procedure reports that the answer payload is unchanged. The new
request can still differ in subject identity, accessed declarations, selected
evidence, policy epoch or lifetime. Equal payloads do not renew these guarantees.
A usable result records the new query binding and preserves or reconstructs
the support its consumer requires. It does not replay an old success receipt.

Here is a pure query over stipulated immutable snapshots; `read` selects the
named value in that snapshot, not an effectful external read:

```text
F(flag, A, B) = if flag then read A else read B
```

| Snapshot/change | Answer | Selected data dependency, in addition to flag |
|---|---:|---|
| flag=False, A=7, B=7 | 7 | B |
| Change only flag to True | 7 | A |
| Then change A to 8 | 8 | A |

The first edit permits an unchanged answer value but changes which later edits
matter. Retaining only the old flag/B support would miss the second edit.
The maintained account must cover A before reusing the first update's result.
A sound conservative account covering both A and B can also suffice; minimal
dependency sets are not required by this illustration.

“Answer unchanged,” “support unchanged,” and “both unchanged” are different
explanatory possibilities, not three new public result variants. A proposed
`Unchanged` answer still needs support valid for the new request. Tests of a
future maintenance procedure should carry the resulting cache/support through
sequences of edits: comparing isolated updates against freshly initialized
caches would miss this two-edit failure.

Conversely, stale support is not a proof that the old mathematical proposition
became false. Recompute or re-establish the exact required guarantee. Admission
failure and operational interruption retain their owning outcomes rather than
becoming a negative mathematical answer.

## 4. Check what additions and deletions can change

Dependency coverage includes successful reads, searched alternatives, negative
lookups and guard-controlled observations. Adding a previously absent match can
invalidate an old empty match list. Adding a second eligible model can invalidate
uniqueness without changing the originally selected model's laws.

For a fixed problem, another proof may leave a proof-insensitive proposition
unchanged but alter a canonical evidence selection. Enlarging a problem's feasible set
changes that optimization problem and may improve its optimum; that is not merely
learning more about the old fixed problem. A bound's monotonicity must state
which of these situations it covers.

Deletion from a mutually dependent support component cannot leave a
self-justifying cycle. The maintenance procedure needs a sound reference
recomputation or a separately justified incremental rule with complete support.
The [graph proposal](../../LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md)
retains exact revalidation as its initial reference and treats checked
environment stability as optional later sophistication.

## 5. Search privately; consume only a justified plan result

An exploratory workspace can organize alternative derivations and algorithm
plans. Joint premises behave like AND obligations; alternative ways to establish
one claim behave like OR choices. This is not unrestricted Boolean logic over
proof tokens: ordered premise occurrences, usage and witness-sensitive choices
can matter, and shared work cannot always be priced by adding edge estimates.

A plan may recognize a structure directly or reformulate the problem and
transport an answer back. Neither route has priority merely because it is called
recognition or optimization. Every transformation edge needs its actual domain,
relation and reconstruction contract.

For a minimization relaxation, a feasible relaxed answer is an upper bound on
the relaxed optimum. It is not, by that fact alone, a lower bound on the original
optimum. A lower-bound route needs the appropriate certified bound and relation.
Likewise, restricting a feasible set can lose optimal witnesses unless the
required coverage is established. Value, one witness, all witnesses and a
canonical witness are distinct result contracts.

MG retains reusable mathematics; SSG identifies the available environment;
PSG records the program's selected commitments. A private planning hypergraph
does not become a fourth authority tier. Its estimates can guide search, but
only admitted results can cross the owning publication or consumption boundary.
Search interruption cannot turn a partial plan into a completed justification.

Ask for a sufficient consequence without prescribing one-fact production.
A producer may jointly establish two useful facts more cheaply than two separate
calls; retained discoveries may become useful to later consumers. Compare whole
acquisition plans, including source rereads, shared preparation and already held
information. Charge shared work once. A missing premise can have several
sufficient acquisition routes; refining one field is not progress to completion
if another required field still blocks the argument. Exact cheapest-plan claims
remain relative to a justified closed candidate/cost model.

Composition follows the receiving relation. Simultaneously valid scalar lower
bounds on one problem combine by maximum. Bounds under finitely many covering
alternative cases combine by minimum across cases, with each case's conditions
retained; overlap is allowed, omitted cases are not. Independent statements that
each restriction preserves some optimum cannot simply be intersected. A sequence
of preservation proofs against the current restricted problem is one sufficient
method. The [worked cooperation account](../../../../research/loomlab/06_information_cooperation_and_exact_tsp.md)
derives these distinctions and shared-rank normalization, keeping them outside
the ordinary compiler's observation-preservation contract.

Stronger conditions permit reuse of the **same proposition**; they do not rename
its subject. For nonempty finite minimization domains F'⊆F with unchanged costs,
a pointwise property on F, a lower bound on OPT(F), and infeasibility of F have
their corresponding restriction consequences (infeasibility uses the empty-set
case). An incumbent needs membership in F'; its upper bound needs a surviving
witness or another proof. A theorem about some or all members of Argmin(F) does
not automatically become a theorem about Argmin(F'). The new branch can have a
higher optimum and different optimizers. Canonical answers and optimum-preserving
restrictions also need their own transport argument.

Stateful acquisition must compose compatible subjects as well as individually
valid facts. A lower bound derived at one potential vector and a sensitivity
increment derived at another cannot be added without an appropriate relationship.
An already established original-instance conditional theorem can remain true
after the producer changes state; a new derivation cannot silently substitute
that old state's intermediate facts. The research account gives exact controls
for both mistakes. This calls for exact claim/support relationships, not mutable
theorem truth, a universal truth database or another graph authority tier.

## 6. Follow the checked result to its consumer

Return to the language lesson's minimum-enriched sequence. Constructing its first
annotation uses the source or another admitted acquisition route; a schema change
alone supplies no minimum. After the annotations exist, change the middle element
of [0,2,1] to −1. Follow that one new result through the proposed interface:

1. Construct the changed leaf and combine the affected ancestor summaries.
2. Establish that the new root's annotation corresponds to [0,−1,1] under the
   selected ordinary order; the old root continues to denote [0,2,1].
3. Establish the requested exact minimum −1 from the enriched annotation's
   construction and query contracts. Sortedness is false, but this query does
   not require a sorted input.
4. Retain or reconstruct the subject, order, query and support relationships
   needed by this invocation and any subsequent reuse. Equal fields elsewhere
   do not substitute for that correspondence.
5. Let the intended minimum consumer use −1 under its remaining realization,
   failure, usage, lifetime and resource obligations.

The result is a usable answer with its required relationships, not simply a
cached number or a new mandatory certificate object. The sorted-and-nonempty
first-element interface remains a different contract; it cannot consume this
negative sortedness annotation as permission to return 0.

The [research experiment](../../../../research/recovery/consumer-relative-abstractions-and-plans.md#3-discover-a-compositional-representation-not-just-an-operator-name)
explores discovery and cost comparisons. This walkthrough is documentary, not
an executed update, a selected public interface or new compiler support.
