# Summaries, observations and reusable answers

This lesson follows [structural algorithms](10-structural-algorithms-and-library-contracts.md).
It develops informative mathematical examples under the retained operation,
transformation and reuse contracts. The proposed summary interfaces are not new
source syntax, mandatory runtime tokens or additional Foundation support.
The paired compiler lesson is [checking summaries and incremental answers](../compiler/11-checking-summaries-and-incremental-answers.md).

The informative `EX-CONSUMER-SUMMARY` cluster in [examples.json](../examples.json)
records the distinctions below. Its cases remain NOT_RUN, not executed Loom tests.

## 1. Begin with the question a consumer asks

An immutable sequence can answer many questions: is it sorted, what is its
minimum, which element occurs at an index, and which event would a particular
program observe first? A smaller representation can answer some of these
questions without retaining everything. Its usefulness depends on which
questions it preserves.

Fix finite sequences of mathematical integers under their ordinary total order.
These examples contain no effects, failure or divergent element comparison.
For a nonempty sequence, retain its length, first value, last value and
sortedness. Represent the empty sequence by a distinct empty case, avoiding
undefined endpoint reads. Call this summary H.

If H says the sequence is sorted and nonempty, its first value is its minimum.
This is a sufficient argument for that consumer. If H says unsorted, that
argument is unavailable; the first value might still be a minimum.

There is a stronger information limit. Consider:

| Exact sequence | H: length, first, last, sorted | Minimum |
|---|---|---|
| [0,2,1] | (3,0,1,false) | 0 |
| [0,−1,1] | (3,0,1,false) | −1 |

No function of H alone can return the correct minimum for every nonempty
sequence: these equal summaries require different answers. This is an
information counterexample, not a claim that either sequence is invalid or
that computing its minimum is impossible. An independently valid scan can
answer the question; an opaque interface exposing only H cannot reconstruct
the discarded distinction without additional information.

## 2. Make the summary compositional

Let E denote the empty summary and N(n,f,l,s) a nonempty summary. Define the
following mathematical operation:

```text
E ⊗ a = a
a ⊗ E = a
N(n,f,l,s) ⊗ N(n',f',l',s')
  = N(n+n', f, l', s and s' and l≤f').
```

For adjacent sequences x and y, this computes H(x++y): internal sortedness
must hold on both sides, and their nonempty boundary pair must be ordered.
For example, [1,4] and [3,5] each have a true sortedness field, but 4≤3 is
false. Their concatenation is unsorted.

The empty case supplies an identity. On summaries reachable from these
sequences, composition is associative: either parenthesization computes
H(x++y++z). This establishes regrouping of the summary calculation, not
reordering of sequence elements. Extending the operation to arbitrary invented
tuples requires its own well-formedness and law argument.

**Combination.** Summarizing a concatenation gives the same result as combining
the two summaries. This is the list-homomorphism property.

**Answering the query.** The requested answer must also be recoverable from the
summary alone. This is what it means for the query to factor through the
summary. Sortedness can be recovered this way. Minimum for an arbitrary nonempty
sequence cannot: the preceding pair has equal summaries but different minima.

A familiar operator name is not enough to establish both the combination law and
the ability to recover the requested answer.

## 3. Refine the representation when a consumer exposes a lost distinction

To answer minimum as well, enrich each nonempty summary with m, its minimum.
Keep the empty case separate. At a nonempty join, combine the old fields as
above and use min(m,m') for the new field. For singleton [v], length is 1,
first = last = minimum = v, and sortedness is true.

Induction over concatenation establishes that the enriched summary returns
both sortedness and minimum for the stipulated domain. There is no need to
infer minimum from sortedness when the new minimum field has its own
construction contract.

Designing this richer representation does not upgrade an already stored H by
itself. The equal-H pair in §1 has different minima, so no procedure receiving
only that shared payload can recover the correct new field for both subjects.
The missing information must be acquired under the new construction contract:

| Available information for the exact subject | Route to the minimum annotation |
|---|---|
| Original sequence or a retained source-bearing tree | Inspect the necessary source information and construct the annotation |
| Independently established minimum under the same order | Combine that fact with the existing fields and their subject correspondence |
| Established nonempty, sorted H | Derive the minimum from its first value in this restricted case |
| Only an unsorted H payload | The minimum cannot generally be recovered from these fields alone |

A tree retaining all leaves offers a straightforward initial upgrade by visiting
the tree and annotating it bottom-up. That can require visiting the whole tree;
discarded elements instead need reacquisition or another admitted source of the
missing fact. Once the richer annotations exist, later point updates can maintain
them along the changed ancestor path (§5). Initial acquisition and subsequent
maintenance are different work; changing a schema does not make either free.
An independent minimum for the whole sequence enriches its root answer, not
automatically every child's annotation. Path-local maintenance needs the richer
summaries of unchanged siblings too; otherwise their acquisition is additional
work. Replacing the old unique minimum is a simple case where the old root's
minimum alone does not determine the new one.

This is a positive route from a failed abstraction to a useful one:

1. Fix the consumer and surrounding operations.
2. Exhibit subjects the candidate conflates but the consumer distinguishes.
3. Retain information that resolves that distinction.
4. Establish composition and result reconstruction for the refined summary.

One repaired counterexample is not proof that every distinction has been
covered. Here the inductive argument supplies that coverage. A finite search
over candidate summaries instead needs a declared input universe, grammar and
validation procedure. A maximum-length universe is not closed under arbitrary
concatenation; its tests must state which pairs are admissible.

“A fixed number of fields” also does not mean constant total cost. Integer
width, comparison, construction, retention and access all have costs under a
selected representation. No faster Loom implementation follows from this
mathematical example alone.

## 4. Preserve useful facts while constructing the result

A producer can establish useful facts as part of its normal work. A sort can
return an output that is sorted and is a permutation of the exact input.
The permutation statement includes multiplicities; it is stronger than equal
sets of distinct values. It does not claim that the input was already sorted.

Likewise, constructing the summary tree can establish its node invariants
while combining children. A consumer need not repeat an independent full scan
when the producer's admitted interface already supplies the required fact for
the exact result. The fact is scoped to that successful result and its
relationship to the input. Failure, another result or mutation cannot inherit
it merely because the same producer was called.

Whether a fact stays within one checked branch or crosses an opaque interface
determines what evidence must be retained. This does not prescribe a heap object
called a certificate. [Staged requirements](09-generics-and-staged-requirements.md)
and [usable interfaces](06-modules-and-interfaces.md) own those boundaries.

## 5. Reuse a construction after an immutable update

In a stipulated balanced immutable binary tree, store each sequence summary
at its corresponding node. Replacing one leaf creates a new leaf and new
ancestors; untouched subtrees can remain shared. Combining the new child
summaries establishes the summaries of the new ancestors.

The old root still describes the old sequence. The new root describes the
updated sequence even when its summary payload happens to be equal. In the
earlier [update example](10-structural-algorithms-and-library-contracts.md),
replacing index 512 of 0..1023 by 511 preserves sortedness, whereas replacing it
by −1 does not. Each new root receives its own established answer.

The reference tree has a logarithmic-length ancestor path. That structural
fact does not price copying integer payloads, allocation, balancing, evidence
checking or later queries in a concrete implementation. Reusing work is a
candidate optimization whose complete contract still matters.

The minimum-enriched tree has the same path-local maintenance pattern once its
annotations have been established. This says nothing about recovering a minimum
from a previously retained unsorted H alone; the initial acquisition still needs
one of the routes in §3.

## 6. Keep contextual sufficiency and witness reconstruction separate

Suppose a summary replaces a component inside a larger computation. It is
sufficient only for the declared family of compatible surroundings and the
requested observations. If one surrounding component can distinguish two equal
summaries, they are not interchangeable for that request.

Admissibility is part of this question when the consumer observes it. Do not
exclude a distinguishing substitution merely because its reconstructed result
violates the request. Failures, effects, divergence and resources need the
observation model of their own owning contracts; our pure integer example
does not erase those obligations from Loom.

Returning a number and returning a witness also ask different questions.
Preserving an optimum value does not necessarily preserve every optimal
witness or a designated canonical one. A summary that supports the latter
needs a source-bound reconstruction contract, not only an equal numeric field.
The [research account](../../../research/recovery/consumer-relative-abstractions-and-plans.md)
develops these alternatives and typed algorithm plans. The compiler lesson
explains when such proposed results could be consumed.

## 7. Pick the boundary certificate that answers the question

A guarded finite-control block can use the same compositional pattern. This does
not assume that every program has finitely many states.

**Table contents.** Declare a finite state set Q and a summary monoid M:
summaries with an associative combination and an identity. For each entering
state in Q, store the exiting state and the M summary. This is the table
`S: Q -> Q x M`.

**Composition.** To run block A before block B, first read A’s row for the
entering state. Use the exiting state from that row to choose B’s row. Combine
their M summaries in that order.

**Scope.** For a small grammar, the table can be compared with an explicit
expansion before being used at greater depth. A branch depending on an unbounded
accumulator lies outside this table unless a checked guard, a finite abstraction
or an exact fallback covers it.

Different boundary certificates preserve different observations. A Schur/Kron
certificate preserves selected quadratic response and needs loads, constants
and reconstruction when a full solution is requested. A stochastic lumping
certificate preserves class behavior and needs class mass, admitted observations
and policy scope; an approximate version names its horizon and marginal-error
contract. A finite combinatorial table preserves only the feasibility, cost,
witness, multiplicity and tie information it explicitly carries. Fewer states
can still mean dense fill-in or a larger certificate.

For a finite class set and finite horizon, the stochastic marginal contract can
be translated into a consumer-facing reward bound. If the true pushed-forward
class distribution and quotient distribution at time `t` are within `delta_t`
in total variation, the same class-observable reward
`r_t:C->[m_t,M_t]` differs in expectation by at most
`(M_t-m_t) delta_t`. Add these spans across an additive horizon. A separate
uniform pointwise reward approximation `eta_t` contributes a separate
`sum eta_t`; it is not transition error. The initial pushforward, relevant
action kernels and selected policy must share the class observation. This does
not cover hidden-state policies or path-dependent rewards without a stronger
checked correspondence.

Likewise, a finite nonempty and completely covered feasible candidate domain can
turn approximate costs into an exact discrete answer. Under a uniform bound
`|F(b)-F_hat(b)|<=epsilon`, a surrogate minimizer `b_hat` is the exact unique
minimizer when every competitor has
`F_hat(b)-F_hat(b_hat)>2 epsilon`. Complete certified intervals give the same
conclusion when `u_b_hat<l_b` for every competitor. A singleton domain is unique
trivially. The margin is strict: at `epsilon=1`, surrogate costs `(0,2)` and
true costs `(1,1)` meet the uniform error bound with margin exactly `2 epsilon`,
but the true result is tied. Interval overlap likewise proves neither equality
nor a tie; all-optima consumers need separate equality evidence and complete
coverage.

When a consumer rejects a summary, retain the useful evidence and identify the
missing distinction: numeric separation, structural coverage, a witness, or a
domain/authority premise. Numerical refinement cannot restore an omitted
boundary state. An undetermined check does not become false, and interruption
does not erase a valid resumable observation. The
[Draft13 companion](../../../research/recovery/structural-dispatch-boundaries-and-refinable-reals.md)
develops these refinement routes without adding a mandatory controller or
compiler service.

## 8. Ask a Real for an observation, not an arbitrary number of digits

Continued-fraction `Real` remains an explicit deferred language target under
`TARGET-CORE-005`. The proposed refinement interface gives one exact denotation
several consumer-shaped observations: an enclosure within a requested absolute
error, a sign, a comparison, or a separately justified equality. Productive
approximation does not make every equality, floor or exact-digit question
decidable. An unresolved comparison is not equality; an exhausted allowance is
not mathematical undefinedness.

For example, interval-enriched Gosper arithmetic can keep refining the value
of `sqrt(2)*sqrt(2)` even when ordinary digit commitment stalls. Different
sound policies may establish the requested accuracy using different intervals.
A shared producer can avoid repeated work, but cold recomputation may exhaust
a budget that a warm cache meets. The subject remains unchanged; bounded-run
outcomes need their own resource contract. These are proposed interface details,
not current compiler support or a floating-point replacement for the target.

Next: [Checking summaries and incremental answers](../compiler/11-checking-summaries-and-incremental-answers.md)
