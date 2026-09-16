# Structural dispatch, boundary certificates and refinable reals

Draft13 research companion, 2026-09-13. This document integrates proposed
research into the existing specification-suite explanations and development
roadmap. It is not an adopted semantic amendment, a compiler service, a new
profile or a completed experiment. Existing rule blocks, PCG/MG/SSG/PSG roles,
source identity, authority, definedness, usage and implementation status remain
unchanged.

The exact predecessor archive SHA-256
`a13d4d423a405f5bf4a8800307d82ee49633ec0e9e9a7765f5d669af54ab6f6b`
was accepted only as a bounded informative Draft13 integration (with EI18
accepted only for its delivered regression increment). This follow-through
incorporates the two reviews' documentary corrections; that acceptance does not
transfer to these new bytes, adopt a semantic change, or establish compiler
status.

The source record is the full [Draft13 recovery ledger](LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.13.md),
with its three additions reports: [Rosalind, Joanna and early ESF](LOOM_ROSALIND_JOANNA_ESF_RECOVERY_2026-09-12.md),
[Gosper Real](LOOM_GOSPER_REAL_RECOVERY_2026-09-13.md), and
[algebraic recognition and boundary models](LOOM_ALGEBRAIC_RECOGNITION_AND_BOUNDARY_RECOVERY_2026-09-13.md).
They are historical recovery and proposed construction, not current Loom
implementation evidence. Their source-reported 22- and 14-group results keep
their reported scope; unavailable linked ZIP controls were not supplied or
rerun for this integration. No historical Rust, Loom, Lean, SNF, LP, Gosper or
branch-and-bound program is claimed executed here.

Two Draft10 branches have colliding RC-503–RC-506 labels. Unqualified labels in
this companion use the continued main branch. Alternate meanings remain
qualified as `D10-P:RC-503` through `D10-P:RC-506`; the identities are never
merged merely because their topics overlap.

## 1. One constructive path, with separate obligations

The common direction is simple: recognize useful structure, check why it
applies, convert or retain the representation needed by an algorithm, and serve
a real consumer. Each arrow has its own result:

```text
exact subject and requested result
    -> proposed structural witness
    -> applicability check
    -> checked representation or retained decomposition
    -> independently specified algorithm
    -> value/bound/witness reconstruction for the original subject
```

This is not a universal IR or another compiler pipeline. A fixed finite
catalogue can exercise the entire path without Mathlib import, automatic
polymorphism synthesis, or a global research controller. Later imported
mathematics may supply one applicability theorem through the existing
interpretation boundary; it does not replace conversion, executable realization
or result correspondence.

Representation-sensitive tractability is central. A closure theorem about a
succinct relation-building recipe does not promise that eagerly materializing
its relation table is cheap. Track at least discovery, certificate checking,
conversion or materialization, solving, witness reconstruction, retained
memory, and arithmetic bit cost separately. A primitive-positive recipe can
keep existential auxiliaries for a solver that accepts them, or use a checked
decomposition, instead of eliminating every variable into an exponentially
large table. Conversely, a theorem name does not make a solver accept a
representation it cannot consume. Start with finite explicit relations and a
small converter whose output is checked against those relations.

The existing architecture already has suitable homes. Reusable mathematics
and checked construction facts can remain MG material; the SSG fixes which
versions and policies are available; the PSG records the exact program-local
commitments; PCG artifacts retain source-bound program and callable structure.
Temporary search plans, case trees and refinement choices do not become a new
authority tier. Cache payload sharing is not semantic equality, publication or
usage permission.

## 2. Certified structural dispatch and complete coverage

On Booleans, the implication relation `{00,01,11}` is preserved by coordinatewise
majority and has the 2-CNF description `not x or y`. The even-parity relation
`x xor y xor z = 0` is instead preserved by ternary minority/XOR. It is not
majority-closed: the majority of `000`, `011` and `101` is `001`. These examples
show why dispatch binds an exact operation and all relations in the selected
template. “Each relation has some favorable operation” is not a common witness.
The empty relation, singleton pins, equality, disjunction and optimization also
keep their own premises; vacuous preservation must not turn false into true,
and arbitrary disjunction need not preserve the selected closure.

A first converter can therefore recognize one of two finite cases and feed a
real independent consumer: implication-graph 2-SAT for a majority/bijunctive
case, or row reduction over GF(2) for an affine case. Over the declared finite
domain, the conjunction of the emitted clauses or equations must hold exactly
for the original relation's tuples, including the empty case. Checking that
each clause follows from the relation alone is insufficient: an empty
conjunction would pass that one-way test and admit every tuple. With auxiliary
variables, compare the existential projection and retain the reconstruction map.
It records operation identity, conversion size, source/result relationship and
witness reconstruction. Generic propagation is not advertised as a solver for
every tractable template. Cost-bearing optimization is a separate route; a
decision polymorphism does not optimize arbitrary added weights.

Counting needs an additional projection check even when satisfiability is
preserved. Over the finite Boolean domains `x,y in {0,1}`, let
`R(x) iff exists y. x=0`. The public relation has the single solution `x=0`,
whereas the auxiliary formula has the two extended witnesses `(0,0)` and
`(0,1)`. Branches fixing `y=0` and `y=1` are disjoint as extended states but
overlap after projection to the counted subject `x`. A counting consumer must
therefore state the finite counted variables and complete feasible domain, then
use projected counting, an explicit multiplicity correction, or a
representation with unique witnesses. Ordinary model counting of a retained
auxiliary formula is not automatically the count of the original relation.

When the whole instance lacks one recognized structure, RC-522 supplies a
complete case decomposition. Internal decisions cover all admitted values;
each leaf is a checked contradiction, an exactly related residual with an
applicable specialized solver, or an exact general fallback. Finding a small
backdoor is different from checking a supplied one. The combination rule follows
the consumer:

- SAT needs one covered branch with a reconstructible valid witness.
- UNSAT needs failure coverage for every branch.
- exact optimality needs a feasible upper witness and lower coverage of every
  remaining branch; one optimum and all optima use different tie rules.
- counting needs disjoint branches or an explicit multiplicity correction.

Residual sharing can save work only when its key binds fixed assignments,
variable and objective maps, costs and reconstruction. Matching residual text
alone can merge different questions. An adaptive case tree is a useful checked
certificate without being relabeled a fixed strong backdoor.

Modular rows provide a second small service. A row `y`, modulus `m`, and exact
integer system `Ax=b` refute integer feasibility when `y^T A = 0 (mod m)` but
`y^T b != 0 (mod m)`. Composite moduli matter: `4x=2` has no contradiction
modulo 2 but does modulo 4. The certificate's transformed row and right-hand
side binding are the explanation; invariant factors alone do not refute this
particular input. Passing such a check proves neither Boolean feasibility nor
connectivity.

Finite-control summaries give a complementary positive route. For a fixed
finite state set `Q` and compositional summary monoid `M`, a block may store
`S: Q -> Q x M`. Composition feeds the first block's exiting state into the
second before combining summaries. The entering-state row is essential. A
grammar can derive these tables without expanding a deep word, then compare
small depths with explicit expansion. A branch on an unbounded accumulator is
outside this finite table unless a checked guard, finite abstraction or exact
fallback covers it. Succinct grammar depth, table construction, retained
arithmetic and requested output size remain different costs.

## 3. Boundary certificates are a family, not one method

All boundary methods replace an interior only relative to a consumer. Their
certificates are not interchangeable:

| Boundary method | What it can preserve | What must travel with it |
|---|---|---|
| Schur/Kron elimination | Selected quadratic boundary energy or response | Loads, constant term, solve/positivity evidence and interior reconstruction when requested |
| Strong lumping | Class-level stochastic dynamics | Partition, class mass, observations/rewards and policy restrictions; approximate claims name horizon and marginals |
| Finite combinatorial table | Feasibility, conditional cost and selected witnesses | Complete boundary domain, compatibility, offsets, reconstruction, multiplicity and tie policy |

The Schur service should check solves such as `DX=C^T` and `Dr=f_I`, not require
a literal stored inverse. A square-completion identity can establish both the
boundary value and reconstructed interior. A residual plus a certified positive
spectral lower bound yields an enclosure; a visually small residual alone does
not. Eliminating vertices can create dense fill-in or a certificate larger than
the original sparse structure, so state count is not the sole size measure.

Strong lumping instead checks `PC=CQ`. It preserves the pushed-forward class
process under its stated conditions, not electrical response. Class mass must
survive: merging two concrete states and one singleton does not make the two
classes uniformly weighted. Approximate lumping can bound selected marginal
distributions through a declared horizon. It does not establish exact path
processes, hidden-state policies or every observation. A policy that sees the
concrete representative can invalidate a quotient that was sound for class-only
policies.

The marginal bound has a direct reward consequence under explicit restrictions.
Fix a finite class set, an exact pushed-forward initial distribution, and a
finite horizon `T`. If the true and quotient class marginals at time `t` have
total-variation distance `delta_t`, and the class-observable reward
`r_t:C->[m_t,M_t]` is the same bounded function in both models, then

    |E_true r_t - E_quotient r_t| <= (M_t-m_t) delta_t.

Consequently an additive horizon reward differs by at most
`sum_{t=0}^{T-1} (M_t-m_t) delta_t`; the existing
`delta_t <= min(1,t epsilon)` may be substituted when its transition premises
hold. If the represented reward has a separate uniform pointwise error
`eta_t`, add `sum eta_t` rather than hiding it in transition error. A controlled
claim additionally requires every relevant action kernel and the selected
policy to respect the class observation. Hidden-state policies and
path-dependent rewards are outside this marginal theorem unless a stronger
correspondence (or an adequate finite state augmentation) is checked.

For a finite, nonempty boundary domain, a uniform compatible bound
`|C(b)-C_hat(b)| <= epsilon` gives optimum-value error at most `epsilon` and
regret at most `2 epsilon` for a surrogate minimizer. This requires the same
feasibility domain and preserved infeasibility pattern; average fit is not
enough. Per-candidate intervals are often sharper, but a feasible upper witness
and a lower bound covering the unenumerated remainder are both necessary. A
relaxed candidate is not an upper witness merely because its displayed cost is
small. Relative error near zero requires a selected nonzero denominator premise
or an explicitly requested absolute fallback; it never invents totality.

The same finite, complete-domain premise sometimes certifies an exact discrete
decision before the costs themselves are exact. If `b_hat` is a surrogate
minimizer and every other feasible `b` satisfies
`F_hat(b)-F_hat(b_hat)>2 epsilon`, then `b_hat` is the exact unique minimizer of
`F`. Equivalently, complete certified enclosures
`F(b) in [l_b,u_b]` establish the exact unique winner when
`u_b_hat < l_b` for every competitor. A singleton domain is unique trivially.
The strictness is necessary: with `epsilon=1`, surrogate costs `(0,2)` and true
costs `(1,1)` satisfy the uniform error bound and have margin exactly
`2 epsilon`, yet the true result is tied.
Overlapping intervals are only inconclusive: they do not certify a tie, so
all-optima and tie-sensitive consumers still need equality evidence and complete
candidate coverage.

Structural modeling error, numerical enclosure error and solver suboptimality
remain distinct. Compatible pointwise errors can sometimes be added, but finer
numeric precision cannot recover an omitted boundary state or constraint. An
exact request is never silently downgraded. Parallel and sequential reduction
paths should be checked against one receiving boundary query and reconstruction
contract; comparing only matrix dimensions, node counts or intermediate bytes
does not establish equal usefulness.

## 4. Refinable Real observations serve decisions

`TARGET-CORE-005` already keeps continued-fraction `Real` as an explicit deferred
language target, and the roadmap keeps `W7-REAL` dependent on `W5-RAT`. Draft13
does not demote that target to research-only prose or change its dependency.
The Collins-style observation protocol, shared DAG realization and standalone
experiments below are proposals for making the selected direction sound and
useful; they are not current implementation.

The semantic subject is an exact real denotation. Continued-fraction prefixes,
rational enclosures and work receipts are observations of it. After a CF digit
is committed, the residual coordinate changes by a fractional-linear map, so
raw tail intervals need not nest. Monotonicity is checked after transporting
each prefix and tail interval back to a whole-real enclosure, with orientation,
open or closed endpoints and possible poles handled correctly.

A deliberately small first kernel can cover nonempty closed rational intervals.
For `M(t)=(a t+b)/(c t+d)` and `[l,u]` with `l<=u`, exact rational endpoint
denominators of the same nonzero sign certify that the denominator has no zero
on the interval. Evaluating both endpoints and ordering the results gives a
whole-value enclosure, with exact width

    |M(u)-M(l)| = |a d-b c| (u-l) / |(c l+d)(c u+d)|.

For `M(t)=1+1/t` on `[5/3,5/2]`, this yields `[7/5,8/5]` with width `1/5`.
For `M(t)=1/t` on `[-1,1]`, endpoint evaluation alone would be unsound and the
denominator check rejects the enclosure. This closed-interval rule is explicitly
incomplete for richer topology. For example, `1/(1-t)` is defined on `[0,1)`
although its excluded endpoint is a pole; the first kernel reports **not
established by this enclosure rule**, not mathematical undefinedness. An
included endpoint pole is genuine domain failure. A general observation
contract must carry lower/upper inclusion bits, orientation and unbounded-image
possibilities rather than silently closing every interval. It must also reject
an empty topological domain: when `l=u`, only inclusion of that one point is
nonempty.

Consumers should request what they need: absolute error, a relative error under
its premise, sign, order, floor, an exact digit prefix, or a separately justified
equality. `sqrt(2) * sqrt(2)` is the key control: ordinary Gosper ingestion can
stall forever at a digit boundary while rational whole-result enclosures keep
tightening. Equality, floor at an integer boundary and an exact next digit can
remain undecided even when approximation is productive. Division additionally
has a nonzero domain obligation. Mathematical undefinedness, an undetermined
predicate and resource interruption are three different outcomes.

Overlapping intervals mean only that this interval-separation test is
inconclusive. A symbolic identity, dominance proof or exact algebraic witness
may still decide the consumer. For a shared expression `x-x`, independently
justified symbolic cancellation can establish zero while interval subtraction
remains wide. The shared subject and correlation are essential; two unrelated
producers with overlapping intervals do not acquire that identity.

Different sound refinement policies need not emit identical intervals, visit
the same search nodes or prune at the same time. Compare fixed subject, sound
observations, selected productivity/fairness premises, requested result
guarantee, interruption behavior and recorded work. One-optimum search may prune
a proven tie against an incumbent; all-optima enumeration may not. Deterministic
replay is a separate contract for one fixed policy and environment.

An immutable expression DAG can share exact producers and their resumable state
across consumers. Finer cache contents never change the subject. Eviction and
recomputation retain the same mathematical subject and fixed resource/status
rules, but a cold run may exhaust an allowance that a warm run meets. Agreement
of successful answers does not promise identical bounded-run outcomes; test
interruption separately and compare completed answers at sufficient allowance.
A cache hit is neither an
extensional-real equality proof nor permission to duplicate an owned producer.
Keys bind the exact expression and producer context, not merely a current
interval. Coefficients and interval endpoints require arbitrary precision for
an unrestricted numeric model. Operational resource counters may remain checked
and bounded, with explicit interruption; any mathematical cost estimate must
separately state its numeric domain. Silently using bounded Loom `Int` or
`Rational` for an unrestricted mathematical payload would change that contract.
This reference carrier does not adopt a new Loom foundational carrier.

Sound emitted evidence also does not guarantee a fair or productive scheduler.
Inside bihomographic refinement, a policy may choose which input to refine, but
it cannot starve an input required by the stated productivity argument. The same
separation applies when branch-and-bound chooses numeric refinement, a stronger
structural bound or branching: the policy buys information; the checker validates
each consequent prune and final guarantee.

## 5. A consumer-directed refinement frontier

A check that lacks sufficient evidence should name the missing distinction
rather than report false. A genuine checked counterexample can still refute its
exact claim. The existing evidence-portfolio and controller ideas suffice to
route optional next actions:

| Missing evidence | Useful next action | What it cannot repair |
|---|---|---|
| Numeric separation | Refine a Real, improve a solve enclosure, or use symbolic comparison | Missing feasibility states or constraints |
| Structural coverage | Enlarge a boundary, split a residual, or use an exact fallback | Unjustified numeric equality |
| Witness/reconstruction | Retain a producer map or build a feasible original witness | A lower bound alone |
| Domain/authority | Establish the nonzero/domain premise or exact subject/evidence binding | Resource interruption by assertion |

An undetermined predicate retains its resumable valid observations. It never
becomes false or equal because a budget expired. Heuristics may rank these next
actions, and a learned policy can be compared with a simple fair policy, but no
new mandatory compiler service follows.

The other Draft11 constructions remain visible as optional experiments:
rational graph resolvents and symmetry-respecting views (RC-512/513), factored
polynomial feature lifts (RC-514), guarded structural patch composition
(RC-515), and semantic-class mass accounting (RC-516). Graph resolvent, sheaf
compatibility and stochastic lumping answer different questions. Writer/effect
encodings, attention variants, galaxy views, archive links and proof-versus-
publication records remain library or Observatory leads, not current compiler
prerequisites.

## 6. RC-507–RC-525 routes and first useful experiments

All statuses below are documentary proposals pending review. “Target route”
names an existing eventual destination, not implementation or gate completion.

| Record | Route and first useful experiment | Status |
|---|---|---|
| RC-507 | Summary/library research: checked offset block, zero-net overflow control, construction and bit-cost account | Recovered construction and experiment |
| RC-508 | Grammar/finite-control research: explicit small expansion versus guarded depth summary, including stopped heading/failure observations | Recovered construction and experiment |
| RC-509 | Boundary service: endpoint-conditioned finite tour table with value and witness reconstruction | Recovered construction and experiment |
| RC-510 | Checked plan interface: compose one applicable affine error transformer and preserve the requested result kind | Recovered construction/interface |
| RC-511 | Affine/integer obstruction service: rational cycle witness plus composite-modulus row control | Recovered construction and experiment |
| RC-512 | Graph-kernel research: exact rational resolvent with stochastic and general-sheaf negative controls | Recovered construction and experiment |
| RC-513 | Symmetry view/policy: four-cycle orbit or distribution versus an unjustified canonical vertex | Recovered construction/negative experiment |
| RC-514 | Symbolic library research: factored rational polynomial circuit versus checked tensor-feature readout and materialization cost | Recovered construction/hypothesis |
| RC-515 | Checked-edit research: two commuting field updates whose coupled invariant rejects their composition | Recovered construction and experiment |
| RC-516 | LoomLab measurement: alias spellings preserve declared semantic-class mass while a changed prior is reported separately | Recovered construction and experiment |
| RC-517 | `TARGET-CORE-005` / W7-REAL: first check closed-interval rational homographic enclosures and pole rejection, then a standalone BigInt/rational Collins-style producer with topology, `sqrt(2)^2`, near ties and domain cases | Target elaboration plus proposed interface |
| RC-518 | W7-REAL realization research: two consumers share one exact DAG subject; cold/warm completed answers agree, with separate allowance/interruption controls | Proposed construction and experiment |
| RC-519 | Boundary/solver research: tiny exact-real branch-and-bound consumer checks every prune and final optimum guarantee | Proposed high-value experiment |
| RC-520 | Controller research: fair round-robin and heuristic operand acquisition, compared by guarantee and work rather than trace identity | Proposed policy experiment |
| RC-521 | Structural dispatch: finite majority/affine catalogue, checked converter and independent 2-SAT/row solver, with projected-witness counting control | Proposed high-value SRE/library experiment |
| RC-522 | Residual solving: supplied complete case tree with specialized leaves and exact general fallbacks | Proposed construction and experiment |
| RC-523 | Boundary service: exact rational Schur response, load/constant, solve certificate and optional reconstruction | Proposed high-value boundary service |
| RC-524 | Quotient research: finite stochastic class model with mass, finite-horizon marginal error and separately accounted class-observable reward error under a class-respecting policy | Proposed construction and experiment |
| RC-525 | Integrated boundary consumer: compare structure-only, numeric-only and mixed refinement under a fixed exact/epsilon request, including exact-unique-winner separation and no tie inference from overlap | Proposed construction and experiment |

## 7. Draft11 reassessment placement

This table keeps all 28 dated reassessments discoverable without turning them
into new RC identities or implementation programs.

| Reassessment | Retained home or first experiment | Placement |
|---|---|---|
| A01 | Certifying producer in the structural-algorithm lesson; sort/permutation reused by full-sort and minimum clients | First-sequence witness experiment |
| A02 | Existing model/evidence and compiler realization boundaries; sample-only law is a negative control | Retained explanatory contract |
| A03 | Consumer-relative summary/plan accounts; direct nonempty minimum versus full sort with tie policy | First-sequence result experiment |
| A04 | Theories, models and interpretations; preserve carrier/operation/model/law/realization separation | Retained language explanation |
| A05 | Dependency-qualified parallel recovery with honest implementation status | Historical/process lead, no new framework |
| A06 | Existing grammar and diagnostics ownership; nested delimiter cases remain source-recovery leads | Deferred parser lead |
| A07 | Binding and semantic-identity compiler chapter; exact declaration/capture/result relationships | Retained compiler home |
| A08 | RC-515 guarded structural patches and accepted projection to ordinary source | Optional checked-edit experiment |
| A09 | Partial maps with retained before-image and round-trip domain laws | Deferred library/editing lead |
| A10 | Proof-carrying transition plus separate authorization/history selection | Deferred publication/governance lead |
| A11 | Source-bound compact communication records with human-readable expansion | Optional tooling experiment |
| A12 | Underlying dependency/event data plus separately evaluated galaxy view | Optional Observatory view |
| A13 | RC-509 and boundary family above; vary separator/interface difficulty, not city-count analogy | Boundary experiment |
| A14 | Transport operations through `c -> c/(1+c)` with its inverse on the admitted domain; ordinary addition is not transported addition, and no fixed-width lossless compression follows | Optional exact representation experiment |
| A15 | Existing LoomLab matched-policy experiments and semantic-class contribution accounting | Optional controller experiment |
| A16 | Solver stopping and Real observations; certified gap, heuristic plateau and interruption remain distinct | Retained outcome distinction |
| A17 | Restricted structural dispatch for a proved matroid/greedoid subclass with actual premises | Optional catalogue experiment |
| A18 | Dependency ideals, conflict/budget distinction and D10-P:RC-506 residency planning | Optional planner experiment |
| A19 | Restricted rewrite planner: partition, conflict forest and exact small general fallback | Second/third-sequence planner experiment |
| A20 | Recovery-to-target construction grammar; validity, equivalence and extraction cost stay separate | Retained construction home |
| A21 | RC-507/508 summary chapters; recursive/iterative power and grammar prefix are different subjects | Guarded-summary experiment |
| A22 | Lean/MM companion and W4-LI route; one authentic dependency-closed import slice | Later import experiment |
| A23 | Existing MG/SSG/PSG roles and archive/executable interpretation links | Retained architecture home |
| A24 | Primitive restoration and structural library contracts; intrinsic and source realization both require correspondence | Retained primitive/library home |
| A25 | Effects/failure/continuations chapter; finite recipe interpreter before native handler choices | Optional library experiment |
| A26 | RC-511/523/524 services, each with its own objects and consumer | Boundary/obstruction experiments |
| A27 | RC-512–514 plus Writer-style accumulation; do not conflate attention, transport or normalization | Lower-priority feature lifts |
| A28 | LoomLab measurement/publication boundary; separate censored timings, bootstrap and disclosure claims | Historical lead and reporting discipline |

## 8. Suggested reading and stopping point

Read the [structural algorithm lesson](../../spec/drafts/specification-suite/language/structural-algorithms-and-library-contracts.md),
the [summary lesson](../../spec/drafts/specification-suite/language/summaries-observations-and-reusable-answers.md),
and the [compiler consumption lesson](../../spec/drafts/specification-suite/compiler/checked-transformation-and-consumption.md)
before this companion. Then use the [consumer-relative planning account](consumer-relative-abstractions-and-plans.md)
for common contracts and the [live roadmap](../../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md)
for selectable sequencing.

The first stop is a finite relation-to-solver or witness-producing experiment
that serves an actual consumer. The second adds guarded summaries and one exact
boundary service. The third evaluates stochastic/controller and restricted
planner cases. The fourth starts with the exact closed-interval homographic
kernel and its topology limitation, then a standalone arbitrary-precision
Collins experiment before any W7 integration. Lower-priority attention,
symmetry, graph-resolvent,
effects, archive and publication connections stay visible without becoming
current work. Documentary completion here means the proposal is navigable; it
does not adopt it or advance the active compiler route.
