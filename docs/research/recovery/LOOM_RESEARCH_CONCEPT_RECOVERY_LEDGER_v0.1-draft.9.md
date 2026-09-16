# LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER

**Version:** 0.1-draft.9  
**Date:** 2026-09-12  
**Predecessor:** `LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.8.md`, SHA-256 `d2101648b531ae6ecf59995b5b4f9746ac7ec13be33e1af13e89f13312ef0825`.  
**Recovery sources:** All preserved Draft8 sources; this increment examines three historical conversations and the supplied *Weaving Memory* research report, prioritizing the Lean transpiler and memory-management implications.  
**Record inventory:** 502 distinct RC identities: 454 preserved; 48 added or strengthened records, RC-455–RC-502.  
**Status:** HISTORICAL RESEARCH RECOVERY AND PROPOSED DESIGN RECONSTRUCTION — not implementation, specification adoption, accepted compiler evidence or release authority.

## Read this revision

Start at **§56** for this increment’s source/authority boundary; **§58** for the Lean import architecture; **§59** for constructive examples; **§60** for memory-management implications; and **§61** for experiment priorities. **§57** contains 48 detailed records. **§62** is the primary-source verification register; **§63** records the 24 miniature controls and their limits.

The entire Draft8 body from its authority-boundary heading onward is preserved exactly below, including 454 earlier records and their historical statuses. This successor replaces only the entry frontmatter and appends §§56–63. The focused companion contains just the new increment. LM-S and LM-E source keys are local to that increment and do not reinterpret prior source references.

---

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


# 32. Bertram / Reginald / Jenkins concurrent-era increment

## 32.1 Main result and scope

**The most valuable recovered programme is not one universal mathematical optimizer. It is a family of exact interfaces through which partial computations, structural recognizers, explicit algorithms, reformulations, and experiments can cooperate.** The sources contain real mechanisms for that programme, alongside repeated promotion of proxy measurements, names, and incomplete bridges into much stronger claims.

This increment adds **80 records, RC-272–RC-351**. They include strengthened earlier ideas, source-recovery leads, concrete displayed defects, negative controls, and new restricted reconstructions. They are not 80 independent inventions. Earlier records are preserved rather than retrospectively rewritten.

The supplied R1 CORE9 review is context only. Its sufficient-boundary, persistent-annotation, finite-abstraction, pseudometric and enclosure probes were not rerun here or counted as newly mined historical findings. The present pass produced its own 12 small reference probes.

No current specification, ADR selection, compiler source, release profile, evidence policy, F01–F05 envelope, frozen R1/W1 contract or owner decision is changed. Present design suggestions identify possible receiving boundaries, not new prerequisites for Foundation or W2. AOT remains a distinct recovery destination. Historical floating-point implementations do not change the intended Loom numeric foundation.

## 32.2 What was read, and what was not audited

All **642 PDF pages** were text-indexed. The substantive post-onboarding conversation was read through Files in contiguous ranges: **Bertram 160–358, Reginald 97–204, Jenkins 14–80**, with shared opening specifications and Jenkins 9–13 also consulted. The extensive early Bertram/Reginald code/specification concatenations were compared for overlap and inspected selectively, not audited line-by-line as compilable source.

This is a cross-conversation design and mechanism mining pass. It is **not** a full code-recovery inventory, a reconstruction of every original file, a rerun of historical Rust/Loom/Lean/SMT systems, or a source audit of today’s repository. A declaration that all code was supplied cannot repair text omitted by the PDF or establish that a displayed snapshot compiled.

Selected page images were inspected at B307, R165 and J27 through Files, and native renders were checked for source openings plus B339, J48 and J62. Those checks helped disambiguate dense mathematical notation and code. No OCR was used. Footer timestamps were not used to date the entire underlying conversation.

A local overlap diagnostic normalized text and compared sampled 15-token shingles (stride five). About **99.2%** of sampled shingles in Bertram 1–159 occur somewhere in Reginald. The corresponding fraction for Bertram 281–358 is about **2.9%**. These are retrieval diagnostics, not byte-identity proofs or measures of independent evidence. They explain why the long shared beginning should not consume three separate novelty counts. The raw diagnostic is retained in `page_overlap.json`.

## 32.3 Source roles and representative unique contributions

| Branch | Shared material | Distinctive material recovered in this pass |
|---|---|---|
| Bertram, 358 pages | Phase-16.5 documents and large source concatenations shared with Reginald | ALP/exporter lineage; categorical/pointwise representation gap; footprint revisions; SSG meaning drift; broad solver-transfer taxonomy; owner correction of the blackboard’s actual workload |
| Reginald, 204 pages | Same initial audit subject and many forwarded reports | Detailed ABI and closure trade-offs; revised diagnosis after inspecting the real call signature; explicit-mode reversal; self-hosting/FFI and snapshot-access proposals |
| Jenkins, 80 pages | Revised consolidated specification and forwarded late designs | Guided BMC/CEGAR code; quantitative confidence/proxy problems; directed inequalities; contextual weight construction; detailed MAE-to-emission plan; final trampoline report |

A title or signature does not fix authorship of nested text. The files contain user-authored intent, user-pasted assistant reports, and replies that impersonate other project roles. The outer turn and quoted origin must both be recorded. A historical assistant signing “approved” or “proven” does not supply present owner adoption.

## 32.4 The strongest immediate capture priorities

| Capability | Main records | Next appropriate action |
|---|---|---|
| In-process information contributions and sequential switching | RC-273–274, RC-307, RC-331 | Preserve the owner’s workload and choose one real producer→consumer experiment |
| Explicit relation modes, direct structural fits and restricted methods | RC-308–314, RC-346 | Keep checking, computing and enumerating separate capabilities; do not require universal inversion |
| Exact structural representation and independent validation | RC-284–287, RC-296–302, RC-332–334 | Carry these counterexamples into the relevant bridge/checker contract when selected |
| Contextual alternatives rather than premature scalar winners | RC-311–312, RC-316–319 | Retain declared objectives, conditional bounds and usable alternatives; compare actual costs |
| Concrete semantic executor beneath research proxies | RC-274, RC-317–340, RC-344 | Inspect the actual interpreter/metric producer before promoting experiment results |
| Callable/ABI/self-hosting continuity | RC-275–295, RC-303 | Recover exact source and vertical tests separately from current frozen implementation work |
| Precise mathematics and selective use of outside results | RC-320–326, RC-335–336 | Develop restricted positive models; retain scope of external theorems |

These fit the existing nine capability families. No tenth grand architecture is needed.

# 33. Detailed concurrent-era recovery records

Source abbreviations: **B** = the supplied 358-page Bertram PDF; **R** = the supplied 204-page Reginald PDF; **J** = the supplied 80-page Jenkins PDF. Page numbers are one-based PDF pages. Every “productive reconstruction” below is the present reviewer’s assessment or proposal, not an assertion that the historical source implemented it.

### RC-272 — Concurrent branches are a lineage network, not independent corroboration
**Source:** B pp. 1–159, 160–172, 245–246; R pp. 1–96, 97–110, 158–162; J pp. 1–13, 27–30, 79–80.  
**Historical evidence class:** SHARED DOCUMENT/CODE PASTES + CROSS-QUOTED REVIEWS.  
**Disposition:** RECOVER-PRINCIPLE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for all subsequent recovery.

**Source account.** Bertram and Reginald begin with closely overlapping specification/code material. Later user prompts copy questions, reports, and other named reviewers’ replies between branches; Jenkins includes both a revised specification and later cross-branch exchanges.

**Productive reconstruction.** Track a mechanism and its successive states: proposed, pasted, reportedly tested, challenged, revised, and still missing. A repeated report can identify a propagation path without adding another execution witness.

**Boundary.** The three files are not three independent confirmations. Page count, print date, persona signature, and growing test totals do not establish chronological order or which code actually ran.

**Related:** RC-109, RC-271.

### RC-273 — The owner explicitly wanted sequential in-process information exchange
**Source:** B pp. 349–352; J pp. 76–77.  
**Historical evidence class:** EXPLICIT USER CLARIFICATION + PASTED HANDOFF.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGHEST design-capture priority.

**Source account.** The user rejects the implemented picture of solutions posted simultaneously to several representations. The intended mechanism extracts metrics during A, decides when to switch, translates useful information to B, and initially keeps execution sequential for tractability.

**Productive reconstruction.** Preserve an interruptible or stepped experiment, an explicit observation, a decision, and a typed transfer into the next method. Discovery of useful components and learning how to compose them are separable workloads with feedback between them.

**Boundary.** This is not an instruction to make every compiler pass concurrent, a theorem that information-theoretic control is superior, or a prohibition on all future parallelism. It is a concrete statement of the requested research workload.

**Related:** RC-046–048, RC-148–158, RC-229–234.

### RC-274 — A quality multiplier is not an executed solver improvement
**Source:** B pp. 348–350; J pp. 76–77.  
**Historical evidence class:** REPORTED IMPLEMENTATION SELF-ASSESSMENT + USER CORRECTION.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** HIGHEST for LoomLab executor recovery.

**Source account.** The handoff identifies fixed MetricTSP/EuclideanTSP quality multipliers of 1.1 and 1.2, solution posting, and stats tracking as what was implemented, then contrasts this with the user’s intended metric-driven sequential computation.

**Productive reconstruction.** Before measuring discovery, require a concrete action to transform an actual candidate or research state; recompute the promised quantity from that result through an independent reference where feasible. Keep surrogate-only experiments explicitly surrogate-only.

**Boundary.** The report is evidence about its displayed snapshot, not proof that every later executor retained the shortcut. A calibrated predictive model can be useful, but multiplying its quality field cannot certify an improved tour.

**Related:** RC-027, RC-054–055, RC-158, RC-268.

### RC-275 — Preserve reported progress at its actual bootstrap rung
**Source:** B pp. 173–184, 281–283; R pp. 135–146, 195–204; J pp. 79–80.  
**Historical evidence class:** PASTED FRONTEND/BACKEND PLANS + REPORTED TESTS.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for compiler-recovery lane.

**Source account.** Tokenization, parsing the compiler’s own source, elaboration through FFI, compiling small programs, generating native code, and stage-one/stage-two equality are repeatedly grouped under self-hosting. Later Jenkins reports completed trampoline tests after earlier documents had deferred them.

**Productive reconstruction.** Retain separate milestone evidence and the exact producer/backend involved. A later source search should recover successful executable handoffs rather than only larger front-end input counts.

**Boundary.** Parsing compiler source is useful but not self-compilation. Byte-identical bootstrap output is also not, by itself, a proof of compiler correctness. The final trampoline report is a source lead, not exact recovered implementation.

**Related:** RC-050, RC-112–118, RC-271.

### RC-276 — Keep AOT and Rust-emission recovery distinct from JIT availability
**Source:** B pp. 160–184, 280–283; R pp. 195–204; J pp. 9, 75, 79–80.  
**Historical evidence class:** CONFLICTING STATUS REPORTS + BACKEND/FFI PLANS.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for downstream recovery; no gate change.

**Source account.** Opening documentation advertises JIT, AOT and Rust backends. Later passages identify missing or stubbed paths and then report successful binary builds. The self-hosting plan separates black-box backend FFI from subsequent Loom-side IR generation.

**Productive reconstruction.** Recover each backend’s source, linkage, runtime requirements, callable ABI and source-to-output test independently. Preserve the native/AOT destination even where this snapshot’s usable route is JIT or Rust-assisted.

**Boundary.** A file named aot_backend, a large executable, or a common graph diagram is not proof of the complete AOT route. Current downstream authorization cannot be inferred from a historical build report.

**Related:** RC-112–118, RC-264, RC-270.

### RC-277 — Historical evaluation-order statements are evidence for the open design decision
**Source:** B pp. 4, 247–249; R pp. 3, 194–195; J pp. 3, 79.  
**Historical evidence class:** PASTED SPECIFICATION + LATER SYNTAX DISCUSSION.  
**Disposition:** RECOVER-PRINCIPLE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for application-order ADR lineage.

**Source account.** The shared old specification explicitly states left-to-right argument evaluation. Later discussion mixes infix associativity, absent precedence, diagrammatic composition, and evaluation order under one terminology.

**Productive reconstruction.** Attach this historical commitment to the current application-order decision as provenance. Separate parse-tree grouping, operator binding, evaluation of callee/captures/arguments, and composition convention; check each against the chosen semantics.

**Boundary.** The old statement does not settle all later source forms or adopt a new current rule. Nor does mathematical notation force one execution order. Historical alternatives must not be silently blended into a new contract.

**Related:** RC-049, RC-268.

### RC-278 — Declaration, body generation and finalization are separate responsibilities
**Source:** B pp. 245–246; R pp. 158–162; J pp. 27–30.  
**Historical evidence class:** PASTED COMPILATION ROUTINE + REPORTED FAILURE/FIX.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH for exact source follow-through.

**Source account.** The revised backend collects closure dependencies, declares functions, defines bodies, and finalizes once, removing recursive on-demand compilation during finalization.

**Productive reconstruction.** Preserve dependency completeness and declaration-before-use. A useful recovery test covers mutually referring callable bodies, repeated references, missing targets and one final publication.

**Boundary.** Three loops are not automatically three mandatory language phases. Combining traversals is optional only if the same declaration and identity requirements remain established. No current phase removal is implied.

**Related:** RC-046, RC-264.

### RC-279 — Finding a closure target does not establish its calling convention
**Source:** B pp. 245–246; R pp. 158–162, 177–180; J pp. 27–30.  
**Historical evidence class:** CONCRETE FAILURE TRACE + PROPOSED ADAPTERS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** A curry closure stores a target ID not included in dependency collection. Adding the missing target alone is insufficient: the shown primitive expects one Pair argument while the trampoline supplies separate environment and argument words. A later diagnosis is corrected after inspecting the actual signature.

**Productive reconstruction.** Bind a callable target to its exact argument/result/environment convention. Materialize a suitable adapter or another checked calling route; test the actual marshalling, not only successful target lookup.

**Boundary.** NodeId, module FuncId and machine address are not interchangeable. An adapter per callable shape need not be generated on every runtime invocation; source inspection must determine actual placement.

**Related:** RC-046, RC-264.

### RC-280 — Logical callable identity and executable entry address are complementary
**Source:** B pp. 245–246; R pp. 158–165; J pp. 27–30.  
**Historical evidence class:** ALTERNATIVE CLOSURE-DESIGN DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH design-capture; implementation separately selected.

**Source account.** The discussion treats direct function pointers as incompatible with serialization or introspection and logical node IDs as the only safe alternative.

**Productive reconstruction.** A runtime callable can carry an executable entry while metadata retains a stable logical identity. Persistence can serialize the logical reference and reconstruct executable addresses under a checked loading contract.

**Boundary.** Neither pointer stripping nor an arena-local NodeId is a persistence format. This is an architectural option, not a proposal to preserve raw addresses across processes or redesign the frozen callable substrate now.

**Related:** RC-084, RC-116, RC-270.

### RC-281 — Flat versus linked capture environments is a representation choice
**Source:** B pp. 209–223; R pp. 147–165; J pp. 27–30.  
**Historical evidence class:** ALTERNATING ARCHITECTURAL RULINGS + MEMORY EXAMPLES.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for closure explanation; source readiness unassessed.

**Source account.** The branches alternate between flat captures and linked chains, justifying choices through purity, sharing, allocation count, or locality. They sometimes treat copying every value as the categorical meaning of fanout.

**Productive reconstruction.** Compare lookup depth, retained-environment lifetime, allocations, ownership, capture selection and sharing on real workloads. Preserve exact capture maps independently of whichever representation realizes them.

**Boundary.** Sharing immutable storage is not itself an observable semantic effect; copying storage does not establish permission to duplicate a linear value. No single representation follows from the categorical name.

**Related:** RC-080, RC-091–096.

### RC-282 — Separate code caching from evaluation-result caching
**Source:** B pp. 197–208, 229–233; R pp. 147–165.  
**Historical evidence class:** PASTED CACHE PLANS + REUSE DISCUSSION.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** Compilation caching by node/operation is discussed alongside caching emitted SSA values or runtime results. The same node can be evaluated under different arguments, environments, scopes or blocks.

**Productive reconstruction.** A compiled-code cache binds semantic specialization and ABI. An emitted-value cache also needs the relevant inputs and dominance context. A semantic-result cache needs its exact mathematical subject and validity support.

**Boundary.** Using an already declared function is not equivalent to reusing a previous call result. Reference counts and physical sharing do not establish that a semantic expression is dead or that an SSA value dominates another use.

**Related:** RC-080, RC-192–195, RC-262.

### RC-283 — Phase monotonicity is valuable; representation labels alone are insufficient
**Source:** B pp. 233–240; J pp. 6–8, 27–30; R pp. 97–110.  
**Historical evidence class:** PASTED PHASE ENUM + BACKEND GUARDS + REFACTOR DISCUSSION.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The historical graph gains Surface/Categorical/Optimized/Codegen labels and transition guards. Discussion oscillates between adding an LCG and eliminating it in favor of one graph with phase flags.

**Productive reconstruction.** Retain explicit phase postconditions and consumers that cannot receive weaker artifacts. Sharing storage can coexist with distinct phase authority. Simplify redundant views only after tracing every producer and consumer.

**Boundary.** A minimum-phase assertion does not inspect every node or verify all required metadata. The historical runtime enum is not the current typestate contract, and a representation consolidation is not automatically a semantic simplification.

**Related:** RC-049, RC-079–080, RC-264.

### RC-284 — Compose and application must not share a meaning merely because both connect nodes
**Source:** B pp. 266–268; J pp. 72–75; R pp. 182–193.  
**Historical evidence class:** PASTED MALFORMED REPRESENTATION + PROPOSED BRIDGE RULES.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGHEST semantic recovery priority.

**Source account.** The displayed arithmetic application is encoded as compose(compose(@add,42),0). Composition associativity then produces compose(@add,compose(42,0)); the proposed repair adds bridges to applied arithmetic and favors them by cost.

**Productive reconstruction.** Recover the useful need to connect categorical and pointwise views, but first give each node a well-formed source, target and interpretation. Application can be represented through a selected evaluation/application construction, not by repurposing ordinary composition.

**Boundary.** A cheaper extracted form does not validate an ill-formed intermediate equality. Round-trip conversion can preserve the same wrong convention in both directions. The proposal is historical evidence, not a claim about current CatGraph.

**Related:** RC-087, RC-261, RC-265–266.

### RC-285 — Typed categorical structure enables reasoning without making every generic constructor a functor
**Source:** B pp. 248–254; J pp. 4–8; R pp. 182–195.  
**Historical evidence class:** FORMALIZATION PROPOSAL + TERMINOLOGY REFRAMING.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**Source account.** The discussion productively asks for explicit products and exponentials, but also infers a lawful map from the spelling List<A> and presents type-theoretic terminology as incompatible with mathematics.

**Productive reconstruction.** Preserve parameter application as a bound operation whose role is specified. A functor interpretation additionally provides its object/arrow mappings and laws. Exact source/target information helps detect bad composition and application regardless of the implementation vocabulary.

**Boundary.** Renaming Type to Carrier or Relation does not establish laws. Conversely, mathematical precision does not require deleting every distinct Rust wrapper whose physical representation happens to be the same.

**Related:** RC-012, RC-125–126, RC-261, RC-267.

### RC-286 — Currying laws, term recursion and recursive data have different obligations
**Source:** B pp. 197–208, 250–255; J pp. 8–9.  
**Historical evidence class:** CCC DISCUSSION + PROPOSED LAW CHECKS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The text includes the correct Hom(A×B,C) ≅ Hom(A,C^B) relationship, then sometimes calls curry and uncurry the adjoint functors themselves. It also alternates between term fixed points and Fix of a data functor.

**Productive reconstruction.** Preserve products/exponentials and their actual interpretation. The adjunction concerns product-with-B and exponentiation-by-B; curry/uncurry implement the associated hom-set correspondence. Give general recursion and recursive data their own semantic contracts.

**Boundary.** An unrestricted fixed-point operator is not a consequence of cartesian closure alone: Boolean negation has no fixed point in ordinary total Boolean functions. Encoding a heap Pair or installing a simplification rule is not a proof of its universal property.

**Related:** RC-012, RC-128, RC-206–210.

### RC-287 — Algebraic equations do not authorize dropping strict failure or resource observations
**Source:** B pp. 250–268; J pp. 10–11; R pp. 170–193.  
**Historical evidence class:** PASTED CATEGORICAL/ARITHMETIC REWRITES.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** Rewrite inventories include fst/fanout elimination, map fusion, multiplication by zero and strength reduction. Several candidates carry RTLFormula::True because the mathematical law is said to hold by construction.

**Productive reconstruction.** Attach exact selected operations, domains and observation conditions. Retain positive pure/total cases and discriminating checked-failure, evaluation-count, and usage cases. Compare outputs through the actual requested result relationship.

**Boundary.** Finite probe equality is evidence for tested inputs, not universal function equality. The same mathematical equation can require different operational justification in different categories or realizations.

**Related:** RC-087, RC-265–266.

### RC-288 — Tail position, loop emission and stack bounds are separate facts
**Source:** B pp. 160–184, 281–283; R pp. 135–146, 196–204; J pp. 3, 7.  
**Historical evidence class:** PASTED TCO SKETCHES + STACK-FAILURE REPORTS.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** Tests show tail-recursion annotations and later stack exhaustion. A larger thread stack is used to parse deeper source. Some pseudocode assigns n before computing acc*n even though simultaneous parameter updates require old values.

**Productive reconstruction.** Recover a backend-level test that emitted tail calls become the intended loop or trampoline, preserve old-argument semantics, and account for cleanup obligations. Use explicit worklists for deep compiler traversals where appropriate.

**Boundary.** An increased stack limit is not a proof of constant stack space. A tail marker does not show that the consuming backend implements it. Historical snippets are not enough to locate a present source defect.

**Related:** RC-050, RC-264.

### RC-289 — Iterative binding requires scope events, not just a node worklist
**Source:** B pp. 160–184; R pp. 97–146, 196–204; J pp. 27–30.  
**Historical evidence class:** PASTED RESOLVER/WORKLIST PLANS + MISBINDING REPORTS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The sources move recursion into explicit stacks and then add visited sets, but lexical push/pop, let RHS scope, binder declarations and embedded body references still have to be preserved. Depth numbers are sometimes proposed where actual scope ancestry is required.

**Productive reconstruction.** Model enter/leave events and binder ownership explicitly. Traverse the graph projection appropriate to binding; a declaration reference is not permission to recursively visit every other graph edge. Test shadowing, sibling scopes and let initializers.

**Boundary.** A global visited set keyed only by a shared node can be wrong when interpretation depends on context. A ring buffer without removal semantics does not become a stack by being used for a worklist.

**Related:** RC-024, RC-260–263.

### RC-290 — Small FFI surfaces still need exact argument and snapshot contracts
**Source:** R pp. 195–204; B pp. 160–172; J pp. 27–30.  
**Historical evidence class:** PASTED FFI/APICODE-GENERATION PLANS.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for self-hosting follow-through.

**Source account.** The later Cyborg plan proposes grouped instruction dispatch, caller-supplied child buffers, interned symbols, and an eventual Loom-side IR emitter over Rust/Cranelift services.

**Productive reconstruction.** Retain the useful separation and measure boundary overhead. Fill APIs bind capacity, returned count, element representation and snapshot validity. Grouping opcodes can reduce boilerplate when each opcode still has exact operand/result validation.

**Boundary.** One generic entry point is not automatically safer than several typed functions. Vec layout, returned strings, global error buffers and borrowed slices require explicit ownership/lifetime rules. Historical f64 opcode support does not alter current numerics.

**Related:** RC-107, RC-116, RC-264.

### RC-291 — Semantic product shape must survive ABI packing and generic argument handling
**Source:** B pp. 197–208; R pp. 177–180, 195–204.  
**Historical evidence class:** PASTED ARGUMENT UNPACKING AND ADAPTER CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** Argument handling recursively flattens pairs or treats every word-sized operand as the same kind of value. ABI hypotheses change when the actual two-argument entry is inspected.

**Productive reconstruction.** Bind flattening to the declared function ABI and role of each component. Distinguish a single nested pair value from multiple parameters, and a machine word holding an integer from one holding a pointer or callable.

**Boundary.** Same width is not semantic or calling-convention equality. Tests using only scalar add can miss wrong marshalling of aggregates, unit components and closures.

**Related:** RC-046, RC-264.

### RC-292 — Explicit occupancy and rehashing preserve general collection semantics
**Source:** B pp. 185–196; R pp. 111–122; J pp. 9–12.  
**Historical evidence class:** PASTED MAP/VECTOR REPAIRS.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for historical collection restoration.

**Source account.** The historical map uses zero keys or values as sentinels and enlarges storage without consistently rebuilding the probe layout. Some proposed repairs special-case zero while still conflating a zero value with absence.

**Productive reconstruction.** Use a specified occupancy/absence representation, bounded probing and reinsertion under the new capacity. Test key/value zero, collisions, full capacity, and preservation across resize. P9 gives a tiny independent positive and negative.

**Boundary.** This does not select the future HashRelation storage. Mutable and persistent collection APIs also need their own result-handling contracts; a returned persistent update cannot be ignored as though it mutated in place.

**Related:** RC-097–107.

### RC-293 — Constructor identity cannot be replaced by extensional set membership
**Source:** B pp. 217–223; J pp. 9–12.  
**Historical evidence class:** PASTED EXTENSIONAL-SET/CONSTRUCTOR PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**Source account.** The discussion seeks uniform structural values and sometimes routes constructor creation through an extensional-set representation; a displayed variant helper does not use its variant identity.

**Productive reconstruction.** Keep set extensionality for sets and exact injection/field-order semantics for constructed values. A shared physical representation may realize both only through distinct validated interpretation paths.

**Boundary.** First(3), Second(3), a pair with repeated elements and a singleton set do not become equal because they share payload bytes or members. This is a source-level recovery discriminator, not a current AVS defect claim.

**Related:** RC-097, RC-107, RC-261.

### RC-294 — Hash and equality contracts must agree with semantic subjects and bounded outcomes
**Source:** B pp. 185–208, 229–233; R pp. 147–157.  
**Historical evidence class:** PASTED RUNTIME EQUALITY/HASH DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The sources contrast structural equality with pointer equality, discuss deep traversal limits and floating-point canonicalization, and invoke those helpers as verification machinery.

**Productive reconstruction.** Test equality/hash consistency on the admitted value family, including equivalent alternative representations. An interrupted deep comparison needs an explicit outcome; it cannot silently become disequality or proof. Function behavior requires a different claim than pointer equality.

**Boundary.** Historical NaN and signed-zero details belong to their source representation, not Loom’s mathematical Real foundation. A structural runtime comparator does not decide arbitrary program equivalence.

**Related:** RC-042–045, RC-101, RC-265.

### RC-295 — Compilation arenas, runtime heaps and semantic resource discharge are different lifetimes
**Source:** B pp. 229–240; R pp. 147–169; J pp. 9–10.  
**Historical evidence class:** ARENA/RC/GC DESIGN DISCUSSION + CORRECTIONS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH.

**Source account.** The conversation sometimes treats discarding a compiler arena as if it solved runtime value lifetime, and treats leaking allocations as sufficient safety. Other passages correctly distinguish generated allocation from compilation-time storage.

**Productive reconstruction.** Identify the lifetime owner for code, captured environments, compiler scratch and returned values. Preserve admitted resource discharge separately from physical memory reclamation. Test escaped values and callable execution after producer objects are dropped.

**Boundary.** One arena or one global registry cannot silently serve all lifetime domains. Safe memory leakage is not a complete resource contract; physical sharing does not decide linear permission.

**Related:** RC-049, RC-079–080, RC-107.

### RC-296 — Use color refinement as a fast filter, not a complete structural identity
**Source:** J pp. 14–20; B pp. 323–326.  
**Historical evidence class:** CANONICALIZATION/FALLBACK PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The metric/caching plans move between nauty canonicalization, Weisfeiler–Leman refinement and degree-based fallbacks while retaining canonical-language claims.

**Productive reconstruction.** A staged recognizer can cheaply group plausible matches and then check the exact required relationship. Preserve the method/profile in the fingerprint and retain full semantic labels where necessary. P3 supplies a relabel positive and a six-vertex collision negative.

**Boundary.** K3,3 and a triangular prism defeat a simple color-refinement completeness inference. A stronger unexamined method is not being refuted by that example. Canonicalization over an unlabeled graph also cannot recover omitted operation semantics.

**Related:** RC-024–025, RC-166, RC-261.

### RC-297 — Equal operation-support sets do not make laws equivalent
**Source:** B pp. 173–184, especially p. 178.  
**Historical evidence class:** PASTED LAW-INDEX DEDUPLICATION PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** A proposed operation-to-laws refactor groups or identifies laws through the operations they mention. That support is useful for retrieval but insufficient to identify their statements.

**Productive reconstruction.** Keep exact quantified terms, binders, assumptions, interpretation and statement identity. Use support overlap to find candidate relevant laws; use a separate admitted equivalence if merging claims is desired.

**Boundary.** Two predicates can mention the same operation and agree on current examples yet differ elsewhere. P12 illustrates the insufficiency; it is not execution of the historical law importer.

**Related:** RC-084–087, RC-267.

### RC-298 — Feasibility, ranking and exploration order should remain independent interfaces
**Source:** B pp. 254–258; J pp. 10–11; R pp. 182–193.  
**Historical evidence class:** WEIGHT/CONFLICT DISPUTE + SPATIAL FOOTPRINT PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The discussion first tries to manage Curry/Fork competition through fixed weights, then proposes instance-level read/write footprints instead of global transform-name conflicts.

**Productive reconstruction.** Preserve the positive move to instance-local compatibility. Rank only among candidates under a specified feasibility/validation policy. Refresh candidates when a permitted earlier edit changes their support.

**Boundary.** Read/read overlap is not itself a conflict, while disjoint target nodes do not exclude dependencies through bindings or shared metadata. Pairwise conflicts or dependency closure do not automatically form a matroid.

**Related:** RC-005, RC-075–080, RC-246–251.

### RC-299 — A bounded e-graph run is not necessarily an acyclic e-graph
**Source:** B pp. 258–265; J pp. 10–11.  
**Historical evidence class:** PASTED EGRAPH MODE AND RUNNER CONFIGURATION.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**Source account.** The mode named Acyclic invokes ordinary saturation with iteration and node limits. Nothing in that displayed mode definition establishes acyclic representation or extraction.

**Productive reconstruction.** Name the actual algorithm and limits. A fast bounded run is useful without claiming a distinct graph invariant. If an acyclic strategy is selected, test its maintained invariant and translation, not its enum name.

**Boundary.** Node and iteration limits constrain some work but do not bound every allocation, expensive rule match or downstream extraction. This is a displayed-proposal issue; no current optimizer behavior is inferred.

**Related:** RC-034, RC-076, RC-253.

### RC-300 — Formation must survive the categorical-to-egraph-to-categorical bridge
**Source:** B pp. 258–270; J pp. 10–11.  
**Historical evidence class:** PASTED FORWARD/REVERSE CONVERTERS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The proposed e-graph language mixes categorical morphisms, applied operators and surface forms. Reverse conversion recreates surface atoms and leaves some source/codomain fields absent despite a categorical-phase claim.

**Productive reconstruction.** Validate the admitted fragment in both directions and reconstruct exact selected operations, binders, signatures and occurrence relationships. Round-trip tests should include shape-colliding negative cases and independent interpretation checks.

**Boundary.** Two converters can round-trip a lossy convention. Recreating a node does not certify its phase or recover erased authority. Physical arena IDs need not survive, but semantic and consumer-required distinctions must.

**Related:** RC-025, RC-080, RC-261, RC-264.

### RC-301 — Guided equality saturation remains useful without a universal greedoid theorem
**Source:** B pp. 261–266; J pp. 10–11; R pp. 182–193.  
**Historical evidence class:** PASTED GUIDED-EXTRACTION PROPOSAL + CITED RESEARCH.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for later optimizer research.

**Source account.** The proposal uses real sketch-guided equality-saturation work as motivation, then infers a greedoid and greedy optimality from prefix accessibility of guide sequences.

**Productive reconstruction.** Recover learned or supplied waypoints, candidate sequencing and restricted search spaces. Test actual exchange conditions where a structural theorem would help; otherwise use bounded search or heuristics with exact endpoint validation.

**Boundary.** Prefix closure alone does not establish exchange or an optimal weighted greedy algorithm. EXT-BRJ-04 confirms the guided-search research, not the historical automatic-guide theorem.

**Related:** RC-005–008, RC-075–078, RC-226–228, RC-249.

### RC-302 — Extraction choices must have finite derivations and coherent child choices
**Source:** B pp. 263–265; J pp. 51–60; R pp. 182–193.  
**Historical evidence class:** PASTED RECURSIVE EXTRACTOR AND ILP IDEAS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The displayed extractor selects an e-node per class and recursively extracts children, inserting memo entries only after recursion. Dependency/choice sketches do not themselves establish a finite realizable expression.

**Productive reconstruction.** Check reachability, cycles, conditional child requirements and the exact root being extracted. Keep tree-cost, shared-DAG cost and target cost separate. A source-recovery test should include cyclic classes with finite alternatives and incompatible local choices.

**Boundary.** Acyclic output is not implied by finite e-graph size or an iteration cap. Selecting cheapest nodes independently does not prove a valid global artifact or globally optimal generated program.

**Related:** RC-075, RC-128, RC-228, RC-263–264.

### RC-303 — Candidate conversion and actual consumer handoff must be tested together
**Source:** B pp. 258–265; J p. 75.  
**Historical evidence class:** PASTED PIPELINE REVISIONS.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH.

**Source account.** One wrapper ignores the returned optimized-root report. A later proposal explicitly replaces roots, and Jenkins’s MAEPipeline passes optimized_pcg into code generation.

**Productive reconstruction.** This is positive lineage for the pre-GB missing handoff. Follow the actual later source to determine whether replacement was implemented, whether all root/embedded references agree, and whether rejected candidates stay private.

**Boundary.** The later sketch strengthens the design evidence but does not prove an executable repair. A no-op test cannot distinguish emitting the accepted candidate from emitting the predecessor.

**Related:** RC-027, RC-263–264, RC-271.

### RC-304 — Repeated static rule parsing is reusable work, not a new proof obligation each time
**Source:** B pp. 269–271.  
**Historical evidence class:** PASTED RULE-CACHING AND NO-CHANGE PLAN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** MEDIUM/HIGH.

**Source account.** The optimizer reconstructs and parses static rewrite patterns for each call; the proposed refactor caches them and avoids rebuilding an unchanged result.

**Productive reconstruction.** Reuse immutable parsed rule assets under their exact inventory, language and checker configuration. Retain subject-specific matching and proof obligations separately. Skip materialization only when the compared representation preserves all required metadata.

**Boundary.** Pretty-printed string equality is not automatically exact artifact equality. Reuse of static patterns does not justify reusing a previous match after dependencies change.

**Related:** RC-080, RC-194, RC-246–250.

### RC-305 — Primitive formulas must retain interval conventions and arithmetic models
**Source:** B pp. 179–180, 258–259; J pp. 72–75.  
**Historical evidence class:** PASTED REWRITE FORMULAS.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for restoration tests.

**Source account.** The square-sum example uses range(0,n) while displaying the usual inclusive-1-through-n polynomial. Other strength reductions silently use host arithmetic or divide-by-zero sentinels.

**Productive reconstruction.** Bind interval endpoints and exact primitive family. P11 checks the half-open square sum n(n−1)(2n−1)/6 and exhibits the n=1 mismatch with the displayed inclusive formula. Test failures and intermediate overflow separately for bounded realizations.

**Boundary.** The algebraic correction is mathematical-integer reasoning, not automatic permission to execute that polynomial with checked i64 intermediates. A formula’s familiar name is not enough.

**Related:** RC-042–045, RC-265.

### RC-306 — A changed declaration keeps its location only through a precise edit relationship
**Source:** B pp. 254–257; R pp. 198–204.  
**Historical evidence class:** IN-PLACE REDIRECT AND DEAD-NODE PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The repair plan preserves an old NodeId while redirecting its behavior, then marks an inner curry node dead. Elsewhere caches and downstream references treat IDs as stable evidence subjects.

**Productive reconstruction.** Separate stable location, semantic content and versioned use. A redirect must update all relevant roots/references and invalidate or transport dependent results. Retire a shared node only if all relevant consumers permit it.

**Boundary.** ID stability does not preserve the truth of cached facts when the node’s meaning changes. Keeping old sharing can be safe, while eagerly deleting a referenced inner node can be wrong.

**Related:** RC-080, RC-095–096, RC-263.

### RC-307 — Solver cooperation has more output types than completed solutions
**Source:** B pp. 330–341; J pp. 41–44, 76–77.  
**Historical evidence class:** EXPLICIT FLOW TAXONOMY + USER WORKLOAD CLARIFICATION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGHEST positive design priority.

**Source account.** The generalized account names Seed, Order, Filter, Bound, Decompose, Validate and Learn. These outputs can flow from a partial run or another representation without being equivalent solutions.

**Productive reconstruction.** Give each transfer a producer subject, payload, applicability conditions and consumer effect. An order can prioritize search without pruning; a filter needs justified exclusion; a bound names its inequality and scope; a learned constraint retains its validity conditions.

**Boundary.** Do not force every edge into a bijection, functor, adjunction or universal representation. Each of those structures may be useful when actually established, but typed contributions are already productive.

**Related:** RC-046, RC-195, RC-214–224, RC-229–234.

### RC-308 — An SCC majority statistic does not authorize a whole-graph DAG algorithm
**Source:** R pp. 160, 176, 184–186; J pp. 51–60.  
**Historical evidence class:** PASTED STRUCTURE HEURISTICS AND DISPATCH.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** A high fraction of singleton SCCs is used as evidence to classify an input as a DAG. A singleton can contain a self-loop, and even one genuinely cyclic component defeats whole-graph acyclicity.

**Productive reconstruction.** Use exact per-component structure: topologically order the condensation and apply appropriate local treatments inside its components. P2 has 11 harmless vertices and one self-loop, preserving a useful large acyclic part without misclassifying the whole.

**Boundary.** An aggregate structural percentage can guide search but cannot establish the missing universal premise. This is not a reason to discard SCC analysis.

**Related:** RC-008, RC-161, RC-258.

### RC-309 — Structural fast paths need the particular structure their algorithm uses
**Source:** J pp. 51–60; R pp. 182–193.  
**Historical evidence class:** TREEWIDTH/ANTICHAIN/GREEDY DISPATCH PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for algorithm catalogue.

**Source account.** The proposals infer TreeDP applicability from loose treewidth or family labels, and treat scheduling antichains or conflict systems as matroids.

**Productive reconstruction.** Record the exact feasible family and objective. A tree algorithm can require tree structure; a bounded-treewidth method may need a decomposition and a different state representation. A useful restricted instance should receive the method it supports.

**Boundary.** Treewidth at most two is not the same as being a tree. A maximal independent or feasible choice is not necessarily a maximum-weight or minimum-cost solution. EXT-BRJ-05 supplies a genuine parameterized extraction lead.

**Related:** RC-005–008, RC-226–228, RC-257–258.

### RC-310 — Exact mode, admissible distortion and implementation knobs must agree at consumption
**Source:** J pp. 51–60; B pp. 291–307.  
**Historical evidence class:** PASTED PLANNER CONFIGURATION + ALGORITHM REQUIREMENTS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** An Exact mode is described with zero permitted distortion, but a displayed selection path passes an unbounded threshold; requirement vectors are present without a complete shown consumer.

**Productive reconstruction.** Trace the actual selected policy into every eligibility check and realized result. An estimated distortion used to order candidates is different from a checked guarantee authorizing an approximate answer.

**Boundary.** A zero default in an enum is not evidence that a downstream call uses it. Cardinality or graph-size agreement cannot stand in for exact objective/solution correspondence.

**Related:** RC-037, RC-214–215, RC-269.

### RC-311 — Pareto alternatives should survive until the actual consumer conditions select among them
**Source:** B pp. 271–280; J pp. 51–60.  
**Historical evidence class:** PARETO-COST AND ALGORITHM-SELECTION DISCUSSION.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH positive design capture.

**Source account.** The branches recognize competing runtime, memory, compilation and other costs but repeatedly force them back into fixed weights or a purported matroid basis.

**Productive reconstruction.** Retain a bounded contextual frontier where useful. P5 shows three nondominated choices: a middle point never selected by positive weighted sums is uniquely feasible under simultaneous resource caps. Keep exact dominance distinct from estimated preference.

**Boundary.** A frontier may be large; retention policy and cost models remain explicit. No claim is made that all multiobjective compiler planning is efficiently exact or needs one global Pareto structure.

**Related:** RC-081, RC-155, RC-160–165, RC-213.

### RC-312 — An incumbent pool must bind the same original instance and requested result
**Source:** J pp. 31–40; B pp. 281–317, 330–338.  
**Historical evidence class:** PASTED SOLUTION POOL AND PORTFOLIO PLANS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The solution pool stores best values and quality reports, but displayed interfaces do not always retain the exact originating instance, constraints and representation transport.

**Productive reconstruction.** Publish a complete feasibility/value claim for its original subject. Compare incumbents only under compatible objective units and constraints. Keep global bounds distinct from branch-conditional bounds and from heuristic quality estimates.

**Boundary.** The cheapest numeric score from another instance or weaker problem is not an improvement to this request. A greedy tour ordinarily supplies an upper incumbent for minimization, not a lower bound by its name.

**Related:** RC-120, RC-214–224, RC-269.

### RC-313 — Pareto selection and anytime publication do not justify waiting for every race participant
**Source:** B pp. 291–306; J pp. 51–60.  
**Historical evidence class:** PASTED RACING/TIMEOUT CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH for research executor.

**Source account.** A purported race reduces completed results with max_by, while total-time parameters are displayed without a full interruption/polling path. Such code can wait for all participants rather than return the first usable result.

**Productive reconstruction.** Separate selection after completion from early-return portfolios. State polling points, cancellation, retained incumbents and incomplete participants. A sequential stepped baseline can implement the intended information exchange before parallel scheduling.

**Boundary.** Zero-copy, async, or race terminology does not supply interruption or fair scheduling. Cancellation must not invent a completed proof or corrupt shared accepted state.

**Related:** RC-033, RC-037, RC-046, RC-214–215.

### RC-314 — Backward reasoning can expose a useful mode without pretending to invert every program
**Source:** B pp. 318–338; R pp. 194–195.  
**Historical evidence class:** BACKWARD-EXECUTION STUBS + MODE-POLYMORPHISM DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH positive research direction.

**Source account.** Backward e-graph execution is claimed through incomplete stubs. In Reginald, a stronger concrete proposal supplies separate check, compute and enumerate implementations for one relation, and the earlier blanket veto is explicitly withdrawn.

**Productive reconstruction.** Keep semantic relation and executable modes separate. A programmer-supplied enumerator or inverse mode can support backward use without generic inversion or a universal search engine. Each mode states its inputs, outputs, multiplicity and operational behavior.

**Boundary.** Declared modes are not automatically complete, terminating or effect-free. EXT-BRJ-01 confirms Mercury’s explicit mode/determinism distinction; it does not endorse every historical no-backtracking claim or change Loom’s current capabilities.

**Related:** RC-097–107, RC-217–218, RC-268.

### RC-315 — Relabeling transports a problem; it is not automatically symmetry of one fixed instance
**Source:** J pp. 61–70; B pp. 328–341.  
**Historical evidence class:** SYMMETRY/DOMAIN-GENERALIZATION PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The sources invoke permutation groups to reuse solution structure. A permutation of vertex labels can transform an entire problem presentation, but only appropriate automorphisms preserve one fixed weighted instance unchanged.

**Productive reconstruction.** Retain the instance map, transformed data, and witness recovery. Use actual automorphisms for orbit pruning on a fixed instance; use equivariant transport for a renamed instance.

**Boundary.** Preserving unlabeled topology while dropping costs, literals or constraints changes the claim. A relabeling theorem does not justify deleting non-isomorphic or differently weighted candidates.

**Related:** RC-008–010, RC-222–224, RC-261.

### RC-316 — A crossover search needs an actual monotone decision predicate
**Source:** J pp. 74–75; B pp. 291–307.  
**Historical evidence class:** PASTED COST-MODEL BINARY SEARCH.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** MEDIUM/HIGH.

**Source account.** The algorithm selector binary-searches the point where one estimated complexity becomes cheaper, without a stated single-crossing condition or a positive existence check.

**Productive reconstruction.** Use a bounded search whose assumptions match the cost model. Where one crossing is established, binary search is justified; otherwise retain intervals or multiple candidate regions, or use measured policy without claiming a threshold theorem.

**Boundary.** Asymptotic class names do not establish a unique practical crossover. Unknown input size must not silently become an authoritative million-element workload estimate.

**Related:** RC-081, RC-213, RC-252–256.

### RC-317 — Information metrics require named random variables and a decision objective
**Source:** B pp. 323–341; J pp. 14–25, 41–50.  
**Historical evidence class:** METRIC DEFINITIONS + CONTROLLER PROPOSALS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGHEST for research metric design.

**Source account.** The sources define salience and guidance with entropy or mutual-information expressions, then infer that a positive number guarantees improved solution quality. Some quantities require unknown optimal solutions.

**Productive reconstruction.** Specify the distribution, target, observations available at decision time and acquisition cost. Assess whether observing the metric changes a chosen policy’s result under a declared experiment. Keep predictive information distinct from causal improvement.

**Boundary.** The displayed I(Solution;Output_j|Metric_i) is conditional information after Metric_i is given, not automatically the utility of acquiring Metric_i. A zero conditional quantity can occur when a metric already exposes the target. Statistical definitions alone do not prove a switch helps.

**Related:** RC-020–023, RC-031, RC-038, RC-148–158.

### RC-318 — Temperature can change a search metric without adding information or solving anything
**Source:** B pp. 271–280, 328–348; R pp. 170–181; J pp. 14–25, 41–50.  
**Historical evidence class:** ENTROPY/CV STOPPING AND GIBBS-POLICY DISCUSSION.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** Entropy, coefficient of variation and Gibbs weights are used interchangeably to diagnose crystallization, convergence and readiness to compile. Their sensitivity differs.

**Productive reconstruction.** Keep raw candidate outcomes fixed while changing temperature or score offset as a calibration control. P6 shows entropy falls under a colder distribution although no new candidate or evidence was obtained; an additive score shift changes CV.

**Boundary.** These can remain useful policy signals. They are not certificates that no better program exists, that semantics are settled, or that an AOT artifact is safe to publish.

**Related:** RC-029–044, RC-213, RC-252–256.

### RC-319 — Row normalization does not establish a uniform stationary distribution or balanced transport
**Source:** B pp. 284–291, 339–348; J pp. 41–50.  
**Historical evidence class:** SOFTMAX/DIFFUSION CONTROLLER CONSTRUCTION.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for a bounded reference.

**Source account.** The controller proposes normalized transition weights and interprets them through thermodynamic equilibrium or transport claims.

**Productive reconstruction.** Choose the actual transition operator and verify the needed invariant. P6 uses an exact two-state stochastic matrix whose stationary distribution is (4/5,1/5), not uniform. Compare proposed diffusion with its stated mass and stationary behavior.

**Boundary.** Normalizing rows alone is not double stochasticity or a two-marginal transport constraint. A helpful sampling policy does not need those stronger labels, but cannot inherit their conclusions without checks.

**Related:** RC-042–044, RC-148–158.

### RC-320 — A sheaf-style residual can be useful when maps and energy are actually specified
**Source:** B pp. 339–343; J pp. 14–25, 41–50.  
**Historical evidence class:** RESTRICTION MAPS + INCONSISTENT MATRIX EXAMPLE.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH positive bounded experiment.

**Source account.** Specializing the displayed coboundary to a scalar restriction R=2 gives 2u−v; the displayed assembly formula instead interchanges the corresponding diagonal weights. The vector-space account is also applied to combinatorial solution objects without a complete encoding.

**Productive reconstruction.** For the stipulated scalar maps, derive δ=[2,−1] and L=δ*δ=[[4,−2],[−2,1]]. P4 checks E=(2u−v)^2 and a valid section (1,2). This supplies a genuine numerical consistency mechanism for its declared linear interface.

**Boundary.** The homogeneous zero section always has zero energy; that does not satisfy arbitrary integer, Boolean, normalization or boundary constraints. Numerical consistency is not automatically a feasible tour or SAT assignment.

**Related:** RC-122, RC-160–165, RC-198.

### RC-321 — Composing failures requires transporting the downstream failure set
**Source:** B pp. 339–340; J pp. 41–43.  
**Historical evidence class:** EXPLICIT FAILURE-DOMAIN INVARIANT.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The composition account bounds failure by a union of the two failure domains without mapping the downstream input space back through the first computation.

**Productive reconstruction.** For partial functions A then B, use Fail(A) union {x in Dom(A): A(x) in Fail(B)}. P8 exhaustively checks all 81 pairs over a two-element carrier and exhibits a flipped-input counterexample to the untransported union.

**Boundary.** For effects, divergence or several failure outcomes, preserve the selected richer observation contract. This scoped formula is useful but not a universal runtime result enum.

**Related:** RC-014, RC-214–221, RC-269.

### RC-322 — A universal unlabeled carrier can erase the problem before research starts
**Source:** B pp. 341–348; J pp. 31–43.  
**Historical evidence class:** SIMPLICIAL-COMPLEX/CNF REPRESENTATION CODE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The generalized blackboard proposes one weighted simplicial complex for SAT, TSP and scheduling. A displayed SAT graph construction uses absolute literal identifiers, losing polarity.

**Productive reconstruction.** Keep a faithful problem representation and derive structural views with explicit supported queries. P10 supplies satisfiable and unsatisfiable formulas with the same unsigned incidence, showing that this projection cannot decide the original question.

**Boundary.** The unsigned graph can still be useful for a restricted heuristic or topology query. Its existence does not remove the need for an adapter, source constraints, signs, direction or objective data.

**Related:** RC-025, RC-112–118, RC-164, RC-261.

### RC-323 — Homology of an encoding is not automatically hardness of the encoded problem
**Source:** B pp. 330–348; J pp. 31–50.  
**Historical evidence class:** HOMOLOGY/KERNEL PLACEHOLDERS + UNIVERSAL-HARDNESS CLAIMS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH for research validity.

**Source account.** Betti numbers, kernel dimensions and holes are treated as universal indicators of solvability or search difficulty. Some displayed kernel helpers remain placeholders, and different graph projections represent different spaces.

**Productive reconstruction.** Bind the complex construction and mathematical quantity first. Then assess a particular predictive relationship on controlled task distributions, including encodings where a relevant semantic distinction changes without changing the chosen topology.

**Boundary.** A zero H1 or a nonzero homogeneous section does not settle arbitrary feasibility, optimization or proof complexity. A metric can be scientifically useful without being a universal hardness theorem.

**Related:** RC-030–044, RC-122, RC-148–158.

### RC-324 — Computing all faces naively can repeat enormous work even when the stored complex is small
**Source:** J pp. 31–40.  
**Historical evidence class:** PASTED RECURSIVE SIMPLEX/FACE INSERTION.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for source-recovery validation.

**Source account.** The face-insertion routine recurses through subfaces while using a set to deduplicate stored objects. If already-seen work is not stopped before expansion, the same descendants can be regenerated many times.

**Productive reconstruction.** Memoize or otherwise bound expansion work, and count generated visits separately from distinct faces and retained bytes. Test repeated insertion and a growing simplex where the output itself is already exponential in dimension.

**Boundary.** A HashSet bounds duplicate storage, not automatically execution effort. This is a concrete algorithm audit question rather than an argument against simplicial representations in suitable bounded tasks.

**Related:** RC-036, RC-076, RC-256.

### RC-325 — Spectral vectors need basis-invariant consumers or explicit tie policies
**Source:** B pp. 339–348; J pp. 41–50.  
**Historical evidence class:** FIEDLER/SPECTRAL CONTROL PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** MEDIUM/HIGH.

**Source account.** The controller uses eigenvector signs and coordinates to cluster strategies or choose interventions. Eigenvector sign is arbitrary, and repeated eigenvalues can admit several bases.

**Productive reconstruction.** Use an invariant of the relevant subspace or specify and test how orientation/ties affect the selected policy. A sign reversal should not accidentally invert a mathematical claim about the input.

**Boundary.** Numerically repeatable basis choice is not a proof that a spectral coordinate is a semantic identity. Keep approximation/error and policy effects separate from exact graph content.

**Related:** RC-043–044, RC-148–158.

### RC-326 — The displayed Context construction has a lawful writer interpretation
**Source:** J pp. 48–49, 69–71.  
**Historical evidence class:** CONTEXT-MONAD PROPOSAL.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.  
**Priority/timing:** MEDIUM/HIGH positive reconstruction.

**Source account.** The proposed type pairs an A with a context-dependent weight function and describes its composition categorically. Other nearby machinery normalizes, chooses or updates contextual scores.

**Productive reconstruction.** The displayed pointwise-multiplication unit/bind admits a lawful writer reading when the weight functions form the required monoid and continuations are pure. Our exact-rational reference supplies one such restricted interpretation. P7 checks a finite family of weight functions and continuations; the monoid argument supplies the general restricted laws.

**Boundary.** This does not validate arbitrary pruning, softmax normalization, mutable state or learned contextual choice as the same monad. Preserve the lawful construction without claiming that the whole historical controller implements it.

**Related:** RC-012, RC-018–019, RC-172.

### RC-327 — The confidence score measures accumulated cases, not success probability
**Source:** J pp. 17–19; B pp. 318–327, 349–352.  
**Historical evidence class:** PASTED CONFIDENCE/LEARNING FORMULAS.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**Source account.** A displayed confidence expression depends on total successes plus failures. Under that expression, all-failure and all-success histories of the same length obtain the same increasing score.

**Productive reconstruction.** Choose the quantity the score is supposed to measure before selecting an estimator. P11 demonstrates the literal formula’s equal 4/5 value after eight failures or eight successes. Preserve failed attempts and untried conditions separately.

**Boundary.** A sample-count maturity score may be useful, including confidence that a policy performs badly. It must not be presented as probability of success or calibrated confidence without the corresponding model. This finding does not supply a new estimator or learning theory, and no score promotes empirical regularity into a law.

**Related:** RC-015, RC-020–023, RC-055.

### RC-328 — Matched, selected and causal contributors require different credit
**Source:** B pp. 318–327, 348–352; J pp. 17–20, 76–77.  
**Historical evidence class:** PASTED PATTERN CREDIT AND LEARNING-TRACE DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The learning account can update all matching patterns after a successful run, including patterns not responsible for the selected action. Reports then treat growing pattern counts as discovered compositional knowledge.

**Productive reconstruction.** Record candidate match, actual selection, execution and outcome separately. Use controlled removal or alternative policies when estimating marginal usefulness. Share a demonstrated prerequisite when it is genuinely common; do not award causal credit merely for co-occurrence.

**Boundary.** Component frequency, pattern count and correlation are useful observations, not proof of a functor or intervention benefit. The same copied run summary across branches is one reported experiment.

**Related:** RC-015, RC-021–027, RC-055.

### RC-329 — Oracle-only target information must stay out of deployable features
**Source:** B pp. 318–330; J pp. 51–70.  
**Historical evidence class:** SALIENCE/SMALL-INSTANCE-BOOTSTRAP DISCUSSION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** Salience definitions refer to the unknown optimal solution, then propose learning from small instances with exact answers. Other features include a gap requiring an optimum that the deployed solver does not yet have.

**Productive reconstruction.** Use exact small-instance results to evaluate or train proposed sensors, while clearly separating them from observations available to a deployed controller. Test larger and held-out regimes under actual acquisition costs.

**Boundary.** A small-instance fitted relationship does not transfer automatically. A dataset can legitimately retain oracle labels; feeding those labels into the online decision and reporting the result as deployable leaks the answer.

**Related:** RC-031, RC-038–041, RC-252–256.

### RC-330 — Algorithmic description length is a representation-bound objective, not computable Kolmogorov truth
**Source:** B pp. 271–280, 308–327, 349–352; J pp. 14–20, 61–77.  
**Historical evidence class:** MDL/SOLOMONOFF STRATEGY PROPOSALS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The sources alternate raw compression, normalized graph compression, description-length priors and a universal Kolmogorov/algorithmic-statistics interpretation.

**Productive reconstruction.** Use a specified code/grammar/compressor and decoder as a practical search objective. Preserve fidelity of the represented subject, training/evaluation split and exact units. A shorter reusable construction can be valuable without estimating uncomputable optimum description length.

**Boundary.** Compression can increase on small or differently framed inputs; canonicalization does not establish minimum program length. A description prior is not nonprobabilistic merely because it is inspired by a short-program principle.

**Related:** RC-017, RC-042–044, RC-213, RC-231–234.

### RC-331 — Research cooperation can be productive before a learned global governor exists
**Source:** B pp. 349–352; J pp. 76–77.  
**Historical evidence class:** USER REQUEST + TWO-STAGE RESEARCH PLAN.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The owner distinguishes discovering useful components from learning how to combine them. The response then again declares a universal thermodynamic/harmonic architecture complete.

**Productive reconstruction.** First execute a fixed small component/transfer mechanism with faithful observations and controlled interventions. Then learn a scoped switching or composition policy, retaining a general fallback and completed result checks.

**Boundary.** This is not an argument that research must become timid or that all combinations must be predefined. It prevents a controller’s own surrogate vocabulary from being the only evidence that a new composition works.

**Related:** RC-148–158, RC-229–234, RC-268.

### RC-332 — Counterexample-guided search must preserve the scope of an absence claim
**Source:** J pp. 61–65; B pp. 326–327.  
**Historical evidence class:** PASTED CONSTRAINED BMC/CEGIS PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGHEST validation priority.

**Source account.** The proposed stress generator seeds or constrains symbolic initial states and then treats a bounded no-counterexample answer as broad verification. Guided search is useful, but the restricted query can omit the actual failure.

**Productive reconstruction.** Keep the checked domain and bound attached to the answer. P1 supplies a passing stress subset with a failure in its complement; complete partition coverage permits a stronger finite conclusion. Distinguish candidate-search guidance from validation assumptions.

**Boundary.** A solver UNSAT result is about the encoded formula. It does not establish that the encoding covers every source execution or sufficient unwinding. EXT-BRJ-02 gives the corresponding CBMC boundary.

**Related:** RC-016, RC-033–035, RC-120.

### RC-333 — A spurious counterexample requires refinement at the same question, not silent advancement
**Source:** J pp. 61–65.  
**Historical evidence class:** PASTED CEGAR LOOP AND CONCRETIZATION RESULT.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** One loop refines a spurious witness and continues the outer bound iteration; an optional concretization result risks merging inability to decide with a demonstrated spurious trace.

**Productive reconstruction.** Retry the same bounded query under the refined abstraction until a declared terminal outcome or resource stop. Separate concrete witness, proved spuriousness, unknown and execution failure.

**Boundary.** Refining one witness does not exhaust all witnesses at that bound. Counterexample shrinking also preserves the original feasibility and scope before making a minimality claim.

**Related:** RC-013, RC-016, RC-033–035.

### RC-334 — A high-confidence empirical tier must not silently become hard equivalence
**Source:** J pp. 61–70; B pp. 291–307, 318–327.  
**Historical evidence class:** TIERED VALIDATION AND PROMOTION PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**Source account.** The tiers mix formal checking, bounded checks, empirical probes and confidence thresholds, with proposals that a sufficiently high confidence promotes a hard rule.

**Productive reconstruction.** Expose different permissible consumers. Empirical evidence can rank candidate searches or support an explicitly statistical result contract; exact compiler replacement requires the appropriate semantic relation.

**Boundary.** A million sampled successes are not an unqualified universal theorem. Conversely, an incomplete checker may establish useful exact results on its admitted fragment; it need not solve all program equivalence first.

**Related:** RC-015, RC-028, RC-120, RC-245.

### RC-335 — One real proof-complexity result does not settle Loom’s optimization architecture
**Source:** B pp. 284–290; R pp. 170–181.  
**Historical evidence class:** CITED ECCC PAPER + ARCHITECTURAL INTERPRETATION.  
**Disposition:** RECOVER-PRINCIPLE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for decision rationale.

**Source account.** TR25-187 is invoked during discussion of verification costs and ambitious optimization. The external paper is real: it defines a quantitative proof-time measure through a fixed propositional translation in Cook’s PV and proves a hierarchy result.

**Productive reconstruction.** Retain proof acquisition/checking as explicit costs. Determine whether the particular theorem’s objects and reductions apply before deriving a design prohibition or necessity.

**Boundary.** EXT-BRJ-03 does not establish that all proof-carrying compilation is impractical, that all useful optimization is easy, or that a particular Loom hierarchy is mathematically required. Its scope is not arbitrary runtime verification.

**Related:** RC-075–076, RC-213, RC-252–256.

### RC-336 — Preserve genuine algorithmic research references amid surrounding overclaim
**Source:** B pp. 258–266; J pp. 67–75.  
**Historical evidence class:** EXTERNAL RESEARCH POINTERS.  
**Disposition:** HISTORICAL-POINTER; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH for later targeted study.

**Source account.** The source names sketch-guided equality saturation, e-graph extraction via treewidth and SmoothE. These should not be discarded merely because adjacent prose claims universal optimality or mislabels a scheduler.

**Productive reconstruction.** The primary sources confirm real methods with different roles: guided saturation, parameterized exact extraction and differentiable extraction. Compare them under the actual expression representation, cost model and validation boundary.

**Boundary.** This pass checked publication/abstract and selected official material, not full implementations or all reported benchmarks. None is an already imported Loom component.

**Related:** RC-075, RC-128, RC-228; EXT-BRJ-04–06.

### RC-337 — Requirements declared on a method need a checked bridge to its implementation and result
**Source:** J pp. 51–60, 72–76; B pp. 291–317.  
**Historical evidence class:** PASTED ALGORITHM REGISTRY, REQUIREMENTS AND SELECTOR.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** The catalog records capabilities, complexity, distortion or structural requirements, while several selector/transformer methods remain todo or unconsumed fields.

**Productive reconstruction.** Recover the interface as a useful asset: exact hypotheses, selected operations, implementation, promised result and use scope. Test a real fulfilled case and one missing decisive premise through the actual accepting consumer.

**Boundary.** Registry insertion is not execution, and a callable body is not a realized theorem by virtue of matching a signature. Avoid filling unknown cost or compatibility with convenient constants.

**Related:** RC-027, RC-126, RC-177, RC-258–259.

### RC-338 — Dependency navigation is useful without converting links into proofs
**Source:** B pp. 241–245; J pp. 1–13.  
**Historical evidence class:** ADR 001 TRACEABILITY PROPOSAL.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH for current documentation lineage.

**Source account.** The source proposes SPEC_REFERENCE/SPEC_INVARIANT links, validation scripts and a pilot on categorical elaboration. It also slides from citation presence to mathematical assurance.

**Productive reconstruction.** Keep canonical obligations, design rationale and implementation evidence separate. Generate navigable relationships from exact subjects and versions. Begin at authority-conferring boundaries rather than annotating every utility function.

**Boundary.** A valid file/anchor is not proof that code implements it. An assistant’s approval is not owner adoption. A waiver record cannot by itself authorize violating a governing semantic invariant.

**Related:** RC-084–090, RC-108–109.

### RC-339 — Historical persona authority and user authorship must not be conflated
**Source:** R pp. 147–150; B pp. 248–252, 349–352; J pp. 76–80.  
**Historical evidence class:** ROLE-PLAYED REPLIES + USER PROMPTS + QUOTED REPORTS.  
**Disposition:** RECOVER-PRINCIPLE.  
**Priority/timing:** HIGH for mining provenance.

**Source account.** An assistant reply adopts an owner-like persona in one branch; other replies speak as a different named reviewer than the conversation title. User prompts also contain long pasted assistant reports.

**Productive reconstruction.** Identify the outer message role and the nested quotation separately. Preserve the user’s explicit correction of the workload as user intent; preserve persona rulings as historical recommendations.

**Boundary.** Names, signatures and quoted approval language do not establish actual adoption, executed code, or independent review. This concerns evidence interpretation, not a claim of deliberate deception.

**Related:** RC-108, RC-271.

### RC-340 — A compressed or normalized proxy needs a fidelity test before its optimization score is meaningful
**Source:** B pp. 323–352; J pp. 14–25, 31–50.  
**Historical evidence class:** CANONICAL METRICS, REPRESENTATION MERGING AND CONTROLLER REPORTS.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGHEST cross-cutting research priority.

**Source account.** Several mechanisms compute scores on compressed graphs, normalized costs or simplified blackboard representations and then treat improvement of the proxy as improvement of the original task.

**Productive reconstruction.** First test which original distinctions the representation retains. Then state whether the score is an exact task quantity, a proven bound, an empirical predictor or a heuristic objective. P3, P4, P6 and P10 provide different fidelity/calibration controls.

**Boundary.** A precisely computed wrong proxy is still the wrong quantity. The correction should preserve useful heuristics under their actual consumer, not prohibit approximate research observations altogether.

**Related:** RC-031, RC-038, RC-042, RC-164, RC-256.

### RC-341 — Ordered evidence and multiple roots need occurrence-sensitive rather than display-sensitive identities
**Source:** B pp. 254–270; R pp. 199–204; J pp. 71–75.  
**Historical evidence class:** GRAPH REBUILD, EXTRACTION AND MULTIROOT PLANS.  
**Disposition:** RECOVER-INTERFACE.  
**Priority/timing:** HIGH.

**Source account.** Transforms use target NodeIds and rebuild graphs; caches and extractors also use strings or canonical classes. An application occurrence, a shared declaration and a generated body do not have the same replacement scope.

**Productive reconstruction.** Preserve exact root mappings and selected occurrence references across transformations. Distinguish changing one application from changing the shared implementation used by several roots. Attach support to the actual predecessor.

**Boundary.** A pretty string cannot recover a lost binder or capture map. Stable IDs without stable subjects are equally insufficient. Existing typestate and identity mechanisms should be reused where their contract fits.

**Related:** RC-024–025, RC-080, RC-095–096, RC-263.

### RC-342 — Domain generalization should retain specialized adapters rather than abolish them
**Source:** B pp. 330–348; J pp. 41–50.  
**Historical evidence class:** UNIVERSAL CSP/ILP/SIMPLICIAL PROPOSALS.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for research architecture.

**Source account.** The owner asks to generalize beyond TSP. The response proposes a universal carrier and suggests that reductions transfer hardness features and methods automatically.

**Productive reconstruction.** Generalize the interface for subjects, requests and checked transfers while retaining domain-specific encodings and solvers. A reduction can transport a particular answer or bound; a shared feature view can support experimental cross-domain learning.

**Boundary.** A polynomial reduction does not automatically preserve approximation ratio, practical hardness features, all witnesses, resource cost or semantic observations. This pass does not verify every theorem named in the universal catalog.

**Related:** RC-112–118, RC-160–165, RC-219–224.

### RC-343 — A conditional repair or filter must retain the assumption that made it valid
**Source:** B pp. 330–348; J pp. 61–77.  
**Historical evidence class:** FILTER, STRENGTHEN AND PRUNING PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The controller can strengthen assumptions, filter regions or transfer constraints between related tasks. Those operations may be useful, but change which executions or solutions remain under consideration.

**Productive reconstruction.** Keep hard problem constraints, soft search choices and branch assumptions separately named. A conditional contradiction can prune its branch; a heuristic ordering can prioritize without pruning. Reuse a repair schema with refreshed applicability.

**Boundary.** Dropping a difficult branch is not validation of the original universal claim. A globally true learned constraint and a locally useful heuristic require different publication and consumer rules.

**Related:** RC-002–010, RC-016, RC-219–221.

### RC-344 — The learned-strategy vocabulary is richer than the observed trace format
**Source:** B pp. 318–352; J pp. 76–77.  
**Historical evidence class:** STRATEGY SCHEMAS, HYPOTHESISPOOL AND LEARNED-PATTERN REPORTS.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.  
**Priority/timing:** HIGH positive source-recovery lead.

**Source account.** The sources propose arbitrary conditions, composition, mutation, abstraction into reusable vocabulary and catalog gaps. Their trace/report examples often reduce this to a few fixed labels and successful quality counters.

**Productive reconstruction.** Trace the actual proposal interpreter and parameter transport. A useful learned construction can expand into known semantics, support modular checking, and later gain a class-level theorem. Novelty should identify an actual new combination or applicability distinction.

**Boundary.** Untried candidates are not failed candidates. Many generated names are not many new algorithms. The richer intended mechanism should not be dismissed because its first trace projection was inadequate.

**Related:** RC-024–028, RC-054–055, RC-170–178, RC-231–234.

### RC-345 — A metric of policy certainty is not a publication criterion for executable artifacts
**Source:** B pp. 271–290, 339–348; J pp. 41–50, 76–80.  
**Historical evidence class:** CRYSTALLIZATION/JIT-AOT/STOPPING PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH.

**Source account.** Low entropy or apparent structural stability is used to trigger compilation, proof freezing or a move from JIT exploration to AOT execution.

**Productive reconstruction.** Let a policy decide that a candidate is worth attempting. Publication still requires the appropriate code, semantic and runtime checks; its success is a different event from reduced uncertainty in the selection policy.

**Boundary.** JIT versus AOT is an execution/delivery choice, not a scale from untrusted to proven. A deterministic compiler can deterministically publish a wrong candidate unless the required validation boundary exists.

**Related:** RC-033–038, RC-074, RC-112–118.

### RC-346 — Keep mathematical recognition results richer than one winning label
**Source:** B pp. 291–307, 330–341; R pp. 182–195; J pp. 51–60.  
**Historical evidence class:** CLASSIFIER/ALGORITHM-REGISTRY PROPOSALS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The sources alternate between classifying a problem into a single tree/metric/category and a portfolio in which several representations contribute useful results.

**Productive reconstruction.** Retain direct fits, restrictions, relaxations, modes and reformulations with their separate consumers. A weak sufficient recognizer can establish one useful capability without deciding the strongest possible classification.

**Boundary.** Failure to establish a richer property does not refute a weaker useful one. Conversely, a percent score or a name match does not create the applicability theorem.

**Related:** RC-008, RC-013, RC-197–205, RC-257–259.

### RC-347 — Search may explore unvalidated intermediates while publishing only a checked endpoint
**Source:** B pp. 258–270, 308–317; J pp. 61–75.  
**Historical evidence class:** EGRAPH/PRIVATE SEARCH AND VALIDATOR PLANS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.  
**Priority/timing:** HIGH.

**Source account.** The conversations swing between proving every small step and treating all proposals as safe because they enter an e-graph. The earlier private-final-check design remains a useful alternative.

**Productive reconstruction.** Permit a bounded candidate generator under tool-safety controls, then establish the required predecessor-to-endpoint relationship before publication. Individually certified steps are another route and can reduce endpoint-check cost.

**Boundary.** The temporary search representation cannot expose unsound equalities to trusted consumers, nor use a weaker property-preservation check as whole-program equivalence. OriginalRetained remains legitimate for optional search.

**Related:** RC-079, RC-087, RC-245, RC-264.

### RC-348 — Source-to-target views should expose meaningful omissions, not fill them with defaults
**Source:** B pp. 258–270, 323–348; R pp. 195–204; J pp. 51–75.  
**Historical evidence class:** CONVERTER/FFI/ESTIMATOR FALLBACKS.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** Displayed fallbacks include default i64 for unknown FFI type tags, default input sizes, absent mathematical mappings and mock graph metrics. These occur at different boundaries but share a risk of producing plausible output after losing meaning.

**Productive reconstruction.** Preserve unresolved subjects and partial answers where consumers permit them. Reject malformed executable authority where they do not. A residual term, unavailable measurement and unsupported target each carry different useful information.

**Boundary.** Default policy is legitimate only when the contract defines it and its consequences. A default scalar or True result cannot manufacture the missing semantic relationship.

**Related:** RC-013, RC-045, RC-083, RC-260–268.

### RC-349 — Preserve the owner’s session-environment meaning across cross-branch handoffs
**Source:** B pp. 269–270; shared introductions B pp. 1–6, R pp. 1–4; J pp. 1–8.  
**Historical evidence class:** EXPLICIT MG/PSG/SSG QUESTION + ASSISTANT REDEFINITION.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.  
**Priority/timing:** HIGH for graph-design lineage.

**Source account.** When asked how the optimizer relates to MasterGraph/PSG/SSG, the response says the terms appear project-specific, describes PSG as the parser’s syntax graph, and guesses SSG means System/Static/Scope Structure Graph or final linked assembly.

**Productive reconstruction.** Retain this as a precise episode of lost design context. Future recovery keeps the shared mathematical corpus, pinned session-available environment, program commitments, and temporary search work distinct, even if implementation storage is shared.

**Boundary.** The invented expansions are not competing owner decisions. The old opening two-graph account also cannot delete the later intended session role merely because it appears in more copied pages. This record preserves the discrepancy without rewriting historical text.

**Related:** RC-048, RC-192–195, RC-262.

### RC-350 — Lean recovery includes both bundled structures and operation-parameterized laws
**Source:** B pp. 173–180; R shared source/documentation tranche pp. 1–96.  
**Historical evidence class:** REPORTED EXPORTER REPAIR + API/PATH DETAILS.  
**Disposition:** HISTORICAL-POINTER; RECOVER-INTERFACE.  
**Priority/timing:** HIGH for exact exporter recovery.

**Source account.** The context notes report discovering bundled operation/law fields alongside compositional classes such as Std.Associative whose operation is a parameter. They report getStructureFields-based lookup and 99 operation-to-law links after the correction.

**Productive reconstruction.** Recover the exporter mapping for both forms and inspect exact declarations, field projections, parameters and theorem dependencies. This is a concrete lead for preserving more mathematical content without guessing from operation names.

**Boundary.** The counts and API descriptions are reported evidence, not independent proof of every imported statement. A successful extraction is not yet an admitted cross-foundation translation or executable realization.

**Related:** RC-083–086, RC-204, RC-259, RC-267.

### RC-351 — A method needs the actual problem pattern as well as laws of its operations
**Source:** B pp. 179–180; J pp. 72–75.  
**Historical evidence class:** ABDUCTIVE CLASSIFIER/TRANSFORMER EXAMPLE.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.  
**Priority/timing:** HIGH.

**Source account.** The ALP example selects a closed-form sum-of-squares transformation from associativity and Nat::add properties attached to a Summation category. The surrounding expression supplies the square summand and exact range, but those relationships are not captured by the displayed prerequisite list alone.

**Productive reconstruction.** Preserve exact match bindings and the theorem relating that particular summand, bounds and accumulator to the candidate. Algebraic laws help discharge part of the applicability question; structured pattern correspondence supplies another part.

**Boundary.** Associativity of addition does not establish a closed form for every loop using addition. A method catalogue can still automate the correct match; it must not treat generic property inclusion as the complete equivalence proof.

**Related:** RC-087, RC-125–126, RC-258–259, RC-267.

# 34. Constructive synthesis: what the era was trying to make possible

## 34.1 A partial computation can produce useful knowledge before it produces an answer

**Historical basis:** B330–341, B349–352, J76–77; RC-273, RC-307, RC-331. The user explicitly asks for observations extracted while an algorithm runs, decisions about switching, and information translated into the next representation or algorithm. The generalized specification then offers a particularly useful list: **Seed, Order, Filter, Bound, Decompose, Validate, Learn**.

The productive reconstruction is a system of typed contributions. A component need not return an equivalent problem or a complete solution to be useful. It may provide an incumbent, an order in which another solver explores, a conditional exclusion, a lower bound, a decomposition interface, a candidate check, or a retained conditional constraint.

For each contribution, identify the exact original request, producer subject and execution prefix, content produced, validity conditions, intended consumer, and any justification for transport. A heuristic order can be helpful without proving optimality. A filter that removes solutions needs a stronger relationship. A bound may advance an optimality certificate without changing the incumbent at all.

A first useful experiment need not learn the controller. Fix two real algorithms and one transfer, stop or step the first at a declared point, check the transferred content, and compare the second with and without that content under matched total work. Once the mechanism is faithful, explore policies that decide when to acquire it. This preserves the owner’s desire for imaginative search while giving it an actual executor and independent result check.

The reported quality multipliers are therefore a decisive implementation lead. They measure the placeholder’s chosen formula, not a changed tour. Restore or rebuild the actual operation before interpreting a growing quality field as algorithmic improvement. That does not prohibit predictive surrogates; it requires naming them and validating the task claim elsewhere.

## 34.2 Modes make relational semantics useful without promising general inversion

**Historical basis:** R194–195; RC-314. This branch contains a rare explicit reversal: the systems reviewer initially treats enumeration as forbidden constraint solving, then accepts the distinction after a concrete mode-based proposal.

One relation can support different executable questions. For list concatenation, all-input checking asks whether three supplied lists satisfy the relation. Two-input computation supplies the concatenation. Output/input enumeration can supply admissible splits through a separately provided implementation. A mathematical relation does not automatically contain all of those procedures, but it can identify their shared semantic subject.

The architecture can retain a mode’s bound inputs, outputs, solution multiplicity, domain, ordering/duplicate policy, termination, failures, effects and realization. A mode can remain unavailable while another is useful. This is a stronger long-term target than either “all relations are Boolean functions” or “relation semantics implies a universal solver.”

Mercury is a primary-source precedent for explicit modes and distinct solution-cardinality categories (EXT-BRJ-01). It also provides an important qualification: those cardinality categories are stated for calls that return without exceptional/fatal outcomes. Do not turn `det` into a universal termination guarantee. Nor should the historical assertion of no backtracking be applied indiscriminately to Mercury’s operational semantics.

No mode checker, new public syntax, dynamic dictionary or enumeration capability is installed by this recovery. The valuable immediate decision is to avoid closing off the semantic interface just because the first implementation supports only one mode.

## 34.3 The Context construction has a legitimate algebraic interpretation

**Historical basis:** J48–49 and J69–71; RC-326. Unlike a claim based only on a name, the displayed Context construction gives a unit and bind with pointwise multiplication of contextual weights.

Let W be a monoid of weight functions on a fixed context set, with pointwise product and constant-one identity. Put T(A)=W×A. Define:

```text
pure(a) = (1, a)
(w, a) >>= f = (w · v, b), where f(a) = (v, b)
```

Left identity and right identity follow from the identity in W; bind associativity follows from associativity of multiplication in W and purity of the continuations. The reference probe uses nonnegative rational-valued functions on two contexts, avoiding rounding complications.

This is a positive recovery: there is a lawful writer-style reading of the supplied construction. It does not show that normalizing probabilities, choosing one candidate, mutating context, or pruning strategies obeys the same laws. Those operations can be separately meaningful rather than smuggled into this bind.

The useful compiler/research application is compositional accumulation of an explicitly chosen contextual weight account. Whether that account predicts useful decisions remains an experiment. Mathematical lawfulness of the accumulator is not scientific validity of its weights.

## 34.4 A sheaf-inspired consistency engine needs the declared maps, not geometric vocabulary alone

**Historical basis:** B339–343 and J41–50; RC-320–325. The positive role is local-to-global consistency across representations whose interfaces really support the selected mathematical construction.

Specialize the displayed coboundary to two scalar vertices (u,v), one restriction R=2, and residual δ(u,v)=2u−v. Then, in that vertex order,

\[
L=\delta^*\delta=\begin{pmatrix}4&-2\\-2&1\end{pmatrix},
\qquad E(u,v)=(2u-v)^2.
\]

The displayed assembly algorithm assigns R*R to the other diagonal while using the stated coboundary convention; at R=2 it produces [[1,−2],[−2,4]]. The valid section (1,2) has energy zero in the first account and nine in the second. This is a concrete consistency check, not an argument from authority. P4 tests the specialization.

There are two further boundaries. First, a homogeneous linear system has a zero section; reaching zero energy does not solve arbitrary Boolean or integer constraints. Second, a vector of numbers is not automatically a vector-space representation of the original solution set. Add the actual boundary, integrality, normalization and recovery obligations before claiming problem feasibility.

The distinction does not make the engine useless. It can supply a residual, a relaxation, a synchronization relation or a heuristic signal under its real contract. The spectral-sheaf literature concerns specified sheaves of vector spaces and their operators; it is not a blanket theorem about any list of problem representations (EXT-BRJ-07).

For partial-function composition, the same interface discipline yields a simple useful correction:

\[
\operatorname{Fail}(A;B)=\operatorname{Fail}(A)\cup
\{x\in\operatorname{Dom}(A): A(x)\in\operatorname{Fail}(B)\}.
\]

P8 checks all 81 pairs of partial functions on two values. The downstream failure set must be pulled back through the successful action of A. This gives a reusable exact rule within its limited result model, rather than abandoning composition because the historical union formula was wrong.

## 34.5 A portfolio can preserve options that no weighted sum selects

**Historical basis:** B271–280; RC-311. For minimized cost pairs (0,4), (3,3), and (4,0), every point is nondominated. With positive weights normalized to (w,1−w), the middle point has scalar cost three, while the cheaper endpoint has cost at most two. No such weighted sum selects the middle.

But with independent caps of three on both coordinates, only the middle is feasible. Therefore a scalar winner can lose a useful implementation that a later consumer would select. P5 demonstrates the finite case; the inequality supplies the general argument for these points.

This does not imply retaining an unbounded Pareto frontier or solving all compiler planning exactly. It supports explicit policy about objectives, cap constraints, pruning, estimated versus established cost and decision timing. A bounded diverse set of candidates can be more useful than one supposed universally best representative.

This fits the existing boundary-conditioned-composition direction. Keep alternatives until the relevant surrounding conditions are known, and discard them through a relation strong enough for the requested consumer. Mathematical soundness, proof cost, runtime cost and review priority need not share one scalar.

## 34.6 Structural filters and local decomposition are positive fast paths

**Historical basis:** J14–20, R160–186, J51–60; RC-296, RC-308–309. The right response to an incomplete structural recognizer is not “never use it.” It is to give its output the strength it establishes.

P3 compares K3,3 and the triangular prism. Both have six vertices of degree three, and ordinary color refinement from a uniform initial color leaves matching histograms. They are not isomorphic: the prism has triangles and K3,3 does not. Exhaustive bijections confirm the negative; a relabeling supplies the positive.

The fingerprint is useful for retrieval and screening. It is not a complete identity. An exact check of the candidate relation can follow it. An approximate candidate match may also guide search where the consumer accepts that weaker information.

P2 supplies the complementary locality lesson: eleven of twelve vertices have harmless singleton components, but the twelfth has a self-loop. A whole-DAG claim is false even though most of the graph is acyclic. The large acyclic part can still receive an appropriate local method; the cyclic component needs its own treatment. The condensation’s structure is not the structure of every component.

These two examples preserve the most productive form of SRE: identify the actual useful relationship at the right scope, then choose the algorithm whose hypotheses it meets.

## 34.7 Guidance must not shrink a validation claim invisibly

**Historical basis:** J62–63; RC-332–334. The displayed BMC procedure uses experimental hints to add property constraints to its later supposedly exhaustive search. An UNSAT result then describes the constrained formula. Without a completeness or coverage argument, it does not establish absence of counterexamples throughout the original bounded domain.

P1 makes the issue finite and explicit. Search {0,1,2,3} in an eight-element domain; the violating input is seven. The guided region has no counterexample. The original domain does. Checking both disjoint pieces with complete coverage can recover a valid stronger conclusion.

Guidance can order solver decisions, nominate promising regions, or accelerate counterexample search. It cannot change the statement without recording the change. A seed that changes an assumption is different from a search hint that changes only exploration order. The CPROVER material provides the corresponding reminder about bounded unwinding and its explicit completeness checks (EXT-BRJ-02).

The CEGAR loop needs the same discipline: after removing a spurious abstract counterexample, retry the same query under the refined abstraction instead of skipping to the next bound. Failure to concretize is not automatically a proof of spuriousness if the concretizer itself is incomplete or interrupted.

These are highly actionable contract tests for future research admission. They do not require a universal decision procedure.

## 34.8 Learn on a faithful executor; let uncertainty choose experiments rather than prove programs

**Historical basis:** B323–352, J17–20 and J61–77; RC-317–340. The intended controller can make adventurous proposals. The publication boundary should remain independent of how confident its proposal generator feels.

Three calibration tests are especially revealing. Temperature alone can lower Gibbs entropy with the candidate pool unchanged. A translated cost vector changes a coefficient of variation even when the ordering and gaps are preserved. The displayed confidence function gives the same increasing score to all-failure and all-success histories of equal length. P6 and P11 demonstrate these specific behaviors.

None prohibits entropy, CV, description length or predictive metrics. It means the question must be fixed: uncertainty of which distribution, dispersion of what scale, probability or frequency of which event, and benefit for which task? A measure of policy certainty is not optimality of its choice.

The repair is constructive. Keep the actual state/action/result; record the observations that informed selection; distinguish untried, failed and successful actions; compare interventions under matched work; and reserve held-out cases. A cheap imperfect sensor may be excellent when it improves a checked method after paying its cost. It need not be called an exact hardness measure or universal information value.

# 35. Cross-branch lineage and opportunities for exact source recovery

| Mechanism | Source trajectory | Recovery conclusion |
|---|---|---|
| Self-hosting | Initial “self-hosting” label; parsing milestones; Cyborg FFI plan; later trampoline claim | Track distinct executable rungs, not one percentage of source written in Loom |
| Curry/primitive calls | Missing target; ABI mismatch; proposed wrappers; later diagnosis retracted | Target completeness and exact ABI are different tests |
| Capture representation | Flat-versus-linked and deep-copy arguments circulate | Recover valid contracts and measured alternatives, not a “purity” decree |
| Categorical substrate | Surface/Categorical enum, LCG introduction, LCG deletion, universal-property discussion | Preserve typestate and semantics; verify every consumer before simplifying storage |
| E-graph integration | Bounded runner called acyclic; lossy bridges; malformed Compose application; returned-root gap; later explicit codegen consumption | Separate formation, equality, search policy, extraction and publication |
| Mathematical libraries | Bundled/compositional Lean law extraction reports; laws-as-nodes; operation support indexes | Recover exact declaration and field mappings, not counts as proof |
| Relations | Check-only veto; explicit-mode counterproposal; reviewer retracts universal veto | Keep compute/check/enumerate as separately realized capabilities |
| Solver cooperation | Portfolio/blackboard designs; Seed/Order/Filter/Bound/Decompose/Validate/Learn; quality multipliers; user correction | Preserve owner’s in-process exchange, then verify its real executor |
| Research geometry | Sheaf/Hodge/entropy vocabulary; concrete maps, matrices and proxies | Recover bounded operators and test fidelity before scientific claims |
| Validation | Empirical tiers, property-guided BMC and CEGAR | Guidance and evidence scope must remain separate |
| SSG | Owner asks how existing graph roles participate; response invents System/Static/Scope meanings | Record loss of context, not a replacement design decision |
| Later “complete” reports | Shared reports repeatedly forwarded; final Jenkins trampoline result | Seek exact later source; do not count repetitions as independent corroboration |

## 35.1 Specific code and documentation leads

- `tools/lean_exporter/Exporter.lean`: bundled fields versus operation-parameterized laws; exact projection/substitution; the reported 99 operation-law links.
- `src/compiler/categorical_elaboration.rs`, `src/codegen/categorical_backend.rs`, trampoline/compiler helpers: declared source/target, captures, target lookup, argument packing and code registration.
- `src/egraph/language.rs`, `rules/bridge.rs`, `analysis.rs`, converter and extraction routines: actual interpretation of Compose versus Apply; metadata reconstruction and accepted-root use.
- `src/mae/pipeline.rs`, `pattern_classifier.rs`, `transformation_engine.rs`, `AlgorithmSelector`: requirement consumption, actual pattern bindings, cost model and codegen handoff.
- `src/loomlab/confidence/tier2_bmc.rs`, `tier3_sketch.rs`: scope changes introduced by guidance; concretizer outcomes; bounded claims versus proof promotion.
- `src/loomlab/tsp_mapping.rs`, the blackboard executor and `AtomicModel::interpret_generator` lead: whether published results come from executed operations rather than fixed quality transformations. No exact ready implementation of that interpreter is established here.
- `src/loomlab/metrics.rs`, canonicalization strategies and entropy/weight producers: representation fidelity, exact quantity, units, interval/error and acquisition cost.
- The reported later trampoline tests and AOT build path: find code, build inputs and the actual consumer, rather than restoring the opening static table’s “implemented” labels.

These are source-located leads, not an instruction to restore obsolete names or modules. Renamed or simplified implementations can realize the same useful mechanisms.

# 36. Implications for the current design work

## 36.1 Capture now where a present interface could lose information

**Research exchanges.** Give Seeds, Orders, Filters, Bounds, Decompositions, Validation and Learned constraints explicit result kinds or consumer contracts where existing records support them. They need not share one giant enum or graph.

**Relation capabilities.** Keep representation, predicate checking, forward computation and enumeration distinct. A future explicit mode can be unavailable without deleting the mathematical relation.

**Change and publication.** Keep selected input identity, occurrence/declaration scope, residual requirements and accepted output tied together. The later sources strengthen the need for current support-sensitive refresh rather than only repeating it.

**Checking scope.** A method may prioritize where to search; a guarantee must name what was checked. Add the bounded-guidance discriminator to the future checker contract. Do not silently interpret confidence thresholds as exact proof.

**Quantities.** Keep task objectives, policy scores, mathematical invariants, empirical measurements and estimates distinct. A source identity or exact rational calculation does not make an empirically chosen metric an exact scientific truth.

**Current ADR lineage.** Add the historical left-to-right statement and concrete ABI/erasure counterexamples as decision evidence, not automatic selections. Preserve precise predecessor authority. The source’s named persona approvals do not authorize current work.

## 36.2 Retain ambition without adding preview prerequisites

Continue direct recognition, permissible structural fit, checked construction and reformulation as complementary routes. Let local algorithms supply partial useful knowledge; let learned composition propose new combinations beyond the initial catalogue. Where a reusable law or construction can reduce repeated checking, preserve it positively.

The ordinary compiler does not need a sheaf blackboard, learned governor, universal relation enumerator, SmoothE implementation, or whole Mathlib ingestion to support the selected preview. Conversely, their deferral should not delete the future role from the design account.

The relevant source-based question is: **what exact near-term interface would become wrong or expensive to replace if this distinction were omitted?** If no such interface is being frozen, retain the proposal and its next discriminating experiment without manufacturing a W2 blocker.

## 36.3 MG / SSG / PSG

MG retains reusable mathematical definitions, construction theorems, methods and appropriately qualified claims. The pinned SSG environment determines available imported mathematics and selection policy. A session workspace can hold generated candidates, transient measurements and checked local discoveries. PSG retains a program’s exact commitments and dependencies.

The historical universal blackboard does not replace those roles. A metric result about a live solver run is not an MG theorem merely because it shares storage with one. A new local insight can become useful through an explicit session extension or package without silently changing an already resolved program. Keep the richer cooperative session ambition; reject the accidental narrowing of SSG to a rule cache or parser graph.

# 37. Narrow external comparisons checked in this increment

These sources clarify specific historical references or mathematical claims. They are not additional contents of the PDFs, not Loom implementation evidence, and not a full literature survey. No external code or proof-assistant development was executed.

**EXT-BRJ-01 — Mercury Language Reference, Determinism.** The official manual gives mode-specific solution cardinalities, examples of input/output modes, and separate committed-choice treatment. Its cardinality classification is qualified to calls returning without exceptions/fatal errors; it is not a universal termination claim. URL: `https://mercurylang.org/information/doc-latest/mercury_reference_manual/Determinism.html`.

**EXT-BRJ-02 — CPROVER Manual, Loop Unwinding.** The manual explains bounded unwinding and why insufficient unwinding can miss bugs; explicit unwinding assertions support a completeness question. This is a comparison for the historical BMC claim, not evidence that its custom encoder is faithful. URL: `https://www.cprover.org/cprover-manual/cbmc/unwinding/`.

**EXT-BRJ-03 — Jiatu Li, On the Time Complexity of Feasible Proofs, ECCC TR25-187 (2025).** The report defines a quantitative measure for proofs in Cook’s PV through a fixed propositional translation and proves a feasibility hierarchy theorem. This limited domain must not be generalized into a claim about every proof-carrying compiler. Publication abstract and record checked, not a fresh verification of the full theorem. URL: `https://eccc.weizmann.ac.il/report/2025/187/`.

**EXT-BRJ-04 — Koehler, Trinder and Steuwer, Sketch-Guided Equality Saturation, arXiv:2111.13040v2 (2022).** A genuine research route for guiding rewrite search through sketches. Its presence supports recovering the guided-search idea; it does not prove the historical automatic greedoid-classification claim. URL: `https://arxiv.org/abs/2111.13040`.

**EXT-BRJ-05 — Sun, Zhang and Ni, E-Graphs as Circuits, and Optimal Extraction via Treewidth, arXiv:2408.17042v2 (2024).** The abstract states a parameterized extraction algorithm with time `2^{O(w^2)} poly(w,n)`. This is a specific e-graph extraction problem and cost model, not globally fastest-program synthesis. URL: `https://arxiv.org/abs/2408.17042`.

**EXT-BRJ-06 — Cai, Yang, Deng, Yu and Zhang, SmoothE: Differentiable E-Graph Extraction (ASPLOS 2025).** Author/institution pages confirm the actual publication and a differentiable extraction method aimed at complex cost models and GPU acceleration. No global optimality or Loom integration is inferred. URLs: `https://research.nvidia.com/labs/electronic-design-automation/publication/deng2025smooth/` and `https://zhang.ece.cornell.edu/news/smoothe_asplos_bpa.html`.

**EXT-BRJ-07 — Hansen and Ghrist, Toward a Spectral Theory of Cellular Sheaves, arXiv:1808.01513v2.** The paper’s stated setting is cellular sheaves of vector spaces and Hodge-Laplacian relationships. It supports studying a well-defined linear model, not declaring arbitrary heterogeneous solution objects a vector-space sheaf. URL: `https://arxiv.org/abs/1808.01513`.

# 38. New independent reference probes

These twelve standard-library Python probes are new reviewer constructions. They were executed twice with byte-identical output. They do not run the historical compiler, current Loom, the named solver packages, Mercury, Lean, Isabelle, or R1’s recent five-probe package.

| Probe | Positive mechanism | Discriminator / scope |
|---|---|---|
| P1 | Complete finite partition coverage | Guided subset misses an outside counterexample |
| P2 | Local SCC-specific treatment | More than 90% harmless vertices does not imply a DAG |
| P3 | Relabel recognition plus exact check | K3,3 and prism collide under the stated color filter |
| P4 | Energy derived from a declared restriction | Swapped diagonal fails a genuine section; zero is not every goal |
| P5 | Contextual Pareto choice | Unsupported weighted-sum point is the only cap-feasible choice |
| P6 | Exact two-state stationary distribution and calibrated metrics | Temperature/translation change summaries without new candidates |
| P7 | Pointwise-weight writer composition | Laws checked in a restricted exact-rational family, not arbitrary selection |
| P8 | Failure preimage under sequential composition | Untransported union selects the wrong original input |
| P9 | Explicit occupancy and correct rehash | Resize-only loses a colliding key; zero remains a valid key and value |
| P10 | Signed CNF interpretation | Unsigned incidence identifies a satisfiable and an unsatisfiable case |
| P11 | Exact range formula and score audit | Inclusive/half-open mismatch; successes and failures ignored by the literal confidence formula |
| P12 | Scoped agreement and discriminating input | Shared support/current samples do not establish equivalent claims |

P6 uses ordinary host floating arithmetic only to illustrate the change in Gibbs entropy and coefficient of variation. Its transition/stationarity calculation is exact rational. This is not a proposed Loom Real implementation. All other examples use finite sets, integers or exact rational arithmetic. Finite tests support the named examples; the displayed general algebraic arguments stand or fall independently of the test count.


## 38.1 Complete reference source

Run with ordinary Python 3.10 or later, without additional packages:

```text
python brj_reference_probes.py --output brj_reference_results.json
```

The script uses explicit checks that remain active under optimized Python. Its source hash is `a99029d5c69286a98cf4c0f7445b731ba1c0af2f67d2d2c816bfb255da34664d`.

<!-- BRJ_REFERENCE_PROBES_BEGIN -->
```python
#!/usr/bin/env python3
"""New finite illustrations for concurrent Bertram/Reginald/Jenkins mining.
Not extracted historical code, Loom conformance, benchmark, or universal proof.
All domains are explicit. Standard library only. Run without network.
"""
from __future__ import annotations
import argparse
from fractions import Fraction as F
from itertools import permutations, product
import hashlib, json, math
from pathlib import Path


def require(ok: bool, message: str) -> None:
    if not ok:
        raise AssertionError(message)


def guidance_scope() -> dict:
    domain = set(range(8))
    stress = {0, 1, 2, 3}
    bad = lambda x: x == 7
    require(not any(map(bad, stress)), 'stress control')
    require(any(map(bad, domain - stress)), 'missing outside counterexample')
    # Complete split is useful when every piece is actually checked.
    covered = stress | (domain - stress)
    require(covered == domain, 'incomplete partition')
    require(all(x + 0 == x for x in covered), 'positive complete finite check')
    return {'domain': sorted(domain), 'stress_scope': sorted(stress),
            'stress_has_no_counterexample': True, 'outside_counterexample': 7,
            'complete_partition_positive': True,
            'scope': 'finite analogue of assumption-scoped validation; not CBMC'}


def local_scc() -> dict:
    vertices = tuple(range(12))
    edges = {(11, 11)}
    # Reachability-based SCC reference is intentionally simple.
    reach = {(v, v) for v in vertices} | edges
    for k in vertices:
        reach |= {(i, j) for i in vertices for j in vertices
                  if (i, k) in reach and (k, j) in reach}
    groups = []
    remaining = set(vertices)
    while remaining:
        v = min(remaining)
        group = {w for w in remaining if (v, w) in reach and (w, v) in reach}
        groups.append(group); remaining -= group
    cyclic = [sorted(g) for g in groups if len(g) > 1 or any((v,v) in edges for v in g)]
    require(cyclic == [[11]], 'cyclic local component lost')
    require(F(11, 12) > F(9, 10), 'majority control')
    return {'vertices': 12, 'acyclic_singleton_fraction': '11/12',
            'greater_than_90_percent': True, 'whole_graph_is_dag': False,
            'cyclic_components': cyclic,
            'productive_result': 'use local acyclic treatment without erasing cyclic component'}


def graph_filter() -> dict:
    a = {tuple(sorted((i,j))) for i in range(3) for j in range(3,6)} # K3,3
    b = {(0,1),(1,2),(0,2),(3,4),(4,5),(3,5),(0,3),(1,4),(2,5)} # prism
    def adjacent(edges, v):
        return [w if v == u else u for u,w in edges if v == u or v == w]
    # Joint color refinement prevents unrelated color-number conventions.
    colors = [[0]*6, [0]*6]
    for _ in range(6):
        keys = [[(colors[g][v], tuple(sorted(colors[g][w] for w in adjacent(e,v))))
                 for v in range(6)] for g,e in enumerate((a,b))]
        palette = {k:i for i,k in enumerate(sorted(set(keys[0]+keys[1])))}
        colors = [[palette[k] for k in row] for row in keys]
    require(sorted(colors[0]) == sorted(colors[1]), 'expected WL collision')
    def image(edges, p): return {tuple(sorted((p[u], p[v]))) for u,v in edges}
    iso = [p for p in permutations(range(6)) if image(a,p) == b]
    require(not iso, 'nonisomorphic control failed')
    relabel = (2,0,1,5,3,4)
    c = image(a,relabel)
    require(any(image(a,p)==c for p in permutations(range(6))), 'positive relabel failed')
    def triangles(e):
        return sum(all(tuple(sorted(z)) in e for z in ((i,j),(j,k),(i,k)))
                   for i in range(6) for j in range(i+1,6) for k in range(j+1,6))
    return {'graphs': ['K3,3','triangular prism'], 'color_refinement_histograms_equal': True,
            'permutations_checked_for_negative': 720, 'isomorphic': False,
            'triangle_counts': [triangles(a),triangles(b)], 'relabel_positive': True,
            'productive_result': 'fingerprint as candidate filter followed by exact scoped check'}


def sheaf_residual() -> dict:
    delta = lambda u,v: 2*u-v
    correct = lambda u,v: 4*u*u-4*u*v+v*v
    swapped = lambda u,v: u*u-4*u*v+4*v*v
    checks=0
    for u,v in product(range(-4,5), repeat=2):
        require(delta(u,v)**2 == correct(u,v), 'coboundary/energy disagreement'); checks+=1
    require(correct(1,2)==0 and swapped(1,2)==9, 'matrix discriminator')
    require(correct(0,0)==0, 'homogeneous zero section')
    require(not (0 == 1), 'goal constraint example')
    return {'restriction_equation': '2u-v=0', 'correct_matrix': [[4,-2],[-2,1]],
            'swapped_matrix': [[1,-2],[-2,4]], 'energy_checks': checks,
            'valid_section': [1,2], 'swapped_energy': 9,
            'zero_energy_not_arbitrary_goal_satisfaction': True,
            'productive_result': 'derive energy from declared maps; add actual boundary/domain constraints'}


def pareto_frontier() -> dict:
    pts=[(0,4),(3,3),(4,0)]
    def dominates(p,q): return all(a<=b for a,b in zip(p,q)) and p != q
    require(not any(dominates(p,q) for p in pts for q in pts), 'not antichain')
    # With positive linear weights normalized to sum 1, middle cost is 3;
    # min(endpoint costs) <= 2, so the middle is never selected.
    for k in range(101):
        w=F(k,100)
        require(min(4*w,4*(1-w)) < 3, 'unsupported-point control')
    feasible=[p for p in pts if p[0]<=3 and p[1]<=3]
    require(feasible == [(3,3)], 'budget-selected middle lost')
    return {'pareto_points': pts, 'unsupported_middle': [3,3],
            'budget_caps': [3,3], 'only_budget_feasible': feasible,
            'weight_samples': 101, 'general_argument': 'min(4w,4(1-w)) <= 2 < 3',
            'scope': 'two exact minimized costs; no runtime measurement'}


def thermal_metrics() -> dict:
    p=((F(19,20),F(1,20)),(F(1,5),F(4,5)))
    def advance(v): return tuple(sum(v[i]*p[i][j] for i in range(2)) for j in range(2))
    uniform=(F(1,2),F(1,2)); stationary=(F(4,5),F(1,5))
    require(advance(stationary)==stationary and advance(uniform)!=uniform,'stationarity')
    energies=(0,1)
    def entropy(beta):
        ws=[math.exp(-beta*x) for x in energies]; z=sum(ws)
        ps=[x/z for x in ws]
        return -sum(x*math.log2(x) for x in ps)
    h0,h2=entropy(0),entropy(2)
    require(h2<h0,'temperature contrast')
    cv=lambda xs: math.sqrt(sum((x-sum(xs)/len(xs))**2 for x in xs)/len(xs))/(sum(xs)/len(xs))
    require(cv([100,101])<cv([1,2]),'translation-sensitive CV')
    return {'transition': [[str(x) for x in row] for row in p],
            'uniform_next': [str(x) for x in advance(uniform)],
            'stationary': [str(x) for x in stationary],
            'entropy_at_beta_0': round(h0,12), 'entropy_at_beta_2': round(h2,12),
            'candidates_and_energies_unchanged': True,
            'cv_translation_changes': True,
            'scope': 'stationarity exact rational; Gibbs entropy illustrative floating evaluation, not Loom Real'}


def context_writer() -> dict:
    # W = nonnegative rational weight functions on two contexts, pointwise multiplication.
    unit=(F(1),F(1))
    multiply=lambda a,b: tuple(x*y for x,y in zip(a,b))
    pure=lambda x:(unit,x)
    bind=lambda m,f:(multiply(m[0],f(m[1])[0]),f(m[1])[1])
    fs=[lambda x:((F(x),F(1)),1-x), lambda x:((F(2),F(1,2)),x), lambda x:((F(0),F(x)),0)]
    weights=list(product((F(0),F(1,2),F(1)),repeat=2)); checks=0
    for x in (0,1):
        for f in fs:
            require(bind(pure(x),f)==f(x),'left identity'); checks+=1
        for w in weights:
            m=(w,x); require(bind(m,pure)==m,'right identity'); checks+=1
            for f,g in product(fs,repeat=2):
                require(bind(bind(m,f),g)==bind(m,lambda y:bind(f(y),g)),'associativity');checks+=1
    return {'finite_law_checks':checks, 'carrier': 'nonnegative rational weights^(two contexts) x {0,1}',
            'construction': 'writer over pointwise multiplicative weight functions',
            'not_established': 'arbitrary ranking, normalization, state updates, or pruning obey these laws'}


def failure_transport() -> dict:
    vals=(0,1); tables=list(product((None,0,1),repeat=2)); checks=0
    for a,b in product(tables, repeat=2):
        fa={x for x in vals if a[x] is None}; fb={x for x in vals if b[x] is None}
        transported=fa|{x for x in vals if a[x] is not None and a[x] in fb}
        direct={x for x in vals if a[x] is None or b[a[x]] is None}
        require(transported==direct,'failure pullback');checks+=1
    a=(1,0); b=(0,None)
    correct={0}; naive={1}
    require({x for x in vals if a[x] is None or b[a[x]] is None}==correct,'negative')
    return {'function_pair_checks': checks, 'formula': 'Fail(A;B)=Fail(A) union successful-preimage_A(Fail(B))',
            'example_A': list(a), 'example_B': list(b), 'correct_failure_inputs': sorted(correct),
            'naive_untransported_union': sorted(naive), 'scope':'two-element partial functions, no effects'}


def hash_table_recovery() -> dict:
    # Explicit occupancy; new bounded reference, not historical source.
    def put(t,k,v):
        for j in range(len(t)):
            i=(k+j)%len(t)
            if t[i] is None or t[i][0]==k: t[i]=(k,v); return
        raise ValueError('full table')
    def get(t,k):
        for j in range(len(t)):
            item=t[(k+j)%len(t)]
            if item is None: return None
            if item[0]==k:return item[1]
        return None
    old=[None]*4
    for k,v in ((1,10),(5,50)):put(old,k,v)
    bad=old+[None]*4
    require(get(bad,5) is None,'resize-only should lose reachability')
    new=[None]*8
    for kv in old:
        if kv is not None:put(new,*kv)
    put(new,0,0)
    require(get(new,5)==50 and get(new,0)==0,'rehash/zero positive')
    return {'resize_without_rehash_misses_key':5,'rehash_recovers':True,
            'zero_key_and_value_supported':True,'absent_is_separate':get(new,7) is None,
            'scope':'reference linear probing with explicit occupancy and bounded search'}


def signed_cnf() -> dict:
    sat=((1,1),(1,1)); unsat=((1,1),(-1,-1))
    unsigned=lambda cs:tuple(tuple(abs(x) for x in c) for c in cs)
    def witnesses(cs):return [v for v in (False,True) if all(any(v if x>0 else not v for x in c) for c in cs)]
    require(unsigned(sat)==unsigned(unsat),'same projected representation')
    require(witnesses(sat)==[True] and witnesses(unsat)==[],'signed semantics')
    return {'formula_A':sat,'formula_B':unsat,'unsigned_incidence_equal':True,
            'A_witnesses':witnesses(sat),'B_witnesses':witnesses(unsat),
            'productive_result':'preserve literal sign and formula reconstruction alongside graph features'}


def formula_and_confidence() -> dict:
    correct=0
    for n in range(51):
        actual=sum(i*i for i in range(n))
        require(actual==n*(n-1)*(2*n-1)//6,'half-open formula');correct+=1
    old=lambda n:n*(n+1)*(2*n+1)//6
    require(old(1)!=sum(i*i for i in range(1)),'inclusive formula mismatch')
    # Literal historical estimate ignores outcome balance.
    confidence=lambda successes,failures:1-F(2,successes+failures+2)
    require(confidence(0,8)==confidence(8,0)==F(4,5),'history formula behavior')
    return {'correct_formula_cases':correct,'first_inclusive_formula_counterexample':1,
            'reported_confidence_all_failures_8':str(confidence(0,8)),
            'reported_confidence_all_successes_8':str(confidence(8,0)),
            'scope':'formula audit, not a proposed replacement statistical estimator'}


def law_incidence() -> dict:
    # Same free input/operator inventory is not logical equivalence.
    p=lambda x:x>0
    q=lambda x:x<=2
    samples=(1,2)
    require(all(p(x)==q(x) for x in samples),'sample agreement')
    require(p(3)!=q(3),'counterexample')
    return {'sampled_agreement':[1,2],'separating_input':3,
            'same_named_subject_not_claim_equality':True,
            'productive_result':'use support overlap for retrieval, check actual instantiated statements'}


def run() -> dict:
    probes={name: fn() for name,fn in (
        ('P1_guidance_scope',guidance_scope),('P2_local_scc',local_scc),
        ('P3_structural_filter',graph_filter),('P4_sheaf_residual',sheaf_residual),
        ('P5_pareto_frontier',pareto_frontier),('P6_metric_calibration',thermal_metrics),
        ('P7_context_writer',context_writer),('P8_failure_transport',failure_transport),
        ('P9_collection_recovery',hash_table_recovery),('P10_signed_cnf',signed_cnf),
        ('P11_formula_and_confidence',formula_and_confidence),('P12_law_incidence',law_incidence))}
    return {'scope':'NEW_REFERENCE_ILLUSTRATIONS_NOT_HISTORICAL_LOOM_EXECUTION',
            'status':'PASS','probe_count':len(probes),'probes':probes,
            'source_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}


def main() -> None:
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--output',type=Path)
    ns=ap.parse_args();text=json.dumps(run(),sort_keys=True,indent=2)+'\n'
    if ns.output:ns.output.write_text(text,encoding='utf-8')
    print(text,end='')
if __name__=='__main__': main()
```
<!-- BRJ_REFERENCE_PROBES_END -->

## 38.2 Observed results

Two completed runs in Python 3.13.5 produced the following byte-identical JSON. These results are limited to the stated miniature domains.

```json
{
  "probe_count": 12,
  "probes": {
    "P10_signed_cnf": {
      "A_witnesses": [
        true
      ],
      "B_witnesses": [],
      "formula_A": [
        [
          1,
          1
        ],
        [
          1,
          1
        ]
      ],
      "formula_B": [
        [
          1,
          1
        ],
        [
          -1,
          -1
        ]
      ],
      "productive_result": "preserve literal sign and formula reconstruction alongside graph features",
      "unsigned_incidence_equal": true
    },
    "P11_formula_and_confidence": {
      "correct_formula_cases": 51,
      "first_inclusive_formula_counterexample": 1,
      "reported_confidence_all_failures_8": "4/5",
      "reported_confidence_all_successes_8": "4/5",
      "scope": "formula audit, not a proposed replacement statistical estimator"
    },
    "P12_law_incidence": {
      "productive_result": "use support overlap for retrieval, check actual instantiated statements",
      "same_named_subject_not_claim_equality": true,
      "sampled_agreement": [
        1,
        2
      ],
      "separating_input": 3
    },
    "P1_guidance_scope": {
      "complete_partition_positive": true,
      "domain": [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7
      ],
      "outside_counterexample": 7,
      "scope": "finite analogue of assumption-scoped validation; not CBMC",
      "stress_has_no_counterexample": true,
      "stress_scope": [
        0,
        1,
        2,
        3
      ]
    },
    "P2_local_scc": {
      "acyclic_singleton_fraction": "11/12",
      "cyclic_components": [
        [
          11
        ]
      ],
      "greater_than_90_percent": true,
      "productive_result": "use local acyclic treatment without erasing cyclic component",
      "vertices": 12,
      "whole_graph_is_dag": false
    },
    "P3_structural_filter": {
      "color_refinement_histograms_equal": true,
      "graphs": [
        "K3,3",
        "triangular prism"
      ],
      "isomorphic": false,
      "permutations_checked_for_negative": 720,
      "productive_result": "fingerprint as candidate filter followed by exact scoped check",
      "relabel_positive": true,
      "triangle_counts": [
        0,
        2
      ]
    },
    "P4_sheaf_residual": {
      "correct_matrix": [
        [
          4,
          -2
        ],
        [
          -2,
          1
        ]
      ],
      "energy_checks": 81,
      "productive_result": "derive energy from declared maps; add actual boundary/domain constraints",
      "restriction_equation": "2u-v=0",
      "swapped_energy": 9,
      "swapped_matrix": [
        [
          1,
          -2
        ],
        [
          -2,
          4
        ]
      ],
      "valid_section": [
        1,
        2
      ],
      "zero_energy_not_arbitrary_goal_satisfaction": true
    },
    "P5_pareto_frontier": {
      "budget_caps": [
        3,
        3
      ],
      "general_argument": "min(4w,4(1-w)) <= 2 < 3",
      "only_budget_feasible": [
        [
          3,
          3
        ]
      ],
      "pareto_points": [
        [
          0,
          4
        ],
        [
          3,
          3
        ],
        [
          4,
          0
        ]
      ],
      "scope": "two exact minimized costs; no runtime measurement",
      "unsupported_middle": [
        3,
        3
      ],
      "weight_samples": 101
    },
    "P6_metric_calibration": {
      "candidates_and_energies_unchanged": true,
      "cv_translation_changes": true,
      "entropy_at_beta_0": 1.0,
      "entropy_at_beta_2": 0.527065341003,
      "scope": "stationarity exact rational; Gibbs entropy illustrative floating evaluation, not Loom Real",
      "stationary": [
        "4/5",
        "1/5"
      ],
      "transition": [
        [
          "19/20",
          "1/20"
        ],
        [
          "1/5",
          "4/5"
        ]
      ],
      "uniform_next": [
        "23/40",
        "17/40"
      ]
    },
    "P7_context_writer": {
      "carrier": "nonnegative rational weights^(two contexts) x {0,1}",
      "construction": "writer over pointwise multiplicative weight functions",
      "finite_law_checks": 186,
      "not_established": "arbitrary ranking, normalization, state updates, or pruning obey these laws"
    },
    "P8_failure_transport": {
      "correct_failure_inputs": [
        0
      ],
      "example_A": [
        1,
        0
      ],
      "example_B": [
        0,
        null
      ],
      "formula": "Fail(A;B)=Fail(A) union successful-preimage_A(Fail(B))",
      "function_pair_checks": 81,
      "naive_untransported_union": [
        1
      ],
      "scope": "two-element partial functions, no effects"
    },
    "P9_collection_recovery": {
      "absent_is_separate": true,
      "rehash_recovers": true,
      "resize_without_rehash_misses_key": 5,
      "scope": "reference linear probing with explicit occupancy and bounded search",
      "zero_key_and_value_supported": true
    }
  },
  "scope": "NEW_REFERENCE_ILLUSTRATIONS_NOT_HISTORICAL_LOOM_EXECUTION",
  "source_sha256": "a99029d5c69286a98cf4c0f7445b731ba1c0af2f67d2d2c816bfb255da34664d",
  "status": "PASS"
}
```

# 39. Source identities, preservation, and reproduction

## 39.1 Exact sources

| Source | Pages | Bytes | SHA-256 |
|---|---:|---:|---|
| Bertram(2).pdf | 358 | 8,227,419 | `9ed2e5251084486eb3cec817f1245559601661dfa5682e3abdc9b4d7dd0ac630` |
| Reginald.pdf | 204 | 6,644,192 | `dbf9a8621cf0aaf46747e95c0cfc50634c0f09093d94393d6a1a421847524281` |
| Jenkins.pdf | 80 | 1,830,151 | `108147376ff619d8309566db6578769003d0fd649a84de74d74756c086e702c6` |

The supplied R1 review is context: `Pasted markdown(20260910-211539).md`, 21,029 bytes, SHA-256 `75d2994c3dd114be62e30e0d7c832a692c9eab650791457f22ed27fa735962d4`. Its five new experiments were not rerun or relabeled as this increment’s experiments.

## 39.2 Cumulative preservation

Predecessor: `LOOM_RESEARCH_CONCEPT_RECOVERY_LEDGER_v0.1-draft.5(1).md`, 504,468 bytes, SHA-256 `5e89ce377c55d9aee94c3cb40e949af6ba241f352eb1d828b8bb842c911d061d`. The complete predecessor body beginning `## 0. Authority boundary` is retained byte-for-byte: **502,516 bytes**, SHA-256 `7e2fccefe6be7209c24c1c54a95c09f6917c365c461e7bc5f7b20c00a53abb12`. Only the opening metadata/navigation is replaced, and the new §§32–39 are appended after the preserved body. RC-001–RC-271 and their historical interpretations are not silently revised.

The new detailed headings are exactly RC-272–RC-351, in order. The machine-readable record file gives the same 80 subjects and source-page locators. There are no new records claiming ownership of R1’s contemporary review results.

## 39.3 What the checks establish

Document checks verify the exact predecessor body, source hashes, new-record inventory, paired fences in the new increment, the embedded probe source and result bytes, and the archive member inventory. Probe runs establish only the finite results and elementary constructions identified in §38. The overlap diagnostic does not establish independent corroboration or byte-exact shared source.

Probe-source SHA-256: `a99029d5c69286a98cf4c0f7445b731ba1c0af2f67d2d2c816bfb255da34664d`. Result JSON SHA-256: `f1c8979d7cf043930236e7873388c4e3942a223aab8efac08404d71ce138116e`.

The accompanying archive includes the cumulative ledger, this standalone increment, records, source/coverage inventories, overlap diagnostics, and all twelve probes in one standard-library script with observed results. It does not duplicate the source PDFs, modify the user's repository, or update governing specifications. `VALIDATION.json` and `MANIFEST.json` are documentary records, not compiler or theorem-prover certificates.

## 39.4 Next recovery actions

The next useful work is selective: find the exact executor behind the quality multipliers, the final closure/trampoline and AOT subjects, the two-form Lean exporter, and the input/output bridges for relations and e-graph candidates. Search for later repairs before classifying a historical displayed failure as persistent. Preserve shared reports as lineage rather than counting them twice.

**Recovery principle:** retain the capability, recover its actual mechanism, state its precise claim, and check what the consumer receives. Metaphor can suggest the candidate; it cannot substitute for its subject or execution.


# 40. Early-source recovery: scope, ordering and preservation

This increment mines **Old TSP.md, 1G.md and 2G.md**, retaining their exact uploaded bytes. All exported text was read, including the long forwarded specifications and embedded code sketches. There are 22 top-level user prompts in these three exports. A top-level prompt may contain several quoted speakers, prior documents and replies; it is not necessarily a single authored claim.

The owner says Old TSP is probably a couple of conversations earlier than 1G. That tentative relation is retained. No exact date or complete ordering between the actual 1G/2G conversations is inferred. The filename 1G contains quotations addressed to or attributed to 2G and 3G. “February 2025” and “September 19, 2025” are dates inside pasted documents, not verified chat dates. The updated ledger should not reorder historical evidence by the current filename labels.

The files are much easier to inspect than print-to-PDF exports, but 1G still contains entire forwarded plans in single physical Markdown lines, with escaped punctuation and flattened code layout. We preserve those lines instead of manufacturing original source files from them. `metadata/turn-index.json` gives exact turn ranges and byte positions; every new record gives source lines and, for long-line claims, a checked literal anchor with UTF-8 byte positions in `metadata/records.json`.

Several Canvas responses say “here is the document” without supplying its body. The TSP synthesis and “Loom: Design Details, Rationale & Future Directions” are therefore **missing external artifact leads**. Later quoted plans are available in their own right, not assumed to be those missing postimages. This increment does not claim the full underlying Gemini account or every Canvas was exported.

The lexical-overlap diagnostic confirms that large parts of 1G’s second roadmap are repeated: 7,778 distinct nine-token shingles occur in both L40 and L144 (95.41% of L144’s distinct shingles under the diagnostic’s stated normalization). This is evidence of overlap, not an exact code-equivalence test or independent corroboration. Repeated endorsements of a proposal do not become separate successful implementations.

**Most important owner-origin finding:** 2G L58 rejects proof-writing as the default use of Loom. The desired result is routine composition of stable, established libraries with low proof burden, and additional reasoning where it enables useful or necessary transformations. The reply’s stronger claim that everything is a one-time foundational proof or runtime proof purchase is not silently substituted for that instruction.

**Status:** historical recovery and current proposed reconstruction only. No governing specification, ADR, selected profile, compiler source, implementation baseline, adoption record or release gate is edited. The prior ledger body from `## 0. Authority boundary` through §39 is retained byte-for-byte. New records are RC-352–RC-405; records include lineage, refinements and failed claims, not 54 independent inventions.

# 41. Detailed early-source records

### RC-352 — The owner sought reusable library correctness, not proof-writing as the default workload

**Source:** `2G.md` L58; literal anchor: `proofs are unnecessary`; `2G.md` L62–L77. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** DIRECT_OWNER_CORRECTION + ASSISTANT_REINTERPRETATION.  
**Design-capture priority:** HIGH DESIGN INTENT; not a release gate.

**Source account.** The owner directly rejects the reply’s “Proof Over Compilation” emphasis: knowledgeable users composing stable proven libraries should obtain relatively effortless correctness and efficiency, with proof used when it enables useful or necessary transformations. The reply then recasts proof as foundational and opportunistic.

**Present assessment / proposed reconstruction.** Preserve the explicit correction ahead of the copied handoff’s rhetoric. Reusable contracts and automated checking can remove repeated user proof work while retaining actual-use, realization and compilation obligations. “No new proof from the user” is not “no checking,” and library law satisfaction is not fulfillment of every application’s intended specification. The reply’s “one-time” and runtime-only language is an interpretation, not the owner’s full restriction.

**Next discriminating work.** Connect the present library/model/staging chapters to this historical intent. Demonstrate two ordinary clients reusing one exact checked library relationship, with one invalid actual use rejected without requiring a new universal theorem.

**Prior lineage:** RC-128, RC-177, RC-195, RC-212, RC-217.  
**New reference probes:** No execution claimed for this record.

### RC-353 — The earliest flagship sequence starts with an exact solver/controller, then a broader anytime system

**Source:** `Old TSP.md` L114; literal anchor: `purely exact meta-algorithm`; `Old TSP.md` L120–L152. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** DIRECT_OWNER_PLAN + UNSUPPORTED_ASSISTANT_PERFORMANCE_CLAIMS.  
**Design-capture priority:** HIGH FLAGSHIP APPLICATION; not a release gate.

**Source account.** The owner proposes implementing Concorde in Loom, improving its controller and toolkit without sacrificing exactness or performance, and only then pursuing the broader anytime combination. “Strictly superior” is an aspiration for nontrivial sizes, not a measured result. The response asserts future superiority without a demonstrated implementation.

**Present assessment / proposed reconstruction.** Recover a benchmark-driven exactness-preserving research programme, not a new compiler release prerequisite. Separate baseline fidelity, an improved policy, total overhead, and established optimality. The public Concorde documentation describes symmetric TSP; a nonreversible directed distance proposal therefore needs a separately specified adapter or different solver target. Do not silently read Concorde as a general asymmetric-TSP implementation.

**Next discriminating work.** First select a bounded exact reference problem and expose genuine controller decisions. Compare a proposed policy against the same working engine and inputs, accounting for analysis/checking costs. Treat source reuse and licensing as a separately checked integration choice.

**Prior lineage:** RC-174, RC-214, RC-268, RC-273, RC-274.  
**New reference probes:** No execution claimed for this record.

### RC-354 — Finsler-first was a proposed research policy, not proof that every input has a Finsler realization

**Source:** `Old TSP.md` L114; literal anchor: `always begin with Finsler`; `Old TSP.md` L146–L150. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESEARCH POLICY; NOT A UNIVERSAL SEMANTIC RULE; not a release gate.

**Source account.** The owner describes starting with Finsler analysis and trying narrower geometries only when metrics make success look likely; the rest of the anytime process is explicitly still open. The reply hardens this into always performing the richest general geometric analysis.

**Present assessment / proposed reconstruction.** Retain a candidate analysis policy and its economic question. The input can instead be a raw cost table, a given geometric realization, or a new proposed representation. Finsler realization, its extraction cost, supported queries, and usefulness are independent claims. Later cheap-first or selective policies are alternatives to compare, not editorial corrections to the original preference.

**Next discriminating work.** Give the proposed governor a declared starting representation, optional analysis choices, acquisition cost and stop/fallback behavior. Compare “given Finsler input” separately from “construct a useful Finsler surrogate from arbitrary costs.”

**Prior lineage:** RC-038, RC-149, RC-229, RC-230, RC-317.  
**New reference probes:** No execution claimed for this record.

### RC-355 — Geometry-inspired search must distinguish a valid cut from an optimality-preserving restriction

**Source:** `Old TSP.md` L129–L140. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESULT-CONTRACT CAPTURE; not a release gate.

**Source account.** The response proposes detecting geometric violations, including edge crossings, in a fractional branch-and-cut solution and turning them into new algebraic cutting planes. No validity proof, exact representation map, or actual separation procedure is supplied.

**Present assessment / proposed reconstruction.** A cut valid for the original tour polytope must hold for every legal tour in its stated scope. A restriction that merely preserves an optimum is a different useful object, and branch-local validity differs from global validity. In the new rectangle probe, forbidding both diagonals removes legal crossing tours even though this instance’s Euclidean optima survive. On arbitrary costs the same visual restriction can remove all optima. Proposals can be generated geometrically, then independently checked under the right claim.

**Next discriminating work.** Use four explicit receiving roles: globally valid inequality, branch-conditional inequality, optimality-preserving reduction/dominance restriction, and heuristic proposal. Begin with one known valid cut and one false crossing cut.

**Prior lineage:** RC-174, RC-178, RC-219, RC-220, RC-332.  
**New reference probes:** P01.

### RC-356 — Reanalysis after cuts concerns a changed search state, not an automatically changed distance function

**Source:** `Old TSP.md` L156; literal anchor: `after more cuts`; `Old TSP.md` L162–L173; `Old TSP.md` L201–L216. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TSP/KNOWLEDGE INTERFACE; not a release gate.

**Source account.** The owner asks whether additional cuts make restrictive geometry easier to fit. The response affirms this and alternates between the unchanged raw graph, active edges, constrained subproblems and optimal/near-optimal tours.

**Present assessment / proposed reconstruction.** With objective coefficients fixed, adding a valid inequality to an LP relaxation does not alter any raw triangle inequality. A branch, support graph, quotient, reduced-cost model or family of feasible completions can nevertheless expose useful structure. Identify that exact derived subject and its relationship back to the original problem. Fewer available completions can make some restricted claims easier; the source supplies no theorem that a metric fit becomes monotonically more likely.

**Next discriminating work.** Let a research trigger request reanalysis of a named branch/support/derived object. Retain the original costs and distinguish new knowledge from coefficient changes. A valid cut removing a disconnected cycle cover is a useful reference while the cost matrix remains untouched.

**Prior lineage:** RC-013, RC-216, RC-219, RC-224.  
**New reference probes:** P01.

### RC-357 — The geometry catalogue needs property-specific interfaces instead of one mandatory hierarchy

**Source:** `Old TSP.md` L175–L197; `Old TSP.md` L218–L237. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH MATHEMATICAL SUBJECT CLARITY; not a release gate.

**Source account.** The reply orders raw graphs, metric spaces, Riemannian manifolds, Finsler manifolds and Euclidean spaces, calling metric structure the prerequisite for all geometric reasoning while simultaneously allowing asymmetric Finsler distances.

**Present assessment / proposed reconstruction.** A conventional nonreversible Finsler length induces a possibly asymmetric forward distance satisfying its directed triangle relation, not a symmetric metric by default. A raw edge cost is not necessarily a shortest-path distance. Many useful geometric surrogates only need a one-sided relationship to raw costs. Record symmetry, directed triangle conditions, nonnegativity, separation, local tangent information and selected distance interpretation separately. This is a present clarification, not a recovered completed geometry engine.

**Next discriminating work.** Use property-specific applicability and allow nonmetric inputs to receive an admitted lower-bound geometry. Do not declare Lorentzian, generalized or other unrelated geometries interchangeable under the name Finsler.

**Prior lineage:** RC-040, RC-042, RC-147, RC-178, RC-222.  
**New reference probes:** P03.

### RC-358 — Higher-dimensional representation requires its own distance correspondence

**Source:** `Old TSP.md` L190–L197; `Old TSP.md` L230–L237. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH REPRESENTATION OPPORTUNITY; not a release gate.

**Source account.** The reply correctly resists an exact metric embedding of a triangle-violating distance table, but says a sphere’s distances can be represented perfectly in Euclidean 3-space and implies every metric can eventually be fitted by increasing Euclidean dimension.

**Present assessment / proposed reconstruction.** Embedding the sphere as a surface does not identify intrinsic arc length with ambient chord distance. A finite metric need not embed isometrically into Euclidean space in any dimension. A productive alternative is the exact distance-coordinate embedding into maximum-norm space; a smaller landmark projection can supply an admitted lower bound rather than exact reconstruction. Norm choice, dimension and requested correspondence are part of the result.

**Next discriminating work.** Keep exact Euclidean, exact maximum-norm, approximate and lower-envelope representations distinct. The new four-cycle example excludes Euclidean realization through a negative Gram quadratic form but has an exact maximum-norm embedding.

**Prior lineage:** RC-134, RC-144, RC-178, RC-223.  
**New reference probes:** P03.

### RC-359 — Moving the starting anchor changes search organization without changing a fixed closed tour

**Source:** `Old TSP.md` L257; literal anchor: `move`; `Old TSP.md` L265–L285. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** DIRECT_OWNER_IDEA + ASSISTANT_HEURISTIC_PROPOSAL.  
**Design-capture priority:** HIGH POSITIVE TSP MECHANISM; not a release gate.

**Source account.** The owner proposes choosing or moving the start for farthest-point, outward/return and recursive bisection strategies. The reply proposes convex-hull candidate starts and shallow balance scoring, asserting a good hull anchor will produce better partitions.

**Present assessment / proposed reconstruction.** Preserve the configurable anchor as an algorithmic decision. Rotating a static closed directed tour retains its oriented edges and cost; reversing it need not. A time-dependent/depot-constrained problem needs a different contract. Neither hull membership nor balance is an established universal predictor of search quality. Score the actual downstream method after paying for anchor trials.

**Next discriminating work.** Test the same instance under several anchors and retain the rotated tour’s exact identity mapping. Separate invariant exact optimum from changed heuristic output and changed execution work. Do not infer speedup from a balanced split alone.

**Prior lineage:** RC-224, RC-315, RC-230.  
**New reference probes:** P05.

### RC-360 — The outward/return idea admits an exact subset-conditioned path decomposition

**Source:** `Old TSP.md` L257; literal anchor: `path forward/path back`; `Old TSP.md` L267–L285. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH CONSTRUCTIVE RESEARCH; not a release gate.

**Source account.** The owner proposes farthest anchors, outward and return paths, bisection and repeated subdivision. The source does not give a boundary-state definition or prove that selecting a single partition retains an optimum.

**Present assessment / proposed reconstruction.** Present reconstruction: for fixed distinct a,z, every Hamiltonian cycle splits into an a-to-z path and a z-to-a path whose internal-vertex sets partition the remaining vertices. Minimizing over all such subsets gives the exact optimum, also for directed costs when the return orientation is retained. A fixed geometric split yields one restricted candidate family, not automatic global optimality. This is constructive lineage for the later Hermit boundary tables.

**Next discriminating work.** Start with complete small path tables. In the new six-cycle metric, two balanced partitions give costs 6 and 10; balance alone loses the optimum. Search for sufficient interfaces and useful decomposition heuristics without hiding the subset-state cost.

**Prior lineage:** RC-160, RC-161, RC-224.  
**New reference probes:** P04.

### RC-361 — The four verification tiers were proposed work, not four interchangeable certificates

**Source:** `Old TSP.md` L25; literal anchor: `Verification Strategy`; `Old TSP.md` L33–L76. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** FORWARDED_PROPOSAL + ASSISTANT_PLAN.  
**Design-capture priority:** HIGH VERIFICATION INTERFACE; not a release gate.

**Source account.** The forwarded proposal separates unit/snapshot/error/performance tests, FFI differential testing, native property tests and selective formalization. The response declares an initial C-compatible shared-library backend and native test harness to be priorities; the file contains no implementation or execution receipts.

**Present assessment / proposed reconstruction.** Preserve complementary test purposes and the explicit missing-tool questions. FFI ABI correctness, reference agreement, finite exhaustive checking, random counterexample search and a formal theorem have different claims. A C-compatible ABI does not require a C source-generation backend. Parameter/tolerance choices must match the selected numerical contract rather than admit generic epsilon equality into exact semantics.

**Next discriminating work.** Recover an application-driven testing interface with exact inputs, selected oracle relation, expected outcome and actual build path. Do not revive v0.6 timing or declared backend status as present compiler authority.

**Prior lineage:** RC-131, RC-175, RC-276, RC-332.  
**New reference probes:** No execution claimed for this record.

### RC-362 — Metamorphic testing should preserve content and assumptions as well as transformations of inputs

**Source:** `Old TSP.md` L25; literal anchor: `Metamorphic Testing`; `Old TSP.md` L55–L62. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DISCRIMINATING TEST DESIGN; not a release gate.

**Source account.** The proposed metamorphic sorting check compares sorting before and after permuting the input. The source also suggests an insertion contract whose size increases by one and calls tested properties formal laws.

**Present assessment / proposed reconstruction.** An always-empty output passes permutation invariance yet does not sort the input. Add order and content/multiplicity preservation with an exact comparator and intended tie/stability contract. Likewise, set insertion increases size only when the element was absent; a multiset/sequence has a different rule. A tested instance of a law is not universal proof, while exhaustive finite coverage can establish its explicitly bounded claim.

**Next discriminating work.** Use a correct sorter and a content-dropping negative through the same oracle. Keep generation, shrinking and mutation testing as tools for finding counterexamples; do not call survival of those tests a completed general theorem.

**Prior lineage:** RC-015, RC-087, RC-158, RC-175, RC-332.  
**New reference probes:** P10.

### RC-363 — Test purpose is independent of unit-versus-integration granularity

**Source:** `Old TSP.md` L82; literal anchor: `integration tests`; `Old TSP.md` L90–L102. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** NORMAL TEST-STRATEGY CLARIFICATION; not a release gate.

**Source account.** The owner questions low-value unit tests. The reply claims integration tests cover only happy paths, error-case tests are the only way to check failure behavior, and a snapshot guarantees parser stability.

**Present assessment / proposed reconstruction.** Retain the request for high-leverage tests and each useful test purpose, not the false taxonomy. Integration tests can exercise failures, snapshots and performance. A snapshot establishes agreement for its pinned cases, not complete semantic equivalence; timing thresholds detect selected regressions, not general complexity. Exact diagnostic prose should be frozen only where the interface intentionally requires it.

**Next discriminating work.** Choose tests by the boundary and failure they discriminate. Combine small fault-localizing cases with end-to-end tests of actual published artifacts rather than treat either level as universally sufficient.

**Prior lineage:** RC-082, RC-175, RC-264.  
**New reference probes:** No execution claimed for this record.

### RC-364 — Canvas references and dialogue names expose missing artifacts and uncertain chronology

**Source:** `Old TSP.md` L241–L253; `Old TSP.md` L291–L298; `1G.md` L205–L211; `1G.md` L266–L272. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** VISIBLE EXPORT LIMITATION + OWNER-TENTATIVE CHRONOLOGY.  
**Design-capture priority:** HIGH PROVENANCE; NO IMPLEMENTATION BLOCKER; not a release gate.

**Source account.** Old TSP repeatedly promises a summary or a Canvas document, but their bodies do not follow in this export. 1G similarly promises rewritten plans, while several actual plan bodies are available only inside later long quoted prompts. Its quoted names refer to 2G and 3G, so the filename is not a reliable speaker identity.

**Present assessment / proposed reconstruction.** Preserve the uploaded filenames as source identities and separately record visible speaker attribution and quoted reports. The owner says Old TSP is probably earlier than 1G; exact dates and positions of unseen conversations are unknown. February 2025 and September 19, 2025 are embedded document dates, not verified timestamps for whole chats. Missing Canvas text is unavailable, not empty or reconstructed from a later paraphrase.

**Next discriminating work.** Seek the named Canvas “Loom: Design Details, Rationale & Future Directions” and original TSP vision summary if separately available. Do not delay mining the present bodies or treat copied endorsements as independent corroboration.

**Prior lineage:** RC-109, RC-272, RC-349.  
**New reference probes:** No execution claimed for this record.

### RC-365 — Algorithmic recipes independent of collection type are an early concrete flagship beyond TSP

**Source:** `2G.md` L7; literal anchor: `Algorithmic Combinators`; `2G.md` L30–L37. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH POSITIVE LIBRARY/APPLICATION; not a release gate.

**Source account.** The overview explicitly proposes mapping/filtering recipes inspired by transducers, reusable with Sequence building, Stream transformation and Parallel reduction. It is a concrete library/application idea rather than only a philosophical algebra catalogue.

**Present assessment / proposed reconstruction.** Retain separate recipe meaning, reducing/consuming interface, representation and execution strategy. A pure finite recipe can agree across implementations, but demand, early termination, completion, state, effects, failure order and usage can differ. “Same recipe” does not grant unqualified eager/lazy/parallel equivalence. Official transducer contracts make completion and propagation of early termination explicit; they are useful comparison material, not a chosen Loom interface.

**Next discriminating work.** Start with a finite pure recipe realized two ways, then change the consumer to stop after one result. The new overflow contrast shows why eager materialization cannot silently replace an explicitly demand-limited consumer.

**Prior lineage:** RC-123, RC-128, RC-133, RC-177, RC-206.  
**New reference probes:** P07.

### RC-366 — Runtime property acquisition is an investment whose benefit can be reused across consumers

**Source:** `2G.md` L58; literal anchor: `Enriches a problem`; `2G.md` L64–L77. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DESIGN INTENT; not a release gate.

**Source account.** The owner correction and ensuing reply describe a governor spending computation to establish an instance property, then gaining access to specialized methods. The reply uses an economic “buy information” interpretation.

**Present assessment / proposed reconstruction.** This is early lineage for staged witnesses and the opportunity frontier. Treat the check result as about an exact input/relation/context; account for check cost, reuse and possible mutation. A runtime property is not a replacement mathematical model, and refusal by an incomplete recognizer does not negate the property. Reusing an established producer invariant may be more useful than rediscovering it in every consumer.

**Next discriminating work.** Link this historical account to existing runtime-witness capability work rather than invent another knowledge score. An initial experiment should name what useful method the newly established fact actually enables.

**Prior lineage:** RC-195, RC-217, RC-218, RC-229, RC-230.  
**New reference probes:** No execution claimed for this record.

### RC-367 — The Living Compiler is an optional application of compilation services, not a new definition of execution

**Source:** `2G.md` L7; literal anchor: `The Living Compiler`; `2G.md` L39–L45; `1G.md` L254; literal anchor: `Execution IS Navigation Too`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** LATER APPLICATION; CAPTURE LIFETIME/ADMISSION BOUNDARY; not a release gate.

**Source account.** 2G proposes runtime get_properties and define_structure with compilation, validation and JIT code returned to a running program. 1G later jumps from shared graph navigation to the claim that there is no separate machine code and the Navigator itself is the runtime.

**Present assessment / proposed reconstruction.** Keep the useful runtime generation service without importing the ontological jump. Generated code still has a selected meaning, checked input context, result contract, admission path, lifetime and callable ABI. JIT compilation, graph interpretation and AOT can share semantics without becoming the same operation. A newly defined structure must not silently alter already-bound code or global MG authority.

**Next discriminating work.** Record a future explicit service boundary for one generated callable and its consumer. Require actual accepted code to reach invocation and expose unsupported declarations or expired code handles before use.

**Prior lineage:** RC-135, RC-194, RC-199, RC-233, RC-264, RC-276.  
**New reference probes:** No execution claimed for this record.

### RC-368 — Computational properties require the actual observational and resource contract

**Source:** `2G.md` L43–L45; `1G.md` L102; literal anchor: `Complexity`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH PROPERTY-QUERY CLARITY; not a release gate.

**Source account.** The overview aims to derive complexity, parallelizability, idempotence and convergence. Idempotence is glossed as safe retries, and the complexity discussion elsewhere is presented as replacing heuristic cost judgments.

**Present assessment / proposed reconstruction.** Preserve derivation and estimation as separate useful services. State-transformer idempotence alone does not prevent repeated log events, billing or external writes. An asymptotic upper bound is not a measured speedup or a complete wall-clock model. Convergence needs its own state/limit/topology or protocol meaning, not the name of an algebraic law.

**Next discriminating work.** Ask each property query for its exact observable subject and result strength. A small idempotent-state operation with two observable writes is a useful retry negative.

**Prior lineage:** RC-038, RC-042, RC-076, RC-149, RC-178.  
**New reference probes:** P10.

### RC-369 — A curated mathematical library needs exact inherited operation maps, not a status hierarchy alone

**Source:** `2G.md` L7; literal anchor: `Proof by Deduction`; `2G.md` L49–L54. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** PASTED_OVERVIEW + REPORTED_IMPLEMENTATION.  
**Design-capture priority:** HIGH LIBRARY/IMPORT SOURCE LEAD; not a release gate.

**Source account.** The overview proposes validating Ring from already established additive-group and multiplicative-monoid instances plus their distributive interaction, and reports extensive imported structures including full Finsler geometry. No corresponding exact code or proof artifacts are supplied here.

**Present assessment / proposed reconstruction.** The compositional proof idea is valuable when the component structures use the exact selected carrier, operations and identifications. Names or a common carrier are insufficient. The reported implementation inventory is evidence that these subjects were claimed, not that the current code contains complete realizations. Curation can establish provenance and review without automatically establishing a translated theorem.

**Next discriminating work.** Follow LAGIF, the import pipeline, InstanceValidator and the reported Finsler/geodesic library as source leads. Preserve abstract component certification separately from cross-operation laws and realization.

**Prior lineage:** RC-084, RC-128, RC-196, RC-203, RC-259, RC-350.  
**New reference probes:** No execution claimed for this record.

### RC-370 — The early property taxonomy mixed subject matter with compiler capability

**Source:** `2G.md` L7; literal anchor: `The Property Classification System`; `Old TSP.md` L7–L21. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH FOUNDATIONAL INTENT; not a release gate.

**Source account.** The overview classifies algebraic, relational, mathematical, computational and heuristic properties partly by what the compiler can do with them; Graph is used as an example too complex for direct universal deduction. Old TSP explicitly broadens the project beyond algebraic structures to mathematical structures.

**Present assessment / proposed reconstruction.** Recover the broader ontology and capability-specific queries. Equational, relational, topological and operational descriptions need not form one ranking of supportedness. A graph can support a decidable reachability query while an equational theory may have difficult obligations. A relation is not always supplied with an executable Bool decider. Retain precise objects even when a particular consumer cannot execute or decide them.

**Next discriminating work.** Use independent representability, interpretation, observation, checking and execution capabilities in the design account; connect to the existing retained-mathematics family rather than replacing it with these old keywords.

**Prior lineage:** RC-129, RC-140, RC-178, RC-192, RC-202, RC-260.  
**New reference probes:** No execution claimed for this record.

### RC-371 — The primitive debate already distinguishes mathematical derivability from strategic compiler recognition

**Source:** `1G.md` L7; literal anchor: `Revised Primitive List`; `1G.md` L26–L36; `1G.md` L40; literal anchor: `Monoid IS a strategic primitive`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH PRIMITIVE DISPOSITION; NO RESTORATION AUTHORIZATION; not a release gate.

**Source account.** The source first rejects List as primitive because it can be built using Fix, then names Monoid, Fork and structural composition as strategic primitives despite derivability. Quiver, limits and colimits are removed from the primitive list, not from all mathematics.

**Present assessment / proposed reconstruction.** Preserve the distinction rather than impose “everything derivable must disappear.” Kernel semantic operations, bootstrap intrinsics, compiler-recognized library structures and mathematical library definitions have different responsibilities. Deriving a datatype does not supply every efficient representation or executable eliminator. Calling a primitive strategic does not justify unproved laws.

**Next discriminating work.** Map these historical entries into the already established primitive-restoration tiers. Do not restore a single giant enum of every important mathematical name or make implementation convenience the source of language meaning.

**Prior lineage:** RC-123, RC-187, RC-211, RC-265, RC-298.  
**New reference probes:** No execution claimed for this record.

### RC-372 — Universe levels, theory Sorts and dependent sort families are different concepts

**Source:** `1G.md` L7; literal anchor: `Sort(level: Nat)`; `1G.md` L40; literal anchor: `pub struct Sort`; `1G.md` L215; literal anchor: `Multi-Sorted Structures`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TERMINOLOGY/IMPORT BOUNDARY; not a release gate.

**Source account.** The primitive list uses Sort(level: Nat) for universe management, while the later specification also uses sorts for Scalar/Vector, Point/TangentVector/Chart and fiber-like dependent families. The code sketch says can_contain when one numeric level is greater than another.

**Present assessment / proposed reconstruction.** These are distinct meanings that later terminology must not flatten. A universe formation rule is not a declared many-sorted theory role, nor does a numeric level comparison establish consistency or the formation/elimination rules of dependent families. The external Lean reference illustrates actual universe rules; it is not authority to copy them into Loom. In particular, the source’s containment helper is not a complete universe checker.

**Next discriminating work.** Retain this as historical lineage for the current Sort-versus-ValueSpace distinction and a separate future universe/import contract. Do not claim historical multi-sort support proves dependent-sort or universe-polymorphic implementation.

**Prior lineage:** RC-093, RC-129, RC-203, RC-235.  
**New reference probes:** No execution claimed for this record.

### RC-373 — One spelling Fix cannot supply recursive datatypes, general recursion and productive real streams without separate semantics

**Source:** `1G.md` L26–L32; `1G.md` L40; literal anchor: `RecursionPrimitive`; `1G.md` L254; literal anchor: `Real is just Fix`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH NUMERIC/RECURSION DESIGN CLARITY; not a release gate.

**Source account.** List is proposed as Fix of a polynomial ListF; Fix is also called general recursion. Later Real is declared derivable from a recursive continued-fraction shape with Term and Final constructors. Free and Cofree are associated with syntax, annotations, elimination and optimization.

**Present assessment / proposed reconstruction.** Preserve the useful abstract datatype/library constructions but distinguish an initial algebra, a recursive equation for computations, and a productive coinductive representation. A well-founded finite Term/Final value alone does not represent every infinite continued fraction. Finite prefixes need interpretation and refinement rules; recursive calls need their selected termination/divergence treatment. Free/Cofree naming does not implement a compiler optimization.

**Next discriminating work.** Keep explicit recursion schemes and later recognition complementary. Recover exact definitions, functor positivity/formation assumptions, destructors and observation contracts before using one primitive to justify all three roles.

**Prior lineage:** RC-043, RC-126, RC-145, RC-206, RC-208, RC-286.  
**New reference probes:** No execution claimed for this record.

### RC-374 — Adding laws does not create the missing operations or existence of universal constructions

**Source:** `1G.md` L17–L20; `1G.md` L40; literal anchor: `Monad is NOT primitive`; `1G.md` L215; literal anchor: `Group`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH CONSTRUCTION-CONTRACT CLARITY; not a release gate.

**Source account.** The prose abbreviates Monad as Functor plus laws while the displayed definition also adds pure and bind. It derives Group from Monoid plus an inverse law and claims limits/colimits can be built from Category plus laws.

**Present assessment / proposed reconstruction.** The additional operations, chosen witnesses and existence hypotheses matter. An arbitrary functor does not acquire pure/bind from a name, and an arbitrary category need not possess specified limits. A general library can represent these constructions and conditional theorems without requiring all instances to support them. Some presentations express inverses existentially; executable inverse selection remains another obligation.

**Next discriminating work.** Keep concise mathematical shorthand in explanatory prose only when the omitted signature and existence conditions are supplied at its owner. Let a missing construction remain an explicit unsupported consumer request, not fabricated structure.

**Prior lineage:** RC-012, RC-014, RC-177, RC-232, RC-259.  
**New reference probes:** No execution claimed for this record.

### RC-375 — Quiver need not be a kernel primitive to remain useful as a generator presentation

**Source:** `1G.md` L7; literal anchor: `Quiver is Unnecessary`; `1G.md` L17; literal anchor: `Quiver`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** RESEARCH/LIBRARY OPPORTUNITY; not a release gate.

**Source account.** The early reviewers remove Quiver from the primitive inventory because Category can stand alone, then call it an implementation detail without benefit.

**Present assessment / proposed reconstruction.** The primitive disposition does not settle research/library usefulness. A directed graph of generating arrows does not yet contain identities or composite paths; a free-category construction is a meaningful additional operation. Preserving incomplete generator presentations can be useful before a complete interpretation is selected. This is a present design opportunity, not a recovered implementation.

**Next discriminating work.** Keep generator descriptions and their admitted completion/interpreter interfaces available to future constructive search. Do not add a kernel primitive merely because the library concept is useful.

**Prior lineage:** RC-166, RC-232, RC-259.  
**New reference probes:** No execution claimed for this record.

### RC-376 — Structural conjunction must specify what happens to models, signatures and shared names

**Source:** `1G.md` L7; literal anchor: `Conjunction`; `1G.md` L215; literal anchor: `Compositional Algebra`; `1G.md` L266; literal anchor: `Name Collisions`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH THEORY-COMPOSITION BOUNDARY; not a release gate.

**Source account.** Several lists define conjunction as union of operations and intersection of laws, and disjunction as the opposite. Later reviews ask for name-collision handling but continue describing a component merge as the answer.

**Present assessment / proposed reconstruction.** For theories over one fixed identified signature, satisfying both means satisfying the union of required clauses: its model class is the intersection of the two model classes. Intersecting two distinct law lists can discard both requirements. With different signatures, exact mappings, shared symbols and additional relationships must be specified before that simple argument applies. A source tagged sum, common-interface projection and logical disjunction are different constructions.

**Next discriminating work.** Use one tiny fixed-signature positive/negative before general theory composition. The new three-element unary example has 10 idempotent maps, 4 involutions, only the identity satisfying both, and 27 maps when both distinct clauses are dropped.

**Prior lineage:** RC-125, RC-144, RC-232.  
**New reference probes:** P08.

### RC-377 — Removing a distinguished element is not automatically restriction of every operation

**Source:** `1G.md` L215; literal anchor: `NonZeroRationals`; `1G.md` L215; literal anchor: `NonZeroInts`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESTRICTION-CONTRACT CLARITY; not a release gate.

**Source account.** The proposed structure algebra subtracts zero from Int or Rational as though removing a component produced a complete new mathematical structure, and reuses subtraction notation for module filtering.

**Present assessment / proposed reconstruction.** Nonzero rationals are closed under multiplication but not under addition: 1 plus -1 leaves the carrier. A carrier restriction needs closure, a partial operation/domain, or a changed interface; deleting a named declaration is another act. Preserve the constructive restriction capability with exact induced operations and laws rather than reject restriction wholesale.

**Next discriminating work.** Show a positive multiplicative restriction and the failed inherited total-addition interface. Keep export filtering, carrier restriction and theory forgetting as different requested results.

**Prior lineage:** RC-125, RC-144, RC-178, RC-217.  
**New reference probes:** P08.

### RC-378 — Uniform surface syntax does not remove semantic distinctions or lexical boundary rules

**Source:** `1G.md` L18; literal anchor: `syntactic primitives`; `1G.md` L40; literal anchor: `Semantic Classification`; `1G.md` L266; literal anchor: `Atom(String)`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** NORMAL SURFACE/ELABORATION ACCOUNT; not a release gate.

**Source account.** The proposal replaces many surface forms with Atom/Delimiter/Structure, celebrates eliminating special cases, and later recognizes that classification and literal handling still need precise rules. The grammar, operator examples, anonymous containers and angle-bracket roles are not consistently specified.

**Present assessment / proposed reconstruction.** Keep a small neutral surface grammar as a valid design option. A generic node representation does not make an eager function call, conditional branch, binding or quoted form semantically identical. Lexing must still preserve string/comment boundaries, numeric text, source spans, punctuation and nesting. Choosing where classification occurs is an engineering decision, not proof that its complexity disappeared.

**Next discriminating work.** Use round-trip and invalid-input tests for the exact admitted surface subset. Avoid a fresh parser rewrite solely to match historical line-count goals; preserve semantic role formation and downstream typestates.

**Prior lineage:** RC-188, RC-190, RC-289.  
**New reference probes:** No execution claimed for this record.

### RC-379 — Phased graph views express useful boundaries; a variant tag is not their complete enforcement

**Source:** `1G.md` L40; literal anchor: `Phased Tree`; `1G.md` L152–L172. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH CURRENT-ARCHITECTURE LINEAGE; not a release gate.

**Source account.** The review introduces Raw, Classified, Typed and Optimized forms with phase-indexed diagnostic locations. The follow-up uses a single enum PhaseTree and calls the result type-safe.

**Present assessment / proposed reconstruction.** Preserve role-specific outputs and location provenance. An enum permits variants to be inspected; by itself it does not prevent a public constructor from publishing an insufficiently checked successor or a consumer from accepting the wrong phase. Graph storage can be shared while authority-bearing wrappers and phase contracts differ.

**Next discriminating work.** Link this as earlier design lineage for current mandatory typestate products. Future navigation/diagnostics should retain snapshot, owning definition and phase without a new universal mutable graph.

**Prior lineage:** RC-091, RC-135, RC-179, RC-285.  
**New reference probes:** No execution claimed for this record.

### RC-380 — Binding edges retain resolution results; they do not perform lexical resolution by existing

**Source:** `1G.md` L136; literal anchor: `symbol table is gone`; `1G.md` L215; literal anchor: `NamespaceMap`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH BINDING/IDENTITY CONTRACT; not a release gate.

**Source account.** The ASG proposal says the parser can directly create use-to-definition edges and the graph replaces symbol tables. A later NamespaceMap maps missing names to themselves and PSG construction silently adds only successful global lookups.

**Present assessment / proposed reconstruction.** Exact edges are valuable outputs of scope and module resolution. They do not determine shadowing, imports, ambiguity or missing declarations without a resolution process. Falling back to a string-shaped fully qualified name is not evidence of a resolved target. Missing admitted source objects need an explicit result rather than silent omission.

**Next discriminating work.** Retain bound declaration identity and scope events. Probe local shadowing, missing imports and a same-spelled foreign declaration through the actual future producer, not just the graph API.

**Prior lineage:** RC-084, RC-116, RC-124, RC-289.  
**New reference probes:** No execution claimed for this record.

### RC-381 — Dataflow needs ordered ports and multiplicity, not only an unordered producer relation

**Source:** `1G.md` L215; literal anchor: `Optimization in Action`; `1G.md` L215; literal anchor: `DataFlow`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH REPRESENTATION INVARIANT; not a release gate.

**Source account.** The later specification sketches Transform(tag, arity) and edges between producer/consumer NodeIds, including multiargument applications, without an explicit input-port relation in the shown core representation.

**Present assessment / proposed reconstruction.** This is an omission in the sketch, not proof of a bug in unseen code. Noncommutative arguments and repeated operands require roles: a-b differs from b-a, and pair(a,a) has two occurrences even if one producer is shared. A graph library’s edge iteration order is not a semantic argument convention unless explicitly specified and preserved.

**Next discriminating work.** Compare ordered-input reference evaluation with the proposed graph encoding, including callee position, repeated operands and constructor field roles. Reuse the existing semantic-port contract rather than create another operation vocabulary.

**Prior lineage:** RC-136, RC-291, RC-300.  
**New reference probes:** P06.

### RC-382 — Sharing a node’s representation is not permission to share all of its dynamic evaluations

**Source:** `1G.md` L122; literal anchor: `Sharing is Explicit`; `1G.md` L40; literal anchor: `Shared Structure`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH SHARING/EXECUTION BOUNDARY; not a release gate.

**Source account.** The ASG and persistent-tree proposals equate common substructure, cache reuse and fewer recomputations in several examples. Some examples explicitly bind a value once; others speak about arbitrary common expression structure.

**Present assessment / proposed reconstruction.** Preserve immutable structural sharing and explicit let-bound reuse. Two occurrences of an effectful/failing computation can have distinct evaluation order, arguments, scope and invocation instances. Common code or syntax does not automatically justify one dynamic result, closure environment or SSA value. Distinguish code cache, semantic query cache and executable value availability.

**Next discriminating work.** Use one explicit shared binding as the positive and two same-shaped observing calls as the negative. Ensure any CSE or memoization claim supplies the applicable observation and placement/dominance argument.

**Prior lineage:** RC-080, RC-134, RC-295, RC-301, RC-341.  
**New reference probes:** No execution claimed for this record.

### RC-383 — Static visitation, dataflow convergence and runtime execution have different traversal contracts

**Source:** `1G.md` L215; literal anchor: `visited: HashSet`; `1G.md` L254; literal anchor: `Execution IS Navigation Too`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TRAVERSAL-CONTRACT CLARITY; not a release gate.

**Source account.** The Walker promises to visit each node exactly once while preserving evaluation order; the surrounding design includes cycles, recursive definitions, semantic analyses and eventual execution by navigation.

**Present assessment / proposed reconstruction.** Once-per-node traversal is appropriate for some structural passes, not a universal evaluator or fixed-point analysis. Some semantic analyses revisit facts until a declared condition; loops revisit computation dynamically; shared DAG nodes can have many uses. Preserve deterministic scheduling and phase-specific visitation rather than infer all three from one visited set.

**Next discriminating work.** Document each traversal’s subject and stopping rule. Use cyclic components, two incoming uses and a path-conditioned evaluation as separate reference cases.

**Prior lineage:** RC-143, RC-201, RC-235, RC-236, RC-288.  
**New reference probes:** No execution claimed for this record.

### RC-384 — Walker/Navigator unification is reusable infrastructure, not a requirement to collapse authority

**Source:** `1G.md` L240–L248; `1G.md` L254; literal anchor: `UnifiedNavigator`; `1G.md` L286–L289. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH ARCHITECTURAL SIMPLIFICATION OPPORTUNITY; not a release gate.

**Source account.** The conversation oscillates from one universal Navigator to a Walker/Navigator split, back to one filtered engine, and finally to assertions that the split is the only sound architecture. The source contains mutually exclusive endorsements rather than a demonstrated comparative result.

**Present assessment / proposed reconstruction.** The useful responsibilities are ordered program traversal, semantic query, focused edit, and possibly evaluation. They can share access/index machinery while retaining different inputs, permissions, semantics and result guarantees. Neither a physical merger nor a split proves correctness. Restricting edge kinds alone does not enforce all query authority or execution sequencing.

**Next discriminating work.** Preserve both implementation alternatives until a concrete interface establishes useful shared code. Do not replace current graph/phase contracts to satisfy historical unification rhetoric.

**Prior lineage:** RC-144, RC-166, RC-201, RC-285.  
**New reference probes:** No execution claimed for this record.

### RC-385 — Bidirectional feedback can inform a new compilation without leaking physical authority backward

**Source:** `1G.md` L40; literal anchor: `Backward Pass`; `1G.md` L174–L182; `1G.md` L254; literal anchor: `Retroactive Compilation`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH FEEDBACK/PHASE BOUNDARY; not a release gate.

**Source account.** The roadmap proposes semantic-to-parser hints and target/runtime feedback to optimization. One refinement deliberately limits early feedback to diagnostics; later prose escalates to nonlocal edits and time-travel through compiler phases.

**Present assessment / proposed reconstruction.** Retain useful diagnostics, demand-driven queries, profiling and candidate regeneration. Feedback may initiate another checked elaboration or optimization under exact dependencies; it does not rewrite the mathematical meaning of an already published predecessor. Target layout or performance feedback can select realizations within a fixed semantic contract, not define that contract retroactively.

**Next discriminating work.** Begin with phase-specific diagnostic feedback and a reproducible recompile request. Select a larger feedback loop only with explicit invalidation, bounded work, inputs and output typestates.

**Prior lineage:** RC-049, RC-179, RC-199, RC-246, RC-256.  
**New reference probes:** No execution claimed for this record.

### RC-386 — Subtree content addressing is useful only together with the dependencies of the cached result

**Source:** `1G.md` L40; literal anchor: `cryptographic hash`; `1G.md` L215; literal anchor: `Incremental Change`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH INCREMENTAL DESIGN; not a release gate.

**Source account.** A review proposes hashing a subtree when moving upward and skipping all processing on a later compile whenever that subtree’s hash is unchanged. The proposal does not include lexical environment, imports, policies or negative lookup dependencies in the cache account.

**Present assessment / proposed reconstruction.** The same syntax x+1 evaluates differently when its bound x changes. A hash is exact evidence of the hashed bytes, not of omitted interpretation inputs. Reuse syntax parsing by syntax identity where appropriate; reuse semantic products only under their actual dependency relation. Content-addressed storage and dependency-addressed query results can cooperate.

**Next discriminating work.** Retain the immutable source hash and a separate sufficient dependency key or validated support set. Test a changed enclosing binding with unchanged inner syntax and an unchanged inner syntax whose unrelated environment changes.

**Prior lineage:** RC-095, RC-193, RC-196, RC-247, RC-294.  
**New reference probes:** P06.

### RC-387 — A law, executable checker, transformation and accepted application must remain independently meaningful

**Source:** `1G.md` L40; literal anchor: `Law as Function`; `1G.md` L184–L195; `1G.md` L215; literal anchor: `Rewrite Rule Definitions`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH AUTHORITY SEPARATION; not a release gate.

**Source account.** The early discussion unifies laws with zipper functions returning Bool or another zipper, then later restores a declarative law versus rewrite distinction. It repeatedly treats has_law(name,operation) as sufficient to apply a replacement.

**Present assessment / proposed reconstruction.** A common representation can retain each object without making them equivalent. A proposition does not compute its truth by being represented as a function; a checker needs a soundness/coverage contract; a transformer constructs a candidate; an application needs the exact instantiated relation and operational conditions. Unifying their syntax or storage must not let a producer certify itself.

**Next discriminating work.** Expose user-extensible candidate generation and reusable proofs through different capabilities. A true irrelevant law and a deliberately wrong replacement with unchanged tags should not publish an accepted candidate.

**Prior lineage:** RC-012, RC-014, RC-028, RC-085, RC-087, RC-177, RC-211.  
**New reference probes:** No execution claimed for this record.

### RC-388 — An optimization trace does not by itself bind the generated binary to the verified subject

**Source:** `1G.md` L40; literal anchor: `Proof-Carrying Code`; `1G.md` L144; literal anchor: `verify\_compilation`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH EXECUTABLE EVIDENCE BOUNDARY; not a release gate.

**Source account.** The pasted CompiledArtifact contains machine code plus an ASG trace; verify_compilation loops through transformation edges and checks before/after against a law. The code sketch does not inspect the machine-code field or establish code generation and linkage correspondence.

**Present assessment / proposed reconstruction.** Recover the useful auditable compilation history, not its advertised whole-binary guarantee. Even valid optimization steps leave parsing/elaboration, lowering, code generation, runtime/ABI and dependency links to establish. An empty or unchanged trace cannot certify unrelated machine code. Replay needs exact immutable endpoints, operation/model bindings and the intended observation relation.

**Next discriminating work.** Name the claim proved by each certificate and which component checks the emitted artifact binding. The new history-only miniature accepts changed code intentionally, demonstrating the gap rather than executing historical Rust.

**Prior lineage:** RC-086, RC-118, RC-183, RC-264, RC-270.  
**New reference probes:** P10.

### RC-389 — User compiler extensions need candidate capabilities and publication checks, not unrestricted mutation

**Source:** `1G.md` L40; literal anchor: `Metaprogramming Safety`; `1G.md` L40; literal anchor: `MetaCodegen`; `1G.md` L215; literal anchor: `CompilerExtension`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH FUTURE EXTENSION INTERFACE; not a release gate.

**Source account.** The roadmap exposes custom optimizers, code-generation templates, runtime inspection and structure/rewrite registration. The reply claims navigation-only access improves safety even though replace, transform, generate_code and arbitrary callbacks are shown.

**Present assessment / proposed reconstruction.** Preserve the extensibility goal. Read access, candidate construction, validation and publication need distinct authority. A restricted traversal API is not sufficient to prove semantic preservation or bound callback work. A custom code generator is also a new realization provider, not automatically certified by the proof of an earlier rewrite.

**Next discriminating work.** Start with one bounded plugin interface that can propose but not mint a successor. Validate interruption, invalid references, changed semantics and deterministic replay under the selected policy.

**Prior lineage:** RC-079, RC-180, RC-183, RC-232, RC-256, RC-263.  
**New reference probes:** No execution claimed for this record.

### RC-390 — Confluence, commutation, determinism and bounded termination answer different optimizer questions

**Source:** `1G.md` L52–L57; `1G.md` L102; literal anchor: `Diamond Laws`; `1G.md` L110; literal anchor: `Confluence`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH OPTIMIZER POLICY CLARITY; not a release gate.

**Source account.** The reply treats dependence on rewrite order as nonconfluence and therefore unpredictability. A forwarded solution introduces pairwise diamond/commutation claims and a dependency graph, and the next response declares the issue solved.

**Present assessment / proposed reconstruction.** A fixed ordered strategy can be deterministic on a nonconfluent rewrite system; alternative normal forms can still have the same program meaning. A local commutation theorem supports a specific reorder when its applicability survives. Neither a dependency graph nor pairwise commutation alone proves global termination, coverage or optimal cost. Convergence needs a selected relation and work policy.

**Next discriminating work.** Keep deterministic bounded exploration and useful partial-order reductions. Test two same-meaning normal forms plus a semantics-preserving self-loop. Do not require every future optimizer catalogue to be confluent before useful compilation.

**Prior lineage:** RC-034, RC-078, RC-143, RC-248, RC-251, RC-256.  
**New reference probes:** P09.

### RC-391 — Cost-benefit selection must not charge promised benefit as compilation work

**Source:** `1G.md` L59–L64; `1G.md` L102; literal anchor: `Complexity`; `1G.md` L40; literal anchor: `total\_benefit`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH COST/ACCOUNTING INTERFACE; not a release gate.

**Source account.** The roadmap’s selection loop adds a law’s benefit to total_benefit and compares it with Cost::from_millis(100), labeling that a budget. Other passages identify fork cost with max of its branches and promise proof-derived optimization benefit.

**Present assessment / proposed reconstruction.** Compilation work, predicted runtime savings, abstract work/span, allocation and empirical time are different quantities. A large benefit is not a large verification expense. For f after g, f’s work can depend on g’s output size, so an unparameterized compositional size bound can be misleading. Fork’s ideal span requires the relevant schedule; its total work is not generally the maximum.

**Next discriminating work.** Give each cost field a named quantity, units, subject, assumptions and measurement/evidence source. Budget actual or conservatively reserved work independently of ranking estimated gains. Retain symbolic bounds and measured models as complementary.

**Prior lineage:** RC-076, RC-081, RC-149, RC-213, RC-230, RC-234, RC-256.  
**New reference probes:** No execution claimed for this record.

### RC-392 — Fork’s mathematical pairing does not automatically authorize parallel execution

**Source:** `1G.md` L40; literal anchor: `Structural Concurrency`; `1G.md` L102; literal anchor: `fork`; `1G.md` L215; literal anchor: `Concurrency`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH REALIZATION BOUNDARY; PARALLEL IMPLEMENTATION LATER; not a release gate.

**Source account.** Fork is introduced as applying two functions to one input and later promoted to thread/core parallelism based on purity or disjointness. A Concurrent structure specifies parallel and race while the prose says race conditions are inexpressible.

**Present assessment / proposed reconstruction.** Retain pairing as a semantic operation and parallel realization as a separately justified option. Data access, duplication/borrowing, effects, failure/divergence ordering, completion, cancellation and scheduling observations can matter. A race returning whichever result finishes first requires a specified result relation, not a claim of automatic determinism. Parallelism is not needed to make structural combinators useful.

**Next discriminating work.** Provide sequential and permitted parallel realizations of one explicit contract. Do not infer concurrency permission from a Fork node, or equate absence of data races with preservation of every observable outcome.

**Prior lineage:** RC-049, RC-134, RC-139, RC-177, RC-235.  
**New reference probes:** No execution claimed for this record.

### RC-393 — Constant folding cannot declare itself universally valid independently of the arithmetic model

**Source:** `1G.md` L215; literal anchor: `verify: always`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH NUMERIC REALIZATION; not a release gate.

**Source account.** The user-defined ConstantFold example replaces literal addition and uses verify: always on the ground that it is pure computation. The surrounding specification variously gives arbitrary-precision integers and machine-level data atoms.

**Present assessment / proposed reconstruction.** A fold is valid when the host/checker calculation realizes the exact selected source operation and its outcomes. Checked bounded addition can fail where unbounded integer addition returns a value; rational normalization, division domains, resource and diagnostic contracts can add further conditions. Historical arbitrary-precision intent does not change present checked-i64 semantics.

**Next discriminating work.** Use an admitted primitive evaluator and a failing boundary input, not a blanket flag. This is another lineage of the accepted-candidate correspondence rule, not a current compiler defect.

**Prior lineage:** RC-042, RC-177, RC-265, RC-305.  
**New reference probes:** P09.

### RC-394 — Recursion-scheme fusion is a typed homomorphism theorem, not a name-based composition template

**Source:** `1G.md` L40; literal anchor: `CATA\_FUSION`; `1G.md` L215; literal anchor: `List Implementation`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH LIBRARY LAW; LATER EXECUTION; not a release gate.

**Source account.** The optimization inventory states cata(f,cata(g,fix)) can become cata(compose(f,g),fix), without the algebras, source/codomain compatibility or commuting condition needed by an actual fold fusion result.

**Present assessment / proposed reconstruction.** Retain the valuable cata/ana/hylo library direction. For an initial F-algebra, if h is a homomorphism between the selected F-algebras alpha and beta, the valid relation is h after cata(alpha) equals cata(beta). The commuting equation and existence of the initial algebra carry the proof, not the displayed nesting alone. Executable fusion additionally needs the selected effect/failure/usage observations.

**Next discriminating work.** Prefer one source-located algebra-homomorphism example, such as a fold result mapped through an established homomorphism. Do not require broad recursion-scheme implementation merely to preserve the theorem shape.

**Prior lineage:** RC-126, RC-177, RC-206, RC-211, RC-259, RC-286.  
**New reference probes:** No execution claimed for this record.

### RC-395 — Storage is an implementation concern, but resource-use obligations need not be erased from meaning

**Source:** `1G.md` L215; literal anchor: `Memory Model`; `1G.md` L266; literal anchor: `Memory management`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH RESOURCE/REPRESENTATION CLARITY; not a release gate.

**Source account.** The plan says memory is not a semantic concern while simultaneously listing Immutable, Linear and Persistent as memory semantics. Reviews alternate among garbage collection, ARC and whole-program zero-overhead reclamation without a supplied implementation contract.

**Present assessment / proposed reconstruction.** Separate value meaning and target layout from observable resource obligations and admitted failures. Linear usage is not the same property as immutable storage or structural persistence. A chosen collector or reference-counting runtime does not establish cleanup authority, and a dataflow graph does not by itself prove optimal allocation.

**Next discriminating work.** Preserve the current semantic-before-physical direction. Treat historical runtime mechanisms as alternatives/source leads, not proof that one must replace the existing runtime or that safety is cost-free.

**Prior lineage:** RC-049, RC-139, RC-295.  
**New reference probes:** No execution claimed for this record.

### RC-396 — Exhaustive matching is not total correctness, but totality was an explicit aspiration rather than a mistake to forget

**Source:** `1G.md` L215; literal anchor: `Totality by Construction`; `1G.md` L266; literal anchor: `Error Handling and FFI`; `1G.md` L276; literal anchor: `Totality`; `1G.md` L298; literal anchor: `Exhaustiveness`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH USER GUARANTEE PRECISION; not a release gate.

**Source account.** The draft first claims no runtime error handling and total functions, then the critique proposes narrowing the initial guarantee to exhaustive matching. The quoted divide example explicitly checks zero but the overall system has recursion, FFI and resource questions.

**Present assessment / proposed reconstruction.** Preserve the stronger aspiration as a separately scoped capability while recording the narrower historical preview choice. Exhaustiveness does not prove termination, operation-domain safety or successful external calls. Conversely, a totality theorem does not need to be conflated with arbitrary dependent syntax. A complete execution/failure contract is more useful than the slogan “if it compiles it is mathematically correct.”

**Next discriminating work.** Explain which property each selected boundary proves. Keep runtime recovery, mathematical partiality, nontermination, implementation defect and environmental failure distinguishable; do not restore the historical universal no-failure claim.

**Prior lineage:** RC-013, RC-014, RC-139, RC-235.  
**New reference probes:** No execution claimed for this record.

### RC-397 — The owner’s strategy-versus-behavior question must survive the later execution-as-navigation enthusiasm

**Source:** `1G.md` L254; literal anchor: `These settings would only affect`; `1G.md` L254; literal anchor: `Execution Strategy COULD Vary`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** QUOTED_OWNER_QUESTION + CONFLICTING_ASSISTANT_ANSWERS.  
**Design-capture priority:** HIGH DIRECT_OWNER_SEMANTIC CONCERN; not a release gate.

**Source account.** The quoted exchange has the owner ask whether compiler settings change program behavior. The reply first promises identical behavior for quick/release strategies, then declares that execution itself may be eager, lazy, speculative or memoized and that the compiler/runtime distinction disappears.

**Present assessment / proposed reconstruction.** Preserve the owner’s original separation. A runtime or compiler policy can vary only within the selected language observation contract. Skipping an unused failing or divergent expression changes strict semantics; eager/lazy selection is not automatically a cost-only flag. Backend sharing can support several explicitly distinct profiles, not an unannounced semantic change.

**Next discriminating work.** Use the strict unused-overflow expression as a discriminator. Reintroduce any interpreter, adaptive runtime or alternative evaluation mode only with its exact relation to the selected source semantics.

**Prior lineage:** RC-134, RC-177, RC-233, RC-235, RC-270.  
**New reference probes:** P09.

### RC-398 — AOT, interpretation and JIT are complementary delivery paths with distinct external contracts

**Source:** `Old TSP.md` L37–L42; `2G.md` L7; literal anchor: `AOT Compiler`; `1G.md` L266; literal anchor: `Code Generation and FFI`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DOWNSTREAM RECOVERY; not a release gate.

**Source account.** Old TSP requires C-compatible shared libraries; 2G’s architecture explicitly emits native code and offers a living JIT service; 1G briefly erases machine code from the model, before another critique restores binary artifacts, FFI and ABI requirements.

**Present assessment / proposed reconstruction.** The contradictory narrative is historical lineage, not evidence that native output was intentionally abandoned forever. Preserve independent source-to-binary, exported-library, interpreter and JIT contracts where selected. A common semantic graph can support them without requiring all deployments to ship a compiler or query MG at runtime.

**Next discriminating work.** Keep AOT/runtime files on the source-recovery list and bind later completion claims to the exact backend and executable consumer. No AOT gate is advanced by this source history.

**Prior lineage:** RC-112, RC-118, RC-135, RC-187, RC-276.  
**New reference probes:** No execution claimed for this record.

### RC-399 — Modules can expose mathematical interfaces without making namespace algebra identical to theory algebra

**Source:** `1G.md` L215; literal anchor: `Structures ARE Modules`; `1G.md` L266; literal anchor: `Name Collisions`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH MODULE/SELECTION CONTRACT; not a release gate.

**Source account.** The specification unifies files, folders, structures, modules and first-class values, proposes semantic imports such as any Monoid, and uses addition/subtraction as module operations as well as theory/carrier operations.

**Present assessment / proposed reconstruction.** Preserve semantic imports and composable interfaces as capabilities to design. Namespace membership, a theory presentation, a concrete model and a runtime module value have different formation and selection obligations. Multiple eligible models require the selected resolution policy, not arbitrary first-match behavior. Removing exports does not remove private dependencies needed to justify retained exports.

**Next discriminating work.** Develop a small explicit module projection and model selection before broad module algebra. Distinguish package topology from mathematical inheritance, and pin names/versions/dependencies for imported claims.

**Prior lineage:** RC-084, RC-116, RC-125, RC-144, RC-194, RC-196.  
**New reference probes:** No execution claimed for this record.

### RC-400 — Proof-carrying data is a distinct application with a small, input-bound admission surface

**Source:** `1G.md` L77–L82; `1G.md` L102; literal anchor: `Proof-Carrying Data`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH DISTINCT APPLICATION; IMPLEMENTATION LATER; not a release gate.

**Source account.** The review proposes a RedBlackTree shipped with evidence of balance and ordering, checked by the receiver before use. It is explicitly an application to data from an untrusted source rather than only proof-carrying compilation.

**Present assessment / proposed reconstruction.** Preserve this as a useful later application. The claim binds the exact decoded data, comparator/order, representation and checker assumptions. Mathematical well-formedness does not establish sender authenticity, wire integrity, or safe parsing by itself. Checking must not execute untrusted proof code or rely on the producer’s label. A compact proof may help, but a direct efficient validator can also be the best admitted interface.

**Next discriminating work.** Use one finite immutable collection, a positive validated payload, changed data with old evidence, and an incompatible comparator. Keep proof format and wire format independently selected; no runtime proof object is required for ordinary code that never requests this service.

**Prior lineage:** RC-128, RC-183, RC-217.  
**New reference probes:** No execution claimed for this record.

### RC-401 — Semantic delta modules are a distribution experiment, not automatic compression or binary correctness

**Source:** `1G.md` L84–L89; `1G.md` L102; literal anchor: `Semantic Compression`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** LATER APPLICATION; CAPTURE BASE/REPLAY IDENTITY; not a release gate.

**Source account.** The proposal distributes a base AST plus verified traversals and lets a loader replay/JIT the result, including updates as new traversals rather than a whole binary.

**Present assessment / proposed reconstruction.** Recover a versioned semantic-delta/package capability. A smaller delta is relative to a particular retained base and dependency set; replay costs, codegen availability, evidence size and final executable checks matter. A trace can be larger than its result, and a loader needs the exact selected semantics. This format can disclose substantial implementation information, unlike a binary-only preview.

**Next discriminating work.** Compare full artifact and base-plus-delta delivery on a fixed example, measuring all bytes and replay work and rejecting a wrong base. Keep this optional research/distribution mechanism inside the private disclosure boundary unless explicitly selected.

**Prior lineage:** RC-179, RC-180, RC-183, RC-199, RC-264, RC-270.  
**New reference probes:** No execution claimed for this record.

### RC-402 — Compilation history navigation and runtime time travel are different tools

**Source:** `1G.md` L215; literal anchor: `Decompilation Modes`; `1G.md` L215; literal anchor: `Time-Travel Debugging`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH TOOLING APPLICATION; not a release gate.

**Source account.** The source proposes original/current/stepwise decompilation, source maps and explanations of law applications, calling optimization-stage navigation time-travel debugging.

**Present assessment / proposed reconstruction.** Preserve the useful structural debugger and rationale view. Reconstructing original source needs retained original information or an admitted source mapping; noninjective optimizations cannot be inverted from final code alone. Showing intermediate compilation states is not rollback of executed I/O, resource consumption or arbitrary runtime state. Many-to-many source/graph correspondence may be necessary.

**Next discriminating work.** Start with exact retained snapshots and source-origin relationships plus a truthful explanation of one accepted change. Keep runtime replay as a separately selected product.

**Prior lineage:** RC-089, RC-091, RC-179, RC-183, RC-270, RC-338.  
**New reference probes:** No execution claimed for this record.

### RC-403 — Declarative primitive descriptions can drive documentation and diagnostics without making registration proof

**Source:** `1G.md` L40; literal anchor: `PrimitiveDef`; `1G.md` L40; literal anchor: `registered\_traversals`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** NORMAL TOOLING/MAINTENANCE OPPORTUNITY; not a release gate.

**Source account.** The review proposes each primitive registering a structural pattern, semantic rules, documentation and optimization traversals. This is intended to avoid one unmaintainable classifier and generate better hints and documentation.

**Present assessment / proposed reconstruction.** Preserve a single authoritative description of supported surface forms and their diagnostic expectations. Registration must still handle overlap, ambiguity, binding and priority deterministically. A linked transformation is a candidate whose semantic/operational proof is independent of the fact that the primitive registered it.

**Next discriminating work.** Generate one reader-facing reference and one parser/diagnostic test from a pinned description. Test ambiguous registered patterns and an unsupported expansion before extending the registry.

**Prior lineage:** RC-084, RC-188, RC-190, RC-211, RC-304.  
**New reference probes:** No execution claimed for this record.

### RC-404 — Bootstrap the library and compiler in explicit stages without letting recognition certify itself

**Source:** `1G.md` L66–L71; `1G.md` L235–L238; `1G.md` L254; literal anchor: `bootstrap\_mastergraph`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** HIGH BOOTSTRAP/IMPORT ACCOUNT; not a release gate.

**Source account.** The discussion repeatedly proposes a small Rust stage, compilation of foundational library definitions, a richer Navigator, and eventual self-hosting. Category, Semigroup and Fix are the hardcoded seed in one sketch.

**Present assessment / proposed reconstruction.** Recover the staged dependency graph, not the assertion that a few names settle bootstrap consistency. Formation/checker primitives, library declarations, library realization and compiled compiler products have distinct trust roles. Compiling a definition using a declared seed is not independent proof of all its laws. A completed stage should identify the exact output used by the next stage.

**Next discriminating work.** Preserve practical bootstrap milestones and later source evidence. Do not require self-hosting, a global corpus, or the full research engine before an independently usable native preview.

**Prior lineage:** RC-050, RC-187, RC-203, RC-264, RC-275, RC-350.  
**New reference probes:** No execution claimed for this record.

### RC-405 — Small code targets and repeated final-blueprint endorsements are not evidence of reduced semantic complexity

**Source:** `1G.md` L40; literal anchor: `Core Compiler`; `1G.md` L197–L201; `1G.md` L276; literal anchor: `The Verdict`. Exact source hashes and byte spans are in `metadata/records.json`.  
**Historical evidence:** SOURCE_DESIGN_AND_PRESENT_ASSESSMENT.  
**Design-capture priority:** PROCESS/ARCHITECTURAL SCOPE; not a release gate.

**Source account.** The plan advertises a sub-300-line parser, roughly 3000-line compiler and a twelve-week complete rewrite; several reviewers call successive incompatible versions definitive before later identifying core contradictions.

**Present assessment / proposed reconstruction.** Retain minimal mechanisms and readable specifications as goals. Moving parsing work to classification, semantic interpretation, a database or a runtime does not make it disappear. Smaller trusted and untrusted components are different measures. A phase timeline or repeated praise is not implementation evidence, and rejecting one merged draft does not prove every alternative design unsound.

**Next discriminating work.** Track exact capability, responsibility and integrated consumer instead of headline line counts. Preserve revisions and the actual owner choices; avoid another whole-architecture rewrite justified only by unification rhetoric.

**Prior lineage:** RC-027, RC-050, RC-082, RC-090, RC-175, RC-187, RC-272.  
**New reference probes:** No execution claimed for this record.


# 42. Constructive reconstructions and recovered application directions

Everything in this section marked **present reconstruction** is a newly stated argument or experiment based on an identified source question. It is not silently attributed to the historical dialogue and is not claimed as a novel mathematical discovery. Historical descriptions and future implementation proposals remain separate from the exact finite experiments.

## 42.1 Preserve the exact-first flagship plan and its useful controller surface

**Historical basis:** Old TSP L114–152; RC-353–356. The owner’s plan is to establish an exact solver and improve its controller/toolkit, then build the richer anytime meta-algorithm. Finsler distances, speeds and angles are proposed sources of useful information, with exactness and actual performance retained. The response adds unsupported claims of inevitable superiority and a supposed lack of geometric capability in Concorde.

**External check:** Concorde’s own site describes a symmetric-TSP code and a substantial callable library. Its official companion material describes geometric bounds, cutting planes, a heuristic incumbent and branch-and-bound. Thus geometry is not, by itself, a capability absent from the baseline. A meaningful advance must identify a genuinely different analysis, cut, representation, ordering or controller and demonstrate what it changes. The asymmetric/Finsler extension also needs an exact input/solver relationship; it cannot be assumed from Concorde’s name. See EARLY-EXT-01–03.

**Proposed useful first experiment:** expose a real exact reference solver’s states and a small menu of actions: branch choice, cut proposal, incumbent improvement, structural analysis or stopping a costly optional analysis. Keep the underlying feasible problem and valid bound calculations fixed. Compare the new controller with the same engine’s baseline policy under a declared workload and total cost. A small solver or a callable existing solver can supply a reference before a complete Loom port; this is a present sequencing alternative, not a reinterpretation of the historical “implement Concorde” instruction.

A solver can already publish completed feasible incumbents and justified bounds during an unfinished exact search. That is compatible with the later broad anytime product being a larger orchestration goal, not proof that the owner’s two stages were meaningless. Keep best known solution progress separate from progress in certifying it. No current Foundation or W2 deliverable is made dependent on this project.

## 42.2 A geometric cut proposal needs a claim about tours, not merely a picture

**Historical basis:** Old TSP L129–140; RC-355.

For a globally valid tour inequality, the required statement is that every original feasible tour satisfies the inequality. A branch-local cut can instead be conditional on that branch. A restriction that retains some optimum is a third statement; a heuristic proposal is a fourth.

**Present finite control.** At the four corners of a 3-by-4 Euclidean rectangle, both diagonals can occur in a legal Hamiltonian tour. The tours using both diagonals cost either 16 or 18; the perimeter optimum is 14. Therefore the inequality

\[
x_{02}+x_{13}\le 1
\]

is not valid for every legal tour, even though it preserves the optima of this exact four-point instance. The new P01 checks all oriented tours rooted at one vertex. This does not establish a general theorem for arbitrary embeddings or for rounded distances.

On the same labelled vertices, assign cost 1 to the edges of the crossing cycle `0–2–1–3–0` and cost 9 to the other two edges. Its optimum is 4 and every optimum uses both diagonals. Reusing the picture-based exclusion would now remove the original optimum.

The positive direction remains substantial: geometry can propose a valid cut, expose an exchange/dominance argument, construct a feasible incumbent, or provide a lower-bound surrogate. The consumer checks the appropriate relationship. A candidate-generation mechanism need not itself be trusted as a theorem prover.

P01 also checks a genuine subtour inequality against all 120 oriented six-vertex tours. Two disjoint triangles satisfy the degree-two equations but violate the cut requiring at least two edges across the chosen three-vertex boundary. Removing that relaxation point does not change any coefficient of the original distance table. No LP solver was executed in this probe.

## 42.3 Reweighting can change a structural classification while preserving every fixed-length tour’s ordering

**Historical motivation:** Old TSP L156–237 asks how search refinements can expose more useful geometry. The following is a **present reconstruction**, not a claim that the source already contained this transformation.

Take a complete undirected instance on \(n\ge3\) distinct vertices, with exact finite positive symmetric edge costs \(c_{ij}\), zero diagonal, and ordinary Hamiltonian cycles. Choose

\[
K\ge\max\left(0,\max_{i,j,k\ \mathrm{distinct}}(c_{ik}-c_{ij}-c_{jk})\right).
\]

Set

\[
c'_{ii}=0,\qquad c'_{ij}=c_{ij}+K\quad(i\ne j).
\]

For distinct vertices,

\[
c'_{ik}\le c'_{ij}+c'_{jk}
\]

is exactly the condition \(c_{ik}-c_{ij}-c_{jk}\le K\). Positivity and symmetry are retained, so this is a metric instance under these assumptions. If a broader input permits zero costs between distinct vertices, choose an additional positive offset when strict separation is required. Missing edges or infinite costs are outside this construction as stated.

Every Hamiltonian cycle uses exactly \(n\) edges, hence

\[
C_{c'}(T)=C_c(T)+nK.
\]

All tour orderings and the set of optimum tours are preserved. An optimal value is recovered by subtracting \(nK\). This is not an isometric embedding of the original edge costs, and the original table remains nonmetric if it was nonmetric before.

There is a useful generalization. Reweight undirected edges by

\[
c'_{ij}=c_{ij}+u_i+u_j.
\]

Each tour uses degree two at each vertex, so its objective shifts by \(2\sum_i u_i\). The cost change lies in a direction fixed by the tour’s degree equalities. This is a relationship to retain in a future representation-search catalogue, not a claim that arbitrary reweightings preserve the problem.

### Exact optimization and approximation ratios separate

For the crossing-cycle cost table above, \(K=7\). The original optimum 4 becomes 32. Another tour of cost 20 becomes 48. Its shifted ratio is \(48/32=3/2\), while its original ratio is \(20/4=5\). This is a witness about the guarantee a translated tour can satisfy, not a run of a 3/2-approximation algorithm.

In general, \(C'\le\alpha\operatorname{OPT}'\) implies

\[
C\le\alpha\operatorname{OPT}+(\alpha-1)nK,
\]

not necessarily \(C\le\alpha\operatorname{OPT}\).

Moreover, any degree-two fractional solution satisfies \(\sum_e x_e=n\), so its LP objective shifts by the same \(nK\). Under the same feasible LP region, the minimizers and absolute primal/relaxation gap are unchanged. A new Metric label is therefore not proof of stronger branch-and-cut bounds or a speedup. Structural applicability and performance still need separate assessment.

P02 checks 4,096 positive symmetric four-vertex tables (2,066 initially nonmetric), 24,576 tour-objective translations, and 4,096 rational degree-two fractional controls. These finite checks accompany the general equalities; they do not replace them or establish large-instance performance.

## 42.4 Useful geometry can be exact, approximate or one-sided

**Historical basis:** Old TSP’s hierarchy and higher-dimensional discussion, RC-357–358.

For a finite metric \(d\) on vertices \(v_1,\ldots,v_n\), define the distance-coordinate map

\[
\Phi(v)=(d(v,v_1),\ldots,d(v,v_n)).
\]

Triangle inequality gives

\[
|d(x,v_i)-d(y,v_i)|\le d(x,y).
\]

At the coordinate for \(v_i=y\), equality holds. Consequently

\[
\|\Phi(x)-\Phi(y)\|_\infty=d(x,y).
\]

This is an exact maximum-norm representation. It is not automatically Euclidean or a smooth/strongly convex Finsler realization, and storing \(n\) coordinates may have substantial cost. A smaller landmark subset gives a lower distance bound, not necessarily equality. Its value depends on the consumer’s requested guarantee.

The four-cycle shortest-path metric has an exact representation this way but cannot be embedded isometrically into Euclidean space in any dimension. Two opposite vertices are distance 2 apart, and both of the other vertices would have to be their unique Euclidean midpoint; those two vertices are themselves distance 2 apart. P03 also supplies the equivalent negative Gram quadratic form of -4 using exact rational arithmetic.

**One-sided positive.** Original costs `c01=1`, `c12=1`, `c02=9` violate triangle inequality. Place the three vertices at positions 0, 1 and 2 on a line. The line distances \(g\) satisfy \(g_{ij}\le c_{ij}\). Therefore every tour’s geometric cost is no larger, and \(\operatorname{OPT}_g\le\operatorname{OPT}_c\). P03 obtains 4 and 11 respectively. Geometry supplies a justified lower-bound problem even though the original is nonmetric.

For conventional nonreversible Finsler geometry, the length-derived forward distance can be asymmetric, while concatenating paths still supplies its directed triangle relationship. Local tangent norms, chosen-path travel costs, shortest-path distances and arbitrary finite cost tables must be named separately. The external primary sources in EARLY-EXT-04 support that terminology; they do not provide an already imported Loom representation.

The consequence is a **portfolio of checked relationships**, not a replacement of direct structure recognition or of the owner’s Finsler research interest.

## 42.5 The farthest-anchor idea has an exact path-table reference

**Historical basis:** Old TSP L257–285; RC-359–360.

Fix distinct anchors \(a,z\), and write \(R=V\setminus\{a,z\}\). Let \(H_{a,z}(S)\) be the minimum cost of an a-to-z path whose internal vertices are exactly \(S\), each visited once. An unavailable path has an explicit no-path result; no finite cost is invented for it. Then

\[
\operatorname{OPT}=\min_{S\subseteq R}\left(H_{a,z}(S)+H_{z,a}(R\setminus S)\right).
\]

Every Hamiltonian cycle splits at the two anchors, and every pair of such complementary paths concatenates to a Hamiltonian cycle. The direction of the second path matters for asymmetric costs. Empty internal sets are permitted as direct anchor edges when present.

The reference is exact because it retains **all** relevant partitions and path states, not because its chosen anchor is farthest or its partition is balanced. In the six-cycle metric, with anchors 0 and 3, the balanced sets `{1,2}` and `{4,5}` yield total 6. The equally balanced sets `{1,4}` and `{2,5}` yield 10. P04 checks exact optimum recovery for all 30 ordered anchor pairs of that instance and all 20 pairs of a separate directed five-vertex instance.

A fixed geometrically selected partition can still build a useful incumbent. A recursive method may later justify a smaller sufficient boundary or pruning criterion. None requires claiming that one fixed bisection captures every optimum. The size and maintenance of the retained state interface are part of the computation cost.

**Rerooting:** rotating a fixed static closed directed tour preserves its edge sequence cyclically; reversing it may change the edges and cost. P05 gives rotation costs 3,3,3 and reverse cost 15. A deterministic nearest-neighbor illustration on one symmetric instance gives costs 4,5,5,4 for different starts. This is not a measurement of the owner’s farthest-point algorithm. It illustrates the distinction between an invariant optimization problem and a start-sensitive search procedure.

A useful anchor score can eventually consider balance, boundary-state size, compatibility, available structure and actual bound quality, rather than only a 50/50 count. Those are proposals to compare, not recovered performance findings.

## 42.6 Other early application candidates are concrete enough to preserve

The supplied sources support a broader application portfolio, although Old TSP itself chiefly concerns TSP and testing. Do not attribute the following entire list to its missing Canvas summary.

| Candidate | Actual source | First bounded demonstration proposed here | What is not implied |
|---|---|---|---|
| Exact TSP controller/toolkit | Old TSP L114–152 | A real exact baseline plus one useful checked contribution | Guaranteed superiority, arbitrary Finsler fit, or current preview requirement |
| Representation-independent data-processing recipes | 2G L7, L30–37 | One pure recipe over two collection/process realizations, then an early-stop discriminator | Unqualified eager/lazy/parallel equivalence |
| Mathematical navigation and structural edit tools | 1G L40, L215 | Explain one exact dependency and publish one separately checked edit | One universal engine or automatic preservation of every proof |
| Proof-carrying data | 1G L77–82 | Validate one exact immutable collection and reject mismatched data/comparator | Authentication, safe parsing or all program correctness from a proof tag |
| Semantic delta modules | 1G L84–89 | Apply an exact delta to a pinned base, check result and measure complete distribution cost | Automatic compression or suitability for a private binary release |
| Living Compiler service | 2G L7, L39–45 | Generate, check, compile and invoke one callable with explicit lifetime | Mandatory runtime compiler, implicit global model mutation or loss of AOT |

A promising ordinary-library demonstration need not wait for a full TSP engine. That is a current recommendation about incremental demonstration, not a change to the original flagship order or an instruction to change the release plan.

### Algorithmic recipes and process contracts

The source explicitly invokes transducers. A recipe describes reusable processing; its realization still has a process contract. The official Clojure reference makes initialization, stepping, completion, early termination and per-process state explicit (EARLY-EXT-05). Loom need not copy that exact interface, but it should not erase those responsibilities.

P07 fixes one interpretation of the displayed mathematical pipeline: square, increment, then retain even outputs. Eager and elementwise executions produce `[2,2,10]` on inputs `[-2,-1,0,1,2,3]`. This is a stipulated reference order, not proof that historical Loom’s quoted composition syntax implemented it.

A second, new recipe stops after one checked increment. On bounded inputs `[0,3]` in `[-4,3]`, the demand-limited process returns 1 without examining 3; eagerly materializing both increments overflows. The purpose is not to introduce lazy language semantics. It shows that an explicitly demand-limited library consumer cannot be replaced by a different evaluation contract merely because the recipe’s mathematical element function is the same.

### Stable libraries as amortized reasoning

The 2G correction is a useful product criterion: everyday use of an established library should not require users to restate the same proof. Exact operations, models, assumptions and reusable realization contracts can carry that work. The caller still supplies its actual-use conditions and the compiler still performs its mandatory checks. New reasoning should have a clear consumer: an otherwise unavailable method, a necessary correctness obligation or an explicitly requested explanation/discovery task.

This is compatible with incomplete recognizers, runtime facts and optional exploratory search. It is not a claim that arbitrary applications of correct libraries satisfy unstated user intentions or that failure to prove a required premise authorizes its use.

## 42.7 Preserve the shared navigation insight without repeating the unification cycle

**Historical basis:** 1G L40, L122–140, L215–254, L276–305; RC-379–389, RC-397–399.

The source goes through three different proposals: a tree zipper and semantic graph; an everything-ASG and universal Navigator; then a separate program graph, knowledge graphs and context bridge. A later unification briefly declares the Navigator to be the runtime and eliminates machine code from the explanation. All receive strong endorsements before another review rejects the merged narrative.

The constructive invariant is not the number of graphs or helper types. It is the distinction between **what is being traversed, what the traversal may change, what question it answers, and what the output authorizes**.

Common storage and query infrastructure can coexist with distinct phase products. Semantic feedback can initiate a newly checked candidate without leaking layout or performance policy backward into mathematical meaning. Navigation can identify a focus; a change can produce a candidate; checking can establish the required relation; publication can supply an accepted result to the actual consumer. A user edit need not promise the same postcondition as an optimizer.

Two concrete source sketches demonstrate why representation details matter. The content-addressed subtree proposal omits interpretation dependencies; P06 evaluates identical `x+1` syntax to 3 and 10 under different bindings. The unindexed producer-edge sketch loses argument roles: the same producer set yields `a-b=2` or `b-a=-2`. The historical implementations might contain additional fields; this is a boundary requirement exposed by their displayed sketches, not a live-code finding.

The same caution applies to proof traces. P10 models the displayed history-only validator and shows unchanged valid history alongside a changed emitted result. To certify the executable, the absent bridge must be established; nothing about the usefulness of a history viewer is denied.

## 42.8 A smaller foundation should remove duplication, not necessary distinctions

**Historical basis:** 1G’s primitive lists, Sort/Fix proposals and structural algebra; RC-371–378, RC-387, RC-394.

Three early conflations deserve explicit lineage in the current design account:

* A theory Sort names a mathematical role; a universe level controls formation in a logic; a dependent family varies with an index. None is merely a different spelling of the others.
* An initial-algebra fixed point, a computation’s recursive fixed point and a productive infinite observation structure are not interchangeable under one `Fix` label.
* A law’s statement, its proof, a checker implementing an admitted method and a transformer using it can share representations without sharing authority.

For theory conjunction over the same exact signature, model satisfaction of both theories means satisfying both collections of required clauses. P08’s unary example demonstrates the cost of intersecting distinct law lists: it admits all 27 functions instead of the one model satisfying both idempotence and involution. General mixed-signature composition still needs explicit identifications; this miniature does not select a complete construction calculus.

There is also a positive fold-fusion shape. Given an initial F-algebra and algebras alpha and beta, a map h satisfying

\[
h\circ\alpha=\beta\circ F(h)
\]

is an algebra homomorphism. Then both \(h\circ\operatorname{cata}(\alpha)\) and \(\operatorname{cata}(\beta)\) are homomorphisms from the initial algebra to beta, hence agree by uniqueness. This is the relevant theorem, not an untyped `cata(f,cata(g,x))` textual replacement. EARLY-EXT-07 provides a primary implementation-description comparison; its broader code and open proofs were not validated here. Executable use still needs its observation and usage correspondence.

The current primitive-tier and mandatory-phase work already offers homes for these distinctions. Their historical origin does not justify rebuilding the foundation again.

# 43. Cross-source lineage and present priority

| Early source mechanism | Later recovered connection | Recommended disposition now |
|---|---|---|
| Exact baseline plus an improved TSP controller | GB incumbents/bounds; Bertram in-process transfer rather than quality multipliers | Keep as a concrete research application; test one real contribution before a universal controller |
| Finsler/geometry analysis guided by metrics | SRE applicability, multiple interpretations and checked reformulations | Preserve direct fit, useful restrictions, bounds and exact reductions side by side |
| Move anchor, split outward/return paths | Hermit complete boundary tables | Add the exact path decomposition and balanced-partition control to research lineage |
| Stable libraries with low user proof burden | Modular evidence, algorithm-bearing libraries, scoped witnesses | Give the user-origin correction prominent explanatory status |
| Transformation recipes independent of containers | Lawful views and staged specialization | Develop one ordinary library example rather than making TSP the only demonstration |
| Zipper/Navigator, phases and source breadcrumbs | Proof-aware editing, accepted change, dependency-sensitive refresh | Share responsibility vocabulary; do not mandate one IR, store or traversal implementation |
| Laws as functions and traces as proofs | Distinct statement/checker/realization/correspondence products | Preserve the useful interfaces, reject self-certification |
| Hash-addressed subtrees | Dependency-sensitive caching and absence dependencies | Require sufficient interpretation inputs for each reused result |
| Mathematical and strategic primitive split | Existing primitive-restoration tiers | Record coverage before proposing new primitive commitments |
| Proof-carrying data and semantic delta modules | Runtime witness and checked-edit/publication concepts | Preserve as separately selectable applications and disclosure choices |
| Living Compiler and restored ABI concern | JIT, AOT, library outputs and callable lifetimes | Keep delivery modes distinct and source-bound |

**Highest-value additions to the design account:** the original proof-burden correction; the exact TSP controller scope; the cut-versus-optimality-preservation distinction; the anchor/path boundary result; explicit library recipes/process contracts; and the distinct Sort/Fix meanings. Many underlying obligations are already represented in the current target. Record historical lineage and new discriminators rather than duplicating normative rules or opening an ADR for every entry.

The research ideas should not be converted into new W1/W2 gates merely because they motivate a future API. A near-term blocker needs a concrete demonstration that an impending identity/representation choice would lose required information, plus an explicit owning decision. This recovery pass did not inspect a current checkout or authorize such a decision.

# 44. Source-recovery leads and unresolved evidence

1. **Old TSP Canvas material.** “Loom: Design Details, Rationale & Future Directions,” the early requested TSP meta-algorithm summary, and the final requested TSP vision document. Their bodies are not in this export.
2. **The missing 1G Canvas postimages.** The responses at L205–211 and L266–272 claim updates but do not include the updated artifacts. The later pasted documents remain their own available subjects.
3. **LAGIF and the original property/instance importer.** 2G reports mathematical libraries, dependent sorts and complete Finsler/geodesic support. Find exact definitions, generators, implementation bodies and admitted checking before assigning implementation status.
4. **Early interpreter/ASG field definitions.** The displayed graph lacks enough port and phase detail to validate execution. Seek actual source rather than infer its absence from a schematic enum.
5. **User-defined optimizer and emitted-artifact bridge.** Determine which concrete checker was meant by `law.verify` and whether the machine-code field was ever bound to its source derivation.
6. **The original transducer-style library APIs.** Recover construction state, reducing functions, early termination, completion and realized input/output contexts if code exists.

The exported material does not establish “first ever” invention dates, a completed Concorde port, a compiled universe checker, executable Finsler manifolds, a finished self-hosted compiler, or a sound universal optimizer. None is declared impossible or absent from all later code. These are exact-source questions left open.

# 45. Narrow external checks

External sources were used only to check specific technical comparisons. They do not overwrite the historical record or become current Loom authority. No external proof assistant, solver, package or compiler was executed.

| ID | Primary source | Used for | Limit |
|---|---|---|---|
| EARLY-EXT-01 | Concorde official home: `https://math.uwaterloo.ca/tsp/concorde/` | Symmetric-TSP scope, callable library and stated source-use conditions | No Concorde benchmark or implementation audit |
| EARLY-EXT-02 | Concorde official README: `https://math.uwaterloo.ca/tsp/concorde/DOC/README.html` | Distinct exact solver, Linkern, edge generation and LP dependency | Historical release documentation, not a current-platform deployment test |
| EARLY-EXT-03 | William Cook’s official TSP app explanation: `https://www.math.uwaterloo.ca/tsp/app/encounter.html`; `https://www.math.uwaterloo.ca/tsp/iphone/about.html` | Existing geometric bounds, valid cuts, heuristic incumbent and branch-and-bound | Does not establish the performance or novelty of a proposed Loom improvement |
| EARLY-EXT-04 | Javaloyes, Lichtenfelz and Piccione, *Almost isometries of non-reversible metrics with applications to stationary spacetimes*: `https://arxiv.org/abs/1205.4539`; Daniilidis, Jaramillo and Venegas, *Smooth semi-Lipschitz functions and almost isometries between Finsler manifolds*: `https://doi.org/10.1016/J.JFA.2020.108662` | Nonreversible Finsler/quasi-metric distinction and exact distance relationships | No universal finite-data Finsler fitting method; no implementation imported |
| EARLY-EXT-05 | Clojure official transducer reference: `https://clojure.org/reference/transducers` | Context-independent recipes with explicit process, completion, early termination and state contracts | Loom syntax/order and runtime capabilities remain separately selected |
| EARLY-EXT-06 | Lean official universe reference: `https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/` | A universe requires formation/instantiation rules; `Sort` there is not a Loom theory role | No transplant of Lean’s logic or claim that historical Loom implements it |
| EARLY-EXT-07 | Author-maintained RecursionSchemes documentation: `https://alipson.me/projects/recursion-scheme-zoo/index` | Explicit algebra-homomorphism cata-fusion signature and distinction between initial/terminal constructions | The page explicitly reports some deferred proofs elsewhere; no whole-library certification or Lean run |

The isolated word **orthoduction** appears in 1G’s confluence discussion. The source does not define an independent calculus for it, and a targeted search did not supply an authoritative definition for the claimed use. It is retained as historical vocabulary, not silently substituted for confluence, orthogonality or commutation.

# 46. Ten new reference probes

These are **new exact finite mathematical/contract illustrations**, not recovered Loom implementations, not compiler conformance and not performance benchmarks. Python integers and `fractions.Fraction` avoid floating-point comparison. Each final run executes the same supplied script, and both final result files match byte-for-byte.

| Probe | Claim exercised |
|---|---|
| P01 | A globally valid cut differs from an optimum-preserving restriction; one genuine subtour control |
| P02 | Uniform/degree-potential objective translation; metricization; loss of approximation-ratio transport |
| P03 | Exact maximum-norm metric representation, non-Euclidean control, and geometric lower envelope |
| P04 | Exact two-path decomposition with all subsets; fixed balanced partition loses optimality |
| P05 | Closed-tour rotation versus reversal; one start-sensitive heuristic |
| P06 | Syntax-only cache and unindexed operand encoding lose interpretation information |
| P07 | Pure recipe agreement and an early-stop versus eager-overflow distinction |
| P08 | Same-signature theory conjunction and nonzero-carrier closure |
| P09 | Determinism, nonconfluence, termination and strictness are different properties |
| P10 | History-only certification, incomplete metamorphic testing, and state-only idempotence |

**Probe development correction:** an initial assertion incorrectly required every rectangle tour using both diagonals to cost 18. Enumeration found the other crossing orientation with cost 16. The final script records `{16,18}`, retains a named cost-18 tour, and compares both with perimeter optimum 14. That failure was in this reviewer’s new fixture, not historical code or Loom. Two final successful runs followed the correction. It is retained here rather than presented as an uninterrupted first-pass success.

## 46.1 Complete final source

```python
#!/usr/bin/env python3
"""NEW finite reviewer reconstructions. Not historical code, Loom tests, or timing benchmarks.
Python standard library only. Exact integers/Fractions; input records are not modified.
Run without -O. Scope and measured comparison counts are printed as deterministic JSON.
"""
from __future__ import annotations
from fractions import Fraction as Q
from itertools import combinations, permutations, product
from pathlib import Path
import hashlib
import json

if not __debug__:
    raise SystemExit('Run without -O: this experiment requires its assertions.')

def cycles(n: int, start: int = 0):
    for tail in permutations(i for i in range(n) if i != start):
        yield (start,) + tail

def cycle_cost(c, t):
    return sum(c[t[i]][t[(i + 1) % len(t)]] for i in range(len(t)))

def edge_set(t):
    return {tuple(sorted((t[i], t[(i + 1) % len(t)]))) for i in range(len(t))}

def matrix(n, weights):
    c = [[0] * n for _ in range(n)]
    for (i, j), w in zip(combinations(range(n), 2), weights):
        c[i][j] = c[j][i] = w
    return c

def triangle_witnesses(c):
    n = len(c)
    return [(i, j, k) for i in range(n) for j in range(n) for k in range(n)
            if c[i][k] > c[i][j] + c[j][k]]

def path_min(c, a, z, internal):
    best = None
    for p in permutations(internal):
        t = (a,) + p + (z,)
        value = sum(c[t[i]][t[i+1]] for i in range(len(t)-1))
        if best is None or value < best:
            best = value
    return best

def split_opt(c, a, z):
    rest = tuple(i for i in range(len(c)) if i not in (a,z))
    rows = []
    for mask in range(1 << len(rest)):
        left = tuple(rest[i] for i in range(len(rest)) if mask & (1 << i))
        right = tuple(x for x in rest if x not in left)
        rows.append((left, path_min(c,a,z,left) + path_min(c,z,a,right)))
    return min(v for _,v in rows), rows

def test_cut_claims():
    # Exact Euclidean distances of a 3x4 rectangle (no rounded arithmetic).
    c = matrix(4, [3,5,4,4,5,3])
    ts = tuple(cycles(4))
    crossing = tuple(t for t in ts if {(0,2),(1,3)} <= edge_set(t))
    assert crossing and {cycle_cost(c,t) for t in crossing} == {16,18}
    assert cycle_cost(c,(0,2,1,3)) == 18
    opt = min(cycle_cost(c,t) for t in ts)
    assert opt == 14
    assert all(not ({(0,2),(1,3)} <= edge_set(t)) for t in ts if cycle_cost(c,t)==opt)
    # The proposed crossing inequality fails on legal tours, so is not a valid
    # inequality of the all-tour polytope, even though this instance's optima survive it.
    cheap_cross = matrix(4,[9,1,1,1,1,9])
    assert min(cycle_cost(cheap_cross,t) for t in ts) == 4
    assert all({(0,2),(1,3)} <= edge_set(t) for t in ts if cycle_cost(cheap_cross,t)==4)
    # Six-vertex disconnected cycle cover satisfies degree equations but fails
    # a genuine subtour cut. Adding the cut changes feasible x, not the input costs.
    n=6
    cover={(0,1),(1,2),(0,2),(3,4),(4,5),(3,5)}
    assert all(sum(v in e for e in cover)==2 for v in range(n))
    subset={0,1,2}
    assert sum((u in subset)!=(v in subset) for u,v in cover)==0
    checked=0
    for t in cycles(n):
        assert sum((u in subset)!=(v in subset) for u,v in edge_set(t))>=2
        checked+=1
    return {'status':'PASS','rectangle_optimum':opt,'named_crossing_tour_cost':18,'all_crossing_costs':[16,18],
            'crossing_tours_in_oriented_enumeration':len(crossing),
            'arbitrary_cost_crossing_optimum':4,'genuine_subtour_cut_tour_checks':checked,
            'scope':'valid tour inequality versus optimum-preserving restriction; no LP solver executed'}

def test_uniform_metricization():
    ts = tuple(cycles(4)); cases=nonmetric=checks=0
    example=matrix(4,[9,1,1,1,1,9])
    for weights in product(range(1,5),repeat=6):
        c=matrix(4,weights)
        k=max([0]+[c[i][j]-c[i][v]-c[v][j]
                     for i,j,v in permutations(range(4),3)])
        cp=[[0 if i==j else c[i][j]+k for j in range(4)] for i in range(4)]
        assert not triangle_witnesses(cp)
        a=[cycle_cost(c,t) for t in ts]; b=[cycle_cost(cp,t) for t in ts]
        for x,y in zip(a,b):
            assert y==x+4*k; checks+=1
        assert {i for i,x in enumerate(a) if x==min(a)}=={i for i,x in enumerate(b) if x==min(b)}
        nonmetric+=bool(k); cases+=1
        # A rational convex combination of two tours still has degree 2.
        e0,e1=edge_set(ts[0]),edge_set(ts[2])
        x={e:Q(1,3)*(e in e0)+Q(2,3)*(e in e1) for e in combinations(range(4),2)}
        assert all(sum(w for e,w in x.items() if v in e)==2 for v in range(4))
        assert sum(x[e]*cp[e[0]][e[1]] for e in x)-sum(x[e]*c[e[0]][e[1]] for e in x)==4*k
    k=7; cp=[[0 if i==j else example[i][j]+k for j in range(4)] for i in range(4)]
    assert not triangle_witnesses(cp)
    assert min(cycle_cost(cp,t) for t in ts)==32
    bad=(0,1,2,3)
    assert cycle_cost(example,bad)==20 and cycle_cost(cp,bad)==48
    assert Q(48,32)==Q(3,2) and Q(20,4)==5
    # General vertex-potential shift preserves degree-two objectives as well.
    u=(2,-1,3,0)
    cq=[[0 if i==j else example[i][j]+u[i]+u[j] for j in range(4)] for i in range(4)]
    assert all(cycle_cost(cq,t)-cycle_cost(example,t)==2*sum(u) for t in ts)
    return {'status':'PASS','symmetric_positive_4_vertex_tables':cases,'initially_nonmetric_tables':nonmetric,
            'tour_cost_translation_checks':checks,'degree_two_fractional_checks':cases,
            'ratio_control':{'offset':7,'original_optimum':4,'shifted_optimum':32,
                             'other_tour_original_cost':20,'other_tour_shifted_cost':48,
                             'original_ratio':'5','shifted_ratio':'3/2'},
            'scope':'exact optimum transport; neither a faster solver nor approximation-ratio preservation'}

def test_geometric_interfaces():
    d=[[min(abs(i-j),4-abs(i-j)) for j in range(4)] for i in range(4)]
    assert not triangle_witnesses(d)
    points=[tuple(row) for row in d]
    checks=0
    for i,j in product(range(4),repeat=2):
        assert max(abs(a-b) for a,b in zip(points[i],points[j]))==d[i][j];checks+=1
    # Squared-distance Gram matrix relative to point 0. A negative quadratic form
    # excludes an isometric Euclidean embedding in any dimension for this instance.
    gram=[[Q(d[0][i]**2+d[0][j]**2-d[i][j]**2,2) for j in (1,2,3)] for i in (1,2,3)]
    witness=(1,-1,1)
    quadratic=sum(witness[i]*gram[i][j]*witness[j] for i in range(3) for j in range(3))
    assert quadratic<0
    # A nonmetric original can still admit a useful geometric lower envelope.
    c=[[0,1,9],[1,0,1],[9,1,0]]
    g=[[abs(i-j) for j in range(3)] for i in range(3)]
    assert triangle_witnesses(c)
    assert all(g[i][j]<=c[i][j] for i,j in product(range(3),repeat=2))
    assert all(cycle_cost(g,t)<=cycle_cost(c,t) for t in cycles(3))
    assert min(cycle_cost(g,t) for t in cycles(3))==4
    assert min(cycle_cost(c,t) for t in cycles(3))==11
    return {'status':'PASS','max_norm_embedding_pair_checks':checks,
            'four_cycle_gram_negative_value':str(quadratic),'geometric_lower_envelope':{'original_optimum':11,'lower_optimum':4},
            'scope':'exact finite metric embedding and one-sided geometric contribution; no smooth manifold fit'}

def test_two_paths():
    c=[[min(abs(i-j),6-abs(i-j)) for j in range(6)] for i in range(6)]
    assert not triangle_witnesses(c)
    optimum=min(cycle_cost(c,t) for t in cycles(6))
    assert optimum==6
    count=0
    for a,z in permutations(range(6),2):
        found,_=split_opt(c,a,z); assert found==optimum;count+=1
    _,rows=split_opt(c,0,3)
    bad=dict(rows)[(1,4)];good=dict(rows)[(1,2)]
    assert bad==10 and good==6
    directed=[[0 if i==j else 1+(7*i+3*j+i*j)%11 for j in range(5)] for i in range(5)]
    dopt=min(cycle_cost(directed,t) for t in cycles(5));dc=0
    for a,z in permutations(range(5),2):
        value,_=split_opt(directed,a,z);assert value==dopt;dc+=1
    return {'status':'PASS','symmetric_anchor_pairs':count,'directed_anchor_pairs':dc,
            'cycle_metric_optimum':6,'balanced_good_partition_cost':good,'balanced_bad_partition_cost':bad,
            'scope':'complete subset-conditioned path decomposition; no scalable complexity claim'}

def test_root_choice():
    c=[[0,1,5],[5,0,1],[1,5,0]];t=(0,1,2)
    rotation_costs=[cycle_cost(c,t[i:]+t[:i]) for i in range(3)]
    assert rotation_costs==[3,3,3] and cycle_cost(c,(0,2,1))==15
    def nn(c,start):
        tour=[start];left=set(range(len(c)))-{start}
        while left:
            v=min(left,key=lambda v:(c[tour[-1]][v],v));tour.append(v);left.remove(v)
        return tuple(tour)
    found=None
    for weights in product(range(1,5),repeat=6):
        m=matrix(4,weights);costs=[cycle_cost(m,nn(m,s)) for s in range(4)]
        if len(set(costs))>1:
            found={'weights_01_02_03_12_13_23':list(weights),'nearest_neighbor_costs_by_start':costs};break
    assert found is not None
    return {'status':'PASS','directed_rotation_costs':rotation_costs,'reversed_cost':15,
            'start_sensitive_heuristic':found,
            'scope':'cyclic rotation versus reversal and heuristic sensitivity; not the proposed farthest-point implementation'}

def test_context_and_ports():
    syntax=('add',('ref','x'),('int',1))
    digest=hashlib.sha256(repr(syntax).encode()).hexdigest()
    def evaluate(env):return env['x']+1
    assert evaluate({'x':2})==3 and evaluate({'x':9})==10
    # Unlabelled incoming producer sets erase operand roles and multiplicity.
    refs={'a':3,'b':1}
    assert refs['a']-refs['b']==2 and refs['b']-refs['a']==-2
    assert frozenset(('a','b'))==frozenset(('b','a'))
    assert frozenset(('a','a'))==frozenset(('a',))
    return {'status':'PASS','identical_syntax_sha256':digest,'environment_results':[3,10],
            'same_producer_set_subtraction_results':[2,-2],
            'scope':'content-only cache and unordered/unindexed operand representation controls'}

def test_recipe_realization():
    data=tuple(range(-2,4))
    eager=[x*x+1 for x in data if (x*x+1)%2==0]
    def lazy(xs):
        for x in xs:
            y=x*x+1
            if y%2==0:yield y
    assert list(lazy(data))==eager==[2,2,10]
    # New illustration: the selected process asks for only one transformed item.
    def checked_add_one(x):
        if not -4<=x+1<=3:raise OverflowError
        return x+1
    trace=[]
    def demand(xs):
        for x in xs:
            trace.append(x);yield checked_add_one(x)
    g=demand((0,3));first=next(g)
    assert first==1 and trace==[0]
    eager_failed=False
    try:[checked_add_one(x) for x in (0,3)]
    except OverflowError:eager_failed=True
    assert eager_failed
    return {'status':'PASS','pure_recipe_results':eager,'demand_one_result':first,
            'demand_one_examined_inputs':trace,'eager_materialization_overflows':eager_failed,
            'scope':'same recipe requires an execution/observation contract; no implicit lazy-language adoption'}

def test_theory_composition():
    carrier=range(3);fs=list(product(carrier,repeat=3))
    idem=[f for f in fs if all(f[f[x]]==f[x] for x in carrier)]
    invol=[f for f in fs if all(f[f[x]]==x for x in carrier)]
    both=[f for f in fs if f in idem and f in invol]
    assert both==[(0,1,2)]
    assert (1,2,0) not in idem and (1,2,0) not in invol
    assert len(fs)==27
    # Deleting zero from rationals does not preserve a total addition operation.
    assert Q(1)+Q(-1)==0 and Q(1)!=0 and Q(-1)!=0
    return {'status':'PASS','unary_functions':27,'idempotent':len(idem),'involutive':len(invol),
            'satisfying_both':len(both),'law_list_intersection_with_no_common_clause_admits':27,
            'scope':'same-signature model conjunction; no general theory-composition calculus selected'}

def test_strategy_semantics():
    # Structural nonconfluence can coexist with a fixed deterministic strategy and
    # equal meaning. Neither strategy determinism nor semantic preservation proves termination.
    rewrites={'s':('a','b'),'a':(),'b':()}
    meaning={'s':5,'a':5,'b':5}
    deterministic=lambda x:rewrites[x][0] if rewrites[x] else x
    assert all(deterministic('s')=='a' for _ in range(20))
    assert rewrites['a']==rewrites['b']==() and 'a'!='b' and meaning['a']==meaning['b']
    # A self-loop rewrite can be deterministic and semantics-preserving indefinitely.
    state='q'
    for _ in range(20):state={'q':'q'}[state]
    assert state=='q'
    # Strictness is an observable language condition, not automatically a performance flag.
    def strict_program():
        value=3+1
        if not -4<=value<=3:
            return 'overflow'
        return 0
    strict=strict_program()
    lazy=0
    assert strict!=lazy
    return {'status':'PASS','deterministic_nonconfluent_normal_form':'a','alternative_normal_form':'b',
            'bounded_self_loop_steps':20,'strict_unused_expression_outcome':strict,'lazy_outcome':lazy,
            'scope':'finite models and a known syntactic self-loop, not proof from timeout'}

def test_evidence_and_tests():
    # This models only the displayed historical verifier's omission: it checks trace
    # edges and never reads the emitted code being advertised.
    def history_only(artifact):
        return all(before==after for before,after in artifact['trace'])
    good={'trace':[(0,0)],'code_result':0};wrong={'trace':[(0,0)],'code_result':1}
    assert history_only(good) and history_only(wrong)
    # A metamorphic sorting predicate without content preservation admits a constant output.
    def fake_sort(xs):return []
    xs=(3,1,2)
    assert all(fake_sort(xs)==fake_sort(p) for p in permutations(xs))
    assert sorted(fake_sort(xs))!=sorted(xs)
    # Algebraic state idempotence alone says nothing about duplicate observations.
    state=False;log=[]
    for _ in range(2):state=True;log.append('write')
    assert state and log==['write','write']
    return {'status':'PASS','history_only_accepts_changed_code':True,
            'permutation_metamorphic_test_accepts_always_empty':True,'idempotent_state_duplicate_trace':log,
            'scope':'new contract-insufficiency models; no historical executable was run'}

def main():
    tests=[('P01',test_cut_claims),('P02',test_uniform_metricization),('P03',test_geometric_interfaces),
           ('P04',test_two_paths),('P05',test_root_choice),('P06',test_context_and_ports),
           ('P07',test_recipe_realization),('P08',test_theory_composition),('P09',test_strategy_semantics),
           ('P10',test_evidence_and_tests)]
    results={name:fn() for name,fn in tests}
    print(json.dumps({'schema':'loom.early-recovery.reference-probes.v1','status':'PASS',
        'scope':'NEW FINITE REVIEWER RECONSTRUCTIONS; NOT RECOVERED IMPLEMENTATIONS OR LOOM CONFORMANCE',
        'source_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'probe_count':len(results),'results':results},indent=2,sort_keys=True))

if __name__=='__main__':main()
```

## 46.2 Observed final results

```json
{
  "probe_count": 10,
  "results": {
    "P01": {
      "all_crossing_costs": [
        16,
        18
      ],
      "arbitrary_cost_crossing_optimum": 4,
      "crossing_tours_in_oriented_enumeration": 4,
      "genuine_subtour_cut_tour_checks": 120,
      "named_crossing_tour_cost": 18,
      "rectangle_optimum": 14,
      "scope": "valid tour inequality versus optimum-preserving restriction; no LP solver executed",
      "status": "PASS"
    },
    "P02": {
      "degree_two_fractional_checks": 4096,
      "initially_nonmetric_tables": 2066,
      "ratio_control": {
        "offset": 7,
        "original_optimum": 4,
        "original_ratio": "5",
        "other_tour_original_cost": 20,
        "other_tour_shifted_cost": 48,
        "shifted_optimum": 32,
        "shifted_ratio": "3/2"
      },
      "scope": "exact optimum transport; neither a faster solver nor approximation-ratio preservation",
      "status": "PASS",
      "symmetric_positive_4_vertex_tables": 4096,
      "tour_cost_translation_checks": 24576
    },
    "P03": {
      "four_cycle_gram_negative_value": "-4",
      "geometric_lower_envelope": {
        "lower_optimum": 4,
        "original_optimum": 11
      },
      "max_norm_embedding_pair_checks": 16,
      "scope": "exact finite metric embedding and one-sided geometric contribution; no smooth manifold fit",
      "status": "PASS"
    },
    "P04": {
      "balanced_bad_partition_cost": 10,
      "balanced_good_partition_cost": 6,
      "cycle_metric_optimum": 6,
      "directed_anchor_pairs": 20,
      "scope": "complete subset-conditioned path decomposition; no scalable complexity claim",
      "status": "PASS",
      "symmetric_anchor_pairs": 30
    },
    "P05": {
      "directed_rotation_costs": [
        3,
        3,
        3
      ],
      "reversed_cost": 15,
      "scope": "cyclic rotation versus reversal and heuristic sensitivity; not the proposed farthest-point implementation",
      "start_sensitive_heuristic": {
        "nearest_neighbor_costs_by_start": [
          4,
          5,
          5,
          4
        ],
        "weights_01_02_03_12_13_23": [
          1,
          1,
          1,
          1,
          2,
          1
        ]
      },
      "status": "PASS"
    },
    "P06": {
      "environment_results": [
        3,
        10
      ],
      "identical_syntax_sha256": "f50316532a93538641f1384e041ec0f537f1f239d76673baa24bb8667218100e",
      "same_producer_set_subtraction_results": [
        2,
        -2
      ],
      "scope": "content-only cache and unordered/unindexed operand representation controls",
      "status": "PASS"
    },
    "P07": {
      "demand_one_examined_inputs": [
        0
      ],
      "demand_one_result": 1,
      "eager_materialization_overflows": true,
      "pure_recipe_results": [
        2,
        2,
        10
      ],
      "scope": "same recipe requires an execution/observation contract; no implicit lazy-language adoption",
      "status": "PASS"
    },
    "P08": {
      "idempotent": 10,
      "involutive": 4,
      "law_list_intersection_with_no_common_clause_admits": 27,
      "satisfying_both": 1,
      "scope": "same-signature model conjunction; no general theory-composition calculus selected",
      "status": "PASS",
      "unary_functions": 27
    },
    "P09": {
      "alternative_normal_form": "b",
      "bounded_self_loop_steps": 20,
      "deterministic_nonconfluent_normal_form": "a",
      "lazy_outcome": 0,
      "scope": "finite models and a known syntactic self-loop, not proof from timeout",
      "status": "PASS",
      "strict_unused_expression_outcome": "overflow"
    },
    "P10": {
      "history_only_accepts_changed_code": true,
      "idempotent_state_duplicate_trace": [
        "write",
        "write"
      ],
      "permutation_metamorphic_test_accepts_always_empty": true,
      "scope": "new contract-insufficiency models; no historical executable was run",
      "status": "PASS"
    }
  },
  "schema": "loom.early-recovery.reference-probes.v1",
  "scope": "NEW FINITE REVIEWER RECONSTRUCTIONS; NOT RECOVERED IMPLEMENTATIONS OR LOOM CONFORMANCE",
  "source_sha256": "31b58dda38dc2dbc486516483cc8632860f737206dc8babf1582d623bfaa8160",
  "status": "PASS"
}
```

# 47. Source identities, preservation and delivery checks

| Input | Bytes | SHA-256 |
|---|---:|---|
| `Old TSP.md` | 31,761 | `45c50b00918dc137770582374ce78bd1167db2e999d254caf8a896d2c764f505` |
| `1G.md` | 205,810 | `e2f78cc0c6c93a8e0d438d9447ced1628e70584f0611c105f863dd408ace756c` |
| `2G.md` | 31,891 | `a3bcf80a6e38e1924368474ffb81eadf23aaea83802388c3439354573a2c6772` |
| Prior cumulative ledger draft.6 | 645,547 | `6d32543ab39aacc018d02032db3de549061bd1f61454760c16db9b117d73f780` |

The preserved draft.6 body begins at `## 0. Authority boundary`, is **643,641 bytes**, and hashes to `a122d4e079bd884203d83b9498fdb59779d271a2243e7d498960f9de66e0096f`. Only the opening revision/navigation metadata changes; §§40–47 are appended after those exact predecessor bytes. All RC-001–RC-351 interpretations remain as recorded.

The new record headings are exactly **RC-352–RC-405**, in order. Each source line and literal anchor resolves to the bundled original file. Prior references resolve to existing RC identifiers. There are 54 new records, 22 top-level exported prompts, and 10 new finite probes—not 54 distinct inventions, 22 independent corroborations, or 10 compiler tests.

Final probe-source SHA-256: `31b58dda38dc2dbc486516483cc8632860f737206dc8babf1582d623bfaa8160`. Final result SHA-256: `675d7218b2ec072b75b8327a5de0a12e92572b8bb216af47a324f6b1f914dda9`. The two retained final run receipts are byte-identical. `VALIDATION.json` records completed documentary checks; `MANIFEST.json` binds archive components. `verify_package.py` repeats the structural and preservation checks without rerunning the mathematical probes.


The archive contains the exact three new input Markdown files, cumulative ledger, standalone increment, machine-readable records, checked source/turn locators, overlap diagnostic, script and two final result receipts. It contains no reconstructed “original” Rust files and no newly asserted Canvas postimages. Source locators identify physical Markdown lines and UTF-8 byte spans, avoiding the need to claim original code line numbers from flattened pastes.

The checker verifies record continuity, related-ID existence, input hashes and byte anchors, prior-body preservation, embedded probe source/results and archive member hashes. These mechanical checks do not establish every proposed theorem, code correctness, source chronology or governing adoption. The specific proofs and finite results have the scopes described above.

**Next integration:** add this exact recovery increment to the existing private recovery inputs. Let Codex map the positive capabilities and discriminators to current coverage after its ongoing writing task, without replacing governing target bytes, broadening finite-model selection, or turning every research opportunity into a current blocker. The first large application remains an independently selected research programme, not the definition of whether the compiler works.


---

# 48. Scope, lineage and the result of the second pass

## 48.1 The main result

The useful recovery is not a universal algebraic optimizer whose named invariants solve every problem. It is a set of **constructible mathematical interfaces**: exact branches with reconstructible witnesses, linear or polynomial certificates, useful abstract compatibility states, observation-relative representations, and finite experimentally evaluated controller programs.

Several original ideas become stronger when their claims become more specific. A minimax barrier on a declared move graph is more actionable than a vague “tropical hole.” A syzygy can generate alternative valid proof certificates rather than merely metaphorically resemble a conflict. An actual lattice-valued sheaf can be a better mathematical fit for discrete information than pretending every representation is a vector space. A datatype description can generate a lawful map operation instead of either assuming functoriality from its name or requiring the programmer to prove every familiar structural law manually.

This increment therefore takes two positive routes. Where the original label names the wrong theory, it substitutes an appropriate construction. Where the advanced theory is genuinely applicable, it retains that theory in a precisely delimited mathematical task. Neither route validates the original unsupported claim.

## 48.2 What “Regina was already reviewed” means in this predecessor

Draft 7's preserved §24 still lists the earlier **Regina.pdf, 32 pages**, as queued rather than mined. Related subjects were already examined in Rosalind, Bertram, Reginald, Jenkins, GB and subsequent sources; those judgments are explicitly cross-linked here. No claim is made that nobody reviewed Regina elsewhere.

The three Markdown conversations supplied now are the exact subjects of this pass. Their titles or persona names do not prove equivalence to the queued PDF. This increment neither substitutes the new Markdown for that PDF nor claims a fresh byte comparison with it. The old queue entry remains historical; the following registry records the newly examined subjects.

## 48.3 Source keys and reading coverage

| Key | Exact conversation | Raw lines | Turns | Role in this pass |
|---|---|---:|---:|---|
| RA | `Regina Assesses Loom's Foundational Architecture.md` | 762 | 10 | Algebra/topology proposals, clean-room correction, causal attribution, generation, hardware and translator ideas |
| RG | `Regina.md` | 708 | 10 | Categorical compiler migration, values/closures, sharing, persistent data, syntax and later corrective audit |
| R2 | `Regina2.md` | 493 | 7 | Large forwarded architecture corpus, sheaf/attention/controller work, meta-programmer and later recovery advice |

All 27 outer turns were indexed. The substantive replies, owner corrections and the progression of proposals were read across all three conversations. Long forwarded specification/code concatenations were surveyed and relevant passages inspected for the mechanisms below; they were **not audited line-by-line as compilable source**, and their full bibliography was not independently verified. The supplied files remain available in `sources/` in the review bundle. `metadata/source_registry.json` binds exact hashes, lengths and turn ranges; `metadata/new_records.json` is the structured record index.

Some raw prompts are tens or hundreds of thousands of characters on one line. A locator such as “R2 T4, ATTENTION_AS_ENDOFUNCTOR” therefore deliberately includes the outer turn and embedded heading, not just a nominal line number. Turn-index files give the raw start/end lines. This avoids pretending the unfolded reading view was the original source.

Three lineage details affect evidence strength. RA T7 follows an Auto-Pivot report but repeats the preceding FFI/bootstrap advice; that reply does not independently assess the reported Auto-Pivot code. R2 T2/T3 contain substantially repeated strategic responses over different forwarded material. R2 T6 has an empty substantive response; T7 repeats its prompt and supplies the recovery reply. Nested signatures such as “Bertram” or “Jenkins” remain quoted origins, not verified authorship or owner acts.

## 48.4 Reading map

For the most substantial positive reconstructions, start with **RC-409, RC-413–RC-420, RC-429–RC-430 and RC-438**, then §50. For the second-pass corrections to later overcorrections, read **RC-438, RC-444 and RC-445**. For practical compiler-facing recovery, read RC-436–RC-449, without treating these historical sources as newer authority than the current compiler contracts.

The record dispositions reuse the existing ledger vocabulary. `REJECT-AS-AUTHORITY` rejects a claimed permission or theorem; it does not prohibit researching a corrected restricted construction. The more compact records below carry their next discriminator inline rather than adding another review-gate schema.

# 49. Recovery records and prior-record amendments

The four reading groups below are navigational, not new capability gates. Records406–423 reconstruct algebraic/structural mechanisms; 424–435 develop research control and acquisition; 436–449 address compiler semantics and representations; 450–454 retain additional realization and interface opportunities.

### RC-406 — Reassess a mechanism separately from the vocabulary used to sell it

**Source:** RA T1–T10; RG T1, T5–T10; R2 T1–T7.  
**Earlier overlap / amendment:** RC-186, RC-191, RC-272, RC-339, RC-402.  
**Disposition:** RECOVER-PRINCIPLE.

**Historical account.** The conversations repeatedly move from a valid analogy to a universal claim, and later corrections sometimes discard too much. RG T10 goes from rejecting unsupported completion claims to saying untracked historical tests did not exist; it also replaces an unfounded categorical defense of parsing with an unnecessary proof obligation on parsing.

**Reconstruction.** Record three separate dispositions: literal historical claim; intended capability; proposed construction. A false claim can remain rejected while a narrower construction becomes a high-value candidate. A proposal can also be useful without the original advanced mathematical label.

**Discriminator.** Require a positive example of the repaired mechanism and a nearby counterexample to the original inference. Preserve old records rather than rewriting the earlier reviewer into agreement. Repeated forwards, role-play approvals and stale replies are lineage evidence, not independent confirmations. This increment follows that rule for the items below.

### RC-407 — Use a fixed-instance information order for partial decisions, not a universal state lattice

**Source:** RA T1 §3.1–3.2, T2 §3; R2 T4 forwarded switching plans.  
**Earlier overlap / amendment:** RC-173, RC-227, RC-244, RC-248.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** `Selected | Unselected | Removed` is called a lattice although joining an inclusion with an exclusion can conflict, and the proposed empty state loses the instance's ground set.

**Reconstruction.** For a fixed edge universe, a coordinate may hold no decision, include, exclude, or explicit contradiction. Information joins union the signed facts; a consistent-only API instead has a partial join. Keep reason/evidence provenance separate from the bit of information. Branch assumptions and proved exclusions are different reasons for an identical current prohibition.

A move graph, feasible-family complex, execution trace and graph of candidate strategies are different objects. Their vertices, transitions and costs cannot be exchanged just because all can be serialized as graphs.

**Discriminator.** Join opposite decisions and reject/represent contradiction; combine equal decisions with different support without losing either support. The finite control checks lattice laws on the explicit four-element coordinate, not on every solver state.

### RC-408 — Recover the Stanley–Reisner bridge as an exact no-good representation

**Source:** RA T1 forwarded Phase32 §3; RA T2 §4; RA T5 algebraic layer.  
**Earlier overlap / amendment:** RC-004, RC-012, RC-059, RC-164, RC-323, RC-324.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.

**Historical account.** Forbidden edge sets become square-free monomials, after which the text assumes decomposition or search becomes easy.

**Reconstruction.** Let F be a specified finite family of complete solutions, and let Δ be their downward closure on an exact decision universe. Minimal nonfaces are a no-good antichain; their monomials define IΔ. A known subset of sound no-goods defines an outer approximation of Δ, not an exact oracle for extendibility. On sparse TSP graphs, degree and short-cycle checks alone need not characterize completion.

The useful capability is compact storage, implication/subsumption queries, conditional restriction and enumeration against this representation. It can support search without proving any topological tractability theorem. Acquiring every minimal nonface may itself be the hard problem.

**Discriminator.** Separate known no-goods from complete no-goods; retain a locally valid partial path in a sparse graph with no Hamiltonian completion. Compare a small antichain implementation against explicit feasible-family enumeration before selecting ZDDs. [RG-EXT-01]

### RC-409 — Deletion and link give an exact weighted branch recurrence

**Source:** RA T1 incremental Cohen–Macaulay discussion; T2 Alexander-duality suggestion.  
**Earlier overlap / amendment:** RC-160, RC-161, RC-165, RC-244, RC-360.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-EXPERIMENT.

**Historical account.** Inclusion is identified with a link and exclusion with deletion, but the benefit is overstated as free inheritance of solving ability.

**Reconstruction.** For a finite simplicial complex and vertex v, faces not using v form deletion, while faces using v correspond bijectively to the link after removing v. Preserve degree and weight:
`PΔ(z,w) = Pdel(v)(z,w) + z w_v Plink(v)(z,w)`.
The notation abbreviates a face-generating expression; counting, cost minimization and witness reconstruction require the selected coefficient algebra and degree filter. For the downclosure of n-edge tours, degree n selects complete tours; smaller faces are not solutions.

This recovers a concrete recursive algorithm, with exact complementary coverage. The useful design object is the reusable branch decomposition and its witness map, not a Boolean “safe to decompose.” See §50.1.

**Discriminator.** The new K4 control checks all six branch choices, all degrees 0–4 and weighted result multiplicities against direct enumeration. No compressed representation or polynomial-time claim follows.

### RC-410 — Keep Cohen–Macaulay and shelling evidence for the properties they actually establish

**Source:** RA T1 Phase32 §4 and Jenkins shelling/link rulings; T2 Sprint3.  
**Earlier overlap / amendment:** RC-177, RC-323, RC-335.  
**Disposition:** RECOVER-HYPOTHESIS; REJECT-AS-AUTHORITY.

**Historical account.** CM implies safe divide-and-conquer; arbitrary greedy vertex deletion certifies shellability; a bounded failure becomes NonCM.

**Reconstruction.** Retain genuine structural-class recognition as a mathematical-library task. State the coefficient field, finite complex presentation, purity convention and exact certificate. In a pure vertex-decomposition scheme, recursively checking deletion/link is not enough: the dimension and shedding conditions must also hold. A supplied valid recursive certificate can be more useful than searching blindly for one.

Reisner's criterion and inheritance by links are real tools for the associated homology questions. They do not certify arbitrary solution assembly, low running time, or deletion inheritance. Failure to find a certificate within budget remains unknown.

**Discriminator.** Have the checker reject a missing shedding condition and retain separate `refuted`, `not established` and `certificate checked` outcomes. Applying a certified class to optimization requires a separate theorem about that precise algorithm and objective. [RG-EXT-01]

### RC-411 — Use explicit deletion/link/dual identities instead of automatic branch-status inheritance

**Source:** RA T1 incremental CM; T2 §4C Alexander duality.  
**Earlier overlap / amendment:** RC-247, RC-255, RC-261, RC-343.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.

**Historical account.** Alexander duality is proposed as a shortcut that supplies deletion status from information about inclusion, eliminating half the rechecks.

**Reconstruction.** On fixed finite V, define the combinatorial dual Δ* = {S⊆V : V\S∉Δ}. After making the ground-set change explicit, `(del_v Δ)* = link_v(Δ*)` and `(link_v Δ)* = del_v(Δ*)`. These identities exchange particular representations; they do not identify the homology of deletion with the already computed homology of the original link.

A retained dual representation can therefore make a later query cheap, but only when its acquisition, omitted vertices and required invariant are accounted for. A known obstruction with explicit supporting faces can make a branch change trigger a focused recheck.

**Discriminator.** Compare the identities by face enumeration, including boundary cases with no vertices; do not reuse an invariant merely because the new representation is named “dual.” The identities are derived from set complementation, not a new theorem claimed for Loom.

### RC-412 — Correct the Hochster shift and use multigrading as a query selector

**Source:** RA T1 Phase32 §3.2 and Appendix A.  
**Earlier overlap / amendment:** RC-164, RC-323, RC-324.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-INTERFACE.

**Historical account.** The quotient-ring formula is written with `|σ|−i−2`, which confuses the quotient and ideal indexing conventions.

**Reconstruction.** For S/IΔ, the square-free multigraded formula is
`β_{i,σ}(S/IΔ) = dim_k H~_{|σ|−i−1}(Δ|σ;k)`.
For the ideal IΔ itself the corresponding shift differs. The important recovery is that a requested multidegree can target an induced subcomplex rather than demand every Betti number of every restriction. Enumerating all restrictions may still be exponential.

**Discriminator.** Two isolated vertices give S/(xy), with one first syzygy in degree xy. Here `|σ|=2, i=1` selects reduced H0 of dimension one, not H−1. The new reference control checks this smallest indexing distinction. It is not a full Betti-number implementation. [RG-EXT-01, Theorem 3.1]

### RC-413 — Retain a real Koszul fast path for a certified algebraic fragment

**Source:** RA T1 Phase32 §5; T2 §4.3.  
**Earlier overlap / amendment:** RC-012, RC-059, RC-164, RC-259, RC-323, RC-335.  
**Disposition:** RECOVER-HYPOTHESIS; REJECT-AS-AUTHORITY.

**Historical account.** TSP is treated as quadratic/Koszul and its cohomology as becoming linear-time by dualization.

**Reconstruction.** A useful restricted target is a standard graded algebra with a checked quadratic Gröbner presentation, including square-free quadratic monomial ideals from flag complexes. Here Koszul structure is earned from the selected algebra, not inferred from “pairwise” terminology. Ask for a specified Tor/Ext component or resolution up to a fixed degree, and compare the specialized method with a direct algebraic reference.

“Linear resolution” describes grading, not linear running time or bounded output size. TSP degree-three no-goods and longer forbidden cycles do not belong to the quadratic fragment by name. The homology of a particular module is not automatically the optimization landscape's homology.

**Discriminator.** Accept the chosen certified quadratic presentation; reject an unsupported cubic relation from that fast path. Keep the latter problem available to another method. This salvages an algebraic computational library, not a universal TSP transformation. [RG-EXT-02]

### RC-414 — Algebraic Morse reduction is a concrete replacement for generic “Morse navigation”

**Source:** RA T1 Phase31 §4.1 and Phase32 fast-cohomology goals; R2 T2/T3.  
**Earlier overlap / amendment:** RC-012, RC-059, RC-259, RC-323, RC-324.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.

**Historical account.** Any decreasing consistency score is called a discrete Morse function; the corresponding local minimum is called a critical cell.

**Reconstruction.** Keep ordinary score-guided search under its ordinary name. Separately, a finite based chain complex can admit an acyclic algebraic Morse matching with invertible matched boundary coefficients. It produces a smaller chain model and explicit homotopy-equivalence data. That is a genuine way to accelerate a selected homology computation while retaining cycle translation.

A consumer may check chain maps i,p,h with `p i=id` and `id−i p=d h+h d` under a fixed sign convention. Persistence additionally requires compatible filtrations; arbitrary cancellation is not persistence-preserving.

**Discriminator.** The included interval contraction checks the maps on actual chain coordinates. A wrong boundary sign is rejected. Homology preservation alone still says nothing about tour costs, program effects or minimax barriers. [RG-EXT-03]

### RC-415 — Connect conflicts to polynomial certificates without identifying syzygies with refutations

**Source:** RA T1 response §§1,2 and forwarded polynomial-calculus plan; T2 §8.  
**Earlier overlap / amendment:** RC-002, RC-004, RC-248, RC-335.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** CDCL is said to be free-resolution computation, and Hilbert's syzygy theorem is taken to bound the amount of learning needed to solve an instance.

**Reconstruction.** For fixed polynomials f_i over an exact field, a syzygy satisfies `Σ a_i f_i=0`; a refutation certificate satisfies `Σ b_i f_i=1`. Boolean encodings also need their Boolean equations and exact connection to the original constraints. Those equations make candidate algebraic certificates directly checkable by polynomial arithmetic. Actual conflict learning still needs justified reason clauses and branch guards, not just a graph dominator.

Syzygies can avoid redundant reductions and relate proof representations. Resolution length, number of monomials and discovery cost remain separate. Hilbert's bound concerns projective dimension over a polynomial ring, not a polynomial bound on all proof sizes.

**Discriminator.** The new reference rejects the zero identity as an UNSAT certificate and accepts a valid identity equal to one. [RG-EXT-04]

### RC-416 — Search an affine space of certificates to reduce checking or storage cost

**Source:** RA T1 Homological Lisp/syzygy proposals; RA T4 credit and structural hypotheses.  
**Earlier overlap / amendment:** RC-170, RC-259, RC-335, RC-387; extension of RC-415.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.

**Reconstruction beyond the literal source.** Once b0 is a certificate for `Σ b_i f_i=1`, all other coefficient certificates are exactly `b0+Syz(f)`. This recovers a much stronger role for syzygies than a loose conflict metaphor: propose another coefficient representation, check the same identity, and rank its degree, term count, sharing and checking cost.

The affine-coset relationship is established algebraic-proof machinery, not a newly claimed Loom theorem. Its use as a budgeted certificate-simplification service is the proposed application. The best representation need not be the shortest polynomial list if shared arithmetic circuits make checking cheaper.

**Discriminator.** For f=(x,1−x), b0=(1,1), the vector (1−x,−x) is a syzygy. The reference checks 49 bounded polynomial perturbations and a malformed candidate. No experiment here finds globally minimal certificates or implements Gröbner learning. See §50.3. [RG-EXT-04, §1.6]

### RC-417 — Make kernel and cokernel useful through affine compatibility queries

**Source:** RA T1 response Homological Lisp; T2 spectral/gluing proposals.  
**Earlier overlap / amendment:** RC-165, RC-261, RC-320, RC-321.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** `kernel` is described as the set of all satisfied constraints and `cokernel` as the remaining obstruction after any repair.

**Reconstruction.** For an actual linear map A, ker A solves the homogeneous question. The affine problem Ax=b is solvable exactly when b lies in im A; its obstruction is the class of b in coker A. If x0 exists, every solution is x0+ker A. These three outputs can answer different planning questions: feasibility, repair freedom and reusable parametrization.

A nonzero cokernel is not a verdict that every b is impossible. Over integers, integrality/divisibility require a corresponding exact module algorithm; rational solvability is only a relaxation.

**Discriminator.** A column A=(1,1) has one-dimensional rational cokernel: b=(2,2) is soluble and b=(2,3) is not. This gives the “obstruction” idea a precise, low-cost initial library use without pretending every nonlinear constraint has such a linear model.

### RC-418 — Reconstruct solution gluing as a boundary relation and weighted join

**Source:** RA T1/T2 Mayer–Vietoris scheduler and runtime gluing; R2 T2/T3 blackboard.  
**Earlier overlap / amendment:** RC-161, RC-165, RC-224, RC-228, RC-269, RC-360.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** Vanishing overlap homology is taken to prove compatibility and zero-synchronization parallel execution.

**Reconstruction.** Local solutions with shared interface B compose by a fiber product: `(a,b)` is allowed only when their boundary projections agree. Exact reconstruction additionally covers every omitted global constraint. A separator dynamic program can store, for each boundary state, a best cost and reconstructible witness; cost accounting must not duplicate shared terms.

This is a positive replacement for generic topological gluing. Actual Mayer–Vietoris remains valuable when the task is computing homology from a valid cover, including overlap maps and gluing data—not when the task is scheduling arbitrary effectful computations.

**Discriminator.** Even an overlap represented by a single contractible point can carry incompatible assignments 0 and 1. The reference checks compatible and incompatible joins. Empty/fixed boundary data can sometimes remove mathematical communication, but machine synchronization and ownership require their own contracts.

### RC-419 — Use set-valued compatibility or lattice-valued sheaves where numeric diffusion was misapplied

**Source:** RA T1 cohomology/consistency proposals; R2 T2/T3 blackboard; T4 component switching.  
**Earlier overlap / amendment:** RC-093, RC-165, RC-220, RC-320, RC-323.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.

**Historical account.** Arbitrary representations, including an MST computation, are put into a vector-space sheaf and treated as linear restriction maps whose energy detects complete feasibility.

**Reconstruction.** There are at least three legitimate alternatives: exact sets of locally compatible assignments; finite lattice abstractions with explicit adjoint restriction/propagation maps; and genuinely linear cellular sheaves. They serve different consumers. Ghrist–Riess's Tarski Laplacian supplies a real lattice-valued framework, with fixed-point/global-section statements under its actual definitions and finite-convergence hypotheses. This is not merely replacing the word “sheaf” with “graph.” [RG-EXT-05; RG-EXT-06]

For an initial solver experiment, ordinary sound finite-domain propagation can be enough. A stable collection of nonempty domains is not automatically a global assignment. A global section of an abstract-domain sheaf is an abstract compatibility object; concretization must be established separately.

**Discriminator.** Three Boolean disequalities around an odd cycle are locally arc-consistent and globally unsatisfiable. The new control preserves that distinction. See §50.4.

### RC-420 — Recover landscape barriers through minimax paths and zero-dimensional persistence

**Source:** RA T1 tropical-homology refinement; T2 Tropical Engine; R2 T2/T3 harmonic controller.  
**Earlier overlap / amendment:** RC-036, RC-038, RC-153, RC-318, RC-323, RC-325.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.

**Historical account.** A nonzero “tropical Betti-1” is treated as a universal local-search barrier and as a prescription to raise temperature.

**Reconstruction.** On a declared finite move graph with state cost C, define `H(u,v)=min_paths max_{x on path} C(x)`. The first threshold at which u and v join in the sublevel graph equals H. A merge tree/zero-dimensional persistence therefore measures a precise barrier question. The selected neighborhood is part of the subject. A different move operator can lower the barrier without changing feasible solutions.

Min-plus computes additive path costs; min-max computes bottlenecks. The distinction matters more than the label “tropical.” A sampled subgraph can supply a witnessed upper bound on the full graph's barrier; its disconnection does not prove global separation.

**Discriminator.** The new 1,024 weighted-graph controls compare minimax closure with threshold connectivity. Two differently weighted path graphs both have H1=0 yet barriers 5 and 100. [RG-EXT-07; §50.2]

### RC-421 — Retain spectral fingerprints as retrieval features, not destructive equivalence classes

**Source:** RA T1 response equivalence threshold; T2 strategy hashing; R2 T2 harmonic bias.  
**Earlier overlap / amendment:** RC-009, RC-010, RC-171, RC-245, RC-325, RC-334.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.

**Historical account.** Similar spectra, Betti sequences or persistence diagrams imply that strategies get stuck in the same minima and may replace one another.

**Reconstruction.** Use such features to retrieve candidates, diversify a portfolio or propose a comparison. Bind the graph construction, field, weighting, filtration, normalization and relabeling convention. Keep the exact program/instance identity and a route to recover every candidate discarded only for scheduling economy.

Matching a deliberately lossy invariant is not behavioral equality. A metamorphic transport under an explicitly known isomorphism is stronger: it includes a map of inputs, states, costs and results. Consumer-relative equivalence can then be established for that transformation rather than guessed from feature distance.

**Discriminator.** Hold graph topology fixed and change the cost labels, or preserve an invariant while changing a source effect. Require retrieval to remain permitted but semantic replacement to remain unestablished. No particular epsilon is an equality threshold for compiler use.

### RC-422 — Recover structured mutation through typed construction and checked rewrites

**Source:** RA T1/T2 Cluster Engine; RA T5 Void layer; R2 T5 templates.  
**Earlier overlap / amendment:** RC-166, RC-170, RC-180, RC-182, RC-256, RC-330, RC-344.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.

**Historical account.** Any program graph can become a cluster seed, and cluster mutation then produces valid, equivalent or useful programs.

**Reconstruction.** Separate formation-preserving edits, meaning-preserving rewrites and heuristic changes of strategy. Typed grammars, term substitution with checked boundaries, tree rotations with explicit interpretation and proof-producing rewrites give concrete mutation families. None requires inventing an exchange matrix for arbitrary code.

Do not discard genuine cluster algebra. A restricted synthesizer operating on actual cluster seeds can expose legal seed mutation and symbolic exchange relations, then use an explicitly defined interpretation for its application. It must account for denominators and the fact that changing a presentation is not automatically preserving a requested numerical output.

**Discriminator.** A well-formed candidate with changed output passes formation but fails equivalence. A lawful rewrite passes the selected observation check. Maintain exploratory candidates even when they cannot enter an equivalence e-class.

### RC-423 — Keep actual module equivalence as a specialized representation transport

**Source:** RA T1 Phase32 derived-Morita/strategy-hashing proposals.  
**Earlier overlap / amendment:** RC-112, RC-164, RC-171, RC-214, RC-334.  
**Disposition:** RECOVER-HYPOTHESIS; REJECT-AS-AUTHORITY.

**Historical account.** Derived-category invariants are used as an exact hash for arbitrary algorithms.

**Reconstruction.** Morita-style equivalence has a legitimate application when the consumer really works with modules and named algebraic constructions. The elementary matrix-ring example R=M_n(k) with corner idempotent e=E11 transports an R-module through eM, with explicit inverse construction Re⊗_k−. Matrix units supply reconstruction maps. This is a concrete reason a representation change can simplify module computations without making every program interchangeable.

A derived equivalence requires still more specified data and does not follow from matching a finite invariant list. Preserve algebraic observation transport, not arbitrary code equivalence or the historical 10–100x compression prediction.

**Discriminator.** The included n=2 coordinate model checks the matrix-unit reconstruction on 49 vectors. It illustrates one construction; it is not a proof of the full equivalence theorem, a derived-category engine or a performance measurement.

### RC-424 — Preserve the clean-room experimental goal without making trace imitation necessary

**Source:** RA T3 TraceCache proposal; T4 owner correction; T5 clean-room synthesis.  
**Earlier overlap / amendment:** RC-076, RC-163, RC-329, RC-354, RC-361.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.

**Historical account.** RA T3 says optimal solutions are insufficient without solver decisions; T4 explicitly rejects using those external traces to constrain discovery.

**Reconstruction.** Preserve the owner's selected experimental restriction: external instances and validated final reference results can evaluate Loom's own search without teaching an external solver's action sequence. Own traces can drive introspection and interventions. An external optimal witness, an optimal cost and an action policy are different information products; expose only the product selected for the experiment.

Keep reference results behind an evaluation boundary when they would leak into action features. Tiny exhaustive instances can provide exact reference answers without Concorde integration. The grammar, generators and handcrafted components remain inductive biases; absence of imitation is not absence of bias.

**Discriminator.** A candidate runner must not read hidden optimum/trace data through its feature interface. Compare held-out structural families, not just fresh random seeds from the training generator. This records the source's preference, not a new universal ban on every future learning method.

### RC-425 — Use execution provenance to select causal questions, not to answer them by centrality

**Source:** RA T4 causal ledger; T5 PCG-as-causality and graph-credit proposal.  
**Earlier overlap / amendment:** RC-020–RC-028, RC-239, RC-328, RC-341.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.

**Historical account.** Because a computation has dependency edges, causality and Shapley credit are said to be directly readable from the graph.

**Reconstruction.** Trace edges identify which observations and computations could influence an action. They can prune irrelevant interventions, locate reusable checkpoints and preserve temporal ordering. They do not determine the counterfactual outcome had a signal, policy or intermediate action differed.

Distinguish producer effort, a receiver's actual use, and downstream benefit. A detector can reveal structure created by another strategy; neither should automatically receive all credit. A failed branch may have produced a useful proof or exclusion rather than mere negative reward.

**Discriminator.** Compare a recorded but ignored metric with an action-changing metric; compare two alternative actions while holding the pre-action state fixed. Centrality can prioritize investigation but remains a heuristic. Preserve structural occurrence IDs so shared code is not mistaken for one execution event.

### RC-426 — Turn counterfactual forks into precondition-sensitive intervention experiments

**Source:** RA T4 §§2B–3; T5 interventional/PCG proposals; T7 Auto-Pivot report.  
**Earlier overlap / amendment:** RC-049, RC-152, RC-163, RC-229, RC-239, RC-328.  
**Disposition:** RECOVER-EXPERIMENT; RECOVER-INTERFACE.

**Historical account.** Disagreeing engines fork for k steps and the engine whose favored metric improves receives causal credit.

**Reconstruction.** Compare interventions from one identified checkpoint, with a declared resource horizon, randomization policy and common task outcome. Include acquisition, conversion and checking cost. A metric should not certify its own usefulness merely by improving itself. Preserve conditioning variables and evaluate whether a policy trained in that context generalizes.

When two signals are complementary, individual ablation scores can miss their joint value. Shapley allocation is meaningful only after defining the coalition outcome function and intervention semantics; it is not a graph-walk formula for objective causal truth.

**Discriminator.** The small cooperative game gives both signals zero standalone value and joint value one, assigning half to each under the chosen Shapley game. Follow-up solver experiments should compare whole-run outcomes and retain noncompletion, not just select successful forks.

### RC-427 — Use formal concept analysis to propose contextual rules, not prove universal reliability

**Source:** RA T4 Policy Lattice; T5 contextual rule mining.  
**Earlier overlap / amendment:** RC-015, RC-017, RC-170, RC-257, RC-327, RC-330.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.

**Historical account.** A finite context table is expected to discover statements such as an invariant being reliable if and only if a CM test passed.

**Reconstruction.** The object/attribute Galois connection can derive exact implications of the observed table and organize reusable conjunctions. Those implications are candidates for a context-sensitive policy. Their statistical reliability, causal role and semantic validity are different questions. Missing measurements must not silently become false attributes.

Store the feature schema, discretization, measured population and support of a rule. Bounded exploration of selected closures can be useful without constructing the entire concept lattice. Changed instrumentation can invalidate a comparison even if the printed rule text is unchanged.

**Discriminator.** The reference table entails a→b, while a held-out object with a and not b refutes universality. An empty antecedent support must not be sold as strong empirical confirmation. The reconstructed service proposes policies; it does not certify mathematical laws.

### RC-428 — Recover coalgebraic generation and fusion with explicit validity and progress obligations

**Source:** RA T5 hylomorphic evolution; T6/T7 valid-state generator; R2 T5 grammar.  
**Earlier overlap / amendment:** RC-127, RC-158, RC-244, RC-256, RC-373, RC-394.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** Mutation is called ana, evaluation cata, and their composition is said to remove all intermediate allocations. Random locally valid partial tours are treated as sufficient adversarial inputs.

**Reconstruction.** For a finite selected datatype, an unfold can generate candidates from a seed, and a fold can consume them. Prove the generator preserves its declared invariant and has a decreasing rank or productive observation contract. Prove the fold/unfold fusion equation for the chosen algebra before making a separate process/space claim.

Valid-by-construction generation should be paired with targeted invalid-input tests. Local degree/cycle validity and extendibility are different preconditions on sparse TSP states. A shrinker must preserve the exact failing relation, not merely vertex count.

**Discriminator.** The reference has a locally valid sparse partial path with no complete tour; it also checks the finite undecided-edge rank. Backtracking and arbitrary recursion are not covered by that rank. Streaming, effects and cleanup remain additional realization obligations.

### RC-429 — Construct a finite prior-preserving diffusion instead of claiming a Solomonoff ground state

**Source:** R2 T2/T3 Harmonic Controller; T3 thermodynamic synthesis; T4/T5 bias engine.  
**Earlier overlap / amendment:** RC-017, RC-153, RC-318, RC-319, RC-330.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-EXPERIMENT.

**Historical account.** The ground state of an ordinary graph Laplacian is identified with a universal code-length prior, and heat diffusion is treated as its automatic realization.

**Reconstruction.** On a finite candidate graph, choose an explicit positive computable prior π and a stochastic kernel or continuous-time generator with π stationary. Detailed balance is a sufficient construction rule. A code-length prior over a bounded grammar is not the uncomputable universal Solomonoff distribution. Graph connectivity and actual mixing determine whether diffusion usefully explores the space.

The proposal can retain local similarity propagation while making the intended long-run distribution exact. A changing candidate set, evidence likelihood or code vocabulary changes the subject and needs a corresponding update.

**Discriminator.** The rational three-state control realizes π=(1/2,1/3,1/6) exactly and contrasts it with the ordinary walk's degree-biased stationary law. No solver advantage or mixing-time theorem is asserted. See §50.5. [RG-EXT-08]

### RC-430 — Recover attention as a specified entropy-regularized selection operator

**Source:** R2 T4 ATTENTION_AS_ENDOFUNCTOR and thermodynamic optimizer; T3 controller synthesis.  
**Earlier overlap / amendment:** RC-017, RC-019, RC-229, RC-318, RC-319.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.

**Historical account.** Attention is presented as a canonical endofunctor/monad or thermodynamic consequence, sometimes implying no learned choices are needed.

**Reconstruction.** Given fixed scores, a positive prior and temperature, entropy-regularized selection has an exact Gibbs solution. The score construction remains a design or learning choice. Row-wise attention and balanced optimal transport solve different constraint problems; Sinkhorn's column-marginal constraints must not be silently attributed to every softmax row.

Stochastic kernels have genuine compositional semantics. Conditioning, truncation or per-stage renormalization changes that semantics unless the removed probability mass is retained and accounted for. This supplies a precise replacement for the unsupported categorical label without discarding useful attention-like computation.

**Discriminator.** Exact kernel multiplication is associative; independently renormalizing branches with survival probabilities 1 and 1/10 produces different weights from global conditioning. The reference checks both. Realizing numeric exponentials remains separate from Loom's selected exact/continued-fraction numeric contracts. See §50.5.

### RC-431 — Make switching sensitive to information acquisition, state support and metric units

**Source:** RA T4/T7 credit and Auto-Pivot; R2 T4 Phase24 conversation; T5 Delta operator.  
**Earlier overlap / amendment:** RC-029–RC-039, RC-149, RC-156, RC-230, RC-249, RC-331.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.

**Historical account.** Entropy thresholds and near-zero metric derivatives trigger a representation switch; a successful trigger is sometimes confused with successful information transfer.

**Reconstruction.** A switch is a state transition with prerequisites, acquisition cost, conversion and an actual receiver. It can reuse an established original-subject consequence while refreshing state-relative indexes. A metric delta names its unit, observation window, clock, context and missing-data behavior. Flat values are not proof of convergence or local optimality.

An acquisition plan may buy a relation among uncertain values rather than the values themselves, or a bundle sharing preparation. Protect the baseline's progress and memory when exploration is optional. Sequential execution is a useful selected operating model, not a theorem that every mathematical component must be serial.

**Discriminator.** Keep an unchanged theorem across producer-state changes but reject mixing its old state-specific sensitivity with a new potential vector. Require the algorithm to consume a transferred object, not merely the controller to log it.

### RC-432 — Keep the component catalog and meta-programmer distinct but mutually informative

**Source:** R2 T4 Phase24 owner clarification; T5 MetaProgrammer; RA T5 Void elevation.  
**Earlier overlap / amendment:** RC-166, RC-185, RC-211, RC-234, RC-330, RC-344.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.

**Historical account.** A discovery stage produces components and a second stage composes them; three templates are proposed for switching, stagnation and refinement.

**Reconstruction.** Catalog entries state input/output roles, applicability, effects, evidence and cost observations. Plan construction chooses compatible realizations rather than treating every named object as a functor. The three templates are useful seeds, not a permanent ceiling on the hypothesis language. Add recursive compositional syntax or new learned abstractions under a bounded well-formedness checker when the experiment requires it.

Usage data can suggest missing components or better abstractions, but an unused valid component is not mathematically refuted. A rarely useful method may become valuable under a later context. Preserve opportunities for exploration rather than permanently deleting a method on one failed curriculum.

**Discriminator.** Separate formation failure, unmet applicability, valid-but-unhelpful plans and useful transfer. The outer R2 reply initially calls the DSL missing; the next user supplies its existing path. Recover integration needs rather than rebuilding the named grammar by default.

### RC-433 — Use explicit description languages and finite search budgets rather than exact Kolmogorov promises

**Source:** R2 T3 thermodynamic synthesis; T4 MDL/Levin/SRE docs; T5 complexity filter.  
**Earlier overlap / amendment:** RC-017, RC-032, RC-170, RC-228, RC-330, RC-391.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-HYPOTHESIS.

**Historical account.** Compression length, MDL and universal induction are interchanged; short descriptions are associated with low structural complexity or automatically optimal exploration.

**Reconstruction.** A fixed executable decoder and a lossless code give a concrete description length. State whether the instance, learned dictionary, model and residual are encoded or supplied as conditions. Comparing scores under different learned vocabularies needs an explicit accounting convention. A finite grammar prior and budgeted enumeration are usable approximations, not computed Kolmogorov complexity.

Compact description is not low treewidth: the complete graph has a short generator and treewidth n−1. Measure the structural property the consumer needs or check a witness, such as an actual tree decomposition. A no-fill min-degree heuristic must not be misreported as an elimination-width bound.

**Discriminator.** Retain data-processing losses or exact residuals when changing representation. Test held-out utility and total search cost. DreamCoder is a relevant precedent for library growth, not evidence that this particular symbolic-only controller already works. [RG-EXT-09]

### RC-434 — Recover self-improvement through a stable evaluator and versioned replacement

**Source:** RA T5 bootstrap/Void; T6/T7 interpreted bootstrap; R2 T1 self-hosting.  
**Earlier overlap / amendment:** RC-048, RC-079, RC-187, RC-188, RC-267, RC-404.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.

**Historical account.** An interpreted SRE recognizes itself as a matroid, optimizes itself and installs a JIT function pointer; the implementation language is treated as the source of correctness.

**Reconstruction.** Keep a known executable baseline and immutable candidate. A selected checker or trusted reasoning boundary evaluates the required semantic correspondence independently of the candidate's own claims. Publish a replacement only with a compatible runtime interface, applicable evidence and lifetime/progress policy. The old executable remains available under the selected rollback contract.

The baseline may be interpreted or compiled; neither mode by itself establishes correctness. Compiler self-hosting, optimizer self-application and replacement of a live long-running process are three separate tasks.

**Discriminator.** A candidate that predicts its own correctness but fails external correspondence cannot install. A changed hypothesis grammar must not silently reinterpret the running controller's persisted plans. No new bootstrap implementation or live patching service is authorized by this recovery.

### RC-435 — Choose software boundaries by semantic visibility and granularity, not “mind versus physics”

**Source:** RA T1 Loom/Rust boundary; T5 conversion cascade; T6/T7 Fat State; RG T4 FFI.  
**Earlier overlap / amendment:** RC-050, RC-131, RC-132, RC-135, RC-137, RC-188, RC-342.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** All decisions must be Loom, all computations Rust; per-edge FFI is predicted to be 100x slower, while copying state is treated as the unique fix.

**Reconstruction.** Choose the smallest operational boundary that preserves the useful semantic structure and avoids unjustified per-element overhead. Alternatives include a borrowed immutable view with pinned lifetime, a copied compact working set, batched kernels and fully source-level computation. Bounds, synchronization, conversion, allocation and failure belong in the comparison.

Writing a kernel in Loom can expose its composition to analysis, but does not automatically expose all execution effects or supply an optimization proof. Conversely an external kernel with a precise contract need not be opaque to every useful analysis.

**Discriminator.** Measure setup and per-call work separately on an actual consumer. A 20-city “fat state” is a reasonable bounded experiment, not evidence for the claimed factor or a mandate to copy every future representation. Keep FFI numeric conversions explicit.

### RC-436 — Recover categorical elaboration without treating names and categories as opposing foundations

**Source:** RG T1 LCG proposal; T6 categorical PCG; R2 T1 Iron Bridge.  
**Earlier overlap / amendment:** RC-123, RC-124, RC-200, RC-273, RC-379, RC-380.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.

**Historical account.** Variables and binding are called incompatible with category theory, so bracket abstraction is proposed as a replacement for lexical resolution.

**Reconstruction.** A suitable typed internal language can describe categorical morphisms using named variables. Elaboration resolves bindings and translates contexts to products, projections, closures or another appropriate semantic structure. It may remove names from the later IR without making earlier binding disappear. The simple increment morphism is `add∘〈id,const_1〉`; an extra Curry is not automatically well-typed.

Preserve the goal of a common algebraic core and checked interpreters. Do not mandate a return to a single mutable phase-tagged graph or a dual-backend fallback that bypasses current boundaries. Elliott's work is a concrete precedent for compiling ordinary notation to categorical interpretations. [RG-EXT-10]

**Discriminator.** Shadowed equal spellings, free variables and nested contexts must resolve to their intended binders before projection paths are emitted. Formation and operational preservation are separate checks.

### RC-437 — Make categorical rewrites executable only through the selected observation contract

**Source:** RG T1 categorical laws; T3 Fanout; R2 T1/T4 optimization plans.  
**Earlier overlap / amendment:** RC-134, RC-171, RC-235, RC-259, RC-266, RC-387, RC-394.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-EXPERIMENT.

**Historical account.** Constructing a node named Fanout makes projection elimination and fusion automatically sound, with no memory or effects to consider.

**Reconstruction.** A mathematical law belongs to an interpreted structure. An executable rewrite additionally preserves the observations selected by the language: results, ordered effects, failure, allowed nontermination, usage and applicable resource behavior. A lawful total Set model and an eager effectful realization are not interchangeable semantic subjects.

This is not a rejection of equational optimization. It suggests reusable law schemas whose premises are discharged for the actual operations and consumer. A pure total finite library case can establish the first valid rewrite before expanding to richer process semantics.

**Discriminator.** `fst(fanout(ok,fail))` executes the failing second arm under an eager contract, unlike `ok`. The reference also distinguishes fused and two-pass effect traces. Their agreement on returned values would not discharge the stronger operational question.

### RC-438 — Derive functor structure from a supported datatype description rather than merely demanding it by hand

**Source:** RG T9 functor claim and T10 correction; R2 T1 higher-kinded structures.  
**Earlier overlap / amendment:** RC-123, RC-126, RC-128, RC-232, RC-369, RC-370.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.

**Historical account.** RG first infers functoriality from `List<A>` and later correctly retracts the inference. The useful automation goal deserves more than a blanket requirement for manual proofs.

**Reconstruction.** For a certified strictly positive polynomial datatype description, synthesize the object action, map action and structural proof obligations. Identity and composition follow componentwise for constants, parameters, sums and products, and by induction for a supported least-fixed-point description. This is a genuine route to automatically earning a Functor model.

A custom operation named map need not equal that derived action. Negative occurrences such as `A→Bool` prevent a guessed covariant map; effectful callbacks require a different realization contract. Generic constructor support remains subject to Loom's selected future capability.

**Discriminator.** Check a finite derived traversal and reject an arbitrary user map or unsupported variance case from automatic certification. The reference illustrates value-level laws and separately shows why effectful fusion needs more. See §50.6.

### RC-439 — Separate lexical capture, partial application and saturated calling convention

**Source:** RG T2/T3 closure decisions, Fix and arity conflicts; R2 T1 backend.  
**Earlier overlap / amendment:** RC-131, RC-214, RC-267, RC-279–RC-288, RC-373.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.

**Historical account.** Runtime arity, linked environments and a universal `(env,arg)` ABI are presented as unavoidable consequences of Curry. Dynamic Fix is to panic, while `f(f,x)` is briefly equated with a fixed point.

**Reconstruction.** Closure conversion records the lexical environment needed by a body. Partial application additionally records supplied arguments or selects a specialized wrapper. Known saturated calls can use a selected worker ABI without allocating intermediate closures; an unknown callable needs the appropriate uniform interface. Semantic operation boundaries determine when evaluation/effects occur.

Static recursive groups can bind mutually referring code identities before bodies are lowered. General dynamic fixed points and data cycles require their own semantics; a raw self-application recipe is not sufficient.

**Discriminator.** Different lexical captures with the same supplied arguments remain different closures. Unsupported recursion must reject at its admitted boundary rather than become a host panic. Recover the design alternatives, not the old three-field ABI as current authority.

### RC-440 — Distinguish code sharing from sharing a computed result

**Source:** RG T3 per-function SSA cache; RG T6 graph unification; R2 T4 graph reuse.  
**Earlier overlap / amendment:** RC-189, RC-209, RC-262, RC-341, RC-382, RC-386.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-EXPERIMENT.

**Historical account.** A cache keyed by the pointer to a shared combinator is expected to compile it once and reuse the SSA result wherever it occurs.

**Reconstruction.** Reusing a compiled function body, a source graph node, a computed SSA value, a runtime memo entry and a checked theorem are distinct operations. SSA reuse needs the correct dynamic operands, environment, dominance and operational permission. An immutable code pointer alone contains none of that context.

A useful design keeps stable semantic code identity separate from occurrence identity and execution input. Code-generation plans may be cached independently of occurrence-specific values, preserving compact representation without collapsing repeated execution.

**Discriminator.** The same `x↦x+1` code applied to 1 and 2 must not return the same cached result. Repeated effectful calls cannot become one invocation because the source nodes are shared. This sharpens, rather than rejects, the historical goal of avoiding combinator explosion.

### RC-441 — Make product flattening an explicit signature-directed representation map

**Source:** RG T2 unpack_args; T3 primitive calling convention.  
**Earlier overlap / amendment:** RC-131, RC-214, RC-281, RC-381.  
**Disposition:** RECOVER-INTERFACE; RECOVER-EXPERIMENT.

**Historical account.** Recursive flattening of all nested pairs is approved as a canonical product isomorphism that preserves arbitrary primitive calls.

**Reconstruction.** Product association has explicit isomorphisms, but flattening an opaque argument's internal product can erase the difference between one pair argument and two scalar arguments. The selected semantic signature and ABI classification must decide which product components become argument slots, including Unit and zero-sized cases.

Preserve nesting at the semantic layer; use a typed marshaling plan at the physical boundary. Fully saturated primitive calls need not pass through runtime lists or forced unary closure chains.

**Discriminator.** `((1,2),3)` and `(1,(2,3))` have identical flattened leaves but different product trees. An explicit associator relates them; a raw leaf list does not identify the calling contract. The reference retains this distinction. No historical `u64` pointer convention is promoted.

### RC-442 — Recover immutable value semantics with optional sharing and private mutation

**Source:** RG T4 persistent-runtime proposal; T5 revised RuntimeValue and structural Eq.  
**Earlier overlap / amendment:** RC-097–RC-107, RC-129, RC-139, RC-191, RC-395.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.

**Historical account.** Category theory requires persistent collections; immutability makes Rc thread-safe; one Value enum is mandatory; later the same conversation endorses a compile-time/runtime split.

**Reconstruction.** Separate semantic values from physical representations. Unique ownership or a private builder can permit in-place updates before immutable publication. Persistent sharing is valuable when versions coexist, but its time, lifetime and reclamation behavior must be measured for the actual consumer. Thread safety requires the selected synchronization/ownership model, not just an immutable-looking API.

Equality and hashing follow the chosen value model. Pointer identity can be an explicit identity-based interface, but not a silent substitute for structural Set membership. Alpha-equivalence of syntax is different from extensional equality of arbitrary functions. Canonical NaN bytes alone would not make IEEE equality reflexive; none of that reinstates floating-point as Loom's numeric foundation.

**Discriminator.** Distinct allocations of equal data compare according to the selected structural model; effectful handles and closures use only admitted equality. Copies of ownership authority are not licensed by physical pointer copyability.

### RC-443 — Keep mathematical partiality, executable failure and unavailable implementation distinct

**Source:** RA T1 OptimizationDomain; RG T3 dynamic Fix; R2 T1 runtime primitives.  
**Earlier overlap / amendment:** RC-013, RC-130, RC-168, RC-321, RC-396.  
**Disposition:** RECOVER-PRINCIPLE; RECOVER-INTERFACE.

**Historical account.** A partial function, a failing interpreter, unsupported code and a false condition repeatedly collapse into one Bool/Option/error route.

**Reconstruction.** A relation can have no admissible output under a domain condition. An executable realization can also have declared recoverable failure, divergence, an unavailable capability or environmental interruption. A runtime null pointer is not automatically an Option value, and an interpreter fuel stop is not proof of mathematical undefinedness.

An exact solver contribution should identify its mathematical claim separately from execution status. That lets a cancelled producer leave previously established immutable consequences usable without inventing a result for its unfinished work.

**Discriminator.** Preserve false, unestablished and interrupted cases for the same query. In compilation, later audits may reject retained obligations but must not reinterpret the selected operation to turn failure into acceptance. This is recovery of an interface need, not a new universal result enum.

### RC-444 — Correct the later overcorrection: parsing association does not require associativity evidence

**Source:** RG T8/T9 infix rationale; T10 forensic correction.  
**Earlier overlap / amendment:** RC-124, RC-378, RC-380.  
**Disposition:** RECOVER-NEGATIVE; RECOVER-INTERFACE.

**Historical account.** First, mixed left-to-right infix is justified by diagrammatic category order. Later, even homogeneous chains are permitted only when an associativity theorem exists.

**Reconstruction.** Parsing selects an expression tree. A language may define left association for subtraction without claiming subtraction is associative. Algebraic evidence is needed to change that tree's grouping while preserving meaning, not to give the original tree meaning. Standard precedence is a notation convention; distributivity does not force a parser to choose it.

Mixed unparenthesized chains may be forbidden for clarity, or admitted under explicit grammar/fixity rules. That is a source-language design choice, not a consequence of category theory. Evaluation order is another distinct contract.

**Discriminator.** `(10−3)−2=5` and `10−(3−2)=9`; a parser can choose the first while rejecting a reassociation rewrite. The reference checks the semantic distinction. Do not revise current source syntax through this recovery record.

### RC-445 — Recover historical evidence without upgrading it to current conformance or erasing it

**Source:** RG T7 implementation reports; T10 historical-test rebuttal; R2 T7 recovery.  
**Earlier overlap / amendment:** RC-050, RC-178, RC-231, RC-270, RC-272, RC-402, RC-405.  
**Disposition:** RECOVER-PRINCIPLE; HISTORICAL-POINTER.

**Historical account.** Earlier replies accept coverage percentages and source-path reports as completion; RG T10 then claims a test not runnable on current main did not exist.

**Reconstruction.** Neither inference is warranted. A report can be evidence of a past experiment, implementation intent or recoverable file even when its original executable is missing. It becomes current acceptance evidence only through the applicable exact-source and dependency argument. Missing current files do not erase historical work or establish that all reports were fabricated.

Keep the source pointer, claimed result, available body, missing dependencies and current applicability distinct. RA T7's mismatched response and R2's duplicated replies illustrate why a conversational endorsement is especially weak evidence.

**Discriminator.** Recover a named test/source body without marking it current; decline a present acceptance claim lacking its consumed inputs. No old compiler test was run or restored during this increment.

### RC-446 — Recover shadow-graph rewrites through exact remapping and publication boundaries

**Source:** RG T6 phase typing; R2 T7 OldNodeId/NewNodeId shadow graph.  
**Earlier overlap / amendment:** RC-079, RC-189, RC-263, RC-264, RC-379, RC-388.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.

**Historical account.** A generic phantom phase or two differently named index types is said to physically prevent all mixed-node errors and dangling references.

**Reconstruction.** Phase-specific structures can restrict vocabulary and allowed transitions. Instance-specific identity, a checked old-to-new map, complete reference translation and validation before publication establish the further guarantees. Reusing low-level storage need not collapse logical phases; distinct Rust wrapper names alone do not identify which graph instance a handle belongs to.

A failed rewrite can preserve the old immutable subject and discard its unpublished candidate. Preserve source correspondence as a relation when one old node expands into several new occurrences, rather than forcing a single origin number.

**Discriminator.** Same-phase nodes from two graphs are not interchangeable. Test a missing remap, a retained stale edge and a valid many-node expansion. This strengthens the historical mechanism while leaving the current mandatory typestate pipeline intact.

### RC-447 — Separate semantic pattern elimination from physical field access

**Source:** R2 T1 match desugaring and layout; T7 two-phase lowering correction.  
**Earlier overlap / amendment:** RC-123, RC-124, RC-189, RC-214, RC-350, RC-381.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.

**Historical account.** Match must become raw tag/offset operations only after monomorphization, but binding allegedly requires that complete desugaring earlier.

**Reconstruction.** Bind constructor patterns and arm-local variables using semantic constructor identities before layout exists. Later, choose representation-specific discriminants and field access while preserving arm selection, guard order, failure and ownership transfer. A semantic Case representation is an alternative to immediately producing if/let chains.

The useful split is semantic elimination versus physical realization, not a mandatory historical phase numbering or new intermediate graph. Similarly, resolved intrinsic identity should follow binding; a spelling such as `print` must not override a shadowing user declaration.

**Discriminator.** Change layout while preserving pattern meaning; reject stale physical offsets. For capture analysis, lexical ancestry and bound identity matter—a scalar scope-depth comparison cannot distinguish sibling scopes by itself. Preserve that extra condition when reconstructing the old suggested shortcut.

### RC-448 — Recover cached mathematical knowledge without global fallback changing local meaning

**Source:** R2 T1 MasterGraph/PSG lazy handshake; T2/T4 catalog; RG T7 spec linking.  
**Earlier overlap / amendment:** RC-083–RC-090, RC-140, RC-192, RC-193, RC-202, RC-349.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.

**Historical account.** PSG-first/MasterGraph-fallback is treated as one universal resolution algorithm, and embedded caches are said to make theorem access nearly free.

**Reconstruction.** Distinguish the versioned mathematical corpus, the pinned session selection/policy, and program-bound declarations. Preserve the current MG/SSG/PSG roles rather than promoting the old two-graph shorthand or renaming SSG. Local model selection must be deterministic under its actual policy; a newly found global candidate cannot silently change an already selected operation after erasure.

Hot/cold storage, lazy decoding and read-only views remain viable implementation hypotheses. Bind content, evidence and applicability independently of storage address. A cached theorem about unchanged mathematics may survive a transient index rebuild; a resolution result whose candidate set changed needs reassessment.

**Discriminator.** Add an otherwise eligible model and test ambiguity/selection under the selected policy. A cache hit must not replace exact context binding. Historical cache sizes and millisecond claims remain unverified reports.

### RC-449 — Recover recursion optimization through actual tail contexts and cleanup obligations

**Source:** RG T3 Fix/TCO questions; R2 T1 tail-call plans; RA T5 hylo.  
**Earlier overlap / amendment:** RC-133, RC-139, RC-236, RC-373, RC-394, RC-396.  
**Disposition:** RECOVER-INTERFACE; RECOVER-NEGATIVE.

**Historical account.** Fixed points, direct recursion, loops and tail calls are mixed, and a graph occurrence or function-wide flag is sometimes used to justify stack elimination.

**Reconstruction.** Define the recursive group and the per-call continuation. A call is eligible for the selected tail transformation only when the remaining observable work, including required cleanup and failure handling, can be transferred appropriately. A function can contain both tail and non-tail recursive calls. A finite unfolding test is not proof of general termination.

Ordinary call-graph SCCs help organize recursion but do not choose a fixed-point interpretation or authorize dropping linear obligations. Productive streams, finite structural folds and general recursion retain distinct contracts.

**Discriminator.** A multiply after a recursive return is observable remaining work. A cleanup obligation can also make a syntactically last call operationally nontrivial. Recover the intended constant-stack construction for a supported fragment without declaring every Fix a loop.

### RC-450 — Keep analog and nonbinary hardware as contract-bearing candidate realizations

**Source:** RA T8 analog/n-ary question; T9 ATLAS; R2 T4 Attention/SRE.  
**Earlier overlap / amendment:** RC-135, RC-136, RC-213, RC-238, RC-267, RC-393.  
**Disposition:** RECOVER-HYPOTHESIS; HISTORICAL-POINTER.

**Historical account.** Nonbinary or analog hardware is presented as broadly superior, with speculative transistor, energy and speed claims.

**Reconstruction.** A selected linear-algebra, optimization-proposal or signal-processing kernel can have alternative physical realizations. Specify encoding, scaling, calibration, noise, conversion, supported dimensions and output decoding. A noisy proposal can remain useful when an exact downstream checker validates the required witness or when certified directed error bounds suffice.

The research question is end-to-end benefit for a named consumer, not a universal hardware hierarchy. Costs of acquisition, programming, validation and failure recovery belong in the comparison. Approximate hardware results do not change the language's numerical meaning by themselves.

**Discriminator.** Perturb the physical output across the checker's tolerance/domain boundary. Distinguish heuristic score, certified enclosure and exact validated witness. No such device, performance result or backend integration is claimed here.

### RC-451 — Preserve ATLAS and human-assisted discovery as explicit translator and witness interfaces

**Source:** RA T9 Elvenry/ATLAS Trinity; T10 harvest/scuttle.  
**Earlier overlap / amendment:** RC-111–RC-122, RC-136, RC-238, RC-338, RC-388, RC-398.  
**Disposition:** RECOVER-INTERFACE; HISTORICAL-POINTER.

**Historical account.** Source languages are assigned categorical families and routed automatically into Loom/Logos/Weft. Gameplay actions are treated as useful proofs; a Rust compile failure is diagnosed through an abstract categorical story without its actual diagnostic.

**Reconstruction.** Preserve translation of a declared source subset with explicit unsupported constructs, operational correspondence and provenance. Structure, reasoning and effects can be separate views of one coherent artifact; they do not require three independently maintained semantic truths. A gameplay or human-compute front end can submit a candidate witness, but a verifier must establish that it answers the original problem rather than merely the displayed puzzle.

**Discriminator.** A syntactically translated program with changed exception/evaluation behavior is not accepted. A valid local puzzle solution with no original reconstruction remains only a proposal. Recover named exporter/emitters as source leads, not as current completion. Diagnose compiler failures from source and actual errors; no harvest or deletion is authorized here.

### RC-452 — Recover hybrid polynomial and no-good storage through interchangeable exact interfaces

**Source:** RA T1 Jenkins ZDD/sparse-map choices; T2 TinyPoly/ZDD fallback.  
**Earlier overlap / amendment:** RC-140, RC-240, RC-324, RC-342, RC-395.  
**Disposition:** RECOVER-HYPOTHESIS; RECOVER-INTERFACE.

**Historical account.** ZDDs guarantee near-instant sparse-family operations, while small polynomial degree alone determines whether a stack representation is small.

**Reconstruction.** Start with an exact antichain or explicit-family model and a polynomial representation whose coefficient domain and monomial ordering are fixed. A ZDD can compress some set families; its size and performance depend strongly on structure and variable order. Ordinary monomial ideals allow exponents, whereas the minimal generators of a square-free ideal can be represented as sets—do not conflate these interfaces.

For arithmetic, small term count and coefficient size are distinct from small degree. Hybrid inline/sparse representations can be measured without changing polynomial meaning. Conversion, duplicate-term accumulation and zero cancellation must be accounted for.

**Discriminator.** Compare both backends on identical finite families and polynomial operations, including a low-degree polynomial with many terms. Unknown/timeout of a structural recognizer is not a negative algebraic answer. No current dependency on a specific crate or ZDD arena is selected.

### RC-453 — Make readiness conditions specific to the theorem or consumer, not the mathematical noun

**Source:** RA T5 SpectralReady/CMReady witness types; R2 T2/T3 Fiedler controller.  
**Earlier overlap / amendment:** RC-008, RC-013, RC-037, RC-193, RC-243, RC-245, RC-346.  
**Disposition:** RECOVER-INTERFACE; RECOVER-PRINCIPLE.

**Historical account.** Connectedness is required before any Fiedler/spectral analysis, and a named witness is treated as though it proves all useful spectral conclusions.

**Reconstruction.** Formation, computability, certificate verification and the hypotheses of a particular theorem are different readiness questions. A finite undirected graph's Laplacian is meaningful when disconnected; zero algebraic connectivity can be informative. A theorem requiring a unique positive mode or a particular spectral gap has stronger premises. Numerical multiplicities and directed/non-symmetric operators need their own treatment.

Use capability-specific results with exact subjects, dimensions, coefficient/precision contracts and checked prerequisites. A model may be ineligible for one algorithm while remaining useful for another analysis.

**Discriminator.** A disconnected graph remains admissible for a component-count/spectrum query but cannot borrow a connected-case uniqueness conclusion. This retains proof-bearing interfaces while avoiding unnecessary prohibitions. [RG-EXT-06]

### RC-454 — Recover relations through selected fibers and executable capabilities, not universal Boolean conversion

**Source:** R2 T1 Structure/Relation foundations and relation algebra; RG T9 semantic application.  
**Earlier overlap / amendment:** RC-130, RC-168, RC-314, RC-369, RC-374.  
**Disposition:** RECOVER-INTERFACE; RECOVER-HYPOTHESIS.

**Historical account.** A relation is equated with an executable Boolean predicate, and the functional/total fragment is expected to provide executable operations automatically.

**Reconstruction.** Given selected inputs i, the fiber `{o : R(i,o)}` describes permitted outputs. A supplied realization may compute one member, decide membership, recognize sufficient membership, enumerate a finite fiber, or certify uniqueness. Each establishes its advertised relationship to the same R, under explicit domain and operational conditions. Mere mathematical existence is not an algorithm or a termination guarantee.

This recovers a strong unification without requiring a universal inverse solver. Exact relational composition can use joins or supplied inverse/enumeration modes; its implementation strategy is separate from the existential formula.

**Discriminator.** An enumerator can return the correct number of valid answers yet omit one by duplicating another. A recognizer's refusal does not prove nonmembership. This extends earlier explicit-mode recovery rather than admitting a new W2 capability.

# 50. Developed constructions worth retaining

These derivations are present reconstructions. They are not copied historical implementations or a claim that Loom already provides the required library capabilities. The numbered primary sources in §53 support the named established frameworks; the explicit miniature constructions below state their own hypotheses and are exercised only within the scopes listed in §54.

## 50.1 Exact branch composition from deletion and link

Let E be finite, let F be an explicitly specified family of complete feasible subsets of E, and let Δ be its downward closure. Fix e∈E. Define

\[
D=\{S\in\Delta:e\notin S\},\qquad
L=\{S\subseteq E\setminus\{e\}:S\cup\{e\}\in\Delta\}.
\]

There is a disjoint decomposition

\[
\Delta=D\;\dot\cup\;\{S\cup\{e\}:S\in L\}.
\]

This is not an appeal to a global topological invariant. It is an explicit bijection for each branch. If every intended solution has cardinality m and Δ is exactly its downward closure, the m-faces are the intended solutions. A recurrence must keep that cardinality filter; otherwise the empty face can trivially win a nonnegative cost minimization.

For additive exact weights, define AΔ(j) as the multiset of costs of j-faces, retaining witness references when required. Then

\[
A_\Delta(j)=A_D(j)\uplus\{c_e+x:x\in A_L(j-1)\}.
\]

Counting, minimum-cost selection and complete witness enumeration are different consumers of this decomposition. Replacing the multiset by a minimum is safe for a minimum-value query but discards multiplicity and all-optima information. Replacing it by a lower bound gives another, weaker consumer contract.

On the K4 reference with all costs one except c13=c23=2, the three tours have costs 5,5,6. The executable control constructs the 37 faces of their downward closure and compares the recurrence against direct enumeration for every edge and degree 0 through 4. It neither discovers the complete feasible family efficiently nor suggests that full face enumeration scales.

A constructive decomposition tree is useful even where the original CM slogan fails. Its node retains the selected decision, exact complementary subproblems, objective offset and reconstruction. Those are precisely the data a receiver can consume. A ZDD, a separator table or a simpler immutable DAG may compress that tree, subject to a separate size/cost investigation.

**Related opportunity.** On a fixed ground set V, complementation gives `(del_e Δ)*=link_e(Δ*)` and `(link_e Δ)*=del_e(Δ*)`. The smaller ground set V\{e} is essential. The 120 new finite identity checks include the void complex. These relations make a retained dual representation potentially useful; they do not infer an uncomputed invariant of one branch from a different invariant of the other.

## 50.2 A precise landscape barrier and the information a partial survey provides

Fix a finite undirected move graph G=(S,E) and an exact cost C:S→R. Vertices are **solver states**, not problem cities or arbitrary representation nodes. The barrier level between states u,v is

\[
H(u,v)=\min_{p:u\leadsto v}\max_{x\in p}C(x),
\]

with an explicit unreachable outcome if no path exists. For each threshold t, retain vertices of cost at most t and their induced edges. A path from u to v exists at threshold t exactly when there is a path whose maximum vertex cost is at most t. Therefore the first threshold joining them is H(u,v).

This gives two independent finite algorithms for the same quantity: minimax closure, or threshold connectivity. A union-find sweep over threshold batches can produce a merge tree; ties require batch-consistent treatment so arbitrary insertion order does not become a fabricated semantic distinction. Witness paths give a concrete escape route. The excess H(u,v)−C(u) is the uphill amount relative to u, not the absolute barrier level.

For a path u—w—v, costs (1,5,1) give barrier 5 and costs (1,100,1) give barrier 100. Both graphs have no one-dimensional graph homology. Thus ordinary H1 misses the decision in this example, whereas zero-dimensional sublevel connectivity answers it exactly. The new control compares all 64 simple undirected graphs on four vertices under all 16 {1,3}-valued cost assignments, checking 16,384 ordered pairs.

The recovery becomes more useful when the survey is incomplete. Searching only a subgraph provides a path with a known maximum, hence an **upper bound** on the full graph's minimum barrier. Failing to connect two states in the subgraph supplies no global disconnection theorem. A proved cut or complete neighborhood coverage can provide the missing lower-bound argument. A quotient/summary graph also needs its own path-lifting or relaxation direction.

This formulation offers a testable controller hypothesis: pay for a barrier estimate when it changes the choice of neighborhood, restart or representation, and charge the survey. It does not say a high barrier under one move set makes the underlying problem intrinsically hard.

## 50.3 Syzygies can transform proof certificates, not just describe “conflicts between conflicts”

Fix an exact field k, polynomial ring S=k[x1,…,xn] and an exact polynomial constraint tuple f=(f1,…,fm). Define the S-linear map

\[
\varphi:S^m\to S,\qquad\varphi(b)=\sum_i b_i f_i.
\]

Its kernel is the syzygy module. If `φ(b0)=1`, then

\[
\{b:\varphi(b)=1\}=b_0+\ker\varphi.
\]

Indeed, adding a kernel element does not change φ, and subtracting any two certificates gives a kernel element. This affine-coset relationship is established algebraic-proof machinery [RG-EXT-04]. The proposed LoomLab use is **certificate representation search**: improve a certificate's term count, degree, retained storage or checked execution plan while keeping the same identity equal to one.

For f1=x and f2=1−x, b0=(1,1) is a certificate. The vector z=(1−x,−x) satisfies `φ(z)=x(1−x)−x(1−x)=0`. For any polynomial h,

\[
(1+h(1-x),\;1-hx)
\]

is another certificate. For h=1 it becomes (2−x,1−x). That example is not a better representation than b0; it demonstrates a lawful search direction and a useful negative lesson: being in the same certificate space does not mean being cheaper.

A bounded prototype can start from a certificate and a few checked syzygy proposals without computing a complete free resolution. Each proposal is independently checked by exact arithmetic, then compared under a selected cost model. A “minimal resolution” does not promise the least checking cost, and finding the best representative can remain difficult. Over a Boolean problem, the polynomial encoding and Boolean equations are part of the subject; weighted optimization requires the selected order/bound certificate, not just an arbitrary field identity.

The 49 exact perturbation controls validate the tiny identity and a malformed candidate. They do not implement polynomial-calculus proof search, Gröbner bases, CDCL, a general circuit identity test, or any universal complexity result.

## 50.4 Gluing exact witnesses, propagating abstract information, and solving linear compatibility

Three nearby constructions should remain available instead of being conflated.

**Exact relational gluing.** Let local candidates a∈A and b∈B have boundary maps r:A→I and s:B→I. The compatible pairs are the fiber product `{(a,b):r(a)=s(b)}`. Its projections and reconstruction describe exactly what is retained. If all original constraints are assigned to the pieces and their shared interface is sufficient, this can be the core of an exact separator algorithm. Extra global constraints cannot be omitted because the boundaries happen to agree.

**Abstract-domain propagation.** Instead of enumerating all witnesses, maintain sound sets or lattice abstractions of possible local values. Monotone removal of unsupported values on a finite descending domain terminates, but a local fixed point may still contain no compatible global choice. The odd Boolean-disequality cycle has domains {0,1} at each vertex after arc consistency, yet no satisfying assignment. This is the same kind of discriminator already present in RC-165; the new control provides a compact executable version for the lattice-sheaf reconstruction, not another independent discovery.

**Actual sheaf theory.** Set-valued diagrams can express compatible local data. Lattice-valued sheaves with the required adjoint structure have a genuine Tarski-Laplacian theory [RG-EXT-05]. Its degree-zero fixed points are global sections of the stipulated lattice diagram; a global section of a domain-valued diagram is not thereby a concrete SAT assignment. Numeric linear sheaves supply a different exact construction [RG-EXT-06]. The maps must match the selected framework; a nonlinear MST procedure cannot simply be inserted as a linear matrix restriction.

For a linear compatibility question Ax=b, the residual obstruction is specifically `[b]` in coker A. The map A:t↦(t,t) admits b=(2,2), but not b=(2,3). In both cases the cokernel itself is nonzero. Once a solution x0 is known, x0+ker A describes the allowed adjustments. This is a concrete algebraic repair space, with clear scope and a small checker.

These constructions support the original local-to-global ambition. None implies zero machine synchronization or unconstrained parallelism. Shared mutable resources, effect order and ownership remain separate observations. Genuine Mayer–Vietoris machinery belongs in a later selected homology computation with overlap maps, not as a generic scheduler oracle.

## 50.5 A constructed prior, a reversible controller, and an honest attention operator

Let the selected finite candidate set be indexed by i and choose a positive normalized distribution π. It may be derived from a bounded code language and task likelihood, but it is explicitly computable and not the universal Solomonoff prior.

Choose symmetric nonnegative proposal weights w_ij=w_ji, with zero diagonal. Define a row-generator by

\[
q_{ij}=w_{ij}\pi_j\;(i\ne j),\qquad q_{ii}=-\sum_{j\ne i}q_{ij}.
\]

Then `π_i q_ij = π_j q_ji`; summing gives `πQ=0`. A discrete kernel `P=I+εQ` is stochastic when ε is positive and small enough that every diagonal remains nonnegative. Connected positive-rate support provides the appropriate irreducibility condition; actual mixing cost remains an empirical/theoretical question, not a free benefit of the construction. This is an instance of the detailed-balance method, not a new Markov-chain theorem [RG-EXT-08].

For the three-candidate chain, π=(1/2,1/3,1/6) gives the exact kernel

\[
P=\begin{pmatrix}
2/3&1/3&0\\
1/2&1/3&1/6\\
0&1/3&2/3
\end{pmatrix}.
\]

The reference checks rows, nonnegativity, stationarity and detailed balance by rational arithmetic. Ordinary random walk on that chain instead has stationary weights (1/4,1/2,1/4).

There is even a precise version of the old ground-state image. With D=diag(π), `H=−D^{1/2} Q D^{-1/2}` is symmetric, and its zero-mode is `sqrt(π)`. The chosen prior enters through the constructed operator; it did not emerge automatically from an unweighted graph. Numerical square roots or exponentials are not used in the exact reference test and would need their own realization/error policy.

For fixed costs c_i and τ>0, consider

\[
\min_{p\in\Delta}\left[\sum_i p_i c_i+\tau\sum_i p_i\log\frac{p_i}{\pi_i}\right].
\]

Let `p*_i=π_i exp(−c_i/τ)/Z`. Substitution rewrites the objective as `τ KL(p||p*)−τ log Z`, so its minimum is attained at p*. This derives a particular attention-like choice operator from a stated objective. It does not derive the scores, features or candidate graph from mathematics alone.

Composition of stochastic kernels is ordinary matrix multiplication and is associative. Per-branch filtering followed by renormalization need not commute with it: two equally likely branches with survival probabilities 1 and 1/10 have globally conditioned weights 10/11 and 1/11, not 1/2 and 1/2. Keep surviving mass when the consumer needs it. Balanced optimal transport imposes additional marginal constraints; it is not synonymous with row-wise attention.

The corresponding experiment is modest: compare a fixed budgeted controller with this finite structured sampler, count acquisition and selection overhead, and test held-out utility. There is no need to introduce a universal thermodynamic engine or a mandatory neural model.

## 50.6 Earn functoriality by construction without confusing it with runtime fusion

A bare `List<A>` application does not certify an arbitrary user map. The positive alternative is a **supported datatype-description language** whose map action can be derived.

For finite nonrecursive polynomial descriptions, constants map by identity, a parameter maps by the supplied f, products map componentwise and sums map their selected branch. Identity and composition are proved recursively on the description. For a separately supported least-fixed-point description, structural induction supplies the corresponding proof for finite values. This is a restricted derivation procedure, not a claim that every value-space constructor is covariant or that any name establishes a model.

A negative occurrence, for example A↦(A→Bool), changes variance. An arbitrary implementation called `map` can violate the derived laws. A function-valued constructor or a quotient requires the relevant additional correspondence, not a silent fallback to the polynomial derivation.

The distinction becomes useful for ordinary library authors. The compiler or library tooling could synthesize a model plus a checkable structural justification; users then reuse it under normal model selection. That preserves Loom's principle that laws must be earned while reducing unnecessary manual proof work. A later separately admitted model could override the implementation only with its own correspondence, not by sharing the same constructor spelling.

This is still distinct from executable fusion. For a strict list traversal, `map g (map f xs)` performs every f before the g traversal. A fused map interleaves f and g per element. Returned values can agree while failure order, effects or cleanup differ. The included 45 value-level checks establish finite examples of composition; a separate trace discriminator shows the operational mismatch. The proposed automatic derivation must name the mathematical model and the operational realization rather than treat one as both.

## 50.7 A useful long-term combination: checked algebraic reductions with query-specific activation

Koszul structure, algebraic Morse reduction and linear compatibility can share a general research pattern without requiring one new universal IR:

1. retain an exact mathematical presentation and the selected query;
2. acquire a specialized reduction and its applicability evidence;
3. compute on the reduced subject;
4. transport the requested result through explicit maps;
5. retain the relationship for later queries whose premises still hold.

For chain complexes, contraction data may also support a controlled update of a differential through homological perturbation machinery. The actual theorem requires a valid perturbed differential and the stated filtration/convergence conditions; arbitrary search-state mutations are not such perturbations. This is a promising **restricted mathematical-kernel experiment**, not a claim that all incremental compilation should compute spectral sequences. [RG-EXT-03]

For solver state, later conditions can activate an already retained representation: a branch fixes a residual term, a valid difference bound settles a comparison, or a stronger query admits a smaller summary. Claim-specific transport must retain the exact subject. Restricting a feasible family does not automatically transport statements about its argmin to the new branch's argmin.

The practical synthesis is a catalog of checked correspondence-producing operations. Their outputs can be elementary—a witness path or exact boundary table—or sophisticated—a chain contraction. The complexity of the label does not determine whether the construction is useful.

# 51. Explicit reassessment of earlier negative or incomplete judgments

The entries below amend the **assessment of a recoverable mechanism**, not the historical wording or its earlier evidential status. The old record remains readable. Several older records were already open to research; the amendment adds a concrete route rather than pretending a blanket veto had existed.

| Earlier records / historical formulation | Judgment retained | Productive second-pass change |
|---|---|---|
| RC-323; homology automatically measures hardness | No generic homology-to-hardness theorem | RC-420 specifies a minimax question answered by sublevel connectivity/H0; RC-453 makes spectral prerequisites consumer-specific |
| RC-165, RC-320; local agreement or zero energy solves global constraints | Projection consistency and numeric residual zero are insufficient | RC-417–RC-419 distinguish affine obstruction classes, exact joins and actual lattice-valued sheaves |
| RC-164, RC-323, RC-335; Koszul duality makes TSP linear-time | No quadratic/TSP inference or runtime claim | RC-413 retains certified algebraic fragments; RC-414 supplies a different real homology-reduction path |
| RC-004, RC-248, RC-335; syzygies are CDCL conflicts | Zero identities are not refutations; resolution depth is not search size | RC-415–RC-416 recover checkable refutations and affine certificate-representation search |
| RC-171, RC-334; invariant equality is algorithm equality | Lossy fingerprints cannot authorize replacement | RC-421 keeps retrieval and explicit transport; RC-423 preserves genuine module equivalence as a specialized operation |
| RC-256, RC-330; cluster mutation generates valid programs automatically | An arbitrary program graph is not an interpreted cluster seed | RC-422 retains typed mutation and an actual cluster-algebra research lane when its semantics is specified |
| RC-318–RC-319; diffusion automatically implements a universal prior | Normalization alone does not establish the desired invariant | RC-429 constructs an exact finite prior-preserving kernel; RC-430 derives a particular entropy-regularized selector |
| RC-071; convenient refutation syntax automatically gives a monad | Composition laws and computational meaning remain necessary | RC-430 gives exact kernel composition and a renormalization counterexample; no claim every hypothesis datatype is that monad |
| RC-063; equal syndrome gives universally transferable repair | No transfer to arbitrary constraint systems or objectives | RC-417 specifies the legitimate affine-linear case: solutions differ by a kernel element for the same map and right-hand side |
| RC-066, RC-328; trace trigger or graph centrality proves causation | Provenance is not a counterfactual outcome | RC-425–RC-427 recover targeted interventions and context-table hypothesis mining |
| RC-126, RC-369–RC-370; constructor spelling proves a Functor | Object action is not enough | RC-438 permits automatic law derivation from a supported positive datatype description rather than requiring all laws by hand |
| RC-378; mathematical vocabulary decides infix syntax | Neither categorical composition nor distributivity chooses the grammar | RC-444 corrects the later excessive demand for associativity evidence merely to parse a chain |
| RC-402; current absence erases historical implementation | Neither past summary nor current absence proves current conformance | RC-445 preserves historical recovery leads without inventing present execution |
| RC-382, RC-386; shared representation licenses shared evaluation | Inputs, occurrences, effects and scope still matter | RC-440 separates compiled-code reuse from execution-value reuse |
| RC-395; immutability demands one persistent runtime layout | Value semantics does not select every physical mechanism | RC-442 retains private mutation, explicit equality models and measurement-driven sharing |

**No global reassessment claim:** this pass does not reopen every quarantined item in RC-060–RC-072 or verify all prior source documents. Only the relationships actually developed from the three supplied conversations are amended here.

# 52. Viability, priorities and implications for Loom

## 52.1 Strongest candidates for separately selected research experiments

The highest-value next experiments are those with a useful result before a large framework exists.

**Exact correspondence services:** a branch decomposition with objective offsets and witness reconstruction; a finite boundary join; an affine compatibility solver; a small polynomial-certificate checker and certificate rewrite. Each exposes an immediately understandable consumer.

**Structured analysis with the right object:** minimax barriers on a declared local-search graph; sound finite-domain propagation with explicit unknown/global-witness distinctions; a supplied algebraic chain reduction checked against a small direct homology calculation. These preserve the original interest in deeper mathematical structure while avoiding a universal-obstruction claim.

**Finite controller construction:** a typed plan grammar, exact subject-bound metrics, prior-preserving sampling, and paired interventions measured in original task outcomes. Reuse the owner's clean-room constraint in that chosen experiment. Library learning and broader strategies can be added when a baseline actually consumes the resulting components.

No numerical speedup, memory advantage or downstream search improvement is established by this increment's reference controls. The next experimental question is **whether the acquired mathematical relationship changes the receiving algorithm's useful work enough to pay for itself**.

## 52.2 Promising specialized kernels, not immediate compiler dependencies

Genuine Koszul/Tor/Ext computation, algebraic Morse cancellation, lattice-valued sheaf methods, explicit Morita/derived transport and actual cluster-seed computation remain viable mathematical-library research. They are not dismissed merely because the historical claims were extravagant. Their first consumer and representation should be named before implementing a general engine.

A kernel can be successful even if its scope is narrow: one certified algebra presentation, one bounded complex or one module class. It may later inform the catalog or an SRE recognition rule. Its small success should not be relabeled as a general proof that TSP, compilation or arbitrary synthesis is tractable.

Analog/nonbinary realization, self-modifying research services and human-assisted witness interfaces are further from a selected deployment. Preserve their contracts and source-recovery leads, not the old timelines and promised percentages.

## 52.3 Near-term specification implications: capture the distinctions, not new gates

The conversations reinforce several existing architectural distinctions: interpretation versus realization; complete mathematical relation versus executable mode; semantic identity versus physical layout; compile-time code sharing versus dynamic occurrence; and declared law versus admitted evidence. The meaningful addition is often a **positive constructive route** within those distinctions, especially derived datatype models and cheap exact correspondence objects.

The live compiler's current CM accounting, EA/UL sequence, byte limits, typestates and accepted repair subjects are not changed here. No new source syntax, runtime value ABI, CSE permission, solver, dynamic dictionary, trusted proof format or persistence backend is selected. Historical instructions to delete binders, remove affine obligations, leak all memory, or panic on unsupported dynamic recursion do not become current work items.

If a future specification revision adopts one of the proposed capabilities, it should specify its own formation, meaning, realization, evidence and consumer scope. Until then these records provide design material and experiments, not an implicit implementation mandate.

# 53. Primary-theory checks and literature scope

These are **selective external checks performed for this increment on 2026-09-12**. The large source conversations' original literature tables are not accepted wholesale. A link's existence, a recent date, or a paper using the same noun does not validate the application claimed in the conversation. The following register gives the precise role of each source; the constructions in §50 also include direct arguments so their central meaning does not depend on a citation alone.

| Key | Primary source and locator | What is used here |
|---|---|---|
| RG-EXT-01 | Volkmar Welker, *Which properties of Stanley–Reisner rings and simplicial complexes are topological?* [author PDF](https://www.mathematik.uni-marburg.de/~welker/preprints/top_survey.pdf), Theorems 3.1 and 6.2; PDF pp.7 and17 inspected as page images | Quotient-ring Hochster shift, Reisner criterion and CM link inheritance—not optimization safety |
| RG-EXT-02 | Aldo Conca, Emanuela De Negri and Maria Evelina Rossi, *Koszul algebras and their syzygies*, [arXiv:1310.2496v2](https://arxiv.org/html/1310.2496v2); Aldo Conca, [*Koszul algebras and Gröbner bases of quadrics*, arXiv:0903.2397](https://arxiv.org/abs/0903.2397) | Graded meaning of linear resolutions and the quadratic Gröbner/Koszul implication; not an O(n) algorithm for arbitrary topology or TSP |
| RG-EXT-03 | Emil Sköldberg, *Algebraic Morse theory and homological perturbation theory*, [arXiv:1311.5803v1](https://arxiv.org/html/1311.5803v1), definitions and Theorems1–2 | Actual contraction/matching framework and filtered perturbation hypotheses. The manuscript's arXiv identity is used rather than inferring history from a rendered date |
| RG-EXT-04 | Joshua A. Grochow and Toniann Pitassi, *Circuit Complexity, Proof Complexity and Polynomial Identity Testing*, [arXiv:1404.3820v1](https://arxiv.org/html/1404.3820v1), §1.6 | Coefficient certificates as a coset of a syzygy module. Certificate simplification for a Loom consumer is a proposed application, not a demonstrated result of this increment |
| RG-EXT-05 | Robert Ghrist and Hans Riess, *Cellular Sheaves of Lattices and the Tarski Laplacian*, [arXiv:2007.04099](https://arxiv.org/html/2007.04099), §§3.2–3.4 | A real lattice-valued alternative and the stated fixed-point/DCC finite-flow hypotheses; not a global concrete witness theorem for arbitrary domain propagation |
| RG-EXT-06 | Jakob Hansen and Robert Ghrist, *Toward a Spectral Theory of Cellular Sheaves*, [arXiv:1808.01513](https://arxiv.org/html/1808.01513) | The actual linear-sheaf setting and operator context; not automatic validity of arbitrary nonlinear representation maps |
| RG-EXT-07 | Mehryar Mohri, *Semiring Frameworks and Algorithms for Shortest-Distance Problems*, [author PDF](https://cs.nyu.edu/~mohri/pub/jalc.pdf), algebraic foundations p.3 inspected as a page image | General semiring path framework. The min-max/sublevel-connectivity equivalence in §50.2 is explicitly derived and finite-tested here |
| RG-EXT-08 | Christophe Andrieu, Anthony Lee and Sam Livingstone, *A general perspective on the Metropolis–Hastings kernel*, [arXiv:2012.14881](https://arxiv.org/abs/2012.14881) | Detailed balance as a construction/verification technique. The tiny rational kernel here is our direct construction, not an implementation of the paper's general framework |
| RG-EXT-09 | Kevin Ellis et al., *DreamCoder: Growing generalizable, interpretable knowledge with wake-sleep Bayesian program learning*, [arXiv:2006.08381](https://arxiv.org/abs/2006.08381) | Precedent for compositional library growth; its neural search component is not silently imported or claimed unnecessary for reproducing its results |
| RG-EXT-10 | Conal Elliott, *Compiling to categories*, PACMPL/ICFP2017, [DOI:10.1145/3110271](https://dl.acm.org/doi/10.1145/3110271), publisher/author-index abstract | Precedent for categorical interpretations of ordinary programs. Only the abstract-level technique is used; the author-page full fetch was unavailable, and this pass did not audit that compiler implementation |

No new survey of hardware products, current library versions, empirical speedups or proof-system integrations was performed. Those claims remain unestablished here. Historical Float code is retained as source evidence; the recovered designs use exact arithmetic or an explicitly selected approximation contract rather than replacing Loom's intended numeric foundation.

# 54. New reference controls and their actual evidence scope

The runnable file is `reference/regina_recovery_controls.py`. It uses standard-library Python and rational arithmetic where arithmetic identity matters. All acceptance checks use explicit exceptions rather than optimization-removable assertions. It was executed with ordinary Python, `-O` and `-OO`; all three executions produced byte-identical result JSON. Interpreter identity, commands and script digest are in `metadata/reference_execution.json`.

**Result:** 17 reference groups passed in each of three configurations. This is not “51 independent validations,” and these are not Loom executions, admitted compiler certificates, performance trials or proofs of the complete proposals.

| Group | Exact small question checked | Limit |
|---|---|---|
| decision_lattice | 64 triples for join/meet laws over acquired signed facts; explicit contradiction | Not every optimization state is this lattice |
| deletion_link | K4's3 tours, 37 faces;30 edge/degree weighted recurrence checks | Complete feasible family was supplied by enumeration |
| dual_branch_identities |20 complexes including void;120 dual/delete/link identities | Only the finite set identities, not homology inheritance |
| fiber_enumeration |3 valid emitted answers and correct count can omit a split through duplication | Not a full relational runtime |
| minimax_barriers |1,024 weighted four-state graphs;16,384 pair comparisons against threshold connectivity | Not an incomplete sampled landscape or solver performance claim |
| affine_gluing |Exact rank/augmented-rank compatibility and relational joins | Rational linear model, not nonlinear or integer feasibility |
| local_consistency |Odd XOR/disequality cycle reaches a nonempty-domain fixed point but has no witness | Ordinary arc consistency, not an implementation of Tarski sheaves |
| polynomial_certificates |49 exact affine perturbations, a zero syzygy and an invalid certificate | One univariate constraint tuple, not proof search |
| hochster_index |Two-isolated-vertex quotient-ring grading discriminator | Not a general homology/Betti implementation |
| chain_contraction |Actual interval differential and contraction coordinates | Not a general Morse matching or filtered persistence checker |
| reversible_controller |Rational kernel row/stationarity/detailed-balance checks | No mixing-time or controller-utility result |
| kernel_composition |Exact stochastic associativity and conditioning/renormalization distinction | No neural or optimal-transport implementation |
| fca_and_credit |Finite table implication versus held-out counterexample; complementary coalition game | Neither universal reliability nor causal inference |
| functor_and_effects |45 finite value-level composition checks and separate effect traces | Not a generic derivation proof or runtime fusion acceptance |
| syntax_abi_and_cache |Association, product shape, same-code/different-input and eager-failure distinctions | Miniature semantic controls, not parser/backend tests |
| nongreedy_partial_tour |Local validity versus sparse completion; finite decision rank | No completeness theorem for arbitrary generation/backtracking |
| morita_corner |49 coordinate matrix-unit reconstructions | Illustration, not a proof of arbitrary module equivalence |

The general arguments in §50 are stated separately from the experiments. A successful finite test can expose indexing or construction mistakes and discriminate claims; it does not replace an applicable proof or a real implementation comparison.

# 55. Predecessor preservation, source recovery targets and delivery

## 55.1 What changed

Draft8 updates the version frontmatter and reading entry point, preserves Draft7's entire historical body beginning at `## 0. Authority boundary`, and appends §§48–55 plus RC-406–RC-454. The earlier 405 records, including RC-060–RC-072's table-only entries, remain byte-preserved in that body. Earlier claims of queued sources or prior experimental status retain their historical scope; §48 provides the new disposition.

The accompanying preservation record gives the predecessor full-file hash, preserved-body hash and lengths. The review bundle includes the exact predecessor, three source conversations, this standalone increment, the complete Draft8 ledger, structured source/record metadata, and the new reference source/results. Its payload manifest binds the delivered files; it is not an adoption or compiler-conformance manifest.

## 55.2 Recovery leads retained without an implementation claim

The exact conversations mention files such as `hypothesis.rs`, `harmonic.rs`, `controller`, `cohen_macaulay`, `sheaf`, `stanley_reisner`, `koszul`, `spectral_sequence`, `meta_programming/programmer.rs`, `runtime_value.rs`, historical categorical backends and ATLAS emitters. Preserve these as names to compare against actual recovered snapshots. A pseudocode block or claimed completion ratio does not prove the corresponding file existed with that content; absence from today's tree does not prove it never existed.

If later code recovery is selected, compare the exact mathematical/operational contract with the recovered body. A useful prototype can survive even when its API, performance claim or conceptual label must change. Do not treat names such as `compute_tropical_homology` as implementations of the mathematical bridge merely because a function is declared.

## 55.3 The stopping point

This increment captures the viable mechanisms, corrected premises, concrete constructions and selected discriminators. It does not restart the historical Phase31–41 programme, adopt the old implementation sequence, change the current R1/CM/EA/UL work, or authorize another general architecture rewrite.

The strongest retained direction is **mathematical relationship production**: a method supplies a precise relationship that another computation can use. Sometimes that relationship is a local witness, sometimes a branch decomposition, sometimes a checked algebraic reduction, and sometimes only an empirically useful selection signal. Keeping those outputs distinct makes the original ambition more constructive rather than less ambitious.


---

## 56. Lean-transpiler and memory-management recovery: source and authority boundary

### 56.1 Scope and principal reconstruction

This increment continues the open-minded recovery method used in Draft8. Its inputs are three historical conversations and one supplied research report. **MM means memory management here**, as in the supplied allocation/lifetime/RC material. The principal focus is the Lean transpiler: what its actual embedded code preserves, what its proposals intended, and how a sound, useful import boundary can be reconstructed without implementing all of Lean inside Loom.

The strongest recoverable architecture is not “transpile all mathematics into plausible Loom text.” It is **preserve the mathematical subject, establish a selected interpretation, and separately establish the executable resource contract**. That makes a rich mathematical archive useful even when only a small native language fragment is executable. It also lets the memory model learn from Lean without inheriting Lean’s runtime ABI, ownership policy or proof assumptions silently.

The 48 appended records are RC-455–RC-502. They strengthen earlier Lean leads, especially RC-083, RC-112, RC-203 and RC-350, rather than claiming those ideas were previously absent. RC-139 and the recent recipe/observation records remain important MM cross-references. Earlier statuses are retained as historical text; the appended judgment is the reassessment.

This is a recovery and proposed-design artifact. It is **not a live compiler audit, a Lean proof, a verified transpiler, an implemented memory manager, a specification adoption, or permission to reopen a frozen gate**. A report inside a conversation that a test passed remains a historical report unless its actual executable subject and receipt are available. The current compiler’s separately adopted semantic/physical boundaries continue to govern.

### 56.2 Sources and reading coverage

| Key | Uploaded source | Recovery emphasis |
|---|---|---|
| LM-S1 | `Language Spec and Codebase Exchange(1).md` | Lean importer planning, discovery of fake export fixtures, two embedded parser generations, proof/instance/phantom handling, recursion-family sketch, linker/runtime code |
| LM-S2 | `Loom Compiler Code Review.md` | Namespaces, universes, instance registration/directory, later parser/generator implementation, semantic testing request and native integration |
| LM-S3 | `Loom Spec_ Ready For Code(1).md` | Inference and specialization evolution, constructor representation, allocation, drop, escaping closures and the move-versus-RC mistake |
| LM-S4 | `Weaving Memory_ A Provably Correct Approach for the Loom Language(1).md` | Hybrid ownership/regions/sharing thesis; overclaims about GC, linearity, zero cost and global optimality |

All four original files are preserved in the bundle. Source ranges below use their byte-backed Markdown’s **physical lines**. Several lines contain entire multi-file code drops; `source-locators.json` provides literal-symbol offsets inside those original bytes. Reformatted working views are not substituted for the originals.

The conversations were read by their chronological design exchanges and targeted embedded implementations. The large backend listings were inspected for the recovered issues relevant to this task; this is **not** a line-by-line acceptance review of every bundled legacy Rust module. In particular, no present repository comparison was performed and no historical module is declared currently installed.

LM-S1’s arc matters. It first presents invented export records; later it notices their mismatch with an actual exporter format; then it supplies a substantially more structured indexed parser. That is real conceptual progress. Nevertheless, the later parser still discards meaning in specific places. LM-S2 then adds model-directory and mutual-group information but continues using some string-based reconstruction and empty method-map scaffolding. The later reviewers’ praise does not settle those defects.

LM-S3 also shows progress rather than one uniformly wrong design: the initial in-place constructor pass becomes contextual inference and finally specialization by cloning. The useful endpoint is stronger than the literal sketch: complete substitution/context keys, scoped unknowns, transactional recursion and delayed physical layout.

LM-S4 is treated as a supplied research proposal. Its cited mix of forums and explanatory sources is not adopted as verification; selected claims were checked against the primary sources in §62.

### 56.3 Reading map

Read §58 for the reconstructed Lean import architecture; §59 for concrete positive constructions; §60 for the MM consequences; §61 for a bounded experimental sequence and placement in existing lanes. §57 is the detailed recovery register. §62 gives external sources and exactly what was checked. §63 gives executable-control limits and documentary preservation.

## 57. Recovered and strengthened records

The labels in this section are editorial recovery dispositions, not compiler capability or authorization states. RECOVER-INTERFACE identifies a useful boundary; RECOVER-CONSTRUCTION a concrete mechanism; RECOVER-PRINCIPLE a general design constraint; RECOVER-EXPERIMENT or RECOVER-HYPOTHESIS a proposed investigation; HISTORICAL-POINTER a source-recovery lead; RECOVER-NEGATIVE a discriminating counterexample. None by itself supplies implementation evidence. Proposed experiments are future work except where §63 explicitly identifies an executed miniature control.

### RC-455 — Versioned authentic exports, rather than a universal “Lean export” parser

**Historical source:** LM-S1:L278, L473–566; LM-S2:L7 and L505; exporter investigation and RealExportParser.

**Historical claim or mechanism.** The early fixtures were invented human-readable declarations, and the later correction still prescribed an assumed lean --export command. A version string was retained without a complete compatibility decision. The discovery of the fixture mismatch is valuable historical evidence, not proof that every later indexed example was authentic.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Select an exporter/Lean/environment/format tuple and retain its inputs and authentic outputs. Keep an explicit adapter for each recovered format actually needed. Current web research observes the separate lean4export tool and NDJSON 3.1.0; that observation does not automatically retire the historical 2.0.0 lane or select a Loom toolchain. A generated artifact and a hand-written parser unit fixture have different provenance, and both can be useful.

**Proposed discriminating experiment.** Generate a pinned small declaration closure; record executable, module roots, options and output. Reject an unselected format version. Retain a deliberately malformed hand-written fixture without calling it producer evidence.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E01, LM-E02, LM-E03 (scopes and limits in §62).

### RC-456 — A faithful imported term graph before native Loom projection

**Historical source:** LM-S1:L278, L375, L566; LM-S2:L13–72 and L505.

**Historical claim or mechanism.** The proposed .loom emitter was made the canonical mathematical source, even while reconstructed terms were converted back to strings and interpreted heuristically.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE / INTERFACE. Keep an exact imported kernel-language graph and raw source archive; derive a separately checked Loom semantic projection for a selected fragment. Human-readable .loom can be an inspection view or an independently checked ordinary library source, not an unverified semantic bottleneck. “Normalized IR” should mean a specified data schema unless actual reduction is explicitly selected; fully normalizing every proof or definition is neither implied nor free. These are responsibilities, not a demand for three new compiler IRs.

**Proposed discriminating experiment.** Roundtrip the selected wire schema without losing meaning-bearing fields. Then mutate a projection while leaving the import unchanged: wire roundtrip may pass, but correspondence must fail.

**Earlier ledger connections:** RC-083, RC-112, RC-203.

**Primary-source checks:** LM-E02, LM-E04 (scopes and limits in §62).

### RC-457 — Universe arguments belong to each constant occurrence

**Historical source:** LM-S1:L566 and LM-S2:L505: Expr::Const, parse_expr_const, reconstruct_universe, to_loom_syntax; LM-S2:L100–106.

**Historical claim or mechanism.** Const(name) drops level applications; Type u is flattened or all Sort nodes are rendered as Type. The IMax comment also gives the wrong positive-second-argument formula.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve universe expressions and each occurrence’s complete substitution, even when the selected Loom surface exposes none of them. Distinguish Sort 0 from Type 0 and a universe parameter from a theory Sort. Executable specialization may erase universe information only after its effect on the selected meaning is bound. An unsupported universe profile must remain unsupported rather than be silently collapsed to level zero.

**Proposed discriminating experiment.** Two occurrences of one constant at different universe substitutions must remain distinguishable before justified specialization. Exercise imax(5,0)=0 and imax(1,4)=4. Test unknown level references and omitted substitution arguments.

**Earlier ledger connections:** RC-372.

**Primary-source checks:** LM-E02, LM-E05 (scopes and limits in §62).

### RC-458 — Binder-aware dependent terms, with display names kept nonauthoritative

**Historical source:** LM-S1:L566; LM-S2:L505: LoomType::Arrow/Var and to_loom_syntax.

**Historical claim or mechanism.** The reconstruction retains some binder data but printing drops the binder from dependent Pi expressions; free variables may be rendered as plausible placeholder names.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve binding structure and the dependent codomain, with capture-avoiding substitution. Alpha-renaming display names must not change the selected term, while changing a de Bruijn reference must. A shared open expression can be legal under one binder context and not another; validate occurrence scope instead of globally banning open subterms in an expression table. Ordinary arrows are a verified nondependent special case, not the default replacement for Pi.

**Proposed discriminating experiment.** Rename a binder without changing references; preserve canonical meaning. Change Var(0) to an outer Var(1), remove its binder, or substitute beneath a lambda; require the appropriate distinct result or rejection.

**Earlier ledger connections:** RC-372, RC-454.

**Primary-source checks:** LM-E02, LM-E05 (scopes and limits in §62).

### RC-459 — A projection must retain the actual model or value being projected

**Historical source:** LM-S1:L566 and LM-S2:L505: LoomType::Proj and its to_loom_syntax arm.

**Historical claim or mechanism.** The stored projection includes struct_expr, but the emitter prints only structure-name and field ordinal. This discards the receiver, so two distinct implementations can collapse to the same output.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Bind a field projection to the exact selected receiver expression, structure identity, field position and applicable substitutions. Display can abbreviate that structure only without becoming the semantic identity. This is especially consequential for algebra imports: two models over Bool may choose different operations or units. No operation index can recover a receiver that was already discarded.

**Proposed discriminating experiment.** Project the unit from Boolean conjunction and disjunction monoids. The same structure/field label has different receiver-dependent values. A lossy emitter should be rejected by the translation checker.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E02 (scopes and limits in §62).

### RC-460 — Constructor telescopes separate parameters, indices, proofs and payload

**Historical source:** LM-S1:L566; LM-S2:L505: extract_fields_from_arrow and extract_fields_from_arrow_with_translation.

**Historical claim or mechanism.** The later structured path still turns every Pi input into a field and then passes its pretty string through the old type translator. Explicit num_params/num_indices information is not enough if the generator ignores its role.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Interpret the complete constructor telescope against its parent declaration. Instantiate uniform parameters, preserve index equations and dependent relationships, and separately determine computational relevance. Implicit syntax is not a synonym for erased data; explicit syntax is not proof of runtime relevance. Only a selected runtime realization chooses payload fields and layout. This keeps constructor meaning independent of a particular Lean or Loom heap layout.

**Proposed discriminating experiment.** Use a parametric List constructor, a length-indexed vector constructor and a proof-bearing subtype. Check semantic binder classification independently of payload-field classification; reject a missing constructor instead of silently emitting a smaller AVS.

**Earlier ledger connections:** RC-372, RC-483.

**Primary-source checks:** LM-E02, LM-E06 (scopes and limits in §62).

### RC-461 — Mutual declarations as atomic groups, not a blanket DAG prohibition

**Historical source:** LM-S1:L278 and L566; LM-S2:L7 and L505: inductive-group information and graph construction.

**Historical claim or mechanism.** One plan forbids all graph cycles while also proposing mutual inductives. Another reserves placeholders without defining which partially constructed groups may escape.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Distinguish recursive declaration groups from proof-dependency cycles and runtime reference cycles. Reserve local identities for the declared group, validate the complete group and external dependencies, and publish it atomically. Condense the group graph only where the selected dependency relation warrants it. Kernel acceptance of an inductive group and executable support for its eliminator remain separate questions.

**Proposed discriminating experiment.** Import a two-member mutual group successfully; omit one constructor or corrupt one member’s universe and ensure neither member is published as accepted. A separate cyclic proof justification must not acquire authority from the inductive-group mechanism.

**Earlier ledger connections:** RC-083, RC-139.

**Primary-source checks:** LM-E02, LM-E03 (scopes and limits in §62).

### RC-462 — Declaration kind, opacity, reducibility and safety are independent facts

**Historical source:** LM-S2:L7, L108–142 and L505; LM-S1:L566 declaration variants.

**Historical claim or mechanism.** The plan maps reducibility hint letters into operation/law/axiom classifications and suggests skipping partial or unsafe forms as though one hints field expresses all of these properties.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Retain declaration kind, body availability, reduction policy, safety classification and trust assumptions separately. A theorem with an opaque proof still has a proof; an opaque computational definition is not thereby an axiom. A safe mathematical declaration need not have an executable realization in Loom. Keep unsupported data archived and unadmitted rather than coercing it into another declaration kind.

**Proposed discriminating experiment.** Use a definition, opaque definition, theorem and axiom with similar-looking types. Changing only one status must not silently change the others. Require a separate selected route for partial/unsafe runtime use.

**Earlier ledger connections:** RC-083, RC-203.

**Primary-source checks:** LM-E02, LM-E07 (scopes and limits in §62).

### RC-463 — Instance registration is not inferred from spelling or class inhabitation

**Historical source:** LM-S2:L79–142, L505 and L507–559: is_instance and final advice.

**Historical claim or mechanism.** The code tries inst-name patterns first, then type shape; later advice treats a class-typed definition as sufficient proof of instance registration. Neither establishes Lean’s actual registration and scope.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Export registration and relevant elaboration metadata in a sidecar when reproducing source-level search is a selected goal. Otherwise consume the already selected instance term in elaborated expressions and avoid reproducing search at all. A class inhabitant can be a useful explicit model without being registered for implicit resolution. Heuristics can propose candidates for review, not grant registration.

**Proposed discriminating experiment.** A registered non-inst-named definition, an inst-prefixed ordinary Nat definition, and an unregistered class inhabitant must be distinguished. Test a local instance overriding a global candidate without globally publishing it.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E08, LM-E09 (scopes and limits in §62).

### RC-464 — A model directory preserves alternatives; resolution selects one meaning

**Historical source:** LM-S2:L7 and L505: InstanceDirectory::add/find.

**Historical claim or mechanism.** The dictionary maps (Contract,Carrier) to one name; adding another candidate overwrites the first. Sorting final output does not repair this insertion-order-dependent semantic loss.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Index candidates by exact class application and witness identity; retain all admissible alternatives. Selection is a separate operation with explicit context, policy, substitutions and ambiguity behavior. Bind the selected witness in downstream artifacts. A discovery index may be incomplete, but must not claim completeness or unique implicit resolution from its current contents.

**Proposed discriminating experiment.** Insert additive and multiplicative models in opposite orders; candidate content remains the same. Explicit requests choose their named witness. An ambiguous implicit request must follow the selected Loom contract, not HashMap last-writer behavior.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E08, LM-E09 (scopes and limits in §62).

### RC-465 — Extract model members by receiver-bound projection and checked reduction

**Historical source:** LM-S2:L505: generate_impl and empty implementations; existing RC-203/RC-350 exporter recovery.

**Historical claim or mechanism.** The recovered directory can name a model while leaving its member map empty. Earlier recorded recovery contains the more promising projection/WHNF approach, but these conversations do not demonstrate its later completion.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION / HISTORICAL-POINTER. For each selected structure field, construct its projection from the exact witness and instantiate its full telescope. Bounded reduction may expose a constant implementation, a lambda, an inherited substructure or a residual expression. Preserve that result’s full term and type; do not require every implementation to reduce to a global function name. Bind inherited field origins explicitly.

**Proposed discriminating experiment.** Check direct fields, inherited fields, wrapper instances, parameterized models and a method remaining as a lambda. Missing or incompatible fields block model realization; the directory entry alone never supplies the method.

**Earlier ledger connections:** RC-203, RC-350.

**Primary-source checks:** LM-E02, LM-E08 (scopes and limits in §62).

### RC-466 — Operation names are useful search vocabulary, not universal identities

**Historical source:** LM-S2:L24–32, L85–98 and L133–142.

**Historical claim or mechanism.** The claim that add is one universal concept makes short spelling stand in for meaning. It also confuses search across candidates with resolving a source use.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Preserve exact declaration identity and selected model/operation application. Retain simple-name and structural indexes as optional discovery interfaces. The positive ambition survives: a navigator can search many mathematically related operations, but its result includes the relationship and selected interpretation rather than asserting that same-spelled operations are interchangeable.

**Proposed discriminating experiment.** Two add operations with identical signatures but different behavior remain distinct. A namespace rename can alter presentation without authorizing a semantic merge. A user can still find both through the short-name index.

**Earlier ledger connections:** RC-203, RC-399.

**Primary-source checks:** LM-E09, LM-E10 (scopes and limits in §62).

### RC-467 — Module provenance, namespaces, visibility and filesystem placement remain distinct

**Historical source:** LM-S2:L46–54, L85–98, L124–142; LM-S1:L278.

**Historical claim or mechanism.** The plan alternates between deriving namespaces from paths and deriving paths from names, assumes all declarations are public, and treats a hierarchical module path as a declaration name.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Store original module/environment provenance and exact hierarchical names independently from output packaging. File grouping is a replaceable view. Preserve source visibility metadata only to the extent the selected source-reproduction interface promises it; raw kernel declarations used as explicit mathematical inputs need not mimic every open command. No private helper is automatically a public Loom API.

**Proposed discriminating experiment.** Move a declaration to another emitted file without changing its exact import identity. Keep same-named declarations from different namespaces distinct. Test private/generated names and case-folding collisions in the host filesystem.

**Earlier ledger connections:** RC-399.

**Primary-source checks:** LM-E10 (scopes and limits in §62).

### RC-468 — Proof-term retention and dependency indexes are complementary products

**Historical source:** LM-S1:L312–340 and L375/L566; LM-S2:L108–122.

**Historical claim or mechanism.** Proof terms are dismissed as unreadable and theorem-only dependency comments are proposed as the entire useful proof record. Runtime irrelevance is confused with archival uselessness.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Preserve exact proof terms or recoverable references under their environment and checking policy, while deriving compact dependency indexes for browsing, scheduling and diagnostics. Exclude neither instance proof fields nor computational dependencies just because they are less readable. Human source/tactic text can be an optional provenance view; it generally cannot be reconstructed from an elaborated term.

**Proposed discriminating experiment.** Change a theorem’s body while retaining its name/dependency list. The exact proof subject changes, even if a reviewed policy later admits both proofs of the same statement. Demonstrate retrieval after proof-body eviction without treating a missing body as a newly checked proof.

**Earlier ledger connections:** RC-083, RC-350.

**Primary-source checks:** LM-E06, LM-E11 (scopes and limits in §62).

### RC-469 — A selected semantic correspondence checker is the useful recovery of loom-diff

**Historical source:** LM-S1:L346–371: the owner requests formal diff/equivalence; proposed deferral to Week 10.

**Historical claim or mechanism.** The response claims golden files give roughly 80% semantic confidence and postpones semantic comparison until broad translation is complete. No basis for that confidence percentage is supplied.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Start with an independently specified source-to-target meaning relation for the selected supported fragment. Compare exact operators, binders, domains and assumptions, then check the applicable preservation argument. A structural diff is a discriminator, not a universal semantic-equivalence decision procedure. A reversible serializer can validate fidelity without proving that either side denotes the intended theorem.

**Proposed discriminating experiment.** Translate a small Boolean law correctly, then change its selected operator or unit while retaining all names and parseable syntax. The semantic correspondence check must reject the mutation even if both sides parse and the source proof is valid.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E11, LM-E12 (scopes and limits in §62).

### RC-470 — Logical statements, Boolean decisions and temporal claims need separate bridges

**Historical source:** LM-S1:L278, L375 and L566: translate_proposition and generated law syntax; LM-S2:L34–44.

**Historical claim or mechanism.** Wrapping every proposition in □ and replacing numeric equality by ⇔ does not preserve logical meaning. Parsing such a law establishes neither its typing nor proof.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Translate logical constructors against an explicitly selected logic interpretation. Keep equality on a carrier, equivalence of propositions, executable Boolean predicates and trace-temporal modalities distinct. A theorem can justify pointwise invariance on a trace only after specifying the state interpretation and the quantification/definedness conditions; the box is not supplied by theoremhood alone.

**Proposed discriminating experiment.** Keep a numerical equality and a proposition equivalence distinct; reject an unbound variable hidden by pretty output. A correct pointwise Boolean invariant over an explicit finite trace is a separate positive example, not a general temporal import rule.

**Earlier ledger connections:** RC-372, RC-454.

**Primary-source checks:** LM-E06, LM-E07 (scopes and limits in §62).

### RC-471 — A trusted mathematical import can precede executable translation

**Historical source:** LM-S1:L278–342; LM-S2:L13–72 and L108–142.

**Historical claim or mechanism.** The original plan makes complete mathlib import a prerequisite for ordinary compiler progress, while discarding unsupported logic to meet a percentage target.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Preserve rich mathematics in a separately interpreted, pinned archive even when native Loom can consume only a bounded theory fragment. Admit useful statements through the existing selected bridge and keep their scope explicit. Alternatives include a checked embedded fragment, independently checked external evidence, or retained opaque research material. None requires the ordinary compiler to call Lean live or implement all dependent syntax first.

**Proposed discriminating experiment.** Import a rich declaration for inspection without making it executable. Admit one finite algebraic interpretation with exact evidence and use it in two ordinary clients. Reject an attempt to promote an unsupported dependency through the inspection interface.

**Earlier ledger connections:** RC-083, RC-112, RC-350.

**Primary-source checks:** LM-E11, LM-E12 (scopes and limits in §62).

### RC-472 — Refinement representations recover a bounded part of dependent-type translation

**Historical source:** LM-S1:L278, L292–298, L375 and L566; LM-S2:L505: phantom laws.

**Historical claim or mechanism.** A name like Vec, Fin or Matrix automatically generates length/bound/dimension laws; a phantom marker is treated as sufficient proof of the invariant.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Define an explicit representation relation, for example ρ(n,xs) iff length(xs)=n. Constructors establish it and operations preserve or deliberately transform the index. A hidden proof field may be erasable after validation, but the invariant is not optional. An existentially hidden index can use a dependent package with explicit elimination. General Sigma families can require varying runtime shapes, so the List-plus-phantom example is not a universal encoding.

**Proposed discriminating experiment.** Check empty/cons/map/append against their exact index equations; reject a mismatched index. For a tagged family with fibers of different cardinality, require the payload to inhabit the selected fiber. See finite controls and §59.3.

**Earlier ledger connections:** RC-372, RC-454.

**Primary-source checks:** LM-E05, LM-E06, LM-E13 (scopes and limits in §62).

### RC-473 — Quotients can be exposed through invariant operations without universal canonicalization

**Historical source:** LM-S1:L278 and L566; LM-S2:L7 and L505: quotient handling/deferred imports.

**Historical claim or mechanism.** Quotients are treated mainly as a source of failures or as requiring all advanced dependent machinery. The supplied quotient parser representation is too weak to establish executable semantics.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Keep a quotient mathematical subject and expose only operations proved compatible with its equivalence relation. In selected decidable cases, canonical representatives give an executable model; otherwise use a setoid-style representation or retain nonexecutable mathematics. Different representative bytes need not mean unequal quotient values, and arbitrary representative inspection cannot be exported as a quotient operation.

**Proposed discriminating experiment.** Use parity classes over a finite integer sample. Parity is well-defined on classes; raw representative order against a fixed threshold is not. A canonical finite model is a positive control, not proof of a generic quotient normalizer.

**Earlier ledger connections:** RC-112, RC-372.

**Primary-source checks:** LM-E13 (scopes and limits in §62).

### RC-474 — Erasure distinguishes proof irrelevance from computationally relevant evidence

**Historical source:** LM-S1:L566; LM-S2:L108–122 and L505; LM-S4:L53–57.

**Historical claim or mechanism.** Proofs are globally called ignorable; some typeclass values and implicit binders are treated as if they were merely proof metadata.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Determine relevance from the selected semantics, not spelling, binder visibility or the word evidence. The tag of a decision object can direct execution even when its attached proof erases. An algebra model can contain executable methods. Preserve the exact selected method/index relationship through erasure, then separately validate Loom usage and failure obligations. Lean natural/integer semantics also must not silently become checked i64 behavior.

**Proposed discriminating experiment.** Keep both outcomes of a decision object after removing its proof payload. Compare total integer associativity with checked-i64 ordered outcomes at the overflow boundary. Two proofs of the same meaning may share a specialization; two selected meanings may not.

**Earlier ledger connections:** RC-139, RC-372.

**Primary-source checks:** LM-E06, LM-E08, LM-E14 (scopes and limits in §62).

### RC-475 — Best-effort import has a dependency-closed admission boundary

**Historical source:** LM-S1:L278; LM-S2:L55–72 and L129–142.

**Historical claim or mechanism.** Continue-on-error is paired with a percentage-success criterion, without defining whether declarations depending on failed items remain usable.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Continue collecting independent records and diagnostic information, but compute admission from local validation plus the required dependency closure. An unavailable constructor, universe, model or proof assumption blocks its relying declaration. Quarantined content remains useful for recovery and future adapters. Keep failures, unsupported fragments and incomplete attempts distinct; no dummy declaration fills a semantic hole.

**Proposed discriminating experiment.** A valid independent component publishes while a root depending on a missing declaration stays unadmitted. Repairing that dependency can later enable the root through fresh closure validation. Partial mutual groups must not publish.

**Earlier ledger connections:** RC-083.

**Primary-source checks:** LM-E02, LM-E11 (scopes and limits in §62).

### RC-476 — Measure preserved useful declarations rather than file-count success

**Historical source:** LM-S1:L278, L346 and L566; LM-S2:L7, L50–62 and L133–142.

**Historical claim or mechanism.** Targets such as 50,000 files, 35,000 instances and 80% successful transpilation are treated as correctness or planning facts without a pinned corpus census.

**Grounded reconstruction and disposition.** RECOVER-EXPERIMENT. Count requested declarations, decoded records, validated source declarations, semantically projected declarations and actually admitted consumers separately. Bind denominators to a selected dependency closure and record repeated/generated aliases. Report reasons for unsupported cases. A small successfully reused theory relationship is a more informative milestone than many parseable empty impl blocks.

**Proposed discriminating experiment.** Compare a corpus producing many inspection records but no executable method with one producing a small complete model used by two clients. The report must not rank them as the same support claim. No historical count is promoted to a current mathlib statistic.

**Earlier ledger connections:** RC-083, RC-350.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-477 — Incremental import reuses immutable subjects, not mutable truth

**Historical source:** LM-S2:L64–72; LM-S1:L278 live updates/handshake proposals.

**Historical claim or mechanism.** An API accepting changed files and an existing graph is treated as sufficient preparation for incremental mathematics. Files alone omit selected instance and assumption dependencies.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Preserve immutable imported subjects; let a session select exact versions and admitted evidence. Track dependencies used by each result, including resolution-policy/candidate-set dependencies where implicit selection was involved. Changed source may invalidate applicability without falsifying a theorem about the previous source. First reuse complete module/closure summaries; a universal incremental engine is not required.

**Proposed discriminating experiment.** Reuse a theorem after changing an unrelated emitted filename; reject reuse after changing its actual selected operator. Adding a competing implicit model can affect selection without modifying either model’s own mathematics.

**Earlier ledger connections:** RC-399, RC-454.

**Primary-source checks:** LM-E09, LM-E11 (scopes and limits in §62).

### RC-478 — The two-stage .loom workflow is an inspection and restartability feature

**Historical source:** LM-S2:L13–22 and L64–72; LM-S1:L278 pipeline.

**Historical claim or mechanism.** Separation of transpilation from graph building is useful, but re-parsing display-oriented .loom is declared uniquely necessary and canonical before semantic fidelity is established.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve the restartable stage boundary while allowing a checked structured package as the authoritative input. A .loom library can be generated and passed through the ordinary source pipeline when that projection is complete; otherwise provide a readable projection with exact backlinks. Do not maintain an independently editable duplicate definition of the same imported law.

**Proposed discriminating experiment.** Rebuild the graph from a retained semantic package without re-running Lean. Editing only the readable view cannot silently amend imported authority. A fully selected .loom projection must survive ordinary binding and evidence admission.

**Earlier ledger connections:** RC-112, RC-399.

**Primary-source checks:** LM-E01, LM-E02 (scopes and limits in §62).

### RC-479 — Shared expression DAGs reduce archive expansion but need contextual caches

**Historical source:** LM-S1:L566 and LM-S2:L505: reconstruct_type_impl recursively produces Box trees.

**Historical claim or mechanism.** Indexed sharing is expanded back into nested boxed trees; a later naive memoization by expression ID alone could reuse a context-dependent name interpretation.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Retain immutable DAG references and perform context-sensitive operations with appropriate environment/substitution keys. Structural decoding can share an open term; scope checking and semantic normalization depend on the use context. Bound recursion, node count, normalization work and retained bytes independently. Do not infer that compact DAG storage makes every occurrence-sensitive computation cheap.

**Proposed discriminating experiment.** For T₀=leaf and Tₙ₊₁=pair(Tₙ,Tₙ), retain n+1 nodes while distinguishing the 2^(n+1)-1 unfolded occurrences. Reuse Var(0) under two contexts without confusing their binders. Exercise cyclic malformed table references.

**Earlier ledger connections:** RC-112, RC-372.

**Primary-source checks:** LM-E02, LM-E03 (scopes and limits in §62).

### RC-480 — Proof storage has its own lifetime and retrieval obligations

**Historical source:** LM-S1:L312–340; LM-S2:L108–122; LM-S4:L19–35.

**Historical claim or mechanism.** The only choices offered for large proof bodies are comments, immediate retention, or discard. This misses the distinction between immutable evidence content and hot working memory.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Keep small semantic claims, source bindings and admission records available to the consumer while storing large proof bodies as immutable recoverable content. Eviction is a storage act, not proof invalidation; rechecking requires the body and its dependencies or the applicable retained-evidence policy. Borrowed views into an archive must keep their backing alive. This applies to importer memory before any runtime MM redesign.

**Proposed discriminating experiment.** Evict a proof body after recording a checked subject. A permitted retained claim stays applicable; a request requiring rechecking either reacquires exact content or remains unestablished. A session must not retain a dangling view into unmapped storage.

**Earlier ledger connections:** RC-083, RC-139.

**Primary-source checks:** LM-E11 (scopes and limits in §62).

### RC-481 — Recover the actual transpiler inventory and test provenance without inventing completeness

**Historical source:** LM-S1:L375/L566; LM-S2:L505; embedded file inventories and test_real_export.

**Historical claim or mechanism.** Large code drops contain real module bodies, placeholders and tests, while responses call them complete. Several so-called real export tests are still literal hand-written strings; a file path alone does not identify exporter provenance.

**Grounded reconstruction and disposition.** HISTORICAL-POINTER / RECOVER-NEGATIVE. Preserve the named parser/generator/emitter/instance-directory/test modules as recovery evidence. Record which bodies are present and which reported runs are only narrative. Distinguish an authentic imported corpus fixture, a hand-written unit vector, a parser smoke test and a semantic consumer test. None establishes current code availability or whole mathlib conformance.

**Proposed discriminating experiment.** Use the source locator register to recover the exact embedded symbol. Require a producer-bound sample for exporter integration while retaining hand-written malformed inputs as legitimate unit tests. Do not overwrite old fixtures to make provenance look stronger.

**Earlier ledger connections:** RC-083, RC-203, RC-350.

**Primary-source checks:** LM-E01 (scopes and limits in §62).

### RC-482 — Match the intended theorem in a trusted context as well as checking its proof

**Historical source:** LM-S1:L346–371; LM-S2:L34–44; web validation update.

**Historical claim or mechanism.** Name/statement-string matching and successful proof checking can still certify a statement interpreted under unintended local notation, definitions or instances.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Bind the challenge or intended source statement in a trusted environment separately from an unreviewed producer. Match full elaborated statements and dependencies, then validate proofs and the Loom interpretation. Comparator-style tooling is a relevant current precedent, not a substitute for Loom’s own translation correspondence. Import/build tasks execute code and need an appropriate isolation boundary when producers are untrusted.

**Proposed discriminating experiment.** A proof of a same-spelled but redefined relation fails intended-statement matching. A valid proof using an unselected axiom is rejected by the chosen assumption policy. A correct Lean statement paired with a wrong Loom projection still fails the bridge.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E11, LM-E12 (scopes and limits in §62).

### RC-483 — Derive bounded structural maps from datatype descriptions, not names

**Historical source:** LM-S1:L89–224 and L375; LM-S2:L505 class-generation ambitions.

**Historical claim or mechanism.** The historical discussion assumes generic structure and recursion notation make map/fusion laws available automatically.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. For an admitted positive polynomial datatype description, synthesize its structural mapping and a derivation of the selected identity/composition laws. Keep handwritten maps as separately justified alternatives. Imported datatype parameters must be distinguished from indices and computational fields first. This extends the Draft8 constructive-functor recovery rather than installing a global functor axiom.

**Proposed discriminating experiment.** Derive map for Option and finite List structure and compare against the defined action. A candidate that reverses a list or drops an element must fail the selected identity law. Effectful or failing callbacks require the separate executable account.

**Earlier ledger connections:** RC-206, RC-394, RC-454.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-484 — Imported mathematics reaches MM through a separate executable resource contract

**Historical source:** LM-S1:L278/L566; LM-S2:L505; LM-S3:L568–768; LM-S4:L49–57.

**Historical claim or mechanism.** A preserved mathematical function or law is treated as if it already determines allocation, duplicability, callback invocation and cleanup for every Loom realization.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. A useful imported witness package binds mathematical meaning and exact selected operations; its executable realization additionally states input modes, capture usage, output ownership/borrow roots, possible failures and cleanup. Mathematical equality can ignore proof payloads while the program must preserve operational observations. A repeated mathematical variable is not automatically permission to duplicate an effectful evaluation or a linear resource.

**Proposed discriminating experiment.** Use the same mathematical collection function with a borrowed input, an owned result and an explicit callback protocol. Reject a realization that returns a reference into a destroyed region, duplicates an affine capture or changes ordered checked failure.

**Earlier ledger connections:** RC-139, RC-394, RC-449.

**Primary-source checks:** LM-E06, LM-E14, LM-E16 (scopes and limits in §62).

### RC-485 — Semantic ownership is invariant under physical allocation strategy

**Historical source:** LM-S3:L664–751: LifetimeVerifier changes moves to RcInc when AllocationStrategy::RC; LM-S4:L49–57.

**Historical claim or mechanism.** The storage plan decides whether a let-binding or call consumes a value. That makes source semantics depend on whether a compiler happened to choose RC.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Establish permitted use, transfer, borrowing, duplication and discharge before choosing stack/region/heap/RC realization. Physical sharing does not grant semantic duplication. A closure retaining a linear resource can use reference-counted backing internally without exposing multiple independently usable owners. Different approved storage realizations must implement the same selected source contract.

**Proposed discriminating experiment.** The same source move has identical semantic consumption under unique heap and RC-backed implementations. Attempting to clone a nonduplicable closure rejects under both, even when incrementing a hardware counter would be easy.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E16, LM-E17 (scopes and limits in §62).

### RC-486 — Retains follow ownership-token creation, not every let or argument

**Historical source:** LM-S3:L700–727 and L739–750.

**Historical claim or mechanism.** Every let alias and function argument causes rc_inc, and the increment may be inserted after publishing the new reference. Movement and borrowing are treated as copies.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Classify the selected operation as ownership transfer, borrow or permitted owner duplication. A transfer usually preserves physical count; a scoped borrow need not increment; a second owning handle requires the chosen retain operation before that new ownership escapes or can be consumed. State exact call-entry and failure behavior. Optimizations may elide physical updates only under their justified lifecycle relation.

**Proposed discriminating experiment.** Test move, borrow, authorized duplicate and rejected duplicate separately, with object-specific events. The positive one-allocation/one-increment/two-decrements trace is useful but not a universal expected trace for passing a closure.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E14, LM-E16, LM-E17 (scopes and limits in §62).

### RC-487 — An escaping closure needs surviving storage, not inherently reference counting

**Historical source:** LM-S3:L690–716; LM-S4:L53–55.

**Historical claim or mechanism.** The proposal hard-wires every escaping capturing closure to RC and every nonescaping capturing closure to an arena.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Treat escape/lifetime, ownership multiplicity and storage strategy as different analyses. A uniquely owned escaping closure can move a heap allocation; a nonescaping closure may use stack, caller-owned or region storage under the appropriate lifetime proof. RC is a useful selected shared-ownership implementation, not the definition of escape. Closures retain semantic capture and call guarantees independent of layout.

**Proposed discriminating experiment.** Return a uniquely owned capturing closure and consume it once without an artificial duplicate. Separately duplicate an admitted shared closure. A captured borrowed root that dies before the returned closure is used must reject or be promoted through an authorized construction.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E16, LM-E17 (scopes and limits in §62).

### RC-488 — Region reset and semantic finalization are separate operations

**Historical source:** LM-S4:L19–35; LM-S3:L590–598.

**Historical claim or mechanism.** Arena/stack Drop is a no-op, and freeing the region is said to be O(1) regardless of object contents.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Bulk storage reclamation can be cheap while contained resources still require destruction. Distinguish trivial payload reclamation from finalizers releasing heap children, shared handles or external resources. A selected region contract must state finalization order, transfer/adoption, failure and cancellation treatment. Stack storage likewise does not eliminate a nested resource obligation.

**Proposed discriminating experiment.** Reset an arena containing a file-like resource and a heap-owned child: raw storage reset alone fails the resource trace. Finalize exactly the remaining obligations, then reclaim storage; transferred values must not be finalized twice.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E18, LM-E19 (scopes and limits in §62).

### RC-489 — Region safety follows transitive roots and actual completion boundaries

**Historical source:** LM-S4:L24–35; LM-S3:L575–580 and L611–623.

**Historical claim or mechanism.** Function/task scope and graph independence are treated as enough to prove no reference escapes and no synchronization is needed.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Track region-backed roots through nested closures, container fields, returned borrows, asynchronous work and FFI. Task termination/cancellation is not necessarily the last access; joins, callbacks and external retention matter. A region can be passed explicitly or adopted by a longer-lived owner under a checked transfer. The analysis may conservatively reject when evidence is unavailable without declaring the mathematical computation invalid.

**Proposed discriminating experiment.** Return a nested container with an arena-backed inner borrow; catch the transitive escape. Contrast a safe caller-owned region and an explicitly joined child task with an unjoined callback retaining the pointer.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E14, LM-E18 (scopes and limits in §62).

### RC-490 — Allocation descriptors bind size, alignment, allocator and finalizer

**Historical source:** LM-S3:L568–658 and L700–748; LM-S4:L55.

**Historical claim or mechanism.** A fixed sixteen-byte refcount-and-size header is treated as a complete deallocation protocol, and every field is assumed i64/aligned to eight bytes.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. A runtime representation must recover the exact allocator contract, allocation extent/alignment and payload destruction behavior, whether from a descriptor, static specialization or a versioned header. Compute header padding and size arithmetic before allocation. A size field alone does not describe managed child ownership. Omit redundant metadata only under the selected representation; no universal constructor layout is inferred.

**Proposed discriminating experiment.** Use a payload aligned to 32 bytes after a 16-byte header, a nested managed child, and a size-overflow request. Require valid payload offset, matching deallocation and no publication on failed allocation/initialization.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E17, LM-E20 (scopes and limits in §62).

### RC-491 — Reference counts and recursive destruction need explicit failure and depth bounds

**Historical source:** LM-S3:L594–598 and L700–750; LM-S4:L13–15.

**Historical claim or mechanism.** The runtime is expected to recursively drop arbitrary structures “smartly,” while count overflow, destructor depth and worklist allocation remain unspecified.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Preserve the existing distinction between stack-safe linear-tail destruction and separately selected branching/cyclic support. Reference-count arithmetic needs a no-premature-free overflow policy. A fallible worklist cannot silently enter a no-fail destruction contract. Destruction latency/work and memory safety are distinct observables; do not promise constant-time cleanup because the decrement itself is small.

**Proposed discriminating experiment.** Drop a deep linear-tail list without native-stack growth under its selected implementation. Exercise count saturation/overflow according to the chosen policy. A branching destructor requiring allocation must meet its own failure contract or remain unsupported.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E16, LM-E17, LM-E21 (scopes and limits in §62).

### RC-492 — Recover uniqueness-guided reuse as a checked MM optimization

**Historical source:** LM-S4:L49–57; LM-S1:L89–224; external Lean/Perceus research.

**Historical claim or mechanism.** Compile-time ownership and RC are framed as competing purity choices; in-place reuse is largely omitted.

**Grounded reconstruction and disposition.** RECOVER-HYPOTHESIS / EXPERIMENT. Combine statically established ownership/borrowing with runtime uniqueness guards where the language admits them. The guard selects an implementation of the same pure result: reuse unshared storage, copy when an observable alias exists. Lean and Perceus provide concrete precedents; Loom still needs its own failure, resource and observation correspondence. A guard is not a proof that arbitrary mutation is safe.

**Proposed discriminating experiment.** Run a collection transformation with unique input and with a retained alias. Both return the selected mathematical result, and the alias keeps its original value. Compare allocations and whole-run work only after semantic controls pass.

**Earlier ledger connections:** RC-139, RC-394.

**Primary-source checks:** LM-E16, LM-E21, LM-E22 (scopes and limits in §62).

### RC-493 — Thread reachability and cycle formation are explicit capability boundaries

**Historical source:** LM-S4:L9–17, L34–35 and L55; LM-S3:L756–768.

**Historical claim or mechanism.** All RC operations are called atomic; immutability is said to mostly remove cycles; thread-local arenas supposedly eliminate contention automatically.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Distinguish local shared ownership from cross-thread ownership and bind the relevant synchronization/Send-style obligations. Distinguish recursive datatype syntax from cyclic allocated objects. The verified Lean fragment has a specific no-cycle property; Loom must establish its own construction/FFI/effects restrictions before borrowing that conclusion. Weak references or collection are selected lifecycle capabilities, not a patch applied by the word immutable.

**Proposed discriminating experiment.** A shared acyclic DAG reclaims correctly. A cycle introduced through an admitted mutable/foreign route is rejected or handled by its selected capability, not silently accepted as leak-free. A local RC handle cannot cross threads without the required contract.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E16, LM-E17 (scopes and limits in §62).

### RC-494 — Memory safety, eventual discharge, bounded retention and latency are different claims

**Historical source:** LM-S4:L3–17, L37–57; LM-S3:L684–692.

**Historical claim or mechanism.** Affine/linear typing and static verification are claimed to imply leak-freedom, zero overhead and optimal memory management for arbitrary execution.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. State separately safety of permitted accesses, obligations on completed exits, liveness assumptions for eventual cleanup, retention bounds and timing/resource policies. Linear use constraints alone do not prove termination or eventual destruction. Tracing GC is not categorically incompatible with correctness or real-time analysis; nor does RC guarantee short pauses. Choose the guarantee needed by the selected runtime profile.

**Proposed discriminating experiment.** Contrast a safe but nonterminating computation retaining a resource with a completed computation that must discharge it. An interrupted observation is neither a successful cleanup proof nor proof of divergence. Keep resource-retention measurements separate from use-after-free tests.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E19, LM-E23 (scopes and limits in §62).

### RC-495 — Failure-aware construction publishes only a fully initialized owned value

**Historical source:** LM-S3:L568–658 and L700–750; LM-S4:L47–57.

**Historical claim or mechanism.** Direct stores and last-use Drop nodes are described as sufficient MM implementation without a complete failed-allocation or partial-initialization account.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Track the initialized owning-field prefix and its exact cleanup obligations until publication transfers the complete value. On failure, release only acquired obligations; borrowed fields are not owned drops, and moved children must not be dropped again by the caller. Deallocation of the parent storage is separate. Use existing Loom path-state and physical-discharge boundaries rather than a new generic runtime object.

**Proposed discriminating experiment.** Inject failure before allocation, after the first owning child and before final publication. Compare per-object cleanup and returned status; no incomplete constructor or restored duplicate owner escapes. The successful path must also exercise the real consumer.

**Earlier ledger connections:** RC-139, RC-449.

**Primary-source checks:** LM-E14, LM-E20 (scopes and limits in §62).

### RC-496 — Allocation planning optimizes only inside a declared admissible candidate set

**Historical source:** LM-S4:L35, L51–57; LM-S3:L648–650.

**Historical claim or mechanism.** The compiler is claimed to select the globally optimal strategy for every allocation, while performance benefits are described as self-evident.

**Grounded reconstruction and disposition.** RECOVER-EXPERIMENT. First rule out strategies that violate lifetime, ownership, failure or target constraints. Rank the remaining explicit candidates under a stated workload/cost model. Last-use/lifetime interference can guide placement, but general storage packing is not automatically a matroid-greedy problem. A conservative plan or a measured local improvement is valuable without a global optimality claim.

**Proposed discriminating experiment.** Compare unique heap, region and RC realizations of one admitted workload. Record payload volume, retained dead memory, peak live storage, updates, finalization and elapsed time separately. A cheaper but dangling-borrow plan is never a candidate.

**Earlier ledger connections:** RC-139.

**Primary-source checks:** LM-E18, LM-E21, LM-E22 (scopes and limits in §62).

### RC-497 — A Lean foreign implementation is an explicit alternative, not semantic fallback

**Historical source:** LM-S1:L278 fallback-to-Lean idea; LM-S3:L568–650; external Lean FFI account.

**Historical claim or mechanism.** Calling Lean is suggested as a generic escape hatch for dependent types without an ownership/initialization contract, potentially turning offline import into a live dependency.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. A separately selected foreign implementation can retain Lean runtime objects and their own ABI rather than copying their heap representation into Loom. Bind module initialization, owned/borrowed arguments, result ownership, native symbols, threading and failure behavior. This is distinct from offline mathematical ingestion and does not satisfy native Loom translation by itself. Do not silently switch to it when a native bridge fails.

**Proposed discriminating experiment.** Contrast offline theorem use requiring no Lean runtime with an explicitly linked executable implementation. Test consumed/borrowed argument behavior, initialization failure and unsupported cross-thread use. A same-typed logical function without ABI evidence is insufficient.

**Earlier ledger connections:** RC-139, RC-203.

**Primary-source checks:** LM-E14 (scopes and limits in §62).

### RC-498 — A type-family recursion interface repairs the Rust sketch without abandoning generic folds

**Historical source:** LM-S1:L89–224 and L230: Recursive/Functor/cata proposal.

**Historical claim or mechanism.** The supplied finite Fix nesting is mistaken for the only possible recursive encoding. The proposed associated Mapped type does not establish equality with Base<A>, and ordinary cata is unnecessarily constrained by Clone.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. A family interface can expose Layer<A> and a map operation whose signature returns Layer<B> of the same family. Concrete recursive carriers supply project/embed operations. A consuming cata needs no universal Clone; para can borrow the original substructure or require explicitly permitted duplication. Finite data, general recursion and productive observations remain different contracts. §59.6 gives an uncompiled Rust sketch, not recovered working code.

**Proposed discriminating experiment.** Compile the selected family sketch in an isolated future task; use a payload that is not Clone. Exercise List and Tree, inspect traversal order and stack use, and separately test failure-preserving fusion. No source-language higher-kinded capability follows from a Rust GAT.

**Earlier ledger connections:** RC-206, RC-394.

**Primary-source checks:** LM-E24 (scopes and limits in §62).

### RC-499 — Unknown constructor parameters are metavariables, not Bottom values

**Historical source:** LM-S3:L73–116 and L336–407.

**Historical claim or mechanism.** Nil is assigned List<Bottom> and the algorithm relies on a fixed bottom-up then top-down traversal to complete all type information.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Infer fresh scoped unknowns and solve constraints generated from full constructor signatures, expected results and sibling uses. Distinguish unification variables from a semantic empty ValueSpace or never-returning computation. A solved substitution precedes semantic specialization; context-sensitive dependency work may require a worklist or rejection rather than a magic fixed pass count. This is inference, not target layout selection.

**Proposed discriminating experiment.** Cons(1,Nil) constrains its tail to List<Int>; independent empty lists can acquire different instantiated types when source polymorphism permits it. A genuinely underconstrained source use remains unresolved rather than receiving a Bottom layout.

**Earlier ledger connections:** RC-372, RC-454.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-500 — Specialization keys and publication cover full semantic context

**Historical source:** LM-S3:L411–556.

**Historical claim or mechanism.** The switch to graph cloning correctly avoids one in-place conflict, but a cache keyed only by NodeId/expected result and populated after recursion omits substitution/model context and recursive reservations.

**Grounded reconstruction and disposition.** RECOVER-CONSTRUCTION. Bind the originating definition plus exact concrete substitutions, selected models/operations and applicable semantic context. Separate immutable generic templates from occurrence uses. Reserve recursive specializations transactionally with no placeholder escape; publication covers all dependent structures, not only a root-pointer swap. Some monomorphic nodes can be reused, while differing substitutions or meanings require distinct results.

**Proposed discriminating experiment.** Two specializations with the same result type but different selected operations remain distinct. Re-enter the same recursive key using its reserved identity, reject unsupported expanding specialization, and fail a child before commit without leaving a consumable partial graph.

**Earlier ledger connections:** RC-203, RC-372.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.

### RC-501 — Shared native lowering keeps AOT target-aware and JIT code lifetime explicit

**Historical source:** LM-S1:L7–85, L230–271; LM-S2:L148–505.

**Historical claim or mechanism.** The linker fix defaults to gcc based on host OS; backend success is sometimes equated with object emission or a raw JIT function pointer. Later shared codegen is a useful genuine simplification.

**Grounded reconstruction and disposition.** RECOVER-INTERFACE. Reuse the already selected validated LIR/native contracts for JIT and AOT rather than resurrect direct legacy PCG lowering. Choose linker/runtime against the target triple and object/ABI requirements, not an ambiguous executable name or host platform. Keep executable-code ownership alive while JIT entry points are usable. A Linux/WSL run is not Windows linking evidence.

**Proposed discriminating experiment.** Detect coreutils link as the wrong tool, reject an incompatible runtime/object combination, and execute a supported linked artifact. Verify JIT entry points cannot outlive their owning compiled module. Compiler-binary delivery remains distinct from standalone Loom emission.

**Earlier ledger connections:** RC-083, RC-112.

**Primary-source checks:** LM-E25, LM-E26 (scopes and limits in §62).

### RC-502 — Small real verticals recover the integration strategy without permissive fallbacks

**Historical source:** LM-S2:L148–287 and L379–500; LM-S3:L179–191, L498–502 and L752–768.

**Historical claim or mechanism.** Tests are sometimes silenced by wildcard success, name-based fallback, “infrastructure compiles,” or by deferring every integration until an entire backend is complete.

**Grounded reconstruction and disposition.** RECOVER-PRINCIPLE. Build the smallest selected producer-to-real-consumer path and its boundary-specific negative. Preserve test-only construction separately from normal admission. Unknown semantic variants and missing bound identities fail closed instead of re-resolving names or returning Ok. A prior implementation report remains evidence of historical work, but a compiling RC scaffold is not an executed shared-ownership vertical.

**Proposed discriminating experiment.** A real source capturing closure must produce its expected value and discharge its actual owned resources on normal and selected failure paths. A missing binding or generic constructor cannot take the old tuple/name fallback. No new feature is added merely to improve a test count.

**Earlier ledger connections:** RC-083, RC-139, RC-449.

**External-check status:** Source-based reconstruction or direct reference reasoning; not presented as an independently verified external result.



## 58. Reconstruct the Lean importer around preserved meaning

### 58.1 What changed externally—and what did not

The official exporter inspected on 2026-09-12 documents a separate `lean4export` executable, invoked in the selected Lake environment. Its observed format is **NDJSON 3.1.0**; the observed `lean-toolchain` names **Lean 4.34.0-rc2**. These are web observations, not a new Loom toolchain selection. The current wire description includes level arguments on constants, receiver-bearing projections, separate declaration kinds and grouped inductive metadata. [LM-E01–LM-E03, LM-E27]

A recovered `2.0.0` parser should therefore be assessed against the exact historical format it claims to consume. It should not be declared universally wrong merely because a newer format exists. Conversely, renaming its fixtures or recognizing a version header is not an adapter to the new format. The future importer must select and bind compatible producers/decoders, with explicit unsupported outcomes.

“Lossless” also needs a selected subject. The inspected exporter normally removes expression metadata; its implementation normalizes a nondependency annotation when doing so. An archive can preserve that export exactly without preserving all elaborator annotations, tactic scripts or original source formatting. A kernel-semantic preservation claim and an exact-source preservation claim are different. [LM-E01, LM-E03]

The binary/exporter revision was not recovered as an immutable Git commit in this run. Moving web sources are dated reference evidence only. The next actual export experiment must pin the producer, Lean/mathlib commits, options and resulting bytes rather than treating this web observation as a reproducible toolchain receipt.

### 58.2 Three useful products, without a mandatory three-IR redesign

The following separation describes responsibilities that may reuse existing representations.

**The faithful import product** records the exact mathematical input: names, universes, binders, expressions, declarations, dependency groups and source/checker context. It can be useful for navigation, explicit theorem selection and unsupported-fragment inspection. It does not have to be a Loom runtime value.

**The selected Loom interpretation** explains what a consumer may infer from that subject: which Lean carrier denotes which Loom ValueSpace or theory Sort, which operation term is selected, how propositions/domains are translated, and which assumptions the consumer admits. A rich Lean declaration can have several possible projections, or none yet. “Unsupported by this projection” must not destroy the preserved declaration.

**The executable realization** states how a selected operation actually runs through Loom’s admitted compiler/runtime path: argument use, effect/failure behavior, output ownership, borrowing, cleanup and target/ABI. A mathematical witness does not supply this automatically. A linked Lean implementation is another explicitly selected realization, not an invisible fallback.

The stages yield genuinely useful intermediate results. A user can inspect a preserved theorem before a native translation exists. A static law can be used by two library clients without each client author regenerating its proof. A computational function can be compiled only after the appropriate operational bridge exists. None makes global mathematics ingestion a prerequisite for the scalar Foundation path.

A blanket sequential status such as `IMPORTED → VERIFIED → EXECUTABLE` is too coarse: interpretation choice, admissible assumptions and runtime capability can vary independently. Use the existing authority distinctions and exact subjects rather than inventing a new universal status solver.

### 58.3 Specific losses in the supplied later parser

The following are findings about the **embedded historical source**, not the live compiler. They are recorded so recovery does not reintroduce them.

| Embedded implementation | Information at risk | Regrounded requirement |
|---|---|---|
| `Expr::Const(usize)` and `parse_expr_const` | Universe instantiation attached to each constant use | Retain full applied meaning before any justified erasure |
| `Sort(u) → Type<u>` | Prop/Sort/Type level distinction | Preserve the source universe expression and selected interpretation |
| `LoomType::Proj { … }` emitter | Receiver expression | Project from the exact selected model/value, not a field label alone |
| `LoomType::Arrow` emitter | Dependent binder/codomain connection | Retain Pi binding; ordinary arrows are a validated restriction |
| `extract_fields_from_arrow*` | Parameters, indices and proof/data relevance | Classify the full constructor telescope before layout |
| `InstanceDirectory` single-value map | Multiple models and deterministic selection | Preserve candidates; bind a separately selected witness |
| `is_instance` spelling/type heuristic | Registration, priority and local/scoped eligibility | Sidecar when search reproduction is needed; otherwise explicit elaborated witness |
| Empty `implementations` in generated impl | Executable member map | Establish every relied-upon member’s receiver-bound term and type |
| `generate_phantom_laws` | Proof of dependent invariant | Derive from constructors/operations, never from names like Vec or Fin |
| Missing-reference placeholders / skipped constructors | Dependency completeness | Quarantine the affected projection; no fabricated usable declaration |

The recoverable achievement is the switch from brittle whitespace parsing to structural records. The next improvement is not another “smarter string parser.” It is keeping the recovered structure until its meaning has been deliberately interpreted.

### 58.4 Kernel declarations and elaboration metadata answer different questions

An already elaborated application has supplied its implicit instance arguments. Preserving that application is often substantially smaller and safer than reimplementing Lean’s entire search policy in Loom. The alternative remains useful when the task is explicitly to reproduce source-level instance lookup: export the relevant registration/scope information, then give the importer a selected search-compatibility contract. [LM-E08–LM-E09]

This rehabilitates two old ideas without conflating them. The **instance directory** becomes a useful query index over witnesses; the **semantic navigator** becomes a discovery interface that can propose structurally suitable mathematics. Neither is the source-binding authority. A selected model or operator must remain bound after discovery.

A definition inhabiting a class is a valid candidate for explicit mathematical use if the appropriate conditions are established. It need not be registered for implicit search. A registered instance can be parameterized, nested or locally supplied; its member can remain a lambda after bounded reduction. Naming conventions alone cannot decide any of these facts.

The import package can keep kernel terms and source-search metadata separately pinned. That avoids making optional reconstruction of `open`, scoped registration or source notation prerequisites for every explicit theorem import.

### 58.5 Proof checking and translation checking are two independent obligations

Suppose a source proof establishes `Γ ⊢ p : P` in a selected Lean environment. That does not establish the proposition represented by an arbitrary emitted `law{...}`. A translation must also connect `P` with the target proposition under its exact carrier, operation and assumption mapping.

For a selected fragment, the intended obligation has the form:

\[
\text{LeanValid}_{E,A}(p:P)\quad\land\quad
\text{Interprets}_{J}(P,\varphi)\quad\land\quad
\text{Admitted}_{L}(E,A,J)
\quad\Longrightarrow\quad L\models\varphi.
\]

This is a proposed specification shape, **not an implemented proof rule**. `Interprets` needs a real argument for the supported grammar; an asserted JSON field or matching pretty string is not enough. The target logic need not be all of Lean. It may be a bounded first-order/partial-theory projection, a selected dependent interpretation, or a retained external-evidence account with its own trust boundary.

The owner’s historical request for formal diff tools was therefore directionally important. The practical early deliverable is a small semantic correspondence checker with independently specified positive and negative cases—not a universal theorem-equivalence oracle, and not a confidence percentage inferred from goldens.

Current Lean validation guidance explicitly distinguishes a valid proof from the meaning of its statement, and describes stronger checking against a separately supplied trusted challenge. This is relevant precedent for preserving intended statements and isolating unreviewed proof-production code. It does not validate a subsequent Lean-to-Loom interpretation. [LM-E11–LM-E12]

### 58.6 Keep trust assumptions exact and version-sensitive

Preserve the axioms and imported definitions on which a theorem actually relies. A custom axiom may be a legitimate explicitly selected assumption; `sorryAx` cannot silently be treated as a completed proof. Do not mark every theorem using classical reasoning invalid merely because Loom has a different default evidence envelope. Either supply an admitted interpretation/assumption policy or retain the theorem outside that executable claim. [LM-E07, LM-E11]

Likewise, declarations used only during proof production and native execution are not automatically the same trust surface. Current and historical native-evaluation checking mechanisms are version-sensitive. The record should name the actual kernel/checker and exported proof subject rather than classify every future `native_decide` by an old diagnostic rule. This increment does not select or run such a method.

The robust positive direction is **small consumer-facing evidence with explicit support**, not requiring every ordinary caller to own an entire proof graph. Large proofs can be archived, while a checked law/use interface is reused under its exact admitted policy.

## 59. Positive constructions worth developing

### 59.1 Two models on one carrier expose the projection issue

Let the carrier be `{false,true}`. There are two familiar monoids:

\[
M_\land=(\{0,1\},\land,1),\qquad
M_\lor=(\{0,1\},\lor,0).
\]

These are finite mathematical models, not generated Mathlib declarations. Both satisfy their monoid laws, but their unit projections differ. A translation that preserves only `Monoid.unit` or `(Monoid, field 0)` has lost the information required to answer which unit was selected.

The repair is not to prohibit multiple models. It is to preserve the receiver:

```text
project(unit, M_and) = true
project(unit, M_or)  = false
```

This also shows why `(class,carrier) → one implementation` is an inadequate semantic directory. Candidate discovery can return both; an explicit use can select either. The importer should extract a field by projecting from that witness, with its substitutions and inherited origins, rather than zipping a list of names with a list of constructor arguments.

For a nonconstant method, the projection may reduce to a lambda. Retaining that lambda is more faithful than forcing a made-up global operation name. The future executable path then determines how to materialize the callable and its captures.

### 59.2 A valid source proof can accompany an invalid translation

The source equation `true ∧ x = x` holds for every Boolean `x`. If a lossy emitter or later re-resolution substitutes disjunction, `true ∨ x = x` fails at `x=false`.

A proof of the source equation remains valid. A parser can accept both formulas. A printer roundtrip can be perfect. The target claim is nevertheless wrong.

The bundled control tests this distinction directly. It is a finite semantic discriminator, not a substitute for a general translation soundness proof. It explains why the selected operation belongs to the theorem’s interpreted subject and why later model discovery cannot silently change it.

### 59.3 Dependent collections as checked representation relations

For a selected finite-sequence interface, define

\[
\rho_A(n,xs)\iff xs\in\operatorname{Seq}(A)\land |xs|=n.
\]

Then the intended operations have small constructive obligations:

\[
\rho_A(0,[]) ;\qquad
\rho_A(n,xs)\Rightarrow\rho_A(n+1,a::xs);
\]
\[
\rho_A(n,xs)\land\rho_A(m,ys)
\Rightarrow\rho_A(n+m,xs{+}{+}ys).
\]

A pure total map preserves `n`. These claims can be derived from the chosen sequence model and then connected to a runtime representation. They do not follow from calling the type `Vec`.

For `Fin n`, use a selected integer/natural carrier with the invariant `0 ≤ i < n`, not an arbitrary integer plus a decorative phantom parameter. The behavior at `n=0`, arithmetic overflow, constructor checks and evidence erasure must remain explicit.

Existentially hiding an index means retaining a value from some indexed fiber, not replacing all fibers with one unconstrained carrier. A tagged family can require different payload representations in different fibers. A general dependent pair therefore needs its own interpretation; the simple sequence relation is a useful bounded case, not a universal compiler trick.

This is a viable middle route between losing all dependent information and requiring a full dependent Loom surface immediately. It can produce ordinary checked library interfaces. Its admission still belongs to the selected theory/domain and executable profiles.

### 59.4 Quotient interfaces can preserve useful observations

For an equivalence relation `~` on `A`, an operation `f:A→B` gives a well-defined observation of an equivalence class when

\[
x\sim y\Rightarrow f(x)=f(y).
\]

If a selected canonicalization `q:A→C` satisfies `q(x)=q(y)` exactly when `x~y` and covers the intended class representation, it can provide an executable quotient model. Some useful cases have this property; it must not be assumed for every mathematical quotient. The official Lean quotient interface similarly requires compatibility for elimination. [LM-E13]

The finite parity control accepts parity as an observation and rejects a representative-sensitive threshold test. A larger import can retain quotient mathematics and expose a handful of justified operations without implementing arbitrary canonicalization, arbitrary representative inspection or automatic equality for every quotient.

### 59.5 Sharing proof syntax is not sharing semantic authority or runtime ownership

Consider the expression family `T₀=leaf`, `Tₙ₊₁=pair(Tₙ,Tₙ)`. A shared DAG needs `n+1` nodes, while its unfolded tree has `2^(n+1)-1` occurrences. At `n=20`, the control reports 21 stored nodes and 2,097,151 unfolded occurrences.

This is a concrete reason to retain an indexed expression graph rather than repeatedly expand it into owned trees during import. It is not a proof that all later semantic work becomes linear: a consumer may genuinely care about occurrences, and a context-sensitive operation may need separate contexts for the same node.

Three kinds of sharing must stay separate:

```text
Share an immutable syntax node.
Reuse a checked mathematical claim under its exact support.
Share a runtime object under its ownership protocol.
```

The same broad word “sharing” does not discharge the obligations of the other two. For importer MM, immutable tables with lifetimed views and bounded working caches are a promising first design; there is no need to redesign Loom’s whole runtime to stop proof-DAG expansion.

### 59.6 Recover the generic recursion interface, not the erroneous Rust signature

The historical `Recursive::Base<R>: Functor<R>` requirement does not say that `<Base<T> as Functor<T>>::Mapped<A>` equals `Base<A>`. That missing relationship is why the generic `cata` sketch cannot be accepted merely because each concrete example has the desired shape.

A family-oriented sketch expresses the intended equality directly:

```rust
// Illustrative, not compiled in this recovery task.
trait Family {
    type Layer<A>;
    fn map<A, B>(
        layer: Self::Layer<A>,
        f: &mut impl FnMut(A) -> B,
    ) -> Self::Layer<B>;
}

trait Recursive: Sized {
    type F: Family;
    fn project(self) -> <Self::F as Family>::Layer<Self>;
}

fn cata<T: Recursive, A>(
    value: T,
    algebra: &mut impl FnMut(<T::F as Family>::Layer<A>) -> A,
) -> A {
    let layer = value.project();
    let folded = <T::F as Family>::map(
        layer,
        &mut |child| cata(child, algebra),
    );
    algebra(folded)
}
```

Generic associated types are an existing Rust feature; the example is a proposed encoding, not an executed Rust result. [LM-E24] The family’s lawfulness and child traversal order require their own contract. `FnMut` permits state, so the mathematical functor laws cannot be inferred from the host signature alone. A consuming fold does not require every payload to implement Clone. A paramorphism that exposes the original child needs a borrowing or permitted-duplication account.

The recursive host implementation also does not promise stack safety. A bounded-depth recursive implementation, an explicit stack or a specialized tail traversal are separate implementation choices. No universal `Fix` law identifies finite induction, arbitrary recursive programs and productive observation.

### 59.7 Total mathematical arithmetic and checked executable outcomes differ

Let `M=2^63−1`. Over mathematical integers:

\[
(M+1)+(-1)=M+(1+(-1))=M.
\]

With left-to-right checked i64 addition, the left grouping fails at `M+1`, while the right grouping returns `M`. The exact control models these distinct outcomes.

Thus a Lean integer associativity proof cannot make checked i64 addition an unrestricted total monoid operation. Positive routes include exact integers, a domain-restricted operation with established intermediate bounds, or an outcome-aware correspondence that preserves the permitted failures. This is precisely where imported mathematics, operation domains and the MM/effect boundary meet: a mathematical equation alone does not license changed failure prefixes or cleanup.

## 60. What these sources should change in MM design

### 60.1 Preserve the hybrid idea; replace its decision rule

The hybrid proposal—semantic ownership, useful regions and explicit shared ownership—is worth retaining. The incorrect rule is that choosing one of those storage mechanisms decides the source’s permitted uses.

The better order is:

```text
Selected meaning and source-use obligations
    → established capture/borrow/exit requirements
    → admitted physical realization
    → checked allocation, retain, release and cleanup behavior
```

The old “RC allocation makes ordinary let and pass nonconsuming” rule reverses that order. A unique ownership transfer does not become a semantic copy because its backing uses a reference counter. A shareable immutable mathematical value and a closure owning a nonduplicable external resource also need not have the same source-use capability.

This principle reinforces the existing Loom separation of semantic usage from target layout and physical discharge. It does not call for moving W1-UL’s responsibilities into CM or for importing the historical LifetimeVerifier wholesale.

### 60.2 A useful resource realization relation

A narrow MM proof obligation can relate semantic resource state `S` to physical heap/ownership state `H` through `ρ(S,H)`. For an admitted operation `o`, the intended simulation is:

\[
\rho(S,H)\land S\xrightarrow{o}S'
\Longrightarrow
\exists H'.\ H\xrightarrow{\operatorname{impl}(o)}H'\land\rho(S',H').
\]

This is only the successful-step skeleton. The real relation must include declared failures, ownership transfer points, relevant observations and the states allowed on interruption. It must not promise a successful allocation where the execution policy permits failure.

For a selected simple RC implementation, each live owning handle contributes one logical ownership token to the object’s count. A move transfers a token; a borrow refers through another live owner; an admitted clone creates a second token. A concrete implementation may optimize updates or use immortal/scalar cases, so this toy equation is not a mandatory representation of all runtime objects.

The payoff is concrete: the same semantic move can be implemented by a stack move, a unique heap handle or an RC-backed handle without changing the source-use law. The verifier checks the correspondence; the allocator does not invent the law.

### 60.3 Lean supplies a constructive MM precedent, not an imposed runtime

Lean’s documented runtime combines reference counting with borrow analysis and uniqueness-based reuse, including different handling for values reachable from multiple threads. Its verified fragment’s inability to create cyclic data is a stated restriction, not a consequence of merely printing “functional” in a language description. [LM-E16]

The *Counting Immutable Beans* paper develops borrow-based update reduction and reuse in eager functional compilation. *Perceus* gives a separately formalized reference-counting and reuse approach. These provide serious candidate mechanisms beneath the report’s “compile-time management” ambition. Neither supplies Loom’s proof obligations or a measured Loom speedup. [LM-E21–LM-E22]

The promising experiment is one admitted collection/closure operation with unique and shared inputs. The unique path may reuse storage; the shared path preserves observable aliases. Compare failure behavior, cleanup and actual costs. Do not replace a deterministic source guarantee with a heuristic prediction that the value is probably unique.

### 60.4 Two kinds of region work: finalization and storage reclamation

A task arena may contain only trivially reclaimable data, or it may contain resource-owning objects. Those cases differ. A bump allocator’s own documentation explicitly warns that its allocations do not automatically run contained destructors. [LM-E18]

For a selected resource-bearing region, define the remaining owned obligations at the reset boundary. Complete or transfer those obligations before reclaiming backing storage. If a value escapes, either its storage outlives the use or a checked promotion/adoption creates a valid successor owner. The rule must follow transitive interior roots, not only the outermost container.

The amount of storage-reset work, the number of finalizers, total retained dead bytes and destruction latency are distinct metrics. Some region resets are constant-time pointer changes; that does not prove O(1) cleanup of arbitrary resources or bound all backing-block deallocation costs.

### 60.5 Allocation and failure form one contract

The historical fixed header is only a possible layout sketch. A real implementation must account for payload alignment and overflow, the allocator’s deallocation requirements, and the means of finding a payload finalizer. The finalizer may be statically known, descriptor-selected or otherwise supplied by an admitted ABI; it need not reside in a universal header. [LM-E20]

For example, a 16-byte header followed by a 32-byte-aligned payload cannot simply return base+16. The miniature control computes a payload offset of 32. An allocator may impose additional padding or extent conventions, which must match deallocation.

Construction tracks what has actually been initialized and owned. A failure after acquiring the first child must release that child exactly once, not pretend the full object exists and not return ownership twice. A borrowed field must not be discharged as though it were owned. Publishing an initialized constructor is a separate commitment from allocating its raw storage.

Cascading destruction also needs its selected depth/work guarantee. A recursion-shaped datatype does not mandate separate heap allocation at every recursive field, and it does not by itself provide a stack-safe destructor. Retain Loom’s per-profile linear-tail versus branching/cyclic distinctions.

### 60.6 The Lean-to-Loom execution boundary needs more than a function type

The current Lean FFI documents owned and borrowed arguments, initialization and runtime lifetime requirements. Borrow annotations affect the compiled ABI/runtime behavior without changing the logical type. That makes the FFI a particularly clear counterexample to the claim that importing a theorem-level signature automatically imports its physical use protocol. [LM-E14]

For native Loom code, mathematical imports must be paired with Loom’s admitted executable realization. For an explicit foreign implementation, retain the foreign runtime and bind its ownership protocol rather than guessing object layout. These are alternative realization paths, not interchangeable evidence claims.

A small library witness package can therefore contain references to both a mathematical interpretation and its executable contract. This is a documentation/interface pattern, not a new mandatory artifact schema. It should fit the existing model/realization/authorization distinctions.

### 60.7 Correct the report without turning it into an anti-ownership argument

The report overstates zero cost, global optimality and leak guarantees. Reject those claims, not the useful design ambition.

Rust’s safe `mem::forget` documents that memory safety does not guarantee destructor execution. Real-time tracing work such as Metronome demonstrates that tracing is not categorically incompatible with bounded-latency analysis. These observations prevent a false universal dichotomy; they do not select a tracing collector for Loom. [LM-E19, LM-E23]

“Provably correct MM” is meaningful when it names a model, guarantees and trust boundary: which accesses are safe, which completed exits discharge obligations, which executions are live, which resource failures are permitted and which retention/latency bounds have actually been established. There is no need to weaken those goals merely because the historical essay bundled them into one unsupported promise.

## 61. What to capture now and what to experiment with later

### 61.1 First Lean recovery experiment: a small authentic semantic import

A separately authorized experiment should select a pinned Lean/exporter/mathlib combination and produce one small authentic dependency closure. A good discriminating scope is an explicitly selected algebraic witness, its operation and one law, plus a second valid witness on the same carrier. Use the already selected supported theory fragment rather than assuming every class or arbitrary integer model is admitted.

The experiment should demonstrate preservation of universe applications, bindings and receiver projections, then an independently specified semantic projection. Include the two-model mutation, missing dependency and wrong-operator controls. It should emit a readable view and a source-linked diagnostic for an unsupported case. Do not optimize corpus throughput before this relationship is established.

This is stronger than another parser smoke test and smaller than a complete Mathlib importer. It also answers the user’s original desire for semantic diff early.

### 61.2 Second Lean experiment: one ordinary consumer with exact resource meaning

After the chosen executable bridge is authorized, use a small library relationship from two clients. One client should exercise a useful positive result; another should fail for an intentionally altered prerequisite, not an unrelated parser or resource error.

Then add a single resource-sensitive realization: borrowed input with owned output, or an owned capturing callback whose transfer and cleanup are explicit. This tests the mathematical-to-operational handoff directly. Do not silently implement dynamic dictionaries or introduce a live Lean process merely to make the example run.

### 61.3 MM experiments should compare implementations of one unchanged contract

For a selected operation, first specify required result, failure and resource observations. Compare a baseline allocation strategy with one justified alternative. A useful small experiment is uniqueness-guided reuse on a finite list or vector, with a retained-alias negative. A useful region experiment contains a real nested owned resource and a rejected escape.

Record actual cost dimensions separately: allocations, copied bytes, retained dead storage, peak live memory, counter operations, finalization and elapsed time. The recovery controls do not measure any of these in Loom. A candidate can be cheaper under the declared model without being globally optimal.

### 61.4 Placement in the existing architecture

| Recovered responsibility | Natural future consumer | What is not implied |
|---|---|---|
| Exact names, substitutions, model/member identity | Selected W2 identity/local-algebra/generic boundaries | New physical database or globally persistent representation now |
| Full offline Lean preservation and selected semantic bridge | W4 MG/Lean import work, beginning with existing controlled profiles | Lean import as a Foundation prerequisite |
| Semantic use, capture, borrow and failure obligations | Existing usage/effect/callable contracts | Moving final usage fulfillment into CM |
| Physical allocation, cleanup and ownership correspondence | Selected native/runtime and collection profiles | Historical PCG allocation plans become current authority |
| Recursive list and branching destruction | Their separately selected existing profiles | One universal Fix/drop implementation |
| Region/reuse/storage optimization | Measured conditional experiments and the applicable owning decisions | Raising limits, bypassing independent checks or mandatory universal GC |
| Explicit foreign Lean implementation | A separately selected ABI/runtime capability | Silent fallback or native Loom support claim |

This table is an interpretation of recovery implications, not a gate-registry amendment. Current accepted repairs, parked specification expansion and separate review stops remain intact.

### 61.5 Decisions that should survive recovery

Retain: authentic exports; complete terms; exact chosen meanings; reusable library evidence; small semantic diff; constructor-based dependent invariants; typed recursion families; hybrid MM; caller-visible lifetime contracts; target-aware shared native lowering.

Replace: universe flattening; name-guessed proofs; parser-success-as-semantics; model last-writer wins; context-free projection printing; RC-choice-as-duplication-permission; arena-reset-as-finalization; universal zero-cost/optimality claims.

Do not replace an overclaim with an equally broad prohibition. Dependent imports, quotients, external proof checking, regions and RC reuse all have viable scoped constructions. The task is to state their hypotheses and demonstrate a real consumer.

## 62. Primary-source verification register

The LM-E keys below belong only to this increment. They are distinct from earlier revisions’ source keys. All entries were consulted on 2026-09-12. Current documentation is a dated observation; an actual implementation experiment must pin its own dependencies. Links identify external references rather than bundled, hash-verified copies. No full paper or external source repository is redistributed.

### LM-E01 — leanprover/lean4export — official repository and usage

Source: <https://github.com/leanprover/lean4export>. Accessed 2026-09-12.

**Checked:** Separate exporter executable, Lake-environment invocation, module/declaration selection and optional unsafe/metadata export.

**Limit:** Moving repository view; no immutable exporter commit or actual export execution was obtained here.

### LM-E02 — Lean 4 export format — observed NDJSON 3.1.0

Source: <https://raw.githubusercontent.com/leanprover/lean4export/master/format_ndjson.md>. Accessed 2026-09-12.

**Checked:** Typed name/level/expression tables; constant universe applications; receiver-bearing projections; declaration kinds and grouped inductive metadata.

**Limit:** Current wire description, not a claim that the historical indexed 2.0.0 format was identical or that parsing establishes semantic preservation.

### LM-E03 — lean4export Export.lean — inspected exporter implementation

Source: <https://raw.githubusercontent.com/leanprover/lean4export/master/Export.lean>. Accessed 2026-09-12.

**Checked:** Expression sharing and serialization; optional metadata removal and nondependency-annotation normalization.

**Limit:** Web source inspection only; no compiled exporter or immutable downloaded-source snapshot.

### LM-E04 — Type Checking in Lean 4 — export format account

Source: <https://ammkrn.github.io/type_checking_in_lean4/export_format.html>. Accessed 2026-09-12.

**Checked:** Author-maintained discussion of exported declarations as inputs to external type checking.

**Limit:** Independent technical account, not the authoritative schema for every exporter version.

### LM-E05 — Lean Language Reference — Universes

Source: <https://lean-lang.org/doc/reference/latest/The-Type-System/Universes/>. Accessed 2026-09-12.

**Checked:** Sort/Prop/Type distinctions, universe expressions and instantiation; imax depends on whether its second argument is zero.

**Limit:** Does not establish a Loom universe translation or permit flattening all levels.

### LM-E06 — Lean Language Reference — Propositions

Source: <https://lean-lang.org/doc/reference/latest/The-Type-System/Propositions/>. Accessed 2026-09-12.

**Checked:** Proof irrelevance and relevant restrictions on eliminating propositions into data; propositions are not automatically Boolean decision procedures.

**Limit:** Does not erase computational model fields, decision data or Loom operational obligations.

### LM-E07 — Lean Language Reference — Axioms

Source: <https://lean-lang.org/doc/reference/latest/Axioms/>. Accessed 2026-09-12.

**Checked:** Axioms as explicit assumptions, with proof dependencies determining the assumptions of a result.

**Limit:** An assumption may be legitimate under a selected policy; this is not blanket admission into Loom.

### LM-E08 — Lean Language Reference — Instance Declarations

Source: <https://lean-lang.org/doc/reference/latest/Type-Classes/Instance-Declarations/>. Accessed 2026-09-12.

**Checked:** Instance registration, named/anonymous instances and local/scoped eligibility; a class-valued definition and implicit registration are distinct.

**Limit:** The source-level registration account is not automatically encoded in a kernel-declaration-only export.

### LM-E09 — Lean Language Reference — Instance Synthesis

Source: <https://lean-lang.org/doc/reference/latest/Type-Classes/Instance-Synthesis/>. Accessed 2026-09-12.

**Checked:** Context-sensitive synthesis, candidate selection and stuck/failure behavior; elaborated terms contain selected implicit arguments.

**Limit:** No complete Lean search-policy implementation in Loom is proposed by this recovery.

### LM-E10 — Lean Language Reference — Namespaces and Sections

Source: <https://lean-lang.org/doc/reference/latest/Namespaces-and-Sections/>. Accessed 2026-09-12.

**Checked:** Hierarchical declaration names and source scoping; names are not equivalent to arbitrary filesystem placement.

**Limit:** Recovered naming and visibility proposals require their selected import policy.

### LM-E11 — Lean Language Reference — Validating a Lean Proof

Source: <https://lean-lang.org/doc/reference/latest/ValidatingProofs/>. Accessed 2026-09-12.

**Checked:** Proof checking, assumption checking and intended-statement validation are separate; stronger replay/challenge approaches are described.

**Limit:** Current and historical native-evaluation trust differ. No external checker was executed and no Lean-to-Loom theorem was established.

### LM-E12 — leanprover/comparator — trusted challenge comparison

Source: <https://github.com/leanprover/comparator>. Accessed 2026-09-12.

**Checked:** Primary tool precedent for checking an untrusted proof contribution against a separately supplied intended mathematical challenge.

**Limit:** Not itself a Loom semantic-translation checker, and not executed in this task.

### LM-E13 — Lean Language Reference — Quotients

Source: <https://lean-lang.org/doc/reference/latest/The-Type-System/Quotients/>. Accessed 2026-09-12.

**Checked:** Quotient elimination requires operations to respect the selected equivalence relation.

**Limit:** Does not supply a universal executable canonical representative or make representative-sensitive observations valid.

### LM-E14 — Lean Language Reference — Foreign Function Interface

Source: <https://lean-lang.org/doc/reference/latest/Run-Time-Code/Foreign-Function-Interface/>. Accessed 2026-09-12.

**Checked:** Owned/borrowed object parameters, ownership tokens, return ownership and initialization; borrowed annotations affect ABI/runtime use without changing logical type.

**Limit:** The documented interface is unstable. A Lean-linked realization needs its own versioned runtime contract, not guessed layout.

### LM-E16 — Lean Language Reference — Reference Counting

Source: <https://lean-lang.org/doc/reference/latest/Run-Time-Code/Reference-Counting/>. Accessed 2026-09-12.

**Checked:** Borrow analysis, uniqueness-based reuse, thread-reachability distinctions and the acyclic-data restriction of Lean’s verified fragment.

**Limit:** Precedent for candidate mechanisms, not a mandate to use Lean’s representation or reference counting everywhere.

### LM-E17 — Rust standard library — std::rc

Source: <https://doc.rust-lang.org/std/rc/index.html>. Accessed 2026-09-12.

**Checked:** Non-atomic single-threaded shared ownership and weak-reference treatment of cycles.

**Limit:** Contradicts the report’s universal atomic-update claim; does not establish automatic cycle reclamation.

### LM-E18 — bumpalo — Bump allocator documentation

Source: <https://docs.rs/bumpalo/latest/bumpalo/struct.Bump.html>. Accessed 2026-09-12.

**Checked:** Bump allocation does not automatically run destructors of allocated resource-owning payloads.

**Limit:** Observed library version is not selected for Loom; region finalization and backing reclamation remain separate.

### LM-E19 — Rust standard library — mem::forget

Source: <https://doc.rust-lang.org/std/mem/fn.forget.html>. Accessed 2026-09-12.

**Checked:** Safe code can deliberately prevent destruction, illustrating that memory safety is not eventual resource discharge.

**Limit:** No claim that intentional leaks should be admitted under Loom’s selected resource obligations.

### LM-E20 — Rust standard library — alloc::Layout

Source: <https://doc.rust-lang.org/std/alloc/struct.Layout.html>. Accessed 2026-09-12.

**Checked:** Allocation size/alignment constraints and checked composition/padding requirements.

**Limit:** The miniature header example is a constructed reference case, not an adopted Loom ABI.

### LM-E21 — Ullrich and de Moura — Counting Immutable Beans: Reference Counting Optimized for Purely Functional Programming

Source: <https://arxiv.org/html/1908.05647v3>. Accessed 2026-09-12.

**Checked:** Primary research on borrow-based reduction of reference-count updates and reuse in eager functional compilation.

**Limit:** Literature mechanism, not a recovered Loom implementation, certified adaptation or measured Loom speedup.

### LM-E22 — Reinking et al. — Perceus: Garbage Free Reference Counting with Reuse (extended version)

Source: <https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse/>. Accessed 2026-09-12.

**Checked:** Primary publication account of reference-counting insertion and reuse with a formal resource-oriented foundation.

**Limit:** Publication/abstract-level verification of the precedent, not an independent review of the full proof or Loom integration.

### LM-E23 — Bacon, Cheng and Rajan — Controlling Fragmentation and Space Consumption in the Metronome, a Real-Time Garbage Collector for Java

Source: <https://research.ibm.com/publications/controlling-fragmentation-and-space-consumption-in-the-metronome-a-real-time-garbage-collector-for-java>. Accessed 2026-09-12.

**Checked:** Primary real-time tracing-collector research refutes a categorical incompatibility between tracing and bounded-latency analysis.

**Limit:** Does not select a GC for Loom or promise that arbitrary collectors meet arbitrary latency requirements.

### LM-E24 — Rust Reference — Associated Items

Source: <https://doc.rust-lang.org/reference/items/associated-items.html>. Accessed 2026-09-12.

**Checked:** Generic associated types support type-family-style host interfaces.

**Limit:** The supplied corrected cata sketch remains uncompiled; this reference does not certify it or its traversal laws.

### LM-E25 — Cargo Reference — target linker configuration

Source: <https://doc.rust-lang.org/cargo/reference/config.html#targettriplelinker>. Accessed 2026-09-12.

**Checked:** Linker selection can be bound to the target triple rather than inferred solely from the host operating system.

**Limit:** Does not establish a successful Windows or cross-target Loom build.

### LM-E26 — Cranelift JITModule API

Source: <https://docs.rs/cranelift-jit/latest/cranelift_jit/struct.JITModule.html>. Accessed 2026-09-12.

**Checked:** Finalized code pointers and executable-memory lifetime/freeing obligations.

**Limit:** Current API reference is not the historical dependency version; no claim that dropping an arbitrary wrapper necessarily frees code.

### LM-E27 — lean4export lean-toolchain — observed selection

Source: <https://raw.githubusercontent.com/leanprover/lean4export/master/lean-toolchain>. Accessed 2026-09-12.

**Checked:** The moving repository file observed during this task names leanprover/lean4:v4.34.0-rc2.

**Limit:** Dated observation only; not the latest stable Lean claim, immutable build receipt or Loom toolchain adoption.



## 63. Reference evidence, preservation and remaining work

### 63.1 Executed miniature controls

`controls/reference_controls.py` contains 24 exact Python groups. The final source ran under ordinary Python, `-O`, and `-OO`; all produced byte-identical JSON with 24 PASS records. The source identity, commands, Python version and output hashes are bound in `controls/execution-receipt.json`.

The controls cover constant-level and projection collisions, binder context, candidate preservation, mutual publication, typed index tables, exact literals, theorem-translation mismatch, proof-admission distinctions, refinement collections, dependent pairs, quotient observations, checked arithmetic, dependency-closed partial import, DAG expansion, immutable subjects, finalization, RC ownership tokens, alignment, construction failure, uniqueness reuse, specialization identity and bounded plan selection.

These are **miniature contract models**, not a Lean parser, Lean theorem proofs, tests of the embedded Rust implementation, current Loom executions, a soundness proof for the proposed bridge, or performance results. Some controls deliberately encode the intended condition directly; their value is illustrating discriminating outcomes and preserving counterexamples, not independently verifying a sophisticated algorithm.

The initial `-OO` run completed its checks but failed while serializing the module docstring, because optimization removes docstrings. The final harness uses an explicit scope string. The earlier source and stderr are retained under `controls/attempts/`. The repaired final three runs, not the failed attempt, supply the stated execution result.

### 63.2 What has not been executed or established

No Lean or Rust compiler execution was performed; neither compiler was available on the inspected PATH. No authentic Lean export was generated here, no Mathlib census was run, no native transpiler was compiled, and no Loom/runtime MM benchmark was performed. The family-oriented Rust sketch is uncompiled. External documentation was read via the web; the attempted raw repository download failed, so no unobserved repository commit or full downloaded-source hash is claimed.

The next actual importer experiment still needs a pinned producer, a supported-format decoder, selected interpretation rules, relevant proof/assumption checks and real consumer executions. The recovery artifact supplies designs and source leads, not their future completion.

### 63.3 Documentary preservation

Draft9 preserves the entire Draft8 body from `## 0. Authority boundary` to the end of that predecessor exactly, including all 454 prior record identities. Only the entry frontmatter is replaced and this new increment is appended. New identities are RC-455–RC-502, yielding 502 distinct records. The documentary patch, exact predecessor, four exact sources, record data, source locator register, primary bibliography and reference controls are included in the companion bundle.

Earlier rejection, pending-state and queued-source notes remain historical rather than silently edited. This increment’s source register records that the four supplied sources have now been examined for this scoped recovery.

The two most consequential reconstructed interfaces are: **a faithful Lean mathematical import with consumer-specific semantic projections**, and **an executable resource contract that does not let physical allocation select semantic ownership**. They let Loom preserve more useful mathematics while making fewer unjustified claims.
