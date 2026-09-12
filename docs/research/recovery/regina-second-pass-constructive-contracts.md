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
