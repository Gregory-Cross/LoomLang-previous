# Recovery to target: compositional capabilities

CORE10 research companion, 2026-09-10. This is a current design synthesis and collection of proposed algorithm contracts. It is not a third normative volume, a new compiler profile, or adoption of the mechanisms below. The [capability priorities](LOOM_RECOVERY_CAPABILITY_PRIORITIES_v0.1-review.1.md) and [recovery ledger](LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.5.md) retain their separate identities and historical qualifications.

The selected September 12 [Regina second-pass companion](regina-second-pass-constructive-contracts.md)
adds exact certificate-search, deletion/link, compatibility, barrier and finite
controller proposals, and routes compiler-facing recoveries to existing chapter
homes. Its linked Draft8 and Regina uploads retain their own source identities
and reported evidence. This continuation does not revise the historical probe
results below or adopt the proposed mechanisms.

The [Lean import and memory continuation](lean-import-and-memory-contracts.md)
incorporates Draft9 RC-455–502 as informative constructions. It separates exact
mathematical retention, selected interpretation and executable realization;
develops receiver-bound model projection, dependency-closed import and a bounded
correspondence checker; and connects sequence/quotient interfaces to semantic
ownership and physical lifetime. Its convergence table points to existing
generic/native target answers rather than redesigning their mechanisms.

The cross-connections have deliberately different contracts. The
[Regina continuation](regina-second-pass-constructive-contracts.md#same-subject-evidence)
rechecks transformed evidence for one fixed subject, while Morse reduction
needs transport between different complexes. Dependency indexes remain indexes.
Its minimax merge heights, abstract-enclosure/witness distinction, structural
one-hole contexts and sampler/policy split make the related research interfaces
more concrete without creating a universal representation relation. Exact
symmetric TSP, including the existing nonmetric and branch-relative cases,
retains its separate ambitions and obligations. Neither import work nor a new
research engine becomes a prerequisite for those experiments or ordinary code.

### September 12 Draft10: use the relationship the consumer needs

The [Draft10 synthesis](LOOM_CROSS_LEDGER_SYNTHESIS_2026-09-12.md) adds RC-503–506
and dated reassessments, not another complete recovery pass. The current
[Lean/MM](lean-import-and-memory-contracts.md) and
[Regina](regina-second-pass-constructive-contracts.md) continuations preserve
their earlier exposition and develop the new material at its existing homes.
The useful common question is what a consumer can obtain—not whether every
mechanism can be renamed a cheaper representation.

| Kind of work | Exact receiving obligation |
|---|---|
| Evidence transform | Same claim, interpretation, assumptions and admitted checking policy |
| Subject/answer transport | Requested value, bound or witnesses through the stated relationship and direction |
| Implementation refinement | All permitted observable executions and the required progress/resource contract |
| Auxiliary index | Correct query/support relationship; an index is not the proof or selected semantics |

Composition needs the exact intermediate subject, including its model, context,
version and observations; equal carrier names do not suffice. A result-only
bridge cannot support a later trace-sensitive consumer without another argument.
Symbolic composition may avoid materializing an intermediate representation,
but cannot discard its premise. Direct recognition and useful new bounds remain
valuable even when they neither transform a subject nor save work.

The constructive delta is an explicit small certificate reduction before optional
full syzygy-basis machinery; context-driven fold updates and traversal ownership;
an independently checked closed finite quotient; exact-claim evidence portfolios;
paired-context Lean substitution; path/cut barriers and filtered invariants; and
exact separator gluing with correlation-aware refinement. The two new reviews
further distinguish sound refutation from completeness, stationary kernels from
useful/adaptive sampling, and cache eviction from losing an unpublished result.
The raw synthesis's reported 14 reference groups have no supplied controls ZIP
here and are not newly verified evidence. Compiler stops, raw historical records
and the existing exact symmetric TSP ambitions remain unchanged.

## 1. Follow a useful result through its consumers

The books now follow three connected stories: a finite model supplies an operation, a sequence carries a property through a view, and checked translations admit an exact summary. Each asks what a consumer needs and what a construction can preserve. The research opportunity is to discover more such relationships and make them reusable: establish a property, preserve it through a change, maintain it compositionally, and refine a summary when a consumer exposes information it lost.

The [model lesson](../../spec/drafts/specification-suite/language/theories-models-and-interpretations.md) includes a useful query over retained mathematics without requiring enumeration or native realization. The [staging lesson](../../spec/drafts/specification-suite/language/generics-and-staged-requirements.md) distinguishes static establishment, admitted branch-local checks and reusable checked interfaces. The [algorithm lesson](../../spec/drafts/specification-suite/language/structural-algorithms-and-library-contracts.md) turns properties into methods; its [compiler companion](../../spec/drafts/specification-suite/compiler/checked-transformation-and-consumption.md) follows an accepted replacement to its consumer.

The existing target supplies exact-statement, realization, transformation, reuse and cost boundaries. It does not supply every proposed constructor, checker or search engine. A new mechanism can be explored with explicit reference semantics before production integration, while its output gains authority only through an admitted receiving contract. A complete checked feasible answer from an incomplete search is useful; an incomplete validation of that answer is a different matter.

The cross-cutting [abstraction and planning account](consumer-relative-abstractions-and-plans.md)
extracts common mechanisms from these examples: consumer-relative sufficiency,
observation projections, discovery of compositional summaries, checked updates,
query change sensitivity and session-derived justification/algorithm plans.
These are proposed contracts and a research direction, not a new capability
family or additional permanent MasterGraph ontology. The positive next experiment
is discovering a useful summary and result factorization over a declared finite
reference—not merely tuning an existing heuristic.

## 2. A complete summary algebra for checked translations

### Fix the observable problem

Let `[L,U]` be a fixed nonempty interval of mathematical integers, with `L ≤ U`. A source block is a finite sequence of fixed offsets `d₁,…,dₙ`. Each step adds its offset, returning a common overflow outcome if the result leaves the carrier. Otherwise it continues. Inputs belong to `[L,U]`.

Observe only the final integer value or that common overflow outcome. There are no additional effects, failure-position observations, divergent steps, or observable resource charges in this miniature. Offset evaluation itself is not a hidden computation. These are operational assumptions about this example, not a general identification of mathematical definedness with runtime success. Applying the result to Loom would require the exact realization and transformation contracts.

### Prefix extrema give the first construction

Define `p₀=0` and `pₖ=Σᵢ₌₁ᵏ dᵢ`. Retain

```text
Δ = pₙ
m = min(p₀,…,pₙ)
M = max(p₀,…,pₙ).
```

Every intermediate value is `x+pₖ`. Consequently every step succeeds exactly when

```text
L−m ≤ x ≤ U−M,
```

and then returns `x+Δ`. If the interval is empty, every carrier input overflows. Including `p₀=0` keeps the successful inputs inside the original carrier.

For block A followed by B, B's prefixes are shifted by A's displacement:

```text
(ΔA,mA,MA) ⋆ (ΔB,mB,MB)
  = (ΔA+ΔB, min(mA,ΔA+mB), max(MA,ΔA+MB)).
```

The identity is `(0,0,0)`. This construction respects concatenation, which supplies associativity. It permits regrouping summary composition, not reordering source steps. `+1;−1` has `(0,0,1)` and success interval `[L,U−1]`; `−1;+1` has `(0,−1,0)` and interval `[L+1,U]`. For `L<U`, net displacement alone loses their different failure domains. For `L=U`, both intervals are empty and both blocks always overflow under this observation.

### Canonicalize the outcome, not the source trace

For this fixed carrier and observation, store either `AlwaysOverflow` or a well-formed summary `([a,b],δ)` satisfying

```text
L ≤ a ≤ b ≤ U
L ≤ a+δ ≤ b+δ ≤ U.
```

It returns `x+δ` for `a ≤ x ≤ b` and common overflow for other carrier inputs. Convert a prefix summary with `a=L−m`, `b=U−M`, `δ=Δ`; if `a>b`, normalize to `AlwaysOverflow`. An empty interval must not remain a second spelling with an arbitrary displacement.

This representation is canonical relative to the selected observation. The observed success set determines the nonempty interval's endpoints. Any successful input and its output determine `δ`. Two different well-formed triples therefore differ on at least one carrier input. All computations with no successful input share the single overflow summary. This says nothing about equality of their source identities, proofs, failure positions or costs.

For A before B, the second block requires `x+δA` to be in its successful interval. Thus

```text
aC = max(aA, aB−δA)
bC = min(bA, bB−δA).
```

If `aC>bC`, composition is `AlwaysOverflow`; otherwise it is `([aC,bC],δA+δB)`. Every accepted input succeeds in A and then B, and every successful sequential execution satisfies both interval conditions. This proves exactness and closure: the composite input remains in the carrier and its result lies in B's output range. Sequential meaning plus canonical uniqueness proves associativity.

The identity is `([L,U],0)`. `AlwaysOverflow` is absorbing on either side because each finite effect-free block either returns a carrier value or yields the same failure. A failing prefix before an always-failing suffix still produces that common outcome. Observable effects, distinct failures or divergence would invalidate this argument's premises.

### Bounded payload still needs exact arithmetic

Write `W=U−L`. For any successful summary, both `x` and `x+δ` lie in the carrier, so `−W ≤ δ ≤ W`. Endpoints also lie in the fixed carrier. The canonical numeric payload therefore has bounded width independent of source-block length; an impossible block uses one distinguished value. On the singleton carrier `[L,L]`, the only nonoverflow summary is `([L,L],0)`.

This bound excludes provenance and stored source trees. It also does not make arbitrary host arithmetic safe. Shifted endpoints and the intermediate sum `δA+δB` require exact calculations wider than the source range, or an independently justified equivalent method. Composing from arbitrary offsets first needs exact offset handling. The prefix representation can grow with block length; incremental canonical composition can avoid retaining that growth after a block becomes impossible. Neither representation may silently use wrapping source arithmetic to calculate its guard.

### Repeat without expanding the block

Let `r` be a nonnegative integer repetition count. Zero repetitions are identity, including when the block is `AlwaysOverflow`. For positive `r`, an always-overflowing block remains so. For a successful `S=([a,b],δ)`, the successive starts are `x+kδ`, `0 ≤ k < r`. Their intersection is

```text
Ir = [a−min(0,(r−1)δ), b−max(0,(r−1)δ)],
```

with final displacement `rδ`, provided the interval is nonempty. When `δ=0`, every positive repetition has exactly S's summary. Repeating `+1;−1` therefore preserves its guarded identity, including its failure at U.

When `δ≠0`, the interval is nonempty exactly when

```text
r ≤ 1 + floor((b−a)/|δ|).
```

Compare against that cutoff before forming an enormous displacement. A larger count returns `AlwaysOverflow`; an accepted count bounds the subsequent arithmetic. This handles arbitrarily large represented counts mathematically without claiming constant-time parsing or comparison of their encodings. For a singleton successful interval with nonzero displacement, only one repetition can succeed. For a singleton carrier, every successful summary has zero displacement.

Binary powering is another implementation of associative composition. The direct formula additionally exploits translation structure. Neither supplies a speedup for arbitrary loops: reading an arbitrary offset list, establishing applicability, checking the result, storing source relationships and materializing required outputs remain work.

### Refine the observation deliberately

On input U, `+1;−1` fails at step 1 and `0;+1;−1` at step 2. Their canonical summaries coincide. To answer a first-failure query, a proposed refinement retains an ordered source/block tree with each subtree's validated summary and exact source-occurrence mapping.

At a failing concatenation, test the left subtree on the current input. If it fails, descend left. Otherwise its successful summary computes the right subtree's input, and descent continues right. At a leaf, report the corresponding source step. Correctness follows inductively from exact subtree summaries and preserved left-to-right concatenation. Shared subblocks need occurrence paths or equivalent exact mappings: one shared definition may be invoked at several source positions. A balanced tree can reduce descent depth, but its construction, source lengths and availability are prerequisites. The refinement does not reconstruct arbitrary intermediate traces or prove a full event-preserving compiler transformation.

### Let the summary establish a continuation's precondition

The same summary can answer an applicability question even when no loop is accelerated. Let a well-formed `S=([a,b],δ)` precede a consumer requiring its actual input `y` to lie in `[c,d]`, a stated interval within the carrier. The block succeeds and supplies an input satisfying this precondition exactly when

```text
x ∈ [max(a,c−δ), min(b,d−δ)].
```

This is the intersection of the block's successful-input interval with `c ≤ x+δ ≤ d`. An empty intersection means that no carrier input both succeeds and satisfies this particular continuation requirement. It does not mean the block fails on every input. An `AlwaysOverflow` block supplies no successful result to the continuation.

On `[-4,3]`, the fixed block `checked +2; checked −1` has prefix summary `(1,0,2)`, hence canonical summary `([-4,1],1)`. For a continuation requiring a nonnegative result, use `[c,d]=[0,3]`; the usable starting interval is `[-1,1]`.

| Input | Block behavior | Continuation precondition |
|---|---|---|
| 0 | Returns 1 | Established |
| −2 | Returns −1 | Refuted for that result |
| 2 | Overflows on the first addition | No result is supplied |

The middle case is successful execution with an unmet precondition. A separately valid continuation or fallback could handle that result, but the requiring consumer remains unauthorized. The last case follows the block's overflow contract; it is not a negative answer about a nonexistent output. Static knowledge or an explicit admitted runtime check could establish membership in the usable region without conflating these outcomes.

The first supplied review reports 59,040 finite comparisons of this formula. CORE9-R1 independently implements the same finite check in a [separate supplement](probes/continuation_and_witness_controls.py): all 205 canonical summaries, 36 nonempty target intervals and eight carrier inputs agree. This is not a reproduction of the reviewer's unavailable control source or a Loom acceptance claim. The algebraic intersection is the general argument; [the probe account](probes/README.md) states the execution scope.

### Evidence at its actual scope

Two supplied standalone probes implement independent finite illustrations; they are preserved under [probes](probes/README.md). The CORE9 reruns use Python 3.12.14 and reproduce the reported checks. The prefix probe enumerates 3,906 blocks over `[-4,3]` with offsets `{-2,-1,0,1,2}` and lengths zero through five: 31,248 direct/summary comparisons, 22,461 split checks, 29,791 short-block associativity checks and 21,216 repeated-block observation comparisons across 2,652 cases. Its tested powering cases use at most seven compositions.

The canonical probe enumerates 205 well-formed summaries, independently reaches all 205 through concrete blocks, and checks 42,025 ordered compositions on eight inputs each: 336,200 pointwise comparisons. It checks 8,615,125 associativity triples and 41,000 direct repetition comparisons for counts zero through 24. Both retain the failure-location counterexample. The exact execution results belong to the CORE9 review assembly. These are finite mathematical checks, not historical-program reconstructions, Loom execution, benchmarks or substitutes for the general arguments above.

## 3. Construct new vocabulary and check it modularly

A construction grammar can combine existing meaningful components. In the checked-translation miniature, an initial catalogue might contain only single offsets. A sequential constructor produces `+1;−1`, absent from that catalogue, and the summary procedure identifies its guarded identity. A reusable `UpDown(t)` template expands to `+t;−t` with exact binding and carrier assumptions. It adds a useful search expression without declaring a new trusted primitive.

Removing a required operation or composition relationship makes that candidate unavailable. Merely adding a name to an old catalogue entry does not demonstrate construction. Learning a parameterized schema can improve discovery and reuse even when all its instances were expressible by larger compositions already.

Exact expandability establishes meaning, not a requirement to materialize every expansion. For an already admitted pure, total operation f on one carrier, define

```text
B0 = f
Bk = B(k−1) followed by B(k−1), for k>0.
```

There are `k+1` shared definitions and `2^k` expanded applications. A checked composition rule can establish the next block's contract from its predecessor without expanding the whole tree. Exact references retain which definitions and contracts are used. With conditional operations, the first invocation's postcondition must discharge the second's precondition; with resource-sensitive operations, sequential usage and cleanup must compose. Matching input/output shapes alone is insufficient.

Three achievements remain distinct. Shared definitions compress description. Reusing applicable subcontracts reduces repeated justification. An additional summary/action relationship can accelerate execution. A naïve executor of Bk still invokes f `2^k` times. For the zero-displacement guarded translation, the repetition result provides a separate execution argument under its weaker observation model; it does not follow from shared storage alone.

The [sequence lesson](../../spec/drafts/specification-suite/language/structural-algorithms-and-library-contracts.md) develops a parallel construction: a compositional annotation over a retained immutable tree can maintain length, endpoints and sortedness when a new root is built. The arithmetic source tree likewise retains structure while its annotations summarize selected behavior. The common pattern is an established relationship between a source constructor and annotation composition; their mathematical and operational contracts remain different. A root annotation alone need not answer a finer query: `[1,2,4]` and `[1,3,4]` have identical length, endpoints and sortedness but different middle slices. Retained structure can supply the distinctions the summary deliberately omits.

This is a useful first learned-vocabulary interface: exact inputs and generated bindings, expansion or modular meaning relationship, retained hypotheses, and output claims. Trusted checker extensions remain a separate decision. The recovered strategy verbs Relax, Solve, Combine, ApplyTactic, CrossDomain, CheckProperty and Strengthen still require concrete semantics before becoming an adopted API. No universal IR is selected by this grammar.

## 4. Preserve enough boundary information, then justify compression

Sorted concatenation is the accessible case. Established internal sortedness plus `last(a) ≤_O first(b)` supplies the missing joining fact. Empty components have separate branches. A solver decomposition has the same question about sufficient interface information, although it need not use the same algorithm.

Take two components required to share a boundary state and additive conditional costs:

| Boundary | A | B | Compatible total |
|---|---:|---:|---:|
| red | 0 | 100 | 100 |
| blue | 1 | 0 | 1 |

A's local minimum chooses red and B's chooses blue. Retaining only those answers loses compatibility. Complete conditional tables recover blue at cost 1. Restrict A's admitted boundary to red and the answer becomes red at cost 100. A missing blue row in an incomplete search is not that same restriction: it does not prove blue impossible.

The proposed assembly contract binds the original problem, supported boundary states, local witnesses, completeness claim, compatibility relation and composition of objectives. A complete small table is the reference. Incomplete coverage can still yield a checked feasible candidate or a justified bound; global optimality needs coverage of all alternatives relevant to that claim. Correlated choices cannot be replaced by independently attainable marginals.

### A complete table still needs a sufficient boundary

Completeness of the chosen rows does not establish that their schema retains the information composition needs. Consider components exposing boundary vertices 1–4 and having distinct internal vertices. Component A consists of paths `1–u–2` and `3–v–4`; A′ consists of `1–u–3` and `2–v–4`. The surrounding component B has paths `1–r–2` and `3–s–4`. Every edge costs one, and the internal vertices `u,v,r,s` are distinct from each other and from the boundary.

Both A and A′ have apparent summary “boundary degrees `(1,1,1,1)`, two internal vertices, cost 4.” Their unions with B both contain all eight vertices with degree two and cost 8. But A with B forms two separate cycles. A′ with B forms the single Hamiltonian cycle `1–u–3–s–4–v–2–r–1`. A complete enumeration of the coarse summaries cannot recover the missing connectivity pairing.

An exact interchangeable summary therefore needs a context- and request-relative guarantee: if `σ(A)=σ(A′)`, every admitted surrounding construction B gives the same relevant answer to the specified request R. Feasibility is part of that answer when requested. A witness-producing interface additionally needs source-bound reconstruction and the requested completeness or tie guarantees; equality of optimum values is insufficient. A bound abstraction or dominance relation can instead establish its named one-sided relationship.

Retaining the boundary pairing distinguishes this example. It does not prove that pairings suffice for every routing problem. Discovering the smallest boundary account sufficient for the selected contexts is itself a useful construction problem.

### Separate strict dominance from tied witnesses

Compression becomes justified when retained distinctions cannot improve the requested result. Let C and D support the same boundaries and compatibility obligations, with `C(red)=0,C(blue)=1` and `D(red)=2,D(blue)=3`. For every compatible B with additive costs, C is cheaper pointwise, hence `min_s(C(s)+B(s)) ≤ min_s(D(s)+B(s))`. Retaining C suffices for the stated minimum-cost value and an appropriate winning witness. This differs from deleting blue because red was locally cheaper.

Here D is strictly more expensive at every boundary. It cannot contribute an optimum under the stated equal compatibility and additive composition assumptions. It can still contribute feasible suboptimal completions: deleting D conflicts with a request to enumerate all feasible completions. That is not a tied-optimum counterexample.

For the tied case, explicitly replace the costs while retaining equal compatibility:

| Boundary | C | D | B |
|---|---:|---:|---:|
| red | 0 | 0 | 0 |
| blue | 1 | 3 | 100 |

C is pointwise no worse, yet both `C/red` and `D/red` attain minimum zero. Removing D preserves the value but loses an optimal witness. If the stipulated canonical tie rule prefers `D/red`, it also loses the canonical answer. A value-preserving pruning argument consequently establishes neither all-optima completeness nor a canonical-witness contract. These are changed costs and requests, not conclusions imported into the strict fixture.

Changed feasibility, resource trade-offs or observations can invalidate either comparison. Several interpretations may also provide global lower bounds for the same minimization problem: taking their maximum retains each bound, whereas addition needs a separate decomposition argument. Branch-local bounds stay conditional. The retained `TARGET-CHECK-008` and `SORT-KNOW-002–004` boundaries receive these claims without implementing a general solver.

### Certified enclosures can settle an exact choice

Exact pruning need not evaluate every cost exactly. Suppose the mathematical costs share the same compatibility and additive composition contract, and admitted evidence establishes finite enclosures

```text
ℓC(s) ≤ C(s) ≤ uC(s)
ℓD(s) ≤ D(s) ≤ uD(s).
```

If `uC(s) ≤ ℓD(s)` at every relevant boundary, then `C(s) ≤ D(s)` exactly. Adding the same surrounding cost B preserves that comparison, so the preceding minimum-value argument applies. Strict separation at every boundary supports the strict case.

| Boundary | Certified C enclosure | Certified D enclosure |
|---|---|---|
| red | [0,1] | [2,3] |
| blue | [1,2] | [3,4] |

Every choice of actual values satisfying these bounds makes C strictly cheaper. The intervals may bound nonrational mathematical costs; their use here does not change Loom's numeric defaults or authorize inexact machine arithmetic in a proof.

For an overlapping control, replace only C's red enclosure by `[0,3]` and D's red enclosure by `[2,4]`. The current bounds do not decide red dominance. This does not refute it. If further admitted checking tightens C's same red cost to `[0,1]`, the comparison becomes established. Precision acquisition can target the obstructing bound; it need not compute every quantity to a preset precision. No promise is made that refinement always terminates with a decision.

More precision is not the only response to overlap. For a separate illustrative
case, suppose admitted relationships establish `0≤t≤3`, `C=t` and `D=t+1`.
The marginal enclosures `C∈[0,3]` and `D∈[1,4]` overlap, but `D−C=1` establishes
`C<D` exactly without narrowing either marginal interval. The enclosure-separation
test alone is inconclusive; retaining the established relation answers the
question. An empirical correlation suggesting that relation supplies no exact
dominance permission.

For boundary costs, establish the relation at every relevant state and preserve
the same compatibility/additive-composition assumptions. A proof opportunity may
therefore be “refine this enclosure” or “establish this relation.” Interval
separation remains an inexpensive sufficient route; no mandatory relational
solver or promise of eventual decision is introduced. This is a mathematical
deduction from stated relationships, not an additional executed probe.

Heuristic estimates guide policy. Certified enclosures can establish an exact inequality. An approximate-answer contract separately permits its stated error or deviation. Empirical timing ranges are not certified bounds merely because they are written as intervals, and an unresolved comparison cannot silently widen the caller's tolerance. Non-strict enclosures retain the tied-witness limitations above.

Rocq's [Interval package](https://coqinterval.gitlabpages.inria.fr/) provides a
concrete precedent: `interval_intro` introduces proved enclosure inequalities
into a proof context. This supports the pattern of acquiring justified bounds
for a particular decision; it does not select a Loom numeric representation,
import that checker or promise that every comparison becomes decidable.

### Construct a smaller problem with an explicit expansion

A metric's separation property is not needed by every useful method. A theorem whose hypotheses require only pseudometric properties can operate directly on the original vertices. Another method may benefit from a smaller quotient, but that changes the carrier and needs an explicit result relationship.

Stipulate a finite nonempty vertex set V, a complete undirected tour problem, and finite exact distances that are nonnegative, symmetric, zero on the diagonal, and satisfy the triangle inequality. There are no additional vertex-specific constraints, forbidden edges, visit-order restrictions or service costs. Every original vertex must still be visited exactly once in a cyclic order, with a return to its start. For one vertex this convention gives cost zero; for two it traverses the connecting distance twice.

Define `x ~ y` precisely when `d(x,y)=0`. Reflexivity and symmetry follow from the premises; transitivity follows from `d(x,z) ≤ d(x,y)+d(y,z)=0` and nonnegativity. If `x~y`, triangle inequality in both directions gives `d(x,z)=d(y,z)` for every z. Thus the quotient distance is representative-independent, and distinct classes have strictly positive distance. The quotient is a metric on the zero-distance classes. Constructing it requires its own exact equality and distance authority; numerical closeness is not this equivalence.

Mathlib's [metric-space development](https://leanprover-community.github.io/mathlib4_docs/Mathlib/Topology/MetricSpace/Basic.html)
includes distance-congruence results and a metric instance on the separation
quotient. That is an existing mathematical foundation, not an imported Loom
adapter or a theorem establishing this tour reduction automatically.

For a quotient tour, expand each class into a consecutive block containing all its original vertices. Internal edges cost zero; between-class distances do not depend on the chosen endpoint representatives. The expanded original tour visits every required vertex and has the same cost.

Conversely, an original tour induces a cyclic list of classes that can repeat. Retain one occurrence of each class and shortcut omitted visits. Repeated triangle inequalities show that the resulting quotient tour costs no more. Completeness permits the shortcut edges. These directions give both inequalities and therefore

```text
OPT_original = OPT_quotient.
```

A quotient with one class has optimum zero; one with two classes has cyclic visit-and-return cost twice their distance. An adapter handles these base cases explicitly rather than passing a malformed small instance to a solver requiring at least three vertices. Finite nonempty tour sets ensure minima exist under the stipulated convention.

Expansion therefore returns an appropriate original tour, optimal when the quotient tour is optimal. The construction is not a cost-preserving bijection on every original tour, and it does not enumerate all original optima or determine their canonical ordering. To see the lost witnesses, place source vertices `0,1,2,3` at line positions `0,1,2,1`, with absolute-distance costs. The tour `0→1→2→3→0` has cost 4 and is optimal: its two arcs between positions 0 and 2 each cost at least 2. Vertices 1 and 3 are equivalent but nonconsecutive in that tour. Consecutive-class expansion cannot produce this witness. It also cannot satisfy a stipulated canonical rule selecting that original tour without a stronger reconstruction procedure.

This is an optimum-preserving reduction for the stated problem, not a repair of a metric label by silently merging required vertices. Time windows, capacity, vertex-dependent costs or an all-optima request can change the required theorem. Direct pseudometric methods and checked quotient/expansion remain complementary alternatives.

The same assumptions expose a reporting boundary. If every distance is zero, both candidate cost C and OPT are zero, so ordinary `C/OPT` is undefined. Costs and absolute regret remain meaningful; a ratio needs an explicit inapplicability result or a named reporting convention, never a claim that the convention equals `0/0`. The approximation inequality `C ≤ α·OPT` remains meaningful and requires C=0 when OPT=0. The bounded [admission audit](../loomlab/01_representation_graph.md) confirms that current finite-metric enrichment already enforces separation; [reporting paths](../loomlab/03_metrics_and_experiments.md) have different zero-optimum behavior. This proposed reduction changes neither and adopts no reporting policy.

Metric properties and zero-optimum reporting also leave independent operational
numeric questions. The [inherited source ledger](../loomlab/inherited-numeric-domain-findings.md)
records the exhaustive-oracle overflow assertion and MST maximum-edge sentinel,
without claiming selected-corpus failures or running Rust reproductions. The
[extended-cost design alternative](consumer-relative-abstractions-and-plans.md#8-costs-presence-and-representation)
separates finite quantity, infinity, absence and physical representation; it is
not a source-repair or reporting-policy decision.

## 5. Let a repair counterexample improve the abstraction

Consider three candidate decision bits `(x₁,x₂,x₃)`. A valid final assignment has even parity and preserves every protected bit from its input. The mathematical constraints remain fixed; the mutable items are candidate choices.

Without protection, odd parity can be repaired by flipping bit 1. Thus `100 → 000`, and `111 → 011`, both produce even parity. A parity-only abstraction can propose the same action for all odd inputs; each application can first be checked independently.

Now protect bit 1 for input `010`. The old proposal yields `110`, whose parity is even but whose protected bit changed. It fails the full repair contract. Refine the abstraction to retain parity and the permitted flip positions. The revised schema leaves even inputs unchanged and, on an odd input with at least one unprotected bit, flips the lowest-numbered unprotected bit. It repairs `010 → 000` and `111 → 101` when bit 1 is protected.

The restricted class argument is explicit: one bit flip toggles parity; selecting an unprotected position preserves all protected values. The odd/all-protected case has no allowed repair in this stipulated model; merely failing to find a repair in a larger problem would not establish impossibility. No claim of minimum weighted repair follows from the feasibility argument.

Proposal reuse with per-instance checking is already useful before a class theorem. A separately admitted abstraction/action correspondence can later justify class-level transport. The counterexample supplies a missing applicability feature rather than a reason to reject all repair. A learned constructor can expose this conditional schema to later search; evaluating and grouping it must preserve the distinctions the consumer observes.

The ledger's Schism example makes that last point with identity and squaring: they agree on `{0,1}`, but input 2 separates them. Observational agreement on the old corpus is not contextual equivalence. Retain the distinguishing input, revise the grouping and evaluate it elsewhere. If execution first collapses both candidates through the same lossy string, it cannot validate the lost distinction. `AtomicModel::interpret_generator` remains an exact historical source-recovery lead, not a confirmed ready evaluator. These mechanisms develop ledger §§15.4 and 23.1 without adopting the old coding-theory analogies.

### Discover an exact finite abstraction

The constructive next step is to learn what information an interface must remember. Fix a completely specified finite nonempty state set X, a fixed finite collection of deterministic total actions `Ta:X→X`, and a total observation function O with exact, decidable equality of its finite image. The admitted action list, all transition rows, state identities and observations are complete inputs, not samples from traces. Partial actions, nondeterminism, effects and unbounded states need different contracts.

Start with partition q₀ grouping states by equal observations. In each refinement round, replace a state's class by the key consisting of its current class and the ordered vector of successor classes `(q(Ta(x)))a`. Equal keys stay together; unequal keys split. Compare partitions rather than accidental numeric class labels. Refinement never merges classes and can strictly increase their number at most `|X|−|q₀(X)|` times, so it reaches stability.

The stable partition satisfies

```text
q(x)=q(y) implies O(x)=O(y)
                  and q(Ta(x))=q(Ta(y)) for every admitted action a.
```

It therefore defines a deterministic abstract action on each class. Induction on word length proves equal observations after every finite word over the selected action alphabet. This is also the coarsest stable refinement of the observation partition: any observation-respecting stable equivalence stays inside every successive split, by induction. Minimality is relative to these complete actions and observations, not arbitrary future uses of a state.

For X=`{0,…,7}`, observe parity and initially admit only `inc(x)=(x+1) mod 8`. Even and odd are stable classes; the abstract action toggles them. This interface can forget the exact state. Now extend the action profile with total integer halving `half(x)=floor(x/2)`. States 0 and 2 share initial parity, but halving produces 0 and 1. Parity after repeated halving reveals each of the three bits; all distinct states become distinguishable, leaving eight singleton classes.

The old two-class abstraction remains correct for the increment-only profile. It is insufficient for the enlarged action set. A checked package consequently identifies the concrete state universe, observations, action versions, abstract transition table, partition and preservation argument. MG can retain its reusable construction; SSG can admit that exact environment; PSG can rely on a particular application. No new global graph is required.

Trace-driven candidates and counterexamples can guide a larger search, but observed agreement does not certify stability over unobserved transitions. The bounded complete construction supplies a reference relationship and a positive discovery result: a smaller representation can make later reasoning cheaper, while a changed consumer can show why more information is necessary.

## 6. Make explanations and experiments useful before autonomous synthesis

Compilation produces its authorized artifact or diagnostic. Explanation identifies the exact missing condition or unattractive cost. Exploration constructs and checks candidates. An Observatory compares mechanisms and interventions under a stated research objective. They can share services without making synthesis part of ordinary compilation.

Existing LoomLab documents already provide substantial structure: [grounded scope](../loomlab/00_grounded_scope.md), [representation graphs](../loomlab/01_representation_graph.md), [evidence and trust](../loomlab/02_evidence_and_trust.md), [controlled measurements](../loomlab/03_metrics_and_experiments.md), [atomic execution](../loomlab/04_atomic_metric_executor.md) and [edge knowledge/action metrics](../loomlab/05_edge_knowledge_and_action_metrics.md). They distinguish complete problems from views, require appropriate relationship evidence, retain acquisition work, and separate deployable observations from oracle-only evaluation. The atomic reference recomputes admissible actions and validates transitions; its bounded single-trajectory scope does not imply an implemented general frontier. Historical reports keep their recorded scope.

### A bounded proof-opportunity frontier

Fix a finite candidate pool partitioned into independent groups, at most one choice per group, fixed exact additive scores to maximize, and a zero-score no-change option. Let Gᵢ contain established eligible choices and Nᵢ all choices not established ineligible. With sound statuses, actual eligible choices lie within Nᵢ. Define

```text
L = Σᵢ max({0} ∪ {score(t): t∈Gᵢ})
U = Σᵢ max({0} ∪ {score(t): t∈Nᵢ}).
```

The checked choices achieve L, and the eligible optimum within this pool cannot exceed U. With checked scores 8 and 4 in two groups and an unresolved score 10 in the second, the interval is `[12,18]`. Refuting a preferred score-12 candidate in a group permits backfill by its checked score-8 alternative. An unresolved candidate remains an opportunity, not an invalid choice.

Interacting edits or nonadditive gains remove the premises of this sum. Nor does U cover undiscovered candidates or measured speedups. Shared prerequisites can amortize proof work, but their consequences are not automatically additive benefits. A valid relaxation could supply another bound through its own argument.

### Compare the work that a policy causes

Freeze one validated mechanism, then compare a useful sensor, a constant/uninformative control, and the baseline under matched total work. Include representation acquisition, observations, decision work, candidate checks and failures. Keep discovery data, adversarial refinement and held-out evaluation distinct; oracle-only labels and generator-family provenance cannot become deployable policy inputs. A historical policy rejection does not reject the Observatory's purpose.

Retain the target's four applicable ledgers: logical content, retained/temporary/peak storage, executed work and charged budget. Bk can have a small shared description, a large expansion, modular checking work and expensive execution; these quantities differ. A conservative charge is not measured work, and unavailable measurement is not zero. Sensor benefit must survive its acquisition cost and comparison with fair reuse by the baseline. DiffEqAnalyst/Elevator-style controllers remain later alternatives for allocating computation, not replacements adopted for object-level algorithms.

## 7. Where the nine families now stand

This compact disposition uses the priorities' family numbering; it is not a serial implementation schedule. Chapter references below refer to the model, staging and algorithm lessons linked in §1 and their compiler companions.

| Family and positive capability | Existing coverage and current home | Missing contract; next discriminator and implementation trigger |
|---|---|---|
| P1: explicit, recognized or constructed applicability | `TARGET-ALG-001–003`, `SORT-MAP-001–003`; model lesson and §3 | Exact constructor/recognizer result and residual obligations; construct an absent combination and remove its bridge; select one real candidate consumer |
| P2: useful retained nonexecutable mathematics | `TARGET-ALG-002`, `TARGET-MG-001–007`; model query, graph draft | Lossless retained terms and scoped exchanges; preserve an opaque residual and answer a supported query; first import/serialization consumer |
| P3: algorithm-bearing libraries and summaries | `TARGET-FN-006`, `TARGET-STDLIB-001`; algorithm pair and §§2–3 | Hypothesis/oracle-to-realization and summary/action contracts; AND versus NAND and guarded cancellation; first admitted library/transform vertical |
| P4: static or runtime-established applicability | `TARGET-ALG-004`, `SORT-PIPE-003–004`, G-01–04; staging pair | Consumer-specific branch/reuse lifecycle; sufficient-recognizer refusal on sorted input and changed-order control; first selected checked interface |
| P5: justified optimization and intentional editing | `TARGET-CHECK-008`, `TARGET-REUSE-001–003`, operative D08/D09 minimum; compiler algorithm chapter and compositional annotations | Complete support, requested relation and accepted-root handoff; full-rescan newly enabled match and persistent property update; affected transform/dependency API |
| P6: conditional composition and compression | `SORT-KNOW-002–004`; concatenation and §4 | Sufficient boundary schema, coverage and request-sensitive pruning; connectivity pairing, strict/tied dominance and certified enclosures; complete finite assembly before compression |
| P7: relational APIs and lawful views | Carrier/AVS/model/realization ingredients; algorithm pair | Exact relation operations and view/lifetime interface; multiplicity, reverse-index and empty-slice controls; selected library vertical, with W7 collection scope retained |
| P8: reusable repair and refined vocabulary | Private-candidate/fixed-instance boundaries; §§3/5 | Restricted abstraction/action semantics; protection counterexample and stable finite partition construction; bounded interpreter/repair experiment |
| P9: useful explanations and measured research | `TARGET-COST-001–002`, reuse and existing LoomLab; §6 | Exact opportunity and acquisition interfaces; finite score bound then interaction/control costs; independently scoped fixed-mechanism experiment |

Every family has design-capture value now. Runtime implementation follows its consumer and evidence, not its row number. The exact local-static W2 identity/algebra/generic dependencies remain; global lookup, runtime dictionaries and broad research engines are separate capabilities. A future possibility becomes a current blocker only through a demonstrated incompatibility and an owning decision.

## 8. Six decisions with bounded alternatives

| Interface question | Starting position | Alternative and deciding evidence |
|---|---|---|
| Residual mathematics | Reuse suitable exact bound semantic terms | Scoped adapter or new representation if an actual supported-fragment round trip loses information |
| Runtime-established properties | Branch-local fact when the consumer needs only that scope; no mandatory token | Reusable wrapper/value contract when a later consumer needs persistent authority; check input, relation, state, lifetime and observations |
| Session cooperation | Pinned environment plus private/session workspace and explicit checked export | Package/workspace granularity chosen by concrete exchange; no silent widening of resolution scope |
| Semantic changes | Share subjects, support, requested relation and publication responsibilities | Phase-specific products or a shared envelope where a demonstrated handoff benefits; no universal acceptance relation |
| Boundary results | Complete small reference representation, followed by justified sufficient information | Explicit tables or symbolic constraints; decide through coverage, request-sensitive pruning and measured state growth |
| Library construction | Exact operation/hypothesis/realization links and modular composition | Packaging and admitted extension protocol after a useful example; exact expansion need not become compulsory materialization |

The [MG/SSG/PSG draft](../../spec/drafts/LOOM_MG_SSG_PSG_ARCHITECTURE_v0.1-draft.1.md) remains the sole graph proposal. MG is the reusable corpus, SSG the pinned available environment, and PSG the program's selected commitments. Workspaces do not become a fourth authority tier. Publishing a useful result locally or globally requires its owning checked extension; loading an already available proof body does not change the environment.

These choices do not close the existing [erasure allocation](../../adr/002-selected-f05-erasure-allocation.md), [public outcome](../../adr/003-public-outcome-information.md) or [application-order](../../adr/004-application-evaluation-order.md) decisions. The [D08/D09 owner selection](../../audits/LOOM_OWNER_ADOPTION_DECISION_v0.4.0-draft.5.md) retains its operative migration minimum without establishing current implementation facts. A new ADR is useful when alternatives change a named contract, not merely because a research question exists.

## 9. Retained horizons and evidence limits

Refinable reals, transported/projective costs, restricted extraction, selected foreign fragments/ATLAS, multiple semantic views and hardware/AOT realization remain a watchlist. Potential-transformed costs can preserve a closed-tour total or fixed-endpoint offset without preserving every ratio or variable-endpoint choice. Foreign import needs a stated supported fragment; semantic views do not require three source languages. Hardware work retains future resource/control obligations without becoming a CORE9 prerequisite.

This companion develops selected ledger reconstructions and the supplied reviews. The original CORE9 finite reruns above remain tied to their recorded receipts. CORE9-R1 reruns the unchanged supplied [constructive controls](probes/constructive_controls.py) and matches its parsed reported results: annotation composition and persistent update, boundary connectivity, stable partitions with two and eight classes, certified enclosure dominance, and 195 duplicated-point TSP instances checking quotient equality, expansion and shortcutting. The separate supplement checks continuation intersections, strict/tied witnesses, a preserving as well as breaking update, and enclosure refinement. The [probe account](probes/README.md) gives every finite denominator and separates historical from fresh runs. These are not compiler tests, Loom case executions, benchmark results or general proof substitutes.

The [verified finger-tree development](https://isa-afp.org/entries/Finger-Trees.html),
Mathlib separation quotient and Rocq interval bounds provide specific precedents.
Their cited documentation was checked for these narrow claims in CORE9-R1;
their implementations and proof libraries were not executed here. They motivate
checking existing algorithms and contracts before selecting new machinery and
do not establish imported Loom support. Other historical probes and external
papers have not been rerun or independently reverified in this writing task.

Future recovery should follow exact producer/interpreter and accepted-result consumers rather than infer readiness from a historical name. The resulting ambition is concrete: discover which mathematics a consumer needs, justify a smaller account when possible, and reuse that account across construction, checking, editing and execution. Documentary completion preserves the existing implementation, adoption and disclosure boundaries.
