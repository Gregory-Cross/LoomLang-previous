# Checking summaries and incremental answers

This lesson pairs with [summaries, observations and reusable answers](../language/11-summaries-observations-and-reusable-answers.md).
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
the position of the first failing step. The [observation account](02-preserving-evaluation.md)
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
The [graph proposal](../../drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md)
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

Use the combination required by the receiving relation.

**Bounds on the same problem.** When several scalar lower bounds are valid at
the same time for one problem, combine them by taking the maximum.

**Bounds for alternative cases.** When finitely many alternative cases together
cover the problem, combine their lower bounds by taking the minimum across
cases. Retain each case’s conditions. Cases may overlap, but no case in the
declared cover may be omitted.

**Restrictions.** Knowing separately that each restriction preserves some
optimum does not show that their intersection preserves an optimum. One
sufficient method is to apply the restrictions in sequence and prove
preservation against the currently restricted problem at each step.

The [worked cooperation account](../../../research/loomlab/06_information_cooperation_and_exact_tsp.md)
derives these distinctions and shared-rank normalization. They remain outside
the ordinary compiler’s observation-preservation contract.

Stronger conditions can let us reuse the **same proposition**. They do not
change which subject that proposition is about.

**Restricting the candidates.** Let `F` and `F'` be nonempty finite sets of
feasible candidates, with `F'` contained in `F`, and keep their costs unchanged.
A property true of every member of `F` remains true of every member of `F'`. A
lower bound on the minimum cost over `F` remains a lower bound on the minimum
cost over `F'`. The related infeasibility argument uses the empty case: if `F`
has no feasible member, neither does `F'`.

**Keeping a candidate and its upper bound.** An incumbent, meaning an already
available feasible candidate, remains feasible only if it belongs to `F'`. Its
upper-bound claim needs a surviving witness or another proof.

**Claims about minimizers.** Write `Argmin(F)` for the candidates attaining the
minimum over `F`. A theorem about some or all of those candidates does not
automatically apply to `Argmin(F')`. The restricted problem can have a higher
minimum and different minimizing candidates. A designated canonical answer, and
a restriction claimed to preserve the optimum, each need their own argument
relating the old and new problems.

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

The [research experiment](../../../research/recovery/consumer-relative-abstractions-and-plans.md#3-discover-a-compositional-representation-not-just-an-operator-name)
explores discovery and cost comparisons. This walkthrough is documentary, not
an executed update, a selected public interface or new compiler support.

## 7. Retain alternative evidence without making truth mutable

The September 12 Draft10 continuation supplies RC-506: a small portfolio for one
exact claim can retain accepted supports with different availability and cost.
Suppose e1 uses premise a, while e2 uses b and c. Losing access to a does not
falsify the proposition; e2 may still support a fresh request if its claim,
interpretation, method and assumptions meet that consumer's policy. A policy
excluding c cannot be widened because e2 is convenient, and a proof about another
model is ineligible despite an equal printed conclusion.

**Choosing evidence.** Retained bytes, retrieval delay, checking work and
resilience to unavailable sources may favor different choices. Compare choices
against a declared objective, or retain selected nondominated alternatives:
choices for which no other alternative is at least as good on every compared
measure and better on one. Shared preparation means that per-proof costs cannot
simply be added.

**Recording changes.** Keep evidence and its support immutable. Record current
availability and the current request separately.

**Grounded support.** Ordinary finite directed graphs of derivations with no
cycles need a grounded justification. Saying `p because q` and `q because p`
supplies none. A separately checked cyclic proof system with a progress
condition would be a different method.

RC-503 offers a related but distinct operation: replacing evidence for the same
fixed claim. A candidate is independently rechecked, or an admitted transform
rule establishes it compositionally when the policy allows. This does not waive
the retained whole-obligation or fresh-reconstruction requirements. Optional
simplification keeps already accepted evidence usable until a replacement is
accepted; search failure loses the hoped-for improvement, not the original fact.
A dependency index remains an auxiliary query product, not replacement evidence.

Disposable cache state also differs from the sole unpublished copy of a newly
established result. Its retention/publication policy must account for loss of
future access. A checked conclusion may survive a cold proof body only under
the particular consumer's admission policy. No universal truth database, fourth
graph tier or mandatory proof reload follows from this example.

## 8. Know when a finite grouping is strong enough

RC-505 supplies a bounded exact alternative to empirical similarity: on a closed
finite deterministic machine, partition states by observations and refine until
every action sends class members into the same successor class. Independently
check the complete state/action table and its selected observations. Induction
over action words justifies future observation equality; grouping by today's
output alone does not. The [complete four-state example](../../../research/recovery/lean-import-and-memory-contracts.md#representation-relations)
rejects an initially plausible grouping and a changed-transition reuse.
Failure, enabled actions, termination and resource observations need explicit
modeling when required. An exploration timeout cannot supply a finite subject.
The quotient identifier is local to the exact machine, not an algorithm hash.

The same source-specific discipline applies to a resource certificate. For the
particular copy-left union account, `ΔM=|A|+|B\A|=|A∪B|` and `ΔU=|B|`, so
`ΔU≤ΔM`, including duplicate-free successful right-input prefixes. Starting
from zero, cumulative no-refund charging and immediate failure propagation
can then establish that
a larger U ceiling cannot reject first while the smaller M ceiling is satisfied.
Mutating and reusing a left set without charging its copy breaks that argument:
duplicate-only unions can add attempts but no memberships. This conditional
mathematical example is not a current source audit, a new budget policy, or a
waiver of injected-guard, matrix or reconstruction checks. A useful certificate
answers a selected question under an exact construction, not every question
about the mathematical set union.

Next: [Implementation baseline — a bounded source account](../implementation-baseline.md)
