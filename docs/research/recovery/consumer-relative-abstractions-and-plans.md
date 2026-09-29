# Consumer-relative abstractions and checked plans

CORE10 proposed research contracts, 2026-09-10. This develops mechanisms shared
by the [existing companion](recovery-to-target-design.md), not a tenth capability
family, a third normative specification, or an adopted implementation plan.
The [graph draft](../../spec/drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md)
remains the MG/SSG/PSG proposal. No universal solver, summary registry, change type,
proof language or new permanent graph is selected here.

The September 29 [SRE and LoomLab report](sre-loomlab-research-and-delivery-plan.md)
extends the proposed contracts below and owns their research timing. This file
remains the shared semantic home; its equations are not installed compiler rules.

The research thesis is to discover, construct, maintain and refine mathematical
views that preserve the observations a consumer needs, then use those views to
make algorithms and justifications compositional. Recognition and reformulation
are complementary routes. Neither a compact description nor an attractive plan
is by itself evidence of correctness, admissibility or reduced total work.

## 1. State what makes an abstraction sufficient

Let X be the admitted concrete subjects, `σ:X→A` a proposed summary, C the
declared family of compatible surrounding contexts, and O the requested
observation. An exact summary has the consumer-relative obligation

```text
σ(x) = σ(y)  ⇒  O(c[x]) = O(c[y])  for every admitted c in C.
```

Fix source semantics, carrier/domain, context interface, observation and failure
equivalence before interpreting this statement. Admissibility and feasibility
must be included when the request observes them; do not discard a distinguishing
context just because one substitution fails its requirements. Partiality,
nondeterminism, effects and divergence need their own explicit observation model.

The boundary-degree/cost example fails this obligation: one surrounding component
distinguishes a single Hamiltonian cycle from two cycles. The canonical checked-
translation summary satisfies its stated final-value/common-overflow observation
but not first-failure position. The sequence annotation answers sortedness and,
with nonemptiness and applicable sortedness, first-element minimum; it cannot
retrieve arbitrary middle elements. These are different questions about different
interfaces, not one universally sufficient payload.

A witness-producing consumer additionally needs a source-bound reconstruction
contract. Equal optimum values do not establish all-optima enumeration or a
canonical witness. For a lower-bound consumer, an explicitly directed soundness
relationship may suffice instead of contextual equivalence. The summary's
contract and evidence binding identify its construction and applicability, not
merely payload bytes. Different constructions may yield the same canonical
mathematical summary without sharing source or evidence identity.
Evidence identity and the represented mathematical subject remain separate.

Ask what information is sufficient before asking whether it is minimal. A least,
finite, computable or efficiently constructible summary is not promised for every
consumer. Counterexamples can expose distinctions lost by a candidate abstraction;
the admitted checker still decides whether a refinement satisfies its contract.
[Abstract interpretation](https://www.di.ens.fr/~cousot/COUSOTpapers/POPL14.shtml)
and [counterexample-guided refinement](https://www.cs.cmu.edu/~emc/papers/Papers%20In%20Refereed%20Journals/Counterexample-guided%20abstraction%20refinement.pdf)
are relevant precedents, not imported Loom algorithms. In particular, checking a
concrete distinguishing pair and eliminating a spurious abstract execution are
related refinement tasks, not identical evidence.

### Relational answers and evidence of insufficient information

For a request allowing several results, let `A_c(x)` be the set of answers
admissible under its exact result relation for subject x and context c. Fix a
common context interface and all decoder inputs. A deterministic decoder that
receives only summary a and c requires, for every admitted common context c and
each nonempty summary fiber restricted to subjects to which c applies,

```text
intersection { A_c(x) : sigma(x) = a } is nonempty.
```

Different witnesses chosen by reference solvers do not establish a violation:
one of those witnesses might satisfy both requests. A checked finite family with
empty intersection does establish an obstruction for this representation and
decoder interface. Pairwise tests alone can miss it: `{a,b}`, `{b,c}`, `{a,c}`
have nonempty pairwise intersections and empty joint intersection. If an
individual answer set is already empty, report the unsatisfiable subject/request
rather than attributing every failure to information loss. Absence of a found
obstruction proves neither an effective decoder nor an efficient one.

For exact single-valued observations the sets are singletons, recovering the
distinguishing-pair argument. In a toy accumulator restricted to [-2,2], blocks
`[1,-1]` and `[-1,1]` have equal length and total. From zero both return zero;
from two the first fails at its first step and the second returns two. Length,
total and starting value therefore cannot determine the required outcome.
Changing only the decoder cannot repair this collision under that interface.

Distinguish an incorrect decoder/combiner, an insufficient summary, and a failed
numeric/storage realization. A candidate field separating recorded collisions
guides search; it still needs the full admitted observation/composition checks.
Extra retained source, external lookup or hidden evaluator state changes the
information interface and must be declared and charged.

For K subjects that are pairwise distinguishable by admitted exact-observation
contexts, a deterministic fixed-width summary with no extra retained information
needs at least `ceil(log2(K))` bits. Otherwise two subjects share an encoding and
their distinguishing context contradicts sufficiency. This is a scoped counting
bound, not a general runtime lower bound or a construction of a matching encoder.

## 2. Order observation interfaces by established projections

On a fixed execution domain, write `Oweak ≼ Ostrong` when an established projection
π satisfies `Oweak = π ∘ Ostrong`. Identity and composition make this a preorder.
Quotienting interfaces by mutual reducibility yields a partial order; distinct
encodings can otherwise be mutually projectable without being identical.

A sufficiently informative ordered trace may project to failure position plus
outcome, then to final value/status. A “value only” interface must specify what
it does on failure or be restricted explicitly to successful executions; dropping
undefined cases does not establish a total projection. Ownership, resource and
event observations can form incomparable branches. No compiler-mandated
observation disappears merely because a research consumer asks a weaker question.

Sufficiency for Ostrong can serve Oweak through that checked projection. It does
not flow upward. Equivalence of weak observations neither recovers erased failure
positions nor permits reordering resource-sensitive effects. Each proposed use
binds its observation contract to the actual transformation/consumer.

## 3. Discover a compositional representation, not just an operator name

For sequences with concatenation `++`, seek a summary h, admitted algebra
`(M,⊗,e)` and result reconstruction g such that

```text
h([]) = e
h(x ++ y) = h(x) ⊗ h(y)
F(x) = g(h(x)).
```

The combination law and factorization are separate obligations. Discovering an
associative operator without relating it to F does not solve the problem. The
sorted annotation and checked-translation summary are existing examples. Laws
over reachable well-formed summaries do not automatically hold for arbitrary
malformed tuples exposed by a proposed representation.

Bare Boolean sortedness cannot compose: `[1]` and `[2]` are individually sorted
in either order, but `[1]++[2]` is sorted and `[2]++[1]` is not. Adding endpoint
information and empty-case handling supplies the missing joining question.
Sometimes useful auxiliary information makes a result compositional even when
the result alone is not. Gorlatch's
[list-homomorphism work](https://www.infosun.fim.uni-passau.de/cl/papers/GorSCP.html)
provides a specific precedent for extracting such representations and separately
deriving parallel implementations.

A first proposed experiment can use a finite element alphabet, fixed sequence
length bound N, and queries such as length, exact sum, sortedness, maximum segment
sum or first predicate failure. Each query first fixes its empty/failure cases.
Search a small declared grammar of summary fields and combine operations, starting
with intentionally inadequate summaries. Independently check identity, every
admissible split/composition and result reconstruction over the complete declared
universe. Sequences of length at most N are **not** closed under arbitrary
concatenation: restrict pairs to `|x|+|y|≤N`, or separately define and justify a
total overflow-extended model. Do not call the bounded check a proof for all lists.

Reject a candidate with a concrete distinguishing example, enrich the available
fields, and check again. Report a found summary, a counterexample, or no result
within the search budget; search failure is not proof that no summary exists.
Acquisition, checking, stored annotations, reconstruction and execution all count
when evaluating an eventual benefit. Parallel reduction, caching, incremental
updates and fusion are possible consumers, not automatic speedup claims.

### Complete finite behavior as a reference and a discovery route

The complementary strategy starts with an adequate finite description and seeks
a smaller representation. For toy accumulator states `S={-2,-1,0,1,2}`, retain
length and a five-entry table `T_x : S -> Ok(S) | Fail(position)`. Positions are
one-based; an empty block returns its starting state. The reference directly
executes each element and returns the first attempted step outside S. For
admitted concatenations, composition is

```text
T_xy(s) = Fail(i)       when T_x(s) = Fail(i)
        = Fail(|x|+j)   when T_x(s) = Ok(u), T_y(u) = Fail(j)
        = Ok(v)         when T_x(s) = Ok(u), T_y(u) = Ok(v).
```

Left failure takes priority. This table is an explanatory adequate baseline,
not a discovered Loom algorithm. Its size depends on the state space; extending
it to every i64 starting value is impractical. Lengths and positions also have
representation costs. Choose finite element/length bounds and independently
justify all host arithmetic before executing this model.

Search for a constructor H, observer rho and combination such that
`rho(H(x),s)=T_x(s)` throughout the admitted universe, with valid composition.
Compressing one table and synthesizing a constructor for a family are different
results. Search may inspect reference tables, but the delivered candidate cannot
retrieve those tables or the source unless that support belongs to its declared
interface and cost account. Count reference acquisition when comparing search.
This strategy can complement missing-information refinement without requiring
a general automata minimizer or an unrestricted equivalence oracle.

### First failure can select several representations

For mathematical prefix sums including the empty prefix, write `(t,l,h)` for
final total, minimum and maximum prefix. Combining x then y gives
`(t_x+t_y, min(l_x,t_x+l_y), max(h_x,t_x+h_y))`. From an admitted starting value
v in [L,U], all steps succeed exactly when `L <= v+l` and `v+h <= U`; the final
value is then `v+t`. This represents success/final-value observation, not first
failure. Blocks `[-2,-2,0]` and `[-2,0,-2]` both have `(t,l,h)=(-4,-4,0)` and
length three, but from zero in [-2,2] fail at positions two and three.

One stronger representation retains each strictly new prefix maximum and
minimum with its first position, plus final total and length. The earliest
crossing of `U-v` must be a new maximum; the earliest crossing of `L-v` must be
a new minimum. Select the earlier of the two recorded crossings. In the example,
the minimum -4 occurs at positions two and three respectively. To compose record
sequences, shift y's values by x's total and positions by x's length, then retain
only values that become new extrema of the combined block. Justify arithmetic
and position bounds and the well-formed record invariant.

Records, full finite tables and retained block hierarchies are alternatives for
different observation/update workloads. Records can require one entry per input
element; a point edit can change many later records. A hierarchy may retain
source/support with its own construction, ownership and reconstruction costs.
Hand-implementing either is a baseline, not evidence of synthesized discovery.

Numeric realization is a separate obligation. Let M be the largest i64 value.
Starting from -1, `[M,1]` succeeds sequentially with results M-1 and M, while its
mathematical block total M+1 cannot be stored in i64. Overflow in the summary
constructor does not establish overflow in the source. An initial finite profile
can avoid BigInt with justified small ranges; a general realization may require
wider arithmetic, different state or explicit applicability conditions.

### Separate semantic adequacy from usefulness

The equations alone admit a full-input baseline: `h(x)=x`, combination is
concatenation, and g executes the original query. This is semantically adequate
but does not demonstrate discovery of a smaller or cheaper summary. Lossless
representations are not prohibited; their benefit needs a stated comparison.

A second mathematical control hides the input in two fields. Fix an integer
base b≥2 and an injective digit encoding of the finite alphabet into 0,…,b−1.
For a sequence of length n, let c be its ordinary base-b encoding, with
`n≥0`, `0≤c<b^n` and empty summary `(0,0)`. Define

```text
h(x) = (n_x, c_x)
(n_x,c_x) ⊗ (n_y,c_y) = (n_x+n_y, c_x b^(n_y)+c_y).
```

Length retains leading zeroes. Decoding exactly n digits recovers the sequence,
so g can decode and run the original query. The operation is compositional and
lossless over the admitted encodings, not evidence of compression merely because
it has two fields. For a full b-digit alphabet, worst-case integer payload grows
with n log₂(b); particular encodings such as all-zero digits can be much smaller,
while length itself still needs representation. Charge actual encoded sizes,
arithmetic and decoding rather than assuming fixed-width, unit-cost integers.
This is an explanatory control, not an executed CORE10 experiment.

Report two separate outcomes:

| Evaluation | Required account |
|---|---|
| Semantic adequacy | Composition and result reconstruction over the declared scope, under the requested result contract |
| Usefulness relative to baselines | A specified advantage in construction, retained representation, update or consumer work, with other measured costs and tradeoffs visible |

The full input can answer arbitrary element queries and minimum. The
sortedness/endpoints summary answers its narrower questions, but not unrestricted
minimum. The enriched minimum annotation answers that additional query without
retaining every element in the annotation itself. If an implementation also
retains the source tree, count that retention: a small annotation is not the
complete stored system. Count search, source reacquisition, initial construction
or upgrade, checking, actual integer encodings, retained dependencies,
reconstruction, update and consumption under the same workload and observation
contract. Report cold and subsequent-update work separately; an amortized claim
states its workload and horizon, rather than omitting initialization costs.

Changing the candidate schema cannot acquire newly required information. The
[language upgrade example](../../spec/drafts/specification-suite/language/summaries-observations-and-reusable-answers.md#3-refine-the-representation-when-a-consumer-exposes-a-lost-distinction)
requires source access or another admitted fact when old summary fields do not
determine the new one. A retained leaf-bearing tree can be annotated bottom-up,
possibly visiting the whole tree initially; later path-local updates have a
different cost. Keep discovery data separate from any held-out evaluation and
state whether validation exhausts the finite declared universe. None of this
selects an information-theoretic controller or demonstrates a compiler speedup.

## 4. Update answers from changes when a checked rule permits it

For an exact, single-answer semantic query `F:S→R`, define admissible source changes and their application
`⊕S`, plus result changes and `⊕R`. A proposed incremental rule DF may establish

```text
F(S ⊕S ΔS) = F(S) ⊕R DF(S,ΔS).
```

This is differentiation with respect to change, not numeric calculus. Bind the
exact base and new subjects, query version, admission/support context, change and
requested result relationship. The equation alone does not establish an efficient
update: replacing the result after full recomputation is a trivial possibility.
For partial/observational queries, include their outcome contract explicitly.

For a query permitting several answers, establish its requested relation Q(S,r)
for the successor subject and maintained result, including its precision,
completeness, canonicality and selection conditions. A tied optimal witness need
not equal one reference solver's witness under an any-optimum contract. A sound
old lower bound can remain admissible when a stronger one is newly proved for
the same problem, but need not satisfy an inventory-relative strongest-bound
request. The [compiler lesson](../../spec/drafts/specification-suite/compiler/checking-summaries-and-incremental-answers.md#3-bind-an-incremental-answer-to-the-new-query)
works these distinctions through. The receiving contract chooses equality or
the required relation; a maintenance strategy cannot relax that request.

A checked interface may return `Unchanged`, `Updated(new_result, justification)`
or `Recompute`. Unchanged means the requested answer is unchanged, not that an
old receipt, dependency trace or source identity can be attached to the new root.
It still needs a valid new-request binding and support account. Recompute is a
normal fallback; failure/interruption is not a negative answer to the query.

### The edit interface determines sufficient maintained state

Length and total summarize both `[0,0]` and `[1,-1]` as `(2,0)`. The identical
edit `Set(index=0,value=0)` produces totals zero and -1 respectively. An updater
receiving only that summary and edit has identical inputs but needs different
answers. Supplying the old value, retaining the elements or allowing a checked
source lookup changes the interface and its storage/acquisition/ownership cost.
Current-query sufficiency and composability alone do not establish update
sufficiency.

A small repeated-use experiment can synthesize maintained state m, initializer
I and append update U under a stated invariant:

```text
Inv([], I())
Inv(x,m) and admitted(x ++ [a])  =>  Inv(x ++ [a], U(m,a))
Inv(x,m)                       =>  requested_relation(x, observe(m)).
```

Include empty inputs, failure outcomes and bounds. Compare sequences of updates
with independent full recomputation. Start with append before replacement,
deletion or persistent branching. Broader update support needs a new sufficient
interface and rule, not just a more elaborate maintenance cost estimate.

The compiler lesson's `if flag then read A else read B` control changes the
selected dependency from B to A while both values are 7, then changes A to 8.
An unchanged first answer does not justify retaining support that omits A.
Include the controlling flag and all support needed by subsequent reuse; a
sound conservative superset is allowed. Test edit sequences with maintained
state, not only isolated one-step comparisons with freshly initialized caches.

The persistent sorted tree updates ancestors of a changed leaf. Exact lookup may
ignore an unrelated declaration, while unique implicit selection becomes ambiguous
when a new eligible competitor appears. Optimizer refresh must account for newly
enabled matches as well as invalidated old ones. These are candidates for shared
change-sensitive contracts, not a reason to conflate their acceptance rules.

[Incremental Lambda Calculus](https://arxiv.org/abs/1312.0658) studies transformations
that map input changes to output changes with a correctness account;
[change actions](https://link.springer.com/chapter/10.1007/978-3-030-17127-8_3)
give a broader algebraic model. Neither is adopted here. Select a concrete query
and compare maintained results with full recomputation under that query's exact
equality or admissibility contract before freezing a reusable update interface
or persistent cache format. For relational results, equality with one reference
output is not required unless the receiving contract specifies that choice;
the comparison needs an independently justified check of the requested relation.

## 5. Use derived justification hypergraphs for planning

Some conclusions need premises jointly; others admit alternative justifications.
Represent a proposed acquisition/checking step as a directed hyperedge carrying
ordered premise occurrences, produced claim, exact subject/substitution mapping,
method, availability and separately estimated acquisition cost. For example,
reassociation may need associativity, realization correspondence, actual-domain
permission and usage permission together; two different proofs may alternatively
supply the same associativity claim.

This is session-derived planning data. MG retains reusable mathematics and
construction/transport contracts; SSG pins available inventory; PSG records this
program's selected commitments. The planning structure is regenerated for a
question and grants no authority merely by containing an edge. Publication or
use still passes the owning admission/checking boundary.

Do not let a cycle certify itself: `A needs B; B needs A` establishes neither
without an admitted derivation discipline and its required support. Deleting the
only external justification must not leave a self-supporting “proved” component.
Alternative proofs match the same claim/context; a witness-extracting consumer may
still distinguish their data. Ordered effects, state and linear permissions mean
premises cannot generally be permuted, duplicated or contracted. Shared proof
acquisition and incompatible candidate plans also defeat naïve additive scoring.

Database [provenance semirings](https://www.cs.ucdavis.edu/~green/papers/pods07.pdf)
offer a precedent for tracking joint/alternative derivations. A semiring-style
projection is an option only where its laws are justified, not a universal model
of Loom proof use. The [ProvSQL Lean documentation](https://provsql.org/lean-docs/Provenance.html)
is an additional formalization lead, not a proof library executed or imported here.

## 6. Compose algorithm plans with typed result guarantees

A planning state identifies the exact problem, requested result/observations,
established properties and remaining obligations. Candidate edges may represent
direct structural fit, restriction, exact reformulation, quotient/reconstruction,
representation change, sound relaxation, bound production, an admitted runtime
property check or semantic-to-executable realization. They are not generic `MapsTo`
links. Each states what relationship it actually transports.

| Route | Sufficient output contract | What does not follow automatically |
|---|---|---|
| Direct recognized applicability | Algorithm hypotheses and realization established on the original problem | A stronger classification or lower total work |
| Exact reduction and answer recovery | Named value/witness/observation relationship back to the source | All original optima or a canonical witness |
| Certified minimization relaxation | Feasible-set/objective correspondence plus a justified bound on the relaxed optimum | A feasible relaxed solution is not itself a source lower bound |
| Restriction to fewer candidates | Correct answers inside the restriction | Original optimum without coverage evidence |
| Approximate route | Explicit approximation theorem and its transported objective | Ratio preservation through arbitrary offsets or changed domains |

For minimization, a feasible relaxed solution generally supplies an upper bound
on the relaxed optimum. Its cost alone is not a lower bound on the original
optimum. A certified relaxed optimum or sound lower bound can support that route
with the required relaxation relationship. Likewise, scalar value equality does
not establish the reconstruction guarantee needed by a witness consumer.

Pseudometric TSP can use an algorithm admitting pseudometrics directly, or an
explicit zero-distance quotient, metric algorithm and expansion. The companion
already distinguishes one recovered optimum from all original optimum tours.
Potential-difference symmetrization offers another proposed chain: a proved
potential relation may preserve closed-tour totals or a fixed-endpoint offset,
but the new algorithm still needs its metric/domain/numeric hypotheses. Additive
offsets do not generally preserve approximation ratios.

Composition discharges the next edge's premises and composes only established
relations, including failure, usage and selected observations where relevant.
Two analyses may jointly provide prerequisites, so plans can be hypergraphs as
well as paths. Their selection objective is separate from semantic validity.
Estimated costs can guide heuristic ranking. Exact best-plan selection can also
be meaningful over a stated candidate space and objective with a completeness
justification. For example, minimizing three known exact scores is exact within
that catalogue, not a global optimality claim over undiscovered plans. Exact
minimization of predicted scores likewise does not establish actual fastest
execution. Neither kind of selection supplies missing semantic premises.
An exact optimality argument may use structural reasoning or certified bounds;
it need not enumerate and score every candidate individually.
Use the target's existing feasibility/value/bound/optimality/approximation vocabulary;
do not invent a new truth status for a promising route.

Conditional discovery establishes a method under a named sufficient condition;
it is not an unconditional answer merely because the condition was synthesized.
A separately admitted guarded implementation can preserve the original domain
by testing the condition and falling back to the original. The guard's own
termination, failures, effects, ownership use and cost belong to the preservation
obligation. `false` is a sound but vacuous guard; report actual guard coverage and
selected branches before claiming a useful optimization.

For workload planning, discard a dominated alternative only when its replacement
preserves the future consumer capabilities, observation/reconstruction guarantees,
support lifetimes and ownership permissions. Lower present runtime and storage
alone do not dominate the only representation supporting a required edit or
witness. Retain a no-conversion alternative and account for both representations
being live during conversion.

## 7. Give semantic queries change-sensitivity contracts

Classify which environmental changes can affect each guarantee before selecting
persistent query caching. The following examples hold the exact mathematical
problem, query semantics, access view and relevant admission policy fixed:

| Existing result | Adding unrelated knowledge or candidates |
|---|---|
| Validation of a fixed explicit model | Can be irrelevant when all actual support remains fixed |
| An admitted proof of P exists | Another proof can add an alternative without invalidating the first |
| The unique implicit model is M | A newly eligible competitor can invalidate uniqueness |
| No eligible model exists | A new candidate can invalidate the negative result |
| L is a sound lower bound for the same problem | Another valid proof may strengthen the bound while L remains sound |
| Best candidate in a closed catalogue | Enlarging that catalogue can invalidate optimality |
| A concrete counterexample refutes this exact claim | Unrelated positive evidence cannot erase it; changed subjects require a new claim |

Changing the feasible problem is not merely adding a proof about a fixed problem:
old bounds may then cease to apply. Revoked admissions or changed trusted policies
also require their own support checks. Negative and uniqueness results need the
relevant candidate universe, not only the selected record's hash. This avoids both
“invalidate everything whenever the root changes” and “reuse whenever the chosen
record is unchanged.” Feed these contracts to caching and optional updates in §4;
do not create a second cache ontology alongside the graph draft's dependency model.

The library's **certifying producers** are the constructive counterpart: useful
work can establish normal-result postconditions, such as sorted output and its
input permutation, which later consumers use under exact subject/support bindings.
Those semantic byproducts are not necessarily proof objects or extra runtime scans.

## 8. Costs, presence and representation

As a lower-priority mathematical option, use extended nonnegative costs
`Finite(n)` for `n∈ℕ`, plus `∞`. Minimum has identity ∞; addition has identity 0,
adds finite values exactly and makes ∞ absorbing. This min-plus structure can fit
particular shortest-path or cost problems. It does not reinstate a historical
Tropical Engine or choose a representation for every numerical computation.

Keep five concepts distinct: a finite mathematical value, an infinite cost,
absence of an edge, unreachable state and unavailable observation. A present
infinite-cost edge and no edge can have the same scalar min-plus contribution
while differing for a feasibility or witness request. Represent presence or
reachability separately when the consumer needs that distinction. A machine
overflow is none of these semantic values by default.

Possible realizations include bounded integers with separate presence, wider
accumulators or arbitrary-precision integers, each with exact range/correspondence
obligations. Converting finite overflow to ∞ changes meaning unless an explicit
contract admits that abstraction for its consumer. The
[inherited numeric findings](../loomlab/inherited-numeric-domain-findings.md)
need their own bounded tests and input/error-policy choice; this proposal is not
their repair authorization. Zero-optimum ratio reporting remains a separate issue.

## What to investigate first

For the first LoomLab discovery, use the bounded summary/factorization experiment
in §3, implemented in Loom under the [delivery plan](sre-loomlab-research-and-delivery-plan.md).
The separate RC-521 SRE/library checked-dispatch baseline retains its roadmap
position. Compare enumeration, counterexample guidance and missing-information
refinement; add complete-behavior compression as an alternative once the finite
reference exists. A finite positive must exercise a candidate on a nonempty
admitted domain. Append maintenance is the first proposed repeated-use consumer
before a general planner. Stronger observations select positional records,
tables or reconstruction only when needed. Preserve matched acquisition/checking
costs and discovery/evaluation separation; no globally minimal abstraction or
new compiler prerequisite is promised.

The external precedents above were checked at the cited source/abstract/documentation
scope for this documentary pass. Their implementations and proof assistants were
not run. The new equations and counterexamples are explanatory deductions/proposed
contracts, not additional executed probes, Loom conformance or acceptance records.
