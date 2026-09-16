# Regina recovery: selected constructive contracts

September 12, 2026. Informative research synthesis and documentary continuation,
not adopted semantics, implemented algorithms or a new compiler prerequisite.
The [existing recovery account](recovery-to-target-design.md) and
[consumer-relative abstractions](consumer-relative-abstractions-and-plans.md)
retain their established examples and evidence classifications.

## 1. Exact recovery subjects

The supplied [cumulative Draft8 ledger](LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.8.md)
preserves earlier work and appends RC406–454. Its upload name was
`LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.8(1).md`, SHA-256
`d2101648b531ae6ecf59995b5b4f9746ac7ec13be33e1af13e89f13312ef0825`.
The separately supplied [Regina second pass](REGINA_RECOVERY_SECOND_PASS_2026-09-12.md),
SHA-256 `5b72bca496268469a54d28d350fee3b75e5eddafcdf67c13c8788b77288201bc`,
contains the same appended body from §48. Both copies retain exact upload bytes.
They do not replace Draft5–7, the queued historical Regina source or its identity.

The recovery reports 17 reference groups in normal, `-O` and `-OO` Python runs.
Those are supplied results, not reruns here, 51 independent discoveries, Loom
tests, benchmarks or general proofs. Earlier test reports remain historical
evidence even when no current test can be located. A rejected historical claim,
the intended capability and a corrected construction have separate dispositions.
The selection below develops the construction without reviving the rejected claim.

The dated Draft10 reassessments below draw on the
[cross-ledger synthesis](LOOM_CROSS_LEDGER_SYNTHESIS_2026-09-12.md) and two new
reviews, with exact source identities and unavailable-control limits in the
[Lean/MM continuation](lean-import-and-memory-contracts.md). Earlier prose and
raw records remain historical; the dated paragraphs identify the current
experimental recommendation where it differs.

## 2. Search within a certificate's exact solution space

Fix an exact field k, ring `S=k[x1,…,xn]`, constraint tuple `f=(f1,…,fm)` and
`φ(b)=Σ bi fi`. A syzygy satisfies `φ(z)=0`; a refutation certificate satisfies
`φ(b)=1`. Given one certificate b0, every other certificate is exactly
`b0 + ker φ`: adding a kernel element preserves 1, and subtracting two
certificates gives a kernel element. This is the coefficient-certificate
construction discussed in [Grochow–Pitassi §1.6, Lemma 1.12](https://arxiv.org/html/1404.3820v1),
not an identification of syzygies with CDCL or a runtime bound.

The proposed service receives an exact constraint encoding, existing certificate
and checked syzygy candidates. It proposes another representative, independently
checks the same identity, and compares selected term count, degree, storage and
checking work. With `f=(x,1−x)`, `b0=(1,1)` and `z=(1−x,−x)`, both b0 and
`b0+z=(2−x,1−x)` certify 1. The latter is not thereby cheaper. A bounded search
can use a finite proposal set without computing a complete resolution. Boolean
equations, coefficient semantics and any optimization-bound statement remain
part of the subject; an arbitrary polynomial identity proves no weighted optimum.

<a id="same-subject-evidence"></a>
### Recheck the same subject when changing its evidence

The cross-connection proposed alongside Draft9 makes this experiment more
specific. For a supported polynomial module, compute a syzygy-module Gröbner
basis under a fixed module term order and reduce the coefficient vector modulo
that module. This gives a term-order normal representative of the same coset,
not necessarily minimum serialized size, degree or checking time. The
[AFP syzygy development](https://isa-afp.org/browser_info/current/AFP/Groebner_Bases/Syzygy.html)
provides a concrete mathematical precedent, not an executed Loom integration.
Cost-guided search can subsequently explore other representatives, with every
proposal rechecked against the original `Σ bi fi=1`.

More generally, for fixed subject S and checker V, acceptance of e and a proposed
replacement e' is checked as `V(S,e)=accept` and `V(S,e')=accept`, under the exact
applicable context/policy. This narrow same-subject evidence transformation does
not subsume every useful relationship. A proof dependency index is an index,
not interchangeable proof evidence. Morse reduction changes the complex and
needs its explicit transport maps; it is not another certificate for the same
unchanged checker input. Nor does cheaper evidence gain a wider applicability
scope or alter selected semantic witness data.

### Draft10 reassessment: start with one explicit transform

RC-503 and the follow-up review refine the first experiment: do not require a
full Gröbner basis before testing useful certificate replacement. In `Q[x]`,
fix the ordered constraints `(x,1−x)`, certificate `b=(2−x,1−x)` and syzygy
`z=(1−x,−x)`. Direct expansion gives `b·f=1` and `z·f=0`; subtracting z yields
`(1,1)`, which still certifies 1. This is a concrete smaller expanded expression,
not a claim that it beats a shared DAG under every storage or checking measure.
The basis/normal-form route above remains an optional later method.

Bind coefficient domain, variables, ordered constraints, encoding, Boolean-field
equations if any, assumptions and checker policy into the fixed claim. An
untrusted proposal needs independent checking. A separately admitted transform
rule may instead justify replacement compositionally when that policy permits;
it cannot bypass an owning fresh-reconstruction or complete-witness requirement.
Retain the best already accepted evidence while optional search runs. Invalid
output, interruption or a cost increase should lose only the proposed improvement.
Compare transformation, decoding, checking, retrieval and retained-support costs;
a term-order normal form proves none of their optima. RC-506's alternative
supports can remain useful even when no single replacement dominates them.

## 3. Exact deletion/link branches retain answers and costs

Let C be the exact feasible family of r-element subsets, r≥1, of a finite ground set,
and Δ its downward closure. Its r-faces recover C. For a selected element v,
partition candidates into those omitting v and those containing it. The first
branch uses r-faces of `del_v Δ`; the second uses `(r−1)`-faces of `link_v Δ`
and reconstructs each answer by adjoining v. The cardinality filters matter:
a lower-dimensional face is not a completed feasible answer.

For additive weights, the exact minimum is the lesser of the deletion minimum
and `w(v)` plus the link minimum, taking the minimum of an empty branch as
infinity. Retain a minimizing witness and the reconstruction for the branch
selected; enumerate ties only if that is the requested contract. Shared boundary
costs must not be charged twice. A supplied complete family makes this a useful
finite reference, not a cheap way to acquire that family. Known no-goods alone
can leave an outer approximation, so their apparent optimum needs its own bound
or witness check. Cohen–Macaulayness or shellability of a complex is not a
substitute for this objective and feasibility argument.

## 4. Match the compatibility machinery to its objects

Exact local witnesses with maps `r:A→I` and `s:B→I` join in
`{(a,b) : r(a)=s(b)}`. This fiber product becomes an exact decomposition only
when the interface retains sufficient information, every original constraint is
covered and reconstruction preserves the requested answer and objective. Equal
projected possibilities alone can lose correlations.

Abstract propagation instead maintains sound sets or lattice descriptions.
Monotone pruning on a finite descending domain terminates, but a fixed point
need not contain a concrete global witness. Three Boolean variables constrained
pairwise unequal around a triangle retain `{0,1}` domains under arc consistency
yet have no assignment. The actual lattice-sheaf result uses its specified
adjoint structure, finite k-cells and descending-chain stalk hypotheses;
its conclusion concerns the stipulated lattice diagram, not arbitrary SAT
assignments. [Ghrist–Riess §3.4, Theorem 3.2](https://arxiv.org/html/2007.04099)
is a narrowly checked precedent for that framework.

For a genuinely linear problem `Ax=b`, solvability concerns `[b]=0` in
`coker A`, not whether the entire cokernel vanishes. The map `t↦(t,t)` admits
`(2,2)` but not `(2,3)`. Once x0 is known, `x0+ker A` describes repairs.
Integer coefficients additionally require their divisibility conditions.
Nonlinear optimization routines cannot simply become matrix restrictions.
None of these constructions removes machine synchronization, effect order or
ownership obligations from an eventual parallel implementation.

For a proposed abstract-domain bridge, relate concrete local states to lattice
elements through the selected abstraction/concretization and adjoint hypotheses.
Restriction maps and propagation must preserve the claimed sound enclosure.
The [lattice/Galois formulation](https://arxiv.org/abs/2007.04099) motivates such
an interface; it does not prove that an arbitrary abstract network is a sheaf
or that its fixed point contains a concrete section. Expose the result strength:

| Result | What its consumer may rely on |
|---|---|
| Exact compatible witness | An actual globally compatible object with checked reconstruction |
| Sound abstract enclosure | Every admitted concrete solution remains represented, without claiming one exists |
| Established obstruction | The selected method proves absence of a compatible object within its stated scope |

The Boolean odd cycle above separates the first two. Failure to extract a
witness is not the third. A finite ordinary propagation baseline gives a useful
comparison before selecting a more elaborate library interface.

### Draft10 reassessment: sound refutation and exact gluing

An established inconsistency needs a sound argument, not an algorithm complete
on every instance. If `Solutions(P) ⊆ γ(a)` and `γ(a)=∅`, then P has no solution.
A nonempty enclosure does not prove that a witness exists; existence remains
unestablished. Completeness is needed for a promise to decide every
problem in a class, not for this particular exclusion. Failure to decide,
unsupported representation and resource exhaustion are different outcomes.

For a function f, direct image and inverse image give the exact adjunction
`f_*(A) ⊆ B ⇔ A ⊆ f^−1(B)`. Coordinate projection therefore connects allowed
boundary assignments to local restrictions without a numeric linear operator.
An arbitrary callback network still needs the claimed coherence/adjoint laws.

There is also a positive exact construction. Let finite local relations on bags
of variables form a join tree: bags containing each variable form a connected
subtree. Cover every variable needed by the witness and assign every original
constraint to a bag containing its variables. Each relation contains exactly
the assignments in its declared domains satisfying its assigned constraints,
with no additional restriction that could lose a global solution.
Compatible local assignments then glue
uniquely on shared variables; every original constraint holds in its owning bag.
Conversely, any global solution restricts to such locals. This is an exact
relationship, not the claim that arbitrary locally consistent cycles glue.

For finite exact additive costs, assign each objective factor exactly once to
a bag containing its arguments.
A child-to-parent message at separator assignment s minimizes its own bag cost
plus child messages over allowed local assignments restricting to s. Use infinity
for an infeasible entry and retain an attaining assignment for a finite entry.
Induction up the tree gives conditional subtree optima; root minimization and
backtracking reconstruct a global optimum. Table/domain and separator sizes
remain acquisition costs, not hidden constants or a universal linear-time claim.

On the Boolean odd cycle, composing `x≠y` and `y≠z` retains `x=z`; intersecting
with `z≠x` gives the empty relation. Singleton domains stay `{0,1}` throughout.
The useful refinement is correlation, not narrower marginals. Exact separators,
ordinary relation propagation and a justified lattice-sheaf interface are
alternatives to compare for reconstruction, proof reuse and cost—not methods
required to demonstrate a special categorical speed advantage.

## 5. Ask a barrier question about a declared move graph

For a finite undirected state graph G with supplied vertex costs C in a declared
exactly ordered domain, define
`H(u,v)=min_path(u,v) max_{x on path} C(x)`, including both endpoints;
disconnected endpoints have H=infinity. H is the least threshold at which u
and v lie in the same component of the cost-sublevel graph. One direction
follows because a path below the threshold connects them; the other follows
because that connection supplies such a path. A finite min–max path computation
is therefore an exact reference for this declared question.

The move set and cost function are part of the subject. Adding moves can lower
H. A sampled path supplies an upper bound; failure to connect a sampled graph
is not a lower-bound proof for the full graph. Unfiltered homology or an
unqualified spectral fingerprint alone does not determine this cost-relative
barrier. Zero-dimensional cost-sublevel connectivity does identify it, as the
argument above shows; neither statement proves intrinsic problem hardness. A useful
experiment asks whether paying for an estimate improves neighborhood or restart
selection, including survey and checking costs, against a fixed baseline.

<a id="minimax-merge"></a>
### Recover the exact merge height without enumerating paths

Allow the singleton path: `H(u,u)=C(u)`, not zero. For distinct connected vertices,
assign each edge `w(x,y)=max(C(x),C(y))`. Its path's maximum edge weight equals
the maximum vertex cost. For the minimum-spanning-tree route below, restrict
costs to exact rationals and minimize the sum of edge weights; the general
ordered-domain definition of H needs no additive structure. In each connected
component, any minimum spanning tree
therefore recovers H by taking the maximum edge on its unique tree path.
To see this, remove a maximum-weight tree-path edge, giving a cut separating the
endpoints. A strictly cheaper crossing edge would improve the tree, contradicting
minimality. Every competing path crosses that cut and has an edge at least as
expensive. The tree path attains the bound.

At threshold t, activate all vertices with cost at most t and their induced
edges. Connected components then merge exactly at H. Equal-cost events belong
to one threshold batch; a binary tree's arbitrary ordering of tied merges is
not additional barrier information. Disconnected pairs retain infinity and
separate trees. Path concatenation gives
`H(u,w) ≤ max(H(u,v),H(v,w))`, but the diagonal prevents calling this an ordinary
zero-diagonal metric. Negative costs are allowed in the declared ordered domain;
infinity is a distinguished disconnected outcome above its finite costs.

This is a finite undirected merge-height contract, not intrinsic TSP hardness.
Directed moves retain a directed minimax question but lose this symmetry/MST
argument. Changing moves, costs or the state universe changes the subject.
A sampled path still gives only an upper bound for the full graph.

### Draft10 reassessment: return the route and the obstruction

For distinct endpoints, a path with maximum cost at most h proves `H(u,v)≤h`.
A separating cut whose every crossing edge has weight at least h proves
`H(u,v)≥h`. Together they certify equality. Complete crossing-edge coverage or
an independently justified symbolic exclusion is essential. Absence of a route
in an explored subgraph is not that certificate. Keep vertex births, labels,
tied merges and disconnected outcomes; a barcode alone need not identify named
states' component memberships. [Merge-tree research](https://www.mrzv.org/publications/triplet-merge-trees/topo-book/)
supplies context for this component/label distinction.

The reference graph may itself be costly to obtain: a graph of TSP tours is not
the graph of cities. Separate full finite reference, explored-path upper bounds
and certified lower bounds; charge graph construction and certificate coverage.
For fixed graph and exact rational costs, `ℓ≤C≤r` implies `H_ℓ≤H_C≤H_r`.
On a connected pair, changing each cost by at most ε changes H by at most ε,
because each path maximum obeys that bound. These facts support acquiring only
the comparisons needed for a requested threshold.

For the same fixed graph, `C'=C+K` gives `H_C'=H_C+K`, hence
`H_C'(u,v)−C'(u)=H_C(u,v)−C(u)`. An objective-equivalent constant shift cannot
lower this excess barrier. Geometry may still help bounds, indexing or candidate
generation. Changing the feasible branch or moves changes the subject and can
remove escape paths. A retained path can remain an upper certificate after
unrelated changes; a lower cut needs its complete scope re-established.

## 6. Select certified algebraic kernels, not universal shortcuts

One sufficient entry route for a proposed Koszul fast path selects an exact
standard graded algebra presentation over a field and certifies the quadratic Gröbner property for
its chosen field and monomial order. This is not a necessary condition on every
future Koszul method. For this route, the applicable algebraic result then
supports the selected bounded Tor/Ext or resolution query. “Linear resolution” concerns grading, not linear
running time. Cubic no-goods do not acquire the quadratic certificate by being
stored in the same polynomial backend. Degree, term count and coefficient cost
remain different resource dimensions.

A Morse proposal begins with a finite based chain complex and an acyclic matching
on invertible differential entries. Its reduced differential and chain maps
retain a checked contraction, including `p i=id` and `id−i p=d h+h d`.
Filtered claims additionally need filtration-compatible hypotheses. This is
the based-complex reduction setting of [Sköldberg, Theorem 2](https://arxiv.org/html/1311.5803v1),
not a theorem that a cost landscape is safe to optimize. An entry experiment
compares original and reduced calculations and rejects a cyclic matching or
noninvertible selected entry. Search for a good matching and checking its
certificate are distinct costs.

### Draft10 reassessment: preserve the filtration the consumer asks for

If vertices a and b appear at levels 0 and 1, and their edge appears only at 3,
there are two components between 1 and 3. Contracting b with the edge preserves
terminal homology but removes that interval. Equal-grade cancellation avoids
this particular loss, not every possible filtered obligation. A
[filtered Morse method](https://arxiv.org/abs/1210.1429v2) needs its compatible
filtration/maps. Even the selected persistent invariant does not automatically
transport named vertices, escape paths, optimal tours or execution observations.

## 7. Construct a finite controller with an explicit prior

Choose a finite candidate set and computable positive normalized prior π.
For symmetric nonnegative weights `c_ij=c_ji`, choose them small enough that
`Σ_{j≠i} c_ij ≤ π_i`. Set `P_ij=c_ij/π_i` off the diagonal and let the
diagonal fill each row to one. Then `π_i P_ij=π_j P_ji`; summing establishes
stationarity. Rational inputs admit an exact finite check. Connectivity and
aperiodicity, when needed for convergence, are additional obligations;
stationarity alone says nothing about useful mixing time.

This is not a computable universal Solomonoff prior. A task-dependent Gibbs
selector, balanced transport and a row-normalized attention operator have
different contracts; conditioning or truncation can lose mass. An experiment
must retain candidate grammar, prior, observations and controller version,
charge acquisition/conversion/checking work, and compare whole-task outcomes
under matched interventions. Causal credit does not follow from a provenance
edge or correlation. External reference answers may evaluate the experiment
without becoming hidden oracle features available to its controller.

The prior-preserving kernel is an exploration sampler, not yet an action
controller. A policy asks which computation is worth paying for in the current
state. For a separately selected finite action set, positive prior q and utility
U, a normalized `p(a|s) ∝ q(a|s) exp(β U(s,a))` is one proposed action rule;
its utilities, temperature and numerical realization are explicit policy choices,
not foundational exact identities or a guarantee of improvement. Compare it
with the known sampler and a fixed policy under matched whole-task costs. The
checker still decides whether an action produced the required mathematical
contribution. Stationarity, policy quality and contribution validity are distinct.

### Draft10 reassessment: invariance is not useful exploration

The identity kernel preserves every distribution and never moves. The two-state
swap preserves uniform measure but alternates from a point start rather than
converging to uniform. Worse, selecting identity at state 0 and swap at state 1
sends both states to 0: state-dependent selection destroys the common invariant
measure even though each available kernel preserves it. An adaptive policy needs
its own argument. For a small explicit finite set, include direct categorical
sampling from the intended distribution as a baseline before choosing a chain.
Distinguish invariance, reachability, convergence, mixing and finite-budget use.

With fixed finite actions, positive q and β>0, the Gibbs proposal maximizes
`E_p[U]−KL(p||q)/β`: rewriting it as
`(log Z−KL(p||p*))/β`, where `p*∝q exp(βU)`, proves the stated optimum.
That does not justify U, learn a good policy, establish mixing, or choose a
Loom numerical representation. A zero prior excludes an action. Optional action
selection cannot starve correctness-essential work or consume its reserved
resources; independent checking still determines what a contribution establishes.

<a id="datatype-contexts"></a>
## One supported datatype description can also describe a focus

The existing structural-map grammar has another bounded mathematical use.
For polynomial shapes, differentiation describes one-hole contexts: constants
contribute no hole, the parameter contributes one empty context, sums retain
their side, and a product's context chooses a hole in one factor while retaining
the other. The [datatype-derivative author manuscript](https://people.cs.nott.ac.uk/psztxa/publ/jpartial.pdf)
develops the corresponding container account. Recursive carriers require their
own admitted finite/inductive formation and path interpretation; formal notation
alone does not supply a zipper for every recursive program.

For a finite list, an element focus can retain a reversed prefix and suffix.
Plugging x reconstructs `reverse(prefix) ++ [x] ++ suffix`; focusing then plugging
the original element restores the list at that occurrence. This reconstructs
the historical Navigator's structural promise without claiming arbitrary edits
preserve attached facts: replacing 2 by 4 in `[1,2,3]` breaks sortedness. A fact
about the rebuilt value needs its own correspondence or recheck. A shared DAG
node with two occurrences needs two contexts, not an arena-node-only focus.

Map laws, focus/plug and a selected fold can thus share a datatype description
while keeping different judgments. Concrete Option/List/tree experiments do
not require public `F<_>` support. The [Lean/MM continuation](lean-import-and-memory-contracts.md#convergence)
retains consuming folds without universal Clone and separate stack/effect rules.

### Draft10 reassessment: specify the hole, then act on its summary

RC-504 sharpens the derivative variable. For finite
`Tree<A> = Leaf(A) | Branch(Tree<A>,Tree<A>)`, the one-layer shape is
`F_A(X)=A+X²`. Differentiating with respect to recursive X gives `X+X`: a left
hole retaining its right sibling, or a right hole retaining its left sibling.
A stack of frames is a subtree context. Differentiating the whole datatype
with respect to A instead concerns element holes; the two are not interchangeable.

For a pure fold h with node algebra a, a left-hole frame acts on summary b as
`a(b,h(right))`; a right-hole frame acts as `a(h(left),b)`. Induction over the
ordered frame stack gives `h(plug(k,t))=act_h(k,h(t))`. Neither associativity nor
commutativity is needed. With `a(x,y)=2x+3y`, left-hole sibling summary 4 gives
`2b+12`; an enclosing right-hole sibling summary 5 gives `10+3b`. Composing
inside-out gives `6b+46`; reversing the frames gives `6b+32`, an actual negative.

Cached sibling summaries must still name the exact siblings/algebra. For affine
actions, `(m2,k2)∘(m1,k1)=(m2m1,m2k1+k2)` supplies compact composition; a general
fold need not have a constant-size action. Storage sharing in `Branch(s,s)` may
reuse h(s), but the parent uses it twice. Editing only the left occurrence gives
`Branch(s',s)`, not `Branch(s',s')`. Datatype holes differ from
[incremental function derivatives](https://arxiv.org/abs/1312.0658); the equation
is a bridge between selected interfaces, not their identification.
The [partial-traversal account](lean-import-and-memory-contracts.md#memory-realization)
adds dissection and cleanup of different A/B ownership states. Typed proof edits,
binders, cycles, runtime effects and speed claims require their own contracts.

## 8. What belongs where, and when

| Selected recovery | Existing home / next consumer | Entry evidence and timing |
|---|---|---|
| Parser association; derived map; code versus result reuse | Suite expression, structural-algorithm and evaluation-preservation chapters | Informative examples now; selected grammar/model/realization before executable use |
| Captures, currying/partial application and call ABI | [Callables](../../spec/drafts/specification-suite/language/functions-scope-and-callables.md) and compiler companion | Separate captured values, supplied arguments and saturated worker convention at the first admitted call form; no universal environment/argument ABI |
| Relation fibers and access modes | [Structural algorithms §4](../../spec/drafts/specification-suite/language/structural-algorithms-and-library-contracts.md#4-separate-a-relations-meaning-from-its-access-plan) | Existing membership/uniqueness/check/enumeration discriminators; first selected relation consumer, not automatic W7 or inverse solving |
| Representation, observations and cleanup | Existing evaluation, constructor and effect/continuation chapter pairs | Exact semantic tree, physical mapping and per-call continuation obligations; no replacement with pointer or function-wide tail flags |
| Syzygy search; deletion/link; exact/abstract joins | §§2–4; existing boundary and checked-plan companions | Exact finite reference, reconstruction and malformed-candidate controls before a separately selected service |
| Barriers; Koszul/Morse; finite controllers | §§5–7; existing LoomLab experiment interfaces | Declared moves/algebra/prior, independent checks and cost controls; research selection, not preview entry |

The [live roadmap](../../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md) retains
the actual compiler waves. These proposals add no dependency to Foundation,
W2-PREVIEW or ordinary compilation. The three primary-theory citations above
were checked only at their named scope for this documentary integration; the
full supplied bibliography, historical programs and reference controls were not
reverified. Current mathematical examples are explanatory constructions, not
newly executed probes or imported proof-library support.
