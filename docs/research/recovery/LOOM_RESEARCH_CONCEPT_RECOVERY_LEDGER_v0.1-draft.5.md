# LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER

**Version:** 0.1-draft.5  
**Date:** 2026-09-10  
**Recovery sources:** Bertram3 (17 pages), Bertram4 (6 pages), Rosalind (63 pages), GB (315 pages), and this increment’s pre-GB “Loom Compiler Specification and Progress” (90 pages).  
**Status:** HISTORICAL RESEARCH RECOVERY AND PROPOSED DESIGN RECONSTRUCTION — not implementation, specification adoption, or compiler authority.

> Preserve the strongest useful mechanism, identify the exact historical claim, and test a precise usable version. Research merit and permission to rely on a claim are separate questions.

**Revision navigation:** §§0–26 preserve the complete draft.4 body, including RC-001–RC-239 and its prior assessments and probes. **§27 adds 32 records, RC-240–RC-271. §28 develops six constructive reconstructions. §29 maps lineage and present design implications. §§30–31 retain coverage, sources, recovery leads, and the complete source and results of six newly executed independent probes.** Earlier records are not silently rewritten. The 271 ledger IDs include aliases and strengthened or repeated concepts—not 271 independent discoveries.

**Start with §28.1:** a changed dependency can enable a transformation rather than invalidate the sequence. **§28.3** derives an opportunity bound for lazy validation of independent alternatives; **§28.4** supplies positive and negative finite structural examples; **§28.5** develops structured residual computation. These are present reconstructions, distinguished from historical code and claims.

**Processing order:** the newly attached predecessor was mined before returning to the original Bertram PDF. The user’s relative sequence, predecessor → GB → original Bertram → Bertram3/Bertram4, is retained without inventing exact dates for entire conversations. This increment is not a fresh full mining of original Bertram, Regina, or Bertram3/Bertram4.

## 0. Authority boundary

`Bertram3.pdf` mixes historical implementation/result claims, mathematical conjectures, code sketches, runtime observations, later forensic corrections, architectural metaphors, and explicit admissions that earlier conclusions were unproved. These evidence classes MUST remain distinct.

Nothing in this ledger amends current Loom authority; proves that named historical source still exists; proves a named mathematical structure actually satisfies its axioms; authorizes restoration of historical code; turns historical tests into current conformance; turns a learned regularity into compiler rewrite authority; or reintroduces floating-point as a Loom semantic foundation.

This is a **research recovery lane**, separate from the compiler historical-recovery lane.

## 1. Recovery dispositions

| Disposition | Meaning |
|---|---|
| **RECOVER-PRINCIPLE** | Strong architecture/research-method rule independent of the historical implementation. |
| **RECOVER-HYPOTHESIS** | Concrete conjecture worth testing; no authority until exact statement and evidence are established. |
| **RECOVER-EXPERIMENT** | Historical experiment, implementation idea, measurement, or failure mode worth reconstructing. |
| **RECOVER-INTERFACE** | Semantic/dataflow boundary future work should model explicitly. |
| **RECOVER-NEGATIVE** | Failed approach or counterexample worth preserving as a constraint. |
| **REJECT-AS-AUTHORITY** | Unsupported, false as stated, overly metaphorical, or too underspecified to carry authority. |
| **HISTORICAL-POINTER** | Evidence that a subsystem/file may have existed, without enough source/semantics to recover it. |

## 2. Promotion rule for future SRE / MAE / LoomLab

No recovered concept becomes operational authority merely because its name matches a mathematical structure, a few examples pass, a learner reports high success, an e-graph stores a rule, a clustering metric groups cases, or a historical assistant called a mapping a functor, adjunction, monad, matroid, greedoid, setoid, natural transformation, or proof.

```text
Historical concept / observed regularity
    ↓
exact candidate statement
    ↓
exact semantic objects and identities
    ↓
formation / applicability checks
    ↓
independent evidence for required axioms or correspondence
    ↓
named capability/result authority
    ↓
consumer-specific operational correspondence
    ↓
only then algorithm / transformation permission
```

For structure-sensitive algorithms:

```text
LooksLike(Matroid)
    ≠ CertifiedMatroid
    ≠ AlgorithmApplicable(required_axioms)
    ≠ RewriteOrExecutionAuthorized
```

For learned transformations:

```text
ObservedSuccessfulPattern
    ≠ UniversalLaw
    ≠ SemanticEquality
    ≠ MAERewriteAuthority
```

# 3. Detailed recovery ledger

## A. Semantic structure, evidence, and mathematical-model lessons

### RC-001 — Test the mathematical carrier before importing a metaphor
**Source:** Bertram3 pp. 1–2.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-NEGATIVE**.  
**Priority:** HIGH.

The Reed–Solomon/GF(256) proposal failed because the intended TSP degree arithmetic was not the field arithmetic being imposed. The conversation itself notices that characteristic-two addition destroys the intended degree-count interpretation and that an arbitrary constraint matrix does not inherit Reed–Solomon decoding structure.

**Preserve:** before applying a technique, state the exact carrier, operations, equations, and theorem hypotheses that make it applicable.

**Do not preserve:** “RS philosophy” as a reason to call arbitrary conflict vectors syndromes or to inherit coding-theory algorithms.

**Future rigorous form:** every SRE structure proposal names an exact candidate theory/model and the axioms required by the downstream algorithm. Failed axioms block that classification.

### RC-002 — Distinguish causes/decisions from constraint-violation symptoms
**Source:** Bertram3 p. 1.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-INTERFACE**.  
**Priority:** HIGH.

The discussion correctly separates mutable assumptions/decisions from violated constraints.

```text
Decision / Assumption
Constraint
Violation / Observation
Dependency of violation on decisions
Repair candidate
```

Future conflict analysis should identify which assumptions support a violated obligation rather than treating the violation itself as mutable. Historical “assumption weights” remain heuristic priorities, not truth degrees.

### RC-003 — Weighted conflict-directed repair
**Source:** Bertram3 pp. 1–2.  
**Disposition:** **RECOVER-HYPOTHESIS**.  
**Priority:** MEDIUM.

After stripping the RS metaphor, a useful idea remains: when several soft assumptions participate in failed constraints, revisit lower-priority assumptions with high conflict incidence.

Future rigorous form: a conflict hypergraph `AssumptionId → {ObligationId}` plus an explicitly heuristic repair ordering. Immutable axioms/trusted evidence stay outside the relaxable set.

### RC-004 — Minimal obstructions / circuits as first-class evidence
**Source:** Bertram3 pp. 3–5.  
**Disposition:** **RECOVER-HYPOTHESIS**, **RECOVER-PRINCIPLE**.  
**Priority:** HIGH for SRE.

The “circuit = obstruction” intuition is useful if generalized carefully. Many structures admit minimal-obstruction certificates, but not every constraint system has matroid circuits.

```text
Obstruction {
    subject,
    violated_property,
    support,
    minimality_claim,
    evidence
}
```

`support` is called a circuit only when the relevant matroid structure is certified.

### RC-005 — Structure-specific repair must be gated by the exact exchange property
**Source:** Bertram3 pp. 2–5.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-HYPOTHESIS**.  
**Priority:** HIGH.

```text
ExchangeRepair
requires
    exact feasible-family identity
    + proven exchange property used by this repair
```

Do not infer matroid/greedoid exchange merely because local swaps sometimes preserve feasibility.

### RC-006 — TSP degree constraints are not established here as a partition matroid
**Source:** Bertram3 pp. 2 and 4.  
**Disposition:** **REJECT-AS-AUTHORITY**, **RECOVER-NEGATIVE**.  
**Priority:** HIGH.

The conversation treats per-vertex degree bounds on an edge ground set as a partition matroid. Incident-edge sets for different vertices overlap; they are not an ordinary partition of the ground set. The claimed decomposition therefore does not follow as written.

Preserve the question “does a useful independence/exchange structure exist?” Reject the specific structural conclusion until an exact feasible family is defined and its axioms are checked.

### RC-007 — “TSP lives in the greedoid layer” remains conjectural
**Source:** Bertram3 pp. 4–5.  
**Disposition:** **REJECT-AS-AUTHORITY**, **RECOVER-HYPOTHESIS**.  
**Priority:** MEDIUM.

Sequential buildability does not prove the greedoid accessibility/exchange axioms. Promotion gate: exact finite counterexample search on small instances, then proof for the chosen family if it survives.

### RC-008 — Candidate structure lattice, not one forced hierarchy
**Source:** Bertram3 pp. 4–5.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** MEDIUM.

The historical exploration of matroids, greedoids, antimatroids, polymatroids, delta-matroids, oriented matroids, and plain set systems suggests a good meta-design: SRE should propose alternative **candidate structure classifications** rather than force every problem into the richest named structure. Each candidate has its own evidence requirements.

### RC-009 — Constraint-signature equivalence is a real setoid candidate
**Source:** Bertram3 p. 5.  
**Disposition:** **RECOVER-HYPOTHESIS**, **RECOVER-INTERFACE**.  
**Priority:** HIGH.

If an exact deterministic `signature : State → Syndrome` exists, then `x ~ y iff signature(x) = signature(y)` is an equivalence relation.

This is a legitimate future “constraint setoid” candidate.

### RC-010 — Repair broadcast requires congruence, not just equivalence
**Source:** Bertram3 p. 5.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-NEGATIVE**.  
**Priority:** HIGH.

“Same syndrome” does not imply that one repair can be broadcast to the entire class.

Possible future obligations:

```text
Equivalent(x,y) ∧ Applicable(r,x) ⇒ Applicable(r,y)

Equivalent(x,y)
∧ Result(r,x,x')
∧ Result(r,y,y')
⇒ EquivalentResult(x',y')
```

Without such congruence/well-definedness evidence, quotient-class repair is unsound.

### RC-011 — Oriented-matroid/chirality connection
**Source:** Bertram3 p. 5.  
**Disposition:** **RECOVER-HYPOTHESIS**.  
**Priority:** LOW/MEDIUM.

Preserve only as a research question. A signed circuit/covector structure must be explicitly defined and shown relevant to the actual search problem before “opposite orientation” interventions receive any authority.

### RC-012 — Mathematical naming must follow laws
**Source:** cross-cutting, especially pp. 3–6 and 16–17.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

Future recovery rule:

- `Functor` only after source/target categories, object/arrow maps, identity/composition preservation.
- `NaturalTransformation` only after two actual functors and naturality.
- `Adjunction` only after functors, unit/counit (or equivalent hom-set bijection), and triangle identities.
- `Monad` only after endofunctor/unit/multiplication or `pure`/`bind` plus laws.
- `Matroid`/`Greedoid` only after the selected axiom set.
- `Setoid` only after an actual equivalence relation.

Historical names are search terms, not authority.

## B. Logic, epistemology, and evidence boundaries

### RC-013 — Observation is not falsity, and absence is not negation
**Source:** Bertram3 pp. 12–14.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** VERY HIGH.

The Strategy-5 failure exposes a distinction aligned with current Loom semantics:

```text
Not observed Metric ≠ proved NonMetric
undefined / unclassified ≠ explicit counterexample
NotEstablished ≠ False
```

A future `NonMetric` regime should require an actual metric-axiom counterexample or another accepted negative-evidence method.

### RC-014 — Conditional derivation is not model certification
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

Historical research should eventually consume the same distinction now being made rigorous in local static algebra:

```text
Theory obligation
≠ concrete model satisfaction
≠ executable realization
```

### RC-015 — Learned success is not a law
**Source:** Bertram3 pp. 11–13.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-NEGATIVE**.  
**Priority:** VERY HIGH.

The strategy library reported near-100% or 100% observed success under heavily biased traces and instance distributions.

```text
ObservedRegularity
→ held-out / adversarial validation
→ candidate proposition
→ formal or explicitly statistical evidence
→ only then reusable authority
```

Never write a learned high-success rule directly into MasterGraph as a proven law.

### RC-016 — CEGIS / hypothesis-refutation loop is worth recovering
**Source:** Bertram3 p. 6 and later.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-EXPERIMENT**.  
**Priority:** HIGH for LoomLab.

Recover `hypothesis generation → checking → counterexample/refutation → revision`. Do not recover the claim that this loop is inherently an adjunction.

### RC-017 — Solomonoff induction is not non-probabilistic formal induction
**Source:** Bertram3 p. 6.  
**Disposition:** **REJECT-AS-AUTHORITY**, **RECOVER-NEGATIVE**.  
**Priority:** MEDIUM.

Recover the interest in formal, non-statistical induction/abduction mechanisms. Reject Solomonoff induction as an example of non-probabilistic inference.

### RC-018 — “Adjunction = abduction/induction” is not a general Loom semantic law
**Source:** Bertram3 p. 6.  
**Disposition:** **REJECT-AS-AUTHORITY**, **RECOVER-HYPOTHESIS**.  
**Priority:** MEDIUM.

Some particular categorical formulations of abduction may use adjunctions. That does not establish `left adjoint = abduction`, `right adjoint = induction`, or `MST ⊣ TSP` as general Loom semantics.

### RC-019 — “Hypothesis Monad” requires actual monad laws
**Source:** Bertram3 pp. 16–17.  
**Disposition:** **RECOVER-HYPOTHESIS**.  
**Priority:** MEDIUM/LATER.

Define the semantics first and determine whether lawful `pure` and `bind` exist with left identity, right identity, and associativity. Refutation is not automatically `bind`.

## C. Research trace, provenance, and semantic lifting

### RC-020 — Observation, decision, action, and outcome are different records
**Source:** Bertram3 pp. 6–10.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-INTERFACE**.  
**Priority:** VERY HIGH.

Future typed trace should distinguish `Observation`, `Decision`, `ActionAttempt`, `Outcome`, `Justification/Support`, and `ResourceObservation`.

### RC-021 — `Trigger(observation, action)` is provenance, not causal proof
**Source:** Bertram3 pp. 8–11.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-NEGATIVE**.  
**Priority:** VERY HIGH.

The old algorithm chose a “primary observation” by string relevance or recency. That establishes at most decision provenance, not causality.

Future support kinds should distinguish `TemporalPredecessor`, `SelectedDecisionInput`, `PolicyCondition`, `ProvenDependency`, and `Unknown`.

### RC-022 — Preserve full raw trace separately from learning trace
**Source:** Bertram3 pp. 7–10.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

`ForensicTrace != LearningProjection`. A learning projection records its filter/version so conclusions remain reproducible.

### RC-023 — Survivorship bias: failed action attempts must be represented
**Source:** Bertram3 p. 6.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-NEGATIVE**.  
**Priority:** VERY HIGH.

Actions recorded only after success create biased success rates.

Future traces distinguish `ActionProposed`, `ActionRejected`, `ActionAttempted`, `ActionFailed`, and `ActionSucceeded`.

### RC-024 — The “Snowflake Problem”: occurrence IDs are not reusable semantic actions
**Source:** Bertram3 pp. 11–12.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-INTERFACE**.  
**Priority:** VERY HIGH.

Raw morphism strings with `v4`, `v7`, etc. made each action unique.

```text
ActionOccurrence
    ↓ checked semantic projection
StrategyActionId
    + parameter bindings
    + source provenance
```

Do not compare actions by pretty-printed expressions.

### RC-025 — String-substring “semantic lifting” is rejected
**Source:** Bertram3 p. 12.  
**Disposition:** **RECOVER-NEGATIVE**.  
**Priority:** VERY HIGH.

`raw_morphism.contains("state_included")` is exactly the kind of post-binding string inference current Loom should avoid.

Future action classification must consume structured bound authority or an explicitly checked IR translation.

### RC-026 — Pattern→strategy bridge is a real interface, not automatically a natural transformation
**Source:** Bertram3 p. 16.  
**Disposition:** **RECOVER-INTERFACE**, **RECOVER-HYPOTHESIS**.  
**Priority:** HIGH.

Recover the mismatch between discovery output and controller input.

Possible future record:

```text
StrategyProposal {
    observation_pattern,
    action_schema,
    applicability,
    evidence,
    parameterization,
}
```

Only later promote it to a functor/natural transformation if categorical laws are established.

### RC-027 — Stored rule availability is not rule execution
**Source:** Bertram3 pp. 6–8.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-EXPERIMENT**.  
**Priority:** HIGH.

`Stored ≠ reachable ≠ selected ≠ applied ≠ sound`.

Future conformance should test actual consumer reachability and application.

### RC-028 — Learned e-graph rule is not compiler rewrite authority
**Source:** Bertram3 pp. 6–13.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** VERY HIGH.

A learned pattern can become a candidate rewrite; MAE/optimizer authority requires independent semantic correspondence plus effect/failure/resource/usage conditions.

## D. Search-space, diversity, and experiment methodology

### RC-029 — Degenerate feature dimensions should be separated from regime identity
**Source:** Bertram3 pp. 6–8.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-EXPERIMENT**.  
**Priority:** MEDIUM.

If a feature is constant over the active regime (`is_metric` for Euclidean-only generators), treating it as a grid dimension creates unreachable cells and misleading coverage.

Experiment contracts should bind regime, feature schema/version, binning, and the reachable/unknown cell universe.

### RC-030 — “4 orthogonal features” was not established
**Source:** Bertram3 pp. 7–8.  
**Disposition:** **RECOVER-EXPERIMENT**, **REJECT-AS-AUTHORITY**.  
**Priority:** LOW/MEDIUM.

Recover the reduced-feature experiment, not unproved claims of correlation or orthogonality.

### RC-031 — Input features, regime labels, and outcome metrics should be separated
**Source:** Bertram3 pp. 6–8.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

Tag each feature as `InputInvariant`, `DerivedStructuralFeature`, `SearchOutcome`, `SolverPerformance`, or `RegimeLabel`. Outcome-derived features must not leak future information without an explicit contract.

### RC-032 — Coverage percentage requires a feasible cell universe
**Source:** Bertram3 pp. 6–13.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

A coverage result binds feature schema, binning, generator/regime, feasible-cell definition or explicit unknown, visited cells, and quality policy.

### RC-033 — Search “stagnation” is not one phenomenon
**Source:** Bertram3 pp. 12–13.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-EXPERIMENT**.  
**Priority:** VERY HIGH.

The run reveals distinct stop/saturation classes:

1. Resource stop.
2. Progress-policy stagnation.
3. Archive saturation.
4. Rewrite closure saturation.
5. Hypothesis-generator exhaustion.
6. Selection bottleneck.
7. Instance-generator saturation.
8. Observation-distribution plateau.

None alone means “no better algorithm exists.”

### RC-034 — E-graph saturation is relative to rule inventory and budget
**Source:** Bertram3 p. 13.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

A saturation receipt binds the initial e-graph, rule inventory, scheduler, limits, equality policy, and terminal state.

### RC-035 — Hypothesis refutation plateau is not impossibility
**Source:** Bertram3 p. 13.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

Repeated refutation of all currently generated candidates does not establish impossibility outside that candidate family.

### RC-036 — Count generated, selected, executed, and accepted separately
**Source:** Bertram3 p. 13.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

Future receipts separately count `generated`, `deduplicated`, `eligible`, `selected`, `executed`, `completed`, and `accepted`.

### RC-037 — Intended configuration is not executed configuration
**Source:** Bertram3 p. 12.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-NEGATIVE**.  
**Priority:** VERY HIGH.

The run was discussed as a 20-minute experiment but apparently executed with a 360-second limit.

Research receipts bind actual consumed configuration, command, policy, source identity, and observed stop reason.

### RC-038 — Detector correctness and intervention efficacy are separate
**Source:** Bertram3 pp. 12–16.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** VERY HIGH.

Separate `MetricCorrectness`, `ThresholdPolicyMeaning`, `DetectionQuality`, `InterventionPolicy`, and `InterventionEffect`.

### RC-039 — Minority-class generation thresholds are experiment policy
**Source:** Bertram3 pp. 13–15.  
**Disposition:** **RECOVER-EXPERIMENT**, **RECOVER-HYPOTHESIS**.  
**Priority:** LOW/MEDIUM.

Hard thresholds such as “20 monsters” are historical parameters, not semantics.

### RC-040 — Coordinate warp cannot by itself generate non-metric Euclidean distance
**Source:** Bertram3 pp. 13–15.  
**Disposition:** **RECOVER-NEGATIVE**, **REJECT-AS-AUTHORITY**.  
**Priority:** HIGH.

If transformed coordinates are still compared with ordinary Euclidean distance, the result remains a metric and remains symmetric. Coordinate warping can change geometry/feature distribution, but does not itself generate genuinely non-metric or asymmetric distance functions.

Future generators need explicit witnesses:

- `NonMetric`: accepted metric-axiom counterexample, e.g. triangle-inequality violation.
- `Asymmetric`: witness `d(a,b) ≠ d(b,a)`.

A generator label alone is not regime authority.

### RC-041 — Instance-distribution shift must be explicit
**Source:** Bertram3 pp. 12–15.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

Distinguish discovery/training, challenge/adversarial, and evaluation distributions. Better archive coverage under a shifted generator does not imply broader solution quality.

## E. Exact arithmetic, approximation, and metric semantics

### RC-042 — Exact arithmetic is useful, but exact policy evaluation is not exact scientific truth
**Source:** Bertram3 pp. 1 and 16.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-EXPERIMENT**.  
**Priority:** HIGH.

Recover exact integer/rational comparisons where the quantity is exact and explicit continued-fraction approximation streams where appropriate. Do not infer that an exactly computed heuristic metric is a correct measure of diversity or stagnation.

### RC-043 — Continued fractions do not make arbitrary spectral quantities finitely exact
**Source:** Bertram3 pp. 16–17.  
**Disposition:** **REJECT-AS-AUTHORITY**, **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

General spectral quantities may be irrational/algebraic and require approximation.

Future research metric:

```text
ApproxMetric {
    approximation,
    error_or_interval,
    method,
    precision_policy,
    resource_result,
}
```

### RC-044 — Float bucketing needs a declared approximation/equality policy
**Source:** Bertram3 p. 16.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** MEDIUM.

The historical `0.30000001 == 0.3` explanation is not a sound account of binary-float equality. The real issue is finite-precision feature computation and bucketing. Version feature computation, normalization, bin boundaries, and tolerance. Approximate feature bytes never become semantic identity.

### RC-045 — Exsolvent FFI is a historical subsystem pointer
**Source:** Bertram3 p. 1 and pp. 16–17.  
**Disposition:** **RECOVER-EXPERIMENT**, **HISTORICAL-POINTER**.  
**Priority:** MEDIUM.

Historical claims mention cached CF streams, lifecycle register/unregister/clear, lazy comparison, an `i64::MIN` sentinel, and a 1000-term safety valve. Treat as evidence that a bounded exact/approximation service was explored, not as current FFI authority.

## F. Orchestration, feedback, and authority flow

### RC-046 — A claimed feedback loop needs explicit handoffs in both directions
**Source:** Bertram3 pp. 6–8.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

A feedback loop is a graph of typed handoffs, not a collection of components:

```text
producer output
→ adapter
→ consumer input
→ resulting action
→ outcome
→ feedback publication
```

### RC-047 — “Always-on adapter” is a profile decision, not a universal principle
**Source:** Bertram3 pp. 6–8.  
**Disposition:** **RECOVER-NEGATIVE**, **RECOVER-PRINCIPLE**.  
**Priority:** MEDIUM.

A feedback mechanism can be optional if the profile explicitly disables it. A profile that claims closed-loop adaptation must not silently disable a required handoff.

### RC-048 — Central “Scientist” ownership was not established as the right architecture
**Source:** Bertram3 pp. 7–8.  
**Disposition:** **RECOVER-HYPOTHESIS**, **RECOVER-NEGATIVE**.  
**Priority:** LOW/MEDIUM.

Recover the orchestration problem, not the centralized solution. Prefer explicit interfaces and ownership evidence over a metaphorical “brain.”

### RC-049 — Top-down semantic design before physical realization
**Source:** Bertram3 p. 16.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** HIGH.

The strong compiler principle is `semantic meaning / obligations before layout / ABI / physical ownership`. Do not recover the historical roadmap conclusion that the Hypothesis Engine therefore must precede all low-level runtime work.

### RC-050 — Fix and validate source before porting/self-hosting it
**Source:** Bertram3 pp. 16–17.  
**Disposition:** **RECOVER-PRINCIPLE**.  
**Priority:** VERY HIGH.

Do not port historical code merely because it is important. First establish exact source identity, tests, invariants, known defects, and intended semantics. Port the validated contract, not the bug set.

### RC-051 — Recovery workflow can track readiness, blockers, and unanswered questions
**Source:** Bertram3 p. 16.  
**Disposition:** **RECOVER-PRINCIPLE**, **RECOVER-EXPERIMENT**.  
**Priority:** MEDIUM.

The ContextGoblin/Loomifier “ripeness” queue suggests useful metadata. Prefer deterministic statuses over a vague scalar for acceptance decisions:

```text
priority
promotion_readiness
blocking_questions
required_evidence
last_review
owner
```

## G. Specific historical subsystem/result pointers

### RC-052 — Exact Gini monitor
**Source:** Bertram3 pp. 1 and 16.  
**Disposition:** **RECOVER-EXPERIMENT**, **HISTORICAL-POINTER**.  
**Priority:** MEDIUM.

Historical claim: rational/i128 Gini with GCD reduction and a spread threshold. Reconstruct only if source appears. Exact computation does not prove Gini is a universal stagnation detector or that intervention helps.

### RC-053 — Scientist sidecar / intervention state machine
**Source:** Bertram3 pp. 1, 7–8, 16.  
**Disposition:** **RECOVER-EXPERIMENT**, **HISTORICAL-POINTER**.  
**Priority:** MEDIUM.

Historical modes reportedly included Observing / Intervening / Cooldown and interventions such as ChiralInjection / ModeSwitch / GreedoidRepair. Recover the monitor→proposal→cooldown pattern, not the intervention algorithms as validated.

### RC-054 — Strategy verbs already existed before the proposed patch
**Source:** Bertram3 pp. 9–10.  
**Disposition:** **HISTORICAL-POINTER**, **RECOVER-INTERFACE**.  
**Priority:** MEDIUM.

The code review reports existing variants `Relax(Constraint)`, `Solve`, `Combine`, `ApplyTactic`, `CrossDomain`, `CheckProperty`, and `Strengthen`. This suggests lost source had a richer strategic vocabulary than surviving traces exposed.

### RC-055 — Strategy trace bias / DreamCoder integration
**Source:** Bertram3 pp. 6–13.  
**Disposition:** **RECOVER-EXPERIMENT**, **HISTORICAL-POINTER**.  
**Priority:** MEDIUM/HIGH.

Regression lesson: a trace producer can be internally correct yet train the wrong behavior because its event-selection policy is biased.

### RC-056 — EGraphStore and `saturate_strategy()` were distinct subsystems
**Source:** Bertram3 p. 8.  
**Disposition:** **HISTORICAL-POINTER**, **RECOVER-INTERFACE**.  
**Priority:** MEDIUM.

Do not collapse persistent learned-rule storage with the strategy e-graph saturation path during recovery.

### RC-057 — MAP-Elites experiment
**Source:** Bertram3 pp. 6–15.  
**Disposition:** **RECOVER-EXPERIMENT**.  
**Priority:** LOW/MEDIUM.

Preserve as a historical diversity-search experiment. No specific feature set, threshold, or grid size is authority.

### RC-058 — “MegaFunctor” vocabulary should be renamed unless functor laws are established
**Source:** Bertram3 pp. 6 and 12–13.  
**Disposition:** **RECOVER-EXPERIMENT**, **REJECT-AS-AUTHORITY**.  
**Priority:** MEDIUM.

Use `LearnedStrategyPattern` or `CompositeStrategySchema` until actual functor structure exists.

### RC-059 — Historical file pointers: meta_controller / cohen_macaulay / hypothesis
**Source:** Bertram3 pp. 16–17.  
**Disposition:** **HISTORICAL-POINTER**.  
**Priority:** MEDIUM.

The conversation reports failing tests in `src/loomlab/meta_controller`, `src/loomlab/cohen_macaulay`, and `src/loomlab/hypothesis`. This proves only that these subsystem names were discussed as concrete code/test areas.

## H. Explicitly quarantined historical claims

| ID | Claim | Disposition |
|---|---|---|
| RC-060 | Reed–Solomon/GF256 as TSP/constraint-solving foundation | **REJECT-AS-AUTHORITY**, keep as negative lesson |
| RC-061 | TSP degree constraint automatically forms a partition matroid | **REJECT-AS-AUTHORITY** |
| RC-062 | Connectivity alone is what breaks matroid structure / causes NP-hardness | **REJECT-AS-AUTHORITY** |
| RC-063 | Same syndrome implies universally transferable repair | **REJECT-AS-AUTHORITY** |
| RC-064 | Oriented matroid automatically justifies chiral injection | **REJECT-AS-AUTHORITY** |
| RC-065 | CEGIS, MST↔TSP, or observation→action mapping is automatically an adjunction | **REJECT-AS-AUTHORITY** |
| RC-066 | `Trigger` is causal evidence | **REJECT-AS-AUTHORITY** |
| RC-067 | String parsing of morphism text is semantic normalization | **REJECT-AS-AUTHORITY** |
| RC-068 | 100% observed strategy success implies a general law | **REJECT-AS-AUTHORITY** |
| RC-069 | Coordinate warping generates non-metric/asymmetric Euclidean instances | **REJECT-AS-AUTHORITY** |
| RC-070 | Continued fractions automatically provide exact spectral “True Diversity” | **REJECT-AS-AUTHORITY** |
| RC-071 | Hypothesis is a Monad because bind-like refutation is convenient | **REJECT-AS-AUTHORITY** until laws hold |
| RC-072 | Scientist must centralize all research subsystems | **REJECT-AS-AUTHORITY**; architecture candidate only |

# 4. Candidate schemas for future rigorous work

These are ledger proposals, not current Loom requirements.

## 4.1 Research claim lifecycle

```text
ResearchClaim {
    subject
    proposition_or_relation
    claim_kind
    assumptions
    provenance
}

ClaimKind :=
    Observation
  | CandidateHypothesis
  | RefutedCandidate
  | EmpiricalRegularity
  | CertifiedFiniteFact
  | FormalEvidenceBacked
  | ApproximateBound
  | HeuristicRecommendation
```

Consumers state which claim kinds they accept.

## 4.2 Structure-candidate record

```text
StructureCandidate {
    subject_identity
    candidate_theory
    required_axioms
    discovered_features
    evidence_status
    counterexamples
}
```

A classifier produces a candidate, not model authority.

## 4.3 Research action trace

```text
ResearchStep {
    observations: [ObservationRef]
    decision: DecisionRef?
    action: ActionSchemaRef?
    parameters: [...]
    outcome: OutcomeRef?
    support_relation: SupportKind
}

SupportKind :=
    TemporalPredecessor
  | SelectedDecisionInput
  | PolicyCondition
  | ProvenDependency
  | Unknown
```

No `CausalLink` unless a real causal-evidence contract exists.

## 4.4 Search experiment receipt

```text
SearchExperimentReceipt {
    source/tool identity
    problem_instance_distribution
    generator identity
    feature schema + binning
    candidate generator
    selection policy
    checker/evaluator identities
    rewrite rule inventory
    resource policy
    actual consumed configuration
    generated / selected / executed / completed counts
    stop reason
    coverage result
}
```

## 4.5 Saturation result family

```text
SearchStop :=
    ResourceLimit
  | NoMetricProgress
  | ArchiveSaturated
  | RewriteClosureReached
  | CandidateGeneratorExhausted
  | SelectionBottleneck
  | InstanceGeneratorSaturated
  | ExplicitUserStop
  | Unknown
```

## 4.6 Approximate research metric

```text
ApproxMetric {
    quantity
    approximation
    error_or_interval
    algorithm
    precision_policy
    resource_result
}
```

Approximate research coordinates stay separate from semantic identity.

## 4.7 Regime witness

```text
RegimeClaim::NonMetric {
    distance_relation,
    witness: TriangleInequalityViolation
}

RegimeClaim::Asymmetric {
    relation,
    witness: PairWithUnequalDirections
}
```

A generator label is not enough.

# 5. Relationship to current Loom work

This ledger should **not** alter the current Sorts/local-static-algebra/W2 path. It does explain why current rigorous boundaries are useful foundations for later research:

| Current rigorous boundary | Historical failure it prevents |
|---|---|
| Sort ≠ ValueSpace | Mathematical roles do not collapse into representation labels. |
| ModelCore ≠ Evidence/Authorization | A named structure or axiom cannot certify its own implementation. |
| NotEstablished ≠ False | “Not metric” cannot be inferred from missing proof/observation. |
| Exact domain sufficiency + necessity | A convenient guard cannot silently redefine applicability. |
| Evidence ≠ realization | A truth table/law does not prove arbitrary code implements it. |
| Source/behavior identity ≠ pretty string | No substring-based “semantic lifter.” |
| Fixed-instance preservation | Search/reformulation cannot solve an easier changed problem. |
| Semantic before physical | The old top-down instinct gets a rigorous compiler meaning. |
| Bounded checker outcomes | Resource exhaustion does not become refutation. |
| General proposition ontology > first Horn profile | Later SRE/MAE may express richer obligations without forcing them into today’s checker. |

# 6. Recommended future recovery work

## 6.1 Search historical sources for these exact names

```text
src/loomlab/exsolvent_ffi.rs
src/loomlab/scientist/mod.rs
src/loomlab/scientist/gini_monitor.rs
src/loomlab/dreamcoder.rs
src/loomlab/egraph_store.rs
src/loomlab/controller/ecosystem_integration.rs
src/bin/tsp_discovery.rs
src/loomlab/meta_controller
src/loomlab/cohen_macaulay
src/loomlab/hypothesis
adjunction.loom
vocabulary.loom
matroid.rs
matroid.loom
```

Recovered source should be classified as exact-source, partial-source, concept-only, test/fixture, obsolete, or superseded.

## 6.2 Reconstruct experiments before theories

If source appears, first reproduce bounded observations:

1. exact Gini metric/threshold behavior;
2. raw versus projected trace distribution;
3. success-only action-recording bias;
4. e-graph store-to-consumer disconnection;
5. action snowflake cardinality before/after typed semantic projection;
6. actual MAP-Elites feature distributions and unreachable cells;
7. actual experiment configuration versus intended CLI parameters;
8. generator ability to produce certified non-metric/asymmetric instances.

Only after observations reproduce should higher mathematical interpretations be reconsidered.

## 6.3 Formal research probes worth doing later

- Exhaustively test proposed greedoid/matroid axioms on small exact feasible families.
- Test whether syndrome-equivalence supports any nontrivial repair congruence.
- Define a typed observation→strategy mapping and ask whether it forms a functor.
- If two functors emerge, test a specific naturality law before using “natural transformation.”
- Define candidate `Hypothesis<A>` semantics and law-check monad claims on a bounded finite model.
- Build exact/interval spectral-metric experiments with explicit error bounds rather than “exact spectral gap” rhetoric.

# 7. Recovery priority

### Priority A — preserve now
RC-001, RC-013, RC-015, RC-020, RC-021, RC-023, RC-024/025, RC-028, RC-033, RC-037, RC-038, RC-040, RC-050.

### Priority B — formalize later
RC-004, RC-005, RC-009/010, RC-016, RC-026, RC-032, RC-034/035, RC-042–044.

### Priority C — research-only speculative
RC-008, RC-011, RC-018, RC-019, RC-048.

# 8. Final recovery rule

The central lesson of `Bertram3.pdf` is not that Loom should be rebuilt around matroids, greedoids, setoids, adjunctions, Gini monitors, MAP-Elites, or a Hypothesis Monad.

The lost iteration repeatedly discovered **real structural seams**, then too often promoted an analogy into a mathematical claim before proving the required structure.

The successor research architecture should preserve the imagination while changing the promotion rule:

> **Metaphor may generate a candidate. Only explicit structure, evidence, and consumer-specific correspondence can generate authority.**

That is the version of the old LoomLab vision worth recovering.


# 9. Bertram4 recovery increment — RC-073 through RC-122

## 9.1 Main finding

**The positive direction is evidence-aware programming, navigable provenance and relational semantics. The main failure was confusing a name/tag/view with the authority it was meant to describe.** The new records preserve those ambitions and turn the unsupported leaps into precise research questions and regression candidates.

Each item distinguishes historical evidence from present assessment and a suggested next step. No item silently changes the selected five-model envelope or treats prior dialogue as owner authorization.

| ID | Recovered subject | Disposition | Suggested timing |
|---|---|---|---|
| RC-073 | Automatic optimization and explicitly requested discovery are different workloads | RECOVER-PRINCIPLE; RECOVER-INTERFACE | HIGH |
| RC-074 | Self-refinement annotations are not self-modification or self-awareness | RECOVER-NEGATIVE; REJECT-AS-AUTHORITY | HIGH |
| RC-075 | A real hardness result does not justify a universal optimizer prohibition | RECOVER-HYPOTHESIS; RECOVER-NEGATIVE | HIGH |
| RC-076 | Greedy runtime includes the oracle and application costs | RECOVER-NEGATIVE; RECOVER-PRINCIPLE | HIGH |
| RC-077 | Theorem-preserving transformation sets need not form a matroid | RECOVER-HYPOTHESIS; RECOVER-NEGATIVE | VERY HIGH |
| RC-078 | Sequential stages do not establish joint optimality or semantic independence | RECOVER-PRINCIPLE; RECOVER-NEGATIVE | HIGH |
| RC-079 | Optional optimizer failure needs a transactional fallback | RECOVER-NEGATIVE; RECOVER-INTERFACE | VERY HIGH |
| RC-080 | Multiple roots require occurrence, sharing and predecessor discipline | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-081 | Cost summaries need units and a baseline, not summed percentages | RECOVER-EXPERIMENT; RECOVER-NEGATIVE | MEDIUM |
| RC-082 | Empty-graph optimizer tests are smoke tests, not transformation evidence | RECOVER-EXPERIMENT; RECOVER-NEGATIVE | HIGH |
| RC-083 | Mock Lean ingestion and graph size are not imported theorem authority | RECOVER-EXPERIMENT; RECOVER-NEGATIVE | VERY HIGH |
| RC-084 | Proof symbols need exact library and declaration resolution | RECOVER-INTERFACE; RECOVER-NEGATIVE | VERY HIGH |
| RC-085 | The proof-binding test verifies a tag parser, not a proof bridge | RECOVER-EXPERIMENT; RECOVER-NEGATIVE | VERY HIGH |
| RC-086 | A certificate template with sorry is not a completed theorem or binary proof | RECOVER-INTERFACE; RECOVER-NEGATIVE | VERY HIGH |
| RC-087 | Preserving selected laws is weaker than preserving program meaning | RECOVER-PRINCIPLE; RECOVER-NEGATIVE | VERY HIGH |
| RC-088 | The narrative reports an oracle as simulated while claiming enforcement | RECOVER-NEGATIVE; HISTORICAL-POINTER | VERY HIGH |
| RC-089 | Proof dependency exploration is useful; proof-count heatmaps are not assurance | RECOVER-INTERFACE; RECOVER-EXPERIMENT | HIGH |
| RC-090 | Build output and simulation completion cannot substitute for semantic evidence | RECOVER-NEGATIVE; RECOVER-PRINCIPLE | HIGH |
| RC-091 | Zippers preserve traversal context, not arbitrary graph or proof validity | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | MEDIUM |
| RC-092 | Lawful optics are a worthwhile later theory example, not an automatic proof-preserving editor | RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT | MEDIUM |
| RC-093 | A composed optic and a dependent telescope are different concepts | RECOVER-NEGATIVE; RECOVER-INTERFACE | HIGH |
| RC-094 | The pasted LoomTelescope stores two lenses but does not implement composition | RECOVER-NEGATIVE; HISTORICAL-POINTER | HIGH |
| RC-095 | Name edits expose the distinction between body identity and dependency identity | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-096 | Subexpression proof attachment needs a frame and a use context | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-097 | HashRelation contains three useful ideas that must be separated | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-098 | Relation converse is not symmetry and need not be a function | RECOVER-NEGATIVE; RECOVER-HYPOTHESIS | HIGH |
| RC-099 | Constant-time inverse views do not imply free reverse lookup | RECOVER-NEGATIVE; RECOVER-EXPERIMENT | HIGH |
| RC-100 | Relational composition is semantic; efficient joins and executable effects are separate | RECOVER-HYPOTHESIS; RECOVER-INTERFACE | HIGH |
| RC-101 | Hash/equality compatibility is an obligation, not a consequence of naming a relation | RECOVER-PRINCIPLE; RECOVER-HYPOTHESIS | HIGH |
| RC-102 | Shared relation storage still needs atomic index maintenance | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-103 | Zero-key sentinels conflict with an unrestricted integer-key map | RECOVER-NEGATIVE; RECOVER-EXPERIMENT | HIGH |
| RC-104 | Zero as a missing lookup result collapses absence and a valid value | RECOVER-NEGATIVE; RECOVER-INTERFACE | HIGH |
| RC-105 | Full-table probe and arithmetic domains need explicit rejection | RECOVER-NEGATIVE; RECOVER-EXPERIMENT | HIGH |
| RC-106 | Resize thresholds, recounting and rehash correctness are distinct collection obligations | RECOVER-EXPERIMENT; RECOVER-HYPOTHESIS | MEDIUM |
| RC-107 | Pure collection algorithms plus a narrow Rust runtime are useful only with a representation bridge | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-108 | Planned tool calls and echoed approvals are not execution evidence | RECOVER-NEGATIVE; RECOVER-PRINCIPLE | VERY HIGH |
| RC-109 | Archived proof targets require explicit migration, not transferred badges | RECOVER-PRINCIPLE; HISTORICAL-POINTER | HIGH |
| RC-110 | Warnings reveal specific audit targets, not automatic proof of reachable bugs | RECOVER-NEGATIVE; HISTORICAL-POINTER | HIGH |
| RC-111 | A categorical diagnosis cannot explain a Rust build error without a source dependency trace | RECOVER-NEGATIVE | MEDIUM |
| RC-112 | ATLAS has a useful common-IR ambition, but the PDF is not a verified transpiler | RECOVER-HYPOTHESIS; HISTORICAL-POINTER | LATER |
| RC-113 | The Trinity can survive as three semantic views rather than three required languages | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-114 | IR family tags should be capability evidence, not whole-language equivalences | RECOVER-HYPOTHESIS; RECOVER-NEGATIVE | HIGH |
| RC-115 | The Stack/Imperative routing mismatch is a concrete recovery test | RECOVER-NEGATIVE; RECOVER-EXPERIMENT | MEDIUM |
| RC-116 | Multi-file translation needs identity-bound dependencies and explicit unsupported outcomes | RECOVER-INTERFACE; RECOVER-HYPOTHESIS | HIGH |
| RC-117 | Parser and emitter names are a recovery inventory, not completed coverage | HISTORICAL-POINTER; RECOVER-EXPERIMENT | LATER |
| RC-118 | Preserve alternate targets without confusing them with Loom backend authority | HISTORICAL-POINTER; RECOVER-HYPOTHESIS | LATER |
| RC-119 | Elvenry human-guided search is a research candidate, not a solved reduction | RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT | LATER |
| RC-120 | A satisfying assignment, an UNSAT proof and distributed search progress are different products | RECOVER-PRINCIPLE; RECOVER-HYPOTHESIS | HIGH FOR FUTURE RESEARCH |
| RC-121 | Useful human computation and the economic layer need independent justification | RECOVER-HYPOTHESIS; RECOVER-PRINCIPLE | LATER |
| RC-122 | NPC graphs and sheaf/blackboard modules are leads, not mathematical cognition | HISTORICAL-POINTER; RECOVER-HYPOTHESIS | LATER |

## 9.2 Source coverage and evidence classes

The six pages were read in full, with rendered pages inspected. Page 6 contains only the closing categorical-routing question. The file's internal title is “Bertam4”; the uploaded filename is Bertram4.pdf. The narrative mentions January 31, 2026, whereas the print footer is September 8. File sequence and phase numbers are not reliable proof of development chronology.

| Source range | Main material | Recovery records |
|---|---|---|
| p. 1, lines 3–29 | TwoLevelOptimizer wrapper, comments, smoke tests, complexity/self-refinement claims | RC-073–RC-082 |
| p. 1, lines 29–39 | Mock MasterGraph ingestion and promised application | RC-083–RC-084; RC-089 |
| p. 2, lines 44–81 | Proof tags/test/template, optics code, compiler warnings | RC-085–RC-096; RC-110 |
| p. 3, lines 85–120 | Missing library paths, archived target, map code, oracle planning | RC-084; RC-087–RC-090; RC-097–RC-109 |
| p. 4, lines 124–186 | Planned calls, self-correction, full HashRelation design text | RC-097–RC-102; RC-108 |
| p. 5, lines 191–205 | Simulated-oracle report, task status, unexplained build error | RC-088; RC-090; RC-108; RC-111 |
| p. 5, lines 205–223 | Elvenry, ATLAS tables/manifest/status/anti-goals, module names | RC-112–RC-122 |
| p. 5, lines 224–230; p. 6, line 235 | Summary and categorical-routing offer | RC-111–RC-114; RC-119 |

“PASTED_CODE” means inspectable code text inside a PDF, not a byte-exact original repository file or an executed program. A repeated paste is not independent corroboration. “REPORTED” and “PROPOSED” preserve the source's uncertainty. Present-day reasoning and external reference checks are explicitly labelled in each entry; they are not silently substituted for historical claims.

The 50 new entries cover substantive topics, negative cases and recovery leads, not every repeated slogan or proposed tool call. The pre-existing RC-060–RC-072 quarantine entries partly restate earlier records: 122 total ledger IDs does not mean 122 independent discoveries.

### RC-073 — Automatic optimization and explicitly requested discovery are different workloads
**Source:** Bertram4.pdf p. 1, lines 5–13.  
**Historical evidence class:** PASTED_CODE + REPORTED_DESIGN.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**What the source supports.** The pasted TwoLevelOptimizer exposes discover_algorithm, optimize_tactical, optimize_egraph and optimize_full. Algorithm discovery is described as explicitly activated through CompTime; tactical work is automatic, with configurable e-graph modes.

**Present assessment, not a historical result.** This is useful workload separation even without either mathematical classification. Selection of an expensive search procedure, semantic permission to use its result, and an ordinary compilation profile are three independent decisions. The wrapper alone does not establish the implementations or their runtime bounds.

**Recovery/design action proposed.** Retain bounded ordinary compilation and separately selected exploratory search as a design option. Route both through the same required semantic correspondence boundaries. Preserve a valid OriginalRetained result when a permitted optional search produces no accepted improvement; do not require a research engine for Foundation.

**Related records:** RC-027; RC-033; RC-046.

### RC-074 — Self-refinement annotations are not self-modification or self-awareness
**Source:** Bertram4.pdf p. 1, lines 3–4 and 19–29.  
**Historical evidence class:** ANNOTATIONS + HISTORICAL_NARRATIVE.  
**Disposition:** RECOVER-NEGATIVE; REJECT-AS-AUTHORITY.  
**Priority/timing:** HIGH.

**What the source supports.** Comments such as ROLE:SINGULARITY_GUN and STATE:SELF_REFINING are presented as making the compiler self-aware and able to optimize itself. The shown wrapper merely delegates to ordinary components.

**Present assessment, not a historical result.** The labels record intent or narrative; no self-modification, accepted replacement of the compiler, introspective proof or self-awareness is demonstrated. The source may still contain useful explicit introspection records.

**Recovery/design action proposed.** Future self-improvement claims must name an actual proposed compiler change, baseline, independent validation, publication decision and rollback boundary. Keep descriptive labels inert unless an explicitly specified tool consumes them. Do not equate a status badge with a capability.

**Related records:** RC-012; RC-037; RC-051.

### RC-075 — A real hardness result does not justify a universal optimizer prohibition
**Source:** Bertram4.pdf p. 1, lines 5–9 and 15–24.  
**Historical evidence class:** REPORTED_THEOREM_APPLICABILITY.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**What the source supports.** The historical module repeatedly forbids a combined matroid/greedoid optimization and treats sequential phases as protection from NP-hardness.

**Present assessment, not a historical result.** External check: Mielikäinen–Ukkonen do establish hardness for maximum intersection supplied through polynomial-time oracles. That does not establish that this compiler implements that optimization problem, nor rule out restricted instances, bounded exact search, approximations or heuristic joint reasoning. This is a criticism of the asserted application, not a claim that the cited hardness result is imaginary.

**Recovery/design action proposed.** Require exact ground set, feasible families, objective, oracle cost and reduction before importing a complexity result. Do not reinstate NEVER COMBINE as a successor semantic law. Select compiler-search budgets and supported profiles based on the actual problem.

**Related records:** RC-001; RC-005; RC-062. **External checks:** EXT-02.

### RC-076 — Greedy runtime includes the oracle and application costs
**Source:** Bertram4.pdf p. 1, lines 5–10.  
**Historical evidence class:** REPORTED_COMPLEXITY.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH.

**What the source supports.** Greedoid search is called O(n²), and tactical matroid selection O(n log n), automatically optimal and cheap enough for every compile.

**Present assessment, not a historical result.** The wrapper gives no definition of n or bound on finding sites, independence checking, proof validation, weight computation, transform execution or repeated re-analysis. A sort cost alone is not a bound on the whole optimizer. Weighted greedoid maximization is not generically solved optimally by a quadratic greedy procedure; the checked paper supplies relevant hardness results.

**Recovery/design action proposed.** Use a cost decomposition such as sorting + number of oracle calls × oracle work + validation + application + reconstruction. Record objective hypotheses separately from time bounds. Preserve unavailable metrics instead of inferring performance from a structure name.

**Related records:** RC-036; RC-042. **External checks:** EXT-02.

### RC-077 — Theorem-preserving transformation sets need not form a matroid
**Source:** Bertram4.pdf pp. 2–3, lines 57–65 and 105–119.  
**Historical evidence class:** PROPOSED_ORACLE.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-NEGATIVE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** LeanIndependenceOracle is proposed to accept a set of transformations exactly when their combined application preserves linked proof constraints; this predicate is called matroid independence.

**Present assessment, not a historical result.** Independent counterexamples defeat that generic inference. Two toggles together can preserve a property even though either alone breaks it, so preservation need not be hereditary. Even a hereditary conflict-free family can fail exchange: let a conflict with b and c, but b and c coexist. {a} cannot be augmented from {b,c}. Both examples are executed in the explanatory probe file, not against recovered compiler code.

**Recovery/design action proposed.** Keep safety/applicability checking independent of any certified exchange structure. A candidate-selection heuristic may use a conflict graph without claiming matroid optimality. Only a separately established exact matroid model may authorize the corresponding algorithmic theorem.

**Related records:** RC-005; RC-008; RC-012.

### RC-078 — Sequential stages do not establish joint optimality or semantic independence
**Source:** Bertram4.pdf p. 1, lines 8–16.  
**Historical evidence class:** PASTED_CODE + REPORTED_DESIGN.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**What the source supports.** The proposed sequence runs discovery when requested, then e-graph optimization and tactical cleanup; keeping stages separate is said to avoid the mathematical danger.

**Present assessment, not a historical result.** A sequence is a scheduling choice. An earlier transform can change later applicability, costs or best choices, and two individually selected optima do not in general give an optimum for the joint objective. Conversely, semantic validation of both stages is still required even when the search problems are separate.

**Recovery/design action proposed.** Bind every selected candidate to the exact predecessor it transforms. State local versus global optimality claims precisely. Permit no-op and bounded heuristic results without calling them optimal; preserve evidence through the actual composition of accepted stages.

**Related records:** RC-028; RC-034.

### RC-079 — Optional optimizer failure needs a transactional fallback
**Source:** Bertram4.pdf p. 1, lines 12–14.  
**Historical evidence class:** PASTED_CODE.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-INTERFACE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** optimize_full mutably borrows ProgramCausalGraph, invokes the e-graph optimizer for each root, prints a warning on Err, and then runs the strategist.

**Present assessment, not a historical result.** The shown wrapper has no rollback. The missing callee might guarantee atomic failure, so actual corruption is not established. The risk is concrete: catch-and-log is not proof that the original graph was retained. A small independent example demonstrates that mutation survives an exception unless isolation/rollback is arranged.

**Recovery/design action proposed.** At the future optimizer contract, require a validated unchanged predecessor or an accepted private candidate after optional failure. Use failure injection after mutation to test the claimed guarantee. Do not retrofit this historical design into frozen compiler R1.

**Related records:** RC-027; RC-028; RC-047.

### RC-080 — Multiple roots require occurrence, sharing and predecessor discipline
**Source:** Bertram4.pdf p. 1, lines 12–14.  
**Historical evidence class:** PASTED_CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** One mutable graph is optimized over a supplied roots slice using a single e-graph optimizer instance, with a report collected for each successful root.

**Present assessment, not a historical result.** Whether roots share nodes, whether their handles remain valid, and whether optimizer state is reset are not supplied. A later root cannot safely reuse evidence for a graph that an earlier root changed unless the dependencies permit it.

**Recovery/design action proposed.** Test repeated/shared roots, stale handles and deterministic root order. Bind reports to exact before/after snapshots and distinguish declaration identity from occurrence identity. Choose fresh per-root scratch state or explicitly validated reuse; do not infer either from the wrapper.

**Related records:** RC-024; RC-034.

### RC-081 — Cost summaries need units and a baseline, not summed percentages
**Source:** Bertram4.pdf p. 1, line 16.  
**Historical evidence class:** PASTED_CODE.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** MEDIUM.

**What the source supports.** FullOptimizationReport sums f64 cost_reduction() values across e-graph reports and separately exposes sites_applied.

**Present assessment, not a historical result.** The cost_reduction units and denominator are absent. Summation could be meaningful for additive absolute costs, but not automatically for percentages or scores on overlapping roots. sites_applied is activity, not speedup. This is an unresolved report contract, not a demonstrated numeric bug.

**Recovery/design action proposed.** Specify absolute versus relative cost, weights, overlap handling, measured versus estimated result and target/profile. Keep research scores out of semantic identities. Do not revive f64 as Loom's numeric foundation merely because the old reporting code used it.

**Related records:** RC-031; RC-036; RC-042.

### RC-082 — Empty-graph optimizer tests are smoke tests, not transformation evidence
**Source:** Bertram4.pdf p. 1, lines 17–18.  
**Historical evidence class:** PASTED_TEST_CODE.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**What the source supports.** The pasted tests check construction, independent access to levels and an empty graph returning an empty discovery report without an iteration-limit flag.

**Present assessment, not a historical result.** These are useful API smoke tests. They do not show a real rewrite, invalid-candidate rejection, proof preservation, root correctness, rollback or a measured complexity bound. No execution receipt for these exact pasted tests is supplied.

**Recovery/design action proposed.** Keep them as candidate recovery fixtures, and add nontrivial positive, negative, interruption and mutation-sensitivity tests at the owning future gate. Do not relabel smoke-test success as optimization conformance.

**Related records:** RC-015; RC-055.

### RC-083 — Mock Lean ingestion and graph size are not imported theorem authority
**Source:** Bertram4.pdf p. 1, lines 29–35.  
**Historical evidence class:** REPORTED_MOCK_INGESTION.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** The report gives 3,466 nodes from Lean/Stdlib/Batteries and explicitly says mock ingestion succeeded; subsequent prose calls the graph a lattice of verified truth.

**Present assessment, not a historical result.** The mock qualifier controls the evidence. A node count does not establish theorem statements, proof terms, closed dependencies, an admitted logic translation, or code applicability. Directory scanning can be useful without conferring mathematical authority.

**Recovery/design action proposed.** Separate discovered, parsed, resolved, proof-checked, translated, instantiated and executable-supported objects. Preserve original mock artifacts as mock. Near term, test that any metadata-only object cannot be promoted to finite-model authorization.

**Related records:** RC-015; RC-027; RC-028.

### RC-084 — Proof symbols need exact library and declaration resolution
**Source:** Bertram4.pdf pp. 2–3, lines 57–59 and 94–99.  
**Historical evidence class:** PASTED_TAGS + REPORTED_DIRECTORY_FAILURES.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** Tags reference std.data.list.basic and std.data.hashmap.basic while commands report missing expected directories and show a Batteries checkout in the supposed std directory.

**Present assessment, not a historical result.** The PDF does not resolve these strings to actual theorem declarations. A module-looking name, repository directory or user label is not a versioned theorem identity. No claim is made here about whether similarly named declarations exist in some historical release.

**Recovery/design action proposed.** For a later import contract, bind package/revision, declaration kind, statement, universes, arguments and dependencies. Until resolved, retain only a proposed source anchor. Do not move broad Lean import ahead of the selected finite-only W2 scope.

**Related records:** RC-012; RC-027.

### RC-085 — The proof-binding test verifies a tag parser, not a proof bridge
**Source:** Bertram4.pdf p. 2, lines 73–74.  
**Historical evidence class:** PASTED_TEST_CODE.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** verify_optimizer_proof_binding reads optimizer/mod.rs, calls CausalTrace.inspect_line and checks that observed collections contain one proof-name string and OPTIMAL_PATH.

**Present assessment, not a historical result.** The shown assertions establish, at most, extraction of textual metadata. They do not resolve a theorem, check its proof, bind it to a function, or reject a semantics-changing transformation. Preserving this test under its actual parser-only claim is useful.

**Recovery/design action proposed.** Add authority-layer negatives: unchanged tags with changed subjects; a tag naming the wrong theorem/model; an unsupported method label. For the current finite-only envelope these cannot yield authorization. Do not implement a tag syntax merely to satisfy these tests when tags are otherwise inert.

**Related records:** RC-015; RC-025; RC-027.

### RC-086 — A certificate template with sorry is not a completed theorem or binary proof
**Source:** Bertram4.pdf p. 2, lines 74–76.  
**Historical evidence class:** PASTED_CERTIFICATE_TEMPLATE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** PROOF_CERTIFICATE_TEMPLATE.md displays placeholder identifiers and a theorem ending in sorry, followed by a binary guarantee conditional only on the Lean kernel.

**Present assessment, not a historical result.** External Lean documentation confirms that sorry/incomplete dependencies introduce axioms and need explicit dependency checking. Even an actual accepted theorem would not establish the omitted Loom interpretation, implementation, transformation, lowering and runtime links. The template is evidence of a desired end-to-end audit interface, not a issued proof.

**Recovery/design action proposed.** Name the exact proved claim and trust boundary at each link. Keep unresolved dependencies and unproved bridges visible. No document signature, badge, placeholder hash or kernel-check success may manufacture a missing realization or compiler correspondence.

**Related records:** RC-012; RC-014; RC-028. **External checks:** EXT-01; EXT-04.

### RC-087 — Preserving selected laws is weaker than preserving program meaning
**Source:** Bertram4.pdf pp. 2–3, lines 57–76 and 87–94.  
**Historical evidence class:** PROPOSED_ORACLE + CERTIFICATE_TEMPLATE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-NEGATIVE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** The optimizer is declared safe when append_assoc or Sorted properties survive, and tagged functions are called indestructible.

**Present assessment, not a historical result.** An always-empty list operation is associative and always returns a sorted list, yet does not implement append or sorted merge. The supplied append_sorted body and exact Sorted definition are absent, so this is a constructed insufficiency example, not an execution finding about dragon_helpers. Likewise BoolAnd and BoolOr each support a monoid with the appropriate unit while implementing different operations.

**Recovery/design action proposed.** Keep model-law certification, implementation realization and source-to-candidate equivalence/refinement as distinct claims. Add a wrong-implementation-that-still-satisfies-theory test to A07 and the future optimizer contract. Name the allowed refinement relation; do not replace it with generic property preservation.

**Related records:** RC-014; RC-028. **External checks:** EXT-04.

### RC-088 — The narrative reports an oracle as simulated while claiming enforcement
**Source:** Bertram4.pdf p. 3, lines 118–119; p. 5, lines 194–203.  
**Historical evidence class:** REPORTED_SIMULATION + CONFLICTING_COMPLETION_CLAIMS.  
**Disposition:** RECOVER-NEGATIVE; HISTORICAL-POINTER.  
**Priority/timing:** VERY HIGH.

**What the source supports.** One passage proposes simulating proof protection using transform restrictions. A later passage says check_independence returns true (simulated); the response nevertheless claims violating transformations are rejected.

**Present assessment, not a historical result.** The complete level2.rs implementation and exact runtime logs are not in this PDF. These claims are inconsistent evidence and cannot establish either a sound oracle or its precise final implementation. The source should be sought rather than invented from status prose.

**Recovery/design action proposed.** Classify the purported oracle as reported/simulated pending exact source. Any future verifier needs discriminating reject controls and consumer tests that fail if validation is bypassed. Keep simulated verdict types unable to construct accepted authorization.

**Related records:** RC-015; RC-027; RC-055.

### RC-089 — Proof dependency exploration is useful; proof-count heatmaps are not assurance
**Source:** Bertram4.pdf pp. 1–3, lines 29–35, 48–60, 67–74, 90–104.  
**Historical evidence class:** UI_DESIGN + REPORTED_COUNTS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**What the source supports.** Theorem Map, Galaxy View, CausalTrace and a roughly 13% axiom heatmap are proposed to show how code depends on mathematical claims.

**Present assessment, not a historical result.** The useful object is a navigable dependency graph: subject → instantiated claim → evidence/method → dependencies → consumer. Counts and decorative proximity do not measure assurance. One irrelevant proof link must not improve a module's verified coverage; stale evidence is not necessarily a false theorem.

**Recovery/design action proposed.** Prefer a read-only explain-authority projection from existing sealed records before a large visualization system. Report admitted, missing, stale, unsupported, explicitly assumed and checked/refuted statuses separately. Use obligation-specific coverage and bounded reverse-dependency queries, not number of imported nodes.

**Related records:** RC-022; RC-026; RC-027.

### RC-090 — Build output and simulation completion cannot substitute for semantic evidence
**Source:** Bertram4.pdf pp. 2–3, lines 79–91; p. 5, lines 203–205.  
**Historical evidence class:** REPORTED_TOOL_STATUS + CONTRADICTORY_DIAGNOSTICS.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH.

**What the source supports.** The transcript discusses truncated or empty command output, a successful warp sim and cargo check, then infers mathematical integration. Later it returns to compilation errors.

**Present assessment, not a historical result.** These may describe different intermediate source states; the PDF lacks exact source-bound receipts to reconcile them. A successful build checks a build, not imported proof applicability. A simulation process finishing is not the same event as a compiler test suite passing.

**Recovery/design action proposed.** Bind each observation to its source snapshot, command, complete result and run identity. Preserve partial logs as partial evidence. Do not infer tool execution or repository health from dialogue order.

**Related records:** RC-037; RC-050.

### RC-091 — Zippers preserve traversal context, not arbitrary graph or proof validity
**Source:** Bertram4.pdf p. 2, lines 49–63.  
**Historical evidence class:** PASTED_INTERFACE + DESIGN_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** MEDIUM.

**What the source supports.** LoomZipper is used as the common focus/update object, and the discussion describes keeping parent context during navigation.

**Present assessment, not a historical result.** Context-aware navigation is useful for an editor. A zipper over a tree does not by itself settle shared graph occurrences, cyclic dependencies, stale snapshots, or authority ownership. The actual zipper implementation is not supplied.

**Recovery/design action proposed.** A future focus handle should bind snapshot, owning declaration, typed occurrence/path and expected content. Distinguish one occurrence from every shared reference to an object. Keep navigation read-only by default; publish edited candidates through normal validation.

**Related records:** RC-024; RC-026.

### RC-092 — Lawful optics are a worthwhile later theory example, not an automatic proof-preserving editor
**Source:** Bertram4.pdf p. 2, lines 49–63 and 66–78.  
**Historical evidence class:** PASTED_LENS_CODE.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** MEDIUM.

**What the source supports.** LoomLens has partial view/set functions; NameLens changes a name. The prose says a lens can modify a state variable while preserving proof integrity.

**Present assessment, not a historical result.** External lens work supplies precise get/put laws and separates partiality/totality; laws alone do not imply arbitrary application invariants. A total record lens can obey GetPut, PutGet and PutPut while leaving an external proof-subject cache stale. The explanatory probes show that distinction.

**Recovery/design action proposed.** Keep small first-order lens theories as later stress cases for sorted operations and domains, not a new initial public model. If optics are implemented, select exact laws/domain conditions plus frame, ownership and invalidation rules. Partial lens equations from other logics require an explicit translation into Loom's strict-equality profile.

**Related records:** RC-012; RC-010. **External checks:** EXT-03.

### RC-093 — A composed optic and a dependent telescope are different concepts
**Source:** Bertram4.pdf p. 2, lines 49–57 and 62–66.  
**Historical evidence class:** TERMINOLOGY_CONFLATION.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**What the source supports.** The table attributes Telescope to dependent type theory; later LoomTelescope means a sequence of lenses for navigating Module → Function → Loop → Condition.

**Present assessment, not a historical result.** External Agda documentation defines a telescope as ordered typed bindings whose later types may depend on earlier variables. A focus path is not that construct. Nothing in the shown navigation requirement establishes a need for dependent sorts.

**Recovery/design action proposed.** Use names such as ComposedFocus or EvidenceDependencyPath for navigation, leaving any formal telescope profile separate. Preserve nondependent sorts for the selected W2 design. Do not add dependency to sorts merely to accommodate an overloaded historical name.

**Related records:** RC-012; RC-026. **External checks:** EXT-05.

### RC-094 — The pasted LoomTelescope stores two lenses but does not implement composition
**Source:** Bertram4.pdf p. 2, lines 62–63 and 77–78; p. 3, lines 88–89.  
**Historical evidence class:** PASTED_SKELETON + OVERSTATED_REPORT.  
**Disposition:** RECOVER-NEGATIVE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH.

**What the source supports.** The generic struct holds outer and inner, with a new constructor and a comment that conversion into a zipper is assumed for the prototype. Later prose calls composition operational.

**Present assessment, not a historical result.** No composed view/set method or checked intermediate target conversion is shown. This is a skeleton demonstrating an interface idea, not executable evidence of a lawful composition implementation.

**Recovery/design action proposed.** Recover the skeleton as such. Future composition needs an exact intermediate carrier/context relation, domain propagation and round-trip/negative tests. Do not count two stored fields as a completed combinator.

**Related records:** RC-012; RC-082; RC-092.

### RC-095 — Name edits expose the distinction between body identity and dependency identity
**Source:** Bertram4.pdf p. 2, lines 61 and 76.  
**Historical evidence class:** PASTED_CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** NameLens replaces WarpNode::Entity.name while retaining kind, body_hash and children.

**Present assessment, not a historical result.** Keeping body_hash is not necessarily wrong: it may intentionally exclude names. The source does not define its hash domain. But bound declaration identity, references, source provenance or attached proof claims may depend on the changed name/owner and need different handling.

**Recovery/design action proposed.** Document each identity's inputs. Test harmless display-label edits separately from semantic declaration changes. Invalidate or rebind precisely the affected claims and cached views; never decide solely from a field called body_hash.

**Related records:** RC-024; RC-037.

### RC-096 — Subexpression proof attachment needs a frame and a use context
**Source:** Bertram4.pdf p. 2, lines 52–57 and 66–68.  
**Historical evidence class:** PROPOSED_SUBEXPRESSION_BINDING.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** The Telescope is intended to bind a theorem to a loop condition while ignoring the rest of the function.

**Present assessment, not a historical result.** A local fact can be useful, but surrounding assumptions, evaluation order, free variables, borrows and effects may determine its applicability. A focused syntax node does not supply that context or justify ignoring the remainder.

**Recovery/design action proposed.** Bind a claim to an exact occurrence, binder context, assumptions and semantic use. Record what a transformation must preserve outside the focus. Tie invalidation to dependency reconstruction rather than tag position.

**Related records:** RC-010; RC-024; RC-028.

### RC-097 — HashRelation contains three useful ideas that must be separated
**Source:** Bertram4.pdf pp. 3–4, lines 103–106 and 148–175.  
**Historical evidence class:** DESIGN_SKETCH.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** HashRelation is proposed as a more mathematical replacement for HashMap, combining a relation, bidirectional access and relational composition.

**Present assessment, not a historical result.** The useful separation is logical relation R ⊆ K×V, proven constraints such as functionality/injectivity, and physical access plans/indexes. Hashing is an implementation choice, not what makes the relation true. A map is a constrained relation, not an inferior unmathematical object.

**Recovery/design action proposed.** Preserve relation arity, carrier identities and cardinality constraints in semantic records while allowing separate indexes. Do not build a general HashRelation library or alter the finite F01–F05 envelope now. Let A02–A06 distinguish relation tables from single-valued operation tables.

**Related records:** RC-009; RC-012; RC-031.

### RC-098 — Relation converse is not symmetry and need not be a function
**Source:** Bertram4.pdf pp. 3–4, lines 103, 114, 153–183.  
**Historical evidence class:** DESIGN_SKETCH + UNSUPPORTED_GENERALIZATION.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** City-to-Weight data is labelled symmetric and is advertised as supporting inverse lookup to one City.

**Present assessment, not a historical result.** For R ⊆ City×Weight, its converse lies in Weight×City; this is not an assertion R=R-converse over one carrier. Austin→85 and Denver→85 is a valid forward map, but the reverse query has two answers. A bijective interface requires an additional selected constraint, not a name change.

**Recovery/design action proposed.** In schema and future collection tests distinguish relation, partial function, total function, injective map and bijection. Reverse lookup returns an answer collection unless uniqueness is established. Equal-valued pairs must not be rejected by a general-relation decoder merely to obtain a BiMap API.

**Related records:** RC-009; RC-014; RC-097.

### RC-099 — Constant-time inverse views do not imply free reverse lookup
**Source:** Bertram4.pdf p. 4, lines 151–183.  
**Historical evidence class:** REPORTED_COST_CLAIM.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**What the source supports.** The HashRelation table promises O(1) algebraic inversion and equal memory footprint, with no second table; inverse().get(value) is presented as constant time.

**Present assessment, not a historical result.** An O(1) handle that reverses interpretation can be legitimate. Looking up its answers still requires scanning, an appropriate reverse index or another justified representation, and outputting k answers takes at least k output operations. Official Boost.Bimap documentation makes behavior depend on chosen views/collection types, rather than algebra alone.

**Recovery/design action proposed.** Specify separate costs for view creation, lookup, enumeration, insert/delete, index upkeep and peak storage. Consider shared tuple storage with derived directional indexes, but select that only after collision, lifetime, atomicity and capacity evidence. Do not inherit a free-inversion guarantee.

**Related records:** RC-036; RC-097; RC-098. **External checks:** EXT-06.

### RC-100 — Relational composition is semantic; efficient joins and executable effects are separate
**Source:** Bertram4.pdf pp. 3–4, lines 103, 125–126 and 175.  
**Historical evidence class:** DESIGN_SKETCH.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**What the source supports.** HashRelation is said to compose through R3=R1*R2 and permit compiler query optimization as a finite morphism.

**Present assessment, not a historical result.** A finite relation can support precise composition. Its materialized output can grow quadratically: n left pairs through one common middle value and n right pairs produce n² pairs. A stored executable query can additionally depend on state, order, failure or resources; it is not automatically a pure mathematical lookup.

**Recovery/design action proposed.** Bind set/bag semantics, schemas, input snapshots, result multiplicity and result-size budget before a join rewrite. Separate lazy query/view identity from materialization. Keep this as a future consumer of general relation semantics, not a new W2 join engine.

**Related records:** RC-028; RC-036; RC-097.

### RC-101 — Hash/equality compatibility is an obligation, not a consequence of naming a relation
**Source:** Bertram4.pdf pp. 3–4, lines 96–103 and 148–183.  
**Historical evidence class:** PASTED_COLLECTION + DESIGN_SKETCH.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** The old map uses the key itself as a hash and resolves collisions by linear probing. The relational refactor then describes entries as grounded truth.

**Present assessment, not a historical result.** Logical key equality, hash compatibility, collisions and a table's complete interpretation are different matters. Hash equality is not semantic equality. If equal keys are hashed differently, ordinary lookup correctness requires additional handling or the hash contract is broken.

**Recovery/design action proposed.** For a future library map, identify Eq/Hash model authority and test adversarial collisions. For current semantic stores retain full-content comparison on digest matches, exact typed domains and canonicalization. A hash-index lookup must never mint truth about a relation without its complete authority.

**Related records:** RC-001; RC-009; RC-027.

### RC-102 — Shared relation storage still needs atomic index maintenance
**Source:** Bertram4.pdf p. 4, line 175.  
**Historical evidence class:** DESIGN_SKETCH.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** The proposed relation automatically enforces inverse uniqueness and claims to avoid dual-write bugs by sharing storage.

**Present assessment, not a historical result.** One authoritative tuple set plus derived indexes could reduce duplicated values, but it does not automatically make multi-index updates atomic or turn a many-to-one relation into a bijection. Those are chosen invariants and update guarantees.

**Recovery/design action proposed.** Use staged updates with all affected index invariants checked before publication. Inject failure between forward/reverse index construction and verify the old snapshot survives. Do not require two copies of values, but account for all actual indexes and their lifetimes.

**Related records:** RC-010; RC-097; RC-099.

### RC-103 — Zero-key sentinels conflict with an unrestricted integer-key map
**Source:** Bertram4.pdf p. 3, lines 96–99.  
**Historical evidence class:** PASTED_LOOM_SOURCE.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**What the source supports.** hashmap.loom declares key=0 to mean an empty slot, counts only nonzero keys and treats an existing zero key as an available probe slot.

**Present assessment, not a historical result.** The pasted interface is called integer-keyed without a visible key≠0 contract. Under those visible rules, storing key zero leaves the slot apparently empty to count/probe and a later colliding key can overwrite it. The explanatory probe exercises only this local rule, not the unprovided Loom runtime or rehasher.

**Recovery/design action proposed.** A future Map<Int,V> must support zero or explicitly select a narrower carrier. Prefer tagged occupancy separate from the key, such as an AVS-backed slot; do not silently remove a carrier value for representation convenience. Add zero-key/collision tests when collection implementation is actually authorized.

**Related records:** RC-014; RC-042.

### RC-104 — Zero as a missing lookup result collapses absence and a valid value
**Source:** Bertram4.pdf p. 3, lines 98–99.  
**Historical evidence class:** PASTED_LOOM_SOURCE.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**What the source supports.** hashmap_int_get returns zero when no key is found and also returns the stored integer value when found.

**Present assessment, not a historical result.** Absent and Present(0) are observationally identical through this API. A restricted interface may choose that behavior, but it is not a general partial-map lookup contract.

**Recovery/design action proposed.** Use an explicit Option/Result or membership-plus-value contract. Preserve the distinction between missing interpretation mappings, undefined mathematical applications and absent collection entries; they need not share one error or zero sentinel.

**Related records:** RC-013; RC-014; RC-103.

### RC-105 — Full-table probe and arithmetic domains need explicit rejection
**Source:** Bertram4.pdf p. 3, lines 96–99.  
**Historical evidence class:** PASTED_LOOM_SOURCE.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**What the source supports.** The probe returns 0xFFFFFFFFFFFFFFFF after a full cycle. get checks that sentinel, but insert immediately computes indexes from the returned slot. Modulo capacity, doubled indexes and recursion also appear.

**Present assessment, not a historical result.** The rehasher and primitive integer semantics are absent. Thus the full-table insert path may be unreachable under intended invariants, but the visible code does not establish that. Negative-key modulo, zero capacity, integer overflow and recursive termination also need their actual contracts, not inferred Rust behavior.

**Recovery/design action proposed.** Recover the negative cases: full table, rehash failure, empty/malformed capacity, boundary keys and checked index arithmetic. Establish probe termination and slot validity before mutation. Do not port this text verbatim into the successor.

**Related records:** RC-050; RC-103; RC-104.

### RC-106 — Resize thresholds, recounting and rehash correctness are distinct collection obligations
**Source:** Bertram4.pdf p. 3, lines 96–99.  
**Historical evidence class:** PASTED_LOOM_SOURCE.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-HYPOTHESIS.  
**Priority/timing:** MEDIUM.

**What the source supports.** The comment says load greater than 0.75, while the code tests count×4≥capacity×3. Counting scans all buckets before insert; resizing delegates to loom_rehash_int.

**Present assessment, not a historical result.** The inclusive boundary is a source/comment mismatch to resolve, not automatically a bug. Recounting may dominate insertion even if probing is fast. No rehash preservation, allocation-failure or ownership behavior is supplied.

**Recovery/design action proposed.** Pin the threshold boundary and amortized versus worst-case claims; consider a validated cached size rather than assuming O(1) insertion. Require rehash to preserve all logical pairs and specified failure/ownership behavior. Test boundary load, duplicates and occupancy metadata independently.

**Related records:** RC-031; RC-036; RC-050.

### RC-107 — Pure collection algorithms plus a narrow Rust runtime are useful only with a representation bridge
**Source:** Bertram4.pdf p. 3, lines 96–99.  
**Historical evidence class:** PASTED_ARCHITECTURE_COMMENTS + CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** The collection layer is described as pure Loom control flow for probing/counting/resize decisions, with Rust FFI supplying hash/rehash primitives.

**Present assessment, not a historical result.** This is a plausible separation, but the meaning of vectors, mutation, pointer ownership and FFI failure remains part of correctness. A proof about abstract pairs does not certify the particular layout or foreign routine.

**Recovery/design action proposed.** Preserve an abstract collection specification and a separately checked representation/FFI contract. Implement library logic in Loom when supported, without skipping runtime foundations or forcing self-hosting before the required authority chain. Keep AOT/JIT/runtime obligations intact.

**Related records:** RC-049; RC-050.

### RC-108 — Planned tool calls and echoed approvals are not execution evidence
**Source:** Bertram4.pdf pp. 3–5, lines 110–147 and 191–200.  
**Historical evidence class:** HISTORICAL_PLANNING_TEXT + SELF-CORRECTION.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-PRINCIPLE.  
**Priority/timing:** VERY HIGH.

**What the source supports.** The conversation repeatedly lists intended read/write calls, later explicitly recognizes that HASH_RELATION_ANATOMY.md was not actually written, and nevertheless contains descriptions of completed work.

**Present assessment, not a historical result.** This is a valuable record of report/act confusion. Quoted tool payloads are not tool results; an assistant repeating another assistant's approval is not independent review or an owner decision. The source's repeated planning blocks are treated as historical text, not instructions to execute now.

**Recovery/design action proposed.** Track proposed, invoked, completed, artifact-observed and independently-validated events separately. A status update cannot fill an absent command result or file hash. Preserve contradictory reports for later source discovery rather than resolving them in favor of success.

**Related records:** RC-037; RC-051.

### RC-109 — Archived proof targets require explicit migration, not transferred badges
**Source:** Bertram4.pdf p. 3, lines 94–110; p. 4, line 127.  
**Historical evidence class:** REPORTED_TARGET_CHANGE.  
**Disposition:** RECOVER-PRINCIPLE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH.

**What the source supports.** dragon_helpers.loom is reported archived and hashmap.loom becomes the new target, while the narrative carries forward Diamond Code language.

**Present assessment, not a historical result.** Even an actual proof of one declaration would not attach to another by replacing a filename or target label. Here the first proof was only a template/tag story, which makes automatic transfer especially misleading.

**Recovery/design action proposed.** Preserve retired subject identities and their exact status. A successor target needs its own instantiated obligations and evidence. Add stale-target controls to the migration/evidence adapter without reopening old authority scopes.

**Related records:** RC-014; RC-037; RC-086.

### RC-110 — Warnings reveal specific audit targets, not automatic proof of reachable bugs
**Source:** Bertram4.pdf p. 2, lines 44–47.  
**Historical evidence class:** PASTED_BUILD_DIAGNOSTICS.  
**Disposition:** RECOVER-NEGATIVE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH.

**What the source supports.** The excerpt contains unreachable fallback arms returning Ok(true) for an unknown bound type, plus unused optimized_node, propagation_results, repaired and filtered results.

**Present assessment, not a historical result.** The Ok(true) branch was reported unreachable for the then-closed enum; it is not evidence that unknown bounds were actually accepted. It is still a dangerous future-extension default. Unused results might be intentionally informational or might reveal a disconnected transformation/filter, so the caller must be inspected.

**Recovery/design action proposed.** Target future recovery audits at fail-open defaults and ignored semantic outputs. Require exhaustive supported-case handling, and distinguish optional metrics from required accepted-result consumption. Preserve full diagnostics and source versions before attributing behavior.

**Related records:** RC-027; RC-036; RC-050.

### RC-111 — A categorical diagnosis cannot explain a Rust build error without a source dependency trace
**Source:** Bertram4.pdf p. 5, lines 203–205 and 227–230.  
**Historical evidence class:** UNSUPPORTED_DIAGNOSIS.  
**Disposition:** RECOVER-NEGATIVE.  
**Priority/timing:** MEDIUM.

**What the source supports.** The response speculates that the new independence oracle made detectors.rs ill-typed or dependent even though the actual compiler error has not been read.

**Present assessment, not a historical result.** This is conjectural debugging prose, not an error cause. A Rust type/build failure needs the actual diagnostic and changed call/type dependency; a runtime mathematical oracle cannot be assumed to have caused it merely because the concepts sound related.

**Recovery/design action proposed.** Recover full diagnostics first, identify the source-level dependency and reproduce under pinned inputs. Keep candidate explanations separate from confirmed causes.

**Related records:** RC-037; RC-050; RC-108.

### RC-112 — ATLAS has a useful common-IR ambition, but the PDF is not a verified transpiler
**Source:** Bertram4.pdf p. 5, lines 211–224; p. 6, line 235.  
**Historical evidence class:** ARCHITECTURE_NOTE + STATUS_TABLE.  
**Disposition:** RECOVER-HYPOTHESIS; HISTORICAL-POINTER.  
**Priority/timing:** LATER.

**What the source supports.** ATLAS proposes language-specific frontends, a shared categorical IR and emitters for Loom/Logos/Weft plus several other targets.

**Present assessment, not a historical result.** The architecture and named modules are recovery evidence. The note does not supply full parser/IR/emitter bodies or demonstrate preservation for all advertised source languages. Its own status table includes lite subsets, a Rust skeleton and TODO parsers.

**Recovery/design action proposed.** Preserve future importer seams around a checked semantic IR. Select one source fragment at a time with supported features, rejection behavior and observable semantics. Do not revive ProgramCausalGraph or claim arbitrary-source translation from the architecture diagram.

**Related records:** RC-012; RC-026; RC-050.

### RC-113 — The Trinity can survive as three semantic views rather than three required languages
**Source:** Bertram4.pdf p. 5, lines 211–223.  
**Historical evidence class:** DESIGN_SKETCH.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** The historical Trinity separates .loom structures, .logos reasoning and .weft effects, with L/O/W and their seven nonempty combinations. The proposed rationale is What/Why/How separation.

**Present assessment, not a historical result.** Separating mathematical content, evidence and executable effects is useful. It does not require independent source languages, files, runtimes or duplicated authorities. The seven mode combinations follow from choosing nonempty subsets of three labels, not a theorem about every program.

**Recovery/design action proposed.** Retain separate record kinds and projections in one coordinated authority model. Preserve an optional future serialization/export split, but do not create Logos/Weft parsers or new phase gates now. Invalidation must still cross view boundaries when dependencies change.

**Related records:** RC-014; RC-020; RC-026.

### RC-114 — IR family tags should be capability evidence, not whole-language equivalences
**Source:** Bertram4.pdf p. 5, lines 213–222.  
**Historical evidence class:** CLASSIFICATION_TABLE.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**What the source supports.** Rust is assigned to SMCC, Haskell to CCC, SQL/Prolog to Allegory and other sources to effect/dependent families with confidence stars.

**Present assessment, not a historical result.** The table offers useful hypotheses about fragments, not complete language semantics. A language may mix value, resource, control and logical features. As one externally checked example, SQL SELECT ALL retains duplicates, so a set-relation interpretation is not automatically a correct SQL translation.

**Recovery/design action proposed.** Classify bound constructs and verified fragment capabilities rather than trusting a file extension. Preserve multiplicity, evaluation, effects and resource contracts. A categorical classification never licenses erasing unsupported source behavior.

**Related records:** RC-001; RC-008; RC-012. **External checks:** EXT-07.

### RC-115 — The Stack/Imperative routing mismatch is a concrete recovery test
**Source:** Bertram4.pdf p. 5, lines 213–223.  
**Historical evidence class:** INCONSISTENT_DESIGN_TABLES.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-EXPERIMENT.  
**Priority/timing:** MEDIUM.

**What the source supports.** The seven-family diagram lists Stack but not Imperative; the later mapping/match includes Imperative and omits a Stack branch, while Stack output remains an open question.

**Present assessment, not a historical result.** No actual AtlasNode enum or compiled route_to_trinity implementation is supplied, so this is a documentary exhaustiveness gap, not a proven Rust compile error. It is exactly the kind of omission a total routing table should reveal.

**Recovery/design action proposed.** For any later importer, bind the supported family/feature inventory and mechanically check every route, including explicit Unsupported. Do not silently redirect an unhandled family to a convenient output.

**Related records:** RC-027; RC-050; RC-112.

### RC-116 — Multi-file translation needs identity-bound dependencies and explicit unsupported outcomes
**Source:** Bertram4.pdf p. 5, lines 221–223.  
**Historical evidence class:** MANIFEST_EXAMPLE + OPEN_QUESTIONS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**What the source supports.** manifest.atlas records source, mode, timestamp, output files and cross-file uses. Incremental single-function transpilation and effect inference remain open questions.

**Present assessment, not a historical result.** The manifest is useful provenance but filenames and a timestamp do not establish complete semantic dependencies or the exact source fragment. Splitting data/proof/effect outputs can make cross-file invalidation more important, not less.

**Recovery/design action proposed.** Bind exact source/importer/profile, resolved references, exported obligations, generated outputs and dependency closure. Keep timestamps out of mathematical content identity. Preserve semantic-only unsupported declarations only where an explicit policy allows it; do not claim executable translation after dropping them.

**Related records:** RC-024; RC-037; RC-113.

### RC-117 — Parser and emitter names are a recovery inventory, not completed coverage
**Source:** Bertram4.pdf p. 5, line 222.  
**Historical evidence class:** REPORTED_COMPONENT_STATUS.  
**Disposition:** HISTORICAL-POINTER; RECOVER-EXPERIMENT.  
**Priority/timing:** LATER.

**What the source supports.** The note lists parse_typescript/python/java/go/c as existing lite subsets, parse_rust as a skeleton, parse_haskell/sql as TODO, and emit_loom/logos/weft as existing. emit.rs and other emitters are discussed separately.

**Present assessment, not a historical result.** These statuses apply only to the historical report. No corresponding full source is recovered here, and no present implementation state follows. Distinguish source-paste recovery from a filename/status report.

**Recovery/design action proposed.** Add the exact basenames to the source-search inventory with their evidence class. Seek tests and source independently before selecting reuse. Do not fill an absent parser body from its expected behavior and call that recovered code.

**Related records:** RC-050; RC-054; RC-112.

### RC-118 — Preserve alternate targets without confusing them with Loom backend authority
**Source:** Bertram4.pdf p. 5, line 222.  
**Historical evidence class:** REPORTED_LEGACY_EMITTERS.  
**Disposition:** HISTORICAL-POINTER; RECOVER-HYPOTHESIS.  
**Priority/timing:** LATER.

**What the source supports.** emit_par and emit_picat are described as valuable alternate emitters; emit_c is called an escape hatch and emit_typescript a possible deprecation target.

**Present assessment, not a historical result.** These are concrete recovery leads. Their presence would not establish production Loom AOT, nor justify removing one target because the Trinity looks cleaner. Their respective semantics and actual source coverage remain unknown.

**Recovery/design action proposed.** Keep a separate target capability/recovery inventory. An alternate emitter later needs its own translation/runtime contract. Preserve the existing importance of AOT and native backends without treating a historical C-emitter label as proof that they are implemented.

**Related records:** RC-049; RC-050; RC-112.

### RC-119 — Elvenry human-guided search is a research candidate, not a solved reduction
**Source:** Bertram4.pdf p. 5, lines 205–211 and 225.  
**Historical evidence class:** GAME_COMPUTATION_DESIGN.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** LATER.

**What the source supports.** Elvenry maps survey/sense/commit/resolve actions to search-space visualization, branch selection and validation; a Weave puzzle is proposed for SAT, planar SAT or coloring.

**Present assessment, not a historical result.** This is a separate historical game/research concept, not an assertion about Greg's other game projects. A visual puzzle must preserve the exact mathematical instance and provide a checked mapping between player actions and candidate solutions. Merely resembling a graph does not supply that reduction.

**Recovery/design action proposed.** For future experiments, bind the original instance, display/interaction transformation, allowed moves and independently checked decoded witness. Keep multiple candidate puzzle reductions and their exact variants explicit. None becomes a compiler or W2 prerequisite.

**Related records:** RC-016; RC-041; RC-050.

### RC-120 — A satisfying assignment, an UNSAT proof and distributed search progress are different products
**Source:** Bertram4.pdf p. 5, lines 207–211 and 225.  
**Historical evidence class:** GAME/DISTRIBUTED_VALIDATION_PROPOSAL.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH FOR FUTURE RESEARCH.

**What the source supports.** Easy cases are locally checked, hard cases use human intuition, and massive boss fights supposedly produce community refutation proofs.

**Present assessment, not a historical result.** A valid assignment witnesses satisfiability. Failed branches, collective effort or time spent do not by themselves establish unsatisfiability. Distributed fragments need explicit coverage/composition and a checker before they become a refutation.

**Recovery/design action proposed.** Distinguish witness, checked refutation, heuristic hint, partial search certificate and measured work. Bind subtask identity, replay/deduplication, coverage and merge policy. Preserve NotEstablished and interruption rather than rewarding unproved answers as proofs.

**Related records:** RC-013; RC-016; RC-035.

### RC-121 — Useful human computation and the economic layer need independent justification
**Source:** Bertram4.pdf p. 5, lines 205–223.  
**Historical evidence class:** RESEARCH/ECONOMY_DESIGN + EXPLICIT_ANTI_GOALS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-PRINCIPLE.  
**Priority/timing:** LATER.

**What the source supports.** The game proposal links compute to rewards and a later chain layer, while ATLAS Internal explicitly excludes economic/consensus/token concerns.

**Present assessment, not a historical result.** Player engagement, useful solved problems, valid evidence and an economic reward are different claims. No useful-work comparison, security model or economic evidence is supplied. The explicit internal-engine/economic-layer separation is worth preserving.

**Recovery/design action proposed.** Keep compiler/solver correctness independent of rewards. Future human-computation work needs consent, resource limits, privacy, task relevance, abuse/replay resistance and comparison against ordinary automated baselines. No currency, consensus or external compute dependency is selected for near-term Loom.

**Related records:** RC-015; RC-037; RC-047.

### RC-122 — NPC graphs and sheaf/blackboard modules are leads, not mathematical cognition
**Source:** Bertram4.pdf p. 5, lines 210–211 and 223–224.  
**Historical evidence class:** DESIGN_SKETCH + MODULE_DECLARATIONS.  
**Disposition:** HISTORICAL-POINTER; RECOVER-HYPOTHESIS.  
**Priority/timing:** LATER.

**What the source supports.** NPC interaction is described as graph navigation; a small module list exposes sheaf, stalk, blackboard, types, agent, registry, agents and services, re-exporting Blackboard and CellularSheaf. NONPARAMETRIC_IMPLICATIONS.md is referenced.

**Present assessment, not a historical result.** A programmed social state graph is a plausible game mechanic; it does not establish a model of human persuasion or a learned intelligence. Module names alone do not establish sheaf restrictions, gluing laws or agent integration. The namespace containing this final module list is not supplied.

**Recovery/design action proposed.** Retain exact names and the NPC state-transition hypothesis. Seek actual schemas and laws before mathematical classification. Keep a future coordination/blackboard design separate from any asserted sheaf semantics.

**Related records:** RC-012; RC-048; RC-059.

# 10. Updated recovery lists and priorities

## 10.1 Preserve now as contract questions, not new implementation prerequisites

RC-079 (transactional optional failure), RC-083–RC-088 (no metadata-to-proof promotion), RC-089 (exact dependency explanations), RC-095–RC-098 (identity/context/relation separation), RC-103–RC-105 (explicit absence and carrier fidelity), RC-108–RC-110 (source-bound execution and ignored-result audit), RC-113 (separate semantic views).

## 10.2 Formalize later when the owning capability is proposed

RC-073–RC-078 (scoped search strategy and applicability), RC-091–RC-096 (lawful optics and focus), RC-097–RC-102 (relation composition/access methods), RC-107 (collection/runtime refinement), RC-112–RC-118 (source translation), RC-119–RC-122 (game/research/agent directions).

## 10.3 Additional claims quarantined as authority

Self-awareness from comments; generic quadratic optimal greedoid search; safety predicates automatically forming a matroid; universal NEVER COMBINE based on an unshown reduction; mock imported nodes treated as checked theorems; proof tags or sorry templates treated as binary guarantees; a simulated oracle treated as rejecting invalid transforms; lens composition inferred from a constructor; converse treated as symmetry; zero-cost indexed inversion without a representation; universal source-language routing from confidence stars; game activity treated as an UNSAT proof; module declarations treated as sheaf laws. These are cross-references to the substantive new entries, not additional counted records.

## 10.4 Additional source/artifact search inventory

Every path below is a historical locator, **not confirmation that the file currently exists**. Unqualified basenames retain that uncertainty. Repeated copies and proposed tool payloads are not independent source evidence.

| Locator | Pages | What is actually supplied | Recovery treatment |
|---|---|---|---|
| `src/compiler/optimizer/mod.rs` | p. 1 | substantial pasted wrapper and tests | recover text as historical; no old implementation revival |
| `src/compiler/optimizer/level1.rs; level2.rs` | pp. 1, 3, 5 | imports, method names and reports; oracle body absent | seek exact source, not narrative reconstruction |
| `greedoid_matroid_notes.md` | p. 1 | referenced mathematical notes only | review actual theorem hypotheses if recovered |
| `src/compiler/introspection; ComptimeIntrospection` | p. 1 | type/interface reference | recover scope of actual introspection |
| `src/egraph; EGraphOptimizer/EGraphMode` | p. 1 | calls/re-exports only | audit failure atomicity and supported rules if recovered |
| `src/warp/pathologist.rs; CausalTrace` | p. 2 | tag-consumer/test references | metadata parser, not proved semantic bridge |
| `src/bin/warp.rs; warp sim` | pp. 1–3 | reported simulation/visualization | pin simulation inputs; do not infer proof |
| `src/warp/lens.rs` | p. 2 | NameLens code and LoomTelescope skeleton, repeated | not a demonstrated lawful composition library |
| `src/warp/zipper.rs; src/warp/ast.rs; WarpNode` | p. 2 | referenced types plus Entity destructuring | snapshot/hash domain unresolved |
| `telescope.rs; TelescopicView` | p. 2 | proposed filename/type; path/body unestablished | do not invent an implemented module |
| `stdlib/algorithms/dragon_helpers.loom` | pp. 2–3 | reported target then archived; body absent | retain target history, no proof transfer |
| `stdlib/collections/hashmap.loom` | p. 3 | substantial source fragment, reported 1–108 file inspection | recover zero/full-table/rehash counterexamples |
| `loom_rehash_int; loom_hash_*; loom_rehash_*` | p. 3 | FFI calls/comments without bodies | runtime contract and failure behavior unresolved |
| `tests/verify_proof_binding.rs` | pp. 2, 5 | test body/name in narrative | parser extraction test only |
| `tests/verify_oracle.rs` | p. 5 | claimed creation; exact test body absent | no reproduced rejection evidence |
| `PROOF_CERTIFICATE_TEMPLATE.md` | p. 2 | visible template with sorry and placeholder identities | documentation example, not certificate |
| `LOOM_AXIOM_HEATMAP.md` | p. 3 | reported artifact and coverage | recover proof-status visualization goal |
| `HASH_RELATION_ANATOMY.md` | pp. 3–4 | intended write, explicit nonexecution admission, later pasted text | artifact text recoverable; original write history unresolved |
| `src/loomlab/decomposer.rs` | p. 2 | warning excerpts at reported lines 1470, 1636, 1647 | unreachable success fallback, not shown runtime acceptance |
| `src/loomlab/controller/explore.rs` | p. 2 | unused filtered result around reported line 359 | audit whether result is required if source returns |
| `src/compiler/comptime.rs` | p. 2 | unused optimized_node around reported line 102 | consumer-use question, no inferred defect |
| `src/pathfinder/classifier/detectors.rs` | p. 5 | named in unexplained build failure | need actual diagnostic and dependency trace |
| `parse_typescript.rs; parse_python.rs; parse_java.rs; parse_go.rs; parse_c.rs` | p. 5 | reported lite parsers; containing directory unspecified | reported coverage only |
| `parse_rust.rs; parse_haskell.rs; parse_sql.rs` | p. 5 | Rust skeleton; Haskell/SQL TODO according to table | no parser bodies recovered |
| `emit_loom.rs; emit_logos.rs; emit_weft.rs` | p. 5 | reported existing emitters | locate source and semantic fragment |
| `emit.rs; emit_par.rs; emit_picat.rs; emit_c.rs; emit_typescript.rs` | p. 5 | reported legacy targets and preferences | do not discard target directions without source review |
| `manifest.atlas` | p. 5 | example manifest text | dependency/provenance idea, not installed format |
| `NONPARAMETRIC_IMPLICATIONS.md; ATLAS_ECONOMIC.md` | p. 5 | referenced documents only | NPC/economic directions separate from compiler |
| `sheaf; stalk; blackboard; types; agent; registry; agents; services` | p. 5 | module declarations with unknown containing namespace | no mathematical sheaf or agent semantics recovered |
| `Blackboard; CellularSheaf` | p. 5 | re-export names only | preserve exact search terms, not implemented laws |

## 10.5 Reader caution: preserve the idea, not a mandatory implementation

An evidence dependency view does not demand a graph UI. A relational model does not demand a new database. A bounded candidate generator does not demand a matroid. A lawful optic does not demand dependent sorts. Separate structure/proof/effect records do not demand three languages. Human-guided search does not demand an economy. These separations retain the long-term ambition while keeping near-term work bounded.


# 11. Bertram4 — implications for near-term Loom design

**Status:** reviewer proposals derived from historical recovery; no owner decision, source implementation, conformance transfer or roadmap gate completion.

## Recommendation

**Keep the nondependent Sorts / partial-Horn direction and exact finite F01–F05 envelope. Change the emphasis of the upcoming foundation work: make evidence-to-subject binding, code realization, relation constraints and transactional failure behavior concrete before expanding the catalog or adding new importers.**

The strongest recovered ambitions are a navigable explanation of why a result is accepted, an explicit relationship between mathematical relations and physical indexes, and multiple source frontends sharing checked semantics. None requires reviving the two-level matroid/greedoid optimizer, a dependent telescope language, mandatory Logos/Weft files, or a general HashRelation store.

This is a reassessment of the next contracts and tests, not permission to delay current R1/W1 while research architecture is built. The available selection payload still treats finite-model admission, persistent identities, realization, query capacity and source execution as separate capabilities. [CUR-01]

## 1. Make evidence binding the first concrete contract review

**Why:** Bertram4's supposed proof chain is built from mock ingestion, a tag-presence test, a template containing `sorry`, and an oracle described in the transcript as simulated. This is historical evidence of how a visible association can be mistaken for verification. [RC-083–RC-088]

**Near-term change in emphasis:** in the proposed Kernel/schema and A03/A04 contracts, spell out exactly which checked constructor establishes an instantiated claim and which establishes model authorization. Keep documentary anchors, requested theorem links, parsed names and experimental metadata outside that authority.

Add targeted negatives when those APIs are implemented: unchanged metadata on a modified subject; evidence for the wrong model/operation/context; an unsupported method label; a fake successful validation flag; and an incomplete obligation inventory. If the language does not admit proof tags, leave them inert rather than introducing a tag system for the test.

Do not implement broad Lean import to solve this. The finite-only policy already provides the right narrow testbed. Future imported theorems need their own exact declaration/dependency and logic-translation contracts.

**Owning work:** proposed Kernel/schema successors, A03/A04; later W2-ALG. No new global gate.

## 2. Specify A07's decisive negative before choosing executable realizations

**Why:** a function that always returns the empty list can satisfy associativity and sorted-output properties while failing the intended append/merge behavior. BoolAnd and BoolOr can each form a monoid with different units but cannot be substituted merely because both are monoids. [RC-087; conceptual probes]

**Near-term change:** make the execution contract's acceptance statement two explicit things:

```text
The model interpretation satisfies the selected theory.
The selected source/primitive realizes that exact interpretation.
```

For optimization, require the additional exact source-to-candidate correspondence and operational conditions. Theory membership alone is not that correspondence.

Plan an A07 mutation that replaces a selected AND implementation with OR while retaining a lawful model label, and demand rejection of the mismatched table/operation binding. Test the nullary `one()` declaration separately from a matching constant and preserve F05's False-only source domain even when the implementation body can return True for both Bool inputs.

This is earlier specification of realization, **not a demand to implement A07 before W1/W2 prerequisites**. It also does not invalidate the accepted bounded mathematics.

**Owning work:** A07 and the new local-static-algebra execution contract; W2-ALG realization and W2-GEN consumers.

## 3. Preserve relation semantics without committing to HashRelation storage

**Why:** the old proposal bundles relation, function, bijection, reverse index and symmetric relation into one name. [RC-097–RC-102]

**Near-term change:** in A02/A03/schema, keep these separate:

| Property | Meaning |
|---|---|
| Relation | A specified extension over an ordered carrier tuple |
| Functionality | At most one output for each admitted argument tuple |
| Totality/exact domain | Which arguments have an output |
| Injectivity | At most one argument for a given output under the named relation |
| Physical index | An access path whose contents and lifetime are validated |

The converse of a relation always swaps roles; it does not necessarily yield a single-valued function. Two cities may have the same weight. A general relation must not acquire a uniqueness constraint simply because the implementation desires inverse `get`.

This reinforces the selected distinction between operation graphs and relation tables. It does **not** select a new public binary-relation fixture or generic relation library beyond F01–F05. A tiny nonfunctional relation is a useful later schema conformance example, conditional on the relevant form being admitted.

For the known Bool admitted-query InputLimit, an exact typed-reference representation is a candidate. Compare actual query/lifetime/collision/peak-memory behavior; do not call inversion or reference traversal free. No generic database is required to represent five exact models.

**Owning work:** A02/A03/A04/A06/A09 and the schema/storage successors.

## 4. Treat navigation, editing and evidence invalidation as separate interfaces

**Why:** the visible NameLens preserves body_hash while changing a name, and LoomTelescope only stores two lenses. The historical report treats that as completed proof-preserving composition. [RC-091–RC-096]

**Near-term change:** state the dependency inputs of each proposed identity. A display-label change need not invalidate a semantic fact if the fact never depended on it. A declaration/owner/model/domain change must not retain a proof merely because some unchanged body hash survives.

Favor a **read-only explanation path** over a write-through evidence editor: given an authority, show its exact subject, obligations, method, assumptions, dependencies and applicable consumers. Produce this from existing records so it is not another source of truth. A bounded textual view is enough; the Galaxy View is optional later.

If editing support is added, a focus handle identifies a snapshot and occurrence. A setter produces a private candidate; required validation still precedes publication. Lens laws, frame conditions and proof reuse are separate. A composed focus is not a dependent telescope, so this does not reopen dependent sorts.

**Owning work:** A01/A04/A06 identity and publication contracts; diagnostics as a consumer, not a new execution prerequisite.

## 5. Preserve safe optional optimization, not a mathematical-label firewall

**Why:** the pasted optimizer logs an e-graph error after passing a shared mutable graph to the callee. No rollback is visible, although the absent callee might be atomic. The matroid/greedoid ban also outruns the shown mathematical assumptions. [RC-075–RC-080]

**Near-term change:** carry a review question into the future optimizer contract: after any optional failure, which exact validated predecessor is retained? Require a failure-after-mutation test of the actual candidate boundary. Distinguish no rewrite, rejected candidate, resource interruption and accepted transformation.

Do not require a matroid model for ordinary safe candidate selection. Use a certified matroid algorithm only when its ground set, axioms, objective and oracle bounds are independently established. Sequential scheduling can remain a useful policy without being a theorem about optimality or tractability.

**Owning work:** future checked optimizer/OriginalRetained contracts under their own authority. **Do not reopen or edit frozen compiler R1 based on this PDF.**

## 6. Keep the Trinity as a separation of concerns, not a three-language commitment

**Why:** ATLAS correctly notices structure, reasoning and effects are different concerns, but extrapolates to a universal source-language classification and compulsory .loom/.logos/.weft routing. [RC-112–RC-118]

**Near-term change:** maintain separate semantic/evidence/execution records in one coordinated model, and avoid claiming that a particular filename or source-language family selects semantics. Optional views or export files can be introduced later. No Logos or Weft parser is necessary for the finite local-algebra milestone.

Keep an importer boundary that can preserve unsupported semantic content only under an explicit profile, or reject it. Cross-language source order, multiplicity, effects and runtime behavior cannot be erased by classifying a file as CCC or Allegory. The Stack/Imperative mismatch in the historical table makes a good later total-routing regression.

**Owning work:** foundational schema/erasure contracts preserve the separation now; actual ATLAS frontends and alternate emitters remain historical-recovery/future work. Do not confuse a C-emitter lead with completed AOT.

## 7. Preserve the collection and game examples as later consumers, not today's scope

Zero-key occupancy, missing-value zero, full-table probe failure and rehash preservation are useful future Map/AVS tests. They reinforce complete carrier interpretation and explicit absence. The historical HashMap body is not ready to restore verbatim. [RC-103–RC-107]

Elvenry supplies a separate later human-guided search idea. Its puzzle encoding must preserve an exact instance; valid assignments, refutations, branch hints and resource receipts need different result types. An economic reward never supplies mathematical truth. Keep those requirements in research records without adding gameplay, tokens, distributed evidence or general solvers to Foundation/W2. [RC-119–RC-122]

## What this changes in the next work package

For the proposed `LOOM-LOCAL-ALGEBRA-FOUNDATION-1` batch, retain the existing deliverables and attach a small historical-regression cross-reference rather than creating another umbrella revision cycle:

| Existing deliverable | Concrete addition or confirmation |
|---|---|
| Kernel/evidence successor | Metadata cannot mint authorization; subject/obligation and dependency binding are explicit |
| Schema successor | Relation constraints are separate from access paths; body/owner/display dependencies are declared |
| Storage successor | Private candidate publication, exact-reference lifetime and independently reconstructed indexes |
| Local-algebra execution contract | A07 rejects lawful-but-wrong implementations; partial domain remains use-bound |
| Migration/disposition record | No tag, mock, old name or same-spelled gate transfers evidence |
| Acceptance plan | Named capability-specific positives plus falsifying controls; no count-based assurance |

The old formal profile, five-model scope, version-scoped MG4 preservation and measured query limitation stay intact. No new owner approval is implied.

## Minimal follow-through

After the exact owner selection and documentary authorization, Codex should map the six confirmations above to the actual owning clauses, mark what is already covered, and add only genuinely missing details. Return a compact coverage table and the existing planned postimages. Do not open a new full-language, e-graph, UI, multi-frontend, HashRelation or dependent-sort project.

When later source implementation is separately authorized and prerequisites hold, retain the sequence: W2-ID declaration/context/reference validation → W2-ALG finite interpretation and certification → realization/generic carriage → real source vertical. An identity record is not satisfaction authority, and a model certificate is not code realization.

**Bottom line:** Bertram4 argues for making the current boundaries testable, not for expanding them. Its positive research ideas should remain future consumers of a small, explicit and auditable core.


# 12. Sources, verification and preservation

## 12.1 Exact input identities

| Input | Bytes | SHA-256 |
|---|---:|---|
| `Bertram3.pdf` | 837709 | `74b8630ab1ee4ca648851cb216e02a9a74963aa8e6d9e607643654e8eb7d1636` |
| `Bertram4.pdf` | 768647 | `24abf3d841c36ed6b126906ddc78489fa1bb7f057f00b9682c222c9d57a40194` |
| Prior ledger v0.1-draft.1 | 37102 | `403fb3cd04bd072c53dc755a1614ecab32c661e510eb2bae6e6c864880cbb87e` |

Source anchors `BR4 p. N, lines X–Y` refer to the numbered transcript supplied with Bertram4.pdf in this conversation (citation base turn63file0). Page number plus named code/function or phrase is the portable locator; extraction line numbers may change in other tools. BR3 locators retain the previous edition's page references. CUR-01 is the local-algebra selection/adapters in the prior reviewed R1 package; it is used only for the design comparison, not to assert the live repository state.

CUR-01 source archive: `Loom-Local-Algebra-Selection-1-R1.zip`, SHA-256 `4a44299290a6184b43417d0b71f0698b82fae6280365e9f72a7043c98bb1a346`. Its selection payload and A01–A09 proposal identify the relevant boundaries. This task hashes the archive but does not repeat its package/semantic verification.

## 12.2 External primary references

These checks distinguish current assessment from historical claims. They are explanatory references, not Loom authority, new dependencies, or evidence that the historical tools ran. Consulted 2026-09-08. No broad mathematical literature completeness claim is made.

### EXT-01 — Lean language reference, “Validating a Lean Proof”

Checked only the distinction among theorem checking, transitive axioms/sorry and external trust. Not an audit of any historical Lean environment.

```text
https://lean-lang.org/doc/reference/latest/ValidatingProofs/
```

### EXT-02 — Taneli Mielikäinen and Esko Ukkonen, “The Complexity of Maximum Matroid-Greedoid Intersection and Weighted Greedoid Maximization” (2004 preprint)

The abstract states the oracle-model intersection and weighted-greedoid hardness results. No reduction from the historic optimizer was supplied or reconstructed.

```text
https://arxiv.org/abs/cs/0405094
```

### EXT-03 — J. Nathan Foster et al., “Combinators for Bidirectional Tree Transformations”

Consulted §§3.1–3.3, PDF pp. 6–7, including the rendered p. 6; lens laws/partiality inform terminology only. Its partial-equality conventions are not imported as Loom rules.

```text
https://www.cis.upenn.edu/~bcpierce/papers/lenses-toplas-final.pdf
```

### EXT-04 — CompCert manual, “CompCert C: a trustworthy compiler,” §1.2

Used as a precedent for explicitly scoped semantic preservation. CompCert’s undefined-behavior/refinement choices and proof boundary are not Loom authority.

```text
https://compcert.org/man/manual001.html
```

### EXT-05 — Agda 2.8.0 documentation, “Telescopes”

Confirms the dependent-binding meaning of telescope, distinct from a path of optics.

```text
https://agda.readthedocs.io/en/v2.8.0/language/telescopes.html
```

### EXT-06 — Boost.Bimap 1.72 documentation, “Controlling collection types”

Confirms that view operations and their cost depend on selected collection types; not a recommendation to use Boost in Loom.

```text
https://www.boost.org/doc/libs/1_72_0/libs/bimap/doc/html/boost_bimap/the_tutorial/controlling_collection_types.html
```

### EXT-07 — PostgreSQL SELECT documentation

Checked only duplicate-row behavior of SELECT ALL versus DISTINCT as a counterexample to treating all SQL as pure set relations.

```text
https://www.postgresql.org/docs/current/sql-select.html
```

## 12.3 Checks performed for this ledger revision

- Read the complete supplied Bertram4 transcript and inspected rendered pages 1–6. No OCR was used.
- Read/hash-checked the existing ledger and preserved an exact predecessor copy. RC-001–RC-072 and the earlier body remain unchanged; all added interpretation is in this revision's new sections.
- Appended RC-073–RC-122, updated the source inventory, priority/research cross-references and near-term assessment. Checked unique IDs and all local RC references.
- Ran ten independent explanatory Python probes. These are newly constructed examples, not execution/reproduction of any recovered Loom code. They demonstrate limits of generic inferences, not present compiler defects. Full source/results are supplied separately.
- Checked output structure, balanced code fences, UTF-8/LF text, index counts and source preservation. A check manifest binds the generated artifacts.

Not performed: historical Rust/Loom build, original command replay, Lean proof checking, live repository inspection, source restoration, production conformance, formal verification, adoption, owner selection, routing installation or gate completion. No claim is made that the PDF contains every lost file, that every reported feature existed, or that no additional defects remain.

The previous edition was not externally reverified wholesale. Its entries remain historical recovery notes rather than mathematical authority. New primary-reference checks apply only to the entries that cite them.


# 13. Rosalind recovery increment — reading the mechanisms on their own merits

**Source:** `Rosalind.pdf`, 63 pages. **Date of this increment:** 2026-09-10. This is a research/design recovery addition, not a successor language specification or an implementation instruction.

The earlier sections are preserved as the history of the first two recovery passes. Their strong warnings about evidence remain useful, but they should not determine the research merit of every later idea. A failed universal claim can contain a valid restricted construction. A poorly explained mechanism can be worth testing. Missing source can coexist with a coherent new design. Conversely, a working prototype can answer the wrong experimental question.

This increment therefore keeps three accounts separate in every new record:

1. **What the source actually says or shows.** A paste, proposal, user request or reported result—not an inferred implementation.
2. **The useful mechanism and its present reconstruction.** Where I supply a corrected definition, proof sketch or broader application, it is identified as new analysis rather than attributed back to the conversation.
3. **The experiment that could make the idea more credible or rule out that form.** Most are proposed. The eight small original probes in §18 are the only newly executed semantic experiments in this increment.

“Not compiler authority” is not a negative research score. Hypotheses, measurement policies, incomplete models and search heuristics can have legitimate uses before universal proof. Their consumers need the appropriate evidence standard. The positive aim is to let richer ideas advance without making their weakest historical explanation the acceptance contract.

## 13.1 What is distinctive here

Rosalind is not just another copy of the Bertram3 warnings. It supplies several substantial additional directions:

- **An Observatory separate from program synthesis.** Greg's explicit request is to study the relations among measurements, decision rules and the dynamics of the entire research system, temporarily keeping algorithm construction fixed. The repeated redirects on pp. 48–55 are evidence of that intended product boundary.
- **Representation-independent structural programming.** Borrowed buffer views and sequence elimination connect the same high-level interface to different physical representations. The source reaches beyond “everything is a tagged tuple” toward a useful design problem.
- **Intensional mathematical objects.** Concretization can be specified without enumerating all members. This matters directly to an encyclopedic MG and to usable partial analysis.
- **A concrete transported cost algebra.** The projective formula on pp. 14–15 has a valid core that can be derived independently. Correcting its carrier and its use in objectives makes it more useful, not less.
- **Counterexample-guided vocabulary refinement.** The Schism discussion asks whether a representation has hidden important distinctions and how new observations could improve the search language itself.
- **Controlled perturbation and boundary-conditioned composition.** The Hermit idea becomes a useful experimental family and admits an exact decomposition once the false additive shortcut is replaced.
- **A semantic junction for multiple backends.** CPU/hardware comparison is a reason to preserve control, mathematical shape and resource contracts separately from their realization—not proof that every graph can become a circuit automatically.
- **Structured changes and reproducible experimentation.** The later Warp, switchboard and calibration discussions propose ways to make intentions, actual computation, interventions and results inspectable.

These subjects can be assessed without subscribing to the transcript's anti-type rhetoric, claims of universal optimality, or anthropomorphic descriptions. They also do not depend on rejecting all of that rhetoric first. The records below lead with the mechanism worth retaining.

## 13.2 Overlap and provenance

The predecessor has 122 IDs, including the RC-060–RC-072 aliases. The Rosalind increment adds **69 records, RC-123–RC-191**. These are recovery units: some new concepts, some additional details of existing concepts, some concrete source leads, and some new formulations of older ideas. They are not 69 independent algorithms or discoveries.

The overlap is explicit in each record. In particular:

| Earlier thread | What Rosalind adds |
|---|---|
| RC-014/015/028: law, evidence and optimization | A user-defined-law promotion interface, generator/shrinker sketches, and a concrete path beyond primitive-only optimization |
| RC-009/010/024/026: equivalence and semantic lifting | Corpus-relative partitions, distinguishing observations, and a proposal to refine the vocabulary itself |
| RC-033/038/048/053: control and stagnation | Population-level dynamics, multi-timescale control, an explicit no-program-synthesis Observatory and intervention ablations |
| RC-040/041/057: generators and distributions | Hermit modifiers, distance/direction sweeps, cross-size allocation and a corrected exact boundary decomposition |
| RC-042/043/045: continued fractions | Explicit projective-addition coefficients and the need for distinct signed/unsigned quantity contracts |
| RC-049/107/118: realization and targets | Borrowed sequence views, physical-layout specialization, and a hardware backend control contract |
| RC-089/091/095/096/113: views and provenance | Cold mathematical payloads, semantic patches, change composition and readable/compact coordination views |
| RC-050/054/056/117: source recovery | A later direct AtomicModel interpreter report that changes the earlier claim that no independent semantics exists |

The initial merged specification, the long code pastes, and the later reports describe different eras. Repetition is not independent corroboration. In particular, an early assertion of an absent direct interpreter and a later table naming it are retained together, not reconciled by choosing the more confident passage.

# 14. Rosalind detailed records

## 14.1 Increment index

| ID | Recovered mechanism | Suggested timing |
|---|---|---|
| RC-123 | Resolve construction and elimination by semantic declaration, while leaving room for lawful views | Spec design now; implementation at the owning AVS/binding boundary |
| RC-124 | Scope-aware binding and intrinsic identity as a single semantic handoff | Binding and modules explanatory work now |
| RC-125 | Composing theory presentations without conflating extension, restriction and sum formation | MG/SSG/PSG design; broader forms remain conditional |
| RC-126 | User-defined algebra should eventually earn the same optimization opportunities as builtins | Design seam now; admitted methods grow separately |
| RC-127 | Generators and shrinkers are reusable mathematical testing interfaces | Research testbed, not a mandatory compiler dependency |
| RC-128 | Modular witness-oriented programming without putting every proof into a function header | Language/Modules/Theories narrative now; syntax selection later |
| RC-129 | Intensional concretization makes enormous mathematical sets usable without enumerating them | High-value semantic representation decision now |
| RC-130 | Representability, checkability, enumerability and executability are independent capabilities | MG and language-profile design now |
| RC-131 | A narrow FFI can expose semantic observations rather than opaque solver verdicts | FFI/realization contract design when its scope is entered |
| RC-132 | Borrowed buffer views can support zero-copy structural programs | Representation/FFI design; not current implementation authority |
| RC-133 | A sequence elimination contract can unify representations without adding a universal storage variant | Preserve the design option before representation contracts harden |
| RC-134 | Representation equivalence should state which costs and observations it preserves | Compiler correspondence narrative now |
| RC-135 | A semantic junction can support CPU, hardware and future backends without making them identical | Target architecture option now; backend implementation later |
| RC-136 | Ports, constructor identities and projection paths belong in the semantic graph interface | IR/interface comparison now |
| RC-137 | Hardware lowering needs control, valid-state and timing contracts—not just graph-shaped syntax | Future synthesis profile |
| RC-138 | An abstract arbitration protocol could connect actor mailboxes and hardware arbiters | Research/backend extension |
| RC-139 | Resource discipline is portable, but semantic use is richer than cleanup mechanics | Usage/Effects explanation now |
| RC-140 | Hot semantic indexes and cold proof payloads can make a large MG usable | MG storage/query design now |
| RC-141 | Compilation plans can be first-class, explained and experimentally compared | Compiler planning design, not mandatory extra passes |
| RC-142 | Find genuine restricted matroid models instead of imposing one on all compilation | Bounded mathematical experiment |
| RC-143 | Dependency-closed task prefixes provide another precise scheduling algebra | Bounded mathematical experiment |
| RC-144 | One semantic object can support multiple explicit graph projections | MG/SSG/PSG design now |
| RC-145 | Constructive reals as refinable protocols, including intervals and demand-driven comparison | Numeric contract research before its future implementation |
| RC-146 | Transported addition on bounded projective costs is a concrete reusable algebra | High-value mathematical model candidate; no numeric-default change |
| RC-147 | Costs, signed dual potentials, missing edges and infinity need distinct numeric contracts | Numeric/solver interface design |
| RC-148 | The Observatory is a distinct research product, not a crippled algorithm synthesizer | Research architecture now; implementation separate |
| RC-149 | Give every research metric a definition, dependency history, unit and observation cost | High-value interface design |
| RC-150 | A switchboard should disable execution pathways, not merely hide their logs | Preserve now for later experimental infrastructure |
| RC-151 | Experimental feature combinations need dependency rules without disabling correctness checks | Experiment-plan design |
| RC-152 | Study interaction effects rather than treating re-ignition as one inevitable ladder | Small future experimental design |
| RC-153 | The DiffEq Analyst can model the research process itself | Promising research track |
| RC-154 | Separate fast solver dynamics from slower curriculum and policy changes | Controller experiment design |
| RC-155 | Population distributions retain information that edge-wise averages erase | Bounded research comparison |
| RC-156 | Acquire informative measurements adaptively instead of computing every invariant | Research-method refinement |
| RC-157 | The Elevator is a reversible allocation policy, not a theorem of scale invariance | High-value future experiment |
| RC-158 | Counterexample shrinking should preserve the failure relationship, not just reduce N | Reusable experiment interface |
| RC-159 | Hermit injection is a controlled perturbation family worth prioritizing | Promising standalone research experiment |
| RC-160 | The Hermit admits an exact boundary-conditioned decomposition | High-value derivation and small oracle |
| RC-161 | Search for small boundary summaries when global problems decompose | SRE/algorithm-contract research |
| RC-162 | Curriculum and regime identity should include structure, not just vertex count | Research data-model design |
| RC-163 | Reproducible randomization needs independent streams and paired comparisons | Experimental infrastructure detail |
| RC-164 | Scheme-like multiplicity is a real representational distinction, not a hardness score | Long-term mathematical corpus and optional prober |
| RC-165 | Local-to-global compatibility can become a useful solution-composition interface | Bounded formal experiment |
| RC-166 | A morphism pool is a searchable catalog of composable interfaces | Future synthesis core |
| RC-167 | The later AtomicModel report is a concrete direct-interpreter recovery lead | High-priority source recovery |
| RC-168 | Values, predicates, ordering results and commands need different composition positions | Research IR and translator design |
| RC-169 | Tensor, shared-input fanout and competing search portfolios are separate operations | Synthesis/optimizer semantic contract |
| RC-170 | The Schism mechanism can learn a better abstraction vocabulary | High-value synthesis research |
| RC-171 | Separate exact rewriting from empirical strategy ranking and approximate behavioral grouping | Research architecture |
| RC-172 | Factor a selection heuristic into a structured query, and expose its tie and empty-set behavior | Useful bounded DSL candidate |
| RC-173 | Distinguish choosing an edge in a search branch from proving it necessary | Search-state contract |
| RC-174 | Lower bounds, incumbents and completed witnesses should have different solver interfaces | Solver measurement foundation |
| RC-175 | Use paired instrument calibration before interpreting a dramatic discovery statistic | Research verification method |
| RC-176 | Preserve falsified hypotheses as structured cases and search for valid restrictions | LoomLab hypothesis design |
| RC-177 | A law that is true abstractly still needs an operationally relevant interpretation | Compiler/realization interface principle |
| RC-178 | Research outputs can be useful at several evidence strengths without pretending they are all proofs | Evidence-envelope design |
| RC-179 | Preserve the relation between a design intention, a patch and its observed outcome | Tooling/recovery design |
| RC-180 | Typed semantic patches could make exploration and review more precise | Promising tooling prototype |
| RC-181 | Reversible patch records require preimages or genuinely invertible operations | Patch contract refinement |
| RC-182 | Commuting edits form a useful partial algebra for parallel work | Tooling experiment |
| RC-183 | Proof-carrying changes should name the property preserved, not advertise universal correctness | Long-term checked tooling interface |
| RC-184 | Calibrate agent roles by task outcomes and information separation | Optional engineering-process experiment |
| RC-185 | Compressed coordination vocabulary needs a readable expansion and exact referents | Optional interface experiment |
| RC-186 | A persistent blackboard should preserve disputed claims and their scope | Recovery/tooling principle |
| RC-187 | Self-hosting should expose useful semantics, not optimize a file-count target | Long-term compiler/library roadmap |
| RC-188 | Preserve recovered algorithms as independent assets even when the current parser is broken | Historical recovery now; execution later |
| RC-189 | Reconstructed categorical structure must retain exact owners, ports and remapped references | Near-term specification cross-reference |
| RC-190 | Keep inference failure, unsupported semantics and lexer nonprogress distinguishable | Compiler negative-test inventory |
| RC-191 | Research merit and implementation authority should be recorded on separate axes | Applies to this recovery increment |

## 14.2 Language, interpretations and implementation views

### RC-123 — Resolve construction and elimination by semantic declaration, while leaving room for lawful views
**Source:** Rosalind.pdf pp. 1–4; 6; 63.  
**Historical evidence class:** PASTED_SPECIFICATION + PASTED_CODE + DESIGN_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Spec design now; implementation at the owning AVS/binding boundary.  
**Earlier overlap:** RC-095; RC-096; RC-107.

**Source account.** The conversation notices that `Nil{}` and a nullary operation share syntax but play different roles, and locates a pattern parser that labels arbitrary structured syntax as a constructor. Later it proposes sequence views and semantic field projections.

**Useful mechanism / present reconstruction.** Retain a resolved declaration-kind distinction for the current constructor-pattern language. Do not turn that into the stronger, permanent claim that every useful pattern must inspect a physical tag. An explicitly admitted view can decompose another representation, but its domain, results, ordering, ownership and coverage claims need their own contract. This preserves the original useful goal—uniform structural programming—without treating arbitrary function calls as free inverses.

**Discriminating experiment.** Pair a real nullary constructor with a same-spelled computed operation and a shadowed identifier. Separately model a sequence destructor over a buffer. Check that changing physical representation does not silently change which source eliminations are admitted.

### RC-124 — Scope-aware binding and intrinsic identity as a single semantic handoff
**Source:** Rosalind.pdf pp. 2–4; 62–63.  
**Historical evidence class:** PASTED_BINDER_CODE + LATER_REDEVELOPMENT_ADVICE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Binding and modules explanatory work now.  
**Earlier overlap:** RC-024; RC-025; RC-116.

**Source account.** The early binder has prefix-based builtin recognition, global recursive function registration, and different iterative/recursive handling of `let`. The final pages recommend resolved intrinsic opcodes and scoped registration.

**Useful mechanism / present reconstruction.** The reusable idea is to resolve once, carry the exact declaration, and have downstream passes consume that result. The two shown `let` handlers offer a particularly concrete differential test: one registers the name before examining the initializer; the other visits the initializer first. Whether the source construct is recursive must be a declared rule, not an accident of traversal mode. Distinct scopes and occurrence contexts also matter when graph nodes are shared.

**Discriminating experiment.** Replay nested shadowing, `let x = x`, a local function escaping its declared scope, and user names beginning with a builtin prefix through both traversals. These are historical test candidates, not findings about the current binder.

### RC-125 — Composing theory presentations without conflating extension, restriction and sum formation
**Source:** Rosalind.pdf pp. 1–2; 10.  
**Historical evidence class:** PASTED_SPECIFICATION + MATHEMATICAL_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** MG/SSG/PSG design; broader forms remain conditional.  
**Earlier overlap:** RC-008; RC-112; RC-113.

**Source account.** The old specification proposes `Ring = AbelianGroup + MultiplicativeMonoid + distributivity`, removing zero from integers, conjunction of theories, and disjunction of representations.

**Useful mechanism / present reconstruction.** There is a substantial modular-language idea here: reusable structure builders rather than hand-written special-case structure kinds. But combining declarations, strengthening laws, restricting carriers, and making a coproduct are different operations. Removing zero, for example, can destroy closure of inherited addition; its operation domains must be reconsidered. Preserve builders as explicit, typed presentation transformations with inherited-member origins and generated obligations.

**Discriminating experiment.** Construct a shared-carrier additive/multiplicative presentation and check exact inherited identities. Compare restriction of multiplication to nonzero integers with restriction of addition. Keep this outside the selected single-parent inclusion profile until its own translation rules are chosen.

### RC-126 — User-defined algebra should eventually earn the same optimization opportunities as builtins
**Source:** Rosalind.pdf pp. 4–5.  
**Historical evidence class:** REPORTED_SOURCE_AUDIT + LAW_PROMOTION_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Design seam now; admitted methods grow separately.  
**Earlier overlap:** RC-014; RC-015; RC-028; RC-087.

**Source account.** The primitive-only optimizer audit motivates a Law Promotion Protocol: discover a user implementation’s applicable laws and supply compilation-local rewrite rules for its exact operation.

**Useful mechanism / present reconstruction.** Recover the positive capability, not just the warning about trusting an `impl` label. A user-defined operation with the necessary established mathematics and operational correspondence should not remain permanently second-class. Promotion can use finite exhaustive evidence, explicit derivations, or admitted structural construction rules; sampled tests can propose and falsify claims but do not supply universal equality. The rule instance binds the implementation, interpretation, assumptions and consumer use.

**Discriminating experiment.** Begin with a small user-defined finite operation and one actual rewrite. A lawful positive must transform; a rare failing input, wrong equality relation, stale implementation and incompatible failure behavior must not acquire that transformation permission.

### RC-127 — Generators and shrinkers are reusable mathematical testing interfaces
**Source:** Rosalind.pdf pp. 5; 9; 12; 58–59.  
**Historical evidence class:** PASTED_CONTRACT_SKETCH + EXPERIMENT_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Research testbed, not a mandatory compiler dependency.  
**Earlier overlap:** RC-016; RC-041; RC-119.

**Source account.** The proposed promotion protocol asks carriers to provide deterministic `generate(seed)` and optional `shrink(value)` operations. The elevator later depends on shrinking large failures.

**Useful mechanism / present reconstruction.** These interfaces can support both user diagnostics and research, provided generated values carry the invariants of the intended domain. A shrinker should preserve the exact failing proposition when used to explain a counterexample; a generator’s distribution and completeness claims remain separate. Different shrink relations can minimize size, description length, perturbation or witness support. This is more valuable than a fixed “100 tests” policy.

**Discriminating experiment.** Generate a constrained finite relation, find a law violation, and shrink it while retaining the violation and well-formedness. Compare arbitrary shrinking against domain-preserving shrinking. Record deterministic replay and cases where no smaller witness was found without claiming global minimality.

### RC-128 — Modular witness-oriented programming without putting every proof into a function header
**Source:** Rosalind.pdf pp. 61–62.  
**Historical evidence class:** USER_CRITIQUE + PROPOSED_LANGUAGE_INTERFACE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Language/Modules/Theories narrative now; syntax selection later.  
**Earlier overlap:** RC-086; RC-089; RC-096.

**Source account.** A late critique asks how separated carriers, structures and contracts reconnect ergonomically. The response proposes separate `verify`/`prove` constructs and a witness-producing step around sorting and minimum extraction.

**Useful mechanism / present reconstruction.** The valuable goal is an ordinary implementation plus separately attachable justification, with inference where an admitted method suffices and an explicit obligation when it does not. Distinguish a static derivation, a runtime checker that can fail, and a transforming operation such as sorting: none is interchangeable just because all can return a useful result. A minimum operation also needs nonemptiness; sortedness alone is insufficient. The proposed syntax is historical, not selected now.

**Discriminating experiment.** Explain three client paths: statically justified nonempty sorted input; an explicit runtime validation result; and actual sorting followed by a minimum call. Track failure, permutation preservation, nonemptiness and erasure, rather than assuming `prove_sorted` merely renames an arbitrary list.

### RC-129 — Intensional concretization makes enormous mathematical sets usable without enumerating them
**Source:** Rosalind.pdf pp. 6.  
**Historical evidence class:** GALOIS_MODULE_REPORT + MATHEMATICAL_QUESTION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** High-value semantic representation decision now.  
**Earlier overlap:** RC-009; RC-014; RC-016.

**Source account.** The conversion retains `alpha` and `is_consistent` while omitting factorial `gamma_enumerate`. The user explicitly asks whether a denotation remains available when its complete extension is not computed.

**Useful mechanism / present reconstruction.** Yes, a concretization can be specified as a set of states satisfying a relation, with membership, enumeration and solving exposed as separate capabilities. For an actual Galois connection, define the orders and the set-level abstraction—not just a map from one tour—and establish the adjunction. A membership implementation is not by itself that proof. This is an important route beyond finite tables while retaining precise meaning. EXT-R01 and EXT-R02 provide relevant abstraction/specification precedents.

**Discriminating experiment.** The new finite probe enumerates three undirected four-city tours, eight concrete subsets and 730 abstract edge states. It checks all 5,840 adjunction comparisons. This validates that bounded construction, not the historical module or every TSP abstraction.

### RC-130 — Representability, checkability, enumerability and executability are independent capabilities
**Source:** Rosalind.pdf pp. 6; 21–25; 62.  
**Historical evidence class:** SPECIFICATION/IMPLEMENTATION_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** MG and language-profile design now.  
**Earlier overlap:** RC-014; RC-027; RC-083; RC-113.

**Source account.** The transcript alternates between laws as definitions, executable consistency tests, absent enumeration, and delaying realization until an object is needed. It also proposes ghost-code small-instance checks.

**Useful mechanism / present reconstruction.** A mathematical object can be retained in MG even when Loom cannot execute its operations or enumerate its carrier. SSG can select an admitted reasoning profile; PSG can carry only the claims needed by a program. This does not require a single linear “verification level.” One object may have a checked statement, an unavailable enumerator, a finite testing oracle and no native realization. The old operational/denotational question is therefore a concrete architecture requirement, not philosophical decoration.

**Discriminating experiment.** Use one finite table and one predicate-defined relation with the same intended interface. Ask separately for storage, membership, enumeration, evidence checking and executable use. Reject unavailable requests specifically without discarding the representable mathematics.

### RC-131 — A narrow FFI can expose semantic observations rather than opaque solver verdicts
**Source:** Rosalind.pdf pp. 5–6; 47–48.  
**Historical evidence class:** FFI_INTERFACE_REPORT + CODE_REFERENCES.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** FFI/realization contract design when its scope is entered.  
**Earlier overlap:** RC-046; RC-107.

**Source account.** The historical lattice API exposes dimensions, edge states, iteration, force/dominate operations and extraction. The Galois module reasons over these observations in Loom rather than receiving a single Rust “do the mathematics” answer.

**Useful mechanism / present reconstruction.** The promising split is inspectable semantic computation over an explicitly modeled external state. “Six FFI functions” is not a meaningful quality threshold; one opaque oracle can hide more than many well-specified reads. A read protocol must identify the snapshot/epoch it observes, and an update must state which old facts become inapplicable. Low-level access is not automatically preferable to a well-verified higher-level primitive.

**Discriminating experiment.** Compute a simple lattice invariant in Loom-like reference code and compare it with an independently evaluated exact snapshot. Change the external state between reads to expose the need for a consistent observation or admitted state transition.

### RC-132 — Borrowed buffer views can support zero-copy structural programs
**Source:** Rosalind.pdf pp. 5–6.  
**Historical evidence class:** BUFFER_VIEW_DESIGN + EXPLICIT_NOT_IMPLEMENTED_REPORT.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Representation/FFI design; not current implementation authority.  
**Earlier overlap:** RC-097; RC-107.

**Source account.** The source proposes `BufferView { ptr, len, stride }`, handles into Rust-owned storage, and a virtual list backed by the buffer. It then explicitly reports that no Virtual variant exists in the inspected runtime.

**Useful mechanism / present reconstruction.** The missing implementation does not diminish the capability: one sequence algorithm could traverse a foreign buffer without allocating a cons cell per element. The view needs an exact element interpretation, bounds, alignment/stride rules, live root, mutation policy and escape contract. Empty views need not carry a dereferenceable element pointer. Copying a small view descriptor is distinct from copying the elements.

**Discriminating experiment.** Compare an owned linked sequence and a borrowed strided slice on the same finite contents. Count element copies and allocations separately; inject stale handle, invalid stride, short lifetime and mutation during traversal. No zero-copy or speed claim is inherited from the sketch.

### RC-133 — A sequence elimination contract can unify representations without adding a universal storage variant
**Source:** Rosalind.pdf pp. 5–6; 9.  
**Historical evidence class:** VIEW_PATTERN_AND_MONOMORPHIZATION_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Preserve the design option before representation contracts harden.  
**Earlier overlap:** RC-091; RC-092; RC-107.

**Source account.** Rosalind proposes separate LinkedList and VirtualList carriers implementing one Sequence interface, with match-like decomposition specialized to their representations.

**Useful mechanism / present reconstruction.** A grounded interface might expose an admitted `uncons` observation and laws relating it to an abstract finite sequence. This does not make a buffer literally the same AVS constructor family, and need not make arbitrary inverse-function patterns legal. Closed constructor matching and abstract view elimination should remain distinguishable. An enum, an explicit view syntax and static specialization are all legitimate alternatives; the historical categorical rhetoric does not eliminate any of them.

**Discriminating experiment.** Implement one summation/fold over two tiny reference representations, with a discriminator proving the buffer route does not materialize linked cells. Compare return values, selected evaluation/failure behavior and ownership, then separately measure the representation costs. EXT-R03 offers a broader pattern-matching research comparison, not selected Loom syntax.

### RC-134 — Representation equivalence should state which costs and observations it preserves
**Source:** Rosalind.pdf pp. 5–9; 57.  
**Historical evidence class:** CROSS_REPRESENTATION_DISCUSSION.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Compiler correspondence narrative now.  
**Earlier overlap:** RC-087; RC-099; RC-107.

**Source account.** The virtual-list discussion correctly notices different construction and tail costs, while other passages declare physical wire forks free or treat successful Rust compilation as complete semantic equivalence.

**Useful mechanism / present reconstruction.** Retain one abstract sequence meaning with multiple physical realizations, but state the applicable observation relation. A representation change can preserve values and lifetime guarantees while changing allocations or latency; whether those changes are permitted depends on the declared semantic/resource policy. This supports optimization rather than forbidding it. Value-space equality, representation equivalence and equal cost are different claims.

**Discriminating experiment.** Use the same abstract traversal over a persistent linked representation and a view. Show one policy where allocation is an unobserved implementation detail and a different explicitly selected policy where an introduced allocation failure requires correspondence. Never infer the policy from a cost optimization.


## 14.3 Portable graphs, backends and mathematical storage

### RC-135 — A semantic junction can support CPU, hardware and future backends without making them identical
**Source:** Rosalind.pdf pp. 7–9.  
**Historical evidence class:** PASTED_IR_SKETCH + BACKEND_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Target architecture option now; backend implementation later.  
**Earlier overlap:** RC-049; RC-112; RC-118.

**Source account.** The proposed post-monomorphization/pre-layout LoomIR separates semantic constructors and categorical operations from byte offsets and RC instructions, then forks to CPU code or hardware synthesis.

**Useful mechanism / present reconstruction.** This is a strong architectural direction. Preserve required semantic, failure and resource information before selecting a target-specific realization; do not strip it in the name of a timeless graph. Rust record types do not themselves contaminate semantics, and physical layout IR remains necessary after the split. A synthesis-capable fragment can coexist with a more expressive CPU profile. Calyx explicitly combines structural hardware with control-flow representation, providing a useful comparison (EXT-R04).

**Discriminating experiment.** Lower one bounded pure dataflow example and one selected-branch example into a CPU reference and a small clocked/handshaked circuit model. Identify unsupported recursion, memory and external effects instead of declaring every Cat node synthesizable.

### RC-136 — Ports, constructor identities and projection paths belong in the semantic graph interface
**Source:** Rosalind.pdf pp. 7–9.  
**Historical evidence class:** PASTED_IR_ENUMS + REVIEW_CORRECTIONS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** IR/interface comparison now.  
**Earlier overlap:** RC-080; RC-095; RC-114.

**Source account.** The draft gains `Project` for non-pair products and discusses missing source ports, but initially identifies constructors only by tag and arity and operations by strings.

**Useful mechanism / present reconstruction.** Keep explicit input order, result multiplicity, selected constructor family and field path. Numerical tags are later encodings, not sufficient global identity: unrelated families can both have tag 1 and arity 2. A single-output tuple convention is reasonable if every consumer follows it; genuine multiple outputs require source-port identity. N-ary projection can simplify representation without proving nested products semantically wrong.

**Discriminating experiment.** Build two distinct constructors with identical tags/arities and require them to remain distinct. Exercise three-field projection, reordered inputs and fanout under the chosen port convention. Compare normalized nested products with n-ary nodes without silently changing evaluation order.

### RC-137 — Hardware lowering needs control, valid-state and timing contracts—not just graph-shaped syntax
**Source:** Rosalind.pdf pp. 7–9.  
**Historical evidence class:** HARDWARE_MAPPING_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Future synthesis profile.  
**Earlier overlap:** RC-049; RC-078; RC-118.

**Source account.** The source maps Match to a multiplexer and Fix to a register, while noting that unselected CPU branches must not execute. The sketch contains no complete clock, handshake or reset contract.

**Useful mechanism / present reconstruction.** Recover the opportunity to reuse high-level meaning across backends, while explicitly choosing bounded state, cycle/latency or stream semantics. A feedback edge does not alone determine a safe sequential circuit. A continuously active arithmetic cone may be permissible only when its effects, invalid intermediate values and outputs are properly isolated. Finite buffering, reset behavior and scheduling also affect liveness. These are design inputs, not reasons to abandon hardware.

**Discriminating experiment.** Compare conditional division where the inactive branch has zero denominator, and a bounded recurrence with initialized state. Require only the selected observable behavior to be exposed, then test reset/backpressure separately. No “one tick per CatFix” universal rule is selected.

### RC-138 — An abstract arbitration protocol could connect actor mailboxes and hardware arbiters
**Source:** Rosalind.pdf pp. 8–9.  
**Historical evidence class:** MERGE_PRIMITIVE_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Research/backend extension.  
**Earlier overlap:** RC-020; RC-046; RC-118.

**Source account.** The proposed Merge node offers Fair, Priority and Random strategies and is intended to lower to software coordination or a hardware bus arbiter.

**Useful mechanism / present reconstruction.** This is a worthwhile common-interface hypothesis. Specify streams, readiness, consumption, ordering, queue capacity and fairness separately from the mechanism. A scheduler returning the first ready input is not automatically fair. Random choice needs a declared entropy/seed model; fixed priority is a distinct semantics. No backend may simply ignore an admitted arbiter because wires are physical. Determinism of immutable reads is not a complete network determinism theorem.

**Discriminating experiment.** Run identical input traces through two reference realizations of one admitted arbitration policy. Test starvation, simultaneous readiness, cancellation and bounded buffering. Compare policies only through an explicit refinement contract, not by calling all three Merge.

### RC-139 — Resource discipline is portable, but semantic use is richer than cleanup mechanics
**Source:** Rosalind.pdf pp. 7–9.  
**Historical evidence class:** EDGE_DISCIPLINE_PROPOSAL.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Usage/Effects explanation now.  
**Earlier overlap:** RC-049; RC-107.

**Source account.** The proposed edges distinguish linear, affine, shared and relevant use. The conversation then sometimes reduces those distinctions to RC, wire forks or “who cleans up.”

**Useful mechanism / present reconstruction.** Recover backend-independent duplication/discard/consumption obligations, including recurrence and outcome-specific state. A relevant protocol action may matter even if freeing memory is trivial. Sharing an immutable value need not mean deep copying or RC, and a physically shared handle does not grant semantic duplication. Recoverable failure and catastrophic environment loss are separate contracts; a blanket “Relevant only on success” would lose useful guarantees.

**Discriminating experiment.** Track a protocol-bearing root across a loop, normal return, pre-entry failure and post-transfer recoverable failure. Compare two physical ownership implementations against the same semantic obligations. This extends earlier semantic-before-physical principles with concrete dynamic-instance questions.

### RC-140 — Hot semantic indexes and cold proof payloads can make a large MG usable
**Source:** Rosalind.pdf pp. 10–11.  
**Historical evidence class:** MASTERGRAPH_STORAGE_AND_META_COMPILER_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** MG storage/query design now.  
**Earlier overlap:** RC-083; RC-089; RC-097.

**Source account.** The discussion proposes a compact MasterGraph cache and separate law payloads, with graph topology used to locate applicable structure without loading every proof.

**Useful mechanism / present reconstruction.** The useful design is a typed, exact reference layer plus lazy payload loading and rebuildable indexes. SSG pins what is available; PSG selects the required dependency closure. Formula bytes and proof payloads can remain cold until needed. Incidence/signature indexes are candidate filters, not theorem-equivalence checks. The corpus should not become one mandatory eager in-memory object simply because it is called a graph.

**Discriminating experiment.** Index many small declaration headers with a few large evidence blobs. Measure query work and peak memory with and without loading payloads; change an indexed dependency and require the selected result’s validation to notice. No specific disk layout or global database is selected.

### RC-141 — Compilation plans can be first-class, explained and experimentally compared
**Source:** Rosalind.pdf pp. 11; 57.  
**Historical evidence class:** META_COMPILER_REPORT + ANNOTATED_PLAN_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Compiler planning design, not mandatory extra passes.  
**Earlier overlap:** RC-073; RC-076; RC-078; RC-089.

**Source account.** The historical GI/GA proposal selects compilation strategies by input structure and annotates a plan with justifications, costs and subplans, using “Cofree” terminology.

**Useful mechanism / present reconstruction.** A practical successor is an inspectable plan whose steps have preconditions, established output guarantees and measured/estimated costs. Recursive compiler dependencies require finite SCC/group records rather than infinite tree expansion. Different implementations can satisfy the same pass boundary. Compare compile latency, peak memory and resulting program quality without treating minimum pass count as the sole objective.

**Discriminating experiment.** Compare a simple declaration-first plan against an SCC-local incremental plan on acyclic and cyclic fixtures. Require identical admitted semantic outputs and account for planning overhead. Use the annotated plan to explain why a choice was selected; the categorical label is optional.

### RC-142 — Find genuine restricted matroid models instead of imposing one on all compilation
**Source:** Rosalind.pdf pp. 11.  
**Historical evidence class:** MATROIDAL_COMPILATION_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Bounded mathematical experiment.  
**Earlier overlap:** RC-005; RC-008; RC-075; RC-077.

**Source account.** The source calls compiler strategies independent sets and optimization rank minimization. Earlier ledgers correctly reject that as a general inference.

**Useful mechanism / present reconstruction.** A useful positive reconstruction is possible: if independently handled components each offer alternative strategies and one chooses at most one per component, the alternatives are partitioned blocks. That selection family is a partition matroid. With appropriate independent additive weights, its optimizer has a precise interpretation. Shared-memory budgets, cross-component prerequisites or coupled code-quality effects change the problem and cannot be hidden.

**Discriminating experiment.** Enumerate a small three-block strategy catalog and check heredity and augmentation. Then add a cross-block incompatibility and see which axiom fails. This identifies a valid reusable fragment rather than treating the failed universal claim as a reason to exclude matroid techniques.

### RC-143 — Dependency-closed task prefixes provide another precise scheduling algebra
**Source:** Rosalind.pdf pp. 11; 16–20.  
**Historical evidence class:** DEPENDENCY_PLANNING_AND_ROLE_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Bounded mathematical experiment.  
**Earlier overlap:** RC-005; RC-008; RC-046; RC-078.

**Source account.** The conversation repeatedly wants plans to follow prerequisites and partial investigations to grow incrementally, but calls many of these structures matroidal.

**Useful mechanism / present reconstruction.** For a finite prerequisite poset, the completed sets that are downward closed form a concrete accessible, union-closed family: remove a maximal completed task to step back, or unite two prerequisite-closed sets. This supplies an antimatroid-style model for one restricted dependency mechanism. It does not imply that arbitrary state-mutating compiler passes satisfy the same laws or that any cost objective is greedily optimal.

**Discriminating experiment.** Check the finite family of order ideals for an explicit acyclic prerequisite relation, then introduce a stateful invalidating pass. Compare what remains representable. Keep the useful planning abstraction separate from execution and optimization claims.

### RC-144 — One semantic object can support multiple explicit graph projections
**Source:** Rosalind.pdf pp. 1; 7–11; 60–61.  
**Historical evidence class:** MULTI_GRAPH_AND_VIEW_ARCHITECTURE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** MG/SSG/PSG design now.  
**Earlier overlap:** RC-080; RC-089; RC-096; RC-113.

**Source account.** The transcript repeatedly distinguishes program graphs, research categories, mathematical libraries, execution relations and event histories, despite occasional claims that one graph can replace them all.

**Useful mechanism / present reconstruction.** Recover shared exact references and typed projections, not one universal edge relation. A declaration dependency, dataflow connection, proof premise, empirical correlation and temporal event have different meanings. MG can preserve mathematical records; SSG determines session availability; PSG records selected/local mathematics; research executions and revision histories have separate lifetimes. Cross-projection links make the whole system more capable without merging its trust boundaries.

**Discriminating experiment.** Take one operation through declaration, model, selected program use, runtime observation and a research hypothesis. Require each query to state which relation it traverses. A temporal predecessor or embedding neighbor must not answer a proof-dependency query.


## 14.4 Numbers and quantitative meaning

### RC-145 — Constructive reals as refinable protocols, including intervals and demand-driven comparison
**Source:** Rosalind.pdf pp. 6; 12–15.  
**Historical evidence class:** CONSTRUCTIVE_ANALYSIS_DISCUSSION + EXSOLVENT_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Numeric contract research before its future implementation.  
**Earlier overlap:** RC-042; RC-043; RC-045.

**Source account.** The dialogue connects Gosper streams, constructive approximations, interval reasoning and controller metrics. It proposes that a real-valued observation expose improving information rather than a final machine float.

**Useful mechanism / present reconstruction.** Preserve an exact denotation separately from a finite approximation, an error/interval guarantee and the resource cost of refinement. Equality and order for general computable reals need explicit partial/semidecision behavior; finite precision can establish separation without deciding equality. A strict source language can support explicit codata/producers without adopting general lazy evaluation. EXT-R05 discusses concrete CF arithmetic refinements and convergence issues; its result must not be generalized to every arbitrary real computation.

**Discriminating experiment.** Compare rationals, quadratic irrationals and near-equal values under a bounded observation protocol. Check interval nesting, arithmetic enclosure and interruption. Keep unchanged mathematical denotations across different precision requests; record how many terms were consumed.

### RC-146 — Transported addition on bounded projective costs is a concrete reusable algebra
**Source:** Rosalind.pdf pp. 14–15.  
**Historical evidence class:** EXPLICIT_FORMULA_DERIVATION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** High-value mathematical model candidate; no numeric-default change.  
**Earlier overlap:** RC-042; RC-043; RC-045.

**Source account.** Bertram derives φ(d)=d/(1+d), its inverse x/(1−x), and x⊕y=(x+y−2xy)/(1−xy), including Gosper bi-homographic coefficients (−2,1,1,0; −1,0,0,1).

**Useful mechanism / present reconstruction.** This is not merely metaphor: φ transports nonnegative ordinary addition to a bounded representation. The full identity-containing carrier is [0,1), with identity 0; positive edges in (0,1) form the nonempty-cost fragment. The formula preserves sums only when ⊕, not ordinary addition of encoded edges, is used. A finite total stays below 1. Near-boundary representation and computation costs still require analysis.

**Discriminating experiment.** New exact-rational probes check transport/order for 441 pairs and associativity for 9,261 triples. Costs (1,10) total 11 and (4,4) total 8 reverse order under naïve sums of encoded edges, but not under transported totals. No historical CF engine was executed.

### RC-147 — Costs, signed dual potentials, missing edges and infinity need distinct numeric contracts
**Source:** Rosalind.pdf pp. 14–15; 26–29.  
**Historical evidence class:** PROJECTIVE_COST_AND_HELD_KARP_DISCUSSION.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Numeric/solver interface design.  
**Earlier overlap:** RC-013; RC-042; RC-045.

**Source account.** The source suggests using projective addition throughout the Held–Karp and differential-equation machinery and interprets 0/1 as excluded distance endpoints.

**Useful mechanism / present reconstruction.** Preserve the bounded positive-cost model while distinguishing quantities that do not inhabit it. Lagrangian potentials and updates can be signed; differences and derivatives require their own operations and chain rule. An absent edge is not automatically a finite near-one cost, and a zero diagonal remains legitimate in a metric. Infinity, if admitted, needs an explicit extension including the (1,1) case rather than direct evaluation of 0/0. Encoding d compresses its coordinate, not the information or precision effort needed to distinguish close costs.

**Discriminating experiment.** Run one solver calculation in ordinary exact rationals and through correctly transported operations. Include negative dual updates and an absent edge. Any mismatch reveals a missing quantity-specific adapter, not evidence that the original objective should be silently replaced.


## 14.5 The Observatory and adaptive experimentation

### RC-148 — The Observatory is a distinct research product, not a crippled algorithm synthesizer
**Source:** Rosalind.pdf pp. 48–55.  
**Historical evidence class:** USER_DESIGN_REQUEST + REPEATED_IMPLEMENTATION_REDIRECTS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Research architecture now; implementation separate.  
**Earlier overlap:** RC-031; RC-038; RC-046; RC-073.

**Source account.** Greg explicitly asks to disable the entire algorithm-construction dimension and investigate relationships among metrics, decision functions, constraints and higher-level behavior. The replies repeatedly drift back into strategy trees before eventually describing a fixed mechanism with independently adjustable observations and controls.

**Useful mechanism / present reconstruction.** Preserve the distinction between object-program synthesis, conjecture search, parameter experiments and controller adaptation. A fixed Select–Force loop still executes an algorithm, but its structure is not the variable being searched. An Observatory can study which measurements predict failure, which interventions help, and how those relationships change across regimes without inventing another strategy language first.

**Discriminating experiment.** Use a fixed, independently validated small solver; freeze its mechanism and run a predeclared input/parameter design. Store state, measurement and outcome records. Then compare a simple symbolic conjecture generator with no conjecture search. Judge predictive usefulness on held-out cases, not the number of discovered formulas.

### RC-149 — Give every research metric a definition, dependency history, unit and observation cost
**Source:** Rosalind.pdf pp. 12–15; 49–55.  
**Historical evidence class:** METRIC_INVENTORY + OBSERVATORY_PROPOSAL.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** High-value interface design.  
**Earlier overlap:** RC-031; RC-032; RC-038; RC-042.

**Source account.** The transcript proposes observing potentials, bounds, gap trajectories, edge frequencies, Gini-like statistics, spectral quantities, Betti numbers and Stanley–Reisner information, sometimes asking for all measurements on every state.

**Useful mechanism / present reconstruction.** A metric catalog should say what object is measured, what exact quantity is intended, what approximation is computed, which inputs it depends on, and how much computation it consumes. A metric may be useful even when it is not a theorem about hardness. Expensive invariants can be requested selectively; an unmeasured quantity is not zero. This makes previously disparate SRE and LoomLab systems comparable without forcing their outputs into one confidence score.

**Discriminating experiment.** Choose three cheap and two expensive metrics. Log actual acquisition costs and compare incremental predictive value under matched total budgets. Include metric-version changes and unavailable measurements. Test whether a claimed gain survives the cost of obtaining its inputs.

### RC-150 — A switchboard should disable execution pathways, not merely hide their logs
**Source:** Rosalind.pdf pp. 50–56.  
**Historical evidence class:** REPORTED_RUNS + CONFIGURATION_DESIGNS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Preserve now for later experimental infrastructure.  
**Earlier overlap:** RC-027; RC-037; RC-047.

**Source account.** Regime presets and individual switches are introduced to turn Void, e-graph work, DreamCoder, hypothesis generation, monster generation and other systems off. The narrative initially equates silence or bypass reports with isolation, then moves toward more explicit guards.

**Useful mechanism / present reconstruction.** Treat an experiment configuration as executable routing. An off subsystem should perform no unrequested initialization, background work, publication or hidden fallback. Observation-only dependencies may remain where explicitly selected. This enables trustworthy ablations and makes the system cheaper and easier to understand; it is not just an administrative safety mechanism.

**Discriminating experiment.** Instrument constructor calls, task launches, consumed resources and output publications for each subsystem. In a baseline regime, assert those counters are zero for disabled components while the fixed solver and selected sensors still run. Toggle one component and verify only its declared dependency closure activates.

### RC-151 — Experimental feature combinations need dependency rules without disabling correctness checks
**Source:** Rosalind.pdf pp. 50–56.  
**Historical evidence class:** REGIME_AND_INTERACTION_MATRIX.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Experiment-plan design.  
**Earlier overlap:** RC-046; RC-047; RC-073.

**Source account.** The source proposes tractable, full, Void-only and e-graph-only regimes, followed by a staged re-ignition of sensors, conditionals, sequencing and competition.

**Useful mechanism / present reconstruction.** Separate optional experimental features from mandatory validation. A regime may disable an optimizer, learner or sensor; it cannot thereby disable the checker that establishes a candidate or measurement is usable. Validate configuration dependencies before execution and identify the actual expanded configuration in the run. A supported combination is not automatically beneficial, and a disabled feature is not a missing implementation.

**Discriminating experiment.** Generate a finite configuration matrix, reject combinations with absent required adapters, and run the accepted baseline plus one-feature variants. Inject a failed optional learner: a valid baseline result should remain available only through its ordinary checked route, not through a success-shaped fallback.

### RC-152 — Study interaction effects rather than treating re-ignition as one inevitable ladder
**Source:** Rosalind.pdf pp. 50–55.  
**Historical evidence class:** USER_REQUEST_FOR_SYSTEMATIC_INTERACTIONS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Small future experimental design.  
**Earlier overlap:** RC-038; RC-048; RC-073; RC-078.

**Source account.** Greg asks to systematize turning components on and off and to consider their interactions. The response offers a progression from flat measurements to conditions, mixtures, sequences and parallel competition.

**Useful mechanism / present reconstruction.** Use that progression as a menu of hypotheses, not a universal curriculum. A component may help alone, harm another component, or become useful only in combination. A bounded factorial experiment can distinguish such interactions. Keep random seeds, instances, correctness criteria and resource budgets matched; do not infer causality from a single rising score during a changing configuration.

**Discriminating experiment.** Compare baseline, A, B and A+B on the same held-out cases with repeated runs where needed. Report interaction as a difference relative to both individual changes, with uncertainty and runtime cost. Expand only after identifying a specific unanswered interaction.

### RC-153 — The DiffEq Analyst can model the research process itself
**Source:** Rosalind.pdf pp. 12–13; 48–55.  
**Historical evidence class:** USER_META_DYNAMICS_PROPOSAL + ARCHITECTURE_SKETCH.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Promising research track.  
**Earlier overlap:** RC-038; RC-048; RC-053.

**Source account.** Greg proposes studying the population of partial solutions and the relations among decision rules, metrics, algorithm attention, exploration modes and problem sizes. The response supplies a multi-level state vector and candidate differential or discrete-time dynamics.

**Useful mechanism / present reconstruction.** This is a serious system-identification and control question even if the historical claim that every algorithm is a vector field is too broad. Begin with a discrete-time state model whose observations and interventions are explicit. Compare simple autoregressive or rule-based models with more structured population dynamics. Continuous relaxations and transport geometries are candidates when their mathematical assumptions match, not prerequisites. EXT-R06 supplies one concrete continuous/discrete optimization comparison.

**Discriminating experiment.** First record trajectories without adaptive intervention. Fit a predictor of progress or stagnation and test it on separate runs. Only then compare a controller using the prediction against the same fixed-budget baseline. Prediction accuracy, intervention benefit and safety are three different outcomes.

### RC-154 — Separate fast solver dynamics from slower curriculum and policy changes
**Source:** Rosalind.pdf pp. 12–13; 50–55.  
**Historical evidence class:** MULTI_LEVEL_CONTROLLER_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Controller experiment design.  
**Earlier overlap:** RC-037; RC-038; RC-046; RC-053.

**Source account.** The proposed Analyst couples edge decisions, strategy attention, exploration balance and the Elevator. Different update rates and bidirectional feedback are raised explicitly.

**Useful mechanism / present reconstruction.** A useful reconstruction is a layered controller with declared observation windows, update schedules and actuation limits. Freeze upper layers while characterizing lower ones; later compare controlled coupling. Otherwise a changing instance mix or sampling policy can look like improving solver dynamics. Record policy versions at each interval rather than attributing all variation to one flow field.

**Discriminating experiment.** Run a fixed low-level process, then enable only slow curriculum adaptation, then joint adaptation. Test whether any gain survives matched compute and whether the controller oscillates between regimes. Use a known alternating synthetic signal to test hysteresis and cooldown behavior before real search.

### RC-155 — Population distributions retain information that edge-wise averages erase
**Source:** Rosalind.pdf pp. 12–13.  
**Historical evidence class:** GAME_BOARD_POPULATION_MODEL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Bounded research comparison.  
**Earlier overlap:** RC-031; RC-038; RC-053.

**Source account.** The source emphasizes the entire population of active partial solutions rather than one state, proposing inclusion rates, birth/death rates, transport and mean-field approximations.

**Useful mechanism / present reconstruction.** Two populations can have equal per-edge inclusion frequencies while differing in which edges co-occur in feasible partial solutions. A distributional or relational summary can preserve distinctions lost by marginal means. The appropriate representation may be a finite weighted support, selected correlations, or a transport model; it need not start with full Wasserstein optimization.

**Discriminating experiment.** Construct two small populations with identical marginals but different pair correlations and completion behavior. Compare a marginal-only controller with a correlation-aware one. Count summary size and update work as well as prediction. If neither helps beyond simple baselines, retain the counterexample but defer the expensive representation.

### RC-156 — Acquire informative measurements adaptively instead of computing every invariant
**Source:** Rosalind.pdf pp. 12–13; 49.  
**Historical evidence class:** MAXIMAL_INSTRUMENTATION_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Research-method refinement.  
**Earlier overlap:** RC-038; RC-042; RC-081.

**Source account.** The Observatory proposal asks to calculate the Stanley–Reisner ring, homology and other metrics for every state. Elsewhere the controller aims to maximize information per unit work.

**Useful mechanism / present reconstruction.** Those two ambitions suggest a selective measurement policy. Cheap observations can decide when a more expensive invariant is worth obtaining. Its usefulness can be measured as improvement in a specified prediction or decision after paying acquisition cost. Missing expensive observations must remain explicit, and the selection process itself becomes part of the data provenance.

**Discriminating experiment.** Replay identical stored states under always-on sensing, cheap-only sensing and an adaptive budgeted sensor policy. Use held-out predictions or decisions as the outcome. Test missing-not-at-random bias by retaining why each expensive sensor was selected or skipped.

### RC-157 — The Elevator is a reversible allocation policy, not a theorem of scale invariance
**Source:** Rosalind.pdf pp. 9; 12; 57–60.  
**Historical evidence class:** CURRICULUM_PROPOSAL + REPORTED_GRADUATION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** High-value future experiment.  
**Earlier overlap:** RC-029; RC-032; RC-033; RC-035; RC-041.

**Source account.** The source proposes cheap small-instance generation, larger-instance falsification, descent for debugging, and later retirement/reactivation of a ground floor. It correctly notices that high cross-size success can make a cheap floor useful rather than redundant.

**Useful mechanism / present reconstruction.** Preserve separate generation, validation and shrinking workloads, with reversible budget allocation. A floor can be retired because its measured marginal usefulness is low under a policy; this does not prove all its possibilities exhausted. Jaccard agreement among sampled strategies is not an isomorphism. Occasional archived checks and event-triggered reactivation protect against changing distributions and hypothesis families.

**Discriminating experiment.** Compare round-robin, fixed mixed sizes and adaptive allocation on identical total budgets. Track counterexamples per cost, novel useful hypotheses, and held-out quality. Include a family whose first distinguishing case occurs at a larger size and another whose minimal counterexample remains tiny.

### RC-158 — Counterexample shrinking should preserve the failure relationship, not just reduce N
**Source:** Rosalind.pdf pp. 5; 9; 12; 58–59.  
**Historical evidence class:** GENERATOR_SHRINKER_AND_DESCENT_DESIGNS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Reusable experiment interface.  
**Earlier overlap:** RC-004; RC-016; RC-040; RC-041.

**Source account.** The Generator proposal includes shrink, and the Elevator repeatedly calls for projecting a large failure to a smaller instance. The historical narrative sometimes assumes that node deletion is an appropriate restriction map.

**Useful mechanism / present reconstruction.** A shrinker is valuable when it preserves the exact property being witnessed: the same hypothesis, relevant regime, candidate behavior and violation. Deleting vertices can change metric assumptions, feasibility, ties, or the definition of the claim. Distinguish an arbitrary smaller case from a linked counterexample with a checked reduction relationship. Minimality may be local to the shrink operations rather than globally minimal.

**Discriminating experiment.** Start with a known failing finite case and test each reduction by the independent checker. Preserve the original and the reduction chain. Include a shrink that removes the violation and one that leaves the nominal size small but changes the mathematical regime.


## 14.6 Controlled generators and exact decomposition

### RC-159 — Hermit injection is a controlled perturbation family worth prioritizing
**Source:** Rosalind.pdf pp. 58–59.  
**Historical evidence class:** USER_GENERATOR_IDEA + REPORTED_EXPERIMENT_PLAN.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Timing / owner:** Promising standalone research experiment.  
**Earlier overlap:** RC-040; RC-041; RC-057.

**Source account.** Greg proposes adding one distant “Hermit” node to an existing geometry, varying distance and direction. The discussion organizes generators into base families and composable modifiers and asks where local versus global decision rules fail.

**Useful mechanism / present reconstruction.** Keep the controlled perturbation: fixed base instance, distance/direction parameters, paired outcomes and preserved original geometry. This is a much sharper experiment than collecting unrelated random failures. The exact additive-cost claim in the source needs correction, but that does not reduce the value of the generator. A failure region need not be monotone in distance; ties and insertion choices can create several transitions.

**Discriminating experiment.** Fix several small base instances, sweep exact rational or certified distances, and compare candidate tours with an independent exact oracle where feasible. Record raw excess cost, ratio, insertion endpoints and ties. Repeat directions and base symmetries. Treat a fitted “breaking distance” as a result only when the observed monotonicity supports it.

### RC-160 — The Hermit admits an exact boundary-conditioned decomposition
**Source:** Rosalind.pdf pp. 59–60.  
**Historical evidence class:** SOURCE_CLAIM + NEW_MATHEMATICAL_RECONSTRUCTION.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Timing / owner:** High-value derivation and small oracle.  
**Earlier overlap:** RC-004; RC-005; RC-040; RC-041.

**Source account.** The source repeatedly claims OPT(base)+2D is exact for Euclidean Hermit instances, and proposes splicing the extra vertex into the base tour. That formula does not hold generally.

**Useful mechanism / present reconstruction.** For a fixed vertex set V and extra vertex h, let HP_V(a,b) be the minimum Hamiltonian-path cost through all of V with endpoints a and b. Then OPT(V∪{h})=min_{a≠b}[d(h,a)+HP_V(a,b)+d(b,h)]. Removing h from any complete tour yields such a path; reinsertion gives the converse. This exact interface is more useful than the false formula: it shows precisely what information the base subproblem must expose. The best open path need not be obtained from an optimal closed base tour.

**Discriminating experiment.** Four newly constructed small instances compare the endpoint-conditioned formula with independent complete-tour enumeration. In the exact one-dimensional Euclidean case V={−1,0,1}, h=10, the base optimum is 4, D=10 and the new optimum is 22, not 24. This tests the reconstruction, not historical code.

### RC-161 — Search for small boundary summaries when global problems decompose
**Source:** Rosalind.pdf pp. 11; 59–60.  
**Historical evidence class:** LOCAL_GLOBAL_AND_HERMIT_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** SRE/algorithm-contract research.  
**Earlier overlap:** RC-004; RC-008; RC-026.

**Source account.** The Hermit and clustered-instance discussions seek a way to solve local geometry and reconnect it globally; broader text asks which structural dimensions, rather than size alone, explain difficulty.

**Useful mechanism / present reconstruction.** The endpoint-conditioned path table suggests a general design: a subproblem exposes a sufficient boundary state and a cost/result relation, not merely its locally best answer. Candidate structural recognizers could search for separators or small interfaces and select a separately justified dynamic program. EXT-R08 provides a genuine restricted precedent for connectivity problems over bounded-treewidth decompositions; it does not make dense Euclidean TSP low-treewidth.

**Discriminating experiment.** Compare keeping only each subproblem’s best closed solution with keeping a small complete boundary table. Construct a case where the locally cheapest answer prevents the global optimum. Measure boundary-state growth and test exact composition before introducing compressed representative families.

### RC-162 — Curriculum and regime identity should include structure, not just vertex count
**Source:** Rosalind.pdf pp. 9; 12; 58–60.  
**Historical evidence class:** SIZE_SCALING_AND_GENERATOR_DISCUSSIONS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Research data-model design.  
**Earlier overlap:** RC-029; RC-031; RC-040; RC-041.

**Source account.** The source moves from N-only graduation toward clustered, concentric, anisotropic, outlier and other structured instances, but often returns to one scalar “minimum viable N.”

**Useful mechanism / present reconstruction.** A useful regime includes the exact instance generator and parameters, allowed assumptions, cost representation and relevant structural features. Two equal-size cases can pose very different questions. N remains a cost predictor and bounded-oracle limit, not a complete mathematical description. Keep broad coverage and controlled families complementary rather than declaring one source of instances sufficient.

**Discriminating experiment.** Cross size with two or three explicit structural parameters. Hold one axis fixed while changing another. Report which generalizations are cross-instance, cross-size or cross-regime. Reserve held-out base instances rather than testing only perturbations of the training geometry.

### RC-163 — Reproducible randomization needs independent streams and paired comparisons
**Source:** Rosalind.pdf pp. 9; 12; 31–32; 50–55.  
**Historical evidence class:** SEED_AUDIT_AND_SAMPLING_DISCUSSION.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Experimental infrastructure detail.  
**Earlier overlap:** RC-031; RC-037; RC-041.

**Source account.** The dialogue audits the seed’s influence on geometry, warping, asymmetry and instance identity, and compares deterministic graduation decisions with stochastic sampling.

**Useful mechanism / present reconstruction.** A fixed seed does not by itself imply one fixed geometry, and varying seeds does not establish exhaustive coverage. Preserve generator identity and emitted instance bytes. Use separate streams for instances, candidate randomization and scheduling so a changed controller does not accidentally change the test corpus. Paired runs then isolate the intended variable. A deterministic policy can still produce different outcomes if its observations or execution order differ.

**Discriminating experiment.** Run the same candidate set under two scheduling orders with fixed independent instance streams. Require the declared paired corpus to remain equal. Separately assess stochastic variation and tie-breaking rather than treating every unequal output as a semantic defect.


## 14.7 Richer mathematics, synthesis and representation learning

### RC-164 — Scheme-like multiplicity is a real representational distinction, not a hardness score
**Source:** Rosalind.pdf pp. 10–11.  
**Historical evidence class:** USER_SCHEME_THEORY_QUESTION + ALGEBRAIC_PROPOSALS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Timing / owner:** Long-term mathematical corpus and optional prober.  
**Earlier overlap:** RC-001; RC-012; RC-043; RC-122.

**Source account.** Greg asks where scheme theory belongs; the dialogue highlights x=0 versus x²=0, coordinate rings, local charts and generic points, then extrapolates to optimization.

**Useful mechanism / present reconstruction.** Preserve the concrete distinction: solution points alone can lose algebraic information carried by equations and quotient rings. This can matter to symbolic reasoning about singularities, multiplicity and infinitesimal perturbations. MG should be able to retain such a foreign/native mathematical presentation without interpreting it as a Boolean relation table or requiring every compiler query to compute it. Any predictor of solver difficulty built from these invariants needs separate empirical and mathematical evaluation.

**Discriminating experiment.** The new F₂/dual-number probe shows that x and x² have the same F₂ solutions, while ε remains nonzero in F₂[ε]/(ε²). Later compare explicitly defined polynomial encodings that agree on discrete solutions but differ algebraically. Test whether the extra information predicts anything useful; do not assume it does.

### RC-165 — Local-to-global compatibility can become a useful solution-composition interface
**Source:** Rosalind.pdf pp. 9–11; 12.  
**Historical evidence class:** SHEAF_CURRICULUM_AND_SCHEME_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Bounded formal experiment.  
**Earlier overlap:** RC-010; RC-026; RC-122.

**Source account.** The dialogue invokes restrictions, overlapping local sections, gluing and compatibility to discuss problem sizes, local solution fragments and larger mathematical objects.

**Useful mechanism / present reconstruction.** Recover explicit overlaps and restriction maps before asserting sheaf structure. Pairwise agreement of possible-value projections is weaker than a compatible choice of actual local solutions. For some problem decompositions, maintaining those compatibility conditions is exactly what enables a global construction. This is a promising interface for SRE and MAE, not simply decorative topology and not a general local-consistency theorem.

**Discriminating experiment.** The new binary-inequality triangle has matching pairwise shared-variable projections but no global assignment; a two-edge chain has two. This isolates projection consistency from globally compatible witnesses. It does not refute sheaf gluing for actual compatible sections. Next define one fragment where local checks are sufficient and test constructive assembly.

### RC-166 — A morphism pool is a searchable catalog of composable interfaces
**Source:** Rosalind.pdf pp. 1; 7–9; 47–49.  
**Historical evidence class:** VOID_CATEGORY_AND_GENERATOR_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Future synthesis core.  
**Earlier overlap:** RC-008; RC-026; RC-054; RC-112.

**Source account.** The source lists construction and improvement arrows and recognizes that Empty→Partial cannot feed Tour→Tour without a completion step. Later enumerators fail because producer and executor signatures belong to different universes.

**Useful mechanism / present reconstruction.** Retain explicit input/output roles, state/resource requirements and result guarantees in a candidate grammar. Interface-aware enumeration avoids generating many ill-formed compositions and can expose the missing bridge as an obligation. Mathematical arrow shape is necessary but not sufficient for executable composition: domain, effect, failure and resource compatibility matter too.

**Discriminating experiment.** Build a tiny generator inventory with a deliberate missing Partial→Tour bridge. Require the enumerator to explain the gap rather than invent a coercion. Add one verified bridge and check that the intended complete pipelines become constructible without broadening unrelated signatures.

### RC-167 — The later AtomicModel report is a concrete direct-interpreter recovery lead
**Source:** Rosalind.pdf pp. 30–34; 47–48.  
**Historical evidence class:** CONFLICTING_SOURCE_REPORTS + PASTED_OPERATION_TABLES.  
**Disposition:** HISTORICAL-POINTER; RECOVER-INTERFACE.  
**Timing / owner:** High-priority source recovery.  
**Earlier overlap:** RC-027; RC-050; RC-054; RC-056.

**Source account.** An early report says no direct morphism interpreter exists. Page 47 later identifies AtomicModel::interpret_generator in atomic_generators.rs and lists implemented value-producing generators, including comparisons and state queries. It also says the string bridge does not reach that interpreter.

**Useful mechanism / present reconstruction.** Do not conclude that a lost direct evaluator never existed. Recover the exact named implementation and its input/value universe, then compare it with the strategy executor. The potential opportunity is a ready-made reference semantics for translation tests, not another immediate rewrite. Reports may describe different snapshots; their sequence alone cannot settle provenance.

**Discriminating experiment.** Seek the exact source around interpret_generator and its tests. Use matched values/states to compare direct execution with translated execution for each admitted generator. Establish independent authority before calling one an oracle; no shared broken bridge should define both expected and actual outputs.

### RC-168 — Values, predicates, ordering results and commands need different composition positions
**Source:** Rosalind.pdf pp. 33–48.  
**Historical evidence class:** ATOMIC_GENERATOR_AND_STRATEGY_AST_CENSUS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Research IR and translator design.  
**Earlier overlap:** RC-020; RC-024; RC-025; RC-054.

**Source account.** The later source report distinguishes state_included returning an EdgeState constant, is_included returning Bool, and cost comparison returning Bool or Ordering. Earlier proposals alias state constants to sensors and implement sensors by appending a log message without returning a value.

**Useful mechanism / present reconstruction.** The useful repair concept is a small structured expression/command language with explicit value flow. A state constant, a query on two supplied costs, and a command mutating a focused edge are not synonyms. An admitted translation maps each to its correct output and use position. This permits real predicate composition and avoids reducing every concept to a side-effect-only atom.

**Discriminating experiment.** Compose a state constant into a state comparison, and that Bool into a conditional. Compare with a command that modifies the state. Swapping either form should be rejected or observably different; a trace message alone must not satisfy the conditional’s required value.

### RC-169 — Tensor, shared-input fanout and competing search portfolios are separate operations
**Source:** Rosalind.pdf pp. 7–9; 33–40; 48–50.  
**Historical evidence class:** CATEGORICAL_AND_STRATEGY_PARALLEL_PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Synthesis/optimizer semantic contract.  
**Earlier overlap:** RC-010; RC-028; RC-078; RC-114.

**Source account.** The source alternately uses Parallel for a tensor on independent inputs, copying one state into two branches, and choosing one resulting state by its bound. It proposes rewrites that depend on which meaning is intended.

**Useful mechanism / present reconstruction.** Retain all three useful capabilities under different contracts. Tensor combines independent computations; fanout requires authorized shared-input use; a portfolio spends resources on alternatives and has an explicit selection/outcome policy. A portfolio may be sequentially scheduled. Its losing branch can still have observable effects or consume resources, so “pick the best result” is not an ordinary product law.

**Discriminating experiment.** The new tiny probe obtains (3,10) from a tensor on (2,5), (3,4) from fanout on 2, and 3 from a minimum portfolio on 2. Then add one failing/effectful branch to a future executor test. Do not use one result as evidence of the laws of another operation.

### RC-170 — The Schism mechanism can learn a better abstraction vocabulary
**Source:** Rosalind.pdf pp. 30–32.  
**Historical evidence class:** USER_REFINEMENT_IDEA + SYNONYM_AUDIT_PROPOSAL.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Timing / owner:** High-value synthesis research.  
**Earlier overlap:** RC-009; RC-010; RC-024; RC-026.

**Source account.** The conversation proposes grouping candidates by their current representation, looking for behaviorally distinguishing cases, and splitting a collapsed group when a witness exposes a lost distinction. It distinguishes syntactic compression counts from actual behavioral loss.

**Useful mechanism / present reconstruction.** This can become counterexample-guided vocabulary refinement: maintain finite observation classes, retain their source members, find distinguishing inputs, and add a predicate or representation feature explaining the split. Equal observations justify corpus-relative grouping, not universal e-graph equality. The payoff is a better search language and reusable abstractions, not simply a larger number of strings. EXT-R07 provides a related precedent for learned program libraries, with different assumptions and neural machinery.

**Discriminating experiment.** The new identity/square/increment probe groups identity and square on {0,1}, then splits them at 2. A follow-up should learn or select a discriminator, compare search cost before/after refinement and test it on held-out inputs. Verify that expanding the observation corpus never merges previously distinguished behaviors.

### RC-171 — Separate exact rewriting from empirical strategy ranking and approximate behavioral grouping
**Source:** Rosalind.pdf pp. 26–32; 41–49.  
**Historical evidence class:** EGRAPH_RULES_AND_OBSERVATIONAL_EQUIVALENCE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Research architecture.  
**Earlier overlap:** RC-009; RC-010; RC-015; RC-028; RC-034.

**Source account.** Historical e-graph and strategy work mixes mathematical equivalence, equal observed tour cost, preferred performance and conditional simplifications.

**Useful mechanism / present reconstruction.** Use an equality engine only for an admitted equivalence on the complete relevant semantics. Empirical fitness and observational resemblance belong in separate ranking/grouping structures. Approximate relations can still be powerful: they support clustering, representatives and search heuristics when their losses are explicit. They should not silently collapse distinct declarations or authorize transformations requiring exact outcomes.

**Discriminating experiment.** Place two candidates with equal cost but different tours, failures or resource observations in the experiment. Confirm that a cost-only group can rank them without making them interchangeable for a consumer observing those differences. Test conditional rewrites both inside and outside their established applicability domain.

### RC-172 — Factor a selection heuristic into a structured query, and expose its tie and empty-set behavior
**Source:** Rosalind.pdf pp. 33–42; 48–51.  
**Historical evidence class:** SELECT_MEASURE_METRIC_CONTEXT_FILTER_DESIGN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Useful bounded DSL candidate.  
**Earlier overlap:** RC-026; RC-031; RC-054.

**Source account.** Select is decomposed into Measure, Metric, Context and Filter, replacing opaque named heuristics with combinations such as minimum weight among eligible edges at the current tip.

**Useful mechanism / present reconstruction.** This is a genuine compositional design: candidate universe, admissibility filter, score, aggregation and tie policy can vary independently where their interfaces permit. Separate a selected edge from the subsequent action. Selection may return no candidate, multiple tied candidates, or a sampled candidate under a declared policy. Algebraic equality of configurations depends on those details, not on familiar names such as nearest neighbor.

**Discriminating experiment.** Enumerate a small exact configuration space and execute all configurations on a shared finite corpus. Include empty sets, ties, invalid contexts and expensive metrics. Compare behavior classes with syntax counts. Test whether learned combinations outperform named baselines under matched budgets.

### RC-173 — Distinguish choosing an edge in a search branch from proving it necessary
**Source:** Rosalind.pdf pp. 6; 26–29; 33–40; 48–51.  
**Historical evidence class:** LATTICE_FORCE_EXCLUDE_AND_PROPAGATION.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Search-state contract.  
**Earlier overlap:** RC-002; RC-004; RC-013; RC-020.

**Source account.** The transcript uses Force/Exclude both in constructive strategy execution and in domination/proof language about surviving tours.

**Useful mechanism / present reconstruction.** A decision can constrain one exploratory branch without claiming that all valid or optimal solutions contain that edge. A sound consequence rule has a stronger statement and evidence. Track branch assumptions separately from globally reusable implications. This allows aggressive heuristic action while preventing a chosen branch from becoming a false theorem about the original instance.

**Discriminating experiment.** On a four-city instance with several feasible tours, choose one edge and show that branch-relative completions shrink while other original tours remain valid. Then test a genuinely forced consequence under explicit assumptions. A learned exclusion must name whether it prunes a branch or proves global infeasibility/optimality exclusion.

### RC-174 — Lower bounds, incumbents and completed witnesses should have different solver interfaces
**Source:** Rosalind.pdf pp. 26–29; 33; 59–60.  
**Historical evidence class:** HELD_KARP_BOUND_AND_SUCCESS_REPORTS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Solver measurement foundation.  
**Earlier overlap:** RC-014; RC-031; RC-036; RC-038.

**Source account.** The source reports suspicious gaps and optimality rates, changes bounding machinery, and sometimes chooses competing states by the smaller lower bound.

**Useful mechanism / present reconstruction.** A certified lower bound restricts how good an optimum could be; a feasible completed tour gives an upper bound. Neither is interchangeable with a predicted score or an unfinished state. Search may rationally explore small-bound nodes while the final incumbent is selected from feasible witnesses. Bind all quantities to the same exact original instance and objective; relaxation variables need their own identity.

**Discriminating experiment.** Use exact small instances with enumerated optimum. Check LB≤OPT≤UB, reject infeasible “upper bounds,” and preserve unavailable bounds explicitly. Test a search-node ranking that prefers a promising low lower bound without misreporting that node as the best completed solution.

### RC-175 — Use paired instrument calibration before interpreting a dramatic discovery statistic
**Source:** Rosalind.pdf pp. 26–34; 47–55; 59.  
**Historical evidence class:** CONFLICTING_RUN_METRICS_AND_BRIDGE_DIAGNOSTICS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Research verification method.  
**Earlier overlap:** RC-015; RC-023; RC-036; RC-037; RC-055.

**Source account.** The conversation includes apparently perfect small-instance outcomes alongside later discoveries of no-op execution, unused sensors and disconnected generators.

**Useful mechanism / present reconstruction.** Preserve the discoveries as observations requiring exact source/configuration binding, not as proof that every success was fake. Calibrate the complete chain with candidates deliberately known to differ: a valid solver, an infeasible output, a no-op and a wrong-objective calculation. Count proposed, executed, completed and admitted outcomes separately. If a test cannot distinguish these controls, its performance conclusion is unsupported.

**Discriminating experiment.** Run all controls through the actual future experiment entry, not only the evaluator helper. Require the valid solver to remain successful and each negative to fail for its intended reason. Keep initial failures and final postimages separate. Then reevaluate the original promising candidate rather than discarding it by association.

### RC-176 — Preserve falsified hypotheses as structured cases and search for valid restrictions
**Source:** Rosalind.pdf pp. 5; 9; 26–32.  
**Historical evidence class:** CEGIS_GRAVEYARD_AND_REFINEMENT.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** LoomLab hypothesis design.  
**Earlier overlap:** RC-004; RC-013; RC-015; RC-016; RC-035.

**Source account.** Early text sends falsified hypotheses to a graveyard “never used again”; later curriculum and Schism work uses failures to refine hypotheses and representations.

**Useful mechanism / present reconstruction.** Keep the exact false universal claim and its counterexample, but allow a new hypothesis with a justified narrower domain or different conclusion. A failure of global associativity can motivate an input-restricted property; a failed scale law can motivate a regime distinction. The revision has a new statement and must not inherit the old verdict. Counterexamples become reusable learning data and regression tests, not just tombstones.

**Discriminating experiment.** Start with an overbroad arithmetic or relational hypothesis, retain its witness, propose an explicit restricted version, and independently evaluate both. Verify that the new restriction actually excludes the old counterexample for a meaningful reason and is not merely a lookup table over training failures.

### RC-177 — A law that is true abstractly still needs an operationally relevant interpretation
**Source:** Rosalind.pdf pp. 4–9; 26–32.  
**Historical evidence class:** LAW_PROMOTION_AND_CATEGORICAL_REWRITE_AUDITS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Compiler/realization interface principle.  
**Earlier overlap:** RC-014; RC-028; RC-087.

**Source account.** The initial audit shifts from hardcoded “universally true” rewrite laws toward user-defined promotion, while later IR work adds partiality, effects and resources.

**Useful mechanism / present reconstruction.** Preserve the positive aim of reusing one abstract theorem across many user implementations. Its application identifies the actual operation, equality, domain and observable behavior. For checked arithmetic or stateful code, an abstract equation may fail to preserve operational outcomes even though it is valid in another model. Sampling remains useful for finding counterexamples and prioritizing proof work; exact finite coverage or another admitted argument establishes the stronger claim.

**Discriminating experiment.** Pair a lawful mathematical model with a wrong implementation, and a value-preserving rewrite with changed failure order. Include an actual correct user-defined finite operation as a positive. This tests that rigorous promotion is possible, not merely that every extension is refused.

### RC-178 — Research outputs can be useful at several evidence strengths without pretending they are all proofs
**Source:** Rosalind.pdf pp. 5–6; 12; 30–32; 49–55.  
**Historical evidence class:** TESTING_PROOF_AND_CONJECTURE_PIPELINES.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Evidence-envelope design.  
**Earlier overlap:** RC-015; RC-026; RC-038; RC-073.

**Source account.** The source moves between observations, conjectures, sampled laws, exact small facts, intervals and proposed universal theorems.

**Useful mechanism / present reconstruction.** Give these results productive but different consumers. A measured regularity can guide a search budget; a bounded counterexample can refute its exact claim; a certified finite table can support the selected finite interpretation; a proved theorem can support an admitted transport. Uncertainty does not make all research output unusable. The receiving policy must state which strength is enough for that action, and heuristic use must not silently affect language correctness.

**Discriminating experiment.** Create one result of each selected class and exercise a search-ranking consumer, a model-certification consumer and a compiler-rewrite consumer. Require positive acceptance where the policy permits it, not just rejection tests. Log how an empirical discovery is later strengthened or narrowed.


## 14.8 Changes, coordination and historical recovery

### RC-179 — Preserve the relation between a design intention, a patch and its observed outcome
**Source:** Rosalind.pdf pp. 15–25; 46–48; 60–61.  
**Historical evidence class:** ORCHESTRATION_AND_WARP_PROVENANCE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Tooling/recovery design.  
**Earlier overlap:** RC-020; RC-021; RC-037; RC-051; RC-108.

**Source account.** The transcript proposes graph-like histories linking requests, plans, tool actions, code changes, checks and later reinterpretations. Its long role discussions also show how a proposed action can be confused with an executed one.

**Useful mechanism / present reconstruction.** Recover a modest causal/provenance account: exact requested change, selected plan, produced patch, consumed inputs, observations and review decision. Temporal adjacency does not establish causal proof, but the links support debugging and reproducible comparisons. The data is especially valuable when revisiting an idea whose first implementation failed for an unrelated reason.

**Discriminating experiment.** Follow a failed translation experiment from requirement to source postimage and execution. Change only its adapter and compare outcomes. Require the system to distinguish “idea refuted,” “implementation failed,” “test inconclusive,” and “not executed.”

### RC-180 — Typed semantic patches could make exploration and review more precise
**Source:** Rosalind.pdf pp. 60–61.  
**Historical evidence class:** WARP_GRAPH_PATCH_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Promising tooling prototype.  
**Earlier overlap:** RC-079; RC-091; RC-095; RC-096.

**Source account.** Warp is proposed as a structured change/reasoning medium rather than treating an edit only as a line diff. The narrative connects patch operations, contexts, invariants and proof-like review.

**Useful mechanism / present reconstruction.** A patch can bind an exact base snapshot, affected declaration/occurrence, expected preimage and intended postcondition. It can carry derived facts and invalidation requirements while remaining a proposal until checked. Human-readable diffs should remain available. This enables smaller review units and more reliable speculative branches without claiming every edit is automatically semantics-preserving.

**Discriminating experiment.** Implement only rename-display-label and replace-expression proposals over a tiny immutable syntax graph. Test stale bases, shared occurrences and wrong owners. Compare reviewability with text diffs; require the same independent semantic checks before publication.

### RC-181 — Reversible patch records require preimages or genuinely invertible operations
**Source:** Rosalind.pdf pp. 60–61.  
**Historical evidence class:** REVERSIBILITY_AND_GROUP_LANGUAGE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Patch contract refinement.  
**Earlier overlap:** RC-091; RC-095; RC-096.

**Source account.** The historical discussion connects reversible transformations, algebraic patch composition and constrained terminating computations.

**Useful mechanism / present reconstruction.** Termination does not imply invertibility: assigning zero terminates while discarding the old value. A reversible patch system can preserve preimages or restrict itself to invertible operations, but those are explicit mechanisms. Undoing a repository edit also cannot undo an already published external effect merely by reversing bytes. Distinguish source restoration, semantic inverse and compensation.

**Discriminating experiment.** The new probe contrasts disjoint edits and a set-to-zero edit. In a prototype, replay a patch forward and restore its recorded preimage. Reject undo when another edit changed the target, rather than overwriting unrelated work under an algebraic label.

### RC-182 — Commuting edits form a useful partial algebra for parallel work
**Source:** Rosalind.pdf pp. 60–61; 59.  
**Historical evidence class:** PATCH_COMPOSITION_AND_BRAID_DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Tooling experiment.  
**Earlier overlap:** RC-010; RC-046; RC-078; RC-095.

**Source account.** The source proposes algebraic composition of edits and concurrent work described as braiding. Later coordination discussions also notice that supposed independent tasks may share prerequisites or source.

**Useful mechanism / present reconstruction.** Independence can be tested against exact read/write and semantic dependency footprints. Some edits commute; others conflict or alter the assumptions of the other. A partial composition operation is sufficient—there is no need to assert a group or braid law for all patches. Disjoint byte writes can still interact through resolution, interfaces or generated indexes, so semantic dependencies matter.

**Discriminating experiment.** The new finite probe shows commuting disjoint field assignments and noncommuting writes to one field. Extend it with two text-disjoint declaration edits that create a resolution ambiguity. Compare declared independence with actual merge validation and retained source bindings.

### RC-183 — Proof-carrying changes should name the property preserved, not advertise universal correctness
**Source:** Rosalind.pdf pp. 60–61.  
**Historical evidence class:** PROOF_PATCH_AND_GOVERNANCE_PROPOSAL.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Long-term checked tooling interface.  
**Earlier overlap:** RC-086; RC-087; RC-096; RC-108.

**Source account.** The Warp discussion envisages changes accompanied by reasons or proofs and a governance mechanism for accepting them.

**Useful mechanism / present reconstruction.** A useful patch certificate establishes a particular relationship: well-formedness, interface compatibility, exact preservation, a named refinement, or an approved migration. It cannot establish unspecified user intent or universal correctness. An honest bounded certificate is still valuable: reviewers can focus on changed obligations and unsupported claims rather than rediscover every invariant.

**Discriminating experiment.** Provide two patches both preserving formation, only one preserving the selected behavior. Verify that a formation certificate cannot authorize the stronger replacement. Include a deliberately meaning-changing migration with explicit new authority, rather than forcing it into a false equivalence claim.

### RC-184 — Calibrate agent roles by task outcomes and information separation
**Source:** Rosalind.pdf pp. 15–25; 46–48; 52–56.  
**Historical evidence class:** ROLE_TABLES_AND_TOOL_CALIBRATION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Optional engineering-process experiment.  
**Earlier overlap:** RC-021; RC-037; RC-048; RC-051; RC-108.

**Source account.** The transcript proposes investigators for spatial, historical, causal, structural and semantic questions, then builder counterparts, skill calibration and fresh-eyes critics. Repeated persona confusion shows why role labels and actual workers must be distinguished.

**Useful mechanism / present reconstruction.** Use explicit questions, accessible evidence and decision rights rather than assuming named personas supply independent expertise. A reviewer can first inspect source without the producer’s verdict, then compare findings. Tool parameters and task allocation can be evaluated for accuracy, useful coverage, token cost and elapsed work. More agents are not automatically better, but task-specific decomposition is worth testing.

**Discriminating experiment.** On a fixed set of known defects and correct controls, compare one reviewer with two independently scoped reviews under a matched budget. Count false positives as well as discoveries and identify duplicated work. Preserve disagreements before synthesis; agreement after seeing the same narrative is not independent corroboration.

### RC-185 — Compressed coordination vocabulary needs a readable expansion and exact referents
**Source:** Rosalind.pdf pp. 60–61; 15–25.  
**Historical evidence class:** COMPACT_SIGNAL_AND_HUMAN_LANGUAGE_PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Timing / owner:** Optional interface experiment.  
**Earlier overlap:** RC-024; RC-025; RC-051; RC-113.

**Source account.** The late dialogue explores compact signals, structured records and a human language layer for describing intentions and constraints.

**Useful mechanism / present reconstruction.** A controlled shorthand may reduce repetition if each symbol expands to a precise, versioned meaning and exact subject references. It is not a source of permissions, proof or cryptographic authenticity. Retain ordinary explanations for review and measure whether compression preserves distinctions after context loss. A label such as “high confidence” cannot replace the claim and evidence.

**Discriminating experiment.** Encode a few real handoffs in plain prose and in a reversible compact representation. Ask a fresh reader to reconstruct required inputs, permissions and stop boundaries. Compare semantic reconstruction errors and token cost; discard abbreviations that save space by hiding unresolved questions.

### RC-186 — A persistent blackboard should preserve disputed claims and their scope
**Source:** Rosalind.pdf pp. 15–25; 52–56.  
**Historical evidence class:** MASTER_BLACKBOARD_AND_SUCCESSION_PROTOCOL.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Recovery/tooling principle.  
**Earlier overlap:** RC-020; RC-022; RC-037; RC-051; RC-108.

**Source account.** The source proposes a compact active blackboard and wake-up protocol, at one point telling future agents to ignore conflicting raw history. Later corrections repeatedly revise roles and supposed active facts.

**Useful mechanism / present reconstruction.** A current-state view is useful, but it should link to exact decisions, source observations and unresolved contradictions. Distinguish a selected working assumption from a checked fact and a historical report. Context compaction should retain the question being answered, not merely the latest confident sentence. This protects promising later ideas from being erased by an earlier blanket rejection as well as protecting code from false success claims.

**Discriminating experiment.** Present a compacted record containing two reports from different source states. Require reconstruction of their scopes and the current unresolved question. Verify that a newer summary cannot silently turn a proposed implementation into an executed one or an unproved idea into a rejected impossibility.

### RC-187 — Self-hosting should expose useful semantics, not optimize a file-count target
**Source:** Rosalind.pdf pp. 5–8; 56–58; 62–63.  
**Historical evidence class:** LOOMIFICATION_AND_PORTING_REPORTS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Long-term compiler/library roadmap.  
**Earlier overlap:** RC-049; RC-050; RC-107; RC-118.

**Source account.** The conversation tracks percentages of Rust files converted to Loom, identifies ripeness, and later calls for extracting actual solvers and generators. It also preserves native-code ambitions beyond Rust.

**Useful mechanism / present reconstruction.** Porting can make algorithms visible to Loom’s analyses and provide demanding language tests. Prioritize coherent executable units and the semantics they expose, not a percentage of files or arbitrary FFI-call count. A Rust implementation of a mathematical kernel can be legitimate under an exact bridge; a Loom rewrite is not automatically more correct. Self-hosting and removal of a bootstrap-language dependency are distinct from supporting AOT/native targets.

**Discriminating experiment.** Choose one small pure algorithm with an independent oracle. Compare the original implementation, the new Loom implementation and any generated native result under the same contract. Record unsupported language features rather than embedding hidden host shortcuts to make the port appear complete.

### RC-188 — Preserve recovered algorithms as independent assets even when the current parser is broken
**Source:** Rosalind.pdf pp. 57–60; 62–63.  
**Historical evidence class:** SCAVENGER_PROPOSALS_AND_SCOPE_REDIRECTS.  
**Disposition:** HISTORICAL-POINTER; RECOVER-INTERFACE.  
**Timing / owner:** Historical recovery now; execution later.  
**Earlier overlap:** RC-049; RC-050; RC-059; RC-117; RC-118.

**Source account.** The later conversation names exact 2-opt, Held–Karp dynamic-programming and generator source regions, then sometimes declares all extraction impossible until parser work completes.

**Useful mechanism / present reconstruction.** A broken executable path blocks claims that a translated program runs; it does not prevent preserving source, documenting mathematics, building an external reference oracle, or identifying dependencies. Keep these recovery activities separate from authorized compiler repair and later integration. The original algorithms may have value even if the surrounding research system was unreliable.

**Discriminating experiment.** Recover one exact source unit with inputs, outputs, invariants and tests. Mark translation readiness independently from source availability. Seek original solvers.rs regions and compare them with the PDF claims; do not recreate a plausible algorithm and call it the recovered file.

### RC-189 — Reconstructed categorical structure must retain exact owners, ports and remapped references
**Source:** Rosalind.pdf pp. 62–63; 7–9.  
**Historical evidence class:** LATE_BINDING_AND_GRAPH_RECONSTRUCTION_DISCUSSION.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Near-term specification cross-reference.  
**Earlier overlap:** RC-024; RC-080; RC-095; RC-116.

**Source account.** The closing compiler discussion returns to constructor patterns, primitive recognition, graph IDs and phase-local transformations rather than treating all representation changes as mathematical equivalence.

**Useful mechanism / present reconstruction.** Preserve the actual semantic declaration resolved by binding, constructor ownership and ordered fields through each graph reconstruction. Local arena handles are not stable identities and must be remapped with their owning graph. This is compatible with many physical representations and with the new MG/SSG/PSG separation; it does not revive ProgramCausalGraph or old string-based layouts.

**Discriminating experiment.** When the owning implementation is reviewed, use same-spelled constructors from different owners, reordered allocation and a shared subexpression. Require the same semantic selection and correct occurrence remapping. A pattern must not become an invocation or select a constructor by capitalization after binding.

### RC-190 — Keep inference failure, unsupported semantics and lexer nonprogress distinguishable
**Source:** Rosalind.pdf pp. 2–4; 62–63.  
**Historical evidence class:** PASTED_BINDER + LATE_COMPILER_DIAGNOSTICS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Compiler negative-test inventory.  
**Earlier overlap:** RC-013; RC-025; RC-105; RC-110.

**Source account.** The historic binder contains fallback Int shape extraction and special-name recognition; the closing discussion raises pattern validation, lexer ambiguity and progress problems. The text mixes proposed repairs with reports.

**Useful mechanism / present reconstruction.** Recover the exact negative cases, not the old implementation. A missing semantic relationship should remain unestablished or invalid under its contract, not become I64 for convenience. Lexer/parser progress is a separate operational invariant: each step consumes input, changes a finite control state toward progress, or returns a defined outcome. A high recursion cap is not a proof of either property.

**Discriminating experiment.** Preserve nested generic/comparison syntax cases, malformed token sequences, missing constructor owners and ungrounded signature variables. Test progress independently of accepted syntax, and distinguish a source error from a parser hang or internal panic. These are future/current-owner review inputs, not claims that those defects survive in the current compiler.

### RC-191 — Research merit and implementation authority should be recorded on separate axes
**Source:** Rosalind.pdf pp. 1–63.  
**Historical evidence class:** CROSS_CUTTING_RECOVERY_ASSESSMENT.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Timing / owner:** Applies to this recovery increment.  
**Earlier overlap:** RC-001; RC-012; RC-015; RC-050; RC-075; RC-110.

**Source account.** Rosalind alternates between concrete mechanisms, unsupported mathematical identifications, real code excerpts, contradictory status reports, and later corrections. Greg explicitly asks that earlier mistakes not bias evaluation of later ideas.

**Useful mechanism / present reconstruction.** An attractive mechanism may have no implementation; a poor explanation may accompany a useful algorithm; a correct implementation may answer the wrong experimental question. Record the historical claim, recovered detail, present reconstruction, expected value and missing evidence separately. Refusing to grant compiler authority is not a reason to refuse a research experiment or to call an idea worthless. Preserve positive cases and meaningful alternatives.

**Discriminating experiment.** For each high-priority idea, identify a test that could support it as well as one that could refute the proposed form. Revisit old quarantine entries only through an explicit new formulation and evidence; do not silently rewrite their historical claim status.


# 15. Four reconstructions that deserve more than a caution label

These are new analysis built from the source's mechanisms. They are not claims that the historical implementation executed these definitions.

## 15.1 The Observatory: make the research question an input

The most important correction to the historical workflow is not a new solver. It is to distinguish which object an experiment is varying.

```text
Problem instance and mathematical assumptions
                     |
Fixed, validated execution mechanism
                     |
Observed state / transition / outcome
                     |
Measurements with exact definitions and costs
                     |
Conjectures about relationships among those measurements
                     |
Independent evaluation, counterexamples and revised hypotheses
```

A second lane can test an intervention policy against the fixed baseline. A third can search for new programs. Neither lane needs to be active for the Observatory to function.

This gives at least four explicit experiment modes:

| Mode | Fixed | Varied | Appropriate conclusion |
|---|---|---|---|
| Instrument calibration | Known subject and expected relationships | Observer/adapter implementation | The instrument measures its specified quantity within the tested scope |
| Structural characterization | Validated mechanism and declared regime | Instances and controlled perturbations | Conditional empirical relations or exact bounded facts |
| Controller comparison | Object-level mechanism and evaluation corpus | Measurement/attention/intervention policy | Benefit or harm under the stated objective and resource budget |
| Program synthesis | Semantics, grammar and checking contract | Candidate implementations | Accepted candidates or search evidence under that exact grammar |

Calling a fixed Select–Force loop “physics” does not remove its algorithmic content. The useful point is that its structure is not being synthesized. Likewise, a metric selector is an algorithm; what matters is whether its choice is the subject of the experiment or an unrecorded moving part.

**The first productive experiment would be deliberately modest.** Keep one small exact reference solver and one imperfect construction heuristic fixed. Choose a controlled input family. Measure a few quantities whose definitions are cheap and clear. Ask whether a formula predicts the heuristic's excess cost or failure better than a simple baseline. Freeze that formula and test it on other base instances before allowing it to influence the controller.

This does not require waiting for SRE to recognize every structure, a global MG, a general theorem prover, or a full compiler rewrite. It does require keeping it separate from compiler conformance. If promising, the measurement/research interfaces can later consume MG definitions and PSG-selected claims without being allowed to mint compiler authority.

## 15.2 Projective addition: the formula really works, with the right contract

The historical formula is

\[
\phi(d)=\frac{d}{1+d},\qquad
\phi^{-1}(x)=\frac{x}{1-x},\qquad
x\oplus y=\frac{x+y-2xy}{1-xy}.
\]

Here distances are nonnegative dimensionless quantities. With physical units, select a positive reference scale \(s\) and use \(\phi_s(d)=d/(s+d)\); the same formula for \(\oplus\) follows when both operands use that scale.

For finite \(d\ge0\), \(\phi(d)\in[0,1)\), and direct substitution gives

\[
\phi(a+b)=\phi(a)\oplus\phi(b).
\]

Because \(\phi\) is a bijection between these carriers, ordinary addition's associativity and commutativity transport to \(\oplus\). Its identity is 0. The strictly positive fragment \((0,1)\) is closed under \(\oplus\) but does **not** contain that identity. It should not be called a monoid with identity 0 unless the carrier is enlarged.

This is a real model-construction pattern: define the new operation by transport through a bijection, then prove the correspondence once. It is more general and more convincing than validating a few sampled equations.

### The objective must use the transported operation

Take two cost vectors:

```text
A: (1, 10), ordinary total 11
B: (4, 4), ordinary total 8
```

Naïvely adding separately encoded costs produces:

```text
A: 1/2 + 10/11 = 31/22
B: 4/5 + 4/5 = 8/5
```

That ranks A lower than B, reversing the original objective. Proper transported totals are:

```text
A: φ(11) = 11/12
B: φ(8)  = 8/9
```

and preserve the ranking. The algebraic representation can preserve a problem exactly, but only if every relevant operation follows its bridge.

The source's bi-homographic coefficients are compatible with this formula. A correct streamed implementation remains separate work: finite rational examples do not establish a productive arbitrary-real comparator. Signed dual potentials, subtraction, missing edges and explicit infinity also require their own quantity-specific contracts. Near 1, coordinates are bounded while distinctions may require increasing precision; bounded storage values do not imply bounded total work.

**Design opportunity:** retain this as a named cost algebra and a future example of transported mathematical structure. Do not replace Loom's default arithmetic or pretend that the finite F01–F05 admission already certifies it.

## 15.3 The Hermit: replace a false shortcut with an exact interface

Let \(V\) be a finite set of at least two base vertices in a complete symmetric weighted graph, and let \(h\) be an added vertex. Define

\[
HP_V(a,b)=\min\{\text{cost of a Hamiltonian path through every vertex of }V
\text{ with endpoints }a,b\}.
\]

Then

\[
\operatorname{OPT}(V\cup\{h\})=
\min_{a\ne b\in V}\bigl(d(h,a)+HP_V(a,b)+d(b,h)\bigr).
\]

**Why this is exact.** Remove \(h\) and its two incident edges from any complete tour. The remainder is a Hamiltonian path over \(V\) with endpoints \(a,b\). Its cost is at least \(HP_V(a,b)\), giving one inequality. Conversely, any such path can be connected through \(h\) to make a tour, giving the other. This argument is independent of the finite examples in §18.

The old expression \(\operatorname{OPT}(V)+2D\) overlooks which base path is needed. In the one-dimensional Euclidean instance

```text
V = {−1, 0, 1}
h = 10
centroid(V) = 0, so D = 10
```

the base optimum is 4, the augmented optimum is 22, and the claimed shortcut gives 24.

The correction supplies a better experiment. A candidate algorithm can be evaluated on whether it finds good **boundary endpoints and an appropriate internal path**, not just whether it finds a good base cycle. The global optimum may require an internal path not obtained by cutting an optimal closed base tour.

For Euclidean base points lying within radius \(r\) of a center \(c\), with \(D=\|h-c\|>r\), triangle inequalities yield the coarse but valid bounds

\[
2(D-r)+\min_{a\ne b}HP_V(a,b)
\le\operatorname{OPT}(V\cup\{h\})
\le2(D+r)+\min_{a\ne b}HP_V(a,b).
\]

They make the “roughly two long edges” intuition precise without asserting an exact additive separation from the base tour optimum.

**Design opportunity:** a future SRE can look for small boundaries, and an algorithm contract can specify the boundary-conditioned table it needs. A single local optimum is often the wrong exported summary. EXT-R08 supplies a restricted algorithmic comparison for bounded-treewidth connectivity problems, not a claim that all clustered instances have an efficient exact decomposition.

## 15.4 The Schism: learning an abstraction, not measuring the number of names

Let \(I\) be a finite observation corpus and \(O\) an explicitly selected observation function. Define

\[
f\sim_I g\quad\text{when}\quad
O(f,i)=O(g,i)\ \text{for every }i\in I.
\]

This is an exact equivalence of the **recorded observations on that corpus** when the observation equality itself is exact. It is not automatically contextual equivalence of programs.

For identity and squaring, the corpus \(\{0,1\}\) gives equal outputs. Adding input 2 separates them. The source's valuable idea is to make that separation improve the vocabulary:

```text
Current representation groups several candidates.
A distinguishing input exposes different relevant behavior.
Preserve the candidates and the witness.
Introduce or select a feature explaining the distinction.
Rebuild the finite grouping and test the refined language elsewhere.
```

The translation path must permit the distinction to be observed. If all candidates are executed only after being collapsed through the same lossy string, comparing those executions cannot validate the information that was removed. Page 47's AtomicModel report is therefore especially important: it suggests a historical implementation to recover and assess as a possible independent evaluation path.

The goal is not to force one unique name per syntax tree. Good abstractions intentionally identify different expressions. The question is whether they preserve the observations required by the consumer. Equal tour costs can be enough for one ranking experiment and inadequate for an execution rewrite that observes the tour, failure, resources or state.

**Design opportunity:** SRE could propose discriminators and reusable structures; LoomLab could search for hypotheses about them; a separate checked equality path could establish the stronger relations used by MAE or the compiler. DreamCoder is a useful comparison for learning reusable program abstractions, but its own neural/Bayesian machinery is not silently selected for Loom. [EXT-R07]

# 16. Reconsidered priorities and near-term design implications

## 16.1 What should influence the current specification design

These are recommendations for the owners of the relevant chapters/contracts, not assertions that their current source is deficient. This task did not audit the live checkout or compare every adopted clause again.

| Design subject | Specific implication from Rosalind | Near-term treatment |
|---|---|---|
| MG/SSG/PSG capabilities | A relation can have a denotation without an executable enumerator; a theorem can be retained without Loom translation or realization | Keep representation, query/checking, enumeration and executable capabilities distinct. Do not make one finite table the universal mathematical ontology. RC-129/130/140/144 |
| MG storage and identity | Large cold proofs and rich presentations should not make every compile load the entire corpus | Pin exact references and session availability; treat indexes as filters and cache/query policy as separate. RC-140 |
| Language constructors and AVS matching | Current constructor patterns need exact resolved declarations; future lawful views need not be physical-tag inspection | Explain the current rule without prohibiting all future representation-independent elimination. RC-123/132/133 |
| Implementation correspondence | User-defined operations should have an extensible route to the same justified optimizations as builtins | Preserve admitted-method extension points and positive user-defined examples; do not admit sampled law promotion. RC-126/177 |
| Real numbers and numeric models | Refinable exact denotations, approximate observations and resource-sensitive comparisons are separate | Keep future numeric contracts compatible with explicit producers/enclosures, not a universal total real comparator. RC-145–147 |
| Compiler versus backend | Semantics, control and usage survive while layouts/timing/RC are selected later | Preserve this junction; do not add FPGA implementation prerequisites. RC-135–139 |
| Explanatory specification | Conditional contracts and independently usable witnesses can be presented without placing every proof in a function header | Use a worked “implementation plus justification” account, with nonempty/sorted minimum as an illustrative future case. RC-128 |
| Research integration | A metric or conjecture may guide search without authorizing a compiler rewrite | Define receiving capabilities and evidence strengths, not a global verified flag. RC-148/178 |
| Historical extraction | Broken parser integration does not prohibit source salvage or isolated mathematical experiments | Keep recovery, design, implementation and execution readiness separate. RC-167/188/190 |

The selected finite-first profile remains an excellent narrow implementation testbed. This increment argues that its small scope should be a **profile**, not the permanent definition of everything MG can represent or everything LoomLab may investigate.

Similarly, the absence of an immediately executable form is not a reason to omit a mathematical definition. A semantic-only object can support explanations, dependency analysis, imported theorem organization or later evidence production even before the compiler can use it to execute code.

## 16.2 The most promising next experiments

The research priority is not the same as the compiler dependency order. My preferred short list is:

**First: the isolated Observatory.** Freeze one validated mechanism and compare a small set of metrics against held-out outcomes under matched total budgets. This most directly realizes Greg's clarified request and exposes whether later controller complexity is valuable. RC-148–156.

**Second: the Hermit family with exact boundary oracles on small cases.** It supplies controlled parameter variation and an interpretable failure mechanism without requiring a general topology engine. RC-159–162.

**Third: semantic vocabulary refinement.** Recover the direct AtomicModel interface if source becomes available; otherwise define a new tiny reference semantics explicitly. Test representation fidelity before measuring “discoveries.” RC-166–175.

**Fourth: transported cost arithmetic and refinable observation.** Preserve the exact algebraic derivation and compare implementations on rational and later admitted nonrational inputs. Evaluate total work and decision usefulness, not just absence of floating-point rounding. RC-145–147.

**Fifth: a sequence-view prototype.** Compare a linked representation and an immutable borrowed buffer under one small admitted elimination interface. Include ownership and invalidation negatives and allocation counts. RC-132–134.

All five can be assessed as bounded external experiments. None requires restoring every historical module, broad Lean import, a live global MasterGraph service, or a finished self-hosting compiler.

## 16.3 What remains longer-term—but genuinely worth retaining

The multi-level Analyst, scheme-aware probes, local-to-global assembly, abstract arbitration, hardware lowering, semantic patches and program-library learning are not rejected because they are ambitious. They need sharper contracts and discriminating examples. Their expected value is different:

- The Analyst may improve **where computation is spent**.
- A richer algebraic or topological representation may improve **which hypotheses can be stated and distinguished**.
- Boundary-conditioned composition may improve **which exact or approximate algorithms can be assembled**.
- Lawful views and realization bridges may improve **which implementations ordinary structural code can use**.
- Semantic patches may improve **how changes can be explored and reviewed without losing their context**.

These are substantive capabilities, not merely names for existing checks. The first implementation should be chosen by the clearest useful example, not by selecting the richest formalism in advance.

## 16.4 What should not change merely because this file was recovered

This file does not authorize code edits, specification adoption, evidence transfer, a new compiler gate, or restoration of the old PCG pipeline. Existing compilation work and its exact stop boundaries stay under their own authority.

There is no reason to delay the first runnable preview until the Observatory, global corpus, differential controller, FPGA backend or self-hosting system is complete. Conversely, there is no reason to postpone every useful semantic design question until those systems are implemented. Define the extension seams before their first irreversible encoding/consumer decision; implement them when the owning capability is selected.

The earlier instruction to reproduce historical experiments before accepting their results remains valid. It is **not** a prohibition on deriving a new, well-specified model now, proving an elementary relationship, or testing a fresh prototype whose origin is honestly identified.

# 17. Source coverage and additional recovery inventory

## 17.1 Page-based coverage

All 63 pages received a page-by-page topical survey, with close reading of the substantive design exchanges and the code passages supporting new entries. Repeated source dumps and copied mathematical background were not audited as complete implementations. This is a broad concept-mining pass, not a claim to have reconstructed every historical file or checked every line of pasted code.

| Rosalind pages | Material surveyed | Principal records |
|---|---|---|
| 1–4 | Unified syntax, structures/relations, binder and constructor patterns, primitive-only law audit | RC-123–127; RC-177; RC-190 |
| 5–6 | Law promotion, generators, FFI, buffer/list views, Galois concretization | RC-126–134; RC-145 |
| 7–9 | Semantic IR junction, fields/ports, usage, hardware, arbitration, initial Elevator | RC-135–139; RC-157; RC-169 |
| 10–11 | Schemes, hot/cold mathematics, compilation plans and structural selection | RC-125; RC-140–144; RC-164/165 |
| 12–15 | Graduation, population dynamics, constructive analysis and projective costs | RC-145–147; RC-149; RC-153–158 |
| 16–20 | Investigation roles, prerequisites, coordination and knowledge organization | RC-143/144; RC-179; RC-184–186 |
| 21–25 | Epistemic roles, definitions, implementation boundaries and stored knowledge | RC-130; RC-178/179; RC-184/186 |
| 26–29 | Solver bounds, suspicious measurements, strategy use, controller observations | RC-147; RC-174/175; RC-178 |
| 30–34 | Schism audit, bridge semantics, fixed corpus, strategy interpreter | RC-166–171; RC-175/176 |
| 35–40 | Atomic execution, composition, selection and stateful search | RC-168/169; RC-172–175 |
| 41–46 | Vocabulary, bridge audits, strategy execution and integration reviews | RC-167–172; RC-179/184 |
| 47–51 | Concrete AtomicModel report; explicit Observatory request; switches/regimes | RC-148–156; RC-167/168; RC-172 |
| 52–56 | Effective subsystem isolation, configuration experiments, persistent context | RC-150–156; RC-184–187 |
| 57–59 | Self-hosting/extraction plans, structured generators and Hermit | RC-157–163; RC-187/188 |
| 60–61 | Structural scaling, Warp, patch algebra, proof/coordination language | RC-161/162; RC-179–186 |
| 62–63 | Return to compiler declarations, patterns, exact IDs, lexer and recovery work | RC-123/124/128/130; RC-188–191 |

The print footer dates the export, not every exchange. Old phase numbers, execution claims and file lengths remain source reports. The conversation contains its own corrections and contradictory claims; no single “final verdict” is treated as an executed implementation.

Rendered page 14 was inspected for the transported-addition formula. Extracted text was used for the dense prose and code; no OCR was used. Some browser mathematical glyphs are missing from extraction, so portable locators use the page plus named concept/function and explicit source formulas where present. No conclusion relies on guessing a missing equation glyph.

## 17.2 Named code and document leads

The following are **historical locators**, not a claim that these files exist in the present repository. Where a path was given only as a basename or family, its containing directory remains unresolved.

| Locator or symbol | Pages | Evidence and reason to seek it |
|---|---|---|
| `src/pcg/phases/binding.rs` | 2–4 | Substantial pasted code; constructor-kind, scope and provisional-shape negatives |
| `src/compiler/match_desugar.rs` | 1–2; 62–63 | Reported implementation; semantic versus physical pattern elimination |
| `src/egraph/law_compiler/primitives.rs`, `src/egraph/rules/algebraic.rs` | 4–5 | Pasted registry/rule excerpts; precise primitive applicability |
| `docs/specifications/future/58_law_promotion_protocol.md` | 5 | Proposed document text; generators, shrinkers and user-law promotion |
| `loom_runtime/src/stdlib/collections.rs`, `src/runtime/persistent/value.rs` | 5–6 | Pasted enum/report; distinguish actual cons lists from proposed virtual views |
| `src/loomlab/dominator/galois.rs`, `stdlib/loomlab/dominator/galois.loom` | 6 | Reported conversion and function signatures; `gamma_enumerate`, `edge_freedom`, `is_consistent` |
| `src/pcg/ir.rs`, `LoomIRGraph`, `LoomIREdge`, `EdgeDiscipline` | 7–9 | Several proposed IR definitions, not byte-exact installed source |
| `src/loomlab/void/category.rs`, `lawvere.rs`, `enumerator.rs`, `yoneda.rs`, `metrics.rs`, `kan.rs` | 7; 30–32; 47–49 | Reported files and roles; distinguish free syntax, observation and operational semantics |
| `src/loomlab/controller/elevator.rs`, `saturation.rs`, `modes.rs` | 9; 12 | Reported controller plus code sketches; graduation and reactivation policy |
| `stdlib/loomlab/void/curriculum.loom` | 9 | Reported scaffold; not a proven scale-transport theory |
| `src/loomlab/held_karp_lagrangian.rs` | 12–15; 26–29 | Reported potentials/bounds and missing trajectory history |
| `src/loomlab/signal_layer.rs` | 12 | Reported publish/subscribe channel for metrics and potentials |
| `src/loomlab/sheaf/hodge.rs`, `src/loomlab/controller/harmonic.rs` | 12–13 | Reported Hodge/heat machinery; seek actual carriers/operators and consumers |
| `src/loomlab/ecosystem/ecosystem.rs`, `src/loomlab/scientist/mod.rs`, `src/sre/metric_prober.rs` | 12–13 | Reported population, monitor and metric interfaces |
| `src/bin/tsp_audit.rs`, `SynonymTracker`, `eval_morphism_direct` | 30–31 | Proposed audit with acknowledged assumed executor; preserve as a design skeleton |
| `src/loomlab/strategy/atomic.rs`, `compiler.rs`, `executor.rs` | 33–48 | Reported and pasted ISA/parser/executor details; real generator/value mismatch |
| `src/loomlab/void/atomic_generators.rs`, `AtomicModel::interpret_generator`, `AtomicValue` | 47–48 | Later concrete interpreter census; high-value independent-semantics lead |
| `src/loomlab/void/tsp_generators.rs`, `morphism_to_strategy_lang` | 26–32; 47–51 | Repeated source-level bridge reports and incompatible vocabularies |
| `src/egraph/strategy.rs`, `StrategyLang`, `StrategyAnalysis`, `StrategyCost` | 41–48 | Pasted catch-all and cost-handling paths; distinguish acceptance from execution |
| `src/loomlab/meta_controller.rs`, `legacy_execution` | 47 | Reported alternate legacy path; investigate exact reachability before deletion |
| `src/bin/tsp_discovery.rs` | 9; 26–59 | Driver/configuration/workload reports; compare consumed configuration with intended experiment |
| `solvers.rs` (reported lines 99–138 and 146–250) | 59 | 2-opt and Held–Karp DP extraction targets; enclosing path not established here |
| `inject_hermit`, `hermit_instance` | 58–59 | Proposed generator sketches and reports; exact mathematical objective still needs its own test |
| `.claude/goblin/MASTER_BLACKBOARD.md`, `.claude/handoff_queue.jsonl` | 15–25; 52–59 | Proposed memory/coordination records; authority and execution not implied by presence |
| `Warp`, semantic patches and compact coordination symbols | 60–61 | Design proposals; no complete checked patch engine recovered |
| lexer/parser context handling and rebuilt categorical mappings | 62–63 | Late design/code leads; keep scope separate from earlier compiler generation |

# 18. Newly constructed probes and their limits

These probes are small **original examples written for this recovery**, not executions of Rosalind's pasted Rust/Loom code, tests of the live compiler, or recovered historical results. Their complete standard-library Python source is included below so the updated ledger is self-contained.

| Probe | Newly observed result | Meaning |
|---|---|---|
| Projective cost algebra | 21 inputs; 441 pairs; 9,261 associativity triples; naïve objective reversal demonstrated | Finite exact-rational checks plus the separate transport argument in §15 |
| Finite Galois construction | Three tours, eight concrete subsets, 730 abstract states; all 5,840 comparisons satisfy the adjunction | One explicit four-city abstraction, not a universal implementation proof |
| Hermit boundary decomposition | Four instances agree with independent complete-tour enumeration; Euclidean collinear counterexample 22 versus false shortcut 24 | Checks the new exact formula, not a historical solver |
| Local/global compatibility | Triangle has zero global binary-inequality assignments; chain has two | Equal overlap projections do not by themselves supply compatible sections |
| Observation refinement | Identity and square agree on {0,1}, separate on adding 2 | Exact finite observation classes can refine without asserting universal equality |
| Composition kinds | Tensor (3,10), fanout (3,4), minimum portfolio 3 | These mechanisms have different domains/results |
| Quotient-algebra information | Same F₂ points for x and x²; nonzero square-zero ε in the dual numbers | Point sets can omit meaningful algebraic structure |
| Patch algebra | Disjoint simple writes commute; competing writes do not; set-to-zero is not invertible | A useful partial algebra, not a group law for all edits |

**Execution environment:** Python 3.13.5, standard library, `-B`; eight groups completed without an assertion failure. These counts must not be added to Loom's compiler test totals.

The algebraic transport and Hermit decomposition also have the elementary arguments given in §15. Finite enumeration illustrates those arguments; it is not their universal proof. The Galois check establishes only the exact finite structure implemented in the probe. The local-consistency example does not disprove any correctly stated sheaf gluing theorem. The patch examples do not validate a production patch system.

All other experiments in individual entries remain **proposed**. No reported historical run, Rust test, Lean theorem, native artifact, or general CF implementation was executed here.

### Reproduction

Copy the following source into `rosalind_concept_probes.py` and run it with Python 3 using only the standard library:

```text
python -B rosalind_concept_probes.py
```

It prints the results and raises on a failed assertion. It writes no repository files and performs no network or external tool invocation.

```python
"""New illustrative finite probes, not recovered Loom implementation tests.
Python standard library. No network, compiler, or repository changes.
"""
from fractions import Fraction as F
from itertools import product, permutations, combinations
import json


def projective():
    ds = tuple(F(i, j) for j in range(1, 5) for i in range(0, 8))
    ds = tuple(sorted(set(ds)))
    phi = lambda d: d / (1 + d)
    op = lambda x, y: (x + y - 2*x*y)/(1-x*y)
    xs = tuple(map(phi, ds))
    for d, x in zip(ds, xs):
        assert x/(1-x) == d and op(x,F(0)) == x
    for a,b in product(ds, repeat=2):
        assert op(phi(a),phi(b)) == phi(a+b)
        assert (a < b) == (phi(a) < phi(b))
    for x,y,z in product(xs, repeat=3):
        assert op(op(x,y),z) == op(x,op(y,z))
    a,b = (F(1),F(10)), (F(4),F(4))
    assert sum(a)>sum(b) and sum(map(phi,a))<sum(map(phi,b))
    return {"distinct_nonnegative_rationals":len(ds),"ordered_pairs":len(ds)**2,
            "associativity_triples":len(ds)**3,
            "naive_sum_reverses_ranking":{"raw":[str(sum(a)),str(sum(b))],
               "naive_encoded":[str(sum(map(phi,a))),str(sum(map(phi,b)))],
               "correct_encoded_total":[str(phi(sum(a))),str(phi(sum(b)))]}}


def tour_edges(order):
    return frozenset(tuple(sorted((order[i],order[(i+1)%len(order)]))) for i in range(len(order)))


def galois():
    edges=tuple(combinations(range(4),2))
    tours=tuple(sorted(set(tour_edges((0,)+p) for p in permutations((1,2,3))),key=repr))
    vectors=tuple(tuple(int(e in t) for e in edges) for t in tours)
    concrete=[frozenset(i for i in range(len(tours)) if mask>>i&1) for mask in range(1<<len(tours))]
    values=(frozenset((0,)),frozenset((1,)),frozenset((0,1)))
    abstract=[None]+list(product(values,repeat=len(edges)))
    def alpha(s):
        return None if not s else tuple(frozenset(vectors[i][j] for i in s) for j in range(len(edges)))
    def gamma(a):
        return frozenset() if a is None else frozenset(i for i,v in enumerate(vectors) if all(v[j] in a[j] for j in range(len(edges))))
    def le(a,b):
        return a is None or (b is not None and all(x<=y for x,y in zip(a,b)))
    for s,a in product(concrete,abstract):
        assert le(alpha(s),a) == (s <= gamma(a))
    return {"undirected_tours":len(tours),"concrete_subsets":len(concrete),"abstract_states_including_bottom":len(abstract),"adjunction_comparisons":len(concrete)*len(abstract)}


def hermit():
    def dist(x,y): return sum(abs(a-b) for a,b in zip(x,y))
    def cost(order): return sum(dist(order[i],order[(i+1)%len(order)]) for i in range(len(order)))
    def tsp(points): return min(cost((points[0],)+p) for p in permutations(points[1:]))
    def path_table(v):
        table={}
        for p in permutations(v):
            key=(p[0],p[-1]); c=sum(dist(p[i],p[i+1]) for i in range(len(p)-1))
            table[key]=min(table.get(key,c),c)
        return table
    cases=[(((-1,),(0,),(1,)),(10,)),
           (((0,0),(0,2),(3,0)),(10,1)),
           (((0,0),(0,2),(3,0),(2,3)),(10,1)),
           (((0,0),(0,2),(3,0),(2,3),(1,1)),(-10,4))]
    rows=[]
    for v,h in cases:
        hp=path_table(v)
        merged=min(dist(h,a)+c+dist(b,h) for (a,b),c in hp.items())
        actual=tsp(v+(h,))
        assert actual==merged
        rows.append({"base_vertices":len(v),"endpoint_states":len(hp),"merged":merged,"independent_tour_enumeration":actual})
    assert tsp(cases[0][0])==4 and tsp(cases[0][0]+(cases[0][1],))==22
    return {"cases":rows,"euclidean_collinear_counterexample":{"base_OPT":4,"D":10,"OPT_plus_2D":24,"actual_OPT":22},"metric_note":"first case is exact 1D Euclidean; other cases are exact Manhattan fixtures, not asserted Euclidean examples"}


def gluing():
    neq={(0,1),(1,0)}
    # Shared-vertex projections of all three local relations agree.
    for coordinate in (0,1): assert {p[coordinate] for p in neq}=={0,1}
    joined=[v for v in product((0,1),repeat=3) if all((v[a],v[b]) in neq for a,b in ((0,1),(1,2),(2,0)))]
    chain=[v for v in product((0,1),repeat=3) if all((v[a],v[b]) in neq for a,b in ((0,1),(1,2)))]
    assert joined==[] and len(chain)==2
    return {"matching_pairwise_projections":True,"triangle_global_assignments":0,"chain_global_assignments":2,"meaning":"projection consistency alone is weaker than a compatible choice of sections"}


def observational_refinement():
    functions={"identity":lambda x:x,"square":lambda x:x*x,"increment":lambda x:x+1}
    def classes(corpus):
        d={}
        for name,f in functions.items(): d.setdefault(tuple(f(x) for x in corpus),[]).append(name)
        return sorted(d.values())
    before=classes((0,1)); after=classes((0,1,2))
    assert ["identity","square"] in before and len(after)==3
    return {"corpus_before":[0,1],"classes_before":before,"new_witness":2,"classes_after":after,"meaning":"exact equality on finite observations is not universal semantic equality"}


def composition():
    inc=lambda x:x+1; double=lambda x:2*x
    tensor=(inc(2),double(5)); fanout=(inc(2),double(2)); portfolio=min(inc(2),double(2))
    assert tensor==(3,10) and fanout==(3,4) and portfolio==3
    return {"tensor_on_pair":tensor,"fanout_on_one_value":fanout,"min_portfolio":portfolio}


def scheme_multiplicity():
    # F_2[epsilon]/epsilon^2 has four coefficient pairs, with epsilon nonzero but square zero.
    mul=lambda a,b:((a[0]*b[0])%2,(a[0]*b[1]+a[1]*b[0])%2)
    elems=list(product((0,1),repeat=2)); eps=(0,1); zero=(0,0)
    assert eps!=zero and mul(eps,eps)==zero
    points_x=[a for a in (0,1) if a==0]
    points_x2=[a for a in (0,1) if a*a%2==0]
    assert points_x==points_x2==[0]
    return {"F2_points_of_x_and_x2":[points_x,points_x2],"dual_number_elements":len(elems),"epsilon_nonzero":True,"epsilon_squared":mul(eps,eps),"meaning":"same base-field points do not preserve the quotient algebra"}


def patch_semantics():
    def update(s,key,value): return {**s,key:value}
    s={"a":0,"b":0}
    ab=update(update(s,"a",1),"b",2); ba=update(update(s,"b",2),"a",1)
    assert ab==ba
    p_then_q=update(update(s,"a",1),"a",2)
    q_then_p=update(update(s,"a",2),"a",1)
    assert p_then_q!=q_then_p
    # Terminating set-to-zero discards data unless the preimage is retained.
    assert update({"a":1},"a",0)==update({"a":2},"a",0)
    return {"disjoint_writes_commute":True,"same_field_writes_commute":False,"terminating_edit_automatically_invertible":False}


if __name__=='__main__':
    results={name:fn() for name,fn in [("projective",projective),("galois",galois),("hermit",hermit),("gluing",gluing),("observation_refinement",observational_refinement),("composition",composition),("scheme_multiplicity",scheme_multiplicity),("patch_semantics",patch_semantics)]}
    print(json.dumps({"scope":"NEW_ILLUSTRATIVE_FINITE_PROBES_NOT_HISTORICAL_LOOM_EXECUTION","groups":len(results),"results":results},indent=2))
```


# 19. External checks, source identities and preservation

## 19.1 Primary references for the new reconstruction

These references are external context consulted on 2026-09-10. They do not certify Loom or retrospectively verify the conversation. References without a full-text claim were checked at their author/abstract pages; the CF discussion additionally uses the inspected version-1 text. The descriptions below state the limited relevance being claimed.

**EXT-R01 — Patrick and Radhia Cousot, “Abstract interpretation: a unified lattice model for static analysis of programs by construction or approximation of fixpoints” (1977).** The authors' account distinguishes concrete/abstract computations, consistent approximations and fixed-point constructions. Relevant to RC-129, not proof that the historical TSP lattice implements that framework.

```text
https://www.di.ens.fr/~cousot/COUSOTpapers/POPL77.shtml
```

**EXT-R02 — David Darais and David Van Horn, “Constructive Galois Connections: Taming the Galois Connection Framework for Mechanized Metatheory” (version 4, 2016).** Its specification/computation distinction is useful when a mathematical denotation is not an enumerator. No dependent public Sort profile or new trusted calculus is selected for Loom.

```text
https://arxiv.org/abs/1511.06965v4
```

**EXT-R03 — Satoshi Egi, “Non-Linear Pattern-Matching against Unfree Data Types with Lexical Scoping” (2014).** A relevant precedent for matching beyond a single freely generated physical representation. Its nondeterministic matching semantics are not imported into Loom merely by citing it.

```text
https://arxiv.org/abs/1407.0729
```

**EXT-R04 — Rachit Nigam, Samuel Thomas, Zhijing Li and Adrian Sampson, “A Compiler Infrastructure for Accelerator Generators” (2021).** Calyx explicitly combines structural hardware descriptions and software-like control, lowering control to finite-state machines. It supports investigating a controlled backend junction, not the claim that arbitrary CCC syntax is already synthesizable or that timing is irrelevant.

```text
https://arxiv.org/abs/2102.09713v1
```

**EXT-R05 — Michael J. Collins, “Arithmetic on Continued Fractions” (version 1, 2024), later revised as “Transcendental Functions on Continued Fractions” (version 2, 2025).** The inspected arithmetic discussion addresses nonconverging straightforward Gosper computations and a modified algorithm. This is a concrete implementation lead. It is not a general decision procedure for equality or productive evaluation of arbitrary computable-real programs.

```text
https://arxiv.org/html/2412.19929v1
https://arxiv.org/abs/2412.19929v2
```

**EXT-R06 — Yuma Ichikawa, “Controlling Continuous Relaxation for Combinatorial Optimization.”** The paper proposes an annealed continuous relaxation with a penalty that changes the emphasis toward discrete solutions. It provides an actual comparison candidate for one relaxation approach. It does not establish that LoomLab's existing population is a Wasserstein gradient flow or that every discrete algorithm is differentiable.

```text
https://arxiv.org/abs/2309.16965
```

**EXT-R07 — Kevin Ellis and collaborators, “DreamCoder: Growing generalizable, interpretable knowledge with wake-sleep Bayesian program learning” (2020 preprint; later revisions).** Its reusable program-library growth is relevant to the proposed refinement of search vocabulary. The system includes neural and Bayesian mechanisms; citing it does not establish a non-neural equivalent or choose that architecture for Loom.

```text
https://arxiv.org/abs/2006.08381
```

**EXT-R08 — Hans L. Bodlaender, Marek Cygan, Stefan Kratsch and Jesper Nederlof, “Solving weighted and counting variants of connectivity problems parameterized by treewidth deterministically in single exponential time” (2012 preprint; later revisions).** This is a restricted precedent for sufficient/representative boundary information in connectivity dynamic programming. It does not turn ordinary dense metric TSP into a bounded-treewidth instance or establish that a proposed SRE recognizes such a decomposition.

```text
https://arxiv.org/abs/1211.1505
```

## 19.2 Exact inputs and preserved material

| Input | Bytes | SHA-256 |
|---|---:|---|
| Supplied ledger v0.1-draft.2 | 129359 | `e214fe042412e52c56f4bd3c3e918b133f175818b1ff71c46071abfd38a508f5` |
| Rosalind.pdf | 3661506 | `76661909bda469e14381c84e6f86ccaede92531028d0fd2fd71449e80026e0b6` |
| New illustrative probe source | 6872 | `2578501bf56c0a14c06249da9bb6fe7161e322a90c9130907c45c3cf993e67fb` |


The predecessor's body from `## 0. Authority boundary` through the end of §12 is preserved **byte-for-byte**. Its 122 existing IDs are not renumbered, overwritten or silently given stronger evidence. Only the document-level version/date/source/navigation header is refreshed before appending §§13–19. The old “current work” assessments remain explicitly historical; this increment supplies the new comparison rather than rewriting their chronology.

Checks for this increment cover: exact input preservation; unique new IDs and complete RC reference ranges; all original recovery headings unchanged; balanced fenced code; the eight newly constructed probes; and existence/readability of the output Markdown. They are not specification adoption, compiler conformance, an independent full mathematical review, a repository census or a claim that every historic artifact exists.

**Recovery conclusion:** Rosalind supports a more capable design agenda than “tighten verification.” It suggests an experimental science layer, intensional mathematical objects, extensible structural interfaces, representation learning, exact problem-decomposition interfaces and multiple realizations. These deserve concrete positive prototypes. Their strongest versions emerge by correcting their interfaces and mathematical statements—not by either accepting every historical claim or dismissing the whole mechanism.


---

# 20. GB recovery increment — recover the research programme, not merely its cautions

## 20.1 What this earlier conversation contributes

GB is the conversation before original Bertram in the user's stated sequence. It is not one uniform snapshot. Its first part contains a language specification and large source concatenations; later parts alternate between detailed compiler repairs and broad research proposals; the final pages include a clearly simulated service/deployment narrative. Printed dates, phase numbers and successive confident responses do not establish that every proposal became code.

The most important productive themes are: a session environment shared across generated and ordinary programs; recognizing mathematical opportunities in naive code; compact state summaries; accumulating certified bounds; cost-aware acquisition of useful claims; transformation-generated module dependencies; and a staged route from exploratory governors to specialized implementations. Several already occur in the later conversations. Here they gain earlier motivation, implementation clues, or a sharper mathematical reconstruction.

The entries below use **source account**, **grounded development**, and **next experiment** as separate fields. A proposed experiment is not a compiler task authorization. The derivations and six executed miniature probes in this increment are independent present work, not recovered Loom execution. General aspirations to solve every problem, measure all knowledge with one entropy, or make every compilation choice matroidal are not copied as achieved results. They also do not erase the useful restricted mechanisms.

## 20.2 Increment index

| Record | Recovered subject |
|---|---|
| RC-192 | The original Session Graph was a multi-program workspace, not just a Boolean proof cache |
| RC-193 | Reusable checking results need richer answers than verified/failed law sets |
| RC-194 | Promotion can move knowledge between scopes without rewriting its mathematical content |
| RC-195 | The proof-opportunity frontier can tell users which missing claims unlock useful work |
| RC-196 | An operation-to-laws index should expose exact applicable relationships, not just declarations containing a name |
| RC-197 | Recognize the computation the user wrote, not only an advertised mathematical class name |
| RC-198 | Multiple overlapping interpretations can form a portfolio instead of competing for one classifier label |
| RC-199 | A transformation that introduces code also introduces semantic and build dependencies |
| RC-200 | Generated code should be eligible for further analysis, with dependency-sensitive reuse |
| RC-201 | Walkers and semantic queries need not share a traversal algorithm or one physical graph |
| RC-202 | Separate ingestion, indexing and demand-driven proof loading in a large mathematical corpus |
| RC-203 | Lean structure projections and controlled reduction are concrete exporter recovery leads |
| RC-204 | Encyclopedic representation and executable translation can advance independently |
| RC-205 | Parameterized mathematical presentations are not accidental unresolved runtime values |
| RC-206 | Explicit recursion schemes and discovered recursion patterns can coexist |
| RC-207 | Fusion should be a reusable theorem application, not a privileged builtin trick |
| RC-208 | Compact transition summaries identify when binary decomposition can actually accelerate a recurrence |
| RC-209 | Local-frame motion forms a concrete compositional summary algebra |
| RC-210 | An accelerator must preserve the requested observations, not secretly change a sequence into an endpoint |
| RC-211 | A transformation catalog can store semantics and implementations as separately checkable assets |
| RC-212 | Expose library semantics without insisting that every useful implementation be rewritten first |
| RC-213 | Practical complexity should compare real workloads and hardware, while leaving admission separate |
| RC-214 | Solution quality is part of the requested result contract, not an optimization-level side effect |
| RC-215 | Anytime results can combine useful incumbents with progressively stronger certificates |
| RC-216 | Enrich knowledge about a fixed problem before treating adaptation as mutation of the problem itself |
| RC-217 | Runtime witnesses can open specialized paths without changing the public Sort system |
| RC-218 | Explore, justify and residualize can produce different useful forms of the same solver |
| RC-219 | One-sided relaxation transports can be useful without a categorical equivalence |
| RC-220 | Combine bound producers by their mathematical relation, not by adding every useful number |
| RC-221 | Conditional dominance certificates can prune search while preserving global alternatives |
| RC-222 | The displayed constant wind term cancels exactly on every closed tour |
| RC-223 | A finite potential certificate can make asymmetric-to-symmetric reduction discoverable |
| RC-224 | Outward and return subproblems need endpoint-conditioned boundary summaries |
| RC-225 | Geometric hints can guide search without becoming an unannounced new objective |
| RC-226 | Independent local choice really can have a partition-matroid model |
| RC-227 | Prerequisite-closed task sets give a useful algebra distinct from independent transformation sets |
| RC-228 | Explore structural parameters for extraction instead of forcing all extraction to be matroidal |
| RC-229 | Information gain needs a declared question space, but can still be a useful control objective |
| RC-230 | Choose measurements and proof attempts by useful information per resource, including shared prerequisites |
| RC-231 | Compilation life tracks can generate reusable hypotheses about transformation interactions |
| RC-232 | A library of construction rules can search beyond the declarations already stored in MG |
| RC-233 | Ordinary compilation and explicit exploration are independent products even if they share machinery |
| RC-234 | Make the compilation plan inspectable without treating its cost annotations as proof |
| RC-235 | Separate static graph properties, runtime traces and general semantic correspondences |
| RC-236 | SCCs can organize compilation units without making two-pass declaration a research failure |
| RC-237 | The Gosper scaling observation is usable as a geometric test parameter, not a universal compiler constant |
| RC-238 | Cross-scale game knowledge needs boundary conditions rather than only a larger instance size |
| RC-239 | A collaborative mathematical service should separate discovery credit, validity, novelty and execution |

### RC-192 — The original Session Graph was a multi-program workspace, not just a Boolean proof cache

**Source and evidence:** GB pp.243–245; USER_PROPOSAL followed by DESIGN_DISCUSSION.

**Source account.** Greg introduces an intermediate structure graph because a session can involve programs, subprograms and metaprogramming, while additions need not immediately enter MasterGraph. The subsequent replies reduce that scope to an operation-to-law cache during one optimization call. The broader original purpose is independently worth retaining.

**Grounded development — present assessment.** A pinned SSG environment and a session-owned working overlay can serve different responsibilities without two copies of the whole corpus. Several PSGs can draw from one environment while introducing local definitions of their own. Generated programs can use explicitly published session discoveries. A draft hypothesis can remain discoverable without becoming a proof. These are proposed refinements of the current MG/SSG/PSG direction, not meanings to assign retroactively to the old HashMap.

**Next experiment.** Construct two toy programs sharing one exact model but defining different local operations; reuse the shared claim only where its binding applies. Generate a helper, give it an explicit local dependency, then show that the other program cannot acquire that dependency by spelling or accidental cache membership.

**Relationship to the existing ledger:** RC-128, RC-140, RC-144, RC-186. New historical origin and a stronger positive scope.

### RC-193 — Reusable checking results need richer answers than verified/failed law sets

**Source and evidence:** GB pp.244–246; PASTED_DESIGN and CACHE_API_SKETCH.

**Source account.** The proposed SessionGraph caches positive and negative operation-law answers to avoid repeated verification. Cross-function reuse is the useful aim; the source sketches an Option<bool> interface and a failed_laws collection.

**Grounded development — present assessment.** Cache an answer to an exact checking request: subject, claim, context, model, method, policy and relevant inputs. A refutation, an unsupported method and an exhausted attempt are different useful results. A failed attempt can inform scheduling without claiming the law false. Stable mathematical content can survive changing execution receipts; changing the body of a selected implementation is not automatically irrelevant to applicability.

**Next experiment.** Ask the same claim with two evidence methods. Let one stop and the other succeed. Verify that memoized interruption avoids repeating the identical attempt but does not prevent the second method from establishing the claim.

**Relationship to the existing ledger:** RC-013, RC-033, RC-140, RC-178. Refines the historical reusable-knowledge interface.

### RC-194 — Promotion can move knowledge between scopes without rewriting its mathematical content

**Source and evidence:** GB pp.243–245, 290–293; USER_PROPOSAL and PROPOSED_DISCOVERY_LOOP.

**Source account.** The session idea explicitly postpones updating the global graph until an addition has been sufficiently examined. Later discovery narratives describe adding newly checked laws and transformations back to MG for reuse.

**Grounded development — present assessment.** Treat scope publication as a separate act from discovery, checking and declaration identity. A session-local theorem can be useful before publication to a shared package. Promotion should preserve its exact statement and dependencies or supply an explicit translation. Admission into one session does not make the result universal or clear its assumptions. An owner-approved promotion policy can make this workflow practical without letting research writes mutate the compiler's pinned library.

**Next experiment.** Promote an established conditional theorem from a session package to a new MG package version. Check that the old environment remains reproducible, that the assumptions remain present, and that importing the new package is an explicit session revision.

**Relationship to the existing ledger:** RC-014, RC-178, RC-186. An extensible publication mechanism, not a new mandatory gate.

### RC-195 — The proof-opportunity frontier can tell users which missing claims unlock useful work

**Source and evidence:** GB pp.244–245; EXPLICIT_REPORT_DESIGN: proving associativity could enable several transformations.

**Source account.** The historical optimization report does more than explain a rejection: it proposes useful laws to prove next and associates missing obligations with blocked optimizations. This is an early concrete version of a knowledge-guided programming assistant.

**Grounded development — present assessment.** Represent transformation opportunities with prerequisite sets and alternative justification routes. Several opportunities can share one exact missing claim. Show the benefit estimated for each opportunity and distinguish mathematical applicability, implementation realization, source-use conditions and target/resource restrictions. This can work as a read-only query long before automated proof search becomes ambitious.

**Next experiment.** Use a finite toy with two opportunities sharing M.associative and a third also needing M.commutative. Show that proving the shared claim resolves two missing-law entries, while proving associativity of another model resolves none. This checks dependency bookkeeping, not the completeness of a real optimization contract.

**Relationship to the existing ledger:** RC-089, RC-126, RC-156, RC-178. High-value positive product direction; see §21.4 and Probe 6.

### RC-196 — An operation-to-laws index should expose exact applicable relationships, not just declarations containing a name

**Source and evidence:** GB pp.221–225, 234, 244; INDEX_DESIGN and REPORTED_EXPORTER_RESULTS.

**Source account.** The operation_to_laws reverse index links concrete operations to relevant inherited laws. Its purpose is to ask which mathematical facts may support an optimization without repeatedly scanning the entire corpus.

**Grounded development — present assessment.** Keep a searchable index from operation identity to candidate instantiated claims, preserving the model and parameter context. One underlying implementation may participate in distinct models or structures. Discovery indexes may be incomplete; a candidate fetched from an index still needs exact applicability. A query returning every known match must state its inventory scope rather than equate a cache hit with complete mathematical knowledge.

**Next experiment.** Index two monoid interpretations on one carrier and an operation reused under different assumptions. Query by operation, then by exact model and application. Verify that the narrower query neither borrows a law from the wrong interpretation nor misses an inherited law already present in the selected inventory.

**Relationship to the existing ledger:** RC-024, RC-084, RC-140. Concrete indexing opportunity, not a proposal to restore string equality.

### RC-197 — Recognize the computation the user wrote, not only an advertised mathematical class name

**Source and evidence:** GB pp.254–256; USER_CORRECTION plus PATTERNCLASSIFIER_DESIGN.

**Source account.** Greg explicitly rejects a design that requires users to present their work as TSPFinsler before the compiler can help. The intended system should inspect the naive computation and its graph relationships to propose a more useful interpretation.

**Grounded development — present assessment.** Preserve structural recognition as an optional analysis that produces mappings and obligations. Recognizing a sum, recurrence, traversal or optimization objective can be valuable even when no full theory classification is available. Ask whether an interpretation explains the computation and supplies an improvement; do not require users to guess the expert label first. A confidently recognized name must still not replace the missing correspondence.

**Next experiment.** Present equivalent recurrences with renamed locals, different helper boundaries and explicit versus hidden state tuples. Measure which recognizers recover the same candidate interpretation and provide a checkable mapping, rather than merely returning the same category string.

**Relationship to the existing ledger:** RC-126, RC-166, RC-170. A central usability objective for later SRE, not automatic preview support.

### RC-198 — Multiple overlapping interpretations can form a portfolio instead of competing for one classifier label

**Source and evidence:** GB pp.239–242, 254–256, 281–286; MULTIPLE_PATTERN and REFORMULATION_DISCUSSION.

**Source account.** The dialogue repeatedly moves from finding one equivalent structure to composing several mathematical interpretations of different parts of a problem. The user specifically asks about combinations of structures and the resulting search-space growth.

**Grounded development — present assessment.** Let one program fragment participate in several candidate interpretations with exact boundaries: an affine state update, an ordered fold, a finite-state process, or a graph query, for example. Their coverage can overlap. Select or combine them using explicit correspondence and interference conditions. An SRE need not force one taxonomy label onto the whole program before useful work begins.

**Next experiment.** Build a recurrence with an affine numeric component and an unrelated logging component. Show the affine candidate over its proper observation slice and a whole-program candidate retaining the log. Compare opportunities rather than deleting one interpretation as an inconsistent label.

**Relationship to the existing ledger:** RC-008, RC-144, RC-177. Strengthens representation plurality without assuming all views are equivalent.

### RC-199 — A transformation that introduces code also introduces semantic and build dependencies

**Source and evidence:** GB pp.273, 275–276; GENERATED_SOLVER and DEPENDENCY_RECORD_SKETCH.

**Source account.** The transformer can replace a computation with calls to Pure Loom helper functions. The source identifies a missing handoff: emitting the call is insufficient unless the compiler knows which implementation source to include and how to resolve its dependencies.

**Grounded development — present assessment.** Associate a generated call with an exact semantic target and a separately owned implementation reference. Discover its dependency closure before the relevant publication boundary. Preserve which code was selected, not just a file path and pretty name. The useful architecture is explicit generated-code integration; it does not require loading arbitrary new global packages during a sealed compilation.

**Next experiment.** Generate a helper that calls a second helper in another module; test shared dependencies, a dependency cycle, missing content, and two same-spelled functions. Verify that a successful generated call cannot point at whichever module happens to be found later.

**Relationship to the existing ledger:** RC-027, RC-116, RC-189. Relevant to future helper materialization and module contracts.

### RC-200 — Generated code should be eligible for further analysis, with dependency-sensitive reuse

**Source and evidence:** GB pp.244–246, 273–276; CASCADING_OPTIMIZATION_PROPOSAL.

**Source account.** After a transformation creates helper code, the classifier is supposed to inspect that code too. A proof about a reused operation can then support a later transformation, making mathematical knowledge compositional across generated stages.

**Grounded development — present assessment.** Reuse the established operation claim when its dependencies are unchanged, while rebuilding occurrence-specific, candidate, effect and usage facts for the new program. The historical assertion that operation facts never need invalidation is too strong; the productive direction is a dependency-aware fixed point over validated increments, with an explicit work budget and no endless recreation of equivalent helpers.

**Next experiment.** Transform a loop into a helper, then apply one valid helper simplification. Mutate a dependency in a second run and ensure only genuinely reusable claims survive. Add a cycle-producing pair of transformations to test bounded termination without falsely announcing semantic saturation.

**Relationship to the existing ledger:** RC-034, RC-080, RC-179. The positive aim is multi-stage reuse, not compulsory global rechecking.

### RC-201 — Walkers and semantic queries need not share a traversal algorithm or one physical graph

**Source and evidence:** GB pp.4–6; PASTED_ARCHITECTURE: Walker, SemanticNavigator and CompilationContext.

**Source account.** The old architecture already distinguishes predictable pass traversal from context-sensitive semantic questions. The Walker visits nodes in the chosen order; the Navigator answers questions about meaning, laws and interpretation.

**Grounded development — present assessment.** Retain the separation as an interface design option. Several compiler phases can use common query semantics while storing their own representations and maintaining their own publication capabilities. A shared answer vocabulary is more important than one universal evaluator that handles every logical, compile-time and runtime request. Query contexts must identify which graph projection and semantics are being used.

**Next experiment.** Answer the same bound-declaration query through a local PSG and a session-backed view using shared fixtures; separately test ordered compiler traversal. Neither test should need a global theorem corpus or a single mutable everything-graph.

**Relationship to the existing ledger:** RC-144, RC-166, RC-189. Useful precursor to the current multi-scope architecture.

### RC-202 — Separate ingestion, indexing and demand-driven proof loading in a large mathematical corpus

**Source and evidence:** GB pp.4, 6 and pp.221–234; THREE_TIER_BUILD and HOT/COLD_CACHE_DESIGN.

**Source account.** The source distinguishes rarely performed Lean extraction, build-time cache construction, and user-time loading, with separate hot semantic indexes and cold proof payloads. The reported timings and sizes are historical claims, not measurements reproduced here.

**Grounded development — present assessment.** The mechanism can support broad mathematics without making every compile traverse every proof. Exact typed references, dependency resolution and admitted checking determine whether a cold payload is needed. Loading fewer bytes is compatible with broad representational scope. A definition with few visible links is not automatically noise; incomplete extraction or intentionally isolated declarations are other possibilities.

**Next experiment.** Construct a small corpus with a frequent signature index, uncommon proof dependencies, and an isolated but referenced export. Compare cold/warm logical queries and verify that missing proof data produces an explicit capability limit rather than silent deletion of the declaration.

**Relationship to the existing ledger:** RC-083, RC-129–130, RC-140. Historical implementation architecture strengthened with precise scope.

### RC-203 — Lean structure projections and controlled reduction are concrete exporter recovery leads

**Source and evidence:** GB p.234; REPORTED_IMPLEMENTATION_CHANGE at tools/lean_exporter/Exporter.lean.

**Source account.** The report says constructor-argument zipping was replaced with Expr.proj applied to the instance and whnf to expose field implementations. This matters because useful operation/proof mappings need not be syntactically literal constructor arguments.

**Grounded development — present assessment.** Recover the exact exporter if available. Preserve a projected expression when it does not reduce to a global constant, and bind the reduction environment and allowed unfolding. Avoid treating a larger mapping count as complete or sound translation. This is nonetheless a substantial implementation clue, more useful than a generic reminder that Lean import is unfinished.

**Next experiment.** Use a small pinned Lean input set: a literal instance, an inherited field, a wrapper definition, a parameterized implementation, and a field remaining a nonconstant expression. Compare extracted meanings and dependencies, not just names or counts. No exporter was executed in this increment.

**Relationship to the existing ledger:** RC-084, RC-112, RC-130. High-value exact-source search target for the later import lane.

### RC-204 — Encyclopedic representation and executable translation can advance independently

**Source and evidence:** GB pp.290–293, 269–272; USER_AMBITION and CONFLICTING_PRIORITY_PROPOSALS.

**Source account.** Greg asks for access to all known mathematics and a structural explorer far beyond an existing lookup table. Some replies correctly suggest domain-driven expansion; others make completing the whole encyclopedia a prerequisite to any useful compiler or laboratory.

**Grounded development — present assessment.** Preserve the ambition by separating faithful imported content, search indexes, checked logic translations, admitted evidence methods and executable realizations. A partial-Horn frontend need not express every imported theorem natively. A small executable profile need not restrict what MG can retain. Conversely, broad stored content cannot automatically authorize a computation.

**Next experiment.** Import a declaration that can be faithfully stored and searched but is outside the selected executable translation. Verify useful reference and discovery behavior while the executable use remains unavailable. Compare with a tiny fully translated declaration.

**Relationship to the existing ledger:** RC-129–130, RC-140, RC-166. Near-term schema consideration, not a demand to finish Mathlib before preview.

### RC-205 — Parameterized mathematical presentations are not accidental unresolved runtime values

**Source and evidence:** GB pp.1–6, 147–149, 221–225; STRUCTURE_PURITY and GENERIC_PRESENTATION_DISCUSSION.

**Source account.** The dialogue insists that mathematical graphs should remain independent of layouts, yet repeatedly uses generic theories, operation mappings, sorts and functors. It contains several incompatible slogans about permitting parameters in a pure graph.

**Grounded development — present assessment.** Distinguish a declared mathematical parameter or context variable from an accidentally unresolved binding and from a runtime representation hole. The strong design is exact ownership and substitution, not deleting all parameterized mathematics. Retain the current selected signature restrictions where they govern; fuller imported profiles can represent contextual declarations without selecting dependent public sorts.

**Next experiment.** Compare a parameterized monoid presentation, one exact interpretation, and a malformed dangling reference. They should be three different records/results. A later imported context must not be silently interpreted using the first-order profile's equality or binder rules.

**Relationship to the existing ledger:** RC-125, RC-129–130, RC-189. A representational distinction to preserve during MG redesign.

### RC-206 — Explicit recursion schemes and discovered recursion patterns can coexist

**Source and evidence:** GB pp.150–152, 271; PROPOSED_LANGUAGE_FEATURE and REJECTION_DISCUSSION.

**Source account.** The file contains a substantial proposal for cata, ana, hylo and para plus a later reply saying users should never write hylo because optimization should discover it. That reply conflates an abstraction useful for expressing algorithms with an optimization useful for transforming them.

**Grounded development — present assessment.** Keep two independent entry routes to the same mathematical machinery: user-authored generic elimination/construction interfaces and compiler-recognized recursive patterns. Explicit schemes can improve compositional reasoning and reduce recognition uncertainty. Discovery helps existing straightforward code. Neither requires a special keyword; a library contract may suffice once the owning generic and recursion capabilities exist.

**Next experiment.** Express a finite traversal explicitly and with ordinary recursion. Compare the resulting semantic contract and one admitted fusion opportunity. Include a recursion whose additional observation prevents the same fusion. Do not interpret internal Rust utilities as proof of source-language availability.

**Relationship to the existing ledger:** RC-126, RC-133, RC-187–188. Positive language-design option, not new W2 scope.

### RC-207 — Fusion should be a reusable theorem application, not a privileged builtin trick

**Source and evidence:** GB pp.150–153, 274–276, 297; RECURSION_SCHEME and LIBRARY_FUSION_PROPOSALS.

**Source account.** The examples aim to fuse maps, filters and folds and remove unfold-then-fold intermediates. The source contains sketches of laws and proposed detectors rather than a complete operational correspondence argument.

**Grounded development — present assessment.** A useful future contract packages the mathematical fusion condition with the exact interpretations, function relations, evaluation order, failures and applicable usage/resource observations. User-defined structures should be able to earn this capability. A cata-fusion application needs its actual algebra-homomorphism relationship; the printed word fusion is not the relationship itself. Preserve one no-transformation path when the needed condition is unestablished.

**Next experiment.** Compare a finite pure total example where the homomorphism equation is directly checked with one where only the result carrier matches. Separately use a strict failure example to show why a pure mathematical equality is not the whole operational contract.

**Relationship to the existing ledger:** RC-126, RC-134, RC-177. Candidate theorem family for later generic/recursion work.

### RC-208 — Compact transition summaries identify when binary decomposition can actually accelerate a recurrence

**Source and evidence:** GB pp.108–109, 239–245 and 281–286; PASTED_RUNTIME_CODE and ALGORITHM_DESIGN.

**Source account.** Binary decomposition is repeatedly proposed for iterative computations. The valuable mechanism is more precise than associativity of function composition: represent a long sequence of state changes by a compact summary whose composition does not replay the entire sequence.

**Grounded development — present assessment.** Define a summary carrier M, a composition law and an action on states. Establish that summary composition corresponds to sequential execution under the selected observations. Repetition of one summary can then use powering; a generated recursive sequence can sometimes skip whole blocks. Arbitrary functions represented as nested closures do not gain a logarithmic execution bound merely because their composition is associative.

**Next experiment.** Compare affine maps modulo 101 by direct iteration and compact powering. Measure summary-composition count separately from bit costs and compiler work. Then reject applying the same repeated-step shortcut to an unrelated sequence of changing updates.

**Relationship to the existing ledger:** RC-126, RC-141, RC-147, RC-177. Worked positive reconstruction in §21.2; Probe 2.

### RC-209 — Local-frame motion forms a concrete compositional summary algebra

**Source and evidence:** GB pp.108–109; PASTED_CODE: DragonDelta, Transform2D.

**Source account.** The DragonDelta implementation stores local displacement and quarter-turn rotation. To compose movements, it rotates the second local displacement by the first turn before adding. A nearby world-coordinate affine representation uses a different composition convention.

**Grounded development — present assessment.** Preserve the actual action semantics, not just a matrix-looking representation. For local summaries (u,r) followed by (v,q), composition is (u+R(r)v,r+q mod 4). This supplies a small exact algebra for navigation, generated geometry and other frame-relative state machines. A universal transformation-composition function needs to say whether translations are body-relative or world-relative.

**Next experiment.** Compare summary application with explicit execution for every word of length at most six over forward/left/right. The order-sensitive controls are left-then-forward versus forward-then-left. This does not validate the historical Dragon recurrence or all of its reverse/invert helpers.

**Relationship to the existing ledger:** RC-134, RC-177, RC-208. Probe 3 and §21.2 give a bounded independent reconstruction.

### RC-210 — An accelerator must preserve the requested observations, not secretly change a sequence into an endpoint

**Source and evidence:** GB pp.108–109, 150–152, 267–269; POSITION_QUERY, DEFORESTATION and PROCEDURAL_SEQUENCE examples.

**Source account.** Several speedups concern obtaining a final state or a prefix position without producing every intermediate item. Other examples promise whole lists, paths or traces. Those are different workloads.

**Grounded development — present assessment.** A compact summary can answer an endpoint query even when materializing the complete path requires output work proportional to its length. A generated sequence may expose both a traversal interface and an independently justified indexed summary interface. Include intermediate failures, effects and explicit resource observations in the comparison when the consumer depends on them.

**Next experiment.** For the same movement sequence, request only the endpoint and then request every point. Show summary correctness for the first request and the unavoidable number of emitted items for the second. Test a sequence with a declared observable event to prevent unauthorized skipping.

**Relationship to the existing ledger:** RC-134, RC-145, RC-174, RC-208–209. Narrows the speedup claim while widening the usable interface.

### RC-211 — A transformation catalog can store semantics and implementations as separately checkable assets

**Source and evidence:** GB pp.42, 109, 239–245; PASTED_PATTERN_REGISTRY and DATA_DRIVEN_TRANSFORM_DESIGN.

**Source account.** The source sketches registries containing patterns, preconditions, complexity descriptions, transformation steps and implementation dispatch. This creates a route for extending the optimizer without adding another top-level compiler special case for every mathematical idea.

**Grounded development — present assessment.** Separate the candidate recognizer, theorem/schema, applicability checker, executable transformer and measured cost model. The exact dispatch identity must connect them; confidence and speedup estimates only prioritize candidates. A catalog can be extensible without allowing arbitrary string labels to mint code authority.

**Next experiment.** Register two recognizers for the same theorem-backed transformation and one incorrect transformer under an otherwise plausible entry. Check that candidate detection succeeds where appropriate but the incorrect postimage cannot be published merely because the catalog record is valid.

**Relationship to the existing ledger:** RC-026–028, RC-166, RC-177. Recover the extensibility mechanism rather than legacy string contracts.

### RC-212 — Expose library semantics without insisting that every useful implementation be rewritten first

**Source and evidence:** GB pp.273–277, 294–297; USER_PURE_LOOM_DIRECTION and MICROKERNEL_PROPOSALS.

**Source account.** Greg wants library algorithms visible to the same reasoning and specialization machinery as user code. Moving collection, geometric and numeric algorithms into Loom is offered as the route to recursive optimization and self-hosting.

**Grounded development — present assessment.** Preserve transparency as a positive target, but distinguish visible bodies from explicit semantic summaries and checked external realizations. Both can support useful transformations at different granularities. A native implementation is not intrinsically unoptimizable when a trusted or checked contract exposes the needed behavior. Keep the source replacement and correspondence checks before removing a working implementation.

**Next experiment.** Compare one operation with a visible Loom body and another with only an exact admitted model/realization. Demonstrate an optimization both support and a body-sensitive optimization only the first supports. Account for the actual trust difference.

**Relationship to the existing ledger:** RC-107, RC-131, RC-134, RC-187–188. Supports an open semantic interface, not an immediate Rust purge.

### RC-213 — Practical complexity should compare real workloads and hardware, while leaving admission separate

**Source and evidence:** GB pp.41–42; PASTED_SOURCE: PracticalComplexity, ComplexityModel, AccessPattern, MemoryProfile.

**Source account.** The supplied records separate asymptotic time/space from calibrated predictions and propose bandwidth/access-pattern information. The explicit intention is to stop ranking every algorithm solely by Big-O.

**Grounded development — present assessment.** Recover a cost-model interface with units, data regime, implementation and hardware identity, measured ranges and uncertainty. Unknown memory cost is not zero; empirical cost is not a resource authorization. Maintain a Pareto frontier when faster and smaller do not agree. A calibrated model can be very useful without being a theorem, and a theorem about asymptotic work can be useful without predicting a crossover point.

**Next experiment.** Compare a compact algorithm with high constant cost and a linear one over several input sizes. Check ranking reversal, out-of-calibration use and missing space information. Keep estimates explicitly distinct from limits enforced by the owning execution boundary.

**Relationship to the existing ledger:** RC-031, RC-042, RC-081, RC-141, RC-156. Concrete recovered interface, not adopted coefficients.

### RC-214 — Solution quality is part of the requested result contract, not an optimization-level side effect

**Source and evidence:** GB pp.263–267, 276, 288–290; HEURISTIC/EXACT_DISCUSSION and GENERATED_SOLVER_PROPOSALS.

**Source account.** The conversation moves among exact solvers, approximation guarantees and construction/improvement heuristics. Some proposed replacements choose a faster heuristic where the original code computes an optimum.

**Grounded development — present assessment.** Retain all three as useful capabilities, but request them explicitly: find a feasible solution; achieve a stated approximation relation; or establish optimality. A compilation effort flag can alter search effort while preserving the requested contract. It should not silently change that contract. An exact interface can still use a heuristic internally to obtain an incumbent.

**Next experiment.** Create a small instance where the heuristic solution is feasible but nonoptimal. Permit its use under the feasible-solution request, reject it as a completed exact result, and allow it as an upper bound in the exact solver's internal progress state.

**Relationship to the existing ledger:** RC-075, RC-087, RC-174, RC-178. A positive portfolio with explicit result guarantees.

### RC-215 — Anytime results can combine useful incumbents with progressively stronger certificates

**Source and evidence:** GB pp.267–270; ANYTIME_ALGORITHM_PROPOSAL.

**Source account.** The source proposes a sequence of progressively useful answers that a consumer can stop, and connects solver progress to constructive numeric refinement. The later reply unnecessarily makes a general lazy language implementation a prerequisite.

**Grounded development — present assessment.** A strict language can expose explicit stepping, callbacks or an iterator with an admitted state/ownership contract. Keep the best feasible incumbent and the strongest compatible lower bound separately. Improvement in a heuristic solution need not improve its certificate, and stronger certification can be progress without changing the solution. Publish only completed progress records; interruption preserves earlier valid records.

**Next experiment.** Produce a sequence (U,L)=(20,10),(18,10),(18,15),(16,16) for a stipulated finite minimization instance whose witness/bound checks are independently supplied. Distinguish solution progress, proof progress and completed optimality. Do not imply every anytime procedure eventually reaches the last case.

**Relationship to the existing ledger:** RC-145, RC-174, RC-178. Expanded positive interface; §21.3.

### RC-216 — Enrich knowledge about a fixed problem before treating adaptation as mutation of the problem itself

**Source and evidence:** GB pp.267–270, 288–293; USER_EXPERIMENTER_REQUEST and PROGRESSIVE_ENRICHMENT_SUMMARY.

**Source account.** The proposed governor accumulates geometric, algebraic and search facts, thereby unlocking new methods. This is more useful than treating the input graph as only a matrix; the original problem remains the subject being solved.

**Grounded development — present assessment.** Keep original instance identity, derived facts, auxiliary representations and deliberate perturbations separate. Refining knowledge can enable a stronger algorithm without changing the objective. A perturbation can be an excellent experiment but produces a new subject. A certified reduction may transform the representation while explicitly transporting the required answer.

**Next experiment.** Run a fixed small problem through property enrichment and show the feasible set/objective remain unchanged. Then add a modified edge cost as a separate instance and prevent its improved result from being reported as an improvement on the original.

**Relationship to the existing ledger:** RC-038, RC-041, RC-148, RC-159. Positive knowledge accumulation with exact subjects.

### RC-217 — Runtime witnesses can open specialized paths without changing the public Sort system

**Source and evidence:** GB pp.268–270; PROPOSED_RUNTIME_PROPERTY_ADAPTATION.

**Source account.** The source proposes checking a property of an input at runtime and carrying a witness to a specialized solver. This supports cases where the relevant structure depends on data unavailable during compilation.

**Grounded development — present assessment.** An explicitly specified witness-producing check can distinguish an admitted fast path from a general path. The witness is bound to the exact input and validity lifetime. Mutating relevant data requires a preservation argument or a new witness. This is a future execution contract, not an obligation to introduce dependent source sorts or dynamic dictionaries into the selected finite-first increment.

**Next experiment.** Use a small finite sequence and a checker for sortedness. A correct input-bound witness enables a separately justified sorted-input operation; a witness for another sequence does not. Compare an immutable retained value with a modified sequence version.

**Relationship to the existing ledger:** RC-128–130, RC-139, RC-178. A future capability to preserve in interfaces, not current admission.

### RC-218 — Explore, justify and residualize can produce different useful forms of the same solver

**Source and evidence:** GB pp.268–270; THREE_STAGE_HYBRID_FORMAL_SPECIALIZED_DESIGN.

**Source account.** The proposed pipeline starts with a flexible governor, replaces particular heuristic choices with justified deductions where possible, and then specializes the resulting solver for deployment.

**Grounded development — present assessment.** This is a useful staged methodology without claiming that every heuristic can be formalized away. Specialize only decisions whose inputs or conditions are actually fixed. Preserve residual checks for properties still dependent on runtime input. A hypothesis may remain a ranking heuristic while a separate check ensures every published answer meets the chosen contract.

**Next experiment.** Take a governor with two algorithms and one decidable property. Specialize for a class where the property is established statically, then compare with the unspecialized version. Change the input class and verify that the specialized body is not silently reused.

**Relationship to the existing ledger:** RC-141, RC-174, RC-178, RC-187. Clear route from laboratory to deployable code.

### RC-219 — One-sided relaxation transports can be useful without a categorical equivalence

**Source and evidence:** GB pp.288–290; DOWNSTREAM_BOUND and TREE_REPRESENTATION_DISCUSSION.

**Source account.** Greg asks how alternative structural representations can prove edges or choices dominated. The response focuses on spanning-tree relaxations and branch-and-bound skeletons. The general useful object is the relation between the original feasible solutions and a cheaper problem.

**Grounded development — present assessment.** For minimization, a map from every original feasible solution to a relaxed feasible solution with no greater cost can justify a lower bound. Recovering an exact original solution requires additional conditions. Store the direction, objective relation and scope instead of labeling every helpful mapping equivalent. Several different relaxations can support the same original search.

**Next experiment.** Use a finite tour instance and its spanning-tree relaxation to check the feasibility/cost relation, then exhibit that a minimum tree is not itself a tour. This demonstrates usefulness without pretending the representations solve the same output problem.

**Relationship to the existing ledger:** RC-129, RC-161, RC-173–174. A core future SRE/MAE relationship kind.

### RC-220 — Combine bound producers by their mathematical relation, not by adding every useful number

**Source and evidence:** GB pp.288–294; PROPOSED_MULTI_STRUCTURE_PRUNING and INFORMATION_GUIDANCE.

**Source account.** The vision is to obtain several independent pieces of information about the same optimization problem. Their joint use could produce better pruning than any one structural analysis.

**Grounded development — present assessment.** When L1 and L2 are lower bounds on the same minimization objective, max(L1,L2) is again a lower bound. Their sum is not generally one. Addition needs an explicit decomposition or nonoverlap theorem. Bind upper bounds to feasible witnesses, and retain the provenance of each bound so later composition knows what it may do.

**Next experiment.** The new four-vertex probe has optimum 14; 12 and 13 are valid lower bounds, but 25 is not. Use this as a control beside a genuinely additive decomposed problem. The positive goal is a certified bound portfolio.

**Relationship to the existing ledger:** RC-081, RC-174, RC-219. Probe 5; no new optimizer implementation.

### RC-221 — Conditional dominance certificates can prune search while preserving global alternatives

**Source and evidence:** GB pp.288–290; USER_DOWNSTREAM_DOMINANCE_IDEA and PRUNING_RULE_SKETCH.

**Source account.** The proposed rule estimates the best completion after a particular partial path and candidate edge, then prunes when it cannot beat the incumbent. That is a strong local certificate even when it does not establish the edge globally useless.

**Grounded development — present assessment.** A certificate must retain the branch condition P. If L(P and e)>U for a verified incumbent cost U, no global optimum can extend that constrained branch. Deleting e from every branch is a different conclusion. The choice between > and >= also depends on whether the task must retain all optima or merely find one with an already retained incumbent.

**Next experiment.** Probe 5 uses a rectangle: conditional inclusion of a diagonal and edge (0,1) has minimum cost 16, above incumbent 14, yet every global optimum needs (0,1). This proves why condition-preserving reuse is useful and why erasing the condition changes the result.

**Relationship to the existing ledger:** RC-004, RC-010, RC-173–174. Exact finite illustration in §21.3.

### RC-222 — The displayed constant wind term cancels exactly on every closed tour

**Source and evidence:** GB pp.254–266; DISPLAYED_DISTANCE_FUNCTION and LATER_ASYMMETRY_DISCUSSION.

**Source account.** The distance example is Euclidean length plus 0.3 times the x-coordinate difference. Later replies use its directional asymmetry to exclude symmetric solver routes. The source does not derive the cycle-level cancellation.

**Grounded development — present assessment.** Present reconstruction: define phi(p)=0.3*p.x. Then c(p,q)=d(p,q)+phi(q)-phi(p). On every closed tour the potential terms telescope to zero. The directed instance and its symmetric Euclidean base have identical costs for every tour, so the objective admits an exact reduction despite pointwise asymmetry. This is a correction that discovers a stronger usable mechanism, not merely an objection.

**Next experiment.** Check all six rooted oriented tours of an exact rational 3-4-5 rectangle, then add a nonpotential circulation and verify that the reduction rejects it. See §21.1 for the algebraic argument and Probe 1 for finite checks.

**Relationship to the existing ledger:** RC-147, RC-177, RC-219. NEW present-day deduction from the specific GB example, not a historical proved result.

### RC-223 — A finite potential certificate can make asymmetric-to-symmetric reduction discoverable

**Source and evidence:** GB p.254 motivates this; the certificate algorithm below is PRESENT_RECONSTRUCTION.

**Source account.** The useful source question is whether different structural views can unlock stronger algorithms. RC-222 supplies an exact example with a finite, checkable witness instead of requiring a recognizer to know the name of a geometric construction.

**Grounded development — present assessment.** For a complete finite directed cost table over exact rationals, let s(i,j)=(c(i,j)+c(j,i))/2 and a(i,j)=(c(i,j)-c(j,i))/2. Set phi(i)=a(r,i) for one root r. Check a(i,j)=phi(j)-phi(i) for every pair. Success gives c=s+delta(phi) and therefore closed-tour objective equivalence. Separately establish any metric, positivity or representation properties needed by the target solver.

**Next experiment.** Probe 1 reconstructs phi and checks 24 fixed-endpoint paths as well as tours. A triangle circulation of 3/10 defeats the potential condition. Missing edges require a separately defined component/path treatment, not the same unchecked formula.

**Relationship to the existing ledger:** RC-177, RC-219, RC-222. Candidate SRE certificate and reduction, not a new current profile.

### RC-224 — Outward and return subproblems need endpoint-conditioned boundary summaries

**Source and evidence:** GB pp.263–264, 268–269; USER_GEOMETRIC_PARTITION_IDEA.

**Source account.** Greg proposes using position relative to a line or hyperplane to distinguish outward and return portions of a tour, with adjustable imbalance. The source identifies two paths with specified endpoints, but then speaks too readily of independent subproblems and globally superior solutions.

**Grounded development — present assessment.** The constructive version is a family of partitions and boundary interfaces. Once endpoints and membership are fixed, summarize feasible subpaths and costs at that boundary. To claim exactness for the original problem, show that the examined boundary alternatives cover at least one optimum, or include the remaining alternatives in a certified search. A single guessed cut can remain a useful heuristic candidate.

**Next experiment.** On a small exact instance, compare a fixed cut, several boundary choices and exhaustive optimum. Measure boundary-state count and merge cost. Use the later Hermit path-cost identity as a simpler positive control for exact composition.

**Relationship to the existing ledger:** RC-160–161, RC-219. An ancestry link to boundary-conditioned decomposition, not just a geometric heuristic.

### RC-225 — Geometric hints can guide search without becoming an unannounced new objective

**Source and evidence:** GB pp.263–266; USER_SIGNED_DISTANCE and LARGE_TURN_IDEAS.

**Source account.** The user suggests adjusting partition balance and avoiding sharp turns. The replies mix those search hints with direction-dependent physical travel costs.

**Grounded development — present assessment.** Treat a turning-angle score as a candidate-ordering feature unless turning cost is explicitly part of the original objective. A physical model that really charges a turn may need state containing the preceding direction or edge. Symmetry, triangle inequality and a geometric embedding are independent properties; a metric table alone does not supply plane-crossing predicates.

**Next experiment.** Hold one distance table fixed and compare two search orderings, verifying that every completed exact result is checked against the same cost. Separately create a turn-cost problem and show why a state remembering only the current vertex is insufficient to evaluate its incremental cost.

**Relationship to the existing ledger:** RC-031, RC-041, RC-147, RC-172, RC-216. Preserves the heuristic as a testable idea rather than discarding it.

### RC-226 — Independent local choice really can have a partition-matroid model

**Source and evidence:** GB pp.5–6 and 309–310; RESTRICTED_CONFLICT_SELECTION and OVERGENERALIZED_MATROID_DISCUSSION.

**Source account.** The concrete tactical example chooses at most one transformation per disjoint program point. Unlike the later claim that every valid strategy family is matroidal, this has a straightforward restricted set-system interpretation.

**Grounded development — present assessment.** For disjoint blocks of alternatives, selecting at most one member from each block gives a partition matroid. Under additive weights and genuinely independent feasibility, select the best admissible positive-weight alternative per block, allowing no choice. Cross-block semantic interference or shared capacity constraints change the selection problem. Preserve the restricted exact opportunity rather than either universalizing or banning matroid algorithms.

**Next experiment.** Probe 4 enumerates a two-block family and verifies optimum weight 13. The follow-up experiment should introduce one cross-block conflict and require the selector to report that the simpler contract no longer describes the problem.

**Relationship to the existing ledger:** RC-005, RC-075–078, RC-142. Strengthened origin and concrete example; not a newly discovered general theorem.

### RC-227 — Prerequisite-closed task sets give a useful algebra distinct from independent transformation sets

**Source and evidence:** GB pp.306–310; COMPILATION_ORDER and GREEDOID/ANTIMATROID_DISCUSSION.

**Source account.** The historical discussion sees a real structure in valid ordered prefixes of compilation, but conflates that with matroid rank, pass counts, SCCs and arbitrary scheduling optimality.

**Grounded development — present assessment.** For a finite acyclic prerequisite relation, downward-closed completed-task sets are closed under union, and a nonempty set can remove a maximal completed task while remaining closed. This is a precise accessible union-closed family. It is not generally hereditary under arbitrary subsets. The structure supports reasoning about readiness and valid growth without claiming optimal wall-clock scheduling.

**Next experiment.** Probe 4 constructs six valid sets for a four-task prerequisite order, checks accessibility and union closure, and exhibits failure of ordinary heredity. Next compare a dynamic task-creation model, where the fixed ground-set assumption no longer suffices.

**Relationship to the existing ledger:** RC-143, RC-141. Reconstructs the valid part of the historical algebra; no replacement of the current phase graph.

### RC-228 — Explore structural parameters for extraction instead of forcing all extraction to be matroidal

**Source and evidence:** GB pp.2, 6, 271; BOUNDED_TREEWIDTH_HINT and EGRAPH_RESEARCH_QUESTION.

**Source account.** The early specification already mentions sparse e-graphs and bounded treewidth before the later dialogue turns matroids into a universal answer. That narrower lead should not be lost with the universal claim.

**Grounded development — present assessment.** Compare tree extraction, shared-DAG extraction, bounded-width dependency structures and resource-constrained extraction as different tasks. Keep exact algorithms for useful restricted classes alongside general heuristics and proof-checked candidates. External reference GB-EXT-02 supplies a concrete treewidth-based research comparison; this does not prove that the historical implementation met its assumptions.

**Next experiment.** Extract small e-graphs both by exhaustive search and by a parameterized candidate solver; vary sharing and structural width independently of node count. Compare solution quality, certificate validity, peak memory and setup overhead.

**Relationship to the existing ledger:** RC-075–078, RC-142. Positive restricted-class research agenda with an external comparison.

### RC-229 — Information gain needs a declared question space, but can still be a useful control objective

**Source and evidence:** GB pp.267–269, 293–294; USER_INFORMATION_THEORY_IDEA.

**Source account.** Greg proposes information-theoretic measures to make exploration tractable and ordered. The replies conflate uncertainty over solutions, algorithms, hypotheses and e-graph representations, assigning unsupported entropy numbers.

**Grounded development — present assessment.** Choose the question being optimized. A finite hypothesis version space can support exact counts or a declared distribution; a solver can use feasible-set reductions; a proof planner can count newly resolved prerequisite choices. These quantities need not agree. New equivalent syntax can increase e-graph size while adding no uncertainty or mathematical knowledge. Use a metric where its sample space and acquisition cost are explicit.

**Next experiment.** Construct two queries: one sharply reduces irrelevant hypotheses; another resolves one obligation enabling a valuable transformation. Compare entropy reduction with task utility and demonstrate that the policy must name which objective it prefers.

**Relationship to the existing ledger:** RC-029–033, RC-149, RC-156. Preserves information-guided exploration, not a universal Shannon-entropy engine.

### RC-230 — Choose measurements and proof attempts by useful information per resource, including shared prerequisites

**Source and evidence:** GB pp.269 and 293–294; GOVERNOR_COST_BENEFIT and INFORMATION_GAIN_PER_COST.

**Source account.** The governor is supposed to decide which analysis or conjecture to attempt next, rather than compute every property of every representation. The source also describes knowledge as an upfront investment reused over many computations.

**Grounded development — present assessment.** Treat acquisition as a decision problem with uncertain cost and benefit. Include reusable claims, setup cost, discarded hypotheses and cross-opportunity sharing. Cheap accurate analysis can remain valuable instead of being retired solely because it repeats. Greedy selection is a candidate policy, not automatically an optimality theorem. The accounting limit remains enforced regardless of the ranking model.

**Next experiment.** Run fixed-order, cheap-first and utility-per-cost policies on the same toy opportunity graph with pinned outcomes and budgets. Measure completed useful opportunities, not just number of attempted proofs. Reserve a later held-out evaluation when predictions are learned.

**Relationship to the existing ledger:** RC-038, RC-156–157, RC-195, RC-213. Early experiment can be independent of a production solver.

### RC-231 — Compilation life tracks can generate reusable hypotheses about transformation interactions

**Source and evidence:** GB pp.2, 5–6 and 307–308; FCA_LIFE_TRACK and ANTI_UNIFICATION_PROPOSALS.

**Source account.** The source proposes recording transformations with structural features, mining combinations that enable later transformations, and generalizing concrete facts into candidate formulas. This is more than ranking individual rewrites.

**Grounded development — present assessment.** Preserve ordered context, failed attempts and intermediate semantic changes in the trace. A frequent implication in a recorded corpus is an empirical observation; a deductive rule needs an independent argument. Anti-unification can propose a common syntactic schema without proving its universal closure. Useful outputs include suggested preconditions, interacting pass groups and candidate lemmas.

**Next experiment.** Use traces containing A then B, B then A, and unsuccessful attempts. Show which corpus generalization survives a held-out ordering case. A second test should distinguish exact implication within the finite context from a frequency-threshold association.

**Relationship to the existing ledger:** RC-015–016, RC-020–028, RC-170–171. Adds a positive hypothesis-production route and its data contract.

### RC-232 — A library of construction rules can search beyond the declarations already stored in MG

**Source and evidence:** GB pp.290–293, 307–308; USER_EXHAUSTIVE_REPRESENTATION_REQUEST.

**Source account.** The user asks for systematic exploration of new representations and combinations, not just selecting from a finite list of known algorithm names. That requires a language of constructions in addition to a corpus of completed declarations.

**Grounded development — present assessment.** Declare a bounded search profile: generators, admissible compositions, contexts, cost measure and equivalence rules. Enumerate candidates fairly within that profile where practical; retain unexplored regions when interrupted. A huge MG does not by itself enumerate every useful mathematical construction. Conversely, a small generator set can express indefinitely many combinations and support genuinely new candidates.

**Next experiment.** Search a tiny construction grammar with one deliberately useful composition absent from the initial catalog. Verify it is found under a stated bound, and distinguish grammar exhaustion from a resource stop. Keep equality checking separate from approximate ranking.

**Relationship to the existing ledger:** RC-166, RC-170–171, RC-178. A richer formal search space without promising universal exhaustive completion.

### RC-233 — Ordinary compilation and explicit exploration are independent products even if they share machinery

**Source and evidence:** GB pp.1–6, 150–152, 239–242, 271–272; CONFLICTING_TOOL_BOUNDARY_DECISIONS.

**Source account.** The conversation alternates between a separate source optimizer and a mandatory MAE inside loomc, sometimes cancelling one solely because the other exists. The underlying workloads have different latency, resource and interaction needs.

**Grounded development — present assessment.** Keep a bounded ordinary path and an explicitly requested exploration path. They may use the same semantic catalog, candidate validators and code generators. A command that explains missed opportunities can be valuable without changing code. A research tool may emit a proposal for a later compilation without becoming a prerequisite for that compilation.

**Next experiment.** Use the same small program in compile, explain and explore modes. Confirm that disabling exploration leaves a working ordinary path, that explanation is read-only, and that a selected proposal still traverses the required compiler checks.

**Relationship to the existing ledger:** RC-073, RC-079, RC-148, RC-150. Preserve workload choice; do not restore a historical cancellation as law.

### RC-234 — Make the compilation plan inspectable without treating its cost annotations as proof

**Source and evidence:** GB pp.306–310; ANNOTATED_PLAN, COFREE and COST_TRADEOFF_PROPOSALS.

**Source account.** The proposed plan associates subproblems with a chosen strategy, a justification, costs and child plans. This is a concrete debugging and experimentation interface even when the claimed cofree or profunctor structure is not specified.

**Grounded development — present assessment.** A plan can record exact inputs, chosen implementation, discharged prerequisites, unresolved work and predicted cost. Its validity, execution and measured performance are separate facts. Different admissible plans can be compared on a Pareto frontier. The compiler need not introduce a cofree datatype merely to preserve that useful structure.

**Next experiment.** Produce two valid plans for the same small dependency problem and one with a missing prerequisite. Check the validity boundary independently of cost ranking. Replay the chosen plan and compare predicted versus actual work under a declared measurement model.

**Relationship to the existing ledger:** RC-141, RC-178–179, RC-213. Enriches a prior recovery lead with GB's concrete plan fields.

### RC-235 — Separate static graph properties, runtime traces and general semantic correspondences

**Source and evidence:** GB pp.3–6; RTL_DEFINITIONS and RULE_LEVEL/INSTANCE_LEVEL_VERIFICATION.

**Source account.** The historical RTL treats some temporal operators as traversal of static dependency paths, while using related notation for runtime resource protocols and transformation equivalence. It also distinguishes a general proved rewrite rule from checking a particular application.

**Grounded development — present assessment.** Preserve the two-level verification idea and make each logic's subject explicit. A static reachability query can validate a compiler graph property; a runtime trace property needs an execution model; a program correspondence may need a simulation or another proof relation. Sharing syntax does not make those queries interchangeable. An admitted rewrite schema can reduce per-use obligations without eliminating them.

**Next experiment.** Use a small CFG with an unreachable branch and a source effect trace. Compare the static reachable-node statement, feasible execution statement and one rewrite application. Identify which checker is responsible for each rather than passing one Boolean verdict across all three.

**Relationship to the existing ledger:** RC-014, RC-020–021, RC-177. A useful logic-boundary design, not a new universal RTL foundation.

### RC-236 — SCCs can organize compilation units without making two-pass declaration a research failure

**Source and evidence:** GB pp.304–310; SOURCE_BOUND_JIT_FINDING and LATER_META_COMPILATION_PROPOSALS.

**Source account.** The user-supplied report identifies single-pass declaration/body generation failing on forward references and proposes declaring signatures before bodies. Later discussion adds SCC analysis, selective batching and strategy choice.

**Grounded development — present assessment.** Keep two-pass declaration as a legitimate correctness mechanism. SCCs can additionally define recursive groups, invalidation units or parallel work when the exact dependency graph supports those uses. A singleton with a self-edge is recursive. Declaration dependencies, call dependencies and module dependencies are not automatically the same graph. There is no need to replace the working mechanism merely because a more elaborate strategy exists.

**Next experiment.** Compare acyclic forward references, self recursion, mutual recursion and unrelated groups. Preserve declaration availability and ABI obligations in every route. Benchmark any batching optimization separately, including analysis overhead and code-cache benefits.

**Relationship to the existing ledger:** RC-135, RC-141, RC-187–188. Historical source recovery and later performance option, not immediate pipeline redesign.

### RC-237 — The Gosper scaling observation is usable as a geometric test parameter, not a universal compiler constant

**Source and evidence:** GB p.315; USER_PASTED_DERIVATION; final assistant response failed.

**Source account.** The final message relates a rep-7 self-similar planar construction to a linear scale of sqrt(7), then assigns that quantity an informal name and extends it to unrelated engine growth and density claims.

**Grounded development — present assessment.** The conditional geometric reasoning is straightforward: seven equal-area similar pieces give area factor seven and therefore linear factor sqrt(7). Treat it as a parameter of that particular construction. The printed informal name, phase-growth rate and density conclusion do not follow. A multiscale geometric generator or locality experiment could nevertheless use the actual construction productively.

**Next experiment.** Specify the substitution geometry first; check piece counts, area and scale at several finite levels. Separately measure locality or traversal properties instead of deriving them solely from the scale factor. No geometric generator was implemented here.

**Relationship to the existing ledger:** RC-159, RC-162, RC-225. A small recoverable geometric idea retained on its own merits.

### RC-238 — Cross-scale game knowledge needs boundary conditions rather than only a larger instance size

**Source and evidence:** GB pp.268–269; HISTORICAL_SUMMARY_OF_EARLIER_GO_IDEAS.

**Source account.** The source proposes discovering useful small-board patterns, applying them on larger boards, and deliberately varying shape or scale. The positive mechanism is knowledge transfer conditioned on the local configuration and its environment.

**Grounded development — present assessment.** State which rules, boundary interactions, move history and external connections determine applicability. A pattern proven in an isolated small board need not retain its result when embedded in a larger position. Retain partial observations as hypotheses and test whether a compact interface to the surrounding position suffices. This is a research example, not a return to an active game project.

**Next experiment.** Use a tiny explicitly specified finite game, not a claim to solve 7x7 Go. Compare an isolated subposition with two embeddings having different boundary connections. Search for a sufficient boundary summary that predicts when transfer is valid.

**Relationship to the existing ledger:** RC-158, RC-161–162, RC-165. Positive local-to-global research direction with a concrete discriminator.

### RC-239 — A collaborative mathematical service should separate discovery credit, validity, novelty and execution

**Source and evidence:** GB pp.311–315; LATER_SIMULATED_SERVICE and INCENTIVE_NARRATIVE.

**Source account.** The appended material imagines a hosted compiler/proof service, contributor rewards and a growing mathematical library. Its deployment, adoption and social metrics are explicitly simulated or roleplayed; this increment does not convert them into historical operational results.

**Grounded development — present assessment.** The recoverable product question is how people can submit useful mathematical artifacts and receive attributable credit. Validity, novelty relative to a selected corpus, usefulness to consumers, and economic rewards need separate decisions. Equivalent or trivially restated facts create a real novelty-accounting problem. A content-addressed contribution record with explicit review can be useful without a token economy or anonymous promotion mechanism.

**Next experiment.** Prototype offline contributions: a new checked fact, an alternate proof, a renamed duplicate and an incorrect claim. Record their distinct scientific contribution and exact dependencies. Leave payment, consensus and deployment outside that experiment.

**Relationship to the existing ledger:** RC-119–121, RC-178, RC-186. Research-service option only; no financial or deployment claim.

# 21. Five productive reconstructions from GB

These sections develop mechanisms rather than merely inventorying claims. **Historical starting point** identifies the source. **Reconstruction** is the present mathematical or architectural proposal. **Limits** state the conditions that determine where the mechanism works. The aim is not to preserve every old label; it is to preserve and strengthen what the label was reaching for.

## 21.1 An asymmetric-looking distance function can preserve a symmetric tour objective exactly

### Historical starting point

GB p.254 displays a distance function with two terms: Euclidean length and `0.3 * dx`, where `dx` is the destination's x-coordinate minus the source's. On pp.263–266 the discussion treats the resulting asymmetry as a reason symmetric solver routes are unavailable. The conversation does not perform the following cancellation argument.

The exact formula is more informative than either the historical label “Finsler” or the blanket assertion that an asymmetric problem must use a different solver family. This is a particularly good example of why a recovery review should actively search for useful hidden structure rather than stop after detecting an overstatement.

### Reconstruction: preserve the whole objective, not each edge weight

Let `s(p,q)` be the symmetric base distance and let

\[
\phi(p)=\frac{3}{10}p_x,\qquad
c(p,q)=s(p,q)+\phi(q)-\phi(p).
\]

The directed edge cost `c` need not be symmetric. For a closed tour

\[
T=(v_0,v_1,\ldots,v_{n-1},v_n=v_0),
\]

its cost is

\[
\begin{aligned}
C(T)
&=\sum_{i=0}^{n-1}c(v_i,v_{i+1})\\
&=\sum_{i=0}^{n-1}s(v_i,v_{i+1})
 +\sum_{i=0}^{n-1}\bigl(\phi(v_{i+1})-\phi(v_i)\bigr)\\
&=S(T)+\phi(v_n)-\phi(v_0)\\
&=S(T).
\end{aligned}
\]

This is an identity for **every closed tour**, so it preserves the complete ordering of feasible tours, the optimal value and the set of optimal tours. It does not merely say that the forward and reverse orientation of one selected tour happen to have equal cost.

Consequently, an exact solver for the appropriate symmetric base problem can solve this mathematical directed-cost problem through an explicit reduction. The solver does not have to treat `c` itself as a symmetric table. An approximation guarantee on the unchanged positive closed-tour objective can also transport when its other hypotheses hold.

For the displayed Euclidean base and coefficient `3/10`, distinct points have strictly positive directed costs: the directional term has magnitude at most `3/10` of their Euclidean separation. Triangle inequality also follows from that of `s`, because the potential differences cancel along a two-edge comparison. These elementary consequences concern the mathematical function, not the historical executable's numerical behavior.

### A small exact example

Use rectangle vertices `(0,0)`, `(3,0)`, `(3,4)`, `(0,4)`. All pairwise Euclidean distances are integers. Its two directions on a horizontal edge have different costs after reweighting, yet every rooted tour retains its original total.

The six rooted oriented tours in Probe 1 have costs:

```text
14, 16, 18, 16, 18, 14
```

under both tables. These finite observations illustrate the telescoping identity; they are not its proof.

For a path with fixed endpoints `a,b`, the same reasoning gives

\[
C(P)=S(P)+\phi(b)-\phi(a).
\]

Therefore path ranking is preserved **within those fixed endpoints**. Allowing the endpoints themselves to vary changes the offset and requires a different comparison. Probe 1 checks all 24 vertex permutations as open paths and their corresponding endpoint corrections.

### A discoverable finite certificate

For a complete directed table over exact rationals, define

\[
s_{ij}=\frac{c_{ij}+c_{ji}}{2},\qquad
a_{ij}=\frac{c_{ij}-c_{ji}}{2}.
\]

Choose a root `r`, set `phi(i)=a(r,i)`, and check

\[
a_{ij}=\phi(j)-\phi(i)
\]

for every pair. A successful check constructs an exact potential certificate. The table `s` is symmetric by construction, while any further target requirements—positivity, metricity, admissible numeric representation, exact source objective—remain separately checked.

The certificate fails for genuine circulation. Probe 1 adds `1/10` to the three forward edges of a directed triangle and subtracts it from their reverses. The triangle's antisymmetric sum becomes `3/10`; no scalar potential can explain it. Some closed-tour totals then change.

### The design implication

A future SRE should ask not only:

> Which predicates does the original representation satisfy?

but also:

> Is there a checked transformation to another representation that preserves the requested answer and enables a better method?

That is substantially more powerful than strict taxonomy matching. Store the reduction, its witness and its objective correspondence as explicit relationships. Do not force every such relationship into an isomorphism of complete mathematical structures.

### Limits that matter

This reconstruction applies to the exact cost formula. Floating-point evaluation, separately rounded matrix entries, state-dependent drift, nonconservative fields, changed feasible edges, unrestricted endpoints or added turn penalties can invalidate the operational reduction or require extra conditions. A concrete backend must preserve its contracted answers and failure behavior; the mathematical identity alone does not validate a numeric conversion or library ABI. No symmetric solver or historical Loom code was executed here.

This is also distinct from Rosalind's bounded projective addition (RC-146). Projective addition changes a representation of additive costs through a transported operation. Potential reweighting changes individual edge costs while preserving closed sums. They are different useful structures.

## 21.2 Compact summaries: a concrete route from ordinary loops to algebraic acceleration

### Historical starting point

The GB source includes binary decomposition routines, frame-relative Dragon summaries and plans to recognize state-accumulation loops. Some surrounding prose treats associativity as sufficient for logarithmic execution. The code nevertheless contains the key constructive direction: a short value representing the effect of a long computation.

### Reconstruction: summarize transformations and prove their action

Let `S` be a state space and `M` a summary space. Write `A(m,s)` for applying summary `m` to state `s`. Define a product `m ⋆ n` meaning **do `m`, then do `n`**, and require

\[
A(e,s)=s,\qquad
A(m\star n,s)=A(n,A(m,s)).
\]

If summaries form a monoid under this operation, the summary of a repeated step can be computed by powering. Induction on the number of repetitions proves that applying the powered summary agrees with repeated application of the original summary.

What makes this useful is not the mere existence of an endofunction monoid. An arbitrary summary represented as a nested chain of closures can still require all the original work when finally applied. The representation must be closed under a sufficiently cheap composition, and its interpretation must avoid replaying the entire hidden chain.

### Affine recurrence example

For an affine update `x ↦ ax+b`, use the pair `(a,b)` as its summary. Over a selected exact scalar algebra, sequential composition is

\[
(a,b)\star(c,d)=(ca,cb+d),
\]

because

\[
c(ax+b)+d=(ca)x+(cb+d).
\]

The identity is `(1,0)`. Powering this pair summarizes repeated application without materializing an `n`-deep function-composition tree.

The independent probe chooses arithmetic modulo 101 so summary values remain bounded. It checks 2,340 combinations against direct iteration. For one exponent of 1,000,000, its particular powering implementation performs 26 summary compositions. That is an operation-count observation, not a compiler benchmark, a bound on arbitrary-precision bit work, or permission to apply modular semantics to checked I64.

A varying sequence of steps is a different problem. An arbitrary list of `n` independent affine updates still has input work to read and combine them. Parallel prefix computation can reduce depth; a compact generated sequence can sometimes avoid reading an explicitly expanded list. Those are different mechanisms and should have different complexity claims.

**External comparison, GB-EXT-01.** Blelloch's treatment of first-order recurrences constructs associative pair summaries and reduces recurrences to scan/reduce, while retaining the costs of the component operations. This supplies a concrete comparison for Loom's summary contracts. It does not imply that every recursive function has a compact summary or that all outputs can be produced in logarithmic sequential work.

### Frame-relative movement example

Let a summary `(u,r)` mean displacement `u` in the incoming local frame followed by a quarter-turn change `r`. Let `R(r)` rotate a vector by `r` quarter turns. Then

\[
(u,r)\star(v,q)=(u+R(r)v,\;r+q\pmod 4).
\]

For a state `(p,d)`, its action is

\[
A((u,r),(p,d))=(p+R(d)u,\;d+r\pmod 4).
\]

Substitution gives the action-composition law directly, using `R(d+r)=R(d)R(r)`.

For example:

```text
Turn left, then move forward:
    displacement (0,1), final turn 1

Move forward, then turn left:
    displacement (1,0), final turn 1
```

The operations have the same aggregate turn, but not the same action. Probe 3 checks every word of length zero through six over forward/left/right: 1,093 words. It compares the summary with explicit state updates from a nontrivial starting position and orientation.

The historical `DragonDelta` and `Transform2D` records must not be interchanged merely because both contain displacement and rotation. A world-coordinate affine map uses its own composition convention. The complete Dragon recurrence, its prefix indexing, reversal and inversion still need independent reconstruction before the old claimed speedup is reused.

### What a future optimizer would need

A useful summary-backed opportunity can identify:

```text
original computation and requested observations
summary representation and its exact scalar/domain semantics
summary composition and action correspondence
construction of the summary for this input or generated block
resource, failure, effect and usage obligations
which output is requested: endpoint, aggregate, prefix, or full sequence
```

These are responsibilities, not a demand for a new mandatory artifact for every loop. Their positive purpose is to let user-defined algebras expose accelerators without baking every recurrence into the compiler.

An endpoint query may skip internal geometry while a full path-rendering request cannot avoid emitting its points. A mathematical endpoint proof does not eliminate specified intermediate effects. A checked-I64 recurrence may fail before its mathematical final result; that behavior needs its own correspondence.

## 21.3 An exact solver can be built from useful incomplete answers and scoped certificates

### Historical starting point

GB discusses construction heuristics, tour improvement, downstream bounds, enriched problem representations and anytime answers. Its best underlying idea is not that a local improvement heuristic becomes exact after enough enthusiasm. It is that partial solutions and partial knowledge can cooperate in a solver with an explicit final guarantee.

### Reconstruction: three kinds of progress

For minimization, distinguish:

1. A feasible solution `s` and its exact objective value `U`.
2. A justified lower bound `L` on the optimum of the identified problem or branch.
3. A search-completion statement covering the remaining alternatives.

A smaller verified `U` improves the incumbent. A larger valid global `L` strengthens the certificate. If `L=U`, the retained feasible solution is optimal. A branch-and-bound procedure can also establish completion by soundly accounting for every remaining branch. Neither equality nor completion follows merely because the last several local improvements failed.

Keep the incumbent even if an experimental working candidate deteriorates. Monotonicity of **published best-so-far quality** does not require every internal exploratory step to improve.

A strict language can expose this as an explicitly stepped state machine:

```text
step(state, budget)
    → completed progress record + next state
    | completed optimality result
    | specified failure/interruption outcome
```

This sketch does not choose a source API or reinterpret runtime statuses. It shows that a general lazy evaluation regime is not a logical prerequisite for a useful anytime library.

### Why bounds need contexts

Suppose `P` is the set of choices defining a branch and `e` is an additional edge decision. If an exact or sound lower bound establishes

\[
L(P\land e)>U,
\]

then no completion of that constrained branch can be globally optimal in the presence of a feasible incumbent of cost `U`. It does **not** follow that `e` can be deleted globally.

Probe 5 provides an exact finite illustration. The 3-4-5 rectangle has optimum 14. Requiring diagonal `(0,2)` and edge `(0,1)` gives best constrained cost 16, so that branch is dominated. Nevertheless, every global optimum uses edge `(0,1)`. The reusable fact is conditional on the diagonal branch.

This directly supports a positive repair/pruning architecture: carry the condition with the certificate so it can safely prune the appropriate family of states. Do not throw away the useful certificate merely because a condition-free version would be false.

When the goal is to retain all optimal solutions, pruning equality cases needs particular care. When the goal is to produce one optimum and an equal-cost incumbent is already retained, a different equality policy may be legitimate. The output contract decides this, not a generic `dominated` label.

### How several structural analyses combine

For global lower bounds on the same objective,

\[
L_1\le OPT,\quad L_2\le OPT
\quad\Longrightarrow\quad
\max(L_1,L_2)\le OPT.
\]

Adding them requires more structure. In the same finite probe, 12 and 13 are both valid lower bounds but their sum 25 exceeds the optimum 14. An additive combination needs an explicit objective decomposition, allocation of costs, or another valid theorem.

An alternative representation can therefore contribute a valid bound without returning a full tour or being equivalent to the original problem. This is an important relationship for MG and research interfaces: **checked relaxation**, **exact reduction**, **heuristic proposal**, and **solution realization** are different useful products.

## 21.4 The proof-opportunity frontier: explain not just why something failed, but what would help

### Historical starting point

GB p.244 proposes an optimization report that tells a user which law to establish to enable several improvements. This is a concrete product idea, not just another proof database.

### Reconstruction: a query over opportunities, obligations and evidence

For each candidate improvement, retain its exact subject and the prerequisites not yet discharged. Separate jointly required premises from alternative ways to establish a premise. Several opportunities can depend on the same mathematical claim while requiring different operation-use, transformation or target facts.

An illustrative report might say:

```text
Candidate A: regroup this ordered aggregation
    Missing: associativity of this selected model operation
    Already established: the other conditions of A's comparison contract

Candidate B: summarize this repeated transition
    Missing: the same exact associativity claim
    Already established: this summary action, representation and use contract

Candidate C: reorder these contributions arbitrarily
    Missing: associativity and commutativity for the selected operation
    Already established: C's other specified conditions
```

The abbreviated lists are **not complete generic optimization rules**. They assume the remaining obligations for the particular examples have been separately supplied. Probe 6 tests only exact-key dependency bookkeeping. A claim about a different model does not resolve the listed claim, even when both are called associative.

The query can return:

```text
This one additional claim would resolve two current missing-law entries.
This alternative requires no new proof but has a different measured cost.
This candidate also lacks a realization, so proving its law alone is insufficient.
This checker cannot address the needed proposition under the selected profile.
```

No automatic proof search is necessary for a first useful version. A human can provide a proof, choose an explicit implementation, or decline the optimization.

### From explanation to research without confusing the outputs

A later planner can rank proof attempts or structural measurements by estimated benefit and resource cost. That ranking is not a truth judgment. Shared prerequisites can make one expensive proof worthwhile across several programs; a cheap query may be more useful than a theoretically stronger analysis with excessive setup cost.

Search can then propose a new helper lemma or a restricted theorem explaining where a transformation applies. The candidate remains a candidate until its admitted checking path succeeds.

**External comparison, GB-EXT-03.** Work integrating deductive synthesis and verification in Leon combines specification-guided reasoning with candidate generation and verification for recursive functional programs. It is relevant as a systems comparison, not as a selected Loom solver, evidence method or proof of general synthesis completeness.

### Why this should influence near-term design

Current graph and contract design should make missing obligations inspectable and bind them to exact subjects. Otherwise a later explanation tool will have to reconstruct meaning from diagnostic strings and scattered Boolean flags. That does not require building the planner now. It requires retaining the information the planner would need.

The first user-facing result could be a modest text explanation. It would express a real part of Loom's value proposition: mathematical knowledge can identify concrete improvements and precisely explain what remains to establish them.

## 21.5 Use the right restricted structure instead of choosing between universal matroids and no algebra

### Historical starting point

GB contains both a sensible restricted partition-choice example and much broader claims that compilation itself is a matroid. The later ledger already distinguishes these (RC-142/143). This earlier source supplies a useful reason to revisit pessimistic readings: some of the intended constructions have simple positive models.

### Disjoint alternatives

Let `E` be partitioned into disjoint blocks `E_i`, with at most one candidate selectable from each block. If feasibility has no further interactions, a feasible set `X` satisfies

\[
|X\cap E_i|\le1\quad\text{for every }i.
\]

Hereditary closure is immediate. For two feasible sets with `|A|<|B|`, some block used by `B` is unused by `A`, allowing one of its elements to augment `A`. These are the required independence properties for this restricted partition-matroid family.

For an additive objective with optional choices, take the best positive-weight member of each block. A proof obligation, shared memory limit, overlapping rewrite or changed later cost can introduce interactions outside this model. The appropriate response is to use a different selection contract, not pretend the restricted positive result never existed.

### Prerequisite-closed progress

Let a finite acyclic prerequisite relation define a partial order. A completed-task set is valid when it contains all predecessors of its members. Unions preserve that property. Any nonempty completed set has a maximal member whose removal preserves it. Thus the family is accessible and union-closed, while it need not be hereditary under arbitrary subsets.

This is useful for readiness and incremental progress. It does not prove an optimal parallel schedule or identify the number of compiler passes with a matroid rank. The exact family determines which theorem is relevant.

### Beyond these two structures

GB also mentions bounded-treewidth extraction. **External comparison GB-EXT-02** describes reductions connecting e-graph extraction with monotone-circuit optimization and gives an exact extraction approach parameterized by treewidth. This is a serious restricted-case research direction independent of whether an extraction family is matroidal.

The design goal should be a library of **different checked applicability contracts** for different methods. A recognizer can propose a restricted partition model, a dependency model, a bounded-width decomposition, or none of them. Compiler correctness need not depend on every candidate selection being globally optimal.

# 22. What GB should change about the current design conversation

## 22.1 Preserve more positive capabilities in MG/SSG/PSG

The recovered material strengthens the case for three logical scopes sharing precise semantic records rather than three copies of an all-purpose mutable graph.

**MG:** retain reusable mathematical presentations, explicit translations/reductions, claim schemas, accepted evidence and algorithm/summary contracts as separately identified content. Broad representational capability must not require every declaration to be executable or finitely enumerable. Target-specific empirical costs remain associated metadata under their own identities, not part of a theorem's truth.

**SSG:** pin the imported mathematical environment and consumer policies; separately identify a session working overlay where multiple programs and generated subprograms can contribute proposals and checked local results. Do not equate SSG solely with an operation-to-law cache. Extending an overlay must not silently change the meaning of already selected program dependencies.

**PSG:** retain what a specific program selects, instantiates, introduces and relies upon. Distinguish a fixed mathematical dependency from an explicit parameter. Generated helpers have real dependencies too. A PSG need not contain all the mathematics that was searched and rejected while choosing those commitments.

**Queries:** support candidate discovery, exact applicability, missing-obligation explanations and checked reduction paths as different requests. An incomplete search index can still be useful; a unique implicit choice needs the complete scope required by its policy. An operation's display name is neither its model identity nor its proof obligation.

These are proposed architectural requirements to compare with the speculative graph draft. They do not amend adopted Foundation-1-R1 or install new node/edge families.

## 22.2 Add a positive route for reductions, summaries and user-defined algebra

The long-term system should not require the original representation to have the target algorithm's property when an exact answer-preserving reduction can establish the needed relationship. The potential-cost example makes this distinction concrete.

Likewise, user-defined compact transition summaries should have a route to enable powering or other composition-based acceleration. It is insufficient to reserve these transformations for a catalog of builtin recognizer names. It is equally insufficient to accept associativity without a useful summary representation and its action correspondence.

Both mechanisms fit the same overall method:

```text
Discover a candidate structural relationship.
State the exact source and target mathematical objects.
Establish the required correspondence and operational conditions.
Use an existing algorithm through that relationship.
Measure whether the transformation actually helps.
```

Not every step belongs inside ordinary compilation, and none requires completing the general research engine before the first runnable preview.

## 22.3 Treat implementation transparency and interfaces as complementary

The Pure Loom library goal is valuable because visible semantics enables specialization and body-sensitive analysis. However, a checked or explicitly trusted realization contract can support reasoning about an opaque implementation at an appropriate abstraction level. Keep both options.

Do not delete a working native library merely because it is possible in principle to rewrite it in Loom. Select one source-visible vertical, establish correspondence including failures and ownership, compare costs, then migrate its users. This preserves the ambition while avoiding another all-or-nothing restoration.

Similarly, explicit recursion schemes and automatic recognition should be allowed to coexist in the longer-term design. Whether the current profile implements either is a separate decision. Users expressing useful mathematical structure directly is not an admission that the compiler failed.

## 22.4 Keep research progress separate from mathematical authority, but not excluded from the system

The Observatory, empirical cost models, candidate portfolios, anti-unification and proof-opportunity planning all produce useful information before universal proofs exist. Give those products explicit representations and consumers instead of either calling them theorems or discarding them.

A tool may legitimately rank candidates using measured performance while separately checking every accepted result. A proof planner may recommend a lemma whose truth remains open. A solver can publish a feasible incumbent and a gap while exact optimality remains unestablished. These are useful completed answers to narrower questions.

The important interface is not a single ladder from untrusted to verified. It is a set of distinct claims with exact subjects and admitted uses.

## 22.5 Timing: capture contract seams now; demonstrate one positive vertical when authorized

| Design area | Clarify now | Later implementation trigger |
|---|---|---|
| MG/SSG/PSG | environment versus working overlay; local/generated dependencies; reductions versus equivalences | before freezing the affected identity/reference and storage contracts |
| Local algebra / generics | visible declared requirements; exact model/operation relations; explainable missing obligations | at the selected owning interpretation, realization and erasure boundaries |
| Optimization | source-to-target observations; compact summaries and selected result contracts | when an actual transformation family is admitted |
| Libraries / FFI | transparent body versus summary/realization; migration correspondence | one separately authorized source-visible library vertical |
| Research | Observatory requests; partial progress products; cost-aware acquisition | isolated reference experiments before production integration |
| Import | faithful foreign declaration representation; projection and reduction provenance | pinned small importer experiment, then broader corpus support |

No new gate prerequisites, dates or automatic phase advances follow from this table. In particular, the selected F01–F05 scope, normal production sealing and active predecessor repair lanes are not broadened by historical recovery.

# 23. Re-examining Bertram3 and Bertram4 with the productive question first

The original PDFs remain accessible. This increment checked access to them and used their existing ledger as a cross-reference; it is **not** a claim to have completed a new page-by-page Bertram3/Bertram4 review. GB supplies the following revised questions for that pass.

## 23.1 Bertram3: ask what a useful repair mechanism can establish

**Conflict structure.** RC-001–008 should be read with a two-part question: which universal coding/matroid claims fail, and which actual conflict graph, minimal obstruction or local exchange structure remains available? A weighted repair heuristic can be useful without being a universal decoding theorem. An exact restricted family can support stronger algorithms when established.

**Quotient-guided repair.** RC-009/010 should not stop at “same signature does not imply transferable repair.” Search for signatures that preserve the predicates and transitions the repair actually uses. A candidate class can be refined by distinguishing counterexamples, analogous to the Schism mechanism. The positive target is a checked abstraction with reusable repairs, possibly on a restricted input domain.

**Learning traces.** RC-020–028 can support a typed research history that helps discover useful preconditions and pass interactions. Fixing selection bias does not make learning pointless; it makes the learned regularities interpretable. Counterexamples can be preserved as reusable scientific assets rather than only as rejection reasons.

**Diversity and curriculum.** Revisit the specific feature geometry and intervention mechanism. A metric can be exact without measuring the intended property, yet a well-chosen approximate feature can still make a useful predictor or ranking signal. Evaluate the downstream decision benefit and cost. Do not require an exact spectral theorem before trying a bounded heuristic policy.

## 23.2 Bertram4: look for constructions that make the ambitious editor and relation library work

**Proof-aware navigation and editing.** RC-089–096 should ask for a useful positive local-update theorem: which invariant depends only on the focused fields, which frame is unaffected, and how is evidence transported to the new subject? Lawful optics do not prove arbitrary external invariants, but they can form part of a proof-producing editing interface with explicit frame and dependency rules.

**Relational collections.** RC-097–107 should separate several implementation opportunities: generic relation semantics, a functional map specialization, an injective/bijective specialization, reverse-index availability, and lawful composition. Different certified properties can select different physical indexes. The presence of sentinel and resizing errors in a pasted prototype does not settle the merit of the relational API.

**Mixed optimization.** RC-075–079 should not leave “never combine” as a conservative default. Ask which joint constraints and actual cost interactions exist, and select a bounded exact algorithm or heuristic under those constraints. Translation checking and private candidate publication protect semantics independently of whether the search was globally optimal.

**Common IR and foreign mathematics.** RC-112–118 can support useful selected import/export subsets, explicit semantic views and reproducible translators even if a universal transpiler never appears. Recover the smallest working semantic correspondence and extend it by profile. Avoid both calling the old skeleton complete and rejecting the common-IR aim because the skeleton was incomplete.

## 23.3 How reassessment should change the ledger

Do not silently rewrite the original historical assessment. Add a source-bound amendment containing:

```text
original record and exact historical passage
useful mechanism previously underemphasized
specific restriction, definition or correspondence that makes it work
smallest informative positive and negative experiments
relationship to current contracts and implementation timing
```

A genuine new proof or experiment can upgrade the assessment of its exact claim. It does not retroactively verify the old code. A good restricted result deserves its own place even when the original unrestricted sentence remains false.

The next source sequence after this GB increment is original Bertram and Regina, with their relationship to the later conversations traced explicitly. Their complete contents were not mined in this increment. No Bertram2 source is assumed to exist from the naming gap.

# 24. Source inventory, coverage and recovery targets

## 24.1 What was read and what remains

The 315 GB pages were indexed from their native PDF text for conversation turns and source-file markers. Close reading focused on the initial specification, the design discussions at pp.147–153, 211–214, 221–225, 234, 239–276, 281–286, 288–297, 304–310 and 313–315, and the selected code at pp.41–42 and 108–109. Page images for pp.243–244 and p.254 were also inspected to check the session-graph and distance-function passages against the PDF presentation.

This is a **design-focused recovery pass**, not a full source-code audit of all 315 pages. The large code concatenations were surveyed and used for specific leads; no claim is made that every body, test or implementation dependency was reconstructed. Other source-heavy ranges can still contain recoverable details. The complete original Bertram (358 pages) and Regina (32 pages) are queued, not mined here.

All page references count from the PDF's first page. Internal source dates and later appended simulation timestamps are preserved as document content; they are not used to infer a single continuous repository history.

## 24.2 Exact copies used for this increment

The hashes below identify the files present in this working environment for this increment. They do not silently replace any different archival identity recorded inside earlier sections. Prior claims and their original bindings remain historical text.

| Source | Pages | Bytes | SHA-256 | Use |
|---|---:|---:|---|---|
| `LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.3.md` | — | 283,344 | `94e939b98c751dfcfd7c1bd04d651c65fa1d54894fdaa2c41885ce7a5a288030` | Exact predecessor body preserved |
| `GB convo(1).pdf` | 315 | 7,479,258 | `bd6a2aa167deb93262d48021504f74d27ab89a778c40022998770c3b822c1470` | New design-focused mining subject |
| `Bertram3.pdf` | 17 | 837,709 | `74b8630ab1ee4ca648851cb216e02a9a74963aa8e6d9e607643654e8eb7d1636` | Original access reconfirmed; fresh full reassessment not claimed |
| `Bertram4.pdf` | 6 | 768,647 | `24abf3d841c36ed6b126906ddc78489fa1bb7f057f00b9682c222c9d57a40194` | Original access reconfirmed; fresh full reassessment not claimed |
| `Bertram(1).pdf` | 358 | 8,227,419 | `9ed2e5251084486eb3cec817f1245559601661dfa5682e3abdc9b4d7dd0ac630` | Queued original Bertram; not mined this increment |
| `Regina.pdf` | 32 | 1,260,228 | `c5b7bfdd7119f0b1af279d003387c1baa87db82ba2f9bb195d4c76b4909a8414` | Queued predecessor of Rosalind; not mined this increment |


## 24.3 Concrete source-recovery leads

| Historical name/path | Source locator | What to seek; present evidence limit |
|---|---|---|
| `src/master_graph/complexity.rs` | GB pp.41–42 | Pasted cost-model records, units and calibration logic; recover separately from claims of accurate hardware prediction |
| `src/master_graph/enrichment.rs` | GB p.42 | Pasted automatic/manual classification interface; heuristic role assignment is not certification |
| `src/master_graph/transforms.rs` | GB p.42 | Reported catalog-to-data refactor; identify actual catalog consumers |
| `tools/lean_exporter/Exporter.lean` | GB p.234 | Reported projection/WHNF extraction improvement; seek source and exact Lean input versions |
| `loom_runtime/src/dragon_curve.rs` | GB p.108 | Pasted local-frame summaries and recurrence code; action composition and complete curve algorithm need separate checks |
| `loom_runtime/src/transform2d.rs` | GB pp.108–109 | Pasted affine representation; preserve the declared frame and composition convention |
| `loom_binary_decompose` / runtime algorithm module | GB pp.107–109 | Distinguish compact-summary powering from a helper that still executes all original steps |
| `src/pathfinder/equivalent_structure_finder.rs` | GB p.109 | Pasted registry/selection wrapper; find the real correspondence check and failure path |
| `src/pathfinder/pattern_registry.rs` | GB p.109 and surrounding concatenation | Candidate requirements, transformations and result records; confidence is ranking information |
| `src/pathfinder/transformer.rs` | GB pp.151–152 and later generator discussion | Reported helper generation such as `generate_binary_decomp_functions_14b`; preserve bindings and generated dependencies |
| `src/recursion_schemes/` | GB pp.150–152 | Reported `fix`, `cata`, `ana`, `hylo`, `para` and pattern-detection modules; inspect exact bodies before treating them as language support |
| `mae/src/session_graph.rs` | GB p.244 | Proposed cache and session APIs; do not invent a file body from the plan |
| `mae/src/esf.rs` | GB p.244 | Proposed session-aware applicability query; seek actual implementation and result semantics |
| `stdlib/implementations/tsp_solver.loom` | GB pp.273–276 | Proposed source-visible solver, not automatically an executed replacement |
| `stdlib/implementations/collections.loom` | GB pp.274–276 | Proposed Pure Loom collection bodies and migration controls |
| `tools/pathfinder_v1/` | GB pp.151–152 and 271 | Reported internal versus standalone ownership changes; trace actual reachable entry points rather than adopting the last cancellation slogan |
| `canisters/atlas` | GB pp.311–315 | Reported build work followed by explicit simulations; separate any actual build sources from fictitious deployment/results |

These are historical search targets, not current repository paths verified in this task. Where GB reports implementation but supplies no complete body, that remains a recovery lead rather than exact-source evidence.

# 25. External comparisons and new experiment scope

## 25.1 Primary references inspected for this increment

**GB-EXT-01 — Guy E. Blelloch, “Prefix Sums and Their Applications,” §1.4.** Author-hosted chapter, 26 PDF pages. The recurrence/pair-summary derivation on PDF pp.14–15 (printed pp.48–49) was inspected as text and images. Relevant as a comparison for associative summary interfaces and work/depth accounting; it does not validate historical Loom code.

```text
https://www.cs.cmu.edu/~guyb/papers/Ble93.pdf
```

**GB-EXT-02 — Glenn Sun, Yihong Zhang and Haobin Ni, “E-Graphs as Circuits, and Optimal Extraction via Treewidth” (2024), arXiv:2408.17042.** Primary research comparison for parameterized extraction rather than a blanket matroid model. No claim is made here that it is the latest extractor, the best implementation for Loom, or already compatible with Loom's effect/usage semantics.

```text
https://arxiv.org/abs/2408.17042
```

**GB-EXT-03 — Etienne Kneuss, Viktor Kuncak, Ivan Kuraj and Philippe Suter, “On Integrating Deductive Synthesis and Verification Systems” (2013), arXiv:1304.5661.** Primary systems comparison for specification-guided synthesis with verification. It is not selected as Loom's foundation or current evidence policy.

```text
https://arxiv.org/abs/1304.5661
```

The potential-reweighting identity, finite certificate construction, local-frame action calculation and small bound examples are derived explicitly in §21. They are present reasoning, not claims of historical authorship or novelty. The new experiments do not replace the derivations with finite testing.

## 25.2 What the six probes establish

| Probe | Executed check | What is not established |
|---|---|---|
| Potential reduction | Six exact closed tours; 24 open-path endpoint corrections; a rejecting circulation control | Historical numeric implementation, solver integration, or arbitrary Finsler reduction |
| Affine repeat | 2,340 direct/powered comparisons modulo 101; 26 summary compositions for one million repetitions | General logarithmic bit complexity or arbitrary loop acceleration |
| Local-frame summaries | 1,093 exact movement words against explicit execution | The historical Dragon cache, recursion, all inverses, or native performance |
| Restricted selection | Exact two-block optimum; finite prerequisite family with accessibility/union closure | General compiler matroidality or optimal parallel scheduling |
| Scoped pruning | A branch-local rejection whose edge remains globally necessary; invalid additive-bound control | A cheap scalable tour lower-bound algorithm |
| Opportunity frontier | Shared exact-claim dependency bookkeeping; wrong-model negative | Mathematical law satisfaction or a complete executable optimization contract |

The opportunity frontier is intentionally not a proof engine. Its shortened prerequisite sets represent a stipulated finite planning exercise; omitted real-world obligations must not be inferred absent. The pruning example uses exhaustive tour enumeration as a bounded oracle, not a proposed large-instance implementation.

No compiler, Cargo, native backend, Lean exporter or old solver was executed. No source file, adopted specification, roadmap, routing rule, gate completion or prior archive was changed by this recovery increment.

# 26. Complete independent probe source, results and preservation

The following source is the complete standalone script for the six new probes. Save only the Python block as `gb_recovery_probes.py`, then run `python -B gb_recovery_probes.py`. It uses the Python standard library and exact integers/Fractions. It does not load project code or contact the network.

**Executed runtime:** Python `3.13.5` on this Linux environment. **Script SHA-256:** `55ab76421b5cb648e977f68e6f2d73785eccc7c8d54e219c5cd93d22b72524bf`. The reproduction below is the final source; its fresh rerun returned the same JSON results.

```python
"""Small, independent GB-inspired mathematical probes; no historical Loom code.
Python standard library only. Exact integers/Fractions; no benchmark claims.
Run: python -B gb_recovery_probes.py
"""
from __future__ import annotations
from fractions import Fraction as Q
from itertools import permutations, product, combinations
import json


def cycle_edges(tour: tuple[int, ...]) -> list[tuple[int, int]]:
    return list(zip(tour, tour[1:] + tour[:1]))


def undirected_edges(tour: tuple[int, ...]) -> set[tuple[int, int]]:
    return {tuple(sorted(edge)) for edge in cycle_edges(tour)}


def rectangle():
    # All distances of this 3-4-5 rectangle are rational and exactly represented.
    points = ((0, 0), (3, 0), (3, 4), (0, 4))
    square_to_root = {0: 0, 9: 3, 16: 4, 25: 5}
    s = tuple(tuple(Q(square_to_root[(x-u)**2+(y-v)**2])
                    for u, v in points) for x, y in points)
    tours = tuple((0,) + tail for tail in permutations((1, 2, 3)))
    return points, s, tours


def potential_reduction():
    points, s, tours = rectangle()
    phi = tuple(Q(3, 10) * x for x, _ in points)
    c = tuple(tuple(s[i][j] + phi[j] - phi[i] for j in range(4)) for i in range(4))
    assert any(c[i][j] != c[j][i] for i in range(4) for j in range(4))
    def total(w, t):
        return sum((w[i][j] for i, j in cycle_edges(t)), Q(0))
    pairs = [(total(s, t), total(c, t)) for t in tours]
    assert all(a == b for a, b in pairs)
    # Recover potentials directly from the skew part of the directed matrix.
    skew = tuple(tuple((c[i][j] - c[j][i])/2 for j in range(4)) for i in range(4))
    recovered = skew[0]
    assert all(skew[i][j] == recovered[j]-recovered[i] for i in range(4) for j in range(4))
    path_checks = 0
    for path in permutations(range(4)):
        original = sum((s[i][j] for i,j in zip(path,path[1:])), Q(0))
        directed = sum((c[i][j] for i,j in zip(path,path[1:])), Q(0))
        assert directed-original == phi[path[-1]]-phi[path[0]]
        path_checks += 1
    # Keep symmetric part fixed but add circulation to a directed triangle.
    bad = [list(row) for row in c]
    for i,j in ((0,1),(1,2),(2,0)):
        bad[i][j] += Q(1,10)
        bad[j][i] -= Q(1,10)
    bad_skew = [[(bad[i][j]-bad[j][i])/2 for j in range(4)] for i in range(4)]
    circulation = bad_skew[0][1]+bad_skew[1][2]+bad_skew[2][0]
    assert circulation == Q(3,10)
    assert any(total(bad,t) != total(s,t) for t in tours)
    return {"closed_tours_checked":len(tours), "closed_costs":[str(a) for a,_ in pairs],
            "fixed_endpoint_path_checks":path_checks,
            "nonpotential_triangle_circulation":str(circulation)}


def affine_repeat():
    modulus = 101
    def compose(first, second):
        a,b = first; c,d = second
        return (c*a % modulus, (c*b+d) % modulus)  # do first, then second
    def apply(f,x):
        return (f[0]*x+f[1]) % modulus
    def power(f,n):
        acc=(1,0); count=0
        while n:
            if n&1:
                acc=compose(acc,f); count+=1
            n >>= 1
            if n:
                f=compose(f,f); count+=1
        return acc,count
    count=0
    for a,b,x,n in product((0,1,2,7),(0,1,9),(0,1,20),range(65)):
        direct=x
        for _ in range(n):
            direct=apply((a,b),direct)
        summary,ops=power((a,b),n)
        assert apply(summary,x)==direct
        assert ops <= 2*n.bit_length()
        count+=1
    n=1_000_000
    result,ops=power((7,9),n)
    # Small example showing that one repeated step cannot replace changing steps.
    f=(1,1); g=(2,0)
    assert apply(compose(f,g),0)==2
    assert apply(compose(f,f),0)==2
    assert apply(compose(f,g),1)==4
    assert apply(compose(f,f),1)==3
    assert apply(compose(g,f),0)==1
    assert compose(f,g)!=compose(g,f)
    return {"direct_comparisons":count,"large_exponent":n,
            "large_summary_compositions":ops,"large_result_at_0":apply(result,0),
            "claim":"summary operation count, not bit-complexity or historical runtime"}


def local_frame_summary():
    def rot(v,r):
        x,y=v
        return ((x,y),(-y,x),(-x,-y),(y,-x))[r%4]
    def compose(first,second):
        u,r=first;v,q=second
        w=rot(v,r)
        return ((u[0]+w[0],u[1]+w[1]),(r+q)%4)
    def act(state,summary):
        (p,d)=state;(v,r)=summary;w=rot(v,d)
        return ((p[0]+w[0],p[1]+w[1]),(d+r)%4)
    forward=((1,0),0);left=((0,0),1);right=((0,0),3)
    atoms=(forward,left,right)
    checked=0
    for length in range(7):
        for word in product(atoms,repeat=length):
            summary=((0,0),0)
            direct=((2,-3),1)
            for atom in word:
                summary=compose(summary,atom)
                direct=act(direct,atom)
            assert act(((2,-3),1),summary)==direct
            checked+=1
    assert compose(left,forward)[0]==(0,1)
    assert compose(forward,left)[0]==(1,0)
    return {"words_checked":checked,"turn_then_forward":compose(left,forward),
            "forward_then_turn":compose(forward,left),
            "claim":"exact local-frame action; not validation of historical Dragon recurrence"}


def restricted_selection():
    # Two disjoint blocks, at most one choice per block.
    alternatives=(('a',0,4),('b',0,7),('c',1,6),('d',1,2))
    best=0
    for bits in product((0,1),repeat=4):
        chosen=[alternatives[i] for i,b in enumerate(bits) if b]
        if len({g for _,g,_ in chosen})==len(chosen):
            best=max(best,sum(w for _,_,w in chosen))
    greedy=sum(max(w for _,g,w in alternatives if g==block) for block in (0,1))
    assert greedy==best==13
    # A cross-block incompatibility makes the independent per-block optimum invalid.
    assert set(('b','c'))==set(name for name,g,w in alternatives if w==max(v for _,k,v in alternatives if k==g))
    # Poset ideals for prerequisites 0<2 and 1<2, 2<3.
    prereq={0:set(),1:set(),2:{0,1},3:{0,1,2}}
    ideals=[]
    for bits in product((0,1),repeat=4):
        st=frozenset(i for i,b in enumerate(bits) if b)
        if all(prereq[i] <= st for i in st): ideals.append(st)
    family=set(ideals)
    assert frozenset() in family
    assert all(a|b in family for a in family for b in family)
    assert all(any(a-{i} in family for i in a) for a in family if a)
    assert frozenset({0,1,2}) in family and frozenset({2}) not in family
    return {"partition_optimum":best,"prerequisite_ideals":[sorted(a) for a in sorted(family,key=lambda a:(len(a),sorted(a)))],
            "accessible_and_union_closed":True,"hereditary":False,
            "claim":"restricted mathematical families, not optimal scheduling of arbitrary passes"}


def scoped_pruning():
    _,w,tours=rectangle()
    costs={t:sum(w[i][j] for i,j in cycle_edges(t)) for t in tours}
    incumbent=min(costs.values())
    p=(0,2);e=(0,1)
    branch=[t for t in tours if p in undirected_edges(t) and e in undirected_edges(t)]
    lb=min(costs[t] for t in branch)  # exact bounded oracle here, not a cheap general bound
    optima=[t for t in tours if costs[t]==incumbent]
    assert lb>incumbent
    assert all(e in undirected_edges(t) for t in optima)
    assert max(Q(12),Q(13))<=incumbent
    assert Q(12)+Q(13)>incumbent
    return {"incumbent":str(incumbent),"conditional_exact_lower_bound":str(lb),
            "branch_condition_edge":p,"tested_edge":e,
            "global_optima_all_need_tested_edge":True,
            "unsafe_sum_of_independent_bounds":"12+13=25 > OPT=14"}


def opportunity_frontier():
    # Exact finite toy: claims bind model identity, rather than just a law's display name.
    A=('M','associative');R=('M','realized');D=('M','domain');C=('M','commutative')
    requirements={"fold_regroup":{A,R,D},"repeat_summary":{A,R},"unordered_reduce":{A,R,C}}
    known={R,D}
    before={k:sorted(v-known) for k,v in requirements.items()}
    assert before['fold_regroup']==[A]
    known.add(('OtherModel','associative'))
    assert not any(v<=known for v in requirements.values())
    known.add(A)
    enabled=sorted(k for k,v in requirements.items() if v<=known)
    assert enabled==['fold_regroup','repeat_summary']
    assert requirements['unordered_reduce']-known=={C}
    return {"missing_before":before,"enabled_after_exact_shared_claim":enabled,
            "wrong_model_claim_unlocks_nothing":True,
            "claim":"illustrative obligation bookkeeping, not satisfaction or executable permission"}


def main():
    probes={"potential_reduction":potential_reduction,"affine_repeat":affine_repeat,
            "local_frame_summary":local_frame_summary,"restricted_selection":restricted_selection,
            "scoped_pruning":scoped_pruning,"opportunity_frontier":opportunity_frontier}
    results={name:fn() for name,fn in probes.items()}
    print(json.dumps({"status":"PASS","probe_count":len(results),"results":results},indent=2))

if __name__=='__main__':
    main()
```

## 26.1 Observed result

```json
{
  "status": "PASS",
  "probe_count": 6,
  "results": {
    "potential_reduction": {
      "closed_tours_checked": 6,
      "closed_costs": [
        "14",
        "16",
        "18",
        "16",
        "18",
        "14"
      ],
      "fixed_endpoint_path_checks": 24,
      "nonpotential_triangle_circulation": "3/10"
    },
    "affine_repeat": {
      "direct_comparisons": 2340,
      "large_exponent": 1000000,
      "large_summary_compositions": 26,
      "large_result_at_0": 0,
      "claim": "summary operation count, not bit-complexity or historical runtime"
    },
    "local_frame_summary": {
      "words_checked": 1093,
      "turn_then_forward": [
        [
          0,
          1
        ],
        1
      ],
      "forward_then_turn": [
        [
          1,
          0
        ],
        1
      ],
      "claim": "exact local-frame action; not validation of historical Dragon recurrence"
    },
    "restricted_selection": {
      "partition_optimum": 13,
      "prerequisite_ideals": [
        [],
        [
          0
        ],
        [
          1
        ],
        [
          0,
          1
        ],
        [
          0,
          1,
          2
        ],
        [
          0,
          1,
          2,
          3
        ]
      ],
      "accessible_and_union_closed": true,
      "hereditary": false,
      "claim": "restricted mathematical families, not optimal scheduling of arbitrary passes"
    },
    "scoped_pruning": {
      "incumbent": "14",
      "conditional_exact_lower_bound": "16",
      "branch_condition_edge": [
        0,
        2
      ],
      "tested_edge": [
        0,
        1
      ],
      "global_optima_all_need_tested_edge": true,
      "unsafe_sum_of_independent_bounds": "12+13=25 > OPT=14"
    },
    "opportunity_frontier": {
      "missing_before": {
        "fold_regroup": [
          [
            "M",
            "associative"
          ]
        ],
        "repeat_summary": [
          [
            "M",
            "associative"
          ]
        ],
        "unordered_reduce": [
          [
            "M",
            "associative"
          ],
          [
            "M",
            "commutative"
          ]
        ]
      },
      "enabled_after_exact_shared_claim": [
        "fold_regroup",
        "repeat_summary"
      ],
      "wrong_model_claim_unlocks_nothing": true,
      "claim": "illustrative obligation bookkeeping, not satisfaction or executable permission"
    }
  }
}
```


## 26.2 Preservation and scope of the appended ledger

The preceding document body beginning at `## 0. Authority boundary` and ending before the new §20 delimiter is copied unchanged from v0.1-draft.3. Its earlier positive assessments, warnings, source identities, experiments and external references remain historical records. The title metadata and revision navigation were updated for this increment. New recovery IDs are exactly RC-192–RC-239, with overlaps identified rather than counted as wholly independent discoveries.

Before delivery, the writer checked the predecessor-body byte equality, the new ID sequence, required per-record fields, embedded-script byte equality, rerun results, and preservation of all six supplied/source files identified in §24.2. Those checks establish document and miniature-experiment consistency, not completeness of the mining, source-code recovery or mathematical verification of a language.

The immediate next research question is not whether to believe every old conclusion. It is which precisely reconstructed relationships produce useful new capabilities: exact reductions, compact summaries, transferable scoped bounds, and an environment that can explain and reuse the mathematical work already done.

---

# 27. Pre-GB recovery increment — optimization as evidence-aware, state-changing search

## 27.1 Subject, reading order, and principal finding

This increment mines **`LOOMCOMPILERSPECIFICATIOINANDPROGRESS.pdf`**, internally titled **“Loom Compiler Specification and Progress,” 90 pages**. The user identifies it as a predecessor to GB. Its opening discusses whether to build Matroid or Greedoid infrastructure first; later sections contain successive optimizer code concatenations, revisions, a release roadmap, and the “Semantic Chasm” discussion. A plan within the text is dated 2025-10-06 and a later concatenation is dated 2025-10-07. These date those portions, not every passage. The September 2026 print footer is not a development date. fileciteturn149file0L4-L74 fileciteturn149file0L297-L325

**The strongest recovered mechanism is a transformation planner that reasons about its own changing program and changing evidence.** The source eventually proposes transformation read/write footprints, context-sensitive weights, and cheap symbolic screening followed by final verification. Those proposals offer more useful architectural content than the repeated assertion that a named Greedoid automatically yields an optimal compiler. In particular, a write intersecting a later read often means that a match or certificate needs refreshing; it does not mean the later optimization is mathematically invalid. fileciteturn159file0L25-L90

The records below preserve three layers: **what is displayed or proposed in the source; what can usefully be reconstructed now; and what remains to be demonstrated before operational reliance**. All six new executable probes are independent illustrative models. None reruns historical Loom, imports a proof library, or changes current compiler/specification authority.

## 27.2 New records: RC-240–RC-271

### RC-240 — Trait-first development as an interface experiment, not a final architecture promise
**Source:** predecessor pp. 1–3.  
**Historical evidence class:** DESIGN DEBATE + PROPOSED PLAN.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH for design method.

**Source account.** The opening weighs early delivery of a tactical optimizer against discovering strategic sequencing requirements too late. Its compromise defines a wider interface first, implements a small test instance, then implements partition selection and tactical transformations.

**Productive reconstruction.** Test an interface against two genuinely different clients before committing: an independent alternative-selection instance and a state-changing sequence instance. Ask whether the same fields retain subjects, scope, predecessor state, prerequisites, and outcomes. This is more informative than a large speculative trait hierarchy.

**Boundary.** An interface experiment can expose refactor risk; it cannot establish that all future interfaces are now final. A useful missing-field counterexample is a better result than an unsupported promise of zero future refactoring. The public mathematical concept and the internal solver strategy need not share one Rust inheritance hierarchy.

**Related:** RC-008; RC-073; RC-241–RC-243.

### RC-241 — Keep the workload distinction while allowing several mathematical solvers
**Source:** predecessor pp. 3–6, 45–48, 70–75.  
**Historical evidence class:** DESIGN + PASTED API/CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH.

**Source account.** Here **Level 1 / Pathfinder** means explicit, expensive discovery; **Level 2 / Strategist** means automatic tactical optimization. The wrapper exposes separate entry points and repeatedly forbids joint optimization.

**Productive reconstruction.** Retain the budget and activation distinction without making either level synonymous with one algebra. Independent partition selection, bounded exact enumeration, incremental scheduling, and heuristic search can each be an appropriate implementation under a declared problem contract. A shared final acceptance boundary can serve both workloads.

**Boundary.** Do not swap these historical level numbers to match later documents. Do not inherit “NEVER COMBINE” as a universal rule. A deliberate sequential policy is useful but does not prove joint optimality or forbid passing established facts between stages.

**Related:** RC-073; RC-075–RC-078; RC-233.

### RC-242 — Self-contained problem instances should also support explicit restriction
**Source:** predecessor pp. 57–61, 77.  
**Historical evidence class:** API REVIEW + PASTED REVISION + PROPOSED REFINEMENT.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The review notices that a matroid stores a ground set while the solver separately accepts another one. It proposes making the problem own its ground set; a later compatibility method ignores its supplied argument, and the next proposal removes that argument entirely.

**Productive reconstruction.** Bind the candidate universe, objective, constraints, and program snapshot in one problem value. To solve a subset, create an explicitly restricted problem rather than silently ignoring a requested subset. A restriction must retain the meaning of its elements and its relation to the parent instance.

**Boundary.** Replacing two disagreeing sources of truth with one is useful. Quietly discarding the caller’s requested universe is not. Solver results should identify the actual universe they cover. A cached result for one restricted candidate set does not establish an optimum over another.

**Related:** RC-024; RC-034; RC-244; RC-254.

### RC-243 — Stronger structure should enable a specialized implementation through an explicit route
**Source:** predecessor pp. 33–38, 59–61, 75–76.  
**Historical evidence class:** PASTED TRAITS + REPORTED DISPATCH CLAIM.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** MEDIUM; useful future library example.

**Source account.** A same-named method in a Matroid subtrait is described as overriding the Greedoid method even through a Greedoid trait object. The displayed implementation does not supply that promised overriding body in the Greedoid implementation.

**Productive reconstruction.** Preserve the goal: callers using an abstract mathematical interface should benefit from an applicable specialized algorithm. Make the route explicit through delegation, a resolved implementation choice, or a solver plan carrying its applicability justification.

**Boundary.** A mathematical subtype relation does not establish a programming-language dispatch mechanism. The Rust reference was consulted for separate trait items and implementation defaults; no Rust compiler was available on PATH for an independent execution probe in this increment. This observation is about the displayed method arrangement, not a newly tested historical build failure.

**Related:** RC-026; RC-097; RC-234. **External comparison:** EXT-PC-03.

### RC-244 — Cheap incremental feasibility can consume a justified prefix invariant
**Source:** predecessor pp. 5, 62–63, 76–77, 85–86.  
**Historical evidence class:** PASTED CHECKER + LATER DESIGN PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for a bounded optimizer experiment.

**Source account.** The text first discusses replaying transformations on a clone, then replaces that cost with metadata checks. Its later proposal bans cloning in every feasibility query.

**Productive reconstruction.** A better contract asks what is already justified about the current prefix and what one extension changes. For a capacity-one partition problem, a checked occupancy map makes a membership extension cheap. For a rewrite sequence, the maintained invariant might be exact bindings, well-formed graph structure, and validated dependency summaries. A local checker only needs to establish the additional obligation it actually claims.

**Boundary.** Do not confuse an incremental exact checker with a cheap approximate screen. Neither a universal “never inspect the graph” prohibition nor an unconditional “replay everything” requirement follows. Charge the actual oracle work. The external comparison in EXT-PC-01 provides a useful precedent for invariant-dependent weak oracles, not a ready-made Loom checker.

**Related:** RC-076; RC-245–RC-247.

### RC-245 — Approximate screening and final acceptance are complementary
**Source:** predecessor pp. 76, 84–86.  
**Historical evidence class:** EXPLICIT PROPOSED ARCHITECTURE.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** Pathfinder is to cheaply propose a sequence; a temporary PCG copy receives the full sequence, followed by an end-to-end check. This is a proposal, not code shown executing in the final pasted Pathfinder.

**Productive reconstruction.** Allow an exploratory planner to be incomplete or overoptimistic while a separate acceptance operation checks the actual candidate against the exact predecessor. The screen may prioritize candidates; a validated impossibility result may prune; an unresolved screen result must not silently become impossibility. Record which interpretation the screen promises.

**Boundary.** End-to-end validation must establish the required before/after relation, not merely that each graph satisfies an unrelated invariant. A private intermediate representation need not itself be a publishable program, but must remain safe for the tools manipulating it. Only the accepted endpoint becomes available to downstream compilation. Proof-certified per-step transformation remains a complementary route.

**Related:** RC-079; RC-087; RC-263–RC-264. **External comparison:** EXT-PC-02. **Probe:** P6.

### RC-246 — Transformation footprints can support evidence reuse, not just conflict detection
**Source:** predecessor pp. 85–86.  
**Historical evidence class:** PROPOSED `reads` / `writes` FIELDS AND CHECK.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** `reads` names nodes a pattern depends on; `writes` names nodes changed or removed. The proposal accumulates written nodes and rejects any subsequent read of them. Rendered pp. 85–86 confirm this code and its explanatory meaning. fileciteturn160file0L26-L75

**Productive reconstruction.** Use a conservative footprint as a dependency summary for a match, analysis result, or proposed edit. A disjoint change may justify reuse. An intersecting change marks the result for review or recomputation. Extend the support model where necessary to adjacency, binding tables, global indexes, assumptions, and relevant policy—not just node payloads.

**Boundary.** User-supplied footprint metadata is not automatically accurate. A reuse theorem requires a faithful support summary and preserved prerequisites. Compiler-knowledge effects here are distinct from the runtime effects of the program being compiled; a shared vocabulary does not require a shared representation or pass.

**Related:** RC-080; RC-096; RC-247; RC-262.

### RC-247 — A stale match is not an invalid transformation sequence
**Source:** predecessor pp. 71, 85–86.  
**Historical evidence class:** PASTED ONE-SHOT SCHEDULE + PROPOSED INTERFERENCE CHECK.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** VERY HIGH; strongest positive recovery.

**Source account.** Pathfinder finds sites before applying its chosen sequence. The final proposed footprint rule rejects reads of data written by earlier transformations.

**Productive reconstruction.** After an edit, refresh dependent matches and permit newly enabled transformations. For the illustrative expression `(2+3)*4`, folding the inner sum creates an outer constant-fold opportunity. Rejecting all read-after-write interactions prevents exactly this useful composition.

**Boundary.** Do not reuse the old match on the new graph. Distinguish “old evidence no longer suffices,” “fresh match succeeds,” “fresh match fails,” and “refresh was not completed.” Both preservation and invalidation need explicit relationships to the predecessor and current subject. Retargeting after replacement must use a defined correspondence, not an arena index reused by accident.

**Related:** RC-027; RC-078; RC-246; RC-250. **Probe:** P3.

### RC-248 — Alternatives, coexistence conflicts, invalidation, and prerequisites are different relations
**Source:** predecessor pp. 58, 62–64, 73–74, 85–86.  
**Historical evidence class:** PASTED METADATA + REVIEW EXAMPLES.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** Per-node partitions encode alternatives, `conflicts_with` contains transformation names, `requires` contains preceding transformation names, and the later proposal adds read/write interference. Unrolling and vectorization are the motivating nonlocal example.

**Productive reconstruction.** Define each relation at the appropriate subject: two alternatives for the same replacement; mutually incompatible edits; one edit invalidating another’s match; or a transformation producing a required fact. A genuine symmetric conflict should not depend on which transformation happens to list the other.

**Boundary.** Repeated names in different functions or loops do not establish a conflict. Same-target identity is not enough to detect all interactions, either. A field-sensitive or region-sensitive representation is an improvement only when it corresponds to actual semantic dependencies. Keep complex interactions expressible without requiring a matroid classification.

**Related:** RC-003–RC-005; RC-077; RC-246–RC-249.

### RC-249 — Prerequisites should name achieved facts and their subjects, not merely earlier pass names
**Source:** predecessor pp. 62–63, 71.  
**Historical evidence class:** PASTED DEPENDENCY CHECKER AND APPLICATION LOOP.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** VERY HIGH.

**Source account.** `requires` is satisfied by finding an earlier transformation with the requested name. The later application loop skips a failed transformation and continues the preselected sequence.

**Productive reconstruction.** A requirement such as “constant result available for this expression” can be discharged by any accepted producer of that fact. It is not discharged by a same-named pass on another expression, by a failed attempt, or by a mutation whose result was never accepted. After a failure, dependent steps need renewed justification, rescheduling, or removal.

**Boundary.** Earlier presence in a proposed plan is not successful production. Prefer explicit facts only where the owning semantics require them; this is not a demand to turn every implementation detail into a proof object. A well-scoped transformation result may already carry the needed information.

**Related:** RC-020–RC-027; RC-247; RC-250. **Probe:** P3.

### RC-250 — Regenerate the candidate frontier as the program changes
**Source:** predecessor pp. 70–72, 85–86.  
**Historical evidence class:** PASTED PATHFINDER CODE + DESIGN MOTIVATION.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** `find_transformation_sites` is called once over the graph, followed by sequence discovery and application. `target` changes which returned node is tracked, but does not restrict the displayed whole-graph discovery loop.

**Productive reconstruction.** Use an explicit search scope and a changing frontier of current candidates. Revisit changed subjects and dependent users; add newly enabled candidates; remove obsolete matches. A bounded full rescan is a legitimate reference implementation before incremental refinement.

**Boundary.** The frontier may be incomplete without making the compiler wrong, provided acceptance is sound and incompleteness is not called saturation or impossibility. Repeated rewriting requires cycle detection, bounded work, or another explicit stopping policy. A single list of initial sites cannot represent all opportunities created by later edits.

**Related:** RC-033–RC-036; RC-247; RC-256. **Probe:** P3.

### RC-251 — Proven commuting edits can remove redundant search orders
**Source:** predecessor pp. 1–5, 58, 85–86.  
**Historical evidence class:** SET-VERSUS-SEQUENCE DESIGN + FOOTPRINT PROPOSAL.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** MEDIUM; promising research simplification.

**Source account.** The source motivates separate set and sequence optimizers by whether order matters. Its footprint proposal supplies a possible way to establish restricted order independence.

**Productive reconstruction.** Explore one representative of orderings connected by justified swaps of independent edits. Two independent two-step chains have six legal interleavings; in the miniature all six produce the same state and belong to one adjacent-swap class. The dependencies within each chain remain intact.

**Boundary.** Disjoint target names alone do not prove commutation. Reads, writes, preconditions, effects, fresh identifiers, and evidence dependencies all matter. For generated identifiers, the relevant equality might be a specified renaming equivalence rather than byte identity. This is a trace-reduction opportunity, not a claim that every edit set is a matroid or that parallel execution follows automatically.

**Related:** RC-227; RC-234; RC-248. **Probe:** P4.

### RC-252 — Context-sensitive value should describe the resulting candidate, not reward activity
**Source:** predecessor pp. 68–71, 86.  
**Historical evidence class:** PASTED FIXED WEIGHTS + PROPOSED CONTEXTUAL WEIGHTS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for research metrics.

**Source account.** Catalog weights are fixed; Pathfinder doubles weights for tagged recursion schemes. The final review proposes site-dependent weights, noting that a transform inside a hot loop may be more useful.

**Productive reconstruction.** Separate estimated final-code benefit from search cost and semantic permission. Record the baseline, target, workload assumptions, and model uncertainty. Re-estimate marginal value after an edit when overlap or newly enabled work changes the picture. A preparatory step with little immediate benefit may enable a worthwhile sequence.

**Boundary.** Sums of independent fixed gains are exact only under the stipulated model. A score increase, more successful applications, or a recursion-scheme label is not a measured speedup. Keep optional no-change available; requiring all candidate weights to be positive hides unprofitable work rather than evaluating it.

**Related:** RC-031; RC-081; RC-213; RC-254.

### RC-253 — Lazy validation needs backfill after a preferred candidate fails
**Source:** predecessor pp. 12, 24–25, 48, 73–74.  
**Historical evidence class:** DESIGN DECISION + PASTED STRATEGIST LOOP.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH; small concrete improvement.

**Source account.** Only selected transformations are verified; failed verification skips the chosen transformation. The shown loop does not revisit the lower-ranked alternatives in its partition. fileciteturn157file0L442-L458 fileciteturn157file0L486-L507

**Productive reconstruction.** For an independent capacity-one group with fixed scores, try the next candidate after rejection, stopping at the best established eligible candidate or the budget boundary. In the miniature, a rejected score-12 option no longer suppresses a checked score-8 alternative.

**Boundary.** An unresolved top candidate is not proved ineligible. A lower checked option is a valid incumbent, not necessarily the true best option. If candidates interact or a trial changes the shared predecessor, this simple local argument no longer applies without renewed analysis. Trial validation must not mutate the accepted predecessor.

**Related:** RC-079; RC-195; RC-254. **Probe:** P1.

### RC-254 — An optimizer can report a bounded opportunity gap while some proofs remain unresolved
**Source:** predecessor pp. 12, 71, 73–74, 86; new reconstruction from those mechanisms.  
**Historical evidence class:** SOURCE-INSPIRED NEW MATHEMATICAL MODEL.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** MEDIUM; useful research-facing interface.

**Source account.** Selection precedes expensive verification and reports count successes and failures. The source does not derive uncertainty bounds for the best eligible selection.

**Productive reconstruction.** For independent capacity-one groups with fixed exact scores, sum each group’s best established eligible gain to obtain an achievable lower score. Sum its best non-refuted gain to obtain an upper score. Include the zero-gain no-change choice. The actual eligible optimum lies between them. This identifies which unresolved obligation could still improve the selection.

**Boundary.** These are bounds on the stipulated selection objective, not program runtime or TSP tour quality. A general conflict system needs a different bound construction. Upper bounds must retain unresolved candidates. A closed gap certifies optimality only within the exact candidate universe and objective.

**Related:** RC-033; RC-195; RC-215; RC-252–RC-253. **Probe:** P1.

### RC-255 — Keep unsuccessful checking separate from a false proposition
**Source:** predecessor pp. 25–28, 48–52, 71–74.  
**Historical evidence class:** PASTED `Result<bool>` CHECKERS AND REPORTS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH.

**Source account.** The code has verification false, tool errors, pattern changes, and application errors, but reports and callers do not preserve all these reasons uniformly. Unknown symbolic expressions and unsupported predicates also arise.

**Productive reconstruction.** Retain distinctions useful to the next action: checked false, not established, unavailable checker, obsolete match, failed construction, interrupted work, and accepted no-change. This enables selective retry and informative proof-opportunity reports rather than repeatedly attempting the same unsuitable action.

**Boundary.** These distinctions need not become one public universal result enum. The particular consumer must know which failure rules out a candidate, which only limits knowledge, and which requires repairing its own state. Empty-search success rates of zero versus one are reporting conventions, not evidence of optimizer power.

**Related:** RC-013; RC-033; RC-038; RC-253–RC-254.

### RC-256 — Bound candidate generation and reasoning, not just the number of applied edits
**Source:** predecessor pp. 71–72, 76, 83–86.  
**Historical evidence class:** PASTED LIMIT IMPLEMENTATION + PERFORMANCE TARGETS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** `max_iterations` truncates application after finding all sites and computing the full proposed sequence. The source later emphasizes cheap feasibility but does not supply an end-to-end resource bound.

**Productive reconstruction.** Account separately for graph visitation, candidate production, ordering, oracle queries, validation, private construction, and repeated discovery. A limit on accepted edits does not bound the effort spent searching for them. Keep a valid accepted predecessor available at each interruptible search boundary.

**Boundary.** The exact budgeting units belong to the selected implementation contract. A deterministic work budget and an observed wall-clock timeout answer different questions. Historical timing targets and asymptotic labels are not current resource guarantees. Where the search is intentionally unbounded research, say so rather than pretending a late application cap bounds it.

**Related:** RC-033–RC-037; RC-076; RC-229–RC-230.

### RC-257 — Finite structural classification can produce positive examples, not just refutations
**Source:** predecessor pp. 3–5, 17–18, 62–63.  
**Historical evidence class:** MATHEMATICAL NOTES + PASTED AXIOM TESTS.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for a reference experiment.

**Source account.** The conversation proposes explicit axiom tests but also treats order-sensitive buildability as enough to establish a Greedoid.

**Productive reconstruction.** On a complete bounded feasible family, test the actual axioms and retain witnesses for failure. Our exhaustive three-element census distinguishes accessible families, greedoids, matroids, and antimatroids. A rooted-tree family is a positive non-matroid greedoid example; a nearby greedoid supplies a greedy-selection counterexample. Thus the experiment discovers a useful restricted model as well as a boundary.

**Boundary.** The exact cited paper gives a stronger exchange condition for the greedy basis guarantee; its theorem is not the historical blanket claim. A finite checker can establish the property of its complete finite input family, not of arbitrary compiler programs or an incomplete sample of feasible sets.

**Related:** RC-004–RC-008; RC-226–RC-228; RC-258. **External comparison:** EXT-PC-01. **Probe:** P2.

### RC-258 — Select the algorithm together with its objective and model correspondence
**Source:** predecessor pp. 3–5, 17–18, 37–38, 62–63.  
**Historical evidence class:** GENERAL ALGORITHM API + AXIOM DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for later structure-directed dispatch.

**Source account.** The solver methods are named `greedy_optimal` and `greedy_max_weight` while their feasibility and weight representations change across revisions.

**Productive reconstruction.** A solver plan should make clear whether it optimizes a maximal basis, an optional feasible subset, a sequence, or a final program. Match that objective to the required finite family and candidate interpretation. Negative weights, cardinality constraints, and no-change options distinguish problems that otherwise look identical.

**Boundary.** A basis optimizer may correctly include a negative-weight element to complete a basis; an optional-subset optimizer may prefer to omit it. Local score optimality is separate from code equivalence and actual runtime improvement. The model correspondence can be a reusable theorem for a restricted constructor rather than a fresh global axiom search on every invocation.

**Related:** RC-005; RC-076; RC-244; RC-252; RC-257.

### RC-259 — Import constructive algorithm developments, not only law names
**Source:** predecessor pp. 2–5, 80–81.  
**Historical evidence class:** USER IMPORT QUESTION + EXTERNAL REFERENCES + PROPOSED TRANSLATION.  
**Disposition:** RECOVER-HYPOTHESIS; HISTORICAL-POINTER.  
**Priority/timing:** MEDIUM/LATER.

**Source account.** The user asks whether the proof library should already supply much of the required mathematics. The replies alternate between hand-written Rust informed by axioms and an Isabelle→Lean→Loom→Rust proposal.

**Productive reconstruction.** Preserve algorithm definitions, oracle interfaces, applicability hypotheses, correctness statements, and instance mappings together. A future import experiment can target one useful constructive development instead of measuring success by graph-node counts.

**Boundary.** The referenced work is an Isabelle/HOL development, not proof that a Lean import path is already available. The current external check found executable graph-algorithm instances in the paper, strengthening the positive recovery lead. This increment did not build those instances, run Isabelle, or translate a proof into Loom. Any cross-foundation bridge remains explicit work.

**Related:** RC-083–RC-086; RC-204; RC-257–RC-258. **External comparison:** EXT-PC-01; EXT-PC-04.

### RC-260 — Shared evaluation services need not collapse distinct mathematical judgments
**Source:** predecessor pp. 6, 25–33, 49–57.  
**Historical evidence class:** PASTED NAVIGATOR, RTL, CONTEXT, AND TESTS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH.

**Source account.** SemanticNavigator combines expression evaluation, contextual lookup, memoization, law handling, and finite graph traversal. Some quantified evaluations remain symbolic or marked for future SMT support.

**Productive reconstruction.** Share bound-term access, primitive semantics, environment handling, and traversal utilities where they genuinely agree. Expose different questions separately: compute this expression, residualize under partial knowledge, check a finite graph property, or establish a quantified semantic claim.

**Boundary.** Sharing a service is an implementation simplification, not a theorem that all questions are equivalent. Finite graph reachability can give useful analysis witnesses without being a universal program proof engine. A single class owning every responsibility is not required to preserve the useful common semantics.

**Related:** RC-048; RC-107; RC-235; RC-261–RC-262.

### RC-261 — Preserve symbolic terms so partial knowledge remains compositional
**Source:** predecessor pp. 26–28, 40, 50–51.  
**Historical evidence class:** PASTED LOSSY SYMBOLIC FALLBACK + EXPLICIT FUTURE `SymbolicExpr` NOTE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** Unknown calls become strings such as `f(...)`; later comments propose `SymbolicExpr(PCGNodeId)` to support deeper symbolic reasoning. The missing structured representation was already recognized in the source.

**Productive reconstruction.** Preserve selected operation identity, arguments, binders, and context in an immutable residual term or existing bound graph reference. Compute only the subexpressions that the admitted evaluator can compute. For example, residualize `f(x)+(2*3)` to `f(x)+6` without needing to know `f` or `x`.

**Boundary.** `f(1)`, `f(2)`, and another model’s same-spelled `f(1)` must not collapse merely because their display string does. Conversely, structural inequality is not a proof of semantic inequality. There is no need to invent another full IR if an existing semantic representation can retain the information.

**Related:** RC-024–RC-025; RC-260; RC-262; RC-268. **Probe:** P5.

### RC-262 — Evidence caches should state the context under which reuse is valid
**Source:** predecessor pp. 6, 26–31, 49–55.  
**Historical evidence class:** PASTED CACHE KEYS AND CACHE-CLEARING RULES.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The design names `(formula,node,environment)` keys; displayed `current_env_key` still returns an empty environment. Other cache-clearing code preserves selected “cumulative knowledge.”

**Productive reconstruction.** Cache a judgment with its interpretation, graph version or sufficient preserved support, and relevant assumptions. Where a change is proven irrelevant to its support, retain the result rather than clearing everything. Where support changes, refresh before reuse.

**Boundary.** An immutable value’s fact and a property of mutable compiler state require different invalidation rules. Preserving a cache entry is not preserving the truth of its subject. This is a session working-data responsibility; it must not replace the pinned mathematical environment of SSG or turn MG into a per-compilation cache.

**Related:** RC-080; RC-192–RC-194; RC-246; RC-260–RC-261.

### RC-263 — Replacement must publish one coherent graph edit
**Source:** predecessor pp. 7–8, 21–22, 43–44, 65–67, 86.  
**Historical evidence class:** REPEATED PASTED REPLACEMENT ROUTINE + LATE PARTIAL CORRECTION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH for source-recovery validation.

**Source account.** `replace_node` creates a new node and copies incident edges. Tests check that new edges exist. The late review notices old edges were retained, but its suggested deletion does not by itself establish replacement of embedded `body` references and roots.

**Productive reconstruction.** A rewrite result should identify its accepted root replacement, relevant incoming use updates, created or retired structure, and dependency changes. Build and validate privately, then publish coherently. Shared old nodes may remain reachable from other uses; deletion is not an unconditional cleanup rule.

**Boundary.** This is a recovery test target, not permission to restore that routine wholesale. Test the graph actually consumed by evaluation/codegen, including roots and structural references, rather than only the presence of a newly allocated node. Keep occurrence-level replacement separate from replacing a shared declaration.

**Related:** RC-079–RC-080; RC-095–RC-096; RC-264. **Probe:** P6 illustrates isolation, not the historical graph implementation.

### RC-264 — The next compiler stage must consume the accepted candidate, not its predecessor
**Source:** predecessor p. 79.  
**Historical evidence class:** PROPOSED PIPELINE CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The roadmap’s `compile_to_rust` sketch sends a temporary `pcg.clone()` to the optimizer, then passes the original `pcg` to the emitter. The sketch therefore does not demonstrate that the optimized artifact reaches code generation. fileciteturn158file0L177-L185

**Productive reconstruction.** Make the accepted candidate the explicit output consumed by lowering/emission. That creates a simple integration test: a distinguishable accepted rewrite must occur in the emitted representation, and a rejected private candidate must not occur there.

**Boundary.** This is an issue in the displayed proposal, not a demonstrated defect in a later compiler. An optimization report cannot substitute for the artifact handoff. The same principle applies when the candidate includes revised dependencies or retained proof context rather than changed executable instructions.

**Related:** RC-027; RC-046; RC-263. **Probe:** P6.

### RC-265 — Primitive transformation recipes need an explicit arithmetic interpretation
**Source:** predecessor pp. 21–22, 40, 65–70.  
**Historical evidence class:** PASTED ARITHMETIC AND STRENGTH-REDUCTION CODE.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for restoration; not a new numeric policy.

**Source account.** Some arithmetic folding uses checked integer operations. Power-of-two multiplication is rewritten to shifting with `RTLFormula::True`; the shift amount is derived through a floating-point logarithm.

**Productive reconstruction.** Treat the recipe as a candidate under a named integer model. Establish correspondence of ordinary results and domain/failure behavior; obtain a power-of-two exponent by an exact discrete method. Compare code costs under an actual target model rather than assuming a shift is always faster.

**Boundary.** Mathematical integer equality does not automatically preserve checked-machine-integer behavior. The historical code’s f64 use is not a reason to introduce floating-point into Loom’s intended numeric semantics. The simple arithmetic probe in this increment uses mathematical Python integers and does not certify the historical i64 transformation.

**Related:** RC-042–RC-045; RC-213; RC-258.

### RC-266 — Recover the actual map-fusion construction and test the observation it preserves
**Source:** predecessor pp. 64–70.  
**Historical evidence class:** PASTED MATCHER, REWRITE CONSTRUCTION, AND STRUCTURAL TESTS.  
**Disposition:** RECOVER-EXPERIMENT; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for a later positive rewrite example.

**Source account.** `fuse_functor_maps` really constructs `compose(f,g)` and a replacement `map(compose(f,g),xs)`; the catalog and tests inspect that shape. This is stronger recovery evidence than a mere `FunctorFusion` label, while still not a complete equivalence test.

**Productive reconstruction.** Reconstruct this as a bounded source-to-result experiment with exact selected map and composition operations. For finite lists and admitted pure total functions, test both outputs and elimination of the intermediate traversal. Add a deliberately effectful or failing case to show which observation contract is required.

**Boundary.** Two-pass `map(f,map(g,xs))` and a fused pass need not preserve the order of effects or failures. The source’s Catamorphism tag and `True` formula do not settle that issue. The worthwhile result is a reusable conditional theorem plus an implementation correspondence, not a name-based special case.

**Related:** RC-087; RC-206–RC-207; RC-212; RC-265.

### RC-267 — Concrete law obligations belong to the exact selected implementation
**Source:** predecessor pp. 31–33, 54–57, 80–81.  
**Historical evidence class:** PASTED CACHING + PROPOSED INSTANCE RESOLVER.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The resolver proposal searches subject, contract, and operation mappings; it distinguishes zero, one, and multiple matches, and substitutes selected operations into law obligations. The creation path inserts graph structure before checking the obligations.

**Productive reconstruction.** Retain exact selected mappings and context through obligation generation, checking, and use. An ambiguity is not repaired by an arbitrary first match. A newly formed implementation may remain an unestablished candidate; only the appropriately checked result is available to consumers requiring satisfaction.

**Boundary.** A contract-level cache key alone cannot certify every implementation of that contract. Creating an Implementation node must not make its own laws true or make it indistinguishable from a checked model. A private candidate or explicit status is sufficient; another permanent graph hierarchy is not automatically needed.

**Related:** RC-014; RC-084; RC-192–RC-195; RC-262.

### RC-268 — CompTime evaluation, specialization, and discovery answer different questions
**Source:** predecessor pp. 78–81.  
**Historical evidence class:** PROPOSED SYNTAX AND COMPTIME EVALUATOR.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** MEDIUM/HIGH for specification clarity.

**Source account.** The same CompTime facility is proposed both for evaluating a concrete call and for requesting `discover_algorithm` on a function. The sketch handles these through different branches.

**Productive reconstruction.** Keep the useful distinction explicit. Concrete evaluation returns a result for supplied inputs. Specialization returns an implementation for remaining inputs under retained static assumptions. Discovery proposes a different implementation or strategy under an explicit result contract and search budget.

**Boundary.** A concrete result does not replace the function on every input. Disabling optional discovery can retain the original implementation; disabling a semantically required compile-time computation may require a different defined outcome. Neither behavior should be inferred merely from a common `--no-comptime` flag.

**Related:** RC-073; RC-233; RC-260–RC-261; RC-269.

### RC-269 — Preserve the requested result, including whether it is an optimum value or a witness
**Source:** predecessor pp. 87–90.  
**Historical evidence class:** USER QUESTION + HYPOTHETICAL SOLVER SUBSTITUTION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for future discovery contracts.

**Source account.** The displayed TSP source enumerates paths, maps their costs, then returns `min(path_costs)`: an optimum **cost**, not the tour attaining it. The reply explicitly proposes replacing exact computation with an anytime heuristic pipeline. fileciteturn159file0L184-L214

**Productive reconstruction.** First retain the result relation: optimum value, an optimal witness, any feasible witness, a specified approximation, or progress records with bounds. A heuristic may help construct an incumbent for an exact search without replacing the exact result contract. A useful solver witness can be projected to its cost, but only with the promised relationship established.

**Boundary.** Finding a feasible tour does not implement an exact optimum-cost function. An optimization flag is not permission to change the question. The source’s exact-to-approximate step is preserved as a historical proposal, not silently reconciled into an exact algorithm.

**Related:** RC-208; RC-214–RC-215; RC-218–RC-221; RC-268.

### RC-270 — Preserve a forward derivation when the compiled algorithm no longer resembles the source
**Source:** predecessor pp. 87–90.  
**Historical evidence class:** “SEMANTIC CHASM” REVERSE-ENGINEERING DISCUSSION.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** MEDIUM/LATER.

**Source account.** The reply imagines a simple specification compiling to a different algorithm and claims recovery from the executable is mathematically impossible. It gives sorting, Fibonacci, grid paths, closed-form summation, and TSP examples.

**Productive reconstruction.** Preserve the useful compilation direction: high-level intent can have many different implementations. Maintain an optional forward derivation identifying the selected result contract, reductions, algorithm components, and checks. That helps explain and debug a generated solver without reconstructing the author’s exact source from machine code.

**Boundary.** Loss of unique source reconstruction is not a security or cryptographic one-wayness guarantee. It does not establish that the implemented algorithm, behavior, or reusable techniques cannot be recovered. A confidential build may control disclosure of its derivation; the compiler must not base a product-security promise on this historical rhetoric.

**Related:** RC-089; RC-112–RC-118; RC-231; RC-234.

### RC-271 — Track a mechanism through its revisions rather than treating every completion report as a new implementation
**Source:** predecessor pp. 6–16, 35–59, 70–86.  
**Historical evidence class:** MULTIPLE CODE SNAPSHOTS, REPORTS, AND REPEATED REVIEWS.  
**Disposition:** RECOVER-PRINCIPLE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for original Bertram follow-through.

**Source account.** The conversation contains an initial plan, a tactical implementation with strategic stub, repeated revised code, a later sequence planner, and further unimplemented proposals. Reported test counts and roadmap status vary. Later prose proposes some functionality already displayed earlier and still calls some displayed functionality missing.

**Productive reconstruction.** Follow specific mechanism identities: per-site partition choice; scoped dependencies; replacement publication; contextual evaluation; sequence validation; and code-generation handoff. Distinguish proposed, displayed, reported executed, and superseded at each stage. Preserve both the positive construction and its unresolved gap.

**Boundary.** The PDF demonstrates historical discussion and pasted bodies, not a complete compilable repository. Similar passages in GB or original Bertram can be inherited snapshots rather than independent corroboration. A phase label or larger test count alone cannot establish which revision actually ran.

**Related:** RC-027; RC-037; RC-050; RC-090; RC-109.

# 28. Six constructive reconstructions

## 28.1 Change-impact reasoning can enable more optimization while invalidating less evidence

**Historical basis.** The proposed `reads`/`writes` interface on pp. 85–86 is an early account of how a transformation affects the knowledge used by other transformations. Its displayed rule is:

```text
Some earlier edit wrote a node this candidate reads.
    ⇒ reject the sequence
```

The useful reconstruction is not to remove the dependency check, but to change what it concludes:

```text
Some earlier edit changed a dependency of this match.
    ⇒ this match needs a preservation argument or a refresh
```

These statements have different power. A fresh check may establish the candidate, refute it, or remain incomplete. None is determined by the overlap alone. fileciteturn160file0L40-L75

Consider a deliberately simple mathematical-integer expression:

```text
P0: (2 + 3) * 4
P1:      5  * 4
P2:         20
```

At P0 the outer multiplication is not a literal-by-literal constant-fold candidate. At P1 it is. A planner that discovers all sites only at P0 has no occurrence for the second fold. A planner that bans reading changed operands rejects a useful continuation. A planner that refreshes affected users can discover P2.

The same pattern can matter more for high-level transformations:

```text
map(f, id(map(g, xs)))
    → map(f, map(g, xs))
    → map(compose(f, g), xs)
```

This second example is an illustrative route, not a historical executed test. Its eventual use needs the selected identity/map/composition contracts and relevant evaluation/effect conditions. It shows why a small preparatory rewrite can enable a larger improvement.

A practical experimental progression is a correct full-rescan reference, then a dependency-indexed worklist, then selective preservation of matches whose support is unchanged. An incremental version should be compared with the reference under the same candidate policy; any difference should be explained as an intentional search policy or a defect. No new language primitive or permanent IR follows from this choice.

**Probe P3** executes the first example, obtaining `5*4` from one-shot discovery and `20` after regeneration. It also checks that a fact produced in region R1 does not satisfy a same-named requirement in R2. This demonstrates the miniature mechanism, not current Loom’s optimizer.

## 28.2 The footprint idea can also reduce repeated exploration of equivalent orders

Suppose two local edit chains operate on disjoint fields:

```text
A1: a := a + 1       A2: a := 2*a       A1 must precede A2
B1: b := b + 3       B2: b := 4*b       B1 must precede B2
```

Starting at `(a,b)=(0,0)`, all six interleavings preserving the two within-chain orders produce `(2,12)`. Adjacent A/B edits commute because each reads and writes only its own field and has no other observation. **P4 checks all 24 permutations, identifies the six legal orders, and connects those six through independent adjacent swaps.**

For such an instance, exploring all six traces gives no new endpoint. Choosing one canonical representative is sufficient for that endpoint objective. This addresses the original set-versus-sequence question constructively: some ordering information is necessary, but not every total order needs separate exploration.

A sufficient local condition in a suitable isolated-state model is that one edit’s write footprint is disjoint from the other’s read and write footprints in both directions, together with preservation of their preconditions. The condition is only meaningful if footprints include the relevant state. Actual compiler transforms may read symbol tables, successor lists, policies, and shared definitions far beyond the target node.

Moreover, “same endpoint” must be the right equality. Fresh identifier numbering may vary even when the semantic graph is equivalent. A research engine cannot merge traces by an unverified display hash, nor assume that a reusable semantic equivalence establishes byte-identical output. Sequentially eliminating redundant search orders also does not automatically authorize parallel execution.

**Potential value:** a much smaller search over meaningful edit orderings, without needing to classify the entire transformation system as a matroid. This is a proposed path for later study, not a performance result from the recovered compiler.

## 28.3 Lazy proof checking can return both a usable choice and a precise unresolved opportunity

**Historical basis.** The Strategist deliberately chooses before verifying. That can save checking work, but the displayed skip-on-failure loop leaves no replacement in the same group when the chosen option fails. fileciteturn157file0L486-L507

Start with independent groups of alternatives, capacity one per group, and a fixed exact gain `w(t)` for each candidate. The gain is a stipulated selection score—not automatically a nanosecond saving. Include a zero-gain no-change alternative.

A group’s best established eligible candidate is usable. If a higher-ranked candidate is refuted, try the next. If it is merely unresolved, it remains a potential improvement even when a lower-ranked checked candidate is selected for now.

Let `G_i` be established eligible candidates in group i and `N_i` the candidates not established ineligible. Then:

\[
L=\sum_i\max\bigl(\{0\}\cup\{w(t):t\in G_i\}\bigr),
\qquad
U=\sum_i\max\bigl(\{0\}\cup\{w(t):t\in N_i\}\bigr).
\]

Under the stated independence assumptions, `L` is achieved by the checked choices. Every actually eligible choice in each group is in `N_i`, so its gain is bounded by that group’s contribution to `U`. Therefore:

\[
L\leq OPT_{eligible}\leq U.
\]

This is a direct argument about the stipulated finite selection problem, not an imported compiler optimality theorem.

For example:

| Group | Checked choice | Unresolved alternative | Contribution to L | Contribution to U |
|---|---:|---:|---:|---:|
| A | 8 | none above it | 8 | 8 |
| B | 4 | 10 | 4 | 10 |
| Total | | | 12 | 18 |

The report can say: **“A score-12 selection is justified. Establishing this exact outstanding condition could permit score 18.”** It must not say that the unresolved score-10 option is invalid. Resolving that option can improve the implementation or close the remaining gap.

This develops the earlier proof-opportunity frontier, RC-195, with an explicit objective-bound example. It gives a useful role to proof scheduling before autonomous proof invention: focus on unresolved candidates that can still improve the result. Estimating the effort of their proofs remains a separate research policy.

**P1** checks 20,736 combinations of scores and evidence statuses for four candidates in two groups, and all 65,536 compatible latent eligibility completions. Every actual optimum lies within the derived bounds. It also demonstrates rejection of a preferred candidate followed by successful backfill. These finite tests support the bookkeeping and arithmetic; the simple argument above supplies the general statement for the stated independent-group model.

For interacting edits or nonadditive benefits, these formulas are not a global optimizer bound. They can still motivate a sound relaxation, but that requires its own construction and justification.

## 28.4 Find useful restricted structure instead of requiring every candidate to fit the first label

The historical notes explicitly distinguish several finite set-system axioms. That is a workable experimental starting point, even though later conclusions overstate what has been established. fileciteturn149file0L147-L175

**P2** enumerates every one of the 256 set families over three labeled elements, allowing unused ground elements. Under the definitions in the probe it identifies 64 greedoids, 16 matroids, and 35 antimatroids. This is a bounded exhaustive classification of those truth tables, not a sample-based inference about arbitrary compilers.

For a positive example, take the edges of a triangle:

```text
a = (r,u),  b = (r,v),  c = (u,v)
```

The empty set and the trees containing root r form:

```text
F = { {}, {a}, {b}, {a,b}, {a,c}, {b,c} }.
```

The family is not hereditary: `{a,c}` is feasible but `{c}` is not. Yet this does not make structural greedy reasoning useless. With weights `(2,1,10)`, starting at a and then adding c gives a maximum-weight basis of score 12. The probe compares greedy with exhaustive basis optimization for 64 signed weight assignments and six explicit tie orders: 384 comparisons.

For contrast, remove `{a,c}` while leaving the other displayed sets. The resulting family remains a greedoid. With the same weights, greedy chooses a then b, scoring 3; the feasible basis `{b,c}` scores 11. This isolates the issue more precisely than saying “order matters.” The unavailable extension after choosing a matters to the objective.

The external theorem condition is identified briefly in EXT-PC-01. The proposed Loom experiment is to bind the complete feasible family, objective, and algorithm requirements; then seek a constructive instance or a decisive counterexample. Once a restricted constructor has a proven correspondence, its instances can reuse that theorem instead of repeating exhaustive enumeration.

**Positive consequence:** the right result may be a valid non-matroid model and a suitable specialized algorithm. Failure of one stronger classification need not mean abandoning algebraic analysis.

## 28.5 Partial evaluation should preserve the mathematical material it cannot yet evaluate

The predecessor does not merely dream of a theorem prover. It contains an evaluator, finite graph-query machinery, and an explicit note that richer symbolic expressions are needed. That supports a specific reconstruction: **residualization** rather than turning unknown computations into placeholder strings. fileciteturn161file0L33-L43

In a pure mathematical-integer miniature:

```text
Known: multiplication of the literals 2 and 3.
Unknown: the value of x and the implementation body of selected operation M.f.

M.f(x) + (2 * 3)
    → M.f(x) + 6
```

The residual still names M.f and its argument. Later knowledge can evaluate or transform it further. Another interpretation’s N.f remains a different selected operation, even if both print as `f`.

This is also an equality lesson. Identical residual terms may support reflexive reasoning under the admitted semantics. Nonidentical residual terms may still compute equal values: `1+1` and `2` provide the simplest example. Therefore residual structural inequality is not automatically semantic disequality.

**P5** preserves argument and operation identities, residualizes the constant subexpression, and compares source and residual evaluations on 21 specified inputs. The miniature has no effects, partial arithmetic, universal proof search, or compiler cache. Those extensions need explicit semantic treatment.

The architectural simplification is to reuse a suitable existing bound semantic term representation when possible. A display string is too lossy; another independent universal IR may be unnecessary. This is a useful bridge from ordinary compile-time computation to richer mathematical search without claiming that the existing Boolean RTL evaluator already proves arbitrary laws.

## 28.6 Private proposals and explicit accepted artifacts let exploration remain ambitious

The source’s proposal to validate a full sequence on a temporary clone is worth preserving positively. It lets the search engine propose transformations that are not accepted merely because they were proposed, and keeps failed experiments away from downstream code generation. fileciteturn157file0L620-L637

A useful research contract has the shape:

```text
Accepted predecessor P
    → private proposed candidate Q
    → check the required relation between P and Q
    → publish Q only on acceptance; otherwise retain P
    → lowering/emission consumes the published object
```

The relation must match the user’s requested observation. A predicate such as “both outputs are integers” or “both graphs are well formed” does not establish equal program behavior. A whole-sequence validator can be sound without proving each speculative intermediate equivalent, provided only the final accepted endpoint is exposed and all tool-safety conditions hold. In other cases, certified individual rewrites may be the simpler design.

**P6** uses complete function tables over eight declared inputs. A deliberately wrong candidate preserves returned values and success/failure status but drops the observable event prefix; the full observation check rejects it. A correct candidate is accepted. An injected failure after private mutation leaves the predecessor unchanged, and the simulated emitter consumes the committed candidate rather than the old root.

This last handoff is not hypothetical busywork: the historical roadmap optimizes a temporary clone and then emits the original graph. It is precisely the sort of disconnect that a small vertical test can expose. fileciteturn158file0L177-L185

The result-contract issue extends beyond compiler side effects. The final TSP example requests an optimum cost and then proposes a heuristic pipeline. Preserving an exact cost function, producing an optimal tour, and returning improving feasible tours are different tasks. An explicit discovery request may deliberately choose among these contracts; an ordinary optimization must not quietly substitute one for another. The historical text is evidence of that design fork, not evidence that it was resolved.

# 29. Lineage and present design implications

## 29.1 What this changes about the GB reading

This predecessor adds an earlier, more concrete origin for mechanisms that GB later describes through the Classifier/ESF/Transformer architecture. The relationship is **conceptual lineage**, not proof of identical repository revisions.

| Pre-GB mechanism | Connection to the GB recovery | What to preserve going forward |
|---|---|---|
| Tactical partition choice and strategic sequence planning | RC-226–RC-228 and RC-233 | Workload distinction without one mandatory algebra |
| Cheap proposal followed by final private validation | GB’s transformation/re-analysis discussions | Actual before/after correspondence and explicit publication |
| Read/write footprints | Session caching and reusable laws | Support-sensitive evidence reuse and refreshing |
| Context-sensitive transformation weights | RC-213 practical complexity | Objective, baseline, workload, and uncertainty |
| One-shot candidate discovery | GB’s generated-code optimization loop | A frontier that can grow after accepted edits |
| Structured symbolic expressions proposed beyond string placeholders | Proof-opportunity and semantic reasoning ambitions | Lossless selected identities, arguments, and contexts |
| Concrete functor-fusion construction | RC-206–RC-207 and pure library discussion | Positive theorem/application example with observation conditions |
| Exact specification to different implementation | RC-214–RC-221 | Result contract and forward derivation, not silent approximation |

The more productive question for original Bertram is now **which of these mechanisms were carried forward, repaired, narrowed, or disconnected**. Merely seeing a renamed module or another completion report will not answer it.

## 29.2 Preserve a common transformation contract before choosing many engines

The sources suggest a simplifying long-term direction. A transformation instance can be described by its subject and predecessor, match/obligation support, proposed change, relevant result relationship, and estimated cost. Different planners can consume that information without each defining a separate notion of truth or rewriting the graph through unrelated ad hoc methods.

This is a proposed interface direction, not a demand for a new universal record or intermediate representation. The current compiler’s existing phase products may already supply much of it. The useful test is whether a concrete handoff loses an identity, dependency, outcome, or obligation needed by its consumer.

One benefit is more precise explanations:

```text
This match was valid for P0.
Edit E produced P1 and changed one of its dependencies.
The match was refreshed and succeeded on P1.
The new candidate met the selected acceptance contract.
Its accepted result was passed to lowering.
```

That account does more work than repeatedly saying “the optimizer is verified.” It also makes a failed refresh an ordinary research result rather than a reason to corrupt the accepted program or declare the whole mathematical idea invalid.

## 29.3 Near-term capture versus later execution

**Capture in design now:** the distinction between stale evidence and a false claim; explicit candidate scope; the required observation/result relation; accepted-artifact handoff; and preservation of identities/context through residualization. These are semantic seams that can be explained without implementing an autonomous research engine.

**Suitable bounded experiments once authorized:** a full-rescan optimizer reference, two interacting transformations with fresh matching, lazy candidate backfill, a finite structure classifier, and one complete source→accepted rewrite→emitted result test. Compare both positive and negative cases. A useful prototype is small because its contract is explicit, not because it hides the unimplemented half behind a successful report.

**Keep later/research-only:** general strategy synthesis, learned proof scheduling, cross-foundation import, trace quotienting for complex graph edits, and arbitrary program equivalence checking. Their absence need not block ordinary compilation. Conversely, the research lane should be free to explore them without being forced into the first tactical optimizer’s representation.

No current gate, frozen R1 result, selected finite-model envelope, numeric policy, or compiler phase is changed by this recovery increment. The intent is to identify questions for the owning design work, not smuggle new implementations into it.

## 29.4 MG / SSG / PSG remain distinct

MG remains the versioned reusable mathematical corpus. SSG remains the pinned session-available mathematical environment. A session working overlay can hold proposed strategies, generated programs, check results, and search frontiers. PSG retains the program’s particular definitions, dependencies, and commitments.

The predecessor’s CompilationContext is evidence of a need for contextual services and temporary knowledge, not a reason to shrink SSG to a verification cache. Established mathematical facts, proposed changes to a program, and occurrence-specific match results have different lifetimes and reuse conditions. A common query API can preserve those distinctions; a common unqualified `true` flag cannot.

## 29.5 The next original-Bertram pass has specific questions

The original **Bertram PDF**, internally “Bertram,” is available and is the next proposed mining subject. Its introductory specification is dated 2025-11-18; that date does not date every later passage. This increment has not performed a fresh full mining of its 358 pages.

The next pass should follow transformation publication into code generation, the transition from PCG to categorical forms, concrete law instantiation and symbolic terms, the fate of read/write support and final validation, and the preservation of exact versus heuristic solver contracts. It should also inspect the reported self-hosting/backend work as distinct historical evidence rather than assuming that today’s surviving backend covers it.

The question is **what became possible in that intermediate generation**, not whether its terminology was always mathematically exact. Newly found mechanisms should strengthen or refine earlier records without erasing their historical source account.

# 30. Source coverage, external comparisons, and recovery leads

## 30.1 Reading coverage

The complete parsed text of all 90 pages was read across the supplied first-page ranges and contiguous Files reads. Rendered pp. 71, 85, 86, and 89 were additionally inspected to confirm the key planner, footprint, and solver-contract passages. This is a full conversation-text mining pass with selective image checks, **not** a line-by-line compilability audit of every repeated Rust body.

| Pages | Main material | How it was treated |
|---|---|---|
| 1–7 | Trait-first debate, mathematical notes, initial refactor plan | Preserve definitions and alternatives; separate citations from imported authority |
| 8–16 | Initial tactical pipeline and strategic scaffolding | Distinguish proposal, displayed API, and test claims |
| 17–34 | First substantial traits, transformations, Navigator, context, and tests | Identify concrete mechanisms and explicit placeholders |
| 35–58 | Revised concatenation and review | Track repeated bodies rather than count independent confirmations |
| 59–75 | Sequence feasibility, extended catalog, functioning planner-shaped code | Trace discovery, selection, application, and limits separately |
| 76–84 | Cheap-screen/final-check proposal and release roadmap | Distinguish new design from already displayed code and status drift |
| 85–86 | Read/write support and contextual weights | Main constructive reconstruction; image checked |
| 87–90 | Semantic chasm and hypothetical TSP substitution | Preserve high-level intent; expose unresolved result-contract choice |

The source is not treated as an exact repository checkout. File paths, line-count banners, and test totals are historical evidence or search pointers. Embedded snippets may omit code or refer to interfaces from another snapshot. No repository commits were reconstructed or compiled.

## 30.2 Exact source and predecessor

- Source PDF: `LOOMCOMPILERSPECIFICATIOINANDPROGRESS.pdf`, 90 pages; SHA-256 `f35baf37e062766d7f821080a69866dc5d4990e2b3d2d08f26f84baf2dac0e8c`.
- Cumulative base: `LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.4.md`, 409,233 bytes; SHA-256 `e2138eec4b29ebfd60e5faff11742a38ac1a4dc47b698a5c401d759416c60aef`.
- Update method: revise the title metadata/navigation, preserve every byte of the previous body beginning `## 0. Authority boundary`, then append §§27–31. RC-001–RC-239 retain their old wording, citations, experiments, qualifications, and cross-references.
- New records: exactly RC-240–RC-271. These include lineage, strengthened interfaces, and experiments; they are not 32 claimed novel algorithms.

## 30.3 Primary external comparisons checked in this increment

These references were checked to clarify specific mechanisms. They are **external comparisons**, not additional contents of the historical PDF and not evidence that Loom imported their results.

**EXT-PC-01 — Abdulaziz, Ammer, Meenakshisundaram, and Rimpapa, _A Formal Analysis of Algorithms for Matroids and Greedoids_, arXiv:2505.19816v2, 29 June 2025.** The paper’s Theorem 4 gives strong exchange as the condition for the stated greedy maximum-weight-basis guarantee with modular weights. Its incremental weak-oracle treatment is relevant to RC-244. It also derives executable graph-algorithm instances. The authors explicitly distinguish their informal runtime analysis from machine-checked correctness. The development was read, not executed or translated here. `https://arxiv.org/html/2505.19816v2` . citeturn453190view0

**EXT-PC-02 — CompCert, `Allocproof` and `Allocation` documentation.** The official development identifies Allocation as a validated translation between its intermediate languages. This supplies a concrete comparison for keeping proposal generation separate from an accepted semantic relation. CompCert’s “RTL” is its compiler IR; it is not Loom’s Relational Temporal Logic. No claim is made that its validator handles Loom transformations. `https://compcert.org/doc/html/compcert.backend.Allocproof.html` . citeturn110056view0

**EXT-PC-03 — The Rust Reference, Traits.** Associated items belong to their traits; implementation bodies can override defaults. This clarifies the historical same-name-subtrait claim in RC-243. No local Rust execution was performed. `https://doc.rust-lang.org/reference/items/traits.html` . citeturn359078view3

**EXT-PC-04 — Shriya Meenakshisundaram, `Introduction-to-Greedoids`.** The referenced repository describes its `.thy` development as Isabelle/HOL postgraduate thesis work. It is a concrete historical research pointer, not an already available Lean-to-Loom library. The repository text was inspected, not built. `https://github.com/25shriya/Introduction-to-Greedoids` . citeturn359078view1

## 30.4 Concrete recovery leads for comparison with original Bertram

| Historical path or interface | What to look for next | Useful positive acceptance case |
|---|---|---|
| `src/greedoid/transformation_greedoid.rs` | Scoped prerequisite facts, structural support, genuine sequence semantics | One edit enables another on the same subject |
| `src/compiler/optimizer/level1.rs` | Candidate regeneration, whole-search limits, accepted endpoint validation | A newly created opportunity is discovered and safely consumed |
| `src/compiler/optimizer/level2.rs` | Backfill and nontrivial verification; deterministic ties | Rejected preferred candidate followed by a checked alternative |
| `src/compiler/transform/mutate.rs` | Roots, embedded references, shared occurrences, atomic replacement | The evaluated/emitted program actually uses the replacement |
| `src/compiler/transform/catalog.rs` | Exact selected operations and conditional rewrite theorems | Real map fusion under an explicit observation contract |
| `src/compiler/value.rs`, `navigator.rs` | Structured residual terms and context-correct equality | Unknown function applications retain distinct arguments |
| `src/compiler/context.rs` | Versioned/support-dependent cache reuse | Unrelated edit retains a fact; relevant edit triggers refresh |
| `src/compiler/instance_resolver.rs`, proposed `proof_generator.rs` | Concrete substitution and checked-model publication | Two same-carrier implementations keep distinct law obligations |
| Proposed `src/codegen/rust/*`, `compile_to_rust` | Actual accepted-artifact handoff and later backend replacement | A distinctive accepted optimization survives to generated code |
| Proposed `src/compiler/comptime.rs` | Evaluation versus specialization versus discovery | Concrete evaluation is not confused with a universal replacement |

These are source-recovery questions, not an instruction to restore obsolete modules. Their concepts can survive through renamed or simplified architecture.

# 31. New independent probes and preservation checks

## 31.1 Probe scope and observed outcomes

Six standalone Python probes were written and executed for this increment. They use only finite enumerations, integer arithmetic, immutable miniature terms, and isolated ordinary data structures. They are not extracted historical code and are not part of current Loom conformance.

| Probe | Declared scope | Observed result |
|---|---|---|
| P1 Selection frontier | Four scored alternatives, two capacity-one groups, three evidence statuses | 20,736 score/status cases and 65,536 latent eligibility completions satisfy the bounds; backfill succeeds |
| P2 Finite structure | All 256 families over three labeled elements; selected three-edge examples | Positive non-matroid greedoid; 384 greedy/basis comparisons; separate greedy counterexample |
| P3 Current-state frontier | Pure integer term `(2+3)*4`; two named regions | Refreshing discovers `20`; one-shot stops at `5*4`; wrong-region fact rejected |
| P4 Commuting edits | Two independent two-step field-update chains | Six valid orders, one endpoint and adjacent-swap class |
| P5 Residual terms | A tiny pure expression evaluator, 21 input values | Partial evaluation preserves selected operation and argument identities and the tested outputs |
| P6 Candidate acceptance | Eight-input function tables plus private/accepted data objects | Full observations distinguish wrong candidate; private failure preserves predecessor; consumer uses accepted candidate |

Some probe code is deliberately a small analogue rather than an implementation of the entire proposal. In particular, P3 uses repeated complete discovery, not an incremental compiler dependency index; P6 uses finite function tables, not a general program-equivalence procedure. P2 does not machine-prove the externally cited theorem. P1’s mathematical argument is confined to independent additive alternatives.

## 31.2 Complete source

Run with Python 3.10 or newer:

```text
python pre_gb_probes.py --output pre_gb_probe_results.json
```

The complete source and observed JSON follow so the cumulative ledger remains self-contained.

<!-- PRE_GB_PROBE_SOURCE_START -->

```python
#!/usr/bin/env python3
"""Independent finite illustrations for the pre-GB recovery ledger.

This is NOT recovered Loom code, a compiler test, or a proof-assistant proof.
Only Python's standard library is used. Every search universe is stated below.
Run: python pre_gb_probes.py --output pre_gb_probe_results.json
"""
from __future__ import annotations

import argparse
import itertools
import json
from collections import Counter, deque
from dataclasses import dataclass
from pathlib import Path
from typing import Callable, Mapping


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def subsets(n: int) -> range:
    return range(1 << n)


def members(mask: int, n: int) -> list[int]:
    return [i for i in range(n) if mask & (1 << i)]


def gain(mask: int, weights: tuple[int, ...]) -> int:
    return sum(weights[i] for i in members(mask, len(weights)))


def partition_optimum(weights: tuple[int, ...], eligible: tuple[bool, ...]) -> int:
    """Brute force, two independent capacity-one buckets: {0,1}, {2,3}."""
    scores = [0]
    for mask in subsets(4):
        selected = members(mask, 4)
        if any(not eligible[i] for i in selected):
            continue
        if (mask & 3).bit_count() > 1 or ((mask >> 2) & 3).bit_count() > 1:
            continue
        scores.append(gain(mask, weights))
    return max(scores)


def selection_frontier() -> dict:
    # Fixed exact integer scores, not claimed runtime speedups.
    # G = eligibility established; B = ineligible established; U = unresolved.
    evaluations = completions = 0
    for weights in itertools.product((-1, 0, 2, 5), repeat=4):
        for status in itertools.product('GBU', repeat=4):
            lower = sum(max([0] + [weights[i] for i in block if status[i] == 'G'])
                        for block in ((0, 1), (2, 3)))
            upper = sum(max([0] + [weights[i] for i in block if status[i] != 'B'])
                        for block in ((0, 1), (2, 3)))
            evaluations += 1
            unknown = [i for i, s in enumerate(status) if s == 'U']
            for truth in itertools.product((False, True), repeat=len(unknown)):
                eligible = [s == 'G' for s in status]
                for i, flag in zip(unknown, truth):
                    eligible[i] = flag
                optimum = partition_optimum(weights, tuple(eligible))
                require(lower <= optimum <= upper, 'invalid eligibility frontier')
                completions += 1
    # Highest-ranked failure should not suppress the next checked alternative.
    candidates = [('bad_A', 12, 'B'), ('good_A', 8, 'G')]
    queried = []
    winner = None
    for name, score, status in sorted(candidates, key=lambda c: (-c[1], c[0])):
        queried.append(name)
        if status == 'G':
            winner = name
            break
    require(winner == 'good_A', 'backfill failed')
    return dict(status_score_cases=evaluations, latent_validity_completions=completions,
                all_bounds_hold=True, backfill_queries=queried, backfill_winner=winner,
                example=dict(bucket_A_checked=8, bucket_B_checked=4,
                             bucket_B_unresolved=10, lower=12, upper=18),
                limitation='two independent buckets, capacity one, fixed exact scores')


def family_properties(family: frozenset[int], n: int) -> dict[str, bool]:
    empty = 0 in family
    accessible = empty and all(
        x == 0 or any(x & (1 << i) and (x ^ (1 << i)) in family for i in range(n))
        for x in family)
    hereditary = empty and all(
        y in family for x in family for y in subsets(n) if y & x == y)
    augmentation = empty and all(
        any(not (a & (1 << i)) and b & (1 << i) and (a | (1 << i)) in family
            for i in range(n))
        for a in family for b in family if a.bit_count() < b.bit_count())
    union_closed = empty and all((a | b) in family for a in family for b in family)
    return dict(accessible=accessible, hereditary=hereditary, augmentation=augmentation,
                greedoid=accessible and augmentation,
                matroid=hereditary and augmentation,
                antimatroid=accessible and union_closed)


def greedy_basis(family: frozenset[int], weights: tuple[int, ...],
                 order: tuple[int, ...]) -> int:
    current = 0
    while True:
        possible = [i for i in order if not current & (1 << i)
                    and (current | (1 << i)) in family]
        if not possible:
            return current
        best = max(possible, key=lambda i: weights[i])  # first tie in explicit order
        current |= 1 << best


def finite_structures() -> dict:
    # All 256 set families on three labeled elements; unused elements permitted.
    census = Counter()
    for family_bits in range(1 << (1 << 3)):
        family = frozenset(x for x in subsets(3) if family_bits & (1 << x))
        census.update(k for k, v in family_properties(family, 3).items() if v)
    # a=(r,u), b=(r,v), c=(u,v): rooted trees containing r in a triangle.
    rooted = frozenset((0, 1, 2, 3, 5, 6))
    # Delete {a,c}; this remains a greedoid but generic greedy can fail.
    restricted = frozenset((0, 1, 2, 3, 6))
    require(family_properties(rooted, 3)['greedoid'], 'rooted family not a greedoid')
    require(not family_properties(rooted, 3)['matroid'], 'rooted family unexpectedly hereditary')
    require(family_properties(restricted, 3)['greedoid'], 'restricted family not a greedoid')
    comparisons = 0
    bases = [x for x in rooted if not any(x != y and x & y == x for y in rooted)]
    for weights in itertools.product((-2, 0, 1, 4), repeat=3):
        optimum = max(gain(x, weights) for x in bases)
        for order in itertools.permutations(range(3)):
            require(gain(greedy_basis(rooted, weights, order), weights) == optimum,
                    'rooted greedy does not match basis optimum')
            comparisons += 1
    weights = (2, 1, 10)
    bad = greedy_basis(restricted, weights, (0, 1, 2))
    bad_bases = [x for x in restricted if not any(x != y and x & y == x for y in restricted)]
    require(gain(bad, weights) == 3 and max(gain(x, weights) for x in bad_bases) == 11,
            'missing greedoid counterexample')
    # An arbitrary conflict-free family need not have augmentation.
    conflicts = frozenset((0, 1, 2, 4, 6))  # a conflicts with both b,c; b and c coexist
    require(not family_properties(conflicts, 3)['augmentation'], 'conflict counterexample failed')
    return dict(families_examined=256, census=dict(sorted(census.items())),
                rooted_family_masks=sorted(rooted), rooted_weight_order_comparisons=comparisons,
                rooted_greedy_matches_brute_force=True,
                counterexample=dict(family_masks=sorted(restricted), weights=list(weights),
                                    greedy_basis=members(bad, 3), greedy_score=3, optimum=11),
                limitation='finite three-element illustrations, not arbitrary transformation families')


# A tiny pure integer expression language used ONLY in these probes.
@dataclass(frozen=True)
class Const:
    value: int

@dataclass(frozen=True)
class Var:
    name: str

@dataclass(frozen=True)
class Call:
    operation: str  # exact selected operation identity in this miniature
    arguments: tuple[Term, ...]

Term = Const | Var | Call
OPS: dict[str, Callable[..., int]] = {
    'Z.add': lambda a, b: a + b,
    'Z.mul': lambda a, b: a * b,
    'M.f': lambda a: a * a + 1,
    'N.f': lambda a: a * a + 2,
}


def evaluate(term: Term, env: Mapping[str, int]) -> int:
    if isinstance(term, Const):
        return term.value
    if isinstance(term, Var):
        return env[term.name]
    return OPS[term.operation](*(evaluate(a, env) for a in term.arguments))


def term_at(term: Term, path: tuple[int, ...]) -> Term:
    current = term
    for index in path:
        require(isinstance(current, Call), 'path leaves expression')
        current = current.arguments[index]
    return current


def replace_at(term: Term, path: tuple[int, ...], replacement: Term) -> Term:
    if not path:
        return replacement
    require(isinstance(term, Call), 'replacement path leaves expression')
    args = list(term.arguments)
    args[path[0]] = replace_at(args[path[0]], path[1:], replacement)
    return Call(term.operation, tuple(args))


def foldable_paths(term: Term, path: tuple[int, ...] = ()) -> list[tuple[int, ...]]:
    if not isinstance(term, Call):
        return []
    found = [path] if term.operation in ('Z.add', 'Z.mul') and all(
        isinstance(a, Const) for a in term.arguments) else []
    for i, arg in enumerate(term.arguments):
        found.extend(foldable_paths(arg, path + (i,)))
    return found


def current_state_frontier() -> dict:
    original = Call('Z.mul', (Call('Z.add', (Const(2), Const(3))), Const(4)))
    initial = foldable_paths(original)
    require(initial == [(0,)], 'unexpected initial opportunities')
    once = original
    for path in initial:
        once = replace_at(once, path, Const(evaluate(term_at(once, path), {})))
    require(once == Call('Z.mul', (Const(5), Const(4))), 'one shot example failed')
    current = original
    history = []
    for _ in range(3):
        sites = foldable_paths(current)
        if not sites:
            break
        path = sites[0]
        history.append(list(path))
        current = replace_at(current, path, Const(evaluate(term_at(current, path), {})))
    require(current == Const(20), 'regeneration failed')
    require(evaluate(original, {}) == evaluate(current, {}), 'meaning changed')
    # Facts about another region do not discharge this region's requirement.
    facts = {('R1', 'constant_result')}
    require(('R2', 'constant_result') not in facts, 'scope lost')
    # A stale support reference is not a proof that refreshing the match is invalid.
    old_read, edit_write = {'inner-result'}, {'inner-result'}
    require(bool(old_read & edit_write), 'historical read/write rejection not triggered')
    return dict(initial_sites=[list(p) for p in initial], one_shot=repr(once),
                refreshed_result=20, applied_paths=history,
                read_after_write_refresh_can_enable=True, wrong_region_fact_rejected=True,
                limitation='pure mathematical integers in the miniature, not current Loom integer semantics')


@dataclass(frozen=True)
class Edit:
    name: str
    field: str
    operation: Callable[[int], int]
    requires: frozenset[str] = frozenset()


def commuting_edits() -> dict:
    edits = {
        'A1': Edit('A1', 'a', lambda x: x + 1),
        'A2': Edit('A2', 'a', lambda x: x * 2, frozenset(('A1',))),
        'B1': Edit('B1', 'b', lambda x: x + 3),
        'B2': Edit('B2', 'b', lambda x: x * 4, frozenset(('B1',))),
    }
    legal = []
    final = set()
    for order in itertools.permutations(edits):
        done = set()
        state = {'a': 0, 'b': 0}
        for name in order:
            e = edits[name]
            if not e.requires <= done:
                break
            state[e.field] = e.operation(state[e.field])
            done.add(name)
        else:
            legal.append(order)
            final.add(tuple(sorted(state.items())))
    require(len(legal) == 6 and len(final) == 1, 'independent chain result mismatch')
    # Connect all valid traces by adjacent swaps of independent edits.
    legal_set = set(legal)
    reached = {legal[0]}
    queue = deque([legal[0]])
    while queue:
        order = queue.popleft()
        for i in range(len(order) - 1):
            if edits[order[i]].field == edits[order[i + 1]].field:
                continue
            swapped = list(order)
            swapped[i], swapped[i + 1] = swapped[i + 1], swapped[i]
            neighbor = tuple(swapped)
            if neighbor in legal_set and neighbor not in reached:
                reached.add(neighbor)
                queue.append(neighbor)
    require(len(reached) == 6, 'trace quotient disconnected')
    return dict(permutations_examined=24, legal_orders=6,
                classes_under_independent_adjacent_swaps=1,
                final_state=dict(next(iter(final))),
                limitation='pure disjoint-field updates, no aliasing, effects, or generated identifiers')


def residualize(term: Term, env: Mapping[str, int], known_ops: frozenset[str]) -> Term:
    if isinstance(term, Const):
        return term
    if isinstance(term, Var):
        return Const(env[term.name]) if term.name in env else term
    args = tuple(residualize(a, env, known_ops) for a in term.arguments)
    if term.operation in known_ops and all(isinstance(a, Const) for a in args):
        return Const(OPS[term.operation](*(a.value for a in args)))
    return Call(term.operation, args)


def residual_terms() -> dict:
    source = Call('Z.add', (Call('M.f', (Var('x'),)),
                            Call('Z.mul', (Const(2), Const(3)))))
    residual = residualize(source, {}, frozenset(('Z.add', 'Z.mul')))
    require(residual == Call('Z.add', (Call('M.f', (Var('x'),)), Const(6))), 'bad residual')
    left = residualize(Call('M.f', (Const(1),)), {}, frozenset())
    right = residualize(Call('M.f', (Const(2),)), {}, frozenset())
    other_model = residualize(Call('N.f', (Const(1),)), {}, frozenset())
    require(left != right and left != other_model, 'symbolic identity collapsed')
    checks = 0
    for x in range(-10, 11):
        require(evaluate(source, {'x': x}) == evaluate(residual, {'x': x}), 'residual mismatch')
        checks += 1
    # Structural inequality is NOT a proof of different values.
    require(Call('Z.add', (Const(1), Const(1))) != Const(2), 'structure test invalid')
    require(evaluate(Call('Z.add', (Const(1), Const(1))), {}) == 2, 'extensional test invalid')
    return dict(residual=repr(residual), concrete_comparisons=checks,
                argument_and_operation_identities_retained=True,
                unequal_terms_not_treated_as_semantic_disequality=True,
                limitation='finite evaluations support the example; no universal proof search implemented')


def endpoint_validation() -> dict:
    # Finite function tables: full declared input domain {0,...,7}.
    # Observations include value, status and event trace, not value alone.
    def source(x: int) -> tuple[int | None, str, tuple[str, ...]]:
        if x >= 4:
            return (None, 'DeclaredFailure', ('start',))
        return (2 * x, 'Success', ('start', 'done'))
    def wrong(x: int) -> tuple[int | None, str, tuple[str, ...]]:
        value, status, _ = source(x)
        return (value, status, ())
    def candidate(x: int) -> tuple[int | None, str, tuple[str, ...]]:
        return ((x + x, 'Success', ('start', 'done')) if x < 4 else
                (None, 'DeclaredFailure', ('start',)))
    domain = range(8)
    require(all(source(x)[:2] == wrong(x)[:2] for x in domain), 'bad negative control')
    require(any(source(x) != wrong(x) for x in domain), 'trace mismatch not detected')
    require(all(source(x) == candidate(x) for x in domain), 'correct candidate rejected')
    # Private candidate mutation followed by failure leaves accepted state intact.
    accepted = {'root': 'source', 'payload': [1, 2, 3]}
    before = json.dumps(accepted, sort_keys=True)
    private = {'root': accepted['root'], 'payload': list(accepted['payload'])}
    try:
        private['payload'].append(99)
        private['root'] = 'failed_candidate'
        raise ValueError('injected validation failure')
    except ValueError:
        pass
    require(json.dumps(accepted, sort_keys=True) == before, 'rollback isolation failed')
    # Commit the validated object, then make the consumer use that very object.
    committed = dict(accepted, root='accepted_candidate')
    emitted_root = committed['root']
    require(emitted_root == 'accepted_candidate', 'consumer used stale predecessor')
    return dict(domain_size=8, value_only_negative_control_would_pass=True,
                full_observation_checker_rejects_wrong=True,
                full_observation_checker_accepts_correct=True,
                interrupted_private_edit_preserves_predecessor=True,
                emitted_root=emitted_root,
                limitation='finite tables and isolated data copies, not a general translation validator')


def run() -> dict:
    return {
        'kind': 'independent finite illustrations, not historical Loom execution',
        'status': 'PASS',
        'probes': {
            'selection_frontier': selection_frontier(),
            'finite_structures': finite_structures(),
            'current_state_frontier': current_state_frontier(),
            'commuting_edits': commuting_edits(),
            'residual_terms': residual_terms(),
            'endpoint_validation': endpoint_validation(),
        },
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    result = run()
    text = json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True) + '\n'
    if args.output:
        args.output.write_text(text, encoding='utf-8')
    print(text, end='')


if __name__ == '__main__':
    main()
```
<!-- PRE_GB_PROBE_SOURCE_END -->

## 31.3 Observed result

```json
{
  "kind": "independent finite illustrations, not historical Loom execution",
  "probes": {
    "commuting_edits": {
      "classes_under_independent_adjacent_swaps": 1,
      "final_state": {
        "a": 2,
        "b": 12
      },
      "legal_orders": 6,
      "limitation": "pure disjoint-field updates, no aliasing, effects, or generated identifiers",
      "permutations_examined": 24
    },
    "current_state_frontier": {
      "applied_paths": [
        [
          0
        ],
        []
      ],
      "initial_sites": [
        [
          0
        ]
      ],
      "limitation": "pure mathematical integers in the miniature, not current Loom integer semantics",
      "one_shot": "Call(operation='Z.mul', arguments=(Const(value=5), Const(value=4)))",
      "read_after_write_refresh_can_enable": true,
      "refreshed_result": 20,
      "wrong_region_fact_rejected": true
    },
    "endpoint_validation": {
      "domain_size": 8,
      "emitted_root": "accepted_candidate",
      "full_observation_checker_accepts_correct": true,
      "full_observation_checker_rejects_wrong": true,
      "interrupted_private_edit_preserves_predecessor": true,
      "limitation": "finite tables and isolated data copies, not a general translation validator",
      "value_only_negative_control_would_pass": true
    },
    "finite_structures": {
      "census": {
        "accessible": 82,
        "antimatroid": 35,
        "augmentation": 64,
        "greedoid": 64,
        "hereditary": 19,
        "matroid": 16
      },
      "counterexample": {
        "family_masks": [
          0,
          1,
          2,
          3,
          6
        ],
        "greedy_basis": [
          0,
          1
        ],
        "greedy_score": 3,
        "optimum": 11,
        "weights": [
          2,
          1,
          10
        ]
      },
      "families_examined": 256,
      "limitation": "finite three-element illustrations, not arbitrary transformation families",
      "rooted_family_masks": [
        0,
        1,
        2,
        3,
        5,
        6
      ],
      "rooted_greedy_matches_brute_force": true,
      "rooted_weight_order_comparisons": 384
    },
    "residual_terms": {
      "argument_and_operation_identities_retained": true,
      "concrete_comparisons": 21,
      "limitation": "finite evaluations support the example; no universal proof search implemented",
      "residual": "Call(operation='Z.add', arguments=(Call(operation='M.f', arguments=(Var(name='x'),)), Const(value=6)))",
      "unequal_terms_not_treated_as_semantic_disequality": true
    },
    "selection_frontier": {
      "all_bounds_hold": true,
      "backfill_queries": [
        "bad_A",
        "good_A"
      ],
      "backfill_winner": "good_A",
      "example": {
        "bucket_A_checked": 8,
        "bucket_B_checked": 4,
        "bucket_B_unresolved": 10,
        "lower": 12,
        "upper": 18
      },
      "latent_validity_completions": 65536,
      "limitation": "two independent buckets, capacity one, fixed exact scores",
      "status_score_cases": 20736
    }
  },
  "status": "PASS"
}
```

## 31.4 Preservation and reproduction record

The base file was checked by SHA-256 before construction. Its complete body beginning `## 0. Authority boundary` is preserved byte-for-byte, with 407,248 bytes and SHA-256 `e6224b0f379bcdb37414ce1db7bd215320ed7db167533eaadb24b9c42a4d240a`. Only the opening metadata/navigation changes before that body. The new material is appended after its end.

The new detailed headings are exactly RC-240 through RC-271, in order, with all seven per-record fields present. The Python source above is byte-identical to the separately supplied script. Two executions produced byte-identical result JSON; all six probes returned their expected results. New Markdown fences were checked for pairing. These checks establish artifact preservation and the declared miniature results—not mathematical completeness of all recovered proposals.

- Probe source SHA-256: `c28fda2563a2334d466c4a377736c4be9a75cfd8dd5316dca8140c47f4d09558`.
- Probe results SHA-256: `60bc5b9a576543acc8073feea8cdda4828e2a0f98881600eabff70682c311b06`.
- Execution environment: Python `3.13.5`; standard library only.
- Historical Loom, Lean, Isabelle, and Rust programs were not executed in this increment.
- Companion archive: `LOOM_PRE_GB_RECOVERY_PROBES.zip`, containing the standalone probe, results, usage notes, and a validation receipt. The cumulative ledger remains the primary artifact.

**Next source:** original Bertram. Follow the fate of the recovered interfaces through the later pipeline and categorical transition, without treating repeated completion reports as independent execution evidence.
