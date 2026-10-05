# Checked transformation and result consumption

The Loom Compiler and Execution Contract. Draft component; exact assembly membership is recorded in the manifests. Existing rule blocks retain their own authority. New worked interfaces are explanatory proposals, not current production support.

The [language lesson](../language/10-structural-algorithms-and-library-contracts.md) established an equation for Boolean AND. A compiler needs a longer argument: the program selects that operation, its implementation realizes the promised behavior, a replacement preserves the required observations, and the accepted replacement is what later phases actually consume. A successful mathematical check that leaves emission connected to the old root has not completed that path.

## 1. Connect the selected operation to executable behavior

The [model chapter](08-establishing-model-authority.md) separates formed interpretation, certification and capability-specific eligibility. The [staging chapter](09-specialization-witnesses-and-erasure.md) binds a relying use to its exact operation, arguments and valid context. Neither substitutes for the code-to-operation relationship.

<!-- rule:COMP-OP-005 -->
<a id="COMP-OP-005"></a>
## Connect code to the mathematical operation

Executable realization requires independently established correspondence between exact source implementation or PrimitiveId and the certified operation on every input in its claimed exact domain, using an admitted method. The guarantee is universal over that domain; this does not prescribe enumeration for arbitrary carriers or admit any new proof method.

Correspondence includes applicable termination, effect, recoverable failure, resource, usage and call-domain obligations. Final-value agreement alone is insufficient. The producer/interpreter cannot be its own independent semantic oracle. A subset guarantee cannot be consumed as full realization; any restricted capability needs its own admitted contract.

Off-domain implementation behavior cannot extend the mathematical operation or authorize its source use. A deliberately wider interface requires a separately specified operation/wrapper and its decision and operational contract. For integer primitives, exact checked/wrapping/saturating identity is fixed before the relying operational audit and preserved through lowering/legalization. Checked failure produces no result and follows required cleanup/status behavior; host panic, accidental trap or undefined behavior cannot replace the declared behavior at a guaranteed boundary.
<!-- /rule:COMP-OP-005 -->

Consider an explicitly selected Boolean AND model and its operation `and_B`. In this worked proposal, a source implementation returns the four results shown in the language table. An admitted independent realization method must establish that it implements this operation throughout the claimed domain, together with its termination and operational obligations. Calling the same producer twice, hashing its result, or observing a few successful executions would not independently establish that relationship.

A transparent Loom body and an opaque implementation can both supply realization through their applicable contracts. The former permits body-sensitive reasoning; the latter may expose enough correspondence for this transformation without revealing its body. Two permitted realizations of `and_B` are implementation choices. Two admissible proofs of its associativity are evidence choices. Neither automatically introduces a second mathematical model into implicit resolution.

## 2. Follow one reassociation through the acceptance boundary

Fix source root `S` denoting `and_B(and_B(x,y),z)` and a privately built candidate root `C` denoting `and_B(x,and_B(y,z))`. The variables are already evaluated Boolean values. Assume both artifacts have the required callable, effect, failure, resource and usage validity reports at the target-signed optimization boundary. Their admitted scalar contracts exclude relevant allocation, cleanup, instruction-count and quota observations; each input is used once. Equivalence is the question to establish, not a shared premise.

The finite argument considers all eight Boolean valuations. Both groupings return True exactly for `(True,True,True)` and False otherwise. The selected realization establishes terminating, effect-free execution without declared failure on these inputs. Together with the stated usage and observation facts, this gives the case-specific correspondence argument. Independent checking must validate the exact source/candidate, operation, context and observation bindings before accepting it.

The proposed path is concrete:

```text
retained valid S → private C
    → check S-to-C correspondence AND current affected reports
    → accepted Transformed disposition whose semantic root is C
    → representation classifier reads C
    → ownership and LIR construction follow C's accepted relationships
    → backend consumes only its authorized legalized successor
```

These names describe responsibilities, not a new universal record layout. The accepted root is the one supplied to representation classification. The downstream identity chain must demonstrate that connection; printing a report for `C` while continuing from `S` fails this example's consumption requirement. No backend request can bypass missing upstream authority.

For the changed-operation control, use NAND with the same Boolean carrier and arity. Stipulate its formation and applicable realization, not associativity or an AND-model certificate. On `(True,True,False)`, its two groupings return True and False respectively. The claimed reassociation is refuted. Another negative leaves AND unchanged but supplies a report bound to a different source root or region: it is inapplicable evidence, not a refutation of AND's law.

<!-- rule:COMP-OP-011 -->
<a id="COMP-OP-011"></a>
## Record a checked optimization disposition, including no change

The optimization boundary consumes target-signed, callable-materialized, effect-audited and usage-audited semantics even when search is disabled. `OriginalRetained` binds the exact valid input and disposition without claiming a transformation or inventing transformation evidence. Reasons distinguish disabled search, no accepted improvement and interrupted search with valid retained input. Fallback requires that input to remain safely available; a consuming implementation need not reconstruct a lost predecessor.

`Transformed` requires both current valid candidate reports and independently checked source-to-candidate equivalence/refinement under the declared direction and observations. Fresh audits or equal successful final values alone do not establish preservation. Applicable finite, infinite and failing behavior, event scope, causal prefixes, branch/path correlation, status/resource behavior and relevant/linear obligations retain correspondence.

Both dispositions continue through the same required representation, ownership, LIR, cleanup and backend gates. Intentional O0 needs no heuristic search, pre-audit normalization or cost-based transformation.
<!-- /rule:COMP-OP-011 -->

This proposed private builder keeps the exact valid `S` safely available while checking `C`. An injected candidate failure therefore publishes no transformed root and permits the separately justified `OriginalRetained` route. That behavior depends on retention: a consuming interface that lost its predecessor is not entitled to invent one on failure. Interruption establishes neither candidate equivalence nor inequivalence. These target cases do not move the production stop recorded in the [implementation baseline](../implementation-baseline.md).

The existing [D08/D09 dispositions](../../../audits/LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv) identify reconciliation of earlier optimizer wording. The [separate owner decision §4](../../../audits/LOOM_OWNER_ADOPTION_DECISION_v0.4.0-draft.5.md) makes their migration boundaries the operative planning minimum despite preserved proposed labels. Their source observations remain subject to independent adjudication. CORE9 does not amend frozen predecessors or substitute a duplicate design decision.

## 3. Refresh opportunities without discarding justified knowledge

Use a second proposed reference procedure over pure mathematical integers. Begin with `(2+3)*4`. Accepting the first change produces `5*4`; a complete rescan now finds the multiplication fold, producing `20`. A match inventory taken only before the first change misses this newly enabled opportunity.

The full-rescan procedure is the reference against which a future incremental matcher is compared. After every accepted edit it searches the complete applicable scope again. An incremental implementation can reuse unaffected work once it establishes complete dependency coverage, including searched classes, negative lookups and guard-controlled reads. An empty old match list is not proof that additions cannot matter (`TARGET-REUSE-001–003`).

Suppose a separate immutable declaration retains an established AND table fact, while a match depends on the changed expression occurrence. The first fact can remain usable under its unchanged subject and policy; the occurrence match needs refreshing. A proposition about an identically printed expression in another region cannot fill that gap. Stale support means reassessment is needed, not that the proposition has become false. A deletion from a recursive support component also needs the owning recomputation or independently justified maintenance procedure; mutually supporting remnants cannot certify themselves.

Optimization, intentional editing and migration share these responsibilities without sharing one relation. Replacing `20` by `21` fails value-preserving optimization, but may be the user's intended edit. Such an edit establishes the requested new subject and its obligations. An interface migration needs its declared backward/forward relationship. The [evaluation-preservation chapter](02-preserving-evaluation.md) owns observation projection and composition through matching intermediate subjects; shared vocabulary does not enlarge those permissions.

## 4. Transport a sequence fact through the correct relationship

The research companion's [checked-update proposal](../../../research/recovery/consumer-relative-abstractions-and-plans.md#4-update-answers-from-changes-when-a-checked-rule-permits-it) explores incremental maintenance against that full-recomputation reference. An `Unchanged` payload still needs the new subject, query, support and admission binding; it is not permission to replay an old receipt. Recomputing the entire answer is a valid baseline, not evidence of incremental speed. No shared derivative interface or new checker is selected here.

The sorted-slice example needs more than the old Boolean answer “sorted.” Its premises identify the immutable source, exact ordering, slice bounds, selected view and source-to-view element relationship. The inferred slice fact names that successor view. A slice with equal endpoints remains sorted but supplies no nonemptiness fact. A reversed ordering is a different proposition even when the bytes of the sequence are unchanged.

For a borrowed buffer, the realized elimination interface must keep the source live and stable, preserve element order, and define borrowing and cleanup across iteration. A linked structure and that view need not share physical constructors. A tag called `Virtual` establishes none of these relationships. Compare copies, allocations and traversal work only after establishing the selected implementation and measurement contracts.

Sorted concatenation illustrates a small composition obligation. Given nonempty sorted components, validate `last(a) ≤_O first(b)` for their exact boundary elements. Internal sortedness plus that bridge establishes the concatenated property. `[1,4]` with `[3,5]` supplies a real failed bridge; absence of a bridge check would instead leave the result unestablished. Empty components take their separately justified branch, with no endpoint read.

A check may establish the property only on success, or may decide it completely. The staging chapter's sufficient recognizer can decline a sorted sequence. A generic fallback remains useful when it has independent authority. Branch-local establishment does not require a reusable runtime token; a later use across an opaque interface needs whatever explicit retained contract its consumer requires.

## 5. Match a summary to the required observations

For the checked `+1;−1` block, the proposed summary preserves final value or common overflow with guard `x < U`. Omitting that guard changes the outcome at `U`. The companion derives a canonical interval/displacement algebra for finite fixed-offset blocks; this is a mathematical proposal, not admitted Loom transformer evidence.

Even the exact canonical summary is insufficient when failure position matters: `+1;−1` and `0;+1;−1` fail at different source steps on `U`. Likewise, a candidate that returns the same value but removes a required event prefix fails an event-preserving contract. The summary's weak observation cannot replace a stronger required one. A source-linked summary tree can support a separately justified first-failure query; it cannot recover arbitrary discarded traces.

<!-- rule:COMP-OP-012 -->
<a id="COMP-OP-012"></a>
## Realize representation, ownership and execution

Representation classification follows the checked optimization disposition and establishes supported immutable physical representation without changing semantic identity. Physical ownership elaboration derives its obligations from semantic usage and representation. SSA/LIR construction, validation, cleanup and ownership validation remain mandatory. SSA construction retains atomic builder behavior and preserves published predecessors. Raw LIR cannot reach a backend.

Only required storage legalization and backend preflight produce the backend-authorized artifact, retaining the applicable usage/ownership reports, exact cleanup plan, fatal-terminal classification and runtime ABI identity. Recoverable exits, proven unreachable edges and process-fatal terminals remain distinct; a fatal invariant violation must not be relabeled as ordinary recoverable source behavior.
<!-- /rule:COMP-OP-012 -->

At execution, the optimization decision is already fixed to the accepted subject. Representation, physical ownership, cleanup, LIR and backend validation still establish their distinct guarantees. The lesson is a continuous source-to-consumer argument, not permission to fuse away those boundaries.

## 6. Explain the next useful piece of work

An unavailable transformation can now have a precise explanation: missing associativity for the selected operation, an unestablished realization, a stale slice relationship, an incompatible observation contract, or an allowed method whose measured cost is unattractive. Those are different opportunities. A missing condition can direct proof acquisition or a different construction without preventing an independently valid original from being used.

The [recovery design companion](../../../research/recovery/recovery-to-target-design.md) develops conditional boundary tables, constructive vocabulary and repair, and a finite opportunity bound. Existing LoomLab services supply relevant experiment and measurement boundaries. Compilation, explanation, exploration and Observatory runs remain distinct products; ordinary compilation does not acquire an automatic research search as a hidden prerequisite.

## 7. Compose the right contracts

The library lesson's fold bridge has types `h:B→C`, `a:A×B→B` and `c:A×C→C`.
Its step equation compares two C-valued results for the same x and b. A checker
must establish that exact equation and the base equation for the selected
operations, then connect them to applicable executable realizations. A mistyped
bridge, a proof about another operation, or historical validation of an old root
cannot authorize the emitted replacement. The final consumer still follows the
accepted root and its required successor gates, as in §2.

The checked-increment example supplies an operational discriminator: eagerly
mapping `[1,9]` on carrier `[0,9]` overflows, while an early-stopping process can
return `[2]`. A value-only equation for total mathematical integers does not
authorize this change of failure behavior. Separately implemented relation modes
likewise need the formation, multiplicity and realization contract of the chosen
mode; a declarative relation is not an automatic inverse implementation.

Each mode is checked against the same declared relation, not merely against
another mode. For its supplied inputs, compute-one establishes membership in the
relation's fiber; uniqueness, exact checking and complete enumeration make
different, stronger claims. An enumerator can return only valid pairs and the
expected number of entries yet omit a split by duplicating another. A computation
and checker can agree while both implement reversed concatenation. Neither
agreement establishes the declared Append relation. Interrupted enumeration
supplies only its justified prefix, and finite containers do not by themselves
make element equality decidable. These discriminate applications of the existing
realization obligations, not a new adopted mode system.

Recipe reuse is likewise relative to required observations. A mathematical
sequence equation need not preserve allocation, early termination, failures or
usage. Stateful demand counters belong to each execution: exhausting `Take(1)`
on one input cannot exhaust a second invocation. The language lesson's prefix
composition law describes finite already-available lists; it cannot authorize
evaluating a later effectful or failing chunk that the original never demands.
An ordinary library, existing graph encoding or transducer-like realization may
establish these contracts. No compulsory recipe IR or pair of representations
is selected.

An established consequence can outlive the producer state used to obtain it.
For example, an admitted theorem about the exact unchanged source and its
observations need not become false when a private search index is rebuilt.
Reusing it still needs current subject, admission, support and lifetime authority;
rebuilding an index does not renew a stale “best candidate” assertion. Evidence
erasure may remove representation, not the semantic obligation at a relying use.

The [research account](../../../research/loomlab/06_information_cooperation_and_exact_tsp.md#3-one-small-metric-exposes-several-composition-boundaries)
shows why independently optimum-preserving restrictions need a composition
argument. A solver's guarantee that some optimum survives is weaker than keeping
all optimal witnesses, still weaker than retaining all feasible solutions, and
different from source-to-candidate observation preservation. A compiler may use
a checked class-wide repair only under its own declared relation; it cannot
import a solver's weaker guarantee by analogy.

Search can guide the next check without deciding it. A heuristic may order
candidate checks, or a partial argument may establish a conditional claim. If
refinement changes the query or uncovers missing premises, the changed claim
remains open until its required justification is obtained. Interruption and a
valid-but-insufficient result do not mean refutation. Keeping these outcomes
separate permits useful acquisition rather than premature rejection or trust.

## 8. Change storage without changing permitted use

The proposed imported collection operation has a mathematical interpretation
and a separately established executable resource contract. First classify a use
as move, borrow or permitted duplication. Only then choose stack, region, unique
heap or shared backing. Choosing RC does not grant another usable owner of a
nonduplicable capture, and an escaping unique closure needs surviving storage
without necessarily needing RC. These are realization questions under the
existing usage/representation owners, not additional CM authority.

For a uniqueness-guided candidate, compare unique input with a retained-alias
case. Reuse may be valid for the first; the second must leave the alias's required
observations unchanged. A candidate that happens to return the right new value
while changing that alias fails correspondence. Likewise, reclaiming a region's
bytes is not discharging a nested owned resource. A failed partial construction
releases only obligations actually acquired; it publishes no incomplete value
and cannot restore an already transferred owner by assertion.

**Relating states.** The illustrative relation
`ρ(semantic state, physical state)` records which semantic and physical states
correspond. It can organize these obligations.

**Covering behavior.** Finding one matching implementation path is not enough.
The advertised execution guarantee covers every implementation behavior its
policy permits, with the required relationship for observations, failure,
divergence, lifetime and cleanup.

Progress or eventual discharge also needs its own premises. A diagram showing
that one successful matching step exists does not prove all of these properties.

The September 12 Draft10 reassessment makes the quantifier failure concrete:
if the source only returns 0 but the implementation can return either 0 or 1,
a matching good path exists and the extra behavior still violates refinement.
Under the owning environment/resource assumptions, the intended schema is
`ObservedBehaviors(implementation) ⊆ AllowedBehaviors(specification)`.
This is explanatory notation, not newly adopted operational semantics. Its
observations include the required exits, effects, interference and cleanup.
[CompCert's behavior development](https://compcert.org/doc/html/compcert.common.Behaviors.html)
is a formal precedent, not permission to import C's undefined-behavior policy.
A finite-step simulation also needs to exclude endless silent stuttering when
termination is required, for example through a justified decreasing measure.
Concurrent progress uses the contract's actual fairness assumptions, not ones
invented to make a proof pass.

A consuming traversal illustrates the intermediate-state obligation. After one
A child has become a B child, the frame owns produced B and remaining A, not a
whole object of either type. A later callback failure discharges the obligations
actually retained or transferred under their separate contracts. Reconstructing
a tree mathematically cannot restore consumed ownership or erase a failed exit.
The structural lesson's fold-context law therefore does not itself authorize an
in-place traversal, worklist allocation or reordered callback execution.

An explicitly selected Lean FFI realization has its own ownership/ABI and module
lifetime; it is not a fallback inferred from the mathematical function type.
The [Lean/MM companion](../../../research/recovery/lean-import-and-memory-contracts.md#memory-realization)
keeps transitive escape, initialization failure, count bounds and stack-safe
destruction as separate discriminators. None is claimed implemented here.

The target already supplies a native convergence point: `TARGET-LIR-004–006`
keeps JIT and AOT on validated backend-legal authority, sharing lowering where
useful while retaining target/runtime, code lifetime, linking, status and cleanup
differences. This preserves the historical shared-lowering insight without
restoring direct PCG backend access, requiring identical emitted bytes, or
bypassing the production stop in the implementation baseline.

## 9. A blocked construction can have a precise mathematical reason

Draft10 distinguishes invalid input, unsupported method, insufficient evidence
or resources, and a proved obstruction to the exact requested construction.
Only the last is negative mathematical evidence. For example, a requested metric
completion preserving an edge of length 10 and a fixed alternate path of total
length 2 cannot satisfy the triangle inequality. The obstruction belongs to
those fixed relationships, not to every representation of the original problem.
Removing a supporting edge invalidates that obstruction without proving that a
completion now exists. An unsupported Lean constructor or exhausted normalization
budget likewise does not prove that no sound interpretation is possible.
Retain the exact request and support when reusing a negative result; this does
not create a new public outcome variant or change the existing compiler gates.

## 10. Refine the evidence needed by the actual decision

A proposed exact-real consumer makes the existing path explicit: bind one exact
subject and request, obtain a sound observation from an applicable producer,
and use only the conclusion the receiving operation needs. A minimization prune
may follow from separated lower/upper enclosures. If those enclosures overlap,
that test is inconclusive; a separately established symbolic inequality,
dominance relation or exact equality may still decide the branch. One-optimum
search and all-optima enumeration keep different tie obligations. An exact
request is never silently replaced by an epsilon result.

The observation remains bound to the semantic subject across refinement.
Continued-fraction digit commitment changes residual coordinates, so monotonicity
is checked on the transported whole-real enclosure, including orientation,
endpoints and poles—not by comparing raw tail intervals. Equality, floor at an
integer boundary or a requested digit can remain undetermined even while
approximation makes progress. Division-domain failure, unsupported evidence and
resource interruption remain separate outcomes.

A first exact reference kernel can remain deliberately smaller than a complete
Gosper/Collins engine. For a nonempty closed rational interval `[l,u]` with
`l<=u` and
`M(t)=(a t+b)/(c t+d)`, require the two endpoint denominators to have the same
nonzero sign. Evaluating and ordering the endpoints then encloses the whole value,
and exact arithmetic checks

    |M(u)-M(l)| = |a d-b c| (u-l) / |(c l+d)(c u+d)|.

Thus `M(t)=1+1/t` maps `[5/3,5/2]` to `[7/5,8/5]` with width `1/5`, while
`1/t` on `[-1,1]` is rejected rather than bounded by sorted endpoint values.
This rule is intentionally incomplete for open endpoints. The valid domain
`[0,1)` of `1/(1-t)` approaches a pole only at its excluded endpoint, so the
closed-interval kernel reports not established, not undefined; an included pole
is domain failure. A general observation must preserve endpoint inclusion,
orientation and possible unbounded images. It also rejects empty topological
domains: when `l=u`, only the interval including that point is nonempty.

A shared expression DAG can preserve correlations. For `x-x`, independent
symbolic evidence may establish zero while interval subtraction remains wide.
Sharing a cache is an optimization, not an equality proof or ownership
permission; eviction and recomputation may change work but not the subject or
fixed resource/status semantics. Sound observations also do not establish that
the policy choosing refinements is fair or productive.

Unrestricted coefficients and rational endpoints need arbitrary-precision
numeric payloads. Operational work and retained-memory meters are a different
object: they may use checked bounded counters and fixed allowances, reporting
explicit interruption on exhaustion. A mathematical cost estimate separately
states its numeric domain; neither kind of meter silently changes the exact
numeric subject.

The useful diagnostic names what is missing—numeric precision, structural or
feasibility coverage, witness reconstruction, or domain/authority evidence—and
can route an optional heuristic to a justified next check. Existing evidence
portfolio and controller contracts suffice; no new production service follows.
The [Draft13 research companion](../../../research/recovery/structural-dispatch-boundaries-and-refinable-reals.md)
keeps these proposals with their W7-REAL destination and standalone experiment
status. `TARGET-CORE-005` remains an explicit language target; the proposed
Collins-style protocol is not claimed implemented or adopted.

Next: [Summaries, observations and reusable answers](../language/11-summaries-observations-and-reusable-answers.md)
