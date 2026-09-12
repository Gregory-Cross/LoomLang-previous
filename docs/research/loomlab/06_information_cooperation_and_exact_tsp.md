# Information, cooperation and exact symmetric TSP

CORE11 working research account. These are mathematical constructions, proposed
interfaces and experiment designs—not implemented Loom capabilities, admitted
proof methods, performance results or additions to W2. The
[integration plan](../../roadmaps/LOOM_CORE11_DOCUMENTATION_INTEGRATION_PLAN.md)
owns source recovery and sequencing; [LoomLab metrics](03_metrics_and_experiments.md)
and [action evidence](05_edge_knowledge_and_action_metrics.md) own measurement.

## 1. Start with a useful handoff

Suppose search A finds a tour of cost 5. Search B can use that tour as an incumbent
after checking its cities, edges and original cost. Suppose a separate computation
proves that every tour containing two particular edges costs at least 6. B can
then exclude their joint occurrence from an optimum. Neither contribution alone
does this: a tour supplies an upper bound; the theorem supplies a conditional
lower bound. Cooperation happens when B actually uses their conjunction.

The ordinary client asks for a solution, not a proof-logging research platform.
Library authors and admitted producers establish reusable contracts; callers
meet the applicability conditions of their chosen operations. The
[library lesson](../../spec/drafts/specification-suite/language/structural-algorithms-and-library-contracts.md)
shows the same pattern with sorting and slicing. Research may explore much richer
questions without imposing them on ordinary compilation.

We use exact symmetric TSP as an application, including **nonmetric** instances.
Fix a complete undirected graph on n≥3 distinct cities, finite nonnegative exact
edge costs c, and zero diagonal. A feasible tour visits every city once and
returns to its start. Reversal and rotation denote the same undirected tour here;
another witness-selection convention must be stated when required. Its cost is
C(T)=Σ_{e∈T}c_e. There are finitely many tours and an attained optimum OPT.
Triangle inequality, positive off-diagonal distance and Euclidean realizability
are additional properties, never inherited from the word “symmetric.” Signed
adjusted costs below are permitted in their explicitly different interfaces.

## 2. Classify contributions by what the receiver may do

For each handoff, identify the original problem and objective, producer checkpoint,
payload and guarantee, receiving operation, conversion, support lifetime and cost.
This checklist is not a universal record schema.

| Contribution | Useful receiving action | Required distinction |
|---|---|---|
| Feasible candidate | Seed an incumbent after validation | A score without a feasible witness is not an upper bound |
| Heuristic ordering | Try promising alternatives first | Completeness needs retained alternatives and an appropriate progress policy |
| Lower bound | Compare against an incumbent or another bound | Its direction, domain and condition must match the question |
| Restriction | Remove a region from search | Preserving some optimum, all optima and all feasible solutions differ |
| Decomposition | Solve parts and reconstruct | Bound coverage and primal reconstruction are separate obligations |
| Checked repair | Replace members of a class | The class-wide guarantee, not a sampled success, permits reduction |
| Learned recipe | Propose a new certificate-producing computation | Prediction of usefulness is not validation of its output |

One useful progression is observe → order → seed → propose a restriction →
validate its guarantee → prune. It illustrates increasing consequence, not a
mandatory privilege enum. A noisy geometric score may order exact search even
when it cannot certify an exclusion. An invalid bound must not enter a trusted
pruning interface merely because the same bytes were acceptable as a heuristic.

The **controller** chooses which computation to request. The **algorithm** uses
the resulting tour, bound or other contribution. Better controller prediction is
not evidence that a transferred object helped the receiving algorithm; useful
transfer need not change the controller's next choice.

## 3. One small metric exposes several composition boundaries

Take cities 0,1,2,3, all edge costs 1 except c_13=c_23=2. This is a metric: every
direct cost is at most 2 and every two-edge path between distinct cities costs
at least 2. Its complete undirected tour inventory is:

| Tour | Cost | Contains 01? | Contains 02? |
|---|---:|---|---|
| 0–1–2–3–0 | 5 | Yes | No |
| 0–2–1–3–0 | 5 | No | Yes |
| 0–1–3–2–0 | 6 | Yes | Yes |

Removing 01 preserves one optimum; removing 02 independently preserves another.
Removing both leaves city 0 with only one possible neighbor and destroys every
tour. Two statements “this restriction preserves some optimum of the original”
therefore do not justify their intersection.

But the joint condition 01∈T and 02∈T implies C(T)≥6. Either cost-5 tour is a
feasible incumbent U=5. Thus no optimum contains both edges, and all optima
satisfy x_01+x_02≤1. This is an **all-optima-preserving restriction**, not an
inequality valid for every feasible tour: the cost-6 tour violates it.
If a conditional lower bound merely equals U, it need not exclude tied optima.
A search for a strictly better tour can use equality under its separately named
cutoff contract while retaining the incumbent; an all-optima enumeration cannot.

For simultaneous valid lower bounds on the **same** original question, take max.
For feasible incumbents, take min and retain a witnessing tour. For several bounds
under one condition P, max again strengthens that conditional bound. Do not add
unrelated bounds: addition needs an objective decomposition or another proof.

Across alternative cases, the connective changes. If finitely many cases P_k
cover every feasible tour and P_k(T) implies C(T)≥b_k, then
OPT≥min_k b_k. Overlap is harmless; missing coverage is not. An established
infeasible case may be removed or assigned +∞. A merely unresolved case may not.
If every case is infeasible, conclude infeasibility rather than an attained finite
optimum. In the table, the joint-edge case has minimum 6 and its complementary
case minimum 5: the global minimum is 5, not max(6,5).

Individually established statements “no optimum lies in E_i” may be united:
no optimum lies in their union. Branch-conditional exclusions keep their branch
conditions. They cannot be promoted to global exclusions by removing the guard.

### Positive ways to combine weaker restrictions

One simple route is sequential justification. Starting from F_0, check each
F_{i+1}⊆F_i against the **current** retained problem and establish equal minima.
The equalities compose. In the example, after removing 01 the sole remaining
optimal tour uses 02; a second removal cannot pass this obligation.

Another sufficient route uses shared normalization. Let F be finite and nonempty
and R⊆F the desired retained region. For every x∈F\R, provide an available repair
x→y in F with C(y)≤C(x) and ρ(y)<ρ(x) in one shared well-founded order. Repeated
repairs terminate in R; starting at an optimum yields an optimum in R. Individual
repairs may undo another local condition, but cannot cycle under this common rank.
Confluence is unnecessary for retaining some optimum. A designated canonical
witness needs its separate selection guarantee.

A finite positive model has states a,b,r, equal cost 5, and repairs a→b→r,
with ranks 2,1,0. Let the local conditions retain {b,r} and {a,r} respectively.
The second repair fixes its condition without requiring all earlier conditions
to have been stable after every intermediate step. By contrast, independently
choosing repairs a→b and b→a preserves cost but never reaches their intersection
{r}; local nonworsening alone gives no termination or joint-coverage argument.

This route is informed by the proof-logging treatment of interacting symmetry and
dominance restrictions in [Bogaerts et al., §§1.1–3](https://arxiv.org/html/2203.12275).
The finite sufficient argument above is not a claim to implement that proof system.
In particular, compiler optimization cannot replace preservation of its required
observations by the much weaker promise “some optimum survives.”

## 4. Keep the consequence portable, without forgetting its proof

A producer may use a root, city potentials, an MST and edge-sensitivity data.
A receiving search may need only the established consequence

```text
For the original instance c: e∈T implies C(T)≥B_e.
```

The consumer need not reproduce the producer's algorithm. Its relying use still
needs the admitted relationship to the exact problem, condition and bound. The
derivation may become cold or be erased under an applicable evidence policy;
its semantic obligation does not disappear. A changed producer state need not
invalidate an already established theorem about unchanged c. Conversely, retained
bytes do not keep an old “currently best root” or edge-sensitivity assertion fresh.

The useful architecture is: ask for a sufficient consequence at the consumer;
allow producers to return it alongside other useful results; retain unsolicited
discoveries when worthwhile; justify each eventual use. “Sufficient” does not
mean one rigid smallest fact or a prohibition on bundled computation.

Suppose two separately acquired facts cost 6 units each, while a joint producer
costs 8 for both. A controller should compare acquisition plans with bundles,
retained state and shared preparation, charging shared work once. It should not
price every fact independently or suppress research before a consumer is known.
The numbers are hypothetical, not measurements. “Cheapest” means cheapest in an
explicitly closed candidate/cost model; otherwise it is an estimated choice among
the considered alternatives. Acquiring a sufficient set can require rereading
source that an earlier lossy summary discarded.

### Transport a claim, not just its surrounding guard

Strengthening B to B' with B'⇒B permits the same consequent P. It does not
replace a branch-indexed expression inside P. Write the feasible family explicitly.
For unchanged finite costs and F'⊆F, the following are different contracts:

| Established claim about F | What restriction permits |
|---|---|
| Every x∈F satisfies P(x) | Every x∈F' satisfies that same pointwise P |
| Every x∈F satisfying H has c(x)≥L | The same conditional pointwise bound on F' |
| OPT(F)≥L | OPT(F')≥L, for nonempty F'; empty F' is infeasible |
| F is infeasible | F' is infeasible |
| x is a feasible incumbent with cost U | Recheck x∈F'; without that, U need not bound OPT(F') above |
| Some/all original optima satisfy P | No automatic claim about the optima of F' |
| A canonical optimum or optimum-preserving restriction | A separate claim-specific transport argument |

In §3's four-city metric, the two original optima cost 5 and neither contains
both 01 and 02. Restrict to the sole tour containing both: its cost is 6 and it
is now the branch optimum. The old theorem about Argmin(F) remains true. Renaming
its subject to Argmin(F') would make a false new claim. This is not a theorem
becoming false as knowledge changes. Keep immutable claims bound to their exact
subjects while goals, available support and authorized applications evolve.

The same discipline applies to producer state. In §5's complete four-city
example with root 0 and c23=10, take π0=(0,−10,10,10). The adjusted nonroot MST
has cost 2, its root pair costs 2, and 2Σπ0=20: L(π0)=−16. For edge 23 the
increment is 29, giving the valid original conditional bound 13. At π1=0,
L(π1)=4 and the increment is 9, again giving 13. Mixing L(π1)+29 yields 33,
refuted by an original tour containing 23 of cost 13. Both states' individual
facts were valid; their incompatible combination was not. The already proved
conditional bound 13 remains usable for its unchanged original subject.

## 5. Obtain actionable bounds from a complete relaxation

For finite city potentials π, let w_ij=c_ij+π_i+π_j. Every tour has adjusted cost
C(T)+2Σπ because each city has degree two. Fix a root r. A 1-tree consists of a
tree on V\{r} and two distinct root edges. Every tour is a 1-tree, so

```text
L_r(π) = minimum adjusted 1-tree cost − 2Σπ ≤ OPT.
```

The minimum separates into an MST and the two cheapest distinct root edges.
Ties are allowed. The method must handle signed adjusted edges and the complete
declared edge universe. This is established [Held–Karp machinery](https://pubsonline.informs.org/doi/10.1287/opre.18.6.1138),
not a new Loom method. Potentials can change the relaxation because its nonroot
degrees need not be two; a relaxation already enforcing all degree equations
merely translates. Taking max over valid root-specific bounds remains valid.
The root maximizing them may change when π changes.

For a nonroot edge e outside an MST M, let m be the maximum adjusted weight on
the unique M-path between e's endpoints. The least weight spanning tree required
to contain e has cost w(M)+w(e)−m: insert e and remove a maximum path edge.
For the reverse inequality, any tree containing e, with e removed, defines a cut;
some edge of that M-path reconnects the cut with weight ≤m. MST minimality then
gives the same lower bound. Thus the original conditional tour bound is
B_e=L_r(π)+w(e)−m. MST optimality makes the increment nonnegative. For an edge
already in M this particular increment is zero. Root-edge forcing has a different
two-distinct-edges calculation and must not reuse the nonroot formula.

If B_e>U for a feasible original incumbent, no optimum uses e. A stronger scalar
L_r below U alone need not certify any edge exclusion: the relevant conditional
question can remain unanswered. The distinction is between information strength
and a changed receiving action, not between useful and useless mathematics.

### Sparse domains and alternative certificate acquisition

Exact minimization on an unjustified sparse edge set is not an original lower
bound. With four cities, all costs 1 except 01=10, restrict root 0's available
edges to {01,02}. The restricted minimum 1-tree costs 13; the original tour
0–2–1–3–0 costs 4. The omitted cheap root edge invalidates coverage. A sparse
candidate proposal is fine; an exact sparse optimum alone supplies no theorem
about the larger universe. A separate coverage or dual certificate can repair
that issue without enumerating every original object at every use.

One certificate for a proposed MST checks each non-tree edge against its tree
path. If intervals guarantee w(e)≥ell_e and w(f)≤u_f, the sufficient test is
ell_e≥max_{f on path}u_f. It must cover every non-tree edge in the declared graph;
root-edge selection has its own obligation. To establish a failed interval test,
one can refine ell_e, refine blocking upper bounds, choose another candidate tree,
or acquire another valid certificate. With ell_e=5 and path uppers (6,7,4), lowering
only 6 to 5 leaves 7 blocking. Raising the lower bound to 7, or tightening both
blockers to 5, supplies alternative sufficient routes if those refinements are
themselves valid. Charge the selected set of acquisitions, not one assumed list.

Intervals and computed approximations must have their asserted directions.
A point estimate called a lower bound is not a certificate. Changing potentials
requires refreshing MST/path/root metadata used for a new bound; already proved
original-instance consequences may remain reusable under their original support.

Information acquisition need not mean successively narrower independent numeric
intervals. On a three-vertex graph, suppose w_ab=w_bc=θ+1 and w_ac=θ+2 for the
same θ∈[0,100]. Independent enclosures [1,101], [1,101], [2,102] fail the
sufficient test 2≥101. The exact differences nevertheless establish that the
tree {ab,bc} is minimum for every θ, without finding θ or its tree cost 2θ+2.
With only those intervals and no shared-parameter relationship, the assignment
101,101,2 refutes that tree's optimality. A difference bound, symbolic relation,
certificate or different candidate can therefore be a useful acquisition.
Savings are a hypothesis when costs must be computed or fetched through an
expensive interface; this example does not make resident cheap edge values costly.

## 6. Decomposition needs two independently checked directions

For a bound, every original feasible x must project to an allowed local tuple
(x_1,…,x_k). If its original cost is at least the sum of local objectives and
the added consistency prices cancel on these projected tuples, the sum of local
minimum values is an original lower bound. Attained local minima are unnecessary
if certified local lower bounds suffice. This direction does not require every
local tuple to reconstruct a feasible original solution.

For an incumbent, selected local outputs must reconstruct an original feasible
solution and its original cost. Agreement on shared variables helps but does not
prove omitted constraints. Original constraint z=1, local domains {0,1}, and
local zero costs permit both locals to select z=0 and agree; reconstruction is
still infeasible. The zero local bound can remain valid for an original zero-cost
problem. Bound soundness and this candidate's validity have different outcomes.

The opposite error is equally important. Let original z∈{0,1}, C(z)=2z. Two
local objectives z+λz and z−λz add correctly on agreement, but restrict both
local domains to {1}. Their exact minima sum to 2 for any λ, while original
OPT=0. The agreeing tuple reconstructs a feasible original z=1, but the supposed
lower bound is invalid: the optimum's projection was excluded. Primal validity
does not repair failed bound coverage. Finally, an original feasible incumbent
U and independently valid original lower bound L with L=U certify optimality.

### An exact two-anchor reference

Fix distinct anchors a,z and let R contain the other cities. Define H(a,z,S) as
the minimum cost path from a to z visiting exactly S internally, with a witness;
H(a,z,∅)=c_az. Then

```text
OPT = min over S⊆R of [H(a,z,S)+H(z,a,R\S)].
```

Cut any tour at a,z to get one such complementary pair. Conversely the two paths
have disjoint internal vertices and join into a tour. These constructions prove
both inequalities and give witness reconstruction. Unavailable paths have an
explicit infeasible outcome or cost +∞. Orientation, ties and witness conventions
remain explicit. This reference may require exponentially many subsets.

One balanced partition need not suffice. On four cities a=0,z=3, take edges
01,12,23,03 of cost 1 and 02,13 of cost 10. The unbalanced split S={1,2} costs 4;
each one-city-per-side split costs 22. “Balanced” is a heuristic proposal, not
coverage. Boundary tables may later be compressed only under an established
sufficiency/reconstruction relationship.

## 7. Use geometry without replacing the original question

Several routes remain first-class alternatives:

| Route | What transfers | What does not follow |
|---|---|---|
| Recognize original geometry | Applicable geometric property | Stronger unproved hypotheses |
| Weighted edges/designated routes | Named edge costs | Unrestricted shortest-path equivalence |
| Uniform off-diagonal shift | Exact translated tour objective | Isometry of original costs or unchanged approximation ratio |
| One-sided geometry | Its certified inequality | Equivalent tours or exact original answers |
| Approximate fit plus exact residual | An exact corrected decomposition | Safety after discarding the discrepancy |

For c'_ij=c_ij+K off diagonal, every tour costs C'(T)=C(T)+nK. A finite
K≥max(0,max_{distinct i,j,k}(c_ij−c_ik−c_kj)) suffices for triangle inequalities.
It need not suffice for Euclidean realization. The additive-constant construction
described by [R's cmdscale documentation](https://stat.ethz.ch/R-manual/R-devel/library/stats/html/cmdscale.html)
is a separate Euclidean route, potentially in n−1 dimensions, with numerical
realization still to certify. Neither route establishes low dimension or speed.
An α-approximate translated tour gives C(T)≤αOPT+(α−1)nK, not automatically an
α approximation of the original. Translating valid U,L back preserves U−L;
relative gaps need original units and an explicit zero-denominator convention.

There is a useful **no-effect control**. More generally c'=c+Aᵀλ adds the same
λᵀb to every feasible x with Ax=b, so pairwise objective differences are unchanged.
Uniform tour shifts and city potentials are examples. Starting at the same tour,
with the same full feasible move set, exact gain ranking and tie-breaking, this
alone cannot change the selected next move. A whole trajectory additionally
requires corresponding state updates and invariant acceptance/stopping rules.
Absolute thresholds, ratio tests, finite-precision errors or changed candidates
can break those premises. Geometric benefit must come through something such as
initialization, candidate generation, indexing, decomposition, valid pruning,
a degree-deficient relaxation or controller decisions—not a changed exact gain
ordering where the invariant proves there is none.

### A branch can admit a more useful equivalent representation

Keep the retained family F_B explicit. Two objectives differ by a constant on
that family exactly when (c'−c)ᵀ(x−y)=0 for every x,y∈F_B. Justified equalities
A_B x=b_B provide the sufficient construction c'=c+A_Bᵀλ, with offset λᵀb_B.
A forbidden edge's coefficient is irrelevant there; a required edge contributes
a constant. For an empty family, this equivalence is vacuous, not a solution.
Globally valid cuts that remove fractional LP points but no tours do not enlarge
the tour-objective equivalence class. Branch restrictions can. No cut changes
the original objective's coefficients by itself.

For five cities, let all original costs be 1 except c02=10, and let the branch
forbid 02. Replacing just c02 by 1 produces the all-ones metric and preserves
every branch tour's cost. This is a useful presentation, not the first possible
metric representative: a sufficiently large uniform shift was already available
globally. Branch structure can instead enable simpler geometry, smaller residuals
or preservation of allowed-edge costs. Given explicit rational A_B and a fixed
finite vertex set, the potential, nonnegativity and triangle constraints form a
linear feasibility problem. Strictly positive off-diagonal distances distinguish
a metric from a pseudometric. Discovering the full affine hull of feasible tours
is not promised cheap by that formulation.

Do not drop the branch when consuming the new representation. Replacing c02 by
1/2 while leaving every other cost 1 is also metric and branch-equivalent, but
its unrestricted optimum is 4.5 and uses the forbidden edge; branch optimum is
5. That unrestricted witness costs 14 in the original problem and is not a
branch incumbent. A justified unrestricted optimum supplies a lower bound on
the constrained transformed problem, not a feasible branch witness. Shortcutting
or geometric reconstruction must not introduce a forbidden edge.

### Preserve specified allowed edges by metric completion

Let a finite connected undirected graph have positive specified edge lengths.
Compute shortest-path distance d on that graph. A metric on the same vertices
extends every specified length exactly iff d(u,v)=c_uv for every specified edge.
Necessity follows by applying triangle inequalities along each path; sufficiency
follows because shortest-path distance itself is such a metric. Nonnegative
lengths instead permit a pseudometric. This elementary criterion is also the
starting point of [Completing graphs to metric spaces](https://cdm.ucalgary.ca/article/download/71725/55018/218405).

An edge longer than a specified alternative path is an explicit obstruction.
For c02=10, the path 0–1–2 of length 2 obstructs preserving all original edges.
After the branch forbids 02 and removes it from the specified set, shortest-path
completion gives d02=2 while preserving all allowed edges of length 1. The
completed edge is still forbidden as a tour edge. Connectedness of the allowed
graph does not establish Hamiltonian feasibility. Removing an obstruction's
edge or path invalidates that obstruction for the changed request; it does not
prove all obstructions gone. Failure of exact edge-preserving completion also
does not refute the different objective-offset routes above.

### Distance coordinates and incomplete landmarks

For a finite metric d, Φ(i)=(d(i,1),…,d(i,n)) gives
||Φ(i)−Φ(j)||∞=d(i,j): triangle inequality gives ≤ and coordinate i attains equality.
This is a direct finite distance-coordinate construction, consistent with the
[Kuratowski embedding account](https://leanprover-community.github.io/mathlib4_docs/Mathlib/Topology/MetricSpace/Kuratowski.html).
It is exact over rational distances, but the full representation does not compress
the table and max norm is not a smooth strongly convex Finsler norm.
For J⊆V, ell_J(i,j)=max_{k∈J}|d(i,k)−d(j,k)| is a monotone lower bound, with
ell_empty=0. More landmarks need not strictly improve a pair or change an action.

For nonmetric c, use its nonnegative shortest-path closure d≤c before this
construction. Then ell_J≤d≤c. Zero distances can identify coordinates without
identifying cities: preserve every required visit. An established lower bound
for the d-tour problem transfers; an arbitrary feasible d-tour does not supply
an original lower bound and must be evaluated on c as a candidate. Charge the
cost of acquiring distance rows and maintaining storage. The published
[landmark shortest-path work](https://www.microsoft.com/en-us/research/publication/computing-the-shortest-path-a-search-meets-graph-theory/)
supports that different search application, not a measured TSP benefit here.

Reversible Finsler norms, anisotropy, selected-city symmetry and reversible
geodesics are distinct notions; [the Finsler account, §2](https://arxiv.org/html/1305.5880)
distinguishes reversible paths from reversible metrics. Unrestricted path distance
still obeys triangle inequality and cannot exactly reproduce a violating table.
Designated routes and translated objectives remain alternatives. Tight spans and
smooth fitting remain research options, not prerequisites for solving an instance.

### Preserve an imperfect model with its residual

Suppose exactly c_ij=g_ij+π_i+π_j+r_ij. Let r_i,(1),r_i,(2) be the costs of the
two cheapest **distinct incident edges**, allowing equal values. Every tour's
residual cost is at least R_low=½Σ_i(r_i,(1)+r_i,(2)), even when residuals are
negative. Consequently a valid geometric tour bound L_g supplies
L_g+2Σπ+R_low≤OPT. The component minima need not be simultaneously attainable.
Exact decomposition or certified directed error bounds are essential; omitting a
negative residual is unsafe. Compare this corrected bound with existing valid
bounds using max. A geometry-only score without a proof remains heuristic.

Residuals can specialize under branch facts. In the five-city example retain
the same all-ones g and c=g+9·indicator02. Then C_c(T)=C_g(T)+9x02. Branch x02=0
has offset 0 and optimum 5; branch x02=1 has offset 9 and optimum 14. Identical
geometric bytes thus serve different feasible families, questions and offsets;
they cannot share a subject-insensitive answer cache. Fixing every edge in a
sparse residual's support makes its tour contribution constant. Partially fixed
support leaves the other terms present.

This suggests optional **conditional representation activation**: retain a
candidate representation R, its exact correspondence C, remaining conditions Γ,
and the intended consumer/observations O. Later justified entailment of Γ may
make that representation usable for O. A representation adequate for a lower
bound may still lack feasible-witness reconstruction; objective equivalence up
to an offset differs from allowed-edge preservation and complete observation
equivalence. Follow exact subject → requested claim → consumer observations →
representation → correspondence → relying use. This explanatory pattern does
not select a new graph, mandatory IR or universal proof calculus.

## 8. Learn useful distinctions, not just a larger vocabulary

A compact class description and a checked transformation valid for every member
can reduce work without enumerating those members. Strictly improving repair of
each class member proves none is optimal. Nonworsening repair instead needs the
coverage/termination argument in §3 to preserve some optimum. Neither automatically
preserves all optima, a canonical witness, or a compiler's observable behavior.
The abstraction must retain the applicability and result distinctions its consumer
needs; a real counterexample can guide refinement. An unknown concretization is
not evidence that an abstract counterexample is spurious.

A useful learned object can be a **certificate-producing recipe**: choose an edge
conjunction, build a conditioned relaxation, obtain a valid bound, compare it to
a feasible incumbent, then publish the checked consequence. Its logical recipe
and its predicted cost/usefulness are separate learned or checked questions.
There are at least three informative outcomes: a valid bound closes an exclusion;
a valid but weak bound leaves it open; a malformed recipe drops its condition and
is rejected. A conjunction that rules out an expensive combination can help even
when no individual edge can be excluded. [Pseudo-Boolean conflict analysis](https://arxiv.org/abs/2307.14166)
is a related research lead, not validation of this proposed Loom recipe. The
[VeriPB project](https://github.com/StephanGocht/VeriPB) illustrates explicit
proof-checking machinery; no integration, new trusted format or adoption is claimed.

### A landscape statistic can be exact and still miss the decision

For n≥4, fix the full standard undirected 2-opt neighborhood of size
d=n(n−3)/2. The [elementary-landscape result, §3.1](https://hpi.de/friedrich/docs/publications/2014/TCS_c.pdf)
relates its mean cost to C(T) and the instance-wide tour mean:

```text
mean_all = 2/(n−1) · Σ_{i<j}c_ij
mean_neighbors(T) = C(T) + (n−1)/d · (mean_all − C(T)).
```

Thus equal-cost tours in one instance have equal full-neighborhood means. For
five cities, all costs 1 except {1,4},{2,3},{3,4} of cost 2, tours
0–1–2–4–3–0 and 0–1–3–4–2–0 cost 6. Their neighbor costs are
[5,6,7,7,7] and [6,6,6,6,8]: both means are 6.4, but expected immediate positive
gain under uniform sampling is 0.2 versus zero. The finite example is a reviewer
contribution, not attributed to the paper. Restricted neighborhoods, sampling
policies and branch constraints require their own account. Immediate gain is
also not the whole goal: plateau escape, better bounds and enabling later methods
can matter. The statistic must match the actual decision.

## 9. Three smaller compositional models

These examples recover useful mechanisms without selecting a universal calculus.

**Contextual weights.** Fix context k and a monoid (M_k,·,1). A pure terminating
computation X→Y×M_k returns a value and a weight. Sequential composition is
(y,a), then (z,b), yielding (z,a·b); associativity and identity follow from the
monoid laws with fixed k. Pruning alternatives or normalizing weights can destroy
these laws. Changing context needs its own transport, not a silent product.

**Failure transport.** Let f:X⇀Y and g:Y⇀Z be deterministic partial operations.
Their composite fails on Fail(f) ∪ {x in dom(f) : f(x)∈Fail(g)}. The second
part pulls a downstream failure condition back through the actual preceding
operation; it is not an untyped union of two sets from different carriers.
Distinguished failure kinds, effects and cleanup require richer observations.

**Linear consistency.** The residual δ(u,v)=2u−v and energy δ² distinguish
inconsistent pairs from the line v=2u. Zero energy alone does not enforce
integrality, bounds, other constraints or a tour. For example (1/2,1) has zero
residual but is not an integer assignment. Energy can guide a proposal; complete
feasibility remains a separate check.

These constructions, relational modes and explicit recipes belong with the
[recovery companion](../recovery/recovery-to-target-design.md). Sort as a universe,
a semantic role and an indexed fiber are not interchangeable. Inductive data,
general recursion and productive observation do not get one common Fix law by
name. Same-signature theory conjunction retains both clause sets; projection or
carrier restriction is different. Nonzero rationals retain multiplication but
not total inherited addition (1+(−1)=0). These are explanatory guardrails, not
new foundation primitives.

## 10. Protect useful progress and measure actual cooperation

Optional research must respect the declared progress contract of the protected
computation. Fair CPU scheduling alone does not suffice if exploration exhausts
memory, holds a needed lock, evicts essential state, mutates shared inputs or
enters unbounded validation. Name the relevant resource budgets, isolation,
suspension/cancellation points, bounded handoffs and reclamation behavior.
Semantic safety and liveness are independent obligations. An unavailable
preemption/isolation mechanism limits the experiment; a scheduling promise cannot
invent one. No particular OS isolation mechanism is selected by this account.

For a separately authorized transfer experiment, compare matched checkpoints:
continue A; switch to B without A's contribution; switch to B with it. Verify B
actually consumes the object. Account for the common prefix, production, sensors,
controller, conversion, checking, storage and remaining execution without double
charging shared work. Use original objective units, report failures/noncompletion,
and preserve the exact engine's certification/stopping discipline.

A and B need not be complete engines. A bound producer feeding an exact search,
or a relation producer feeding an MST checker, may offer a smaller reliable API.
An alternative is optional control inside one exact solver: select a separator,
bound, primal heuristic, root, information refinement, or no action. Neither
inside-engine control nor whole-engine switching is a compulsory predecessor
to the other. Choose the smallest trustworthy interface that can demonstrate
consumption. Mandatory validity, exactness and progress work remains protected;
a learned controller schedules only the optional choices it is authorized to
control. Measure whole-run outcomes, including downstream relaxation cost, not
just an immediately improved bound. Symbolic policies, bandits and neural or
value-of-computation policies remain alternatives, not adoption decisions.

After demonstrating a real transfer, compare simple progress policies with
value-of-computation or decision-targeted information policies. Keep learning for
this request and reusable future knowledge as separately budgeted outcomes.
Include useless sensors, jointly useful complementary sensors, held-out instances
and generator families, fixed evaluation opportunities and an oracle-information
firewall. A size/cost-matched shuffled object can be a heuristic or rejection
control; never admit a shuffled theorem as a trusted bound. Entropy reduction,
a translated relative gap and renamed initialization state are not success metrics.

Keep interpretable symbolic recipes and neural policies as alternatives. A grammar
defines candidate meaning, not which candidate succeeds; a general learner is
not a prerequisite for useful handoffs. Initial geometry experiments may use exact
landmarks, city potentials or corrected residuals before expensive smooth fitting,
subject to the receiving API. Direct recognition of useful original structure is
also a success, not an inferior route.

Navigator inspection, checked editing, optional runtime compilation and explicit
semantic-delta packaging remain separate research services with their own
publication, lifetime and privacy contracts. Historical exporter/ABI/bootstrap
claims require current source and executable verticals. This chapter neither
restarts that implementation work nor advances any compiler gate.

## 11. Evidence boundary

CORE11 supplies finite exact reference controls for the displayed examples and
documentary integration checks. They are not Loom executions, performance trials,
certificates admitted by the compiler or proofs of all proposed algorithms.
General arguments and literature precedents retain their stated hypotheses.
The CORE11-R1 delivery freezes the three newly supplied reviews, and retains
the earlier delivery. Referenced reviewer-side probe archives not supplied here
are not counted as executed evidence. Independently reproduced finite controls
are labeled as such; neither them nor the prose establish a performance result.

Engine integration, certified numerical realizations, a selected proof format,
controller training and deployment remain separately selected experiments. The
working pilot's governing blocks, profiles, implementation baseline and existing
acceptance records keep their prior authority.
