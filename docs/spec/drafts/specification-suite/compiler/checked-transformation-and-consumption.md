# Checked transformation and result consumption

The Loom Compiler and Execution Contract. Draft component; exact assembly membership is recorded in the manifests. Existing rule blocks retain their own authority. New worked interfaces are explanatory proposals, not current production support.

The [language lesson](../language/structural-algorithms-and-library-contracts.md) established an equation for Boolean AND. A compiler needs a longer argument: the program selects that operation, its implementation realizes the promised behavior, a replacement preserves the required observations, and the accepted replacement is what later phases actually consume. A successful mathematical check that leaves emission connected to the old root has not completed that path.

## 1. Connect the selected operation to executable behavior

The [model chapter](establishing-model-authority.md) separates formed interpretation, certification and capability-specific eligibility. The [staging chapter](specialization-witnesses-and-erasure.md) binds a relying use to its exact operation, arguments and valid context. Neither substitutes for the code-to-operation relationship.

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

The existing [D08/D09 dispositions](../../../../audits/LOOM_DERIVED_CONTRACT_DISPOSITIONS_v0.4.0-draft.5.tsv) identify reconciliation of earlier optimizer wording. The [separate owner decision §4](../../../../audits/LOOM_OWNER_ADOPTION_DECISION_v0.4.0-draft.5.md) makes their migration boundaries the operative planning minimum despite preserved proposed labels. Their source observations remain subject to independent adjudication. CORE9 does not amend frozen predecessors or substitute a duplicate design decision.

## 3. Refresh opportunities without discarding justified knowledge

Use a second proposed reference procedure over pure mathematical integers. Begin with `(2+3)*4`. Accepting the first change produces `5*4`; a complete rescan now finds the multiplication fold, producing `20`. A match inventory taken only before the first change misses this newly enabled opportunity.

The full-rescan procedure is the reference against which a future incremental matcher is compared. After every accepted edit it searches the complete applicable scope again. An incremental implementation can reuse unaffected work once it establishes complete dependency coverage, including searched classes, negative lookups and guard-controlled reads. An empty old match list is not proof that additions cannot matter (`TARGET-REUSE-001–003`).

Suppose a separate immutable declaration retains an established AND table fact, while a match depends on the changed expression occurrence. The first fact can remain usable under its unchanged subject and policy; the occurrence match needs refreshing. A proposition about an identically printed expression in another region cannot fill that gap. Stale support means reassessment is needed, not that the proposition has become false. A deletion from a recursive support component also needs the owning recomputation or independently justified maintenance procedure; mutually supporting remnants cannot certify themselves.

Optimization, intentional editing and migration share these responsibilities without sharing one relation. Replacing `20` by `21` fails value-preserving optimization, but may be the user's intended edit. Such an edit establishes the requested new subject and its obligations. An interface migration needs its declared backward/forward relationship. The [evaluation-preservation chapter](preserving-evaluation.md) owns observation projection and composition through matching intermediate subjects; shared vocabulary does not enlarge those permissions.

## 4. Transport a sequence fact through the correct relationship

The research companion's [checked-update proposal](../../../../research/recovery/consumer-relative-abstractions-and-plans.md#4-update-answers-from-changes-when-a-checked-rule-permits-it) explores incremental maintenance against that full-recomputation reference. An `Unchanged` payload still needs the new subject, query, support and admission binding; it is not permission to replay an old receipt. Recomputing the entire answer is a valid baseline, not evidence of incremental speed. No shared derivative interface or new checker is selected here.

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

The [recovery design companion](../../../../research/recovery/recovery-to-target-design.md) develops conditional boundary tables, constructive vocabulary and repair, and a finite opportunity bound. Existing LoomLab services supply relevant experiment and measurement boundaries. Compilation, explanation, exploration and Observatory runs remain distinct products; ordinary compilation does not acquire an automatic research search as a hidden prerequisite.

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

The [research account](../../../../research/loomlab/06_information_cooperation_and_exact_tsp.md#3-one-small-metric-exposes-several-composition-boundaries)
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
